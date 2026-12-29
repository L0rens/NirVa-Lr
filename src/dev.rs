// The parent compositor stays reachable only as the Wayland backend.
// This separates desktop settings, not the user's filesystem permissions.
use crate::{
    config, install,
    services::{Event, Tx},
};
use anyhow::{Context, Result, ensure};
use std::{
    env, fs,
    os::unix::fs::{FileTypeExt, symlink},
    path::PathBuf,
    process::Command,
    thread,
    time::Duration,
};

pub fn active() -> bool {
    env::var_os("NIVRA_DEV").is_some()
}

fn seed_walls(src: &std::path::Path, dst: &std::path::Path) -> Result<()> {
    seed_pack(src, dst, "jpg", ".jpg")?;
    seed_pack(src, dst, "png", ".png")
}
fn seed_pack(src: &std::path::Path, dst: &std::path::Path, ext: &str, suffix: &str) -> Result<()> {
    for theme in config::Theme::STYLES {
        let name = format!("{}.{ext}", theme.name());
        let file = src.join(&name);
        let target = dst.join(format!("{}{suffix}", theme.name()));
        if target.symlink_metadata().is_ok() || !file.is_file() {
            continue;
        }
        fs::create_dir_all(dst)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dst)?;
        std::io::copy(&mut fs::File::open(file)?, &mut tmp)?;
        tmp.persist_noclobber(target)?;
    }
    Ok(())
}

#[test]
fn seed_preserves_existing_wall() {
    let d = tempfile::tempdir().unwrap();
    let dst = d.path().join("dev");
    let file = d.path().join("Sumire.jpg");
    fs::write(&file, b"one").unwrap();
    seed_walls(d.path(), &dst).unwrap();
    fs::write(file, b"two").unwrap();
    seed_walls(d.path(), &dst).unwrap();
    assert_eq!(fs::read(dst.join("Sumire.jpg")).unwrap(), b"one");
}

