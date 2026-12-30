use crate::{config::Theme, model::Model};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    io::Write,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) enum Cue {
    Start,
    ThemeChange,
    Notice,
    Attach,
    Detach,
}

// Short damped impacts. Render locally without an asset pack or audio server connection at idle.
fn pcm(theme: Theme, cue: Cue) -> Vec<u8> {
    let (pitch, decay, grain) = match theme {
        Theme::Fireside => (240., 35., 0.32),
        Theme::Sakura => (470., 24., 0.06),
        Theme::Momiji => (310., 45., 0.24),
        Theme::Momo => (365., 27., 0.09),
        Theme::Asa => (540., 36., 0.14),
        _ => (285., 21., 0.05),
    };
    let (sweep, tail, gain) = match cue {
        Cue::Start => (0.65, 1.9, 0.15),
        Cue::ThemeChange => (0.25, 1.4, 0.12),
        Cue::Notice => (-0.24, 1., 0.14),
        Cue::Attach => (0.92, 0.92, 0.16),
        Cue::Detach => (-0.58, 1.1, 0.14),
    };
    let mut noise = 17u32;
    let mut phase = 0f32;
    let mut out = Vec::new();
    for i in 0..19200 {
        let t = i as f32 / 48000.;
        noise = noise.wrapping_mul(1664525).wrapping_add(1013904223);
        let dust = noise as i32 as f32 / i32::MAX as f32;
        phase += std::f32::consts::TAU * pitch * (1. + sweep * (1. - (-35. * t).exp())) / 48000.;
        let env = (t * 400.).min(1.) * (-decay * t / tail).exp() * ((0.4 - t) * 100.).min(1.);
        let sample = env
            * gain
            * (phase.sin() + grain * dust * (-110. * t).exp() + 0.16 * (1.68 * phase).sin());
        out.extend_from_slice(&((sample * 32767.) as i16).to_le_bytes());
    }
    out
}
fn devices() -> Option<BTreeSet<OsString>> {
    Some(
        std::fs::read_dir("/sys/bus/usb/devices")
            .ok()?
            .flatten()
            .map(|e| e.file_name())
            .filter(|s| {
                let s = s.to_string_lossy();
                s.contains('-') && !s.contains(':')
            })
            .collect(),
    )
}
pub(super) struct Sounds {
    last: Option<Instant>,
    scan: Instant,
    usb: Option<BTreeSet<OsString>>,
}
impl Sounds {
    pub(super) fn new(m: &Model) -> Self {
        let mut s = Self {
            last: None,
            scan: Instant::now(),
            usb: devices(),
        };
        if !crate::dev::active() && first_login() {
            let path = crate::services::walls::library().with_file_name("login.mp3");
            if path.is_file() && m.desktop.sounds && !m.dnd {
                s.last = Some(Instant::now());
                std::thread::spawn(move || {
                    let result = Command::new("ffmpeg")
                        .args([
                            "-nostdin",
                            "-v",
                            "error",
                            "-protocol_whitelist",
                            "file",
                            "-i",
                        ])
                        .arg(path)
                        .args([
                            "-vn",
                            "-t",
                            "10",
                            "-af",
                            "volume=0.28,afade=t=in:d=0.35,afade=t=out:st=8:d=2",
                            "-ac",
                            "1",
                            "-ar",
                            "48000",
                            "-f",
                            "s16le",
                            "pipe:1",
                        ])
                        .output();
                    match result {
                        Ok(data) if data.status.success() && !data.stdout.is_empty() => {
                            output(data.stdout)
                        }
                        _ => eprintln!("Nivra: проверь ffmpeg и login.mp3"),
                    }
                });
            } else {
                s.play(m, Cue::Start);
            }
        }
        s
    }
    pub(super) fn poll(&mut self, m: &Model) {
        if self.scan.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.scan = Instant::now();
        if !m.desktop.sounds || m.dnd {
            self.usb = None;
            return;
        }
        let Some(now) = devices() else { return };
        if let Some(old) = self.usb.replace(now.clone()) {
            if now.len() > old.len() {
                self.play(m, Cue::Attach)
            } else if now.len() < old.len() {
                self.play(m, Cue::Detach)
            }
        }
    }
    pub(super) fn play(&mut self, m: &Model, cue: Cue) {
        if m.dnd
            || !m.desktop.sounds
            || crate::dev::active()
            || self
                .last
                .is_some_and(|t| t.elapsed() < Duration::from_millis(450))
        {
            return;
        }
        self.last = Some(Instant::now());
        let theme = m.config.theme;
        std::thread::spawn(move || output(pcm(theme, cue)));
    }
}
fn first_login() -> bool {
    let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") else {
        return true;
    };
    let session = std::env::var("HYPRLAND_INSTANCE_SIGNATURE")
        .or_else(|_| std::env::var("XDG_SESSION_ID"))
        .unwrap_or_default();
    let id: String = session
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(120)
        .collect();
    let file = std::path::PathBuf::from(dir).join(format!("nivra-login-{id}"));
    !matches!(std::fs::File::create_new(file), Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists)
}
fn output(bytes: Vec<u8>) {
    let mut child = Command::new("pw-play")
        .args(["--format=s16", "--rate=48000", "--channels=1", "-"])
        .stdin(Stdio::piped())
        .spawn()
        .or_else(|_| {
            Command::new("paplay")
                .args(["--raw", "--format=s16le", "--rate=48000", "--channels=1"])
                .stdin(Stdio::piped())
                .spawn()
        });
    if let Ok(ref mut player) = child {
        if let Some(mut pipe) = player.stdin.take() {
            let _ = pipe.write_all(&bytes);
        }
        let _ = player.wait();
    }
}
#[test]
fn impacts_are_quiet_and_distinct() {
    let mut variants = BTreeSet::new();
    for theme in Theme::STYLES {
        for cue in [
            Cue::Start,
            Cue::ThemeChange,
            Cue::Notice,
            Cue::Attach,
            Cue::Detach,
        ] {
            let bytes = pcm(theme, cue);
            assert!(
                bytes
                    .chunks_exact(2)
                    .all(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs() < 8500)
            );
            assert!(variants.insert(bytes));
        }
    }
}
