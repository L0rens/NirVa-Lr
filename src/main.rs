mod calc;
mod config;
mod controller;
mod install;
mod model;
mod services;
mod ui;
mod wayland;
use anyhow::{Result, bail};
fn main() -> Result<()> {
    let key = std::env::args().nth(1).unwrap_or_default();
    match key.as_str() {
        "scratch" => services::system::scratch(),
        "wallpaper" => services::walls::cli(),
        "doctor" | "install" | "restore" => install::command(&key),
        "run" => wayland::run(),
        "examples" => ui::examples::examples(),
        "shot" | "area" => services::screenshot(key == "area"),
        "windows" | "hud" | "focus" | "dashboard" | "media" | "performance" | "workspaces"
        | "keys" | "calc" | "wallpapers" | "launcher" | "control" | "calendar" | "power"
        | "history" | "theme" | "dnd" | "reload" | "close" | "louder" | "quieter" | "mute"
        | "mic" | "brighter" | "dimmer" | "play" | "prev" | "next" => services::send(&key),
        "" | "--help" | "-h" => {
            println!(
                "Nivra   {}\nnivra doctor | install | restore\nnivra wallpaper add FILE... | list | reset\nnivra run | wallpapers | launcher | control | calendar | history | power | close\nnivra dashboard | media | performance | workspaces | windows | hud | focus | scratch\nnivra theme | reload | dnd | louder | quieter | mute | mic | brighter | dimmer | play | prev | next | shot | area",
                env!("CARGO_PKG_VERSION")
            );
            Ok(())
        }
        _ => bail!("Неизвестная команда. См. nivra --help"),
    }
}