fn profile(lua: bool, size: &str) -> String {
    let source = if lua {
        include_str!("../profile/hyprland.lua")
    } else {
        include_str!("../profile/hyprland.conf")
    };
    let mut s = source
        .lines()
        .filter(|l| {
            !["hypridle", "hyprlock", "systemctl"]
                .iter()
                .any(|x| l.contains(x))
        })
        .collect::<Vec<_>>()
        .join("\n")
        .replace("preferred", size)
        .replace(",auto,auto", ",auto,1")
        .replace("scale = \"auto\"", "scale = 1")
        .replace("~/.local/bin/nivra", "nivra");
    for (key, cmd) in [
        ("F2", "nivra settings"),
        ("F3", "nivra workspaces"),
        ("F4", "nivra panel"),
        ("F6", "nivra terminal"),
        ("F7", "nivra tour"),
        ("F8", "nivra launcher"),
        ("F9", "nivra dashboard"),
    ] {
        if lua {
            s += &format!("\nexec(\"{key}\", \"{cmd}\")");
        } else {
            s += &format!("\nbind = , {key}, exec, {cmd}");
        }
    }
    for i in 1..=10 {
        let digit = i % 10;
        if lua {
            s += &format!(
                "\nhl.bind(\"CTRL + ALT + {digit}\", hl.dsp.focus({{ workspace = {i} }}))"
            );
        } else {
            s += &format!("\nbind = CTRL ALT, {digit}, workspace, {i}");
        }
    }
    s.push_str(if lua {
        "\nhl.bind(\"F5\", hl.dsp.exit())\n"
    } else {
        "\nbind = , F5, exit,\n"
    });
    s
}
pub fn run() -> Result<()> {
    let mut size = "1920x1080";
    let mut sway = false;
    let mut devices = false;
    for arg in env::args().skip(2) {
        match arg.as_str() {
            "--sway" => sway = true,
            "--devices" => devices = true,
            "--4k" | "3840x2160" => size = "3840x2160",
            "--2k" | "2560x1440" => size = "2560x1440",
            "1280x720" => size = "1280x720",
            "1920x1080" => size = "1920x1080",
            _ => {
                anyhow::bail!("nivra dev [1280x720 | 1920x1080 | --2k | --4k] [--sway] [--devices]")
            }
        }
    }
    ensure!(!active(), "Окно разработки уже открыто");
    let runtime =
        PathBuf::from(env::var_os("XDG_RUNTIME_DIR").context("Запусти из сеанса Wayland")?);
    let display = runtime.join(env::var_os("WAYLAND_DISPLAY").context("Открой терминал в HyDE")?);
    ensure!(
        display.is_absolute() && display.metadata()?.file_type().is_socket(),
        "Нет сокета Wayland"
    );
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or(PathBuf::from(env::var_os("HOME").context("Нет HOME")?).join(".local/state"))
        .join("nivra/dev");
    fs::create_dir_all(&state)?;
    let _lock = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(state.join("lock"))?;
    _lock.try_lock().context("Уже запущен nivra dev")?;
    let home = state.join("home");
    let walls = home.join(".local/share/nivra/wallpapers");
    let root = env::current_dir()?;
    seed_pack(&root.join("Nivra-4K"), &walls, "png", "-4k.png")?;
    seed_pack(&root.join("Nivra-2K"), &walls, "png", "-2k.png")?;
    seed_walls(&root.join("Nivra-QHD"), &walls)?;
    seed_walls(&root.join("Nivra-Walls"), &walls)?;
    seed_walls(&crate::services::walls::library(), &walls)?;
    crate::services::walls::unpack(&walls)?;
    if !config::Theme::STYLES
        .iter()
        .any(|t| crate::services::walls::preset_image(&walls, *t, size == "3840x2160").is_some())
    {
        eprintln!(
            "Нет фоновых изображений тем. Распакуй Nivra-4K, Nivra-2K или Nivra-Walls рядом с Cargo.toml и запусти dev заново."
        );
    }
    let conf = home.join(".config/hypr");
    fs::create_dir_all(&conf)?;
    let toml = conf.join("nivra.toml");
    if !toml.exists() {
        fs::write(&toml, config::DEFAULT)?;
    }
    let private = tempfile::Builder::new()
        .prefix("nv-")
        .tempdir_in(&runtime)?;
    let dir = private.path();
    symlink(env::current_exe()?, dir.join("nivra"))?;
    symlink(&display, dir.join("parent-wayland"))?;
    let mut paths = vec![dir.to_owned()];
    paths.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
    let mut cmd = Command::new("dbus-run-session");
    cmd.arg("--");
    let desktop = crate::desktop::Desktop::load(&conf);
    if sway {
        fs::write(dir.join("nivra-sway.conf"), desktop.sway())?;
        let cfg = dir.join("sway.conf");
        let keys = (1..=10)
            .map(|i| format!("bindsym Ctrl+Mod1+{} workspace number {i}\n", i % 10))
            .collect::<String>();
        fs::write(
            &cfg,
            format!(
                "output * mode {size}\ninclude nivra-sway.conf\nfloating_modifier Ctrl\nbindsym Ctrl+w floating toggle\nbindsym F2 exec nivra settings\n{keys}exec nivra run\nbindsym F3 exec nivra workspaces\nbindsym F4 exec nivra panel\nbindsym F6 exec nivra terminal\nbindsym F7 exec nivra tour\nbindsym F8 exec nivra launcher\nbindsym F9 exec nivra dashboard\nbindsym F5 exit\n"
            ),
        )?;
        cmd.args(["sway", "-c"])
            .arg(cfg)
            .env("WLR_BACKENDS", "wayland")
            .env("WLR_WL_OUTPUTS", "1");
    } else {
        let version = Command::new("Hyprland")
            .arg("--version")
            .output()
            .context("Не найден Hyprland. Для Sway есть nivra dev --sway")?;
        let lua = install::modern(&String::from_utf8_lossy(&version.stdout))?;
        cmd.env("NIVRA_LUA", if lua { "1" } else { "0" });
        let cfg = dir.join(if lua { "hyprland.lua" } else { "hyprland.conf" });
        desktop.write_hypr(dir, lua)?;
        fs::write(&cfg, profile(lua, size))?;
        cmd.args(["Hyprland", "--config"])
            .arg(cfg)
            .env("AQ_BACKENDS", "wayland")
            .env("HYPRLAND_NO_SD_VARS", "1")
            .env("HYPRLAND_NO_SD_NOTIFY", "1");
    }
    for k in [
        "DISPLAY",
        "HYPRLAND_INSTANCE_SIGNATURE",
        "SWAYSOCK",
        "I3SOCK",
        "WAYLAND_SOCKET",
        "DBUS_SESSION_BUS_ADDRESS",
        "DBUS_STARTER_ADDRESS",
        "XDG_SEAT",
        "XDG_VTNR",
        "XDG_SESSION_ID",
        "NOTIFY_SOCKET",
        "PULSE_SERVER",
        "PIPEWIRE_REMOTE",
        "KITTY_LISTEN_ON",
        "UWSM_ID",
    ] {
        cmd.env_remove(k);
    }
    cmd.env_remove("NIVRA_DEVICE_RUNTIME")
        .env_remove("NIVRA_PLAYER_BUS");
    if devices {
        cmd.env("NIVRA_DEVICE_RUNTIME", &runtime);
        if let Some(bus) = env::var_os("DBUS_SESSION_BUS_ADDRESS") {
            cmd.env("NIVRA_PLAYER_BUS", bus);
        }
        eprintln!("Управление звуком, микрофоном, яркостью и плеером основной сессии включено");
    }
    let log = state.join("session.log");
    let out = fs::File::create(&log)?;
    println!(
        "Nivra dev · {size}   F2 Настройки   F3 Столы   F4 Панель   F6 Kitty   F7 Обучение   F8 Поиск   F9 Обзор\nНастройки: {}\nЛог: {}\nВыйти: F5 внутри окна",
        toml.display(),
        log.display()
    );
    let status = cmd
        .current_dir(&home)
        .env("NIVRA_DEV", "1")
        .env("NIVRA_DEV_SIZE", size)
        .env("PATH", env::join_paths(paths)?)
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", dir)
        .env("WAYLAND_DISPLAY", "parent-wayland")
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .stdout(out.try_clone()?)
        .stderr(out)
        .status()
        .context("Не удалось запустить dbus-run-session")?;
    ensure!(
        status.success(),
        "Ошибка запуска ({status}). Подробности в {}",
        log.display()
    );
    Ok(())
}

