use crate::config::{Config, Theme};
use anyhow::Result;
use std::process::Command;

fn options(theme: Theme) -> Vec<String> {
    let t = if Theme::STYLES.contains(&theme) {
        theme
    } else {
        Theme::Sumire
    };
    let [base, raised, text, muted, ink, line] = t.colors();
    let accent = t.accent();
    let dark = matches!(t, Theme::Sumire | Theme::Momo);
    let bg = match t {
        Theme::Sumire => 0x1c1725,
        Theme::Momo => 0x271e22,
        _ => base,
    };
    let (red, green, gold, blue, cyan) = if dark {
        (0xff939e, 0xb6dfb4, 0xf5cd93, 0xaecbff, 0x93d9d3)
    } else {
        (0xa32c40, 0x366446, 0x8c5518, 0x335493, 0x196563)
    };
    let colors = [
        if dark { raised } else { text },
        red,
        green,
        gold,
        blue,
        accent,
        cyan,
        if dark { text } else { muted },
        muted,
        red,
        green,
        gold,
        blue,
        accent,
        cyan,
        if dark { 0xffffff } else { 0x221b22 },
    ];
    let mut opts = vec![
        "font_size=12.0".into(),
        "window_padding_width=16 20".into(),
        "cursor_shape=beam".into(),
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
        "background_opacity=0.97".into(),
    ];
    for (name, v) in [
        ("background", bg),
        ("foreground", text),
        ("cursor", accent),
        ("cursor_text_color", ink),
        ("selection_background", accent),
        ("selection_foreground", ink),
        ("active_tab_background", accent),
        ("active_tab_foreground", ink),
        ("inactive_tab_background", raised),
        ("inactive_tab_foreground", muted),
        ("active_border_color", accent),
        ("inactive_border_color", line),
        ("url_color", cyan),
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
    for opt in options(Config::load()?.theme) {
        cmd.arg("-o").arg(opt);
    }
    cmd.args(["fish", "-C", include_str!("../profile/prompt.fish")]);
    Ok(cmd)
}
pub fn launch() -> Result<()> {
    use std::os::unix::process::CommandExt;
    Err(command(false)?.exec().into())
}
#[test]
fn palettes() {
    for t in Theme::STYLES {
        let opts = options(t);
        assert!(opts.contains(&format!("cursor=#{:06x}", t.accent())));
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
