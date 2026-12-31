mod calc;
mod config;
mod controller;
mod desktop;
mod dev;
mod fetch;
mod install;
mod model;
mod motion;
mod services;
mod terminal;
mod ui;
mod wayland;
use anyhow::{Result, bail};
fn main() -> Result<()> {
    let key = std::env::args().nth(1).unwrap_or_default();
    match key.as_str() {
        "mixer" => {
            if dev::isolated() {
                bail!("Запусти nivra dev --devices");
            }
            use std::os::unix::process::CommandExt;
            let c = config::Config::load()?;
            let mut cmd = std::process::Command::new("/usr/bin/python3");
            if let Some(rt) = std::env::var_os("NIVRA_DEVICE_RUNTIME") {
                cmd.env(
                    "PULSE_SERVER",
                    std::path::PathBuf::from(rt).join("pulse/native"),
                );
            }
            let err = cmd
                .args(["-I", "-c", include_str!("mixer.py"), c.theme.name()])
                .args(config::Theme::STYLES.map(|t| {
                    let mut colors = t.colors().to_vec();
                    colors.push(t.tint(c.rail.tint));
                    format!(
                        "{} {}",
                        t.name(),
                        colors
                            .iter()
                            .map(|x| format!("#{x:06x}"))
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                }))
                .exec();
            Err(err.into())
        }
        "test-login" => controller::login_sound(),
        "dev" => dev::run(),
        "install" | "restore" if dev::active() => bail!("Установка отключена в режиме dev"),
        "theme" if std::env::args().nth(2).is_some() => {
            services::walls::select(&std::env::args().nth(2).unwrap())?;
            let _ = services::send("reload");
            Ok(())
        }
        "shell" => terminal::shell(),
        "kitty-sync" => {
            let c = config::Config::load()?;
            terminal::sync(c.theme, c.theme.tint(c.rail.tint), true)
        }
        "terminal" => terminal::launch(),
        "scratch" => services::system::scratch(),
        "wallpaper" => services::walls::cli(),
        "doctor" | "install" | "restore" => install::command(&key),
        "ping" => services::send("ping"),
        "run" => wayland::run(),
        "examples" => ui::examples::examples(),
        "shot" | "area" => services::screenshot(key == "area"),
        "tray" | "files" | "windows" | "hud" | "focus" | "settings" | "panel" | "dashboard"
        | "media" | "performance" | "workspaces" | "tour" | "keys" | "calc" | "wallpapers"
        | "launcher" | "control" | "calendar" | "power" | "history" | "themes" | "theme"
        | "dnd" | "reload" | "close" | "louder" | "quieter" | "mute" | "mic" | "brighter"
        | "dimmer" | "play" | "prev" | "next" => services::send(&key),
        "" | "--help" | "-h" => {
            println!(
                "Nivra   {}\nnivra dev [1280x720 | 1920x1080 | --2k | --4k] [--sway] [--devices]\nnivra doctor | install | restore\nnivra wallpaper add FILE... | list | reset\nnivra run | mixer | tray | files | terminal | wallpapers | launcher | control | calendar | history | power | close\nnivra tour | settings | panel | keys | dashboard | media | performance | workspaces | windows | hud | focus | scratch\nnivra themes | theme | reload | dnd | louder | quieter | mute | mic | brighter | dimmer | play | prev | next | shot | area",
                env!("CARGO_PKG_VERSION")
            );
            Ok(())
        }
        _ => bail!("Неизвестная команда. См. nivra --help"),
    }
}