pub fn watch(tx: Tx) -> Result<()> {
    let file = config::base()?.join("hypr/nivra.toml");
    thread::spawn(move || {
        let mut old = fs::read(&file).ok();
        loop {
            thread::sleep(Duration::from_millis(650));
            let new = fs::read(&file).ok();
            if new.is_some() && old != new {
                old = new;
                if tx.send(Event::Cmd("reload".into())).is_err() {
                    break;
                }
            }
        }
    });
    Ok(())
}
#[test]
fn nested_profiles() {
    for lua in [false, true] {
        let p = profile(lua, "2560x1440");
        let bindings = if lua {
            [
                "CTRL + W",
                "CTRL + mouse:272",
                "CTRL + mouse:273",
                "CTRL + ALT + W",
            ]
        } else {
            [
                "CTRL, W, togglefloating",
                "CTRL, mouse:272",
                "CTRL, mouse:273",
                "CTRL ALT, W, sendshortcut",
            ]
        };
        for binding in bindings {
            assert!(p.contains(binding), "{binding}");
        }
        for bad in [
            "hypridle",
            "hyprlock",
            "systemctl",
            "~/.local/bin",
            "preferred",
        ] {
            assert!(!p.contains(bad));
        }
        for required in ["2560x1440", "F3", "F4", "F7", "F5", "nivra", "CTRL", "ALT"] {
            assert!(p.contains(required));
        }
    }
}

pub fn isolated() -> bool {
    active() && env::var_os("NIVRA_DEVICE_RUNTIME").is_none()
}

pub fn device_command(bin: &str) -> Command {
    let mut cmd = Command::new(bin);
    if active()
        && let Some(runtime) = env::var_os("NIVRA_DEVICE_RUNTIME")
    {
        route(&mut cmd, bin, runtime, env::var_os("NIVRA_PLAYER_BUS"));
    }
    cmd
}

fn route(
    cmd: &mut Command,
    bin: &str,
    runtime: std::ffi::OsString,
    bus: Option<std::ffi::OsString>,
) {
    match bin {
        "playerctl" => {
            if let Some(bus) = bus {
                cmd.env("DBUS_SESSION_BUS_ADDRESS", bus);
            }
        }
        "pactl" | "wpctl" | "parec" | "pavucontrol" | "kitty" | "cava" => {
            cmd.env("PIPEWIRE_RUNTIME_DIR", &runtime)
                .env("PULSE_SERVER", PathBuf::from(runtime).join("pulse/native"));
        }
        _ => {}
    }
}

#[test]
fn route_only_selected_clients() {
    for bin in [
        "playerctl",
        "wpctl",
        "parec",
        "pavucontrol",
        "kitty",
        "cava",
        "gio",
        "hyprctl",
    ] {
        let mut cmd = Command::new(bin);
        route(
            &mut cmd,
            bin,
            "/run/test".into(),
            Some("unix:path=/test".into()),
        );
        let vars: std::collections::BTreeMap<_, _> = cmd
            .get_envs()
            .map(|(k, v)| (k.to_str().unwrap(), v.unwrap().to_str().unwrap()))
            .collect();
        match bin {
            "playerctl" => {
                assert_eq!(vars.len(), 1);
                assert_eq!(vars["DBUS_SESSION_BUS_ADDRESS"], "unix:path=/test");
            }
            "pactl" | "wpctl" | "parec" | "pavucontrol" | "kitty" | "cava" => {
                assert_eq!(vars.len(), 2);
                assert_eq!(vars["PULSE_SERVER"], "/run/test/pulse/native");
                assert_eq!(vars["PIPEWIRE_RUNTIME_DIR"], "/run/test");
            }
            _ => assert!(vars.is_empty()),
        }
    }
}
