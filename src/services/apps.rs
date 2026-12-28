use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct App {
    pub name: String,
    pub detail: String,
    pub argv: Vec<String>,
}

impl App {
    pub fn new(name: &str, detail: &str, argv: &[String]) -> Self {
        Self {
            name: name.into(),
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
    Some(App::new(
        name,
        get("Name"),
        &[
            "gio".into(),
            "launch".into(),
            path.to_string_lossy().into_owned(),
        ],
    ))
}

fn walk(root: &Path, dir: &Path, lang: &str, seen: &mut HashSet<String>, out: &mut Vec<App>) {
    let Ok(items) = fs::read_dir(dir) else { return };
    for item in items.flatten() {
        let path = item.path();
        if item.file_type().is_ok_and(|t| t.is_dir()) {
            walk(root, &path, lang, seen, out);
        } else if path.extension().is_some_and(|ext| ext == "desktop") && path.is_file() {
            let id = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('/', "-");
            if seen.insert(id)
                && let Some(a) = entry(&path, lang)
            {
                out.push(a)
            }
        }
    }
}
pub fn index() -> Vec<App> {
    let lang = env::var("LC_MESSAGES")
        .or_else(|_| env::var("LANG"))
        .unwrap_or_default();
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
    let (mut seen, mut out) = (HashSet::new(), Vec::new());
    for dir in dirs.into_iter().filter(|d| d.is_absolute()) {
        let root = dir.join("applications");
        walk(
            &root,
            &root,
            lang.split(['_', '.']).next().unwrap_or(""),
            &mut seen,
            &mut out,
        )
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
