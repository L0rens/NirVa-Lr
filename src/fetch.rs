use crate::config::{self, Theme};
use anyhow::Result;
use serde_json::json;
use std::{fs, io::Write, path::Path};

pub fn logo(t: Theme) -> &'static [u8] {
    match t {
        Theme::Momiji => include_bytes!("../assets/marks/Momiji.png"),
        Theme::Sakura => include_bytes!("../assets/marks/Sakura.png"),
        Theme::Momo => include_bytes!("../assets/marks/Momo.png"),
        Theme::Fireside => include_bytes!("../assets/marks/Fireside.png"),
        Theme::Asa => include_bytes!("../assets/marks/Asa.png"),
        _ => include_bytes!("../assets/marks/Sumire.png"),
    }
}
fn cpu_name(info: &str) -> Option<String> {
    let model = info
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim() == "model name")?
        .1
        .trim();
    let model = model
        .split_once(" Gen ")
        .map(|(_, rest)| rest)
        .filter(|s| s.starts_with("Intel"))
        .unwrap_or(model);
    let clean = model
        .split(" @ ")
        .next()?
        .replace("(R)", "")
        .replace("(TM)", "");
    (!clean.is_empty()).then_some(clean)
}

fn profile(path: &Path, color: u32, cpu: Option<&str>, mounts: &str) -> serde_json::Value {
    let accent = format!(
        "{{#38;2;{};{};{}}}",
        color >> 16,
        (color >> 8) & 255,
        color & 255
    );
    let muted = format!("{accent}{{#2}}");
    let reset = "{#}";
    let mut modules = vec![
        json!({"type":"title","key":" ","format":format!("{accent}{{#1}}{{user-name:16}}{reset}{muted} @ {reset}{accent}{{host-name:18}}{reset}")}),
    ];
    for rows in [
        &[
            ("OS", "os", "{name<-28}"),
            ("Kernel", "kernel", "Linux {release<-22}"),
            ("Uptime", "uptime", "{formatted<-28}"),
        ][..],
        &[
            ("WM", "wm", "{pretty-name<-28}"),
            ("Session", "wm", "{protocol-name<-28}"),
            ("Shell", "shell", "{exe-name<-28}"),
            ("Terminal", "terminal", "{pretty-name<-28}"),
        ],
        &[
            ("CPU", "cpu", cpu.unwrap_or("{name}")),
            ("GPU", "gpu", "{name<-28}"),
            ("Memory", "memory", "{used} / {total}"),
        ],
    ] {
        modules.push(json!({"type":"custom","format":format!("{muted}{}{reset}", "─".repeat(34))}));
        for &(key, kind, value) in rows {
            let text = format!("{accent}{key:<11}{reset}{accent}{value}{reset}");
            modules.push(json!({"type":kind,"key":" ","format":text}));
        }
    }
    for (key, folder) in [
        ("System", "/"),
        ("SSD", "/mnt/ssd"),
        ("Storage", "/mnt/storage"),
    ] {
        if folder != "/"
            && !mounts
                .lines()
                .any(|line| line.split_whitespace().nth(4) == Some(folder))
        {
            continue;
        }
        let text = format!("{accent}{key:<11}{reset}{accent}{{size-used}} / {{size-total}}{reset}");
        modules.push(json!({"type":"disk","key":" ","folders":folder,"format":text}));
    }
    json!({"logo":{"type":"kitty-direct","source":path,"width":32,"height":16,"padding":{"right":4,"top":0}},"modules":modules})
}

fn write(dir: &Path, t: Theme) -> Result<()> {
    let config = dir.join("config.jsonc");
    let marker = "// Nivra managed Fastfetch profile\n";
    let exists = config.symlink_metadata().is_ok();
    if exists && (config.is_symlink() || !fs::read_to_string(&config)?.starts_with(marker)) {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("nivra-{}.png", t.name()));
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| cpu_name(&s));
    let mounts = fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let settings = profile(&path, t.accent(), cpu.as_deref(), &mounts);
    let mut image = tempfile::NamedTempFile::new_in(dir)?;
    image.write_all(logo(t))?;
    image.persist(path)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    write!(tmp, "{marker}{}", serde_json::to_string_pretty(&settings)?)?;
    if exists {
        tmp.persist(config)?;
    } else {
        tmp.persist_noclobber(config)?;
    }
    Ok(())
}
fn files_icon(dir: &Path, t: Theme) -> Result<()> {
    let path = dir.join("io.nivra.Files.svg");
    let source = dir.join(format!("io.nivra.Files-{}.svg", t.name()));
    if !source.is_file() || !path.is_file() || path.is_symlink() {
        return Ok(());
    }
    let bytes = fs::read(source)?;
    if fs::read(&path)? != bytes {
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        tmp.write_all(&bytes)?;
        tmp.as_file().set_permissions(fs::metadata(&path)?.permissions())?;
        tmp.persist(path)?;
    }
    Ok(())
}

#[test]
fn files_follow_themes() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let path = dir.join("io.nivra.Files.svg");
    fs::write(&path, "old").unwrap();
    for t in Theme::STYLES {
        let name = t.name();
        fs::write(dir.join(format!("io.nivra.Files-{name}.svg")), name).unwrap();
        files_icon(dir, t).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), name);
    }
}

pub fn sync(t: Theme) -> Result<()> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share")));
    if let Some(data) = data
        && let Err(e) = files_icon(&data.join("icons/hicolor/scalable/apps"), t)
    {
        eprintln!("Nivra Files: {e}");
    }
    write(&config::base()?.join("fastfetch"), t)
}
#[test]
fn profiles() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("config.jsonc");

    for t in Theme::STYLES {
        write(tmp.path(), t).unwrap();
        assert!(fs::read_to_string(&p).unwrap().contains(t.name()));
        let image = tiny_skia::Pixmap::decode_png(logo(t)).unwrap();
        assert_eq!(image.pixels()[0].alpha(), 0);
    }
    fs::write(&p, "custom").unwrap();
    assert!(write(tmp.path(), Theme::Momo).is_ok());
    assert_eq!(fs::read_to_string(&p).unwrap(), "custom");
}

#[test]
fn hardware_rows() {
    let cpu = cpu_name("model name: 12th Gen Intel(R) Core(TM) i7-12700F");
    assert_eq!(cpu.as_deref(), Some("Intel Core i7-12700F"));
    for t in Theme::STYLES {
        let config = profile(
            Path::new("logo"),
            t.accent(),
            cpu.as_deref(),
            "1 0 8:1 / /mnt/storage rw\n2 0 8:17 / /mnt/ssd rw\n3 0 0:1 / /home rw",
        );
        let rows = config["modules"].as_array().unwrap();
        assert!(rows.iter().any(|r| {
            r["format"]
                .as_str()
                .unwrap()
                .contains("Intel Core i7-12700F")
        }));
        let disks: Vec<_> = rows.iter().filter_map(|r| r["folders"].as_str()).collect();
        assert_eq!(disks, ["/", "/mnt/ssd", "/mnt/storage"]);
    }
}
