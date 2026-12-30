pub mod apps;
pub mod dj;
pub mod media;
pub mod metrics;
pub mod notify;
pub mod system;
pub mod tray;
pub mod walls;

use crate::model::{Desktops, Notice, Stats};
use anyhow::{Context, Result, bail};
use smithay_client_toolkit::reexports::calloop::channel::Sender;
use std::{env, fs, os::unix::net::UnixDatagram, path::PathBuf, process::Command, thread};

pub enum Event {
    Tray(Vec<tray::Item>),
    TrayMenu(String, Vec<tray::Row>, i32),
    TrayError(String),
    Decks(Option<Vec<dj::Stream>>),
    DjCenter,
    Sample(metrics::Sample),
    Media(media::Track),
    Spectrum([f32; 32]),
    Windows(Vec<apps::App>),
    Thumb(u64, usize, tiny_skia::Pixmap),
    Prepared(
        u64,
        Box<crate::config::Config>,
        anyhow::Result<Option<tiny_skia::Pixmap>>,
    ),
    Wallpaper(anyhow::Result<(tiny_skia::Pixmap, PathBuf)>),
    Cmd(String),
    Stats(Stats),
    Desktops(Desktops),
    Notice(Notice),
    Close(u32),
    Apps(Vec<apps::App>),
}
pub type Tx = Sender<Event>;
fn socket() -> Result<PathBuf> {
    let id = env::var("WAYLAND_DISPLAY")
        .context("Нет сеанса Wayland")?
        .replace('/', "_");
    let dir = PathBuf::from(env::var_os("XDG_RUNTIME_DIR").context("Нет XDG_RUNTIME_DIR")?);
    Ok(dir.join(format!("nivra-{id}.sock")))
}
pub fn send(msg: &str) -> Result<()> {
    let sock = UnixDatagram::unbound()?;
    sock.send_to(msg.as_bytes(), socket()?)
        .context("Оболочка Nivra не запущена")?;
    Ok(())
}
pub fn listen(tx: Tx) -> Result<fs::File> {
    let path = socket()?;
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))?;
    lock.try_lock().context("Nivra уже запущена")?;
    if path.exists() {
        fs::remove_file(&path)?
    }
    let s = UnixDatagram::bind(path)?;
    thread::spawn(move || {
        let mut buf = [0; 128];
        while let Ok(n) = s.recv(&mut buf) {
            if let Ok(msg) = std::str::from_utf8(&buf[..n])
                && tx.send(Event::Cmd(msg.to_owned())).is_err()
            {
                break;
            }
        }
    });
    Ok(lock)
}
pub fn run(argv: &[String], tx: Tx) {
    let Some(bin) = argv.first() else { return };
    let name = bin.clone();
    let args = argv[1..].to_vec();
    thread::spawn(move || {
        let mut cmd = media::command(&name);
        cmd.args(&args);
        if (name == "xdg-open" || args == ["."])
            && let Some(home) = env::var_os("HOME")
        {
            cmd.current_dir(home);
        }
        let reason = match cmd.status() {
            Ok(status) if status.success() => return,
            Ok(status) => format!("{name}: {status}"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                format!("Не найдена программа {name}")
            }
            Err(e) => format!("{name}: {e}"),
        };
        eprintln!("{reason}");
        let _ = tx.send(Event::Cmd(format!("osd {reason}")));
    });
}
pub fn screenshot(area: bool) -> Result<()> {
    let mut cmd = Command::new("grim");
    if area {
        let region = Command::new("slurp").output()?;
        if !region.status.success() {
            return Ok(());
        }
        cmd.args(["-g", std::str::from_utf8(&region.stdout)?.trim()]);
    }
    let dir = PathBuf::from(env::var_os("HOME").context("Нет HOME")?).join("Pictures/Screenshots");
    fs::create_dir_all(&dir)?;
    let path = dir.join(
        chrono::Local::now()
            .format("Nivra-%F-%H%M%S-%3f.png")
            .to_string(),
    );
    if !cmd.arg(&path).status()?.success() {
        bail!("grim: ошибка снимка")
    }
    let copied = Command::new("wl-copy")
        .args(["--type", "image/png"])
        .stdin(fs::File::open(&path)?)
        .status()
        .is_ok_and(|s| s.success());
    println!("{}", path.display());
    let _ = send(if copied {
        "osd Снимок сохранён и скопирован"
    } else {
        "osd Снимок сохранён"
    });
    Ok(())
}
