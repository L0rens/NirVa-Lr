use super::{Event, Tx};
use crate::config;
use anyhow::{Context, Result, ensure};
use image::{ImageReader, imageops::FilterType};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    thread,
};
use tiny_skia::{IntSize, Pixmap};

pub fn home() -> PathBuf {
    PathBuf::from(env::var_os("HOME").unwrap_or_default())
}
pub fn library() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(".local/share"))
        .join("nivra/wallpapers")
}
pub fn supported(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e.to_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp"))
}
pub fn load(p: &Path, thumb: bool) -> Result<Pixmap> {
    ensure!(p.is_file() && supported(p), "Нужен файл PNG, JPEG или WebP");
    let r = ImageReader::open(p)?.with_guessed_format()?;
    let (w, h) = r.into_dimensions()?;
    ensure!(
        w > 0 && h > 0 && (w as u64) * (h as u64) <= 50_000_000,
        "Максимум 50 Мп"
    );
    let img = ImageReader::open(p)?.with_guessed_format()?.decode()?;
    let img = if thumb {
        img.resize_to_fill(420, 198, FilterType::Triangle)
    } else {
        img
    };
    let (w, h) = (img.width(), img.height());
    let mut bytes = img.into_rgba8().into_raw();
    for px in bytes.as_chunks_mut::<4>().0 {
        let a = px[3] as u16;
        if a != 255 {
            for c in &mut px[..3] {
                *c = (*c as u16 * a / 255) as u8;
            }
        }
    }
    Pixmap::from_vec(bytes, IntSize::from_wh(w, h).context("Пустой файл")?)
        .context("Не удалось создать буфер")
}
// Weighted histogram: prefer large, chromatic regions. Brighten dark swatches for HUD legibility.
pub fn accent(pix: &Pixmap) -> u32 {
    let mut bins = [[0u64; 4]; 512];
    let pixels = pix.pixels();
    for p in pixels.iter().step_by((pixels.len() / 36000).max(1)) {
        if p.alpha() < 180 {
            continue;
        }
        let (r, g, b) = (p.red() as u64, p.green() as u64, p.blue() as u64);
        let chroma = r.max(g).max(b) - r.min(g).min(b);
        let weight = 1 + chroma * chroma * (r.max(g).max(b) + 1);
        let bin = &mut bins[((r >> 5) * 64 + (g >> 5) * 8 + (b >> 5)) as usize];
        for (c, v) in bin.iter_mut().zip([1, r, g, b]) {
            *c += weight * v
        }
    }
    let [n, r, g, b] = *bins.iter().max_by_key(|v| v[0]).unwrap();
    if n == 0 {
        return 0xc3ebee;
    }
    let mut c = [r / n, g / n, b / n];
    let peak = *c.iter().max().unwrap();
    for x in &mut c {
        *x = *x * 248 / peak.max(1)
    }
    let lum = (c[0] * 2 + c[1] * 7 + c[2]) / 10;
    if lum < 175 {
        for x in &mut c {
            *x += (255 - *x) * (175 - lum) / (255 - lum)
        }
    }
    ((c[0] << 16) | (c[1] << 8) | c[2]) as u32
}
pub fn preset() -> Option<config::Theme> {
    config::Theme::named(
        fs::read_to_string(library().with_file_name("preset"))
            .ok()?
            .trim(),
    )
}
pub fn select(name: &str) -> Result<()> {
    ensure!(
        name == "config" || config::Theme::named(name).is_some(),
        "nivra theme sumire | momiji | sakura | momo | asa | fireside | config"
    );
    fs::create_dir_all(library())?;
    fs::write(library().with_file_name("preset"), name)?;
    if let Ok(c) = config::Config::load()
        && let Err(e) = crate::fetch::sync(c.theme)
    {
        eprintln!("Fastfetch: {e}");
    }
    Ok(())
}
fn active_path() -> PathBuf {
    let theme = preset().or_else(|| config::Config::read_config().ok().map(|c| c.theme));
    if let Some(t) = theme.filter(|t| config::Theme::STYLES.contains(t)) {
        return library().with_file_name(format!("active-{}", t.name().to_ascii_lowercase()));
    }
    library().with_file_name(match theme {
        Some(config::Theme::Yume) => "active-yume",
        Some(config::Theme::Sumi) => "active-sumi",
        _ => "active",
    })
}
pub fn active() -> Option<PathBuf> {
    let s = fs::read_to_string(active_path()).ok()?;
    let file = Path::new(&s);
    if file.file_name()? != file.as_os_str() || !supported(file) {
        return None;
    }
    Some(library().join(file))
}
pub fn save(path: &Path) -> Result<()> {
    let target = active_path();
    let tmp = target.with_extension(format!("tmp-{}", std::process::id()));
    fs::create_dir_all(library())?;
    let name = path.file_name().context("Нет имени файла")?;
    let mut out = fs::File::create_new(&tmp)?;
    out.write_all(name.as_encoded_bytes())?;
    fs::rename(tmp, target)?;
    Ok(())
}
pub fn reset() -> Result<()> {
    match fs::remove_file(active_path()) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}
