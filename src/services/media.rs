use super::{Event, Tx, walls};
use std::{
    io::Read,
    path::Path,
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use tiny_skia::Pixmap;

#[derive(Default)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub player: String,
    pub playing: bool,
    pub position: f32,
    pub duration: f32,
    pub art: Option<Arc<Pixmap>>,
}
pub struct Monitor(Arc<AtomicBool>, Arc<AtomicBool>);
impl Monitor {
    pub fn set(&self, v: bool, metadata: bool) {
        self.1.store(v || metadata, Ordering::Relaxed);
        self.0.store(v, Ordering::Relaxed)
    }
}
fn decode_path(uri: &str) -> Option<String> {
    let mut chars = uri.strip_prefix("file://")?.bytes();
    let mut bytes = vec![];
    while let Some(c) = chars.next() {
        if c == b'%' {
            let nibble = |b: u8| (b as char).to_digit(16);
            bytes.push((nibble(chars.next()?)? * 16 + nibble(chars.next()?)?) as u8)
        } else {
            bytes.push(c)
        }
    }
    String::from_utf8(bytes).ok().filter(|p| p.starts_with('/'))
}
fn current(cache: &mut (String, Option<Arc<Pixmap>>)) -> Option<Track> {
    let fmt = "{{title}}\t{{artist}}\t{{playerName}}\t{{status}}\t{{position}}\t{{mpris:length}}\t{{mpris:artUrl}}";
    let out = command("playerctl")
        .args(["metadata", "--format", fmt])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&out.stdout);
    let mut parts = line.trim_end_matches('\n').split('\t');
    let seconds = |v: &str| v.parse::<f32>().unwrap_or_default() / 1e6;
    let mut track = Track {
        title: parts.next()?.into(),
        artist: parts.next()?.into(),
        player: parts.next()?.into(),
        playing: parts.next()? == "Playing",
        position: seconds(parts.next()?),
        duration: seconds(parts.next()?),
        art: None,
    };
    let uri = parts.next().unwrap_or_default();
    if cache.0 != uri {
        cache.0 = uri.to_owned();
        cache.1 = decode_path(uri)
            .and_then(|path| walls::cover(Path::new(&path)).ok())
            .map(Arc::new);
    }
    track.art = cache.1.clone();
    Some(track)
}
fn bands(buf: &[u8]) -> [f32; 32] {
    // Goertzel analysis of the current output block. Audio is never stored.
    let mut output = [0.; 32];
    for (i, v) in output.iter_mut().enumerate() {
        let hz = 65. * 105f32.powf(i as f32 / 31.);
        let k = 2. * (std::f32::consts::TAU * hz / 16000.).cos();
        let (mut a, mut b) = (0., 0.);
        for [lo, hi] in buf.as_chunks::<2>().0 {
            let sample = i16::from_le_bytes([*lo, *hi]) as f32 / 32768.;
            (a, b) = (sample + k * a - b, a)
        }
        let power = (a * a + b * b - k * a * b).max(0.);
        *v = (power.ln_1p() / 10.).min(1.)
    }
    output
}
pub fn start(tx: Tx) -> Monitor {
    let flag = Arc::new(AtomicBool::new(false));
    let watch = flag.clone();
    let meter = tx.clone();
    thread::spawn(move || {
        loop {
            if !watch.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(120));
                continue;
            }
            // Only the output monitor is selected. Never fall back to the default input.
            if let Ok(mut child) = crate::dev::device_command("parec")
                .args([
                    "--device=@DEFAULT_MONITOR@",
                    "--raw",
                    "--channels=1",
                    "--format=s16le",
                    "--rate=16000",
                    "--latency-msec=32",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            {
                let mut pipe = child.stdout.take().unwrap();
                let sender = meter.clone();
                let reader = thread::spawn(move || {
                    let mut block = [0u8; 2048];
                    // Keep the full 64 ms analysis window, advance it by 20 ms.
                    let mut last = [0.; 32];
                    loop {
                        block.copy_within(640.., 0);
                        if pipe.read_exact(&mut block[1408..]).is_err() {
                            break;
                        }
                        let next = bands(&block);
                        if next == last {
                            continue;
                        }
                        last = next;
                        if sender.send(Event::Spectrum(next)).is_err() {
                            break;
                        }
                    }
                });
                while watch.load(Ordering::Relaxed) && !reader.is_finished() {
                    thread::sleep(Duration::from_millis(80))
                }
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                let _ = meter.send(Event::Spectrum([0.; 32]));
            }
            // Recover after a sound server restart without reopening the widget.
            if watch.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(1));
            }
        }
    });
    let metadata = Arc::new(AtomicBool::new(false));
    let enabled = metadata.clone();
    thread::spawn(move || {
        let mut cache = Default::default();
        loop {
            if enabled.load(Ordering::Relaxed) {
                if tx
                    .send(Event::Media(current(&mut cache).unwrap_or_default()))
                    .is_err()
                {
                    break;
                }
                thread::sleep(Duration::from_millis(700));
            } else {
                thread::sleep(Duration::from_millis(140))
            }
        }
    });
    Monitor(flag, metadata)
}
#[test]
fn silent() {
    assert_eq!(bands(&[0; 2048]), [0.; 32]);
    assert!(decode_path("https://example.com/image.jpg").is_none());
    assert_eq!(
        decode_path("file:///tmp/Album%20art.png").as_deref(),
        Some("/tmp/Album art.png")
    );
}

// Bind reads and transport commands to one explicit MPRIS instance.
// Otherwise playerctl can skip a browser for Next but use it for metadata.
fn preferred(players: &str) -> Option<&str> {
    players
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .min_by_key(|name| {
            let base = name.split('.').next().unwrap_or_default();
            if base.eq_ignore_ascii_case("spotify") {
                0
            } else if base.eq_ignore_ascii_case("spotifyd") {
                1
            } else {
                2
            }
        })
}

pub(super) fn command(bin: &str) -> std::process::Command {
    let mut cmd = crate::dev::device_command(bin);
    if bin == "playerctl"
        && let Ok(list) = crate::dev::device_command(bin).arg("--list-all").output()
        && list.status.success()
        && let Ok(names) = std::str::from_utf8(&list.stdout)
        && let Some(player) = preferred(names)
    {
        cmd.arg("--player").arg(player);
    }
    cmd
}

#[test]
fn spotify_wins_over_browser_in_either_order() {
    for names in [
        "firefox.instance_1\nspotify\n",
        "spotify\nchromium.instance42",
        "spotifyd\nspotify",
    ] {
        assert_eq!(preferred(names), Some("spotify"));
    }
    assert_eq!(
        preferred("firefox\nSpotify.instance7"),
        Some("Spotify.instance7")
    );
    assert_eq!(preferred("firefox\nspotifyd"), Some("spotifyd"));
    assert_eq!(
        preferred("firefox.instance_1\nchromium"),
        Some("firefox.instance_1")
    );
    assert_eq!(preferred("  \n"), None);
}
