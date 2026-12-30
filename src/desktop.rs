use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{env, fs, io::Write, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Desktop {
    pub inner: u8,
    pub outer: u8,
    pub border: u8,
    pub radius: u8,
    pub resize: bool,
    pub preserve: bool,
    pub follow: bool,
    pub flat: bool,
    pub natural: bool,
    pub tap: bool,
    pub typing: bool,
    pub repeat: u8,
    pub delay: u16,
    pub motion: u8,
    pub blur: bool,
    pub shadows: bool,
    pub opacity: u8,
    pub spectrum: bool,
    pub previews: bool,
    pub quiet: bool,
    pub sounds: bool,
    pub ambient: bool,
}
impl Default for Desktop {
    fn default() -> Self {
        Self {
            inner: 4,
            outer: 8,
            border: 2,
            radius: 12,
            resize: true,
            preserve: true,
            follow: true,
            flat: false,
            natural: true,
            tap: true,
            typing: true,
            repeat: 35,
            delay: 250,
            motion: 1,
            blur: true,
            shadows: true,
            opacity: 100,
            spectrum: true,
            previews: true,
            quiet: false,
            sounds: true,
            ambient: true,
        }
    }
}
fn atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().context("Нет каталога")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.persist(path)?;
    Ok(())
}
impl Desktop {
    pub fn load(dir: &Path) -> Self {
        fs::read(dir.join("nivra-desktop.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<Self>(&b).ok())
            .filter(|s| s.valid())
            .unwrap_or_default()
    }
    fn valid(&self) -> bool {
        self.inner <= 20
            && self.outer <= 36
            && self.radius <= 30
            && self.border <= 6
            && self.motion <= 2
            && (60..=100).contains(&self.opacity)
            && (10..=60).contains(&self.repeat)
            && (150..=650).contains(&self.delay)
    }
    pub fn seconds(self) -> f32 {
        match self.motion {
            0 => 0.,
            1 => 0.15,
            _ => 0.25,
        }
    }
    pub fn hypr(self, lua: bool) -> String {
        let Self {
            inner,
            outer,
            border,
            radius,
            resize,
            preserve,
            follow,
            flat,
            natural,
            tap,
            typing,
            repeat,
            delay,
            motion,
            blur,
            shadows,
            opacity,
            ..
        } = self;
        let focus = u8::from(follow);
        let accel = if flat { "flat" } else { "adaptive" };
        let alpha = f32::from(opacity) / 100.;
        let anim = motion != 0;
        let mut s = if lua {
            format!(
                r#"hl.config({{
 general = {{ gaps_in={inner}, gaps_out={outer}, border_size={border}, resize_on_border={resize} }},
 dwindle = {{ preserve_split={preserve} }},
 decoration = {{ rounding={radius}, inactive_opacity={alpha:.2}, blur={{enabled={blur}, size=3, passes=2, new_optimizations=true}}, shadow={{enabled={shadows}}} }},
 input = {{ follow_mouse={focus}, accel_profile="{accel}", repeat_rate={repeat}, repeat_delay={delay},
 touchpad={{ natural_scroll={natural}, tap_to_click={tap}, disable_while_typing={typing} }} }},
 animations = {{ enabled={anim} }},
}})
"#
            )
        } else {
            format!(
                r#"general:gaps_in = {inner}
general:gaps_out = {outer}
general:border_size = {border}
general:resize_on_border = {resize}
dwindle:preserve_split = {preserve}
decoration:rounding = {radius}
decoration:inactive_opacity = {alpha:.2}
decoration:blur:enabled = {blur}
decoration:blur:size = 3
decoration:blur:passes = 2
decoration:blur:new_optimizations = true
decoration:shadow:enabled = {shadows}
input:follow_mouse = {focus}
input:accel_profile = {accel}
input:repeat_rate = {repeat}
input:repeat_delay = {delay}
input:touchpad:natural_scroll = {natural}
input:touchpad:tap-to-click = {tap}
input:touchpad:disable_while_typing = {typing}
animations:enabled = {anim}
"#
            )
        };
        if anim {
            // Hyprland uses tenths of a second. Keep closing and focus changes short.
            let fast = [
                ("windows", 2.0, "nivra", "popin 96%"),
                ("workspaces", 1.7, "nivra", "slide"),
                ("layers", 1.2, "nivra", "fade"),
                ("specialWorkspace", 1.9, "nivra", "slidevert"),
            ];
            let smooth = [
                ("windows", 2.4, "nivra", "popin 97%"),
                ("windowsIn", 2.4, "nivra", "popin 97%"),
                ("windowsOut", 1.6, "nivra", "popin 98%"),
                ("windowsMove", 2.0, "nivraGlide", ""),
                ("workspaces", 2.8, "nivraGlide", "slide"),
                ("specialWorkspace", 2.4, "nivraGlide", "slidevert"),
                ("layers", 1.2, "nivra", "fade"),
                ("fadeIn", 1.6, "nivra", ""),
                ("fadeOut", 1.6, "nivra", ""),
                ("border", 1.6, "nivra", ""),
            ];
            let rules = if motion == 2 {
                s += if lua {
                    "hl.curve(\"nivraGlide\", { type = \"bezier\", points = {{0.22, 0.62}, {0.24, 1}} })\n"
                } else {
                    "bezier = nivraGlide, 0.22, 0.62, 0.24, 1\n"
                };
                smooth.as_slice()
            } else {
                fast.as_slice()
            };
            for &(leaf, speed, curve, style) in rules {
                if lua {
                    let suffix = if style.is_empty() {
                        String::new()
                    } else {
                        format!(",style=\"{style}\"")
                    };
                    s += &format!(
                        "hl.animation({{leaf=\"{leaf}\",enabled=true,speed={speed:.1},bezier=\"{curve}\"{suffix}}})\n"
                    );
                } else {
                    let suffix = if style.is_empty() {
                        String::new()
                    } else {
                        format!(", {style}")
                    };
                    s += &format!("animation = {leaf}, 1, {speed:.1}, {curve}{suffix}\n");
                }
            }
        }
        s
    }
    pub fn write_hypr(self, dir: &Path, lua: bool) -> Result<()> {
        atomic(
            &dir.join(if lua {
                "nivra_desktop.lua"
            } else {
                "nivra_desktop.conf"
            }),
            self.hypr(lua).as_bytes(),
        )
    }
    pub fn sway(self) -> String {
        format!(
            "gaps inner {}\ngaps outer {}\ndefault_border pixel {}\nfocus_follows_mouse {}\ninput type:keyboard repeat_rate {}\ninput type:keyboard repeat_delay {}\n",
            self.inner,
            self.outer,
            self.border,
            if self.follow { "yes" } else { "no" },
            self.repeat,
            self.delay
        )
    }
    pub fn save(self) -> Result<Option<&'static str>> {
        ensure!(self.valid(), "Значение вне диапазона");
        let base = crate::config::base()?.join("hypr");
        let dir = if crate::dev::active() {
            env::var_os("XDG_RUNTIME_DIR")
                .map(std::path::PathBuf::from)
                .context("Нет runtime")?
        } else {
            base.clone()
        };
        let mut backend = None;
        for (lua, name, marker) in [
            (true, "hyprland.lua", "require(\"nivra_desktop\")"),
            (false, "hyprland.conf", "source = ./nivra_desktop.conf"),
        ] {
            if fs::read_to_string(dir.join(name))
                .is_ok_and(|s| s.lines().any(|l| l.trim() == marker))
            {
                self.write_hypr(&dir, lua)?;
                backend = Some("hyprctl");
                break;
            }
        }
        if crate::dev::active()
            && dir.join("sway.conf").is_file()
            && env::var_os("SWAYSOCK").is_some()
        {
            atomic(&dir.join("nivra-sway.conf"), self.sway().as_bytes())?;
            backend = Some("swaymsg");
        }
        atomic(
            &base.join("nivra-desktop.json"),
            &serde_json::to_vec_pretty(&self)?,
        )?;
        Ok(backend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_formats() {
        let d = Desktop {
            inner: 9,
            motion: 0,
            natural: false,
            ..Default::default()
        };
        for lua in [false, true] {
            let text = d.hypr(lua).replace(' ', "");
            assert!(text.contains("gaps_in=9") && text.contains("natural_scroll=false"));
            assert!(!text.contains("popin"));
        }
        assert!(d.sway().contains("gaps inner 9"));
    }
    #[test]
    fn smooth_profile() {
        for lua in [true, false] {
            let smooth = Desktop {
                motion: 2,
                ..Default::default()
            }
            .hypr(lua);
            assert!(smooth.find("nivraGlide").unwrap() < smooth.find("windowsMove").unwrap());
            for leaf in [
                "windowsIn",
                "windowsOut",
                "windowsMove",
                "workspaces",
                "border",
                "fadeOut",
            ] {
                assert!(smooth.lines().any(|line| line.contains(leaf)));
            }
            assert!(!smooth.contains("style=\"\""));
            assert!(!Desktop::default().hypr(lua).contains("nivraGlide"));
        }
    }
    #[test]
    fn persisted() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("nivra-desktop.json");
        atomic(&p, br#"{"radius":6}"#).unwrap();
        assert_eq!(Desktop::load(d.path()).radius, 6);
        atomic(&p, br#"{"motion":9}"#).unwrap();
        assert_eq!(Desktop::load(d.path()), Desktop::default());
    }
}
