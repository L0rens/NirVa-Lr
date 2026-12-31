use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{env, fs, path::PathBuf};

pub const DEFAULT: &str = include_str!("../profile/nivra.toml");

pub fn base() -> Result<PathBuf> {
    Ok(env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or(PathBuf::from(env::var_os("HOME").context("Нет HOME")?).join(".config")))
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Sumire,
    Momiji,
    Sakura,
    Momo,
    Asa,
    Fireside,
    Yume,
    Sumi,
    Ember,
    Mint,
    Iris,
}
impl Theme {
    pub const STYLES: [Self; 6] = [
        Self::Sumire,
        Self::Momiji,
        Self::Sakura,
        Self::Momo,
        Self::Asa,
        Self::Fireside,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Sumire => "Sumire",
            Self::Momiji => "Momiji",
            Self::Sakura => "Sakura",
            Self::Momo => "Momo",
            Self::Asa => "Asa",
            Self::Fireside => "Fireside",
            Self::Sumi => "Sumi",
            Self::Yume => "Yume",
            Self::Mint => "Mint",
            Self::Iris => "Iris",
            Self::Ember => "Ember",
        }
    }
    pub fn named(s: &str) -> Option<Self> {
        Self::STYLES
            .into_iter()
            .chain([Self::Sumi, Self::Yume])
            .find(|t| t.name().eq_ignore_ascii_case(s))
    }
    // Surface, raised surface, text, secondary text, on-accent, separator.
    pub fn colors(self) -> [u32; 6] {
        match self {
            Self::Sumire => [0x241933, 0x38264c, 0xf7ebff, 0xcab4dc, 0x251733, 0x543d67],
            Self::Momiji => [0xf5ebd9, 0xe9dcc6, 0x332925, 0x705548, 0xfff8ea, 0xd4c0aa],
            Self::Sakura => [0xfff4f8, 0xf3dfea, 0x422a40, 0x76546b, 0xfff7fa, 0xe4c6d6],
            Self::Momo => [0x312426, 0x493237, 0xffede4, 0xe0bfb4, 0x311e23, 0x64484a],
            Self::Fireside => [0x261d22, 0x453032, 0xfff0db, 0xdec0ab, 0x301c1d, 0x694447],
            Self::Asa => [0xefeaf1, 0xe1d9e8, 0x352e40, 0x685870, 0xfff9ff, 0xcbbcd2],
            _ => unreachable!("only named tour styles have swatches"),
        }
    }

    pub fn tint(self, index: u8) -> u32 {
        let dark = matches!(
            self,
            Self::Sumire
                | Self::Momo
                | Self::Fireside
                | Self::Yume
                | Self::Iris
                | Self::Mint
                | Self::Ember
        );
        match (index, dark) {
            (1, true) => 0xffacc8,
            (1, false) => 0xa4385b,
            (2, true) => 0x99dbbd,
            (2, false) => 0x256b55,
            (3, true) => 0xabc7ff,
            (3, false) => 0x385c99,
            (4, true) => 0xffc68c,
            (4, false) => 0x945020,
            _ => self.accent(),
        }
    }

    pub fn accent(self) -> u32 {
        match self {
            Self::Sumire => 0xdaa6ff,
            Self::Momiji => 0xad3f25,
            Self::Sakura => 0xa33164,
            Self::Momo => 0xffb397,
            Self::Fireside => 0xffc787,
            Self::Asa => 0x765887,
            Self::Yume => 0xf2bcda,
            Self::Sumi => 0x9d4736,
            Self::Ember => 0xffb18c,
            Self::Mint => 0x87e3c9,
            Self::Iris => 0xc2afff,
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub hud: bool,
    pub focus_minutes: u64,
    pub panel: Panel,
    #[serde(skip)]
    pub rail: Rail,
    pub theme: Theme,
    pub font: String,
    pub workspaces: usize,
    pub wallpaper: Option<PathBuf>,
    pub terminal: Vec<String>,
    pub files: Vec<String>,
    pub browser: Vec<String>,
    pub network: Vec<String>,
    pub bluetooth: Vec<String>,
    pub mixer: Vec<String>,
}
impl Config {
    pub fn parse(s: &str) -> Result<Self> {
        let c: Self = toml::from_str(s)?;
        ensure!(
            (1..=180).contains(&c.focus_minutes),
            "focus_minutes: от 1 до 180"
        );
        ensure!((1..=10).contains(&c.workspaces), "workspaces: от 1 до 10");
        for cmd in [
            &c.terminal,
            &c.files,
            &c.browser,
            &c.network,
            &c.bluetooth,
            &c.mixer,
        ] {
            ensure!(
                cmd.first().is_some_and(|s| !s.trim().is_empty()),
                "Пустая команда"
            );
        }
        Ok(c)
    }
    pub fn load() -> Result<Self> {
        let mut c = Self::read_config()?;
        resolve_files(&mut c.files, crate::install::found);
        if c.terminal == ["kitty", "fish"] {
            c.terminal = vec![
                env::current_exe()?.to_string_lossy().into_owned(),
                "terminal".into(),
            ];
        }
        c.rail = Rail::read();
        if let Some(t) = crate::services::walls::preset() {
            c.theme = t;
            c.panel = Panel::Rail;
            c.hud = false;
        }
        Ok(c)
    }
    pub fn read_config() -> Result<Self> {
        let path = base()?.join("hypr/nivra.toml");
        match fs::read_to_string(&path) {
            Ok(s) => Self::parse(&s).with_context(|| path.display().to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::parse(DEFAULT),
            Err(e) => Err(e.into()),
        }
    }
}

#[test]
fn validate() {
    assert!(Config::parse(DEFAULT).is_ok());
    for bad in [
        "workspaces = 0",
        "workspaces = 11",
        "workspaces = 3\nbad = true",
    ] {
        assert!(Config::parse(&DEFAULT.replace("workspaces = 5", bad)).is_err())
    }
    assert!(Config::parse(&DEFAULT.replace("[\"kitty\", \"fish\"]", "[]")).is_err());
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Panel {
    Rail,
    Line,
    Split,
    Dock,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct Rail {
    pub width: i32,
    pub inset: i32,
    pub right: bool,
    pub clock: bool,
    #[serde(default = "depth_default")]
    pub depth: bool,
    pub numbers: bool,
    #[serde(default)]
    pub tint: u8,
    #[serde(default)]
    pub language: u8,
}
fn depth_default() -> bool {
    true
}
impl Default for Rail {
    fn default() -> Self {
        Self {
            width: 46,
            inset: 10,
            right: false,
            clock: true,
            depth: true,
            numbers: true,
            tint: 0,
            language: 0,
        }
    }
}
impl Rail {
    fn path() -> PathBuf {
        crate::services::walls::library().with_file_name("rail.json")
    }
    fn read() -> Self {
        let mut r: Self = fs::read(Self::path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        r.language = r.language.min(3);
        r.width = r.width.clamp(34, 58);
        r.inset = r.inset.clamp(0, 32);
        r
    }
    pub fn save(self) -> Result<()> {
        use std::io::Write;
        let path = Self::path();
        let dir = path.parent().context("Нет каталога панели")?;
        fs::create_dir_all(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(&serde_json::to_vec_pretty(&self)?)?;
        file.persist(path)?;
        Ok(())
    }
}

// Older profiles delegated directories to MIME associations, sometimes an editor.
fn resolve_files(files: &mut Vec<String>, found: impl Fn(&str) -> bool) {
    if files.as_slice() != ["auto"] && files.as_slice() != ["xdg-open", "."] {
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        let local = exe.with_file_name("nivra-files");
        if let Some(path) = local.to_str().filter(|p| found(p)) {
            *files = vec![path.into()];
            return;
        }
    }
    if found("nivra-files") {
        *files = vec!["nivra-files".into()];
        return;
    }
    let manager = [
        "dolphin",
        "thunar",
        "nautilus",
        "nemo",
        "pcmanfm-qt",
        "pcmanfm",
        "caja",
    ]
    .into_iter()
    .find(|name| found(name))
    .unwrap_or("thunar");
    *files = vec![manager.into(), ".".into()];
}

#[test]
fn files_avoid_editor_associations() {
    for mut args in [
        Config::parse(DEFAULT).unwrap().files,
        vec!["xdg-open".into(), ".".into()],
    ] {
        resolve_files(&mut args, |name| matches!(name, "codium" | "nemo"));
        assert_eq!(args, ["nemo", "."]);
    }
    let mut custom = vec!["kitty".into(), "yazi".into()];
    resolve_files(&mut custom, |_| true);
    assert_eq!(custom, ["kitty", "yazi"]);
}
