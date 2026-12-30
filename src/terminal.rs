use crate::config::{Config, Theme};
use anyhow::Result;
use std::process::Command;

fn options(theme: Theme, accent: u32) -> Vec<String> {
    let t = if Theme::STYLES.contains(&theme) {
        theme
    } else {
        Theme::Sumire
    };
    let [base, raised, text, muted, ink, line] = t.colors();

    let bg = match t {
        Theme::Sumire => 0x1c1725,
        Theme::Momo => 0x271e22,
        Theme::Fireside => 0x211a1e,
        _ => base,
    };
    // tty-clock and Unimatrix default to ANSI green. Both intensities
    // follow the accent, including in an already running terminal.
    let red = match t {
        Theme::Sumire => 0xff939e,
        Theme::Momiji => 0x9e3020,
        Theme::Sakura => 0xac2955,
        Theme::Momo => 0xff9991,
        Theme::Fireside => 0xff8990,
        Theme::Asa => 0x9d345c,
        _ => unreachable!(),
    };
    let mut colors = [accent; 16];
    colors[0] = if matches!(t, Theme::Sumire | Theme::Momo | Theme::Fireside) {
        raised
    } else {
        text
    };
    colors[8] = muted;
    colors[1] = red;
    colors[9] = red;
    let mut opts = vec![
        "font_size=12.0".into(),
        "window_padding_width=16 20".into(),
        format!(
            "cursor_shape={}",
            match t {
                Theme::Momiji => "block",
                Theme::Sakura => "underline",
                _ => "beam",
            }
        ),
        "detect_urls=yes".into(),
        "url_style=curly".into(),
        "dynamic_background_opacity=yes".into(),
        "show_hyperlink_targets=yes".into(),
        "cursor_beam_thickness=1.8".into(),
        "cursor_blink_interval=0".into(),
        "enable_audio_bell=no".into(),
        "scrollback_lines=10000".into(),
        "tab_bar_edge=top".into(),
        "tab_bar_style=fade".into(),
        "tab_fade=0.25 0.6 1".into(),
        "active_tab_font_style=bold".into(),
        "inactive_tab_font_style=normal".into(),
        "adjust_line_height=112%".into(),
        "background_opacity=0.92".into(),
    ];
    for (name, v) in [
        ("background", bg),
        ("tab_bar_background", bg),
        ("bell_border_color", red),
        ("visual_bell_color", accent),
        ("foreground", accent),
        ("cursor", accent),
        ("cursor_text_color", ink),
        ("selection_background", accent),
        ("selection_foreground", ink),
        ("active_tab_background", accent),
        ("active_tab_foreground", ink),
        ("inactive_tab_background", raised),
        ("inactive_tab_foreground", accent),
        ("active_border_color", accent),
        ("inactive_border_color", line),
        ("url_color", accent),
    ] {
        opts.push(format!("{name}=#{v:06x}"));
    }
    for (i, color) in colors.iter().enumerate() {
        opts.push(format!("color{i}=#{color:06x}"));
    }
    opts
}
pub fn command(dropdown: bool) -> Result<Command> {
    let mut cmd = crate::dev::device_command("kitty");
    if dropdown {
        cmd.args(["--class", "nivra-drop"]);
    }
    let cfg = Config::load()?;
    if crate::dev::active() || !linked(&crate::config::base()?.join("kitty")) {
        for opt in options(cfg.theme, cfg.theme.tint(cfg.rail.tint)) {
            cmd.arg("-o").arg(opt);
        }
    }
    let exe = std::env::current_exe()?;
    let path = exe
        .to_string_lossy()
        .replace('\\', r"\\")
        .replace('"', r#"\""#);
    let split = |dir: &str| format!(r#"launch --cwd=current --location={dir} "{path}" shell"#);
    let right = split("vsplit");
    let below = split("hsplit");
    for opt in [
        "enabled_layouts=splits,stack".to_string(),
        "window_border_width=1pt".into(),
        format!("map=ctrl+shift+right combine : goto_layout splits : {right}"),
        format!("map=ctrl+shift+down combine : goto_layout splits : {below}"),
        format!("map=ctrl+shift+3 combine : goto_layout splits : {right} : {below}"),
        "map=ctrl+shift+z toggle_layout stack".into(),
        format!(
            "map=ctrl+shift+enter combine : goto_layout splits : {}",
            split("split")
        ),
    ] {
        cmd.arg("-o").arg(opt);
    }
    cmd.args(["fish", "-C", include_str!("../profile/prompt.fish")]);
    Ok(cmd)
}
pub fn launch() -> Result<()> {
    use std::os::unix::process::CommandExt;
    let mut kitty = command(false)?;
    // An exclusive layer-shell popup would keep receiving the new terminal's input.
    let _ = crate::services::send("close");
    Err(kitty.exec().into())
}
#[test]
fn palettes() {
    for t in Theme::STYLES {
        let opts = options(t, t.accent());
        assert!(opts.contains(&format!("cursor=#{:06x}", t.accent())));
        for key in [
            "foreground",
            "color2",
            "color10",
            "color5",
            "color13",
            "url_color",
        ] {
            assert!(opts.contains(&format!("{key}=#{:06x}", t.accent())));
        }
        for i in 0..16 {
            assert_eq!(
                opts.iter()
                    .filter(|s| s.starts_with(&format!("color{i}=")))
                    .count(),
                1
            );
        }
    }
}

pub fn shell() -> Result<()> {
    use std::os::unix::process::CommandExt;
    Err(Command::new("fish")
        .args(["-C", include_str!("../profile/prompt.fish")])
        .exec()
        .into())
}

use std::{fs, io::Write, path::Path};
const INCLUDE: &str = "include nivra-theme.conf";
fn linked(dir: &Path) -> bool {
    fs::read_to_string(dir.join("kitty.conf")).is_ok_and(|s| s.lines().any(|l| l.trim() == INCLUDE))
}
fn write_changed(path: &Path, text: &str) -> Result<bool> {
    if fs::read_to_string(path).is_ok_and(|s| s == text) {
        return Ok(false);
    }
    anyhow::ensure!(!path.is_symlink(), "Пропущена ссылка {}", path.display());
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    if let Ok(meta) = path.metadata() {
        file.as_file().set_permissions(meta.permissions())?;
    }
    file.write_all(text.as_bytes())?;
    file.persist(path)?;
    Ok(true)
}
fn kitty(dir: &Path, t: Theme, accent: u32, install: bool) -> Result<bool> {
    let existing = linked(dir);
    if !existing && !install {
        return Ok(false);
    }
    fs::create_dir_all(dir)?;
    let path = dir.join("kitty.conf");
    let theme = dir.join("nivra-theme.conf");
    let header = "# Generated by Nivra\n";
    if theme.exists() {
        anyhow::ensure!(
            fs::read_to_string(&theme)?.starts_with(header),
            "Файл {} уже занят",
            theme.display()
        );
    }
    let mut body = String::from(header);
    for opt in options(t, accent) {
        body.push_str(&opt.replacen('=', " ", 1));
        body.push('\n');
    }
    let changed = write_changed(&theme, &body)?;
    if !existing {
        let mut conf = String::new();
        if path.exists() {
            conf = fs::read_to_string(&path)?;
            let backup = dir.join("kitty.conf.before-nivra");
            if !backup.exists() {
                fs::copy(&path, backup)?;
            }
        }
        conf.push_str(&format!("\n{INCLUDE}\n"));
        write_changed(&path, &conf)?;
    }
    Ok(changed || !existing)
}
fn borders(dir: &Path, t: Theme, accent: u32) -> Result<bool> {
    if !dir.join(".nivra-profile").is_file() {
        return Ok(false);
    }
    let line = if Theme::STYLES.contains(&t) {
        t.colors()[5]
    } else {
        0x383947
    };
    let mut changed = false;
    for lua in [true, false] {
        let path = dir.join(if lua { "hyprland.lua" } else { "hyprland.conf" });
        if !path.is_file() || path.is_symlink() {
            continue;
        }
        let format_colors = |a: u32, b: u32| {
            if lua {
                format!(
                    "    col = {{ active_border = \"rgba({a:06x}ff)\", inactive_border = \"rgba({b:06x}aa)\" }},"
                )
            } else {
                format!(
                    "    col.active_border = rgba({a:06x}ff)\n    col.inactive_border = rgba({b:06x}aa)"
                )
            }
        };
        let state = path.with_extension(if lua {
            "lua.nivra-colors"
        } else {
            "conf.nivra-colors"
        });
        let old = fs::read_to_string(&state).unwrap_or_default();
        let default = format_colors(0xffab90, 0x383947);
        let current = fs::read_to_string(&path)?;
        let needle = if !old.is_empty() && current.contains(&old) {
            &old
        } else {
            &default
        };
        if !current.contains(needle) {
            continue;
        }
        let new = format_colors(accent, line);
        let updated = current.replacen(needle, &new, 1);
        if updated != current {
            let backup = path.with_extension(if lua {
                "lua.before-colors"
            } else {
                "conf.before-colors"
            });
            if !backup.exists() {
                fs::copy(&path, backup)?;
            }
            changed |= write_changed(&path, &updated)?;
        }
        write_changed(&state, &new)?;
    }
    Ok(changed)
}
pub fn sync(t: Theme, accent: u32, install: bool) -> Result<()> {
    if crate::dev::active() {
        return Ok(());
    }
    let base = crate::config::base()?;
    let changed = kitty(&base.join("kitty"), t, accent, install)?;
    let reload = borders(&base.join("hypr"), t, accent)?;
    if changed || reload {
        let notify = move || {
            if changed
                && let Ok(uid) = Command::new("id").arg("-u").output()
                && uid.status.success()
            {
                let _ = Command::new("pkill")
                    .args([
                        "-USR1",
                        "-u",
                        String::from_utf8_lossy(&uid.stdout).trim(),
                        "-x",
                        "kitty",
                    ])
                    .status();
            }
            if reload && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
                let _ = Command::new("hyprctl").arg("reload").status();
            }
        };
        if install {
            notify()
        } else {
            std::thread::spawn(notify);
        }
    }
    Ok(())
}
#[test]
fn live_colors() -> Result<()> {
    let d = tempfile::tempdir()?;
    let dir = d.path();
    fs::write(dir.join("kitty.conf"), "font_family monospace\n")?;
    fs::write(dir.join(".nivra-profile"), "new")?;
    fs::write(
        dir.join("hyprland.lua"),
        include_str!("../profile/hyprland.lua"),
    )?;
    fs::write(
        dir.join("hyprland.conf"),
        include_str!("../profile/hyprland.conf"),
    )?;
    for t in Theme::STYLES {
        assert!(kitty(dir, t, t.accent(), true)?);
        assert!(!kitty(dir, t, t.accent(), false)?);
        assert!(borders(dir, t, t.accent())?);
        assert!(!borders(dir, t, t.accent())?);
        for name in ["hyprland.lua", "hyprland.conf", "nivra-theme.conf"] {
            assert!(fs::read_to_string(dir.join(name))?.contains(&format!("{:06x}", t.accent())));
        }
    }
    assert_eq!(
        fs::read_to_string(dir.join("kitty.conf"))?
            .matches(INCLUDE)
            .count(),
        1
    );
    assert_eq!(
        fs::read_to_string(dir.join("kitty.conf.before-nivra"))?,
        "font_family monospace\n"
    );
    Ok(())
}