pub fn import(src: &Path) -> Result<(Pixmap, PathBuf)> {
    let img = load(src, false)?;
    let dir = library();
    fs::create_dir_all(&dir)?;
    let dst = if src.parent() == Some(&dir) {
        src.to_owned()
    } else {
        let stem = src.file_stem().context("Нет имени")?.to_string_lossy();
        let ext = src.extension().unwrap().to_string_lossy();
        let mut i = 0;
        loop {
            let name = if i == 0 {
                format!("{stem}.{ext}")
            } else {
                format!("{stem}-{i}.{ext}")
            };
            let path = dir.join(name);
            match fs::File::create_new(&path) {
                Ok(mut file) => {
                    std::io::copy(&mut fs::File::open(src)?, &mut file)?;
                    break path;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if fs::canonicalize(src)? == fs::canonicalize(&path)? {
                        break path;
                    }
                    i += 1;
                }
                Err(e) => return Err(e.into()),
            }
        }
    };
    save(&dst)?;
    Ok((img, dst))
}
pub fn cli() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(2).collect();
    match args.first().and_then(|s| s.to_str()) {
        Some("add") if args.len() > 1 => {
            for path in &args[1..] {
                let (_, p) = import(Path::new(path))?;
                println!("{}", p.display());
            }
        }
        Some("reset") => reset()?,
        Some("list") => {
            for p in listing(&library())?.into_iter().filter(|p| p.is_file()) {
                println!("{}", p.display())
            }
            return Ok(());
        }
        _ => anyhow::bail!("nivra wallpaper add FILE... | list | reset"),
    }
    let _ = super::send("reload");
    Ok(())
}
fn listing(dir: &Path) -> Result<Vec<PathBuf>> {
    if dir == library() {
        fs::create_dir_all(dir)?
    }
    let mut v = vec![];
    for item in fs::read_dir(dir)?.flatten() {
        if item.file_name().as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let p = item.path();
        if (p.is_dir() && dir != library()) || (p.is_file() && supported(&p)) {
            v.push(p)
        }
    }
    v.sort_by_cached_key(|p| (!p.is_dir(), p.to_string_lossy().to_lowercase()));
    Ok(v)
}
#[derive(Default)]
pub struct Gallery {
    pub dir: PathBuf,
    pub files: Vec<PathBuf>,
    pub offset: usize,
    pub thumbs: Vec<Option<Pixmap>>,
    pub generation: u64,
    pub status: String,
    pub busy: bool,
}
impl Gallery {
    pub fn browse(&mut self, dir: PathBuf, offset: usize, tx: Tx) {
        if self.busy {
            return;
        }
        match listing(&dir) {
            Ok(files) => {
                self.dir = dir;
                self.files = files;
                self.status.clear()
            }
            Err(e) => {
                self.status = e.to_string();
                return;
            }
        }
        self.generation += 1;
        let version = self.generation;
        self.offset = offset.min(self.files.len().saturating_sub(1) / 6 * 6);
        self.thumbs = vec![None; 6];
        let files = self
            .files
            .iter()
            .skip(self.offset)
            .take(6)
            .cloned()
            .collect::<Vec<_>>();
        thread::spawn(move || {
            for (i, p) in files.into_iter().enumerate() {
                if p.is_file()
                    && let Ok(img) = load(&p, true)
                {
                    let _ = tx.send(Event::Thumb(version, i, img));
                }
            }
        });
    }
}
pub fn apply(m: &mut crate::model::Model, photo: Option<&Pixmap>) {
    m.accent = match m.config.theme {
        t if m.config.rail.tint != 0 => t.tint(m.config.rail.tint),
        t if config::Theme::STYLES.contains(&t) => t.accent(),
        config::Theme::Yume | config::Theme::Sumi => m.config.theme.accent(),
        t => photo.map(accent).unwrap_or(t.accent()),
    };
    if let Err(e) = crate::terminal::sync(m.config.theme, m.accent, false) {
        eprintln!("Nivra theme: {e}")
    }
}
pub fn preset_image(dir: &Path, t: config::Theme, uhd: bool) -> Option<PathBuf> {
    let suffixes = if uhd {
        ["-4k.png", "-2k.png", ".png", ".jpg"]
    } else {
        ["-2k.png", "-4k.png", ".png", ".jpg"]
    };
    suffixes
        .iter()
        .map(|suffix| dir.join(format!("{}{suffix}", t.name())))
        .find(|p| p.is_file())
}
pub fn themed_name(p: &Path, t: config::Theme) -> bool {
    let name = t.name();
    p.file_name().and_then(|s| s.to_str()).is_some_and(|s| {
        s.strip_prefix(name)
            .is_some_and(|suffix| matches!(suffix, ".png" | ".jpg" | "-2k.png" | "-4k.png"))
    })
}
pub fn selected(c: &config::Config) -> Option<PathBuf> {
    let choice = active().filter(|p| p.is_file());
    if !config::Theme::STYLES.contains(&c.theme) {
        return choice.or_else(|| c.wallpaper.clone());
    }
    let uhd = env::var("NIVRA_DEV_SIZE").is_ok_and(|s| s == "3840x2160");
    let fallback = preset_image(&library(), c.theme, uhd);
    if crate::dev::active()
        && choice.as_ref().is_some_and(|p| themed_name(p, c.theme))
        && fallback.as_ref().is_some_and(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.ends_with("-4k") || s.ends_with("-2k"))
        })
    {
        return fallback;
    }
    choice.or(fallback).or_else(|| c.wallpaper.clone())
}
pub fn from_config(c: &config::Config) -> Result<Option<Pixmap>> {
    selected(c).map(|p| load(&p, false)).transpose()
}
#[test]
fn prefer_native_pack() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    for suffix in [".jpg", ".png", "-2k.png", "-4k.png"] {
        fs::write(dir.join(format!("Asa{suffix}")), b"").unwrap();
    }
    for (uhd, name) in [(true, "Asa-4k.png"), (false, "Asa-2k.png")] {
        let p = preset_image(dir, config::Theme::Asa, uhd).unwrap();
        assert!(p.ends_with(name));
        assert!(themed_name(&p, config::Theme::Asa));
    }
    assert!(!themed_name(
        Path::new("Asa-custom.png"),
        config::Theme::Asa
    ));
}
#[test]
fn formats_and_accent() {
    assert!(supported(Path::new("IMG.JPEG")));
    assert!(!supported(Path::new("doc.exe")));
    let mut p = Pixmap::new(4, 4).unwrap();
    p.fill(tiny_skia::Color::from_rgba8(0, 39, 125, 255));
    let clr = accent(&p);
    assert!(clr & 255 > clr >> 16);
    assert!((clr >> 8) & 255 > 128);
}
pub fn cover(p: &Path) -> Result<Pixmap> {
    ensure!(
        p.is_file() && p.metadata()?.len() < 20_000_000,
        "Неверная обложка"
    );
    let r = ImageReader::open(p)?.with_guessed_format()?;
    let (w, h) = r.into_dimensions()?;
    ensure!(w as u64 * h as u64 <= 16_000_000, "Слишком большая обложка");
    let mut img = ImageReader::open(p)?
        .with_guessed_format()?
        .decode()?
        .resize_to_fill(260, 260, FilterType::Triangle)
        .into_rgba8();
    for px in img.pixels_mut() {
        px[3] = 255
    }
    Pixmap::from_vec(img.into_raw(), IntSize::from_wh(260, 260).unwrap())
        .context("Неверная обложка")
}
#[test]
fn decode_photos_and_thumbnails() {
    let root = tempfile::tempdir().unwrap();
    let data = image::RgbImage::from_pixel(32, 18, image::Rgb([20, 140, 190]));
    for ext in ["jpg", "png", "webp"] {
        let p = root.path().join(format!("photo.{ext}"));
        data.save(&p).unwrap();
        let photo = load(&p, false).unwrap();
        assert_eq!((photo.width(), photo.height()), (32, 18));
        let thumb = load(&p, true).unwrap();
        assert_eq!((thumb.width(), thumb.height()), (420, 198));
    }
}

