use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct App {
    pub name: String,
    pub icon: Option<std::sync::Arc<tiny_skia::Pixmap>>,
    icon_name: String,
    pub detail: String,
    pub argv: Vec<String>,
}

impl App {
    pub fn new(name: &str, detail: &str, argv: &[String]) -> Self {
        Self {
            name: name.into(),
            icon: None,
            icon_name: String::new(),
            detail: detail.into(),
            argv: argv.to_vec(),
        }
    }
}
fn entry(path: &Path, lang: &str) -> Option<App> {
    let s = fs::read_to_string(path).ok()?;
    let fields: std::collections::HashMap<_, _> = s
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "[Desktop Entry]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .collect();
    let get = |k: &str| fields.get(k).copied().unwrap_or("");
    if get("Type") != "Application"
        || ["Hidden", "NoDisplay"].iter().any(|k| get(k) == "true")
        || (get("Exec").is_empty() && get("DBusActivatable") != "true")
    {
        return None;
    }
    let visible = |key: &str| {
        get(key)
            .split(';')
            .any(|v| v.eq_ignore_ascii_case("Hyprland"))
    };
    if (!get("OnlyShowIn").is_empty() && !visible("OnlyShowIn")) || visible("NotShowIn") {
        return None;
    }
    let local = get(&format!("Name[{lang}]"));
    let name = if local.is_empty() { get("Name") } else { local };
    if name.is_empty() {
        return None;
    }
    // GIO interprets field codes, DBusActivatable and quoting according to the XDG spec.
    let mut app = App::new(
        name,
        &format!(
            "{} {} {} {} {}",
            get("Name"),
            get("GenericName"),
            get("Keywords"),
            get("Exec"),
            path.file_stem()?.to_string_lossy()
        ),
        &[
            "gio".into(),
            "launch".into(),
            path.to_string_lossy().into_owned(),
        ],
    );
    app.icon_name = get("Icon").to_owned();
    Some(app)
}

fn walk(
    root: &Path,
    dir: &Path,
    seen: &mut HashSet<String>,
    out: &mut Vec<(PathBuf, Option<std::time::SystemTime>)>,
) {
    let Ok(items) = fs::read_dir(dir) else { return };
    for item in items.flatten() {
        let path = item.path();
        if item.file_type().is_ok_and(|t| t.is_dir()) {
            walk(root, &path, seen, out);
        } else if path.extension().is_some_and(|ext| ext == "desktop") && path.is_file() {
            let id = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('/', "-");
            if seen.insert(id) {
                let modified = path.metadata().and_then(|m| m.modified()).ok();
                out.push((path, modified));
            }
        }
    }
}
fn data_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".local/share")
            }),
    ];
    dirs.extend(env::split_paths(
        &env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into()),
    ));

    dirs.push(dirs[0].join("flatpak/exports/share"));
    for root in [
        "/usr/local/share",
        "/usr/share",
        "/var/lib/flatpak/exports/share",
        "/var/lib/snapd/desktop",
    ] {
        dirs.push(root.into());
    }
    let mut seen = HashSet::new();
    dirs.retain(|d| d.is_absolute() && seen.insert(d.clone()));
    dirs
}

fn snapshot(dirs: &[PathBuf]) -> Vec<(PathBuf, Option<std::time::SystemTime>)> {
    let (mut seen, mut files) = (HashSet::new(), Vec::new());
    for dir in dirs {
        let root = dir.join("applications");
        walk(&root, &root, &mut seen, &mut files);
    }
    files.sort_unstable();
    files
}

pub fn watch(tx: super::Tx) {
    let dirs = data_dirs();
    let mut last = None;
    loop {
        let files = snapshot(&dirs);
        if last.as_ref() != Some(&files) {
            if tx.send(super::Event::Apps(load(&dirs, &files))).is_err() {
                return;
            }
            last = Some(files);
        }
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
}

pub fn index() -> Vec<App> {
    let dirs = data_dirs();
    load(&dirs, &snapshot(&dirs))
}

fn load(dirs: &[PathBuf], files: &[(PathBuf, Option<std::time::SystemTime>)]) -> Vec<App> {
    let lang = env::var("LC_MESSAGES")
        .or_else(|_| env::var("LANG"))
        .unwrap_or_default();
    let lang = lang.split(['_', '.']).next().unwrap_or("");
    let mut out: Vec<_> = files
        .iter()
        .filter_map(|(path, _)| entry(path, lang))
        .collect();
    for app in &mut out {
        app.icon = icon_path(&app.icon_name, dirs)
            .and_then(|p| icon(&p))
            .map(std::sync::Arc::new);
    }
    out.sort_by_cached_key(|a| a.name.to_lowercase());
    out
}

#[test]
fn xdg_override() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.desktop");
    let body = "[Desktop Entry]\nName=App\nName[ru]=Тест\nType=Application\nExec=example %f\n";
    fs::write(&path, body).unwrap();
    assert_eq!(entry(&path, "ru").unwrap().name, "Тест");
    fs::write(&path, format!("{body}Hidden=true")).unwrap();
    assert!(entry(&path, "ru").is_none());
}

