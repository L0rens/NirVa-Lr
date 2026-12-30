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
fn profile(path: &Path, color: u32) -> serde_json::Value {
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
            ("CPU", "cpu", "{name<-28}"),
            ("GPU", "gpu", "{name<-28}"),
            ("Memory", "memory", "{used} / {total}"),
            ("Storage", "disk", "{size-used} / {size-total}"),
        ],
    ] {
        modules.push(json!({"type":"custom","format":format!("{muted}{}{reset}", "─".repeat(34))}));
        for &(key, kind, value) in rows {
            let text = format!("{accent}{key:<11}{reset}{accent}{value}{reset}");
            let mut row = json!({"type":kind,"key":" ","format":text});
            if kind == "disk" {
                row["folders"] = json!("/");
            }
            modules.push(row);
        }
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
    let settings = profile(&path, t.accent());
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
pub fn sync(t: Theme) -> Result<()> {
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
