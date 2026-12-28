use crate::config::{self, Theme};
use anyhow::Result;
use serde_json::json;
use std::{fs, io::Write, path::Path};

pub fn logo(t: Theme) -> &'static [u8] {
    match t {
        Theme::Momiji => include_bytes!("../assets/marks/Momiji.png"),
        Theme::Sakura => include_bytes!("../assets/marks/Sakura.png"),
        Theme::Momo => include_bytes!("../assets/marks/Momo.png"),
        Theme::Asa => include_bytes!("../assets/marks/Asa.png"),
        _ => include_bytes!("../assets/marks/Sumire.png"),
    }
}
fn profile(path: &Path, color: u32) -> serde_json::Value {
    // All lengths here are terminal columns. Fastfetch pads and clips dynamic fields.
    const INNER: usize = 44;
    let accent = format!(
        "{{#38;2;{};{};{}}}",
        color >> 16,
        (color >> 8) & 255,
        color & 255
    );
    let muted = format!("{accent}{{#2}}");
    let reset = "{#}";
    let mut modules = Vec::new();
    let custom = |s: String| json!({"type":"custom","format":s});
    let line = |s: &str| custom(format!("{muted}│{reset}   {s}   {muted}│{reset}"));
    let blank = || line(&" ".repeat(INNER));
    let rule = || line(&format!("{muted}{}{reset}", "─".repeat(INNER)));
    modules.push(custom(format!("{muted}╭{}╮{reset}", "─".repeat(INNER + 6))));
    modules.push(blank());
    modules.push(line(&format!("{accent}{{#1}}{:<38}{reset}SYSTEM", "NIVRA")));
    modules.push(rule());
    for (heading, rows) in [
        (
            "GENERAL",
            &[
                ("USER", "title", "{user-name<-28}"),
                ("HOST", "title", "{host-name<-28}"),
                ("OS", "os", "{name<-28}"),
                ("KERNEL", "kernel", "Linux {release<-22}"),
                ("UPTIME", "uptime", "{formatted<-28}"),
            ][..],
        ),
        (
            "ENVIRONMENT",
            &[
                ("WM", "wm", "{pretty-name<-28}"),
                ("SESSION", "wm", "{protocol-name<-28}"),
                ("SHELL", "shell", "{exe-name<-28}"),
                ("TERMINAL", "terminal", "{pretty-name<-28}"),
            ][..],
        ),
        (
            "HARDWARE",
            &[
                ("CPU", "cpu", "{name<-28}"),
                ("GPU", "gpu", "{name<-28}"),
                ("MEMORY", "memory", "{used<11} / {total<14}"),
                ("STORAGE", "disk", "{size-used<11} / {size-total<14}"),
            ][..],
        ),
    ] {
        modules.push(blank());
        let bar = "─".repeat(INNER - heading.len() - 5);
        modules.push(line(&format!(
            "{muted}┌─ {reset}{accent}{heading}{reset}{muted} {bar}┐{reset}"
        )));
        for &(key, kind, value) in rows {
            let text = format!(
                "{muted}│{reset}   {muted}│{reset}  {accent}{key:<11}{reset}{value} {muted}│{reset}   {muted}│{reset}"
            );
            let mut row = json!({"type":kind,"key":" ","format":text});
            if kind == "disk" {
                row["folders"] = json!("/");
            }
            modules.push(row);
        }
        modules.push(line(&format!("{muted}└{}┘{reset}", "─".repeat(INNER - 2))));
    }
    modules.push(blank());
    modules.push(rule());
    let version = concat!("NIVRA v", env!("CARGO_PKG_VERSION"));
    modules.push(line(&format!(
        "{accent}● SYSTEM ONLINE{reset}{version:>29}"
    )));
    modules.push(blank());
    modules.push(custom(format!("{muted}╰{}╯{reset}", "─".repeat(INNER + 6))));
    modules.splice(0..0, (0..5).map(|_| custom(String::new())));
    json!({"logo":{"type":"kitty-direct","source":path,"width":80,"height":40,"padding":{"right":3,"top":0}},"modules":modules})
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
