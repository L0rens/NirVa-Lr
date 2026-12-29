use crate::config;
use anyhow::{Context, Result, bail, ensure};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

const MARKER: &str = ".nivra-profile";
const BACKUP: &str = "hypr.before-nivra";
const ACTIVE: &str = "hypr";
fn present(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}
pub(crate) fn found(name: &str) -> bool {
    env::split_paths(&env::var_os("PATH").unwrap_or_default()).any(|p| {
        p.join(name)
            .metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}
pub(crate) fn modern(version: &str) -> Result<bool> {
    for token in version.split_whitespace() {
        let mut parts = token.trim_start_matches('v').split('.');
        if let (Some(a), Some(b)) = (parts.next(), parts.next())
            && let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>())
        {
            return Ok(a > 0 || b >= 55);
        }
    }
    bail!("Не распознана версия Hyprland: {version}")
}
fn check() -> Result<bool> {
    let mut missing = vec![];
    for cmd in [
        "Hyprland",
        "hyprctl",
        "kitty",
        "fish",
        "fc-match",
        "gio",
        "hyprlock",
        "hypridle",
        "xdg-open",
        "wpctl",
        "brightnessctl",
        "nmcli",
        "nmtui",
        "playerctl",
        "curl",
        "blueman-manager",
        "pavucontrol",
        "grim",
        "slurp",
        "wl-copy",
        "dbus-run-session",
        "wdisplays",
        "parec",
        "fastfetch",
    ] {
        let ok = found(cmd);
        println!("{}  {cmd}", if ok { "[+]" } else { "[-]" });
        if !ok
            && matches!(
                cmd,
                "Hyprland"
                    | "hyprctl"
                    | "kitty"
                    | "fish"
                    | "fc-match"
                    | "gio"
                    | "hyprlock"
                    | "hypridle"
            )
        {
            missing.push(cmd)
        }
    }
    ensure!(missing.is_empty(), "Отсутствуют: {}", missing.join(", "));
    let out = Command::new("Hyprland").arg("--version").output()?;
    let lua = modern(&String::from_utf8_lossy(&out.stdout))?;
    println!("Формат Hyprland: {}", if lua { "Lua" } else { "hyprlang" });
    crate::ui::Fonts::load(&config::Config::parse(config::DEFAULT)?.font)?;
    Ok(lua)
}
fn swap(base: &Path, stage: &Path) -> Result<()> {
    let live = base.join(ACTIVE);
    let backup = base.join(BACKUP);
    ensure!(
        !present(&backup),
        "Сохранённый профиль уже есть: {}",
        backup.display()
    );
    ensure!(!present(&live.join(MARKER)), "Nivra уже установлена");
    let had = present(&live);
    fs::write(stage.join(MARKER), if had { "backup" } else { "new" })?;
    if had {
        fs::rename(&live, &backup)?;
    }
    if let Err(e) = fs::rename(stage, &live) {
        if had {
            fs::rename(backup, live).context("Не удалось вернуть hypr.before-nivra")?
        }
        return Err(e.into());
    }
    Ok(())
}
fn restore(base: &Path) -> Result<PathBuf> {
    let live = base.join(ACTIVE);
    let backup = base.join(BACKUP);
    ensure!(!live.is_symlink(), "Ссылка вместо профиля Nivra");
    let marker = fs::read_to_string(live.join(MARKER)).context("Нет профиля Nivra")?;
    ensure!(
        marker == "new" || (marker == "backup" && present(&backup)),
        "Нет сохранённого профиля, изменения отменены"
    );
    let dest = base.join(format!(
        "hypr.nivra-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S-%f")
    ));
    ensure!(!present(&dest), "Архив существует");
    fs::rename(&live, &dest)?;
    if marker == "backup"
        && let Err(e) = fs::rename(backup, &live)
    {
        fs::rename(dest, live)?;
        return Err(e.into());
    }
    Ok(dest)
}
fn stage(dir: &Path, lua: bool) -> Result<PathBuf> {
    crate::desktop::Desktop::default().write_hypr(dir, lua)?;
    fs::write(dir.join("nivra.toml"), config::DEFAULT)?;
    fs::write(
        dir.join("hypridle.conf"),
        include_str!("../profile/hypridle.conf"),
    )?;
    fs::write(
        dir.join("hyprlock.conf"),
        include_str!("../profile/hyprlock.conf"),
    )?;
    let (name, body) = if lua {
        ("hyprland.lua", include_str!("../profile/hyprland.lua"))
    } else {
        ("hyprland.conf", include_str!("../profile/hyprland.conf"))
    };
    let path = dir.join(name);
    fs::write(&path, body)?;
    Ok(path)
}
pub fn command(key: &str) -> Result<()> {
    let base = config::base()?;
    if key == "restore" {
        let dest = restore(&base)?;
        println!(
            "Предыдущее состояние восстановлено. Профиль Nivra сохранён в {}. Перезайди в сеанс.",
            dest.display()
        );
        return Ok(());
    }
    let lua = check()?;
    if key == "doctor" {
        return Ok(());
    }
    let bin = PathBuf::from(env::var_os("HOME").context("Нет HOME")?).join(".local/bin/nivra");
    ensure!(
        bin.canonicalize().ok() == Some(env::current_exe()?),
        "Сначала установи и запусти ~/.local/bin/nivra (см. README)"
    );
    fs::create_dir_all(&base)?;
    let dir = tempfile::Builder::new()
        .prefix(".nivra-stage-")
        .tempdir_in(&base)?;
    let file = stage(dir.path(), lua)?;
    let ok = Command::new("Hyprland")
        .arg("--verify-config")
        .arg("-c")
        .arg(file)
        .status()?;
    ensure!(
        ok.success(),
        "Проверка Hyprland не пройдена. Текущий профиль оставлен на месте"
    );
    use std::os::unix::fs::PermissionsExt;
    let unit_dir = base.join("systemd/user");
    fs::create_dir_all(&unit_dir)?;
    fs::write(
        unit_dir.join("nivra-panel.service"),
        include_str!("../profile/nivra-panel.service"),
    )?;
    let start = bin.with_file_name("nivra-start");
    fs::write(&start, include_str!("../profile/nivra-start"))?;
    fs::set_permissions(start, fs::Permissions::from_mode(0o755))?;
    let _ = Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .status();
    swap(&base, dir.path())?;
    println!(
        "Установлено в {}. Перезайди в Hyprland. Откат: ~/.local/bin/nivra restore",
        base.join(ACTIVE).display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert!(!modern("Hyprland v0.54.1 built").unwrap());
        assert!(modern("Hyprland 0.55.0 built").unwrap());
        assert!(modern("unknown").is_err())
    }
    #[test]
    fn reversible() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path();
        let old = base.join("hyde");
        fs::create_dir(&old).unwrap();
        fs::write(old.join("settings"), "original").unwrap();
        std::os::unix::fs::symlink(&old, base.join(ACTIVE)).unwrap();
        let tmp = tempfile::tempdir_in(base).unwrap();
        stage(tmp.path(), true).unwrap();
        swap(base, tmp.path()).unwrap();
        assert!(base.join("hypr/hyprland.lua").is_file());
        assert!(swap(base, base).is_err());
        let archive = restore(base).unwrap();
        assert!(archive.join("nivra.toml").is_file());
        assert!(base.join(ACTIVE).is_symlink());
        assert_eq!(
            fs::read_to_string(base.join("hypr/settings")).unwrap(),
            "original"
        );
        assert!(restore(base).is_err())
    }
    #[test]
    fn new_profile() {
        let root = tempfile::tempdir().unwrap();
        let stage_dir = tempfile::tempdir_in(root.path()).unwrap();
        let legacy = stage(stage_dir.path(), false).unwrap();
        assert!(legacy.ends_with("hyprland.conf"));
        swap(root.path(), stage_dir.path()).unwrap();
        restore(root.path()).unwrap();
        assert!(!root.path().join(ACTIVE).exists());
    }
}
