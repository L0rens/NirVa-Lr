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
    Yume,
    Sumi,
    Ember,
    Mint,
    Iris,
}
impl Theme {
    pub fn accent(self) -> u32 {
        match self {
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