// A normal source build contains no photos. Opt in explicitly at build time.
#[cfg(nivra_walls)]
const BUNDLE: &[(&str, &[u8])] = &[
    (
        "Fireside-4k.png",
        include_bytes!("../../assets/Fireside-4k.png"),
    ),
    (
        "Sumire.jpg",
        include_bytes!(concat!(env!("NIVRA_WALL_DIR"), "/Sumire.jpg")),
    ),
    (
        "Momiji.jpg",
        include_bytes!(concat!(env!("NIVRA_WALL_DIR"), "/Momiji.jpg")),
    ),
    (
        "Sakura.jpg",
        include_bytes!(concat!(env!("NIVRA_WALL_DIR"), "/Sakura.jpg")),
    ),
    (
        "Momo.jpg",
        include_bytes!(concat!(env!("NIVRA_WALL_DIR"), "/Momo.jpg")),
    ),
    (
        "Asa.jpg",
        include_bytes!(concat!(env!("NIVRA_WALL_DIR"), "/Asa.jpg")),
    ),
];
#[cfg(not(nivra_walls))]
const BUNDLE: &[(&str, &[u8])] = &[];

pub fn unpack(dir: &Path) -> Result<()> {
    for &(name, data) in BUNDLE {
        let dst = dir.join(name);
        if dst.symlink_metadata().is_ok() {
            continue;
        }
        fs::create_dir_all(dir)?;
        let mut f = tempfile::NamedTempFile::new_in(dir)?;
        f.write_all(data)?;
        f.persist_noclobber(dst)?;
    }
    Ok(())
}
#[cfg(all(test, nivra_walls))]
#[test]
fn bundle_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    unpack(dir.path()).unwrap();
    for t in config::Theme::STYLES {
        load(&preset_image(dir.path(), t, true).unwrap(), true).unwrap();
    }
    let file = dir.path().join("Asa.jpg");
    fs::write(&file, b"local").unwrap();
    unpack(dir.path()).unwrap();
    assert_eq!(fs::read(file).unwrap(), b"local");
}