// Resolve and rasterize on the application index worker, never on a frame.
pub(super) fn icon_path(name: &str, roots: &[PathBuf]) -> Option<PathBuf> {
    let path = Path::new(name);
    if path.is_absolute() {
        return path.is_file().then(|| path.to_owned());
    }
    if name.is_empty() || name.contains('/') {
        return None;
    }
    let stem = name
        .strip_suffix(".png")
        .or_else(|| name.strip_suffix(".svg"))
        .unwrap_or(name);
    for root in roots {
        for size in [
            "48x48", "64x64", "scalable", "32x32", "128x128", "256x256", "96x96", "24x24",
            "512x512", "16x16",
        ] {
            let ext = if size == "scalable" { "svg" } else { "png" };
            let p = root.join(format!("icons/hicolor/{size}/apps/{stem}.{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
        for ext in ["png", "svg"] {
            let p = root.join(format!("pixmaps/{stem}.{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

pub(super) fn icon(path: &Path) -> Option<tiny_skia::Pixmap> {
    if fs::metadata(path).ok()?.len() > 4_000_000 {
        return None;
    }
    let mut dst = tiny_skia::Pixmap::new(48, 48)?;
    if path.extension()?.eq_ignore_ascii_case("svg") {
        let mut opts = resvg::usvg::Options::default();
        opts.image_href_resolver.resolve_string = Box::new(|_, _| None);
        let tree = resvg::usvg::Tree::from_data(&fs::read(path).ok()?, &opts).ok()?;
        let size = tree.size();
        let k = 48. / size.width().max(size.height());
        resvg::render(
            &tree,
            tiny_skia::Transform::from_row(
                k,
                0.,
                0.,
                k,
                (48. - k * size.width()) / 2.,
                (48. - k * size.height()) / 2.,
            ),
            &mut dst.as_mut(),
        );
    } else {
        let (w, h) = image::image_dimensions(path).ok()?;
        if w.max(h) > 2048 {
            return None;
        }
        let img = image::open(path).ok()?.thumbnail(48, 48).into_rgba8();
        let (x, y) = ((48 - img.width()) / 2, (48 - img.height()) / 2);
        for (i, j, p) in img.enumerate_pixels() {
            let [r, g, b, a] = p.0;
            dst.pixels_mut()[((j + y) * 48 + i + x) as usize] =
                tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
        }
    }
    dst.pixels().iter().any(|p| p.alpha() > 0).then_some(dst)
}

#[test]
fn svg_icon_from_desktop_entry() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("icons/hicolor/scalable/apps");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("sample.svg"),r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><circle cx="16" cy="16" r="15" fill="red"/></svg>"#).unwrap();
    let path = icon_path("sample", &[tmp.path().to_owned()]).unwrap();
    let img = icon(&path).unwrap();
    assert_eq!(img.pixel(24, 24).unwrap().red(), 255);
    assert_eq!(img.pixel(0, 0).unwrap().alpha(), 0);
}

#[test]
fn desktop_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = [tmp.path().to_owned()];
    let root = tmp.path().join("applications");
    fs::create_dir(&root).unwrap();
    assert!(snapshot(&dirs).is_empty());
    let file = root.join("org.telegram.desktop.desktop");
    fs::write(
        &file,
        "[Desktop Entry]\nType=Application\nName=Messenger\nExec=Telegram -- %u\n",
    )
    .unwrap();
    let apps = load(&dirs, &snapshot(&dirs));
    assert!(apps[0].detail.contains("Telegram"));
    fs::remove_file(file).unwrap();
    assert!(snapshot(&dirs).is_empty());
}
