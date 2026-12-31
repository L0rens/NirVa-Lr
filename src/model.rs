use crate::{config::Config, services::apps::App};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::Instant,
};

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Desktops {
    pub title: String,
    pub focused: String,
    pub active: HashMap<String, i64>,
    pub used: HashSet<i64>,
    pub layout: String,
}
impl Desktops {
    pub fn visible_count(&self, minimum: usize) -> usize {
        (self
            .used
            .iter()
            .chain(self.active.values())
            .copied()
            .filter(|n| (1..=10).contains(n))
            .max()
            .unwrap_or(1) as usize)
            .max(minimum)
    }
}
#[test]
fn keep_occupied_workspaces_visible() {
    let mut d = Desktops::default();
    d.used.extend([1, 8, -99, 35]);
    assert_eq!(d.visible_count(5), 8);
    d.active.insert("DP-1".into(), 10);
    assert_eq!(d.visible_count(5), 10);
    d.used.clear();
    d.active.clear();
    assert_eq!(d.visible_count(5), 5);
}
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Stats {
    pub disk: u16,
    pub volume: Option<u16>,
    pub mute: bool,
    pub light: Option<u16>,
    pub network: String,
    pub music: String,
    pub battery: Option<u16>,
    pub charging: bool,
    pub memory: u64,
}
impl Stats {
    pub fn volume(&self) -> String {
        if self.mute {
            "Mute".into()
        } else {
            percent(self.volume)
        }
    }
}
pub fn percent(value: Option<u16>) -> String {
    value.map_or_else(|| "--".into(), |v| format!("{v}%"))
}
pub struct Banner {
    pub notice: Notice,
    from: (f32, f32),
    to: (f32, f32),
    since: Instant,
}
impl Banner {
    pub fn sample(&self, now: Instant) -> (f32, f32, bool) {
        let t = (now.duration_since(self.since).as_secs_f32() / 0.20).min(1.);
        let u = 1. - (1. - t).powi(3);
        (
            self.from.0 + (self.to.0 - self.from.0) * u,
            self.from.1 + (self.to.1 - self.from.1) * u,
            t < 1. && self.from != self.to,
        )
    }
}
impl Model {
    pub fn sync_banners(&mut self, now: Instant) -> bool {
        if self.dnd || self.page.is_some() || self.toast.is_some() {
            let changed = !self.banners.is_empty();
            self.banners.clear();
            return changed;
        }
        let mut ids = [None; 3];
        for (slot, n) in ids.iter_mut().zip(
            self.notices
                .iter()
                .filter(|n| self.active.contains_key(&n.id)),
        ) {
            *slot = Some(n.id);
        }
        let mut changed = false;
        let animate = self.desktop.motion != 0;
        self.banners.retain_mut(|b| {
            let (y, a, running) = b.sample(now);
            let target = ids.iter().position(|id| *id == Some(b.notice.id));
            if target.is_none() && (!animate || (b.to.1 == 0. && !running)) {
                changed = true;
                return false;
            }
            if let Some(n) = self.notices.iter().find(|n| n.id == b.notice.id)
                && (b.notice.title != n.title || b.notice.body != n.body || b.notice.app != n.app)
            {
                b.notice = n.clone();
                changed = true;
            }
            let to = target.map_or((b.to.0, 0.), |i| (i as f32 * 96., 1.));
            if b.to != to || (!animate && running) {
                b.from = if animate { (y, a) } else { to };
                b.to = to;
                b.since = now;
                changed = true;
            }
            true
        });
        for (i, id) in ids.into_iter().flatten().enumerate() {
            if self.banners.iter().any(|b| b.notice.id == id) {
                continue;
            }
            let n = self.notices.iter().find(|n| n.id == id).unwrap();
            let to = (i as f32 * 96., 1.);
            self.banners.push(Banner {
                notice: n.clone(),
                since: now,
                from: if animate { (to.0, 0.) } else { to },
                to,
            });
            changed = true;
        }
        if self.banners.len() > 6 {
            self.banners.sort_by_key(|b| b.to.1 == 0.);
            self.banners.truncate(6);
        }
        changed
    }
    pub fn song_phase(&self, now: Instant) -> (f32, bool) {
        let Some(since) = self.song_since else {
            return (0., false);
        };
        let t = now.duration_since(since).as_secs_f32();
        if self.desktop.motion == 0 {
            return (if t < 3. { 1. } else { 0. }, false);
        }
        let u = (t.min(3.2 - t) / 0.24).clamp(0., 1.);
        (u * u * (3. - 2. * u), t < 0.24 || (2.96..3.2).contains(&t))
    }
}
#[derive(Clone, Debug)]
pub struct Notice {
    pub id: u32,
    pub app: String,
    pub title: String,
    pub body: String,
    pub expires: Option<Instant>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Tray,
    Settings,
    PanelSettings,
    Player,
    Tour,
    Themes,
    Dash,
    Windows,
    Gallery,
    Launcher,
    Control,
    Calendar,
    History,
    Power,
    Confirm(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    TrayOpen(usize),
    TrayMenu(usize),
    TrayBranch(i32),
    TrayClick(i32),
    TrayScroll(i32),
    Section(usize),
    EditDesktop(crate::desktop::Desktop),
    ApplyDesktop,
    RailSettings(crate::config::Rail),
    Displays,
    Set(&'static str, u8),
    Tab(usize),
    Lesson(usize),
    Style(crate::config::Theme),
    Focus,
    Hud,
    Seek(u8),
    Copy,
    Browse(i8),
    Choose(usize),
    Toggle(Page),
    Close,
    Workspace(i64),
    App(usize),
    Adjust(&'static str),
    Files,
    Terminal,
    Network,
    Bluetooth,
    Mixer,
    Cover,
    Deck(usize),
    Theme,
    Dnd,
    Clear,
    Power(usize),
    Month(i32),
    Dismiss(u32),
}
pub const POWER: [&str; 5] = [
    "Заблокировать",
    "Сон",
    "Завершить сеанс",
    "Перезагрузить",
    "Выключить",
];
pub struct Model {
    pub usage: std::collections::BTreeMap<String, u32>,
    pub streams: Option<Vec<crate::services::dj::Stream>>,
    pub decks: [u32; 2],
    pub fade: u8,
    pub desktop: crate::desktop::Desktop,
    pub draft: crate::desktop::Desktop,
    pub section: usize,
    pub lesson: usize,
    pub tab: usize,
    pub samples: VecDeque<crate::services::metrics::Sample>,
    pub focus: Option<Instant>,
    pub song_since: Option<Instant>,
    pub banners: Vec<Banner>,
    pub track: crate::services::media::Track,
    pub square_cover: bool,
    pub spectrum: [f32; 32],
    pub windows: Vec<App>,
    pub quick: Vec<App>,
    pub tray: Vec<crate::services::tray::Item>,
    pub tray_since: Option<std::time::Instant>,
    pub tray_id: String,
    pub tray_rows: Vec<crate::services::tray::Row>,
    pub tray_parent: i32,
    pub tray_offset: usize,
    pub gallery: crate::services::walls::Gallery,
    pub accent: u32,
    pub config: Config,
    pub stats: Stats,
    pub desktops: Desktops,
    pub apps: Vec<App>,
    pub query: String,
    pub selected: usize,
    pub page: Option<Page>,
    pub month: i32,
    pub notices: VecDeque<Notice>,
    pub active: HashMap<u32, Option<Instant>>,
    pub dnd: bool,
    pub toast: Option<(String, Instant)>,
    pub clock: chrono::DateTime<chrono::Local>,
}
impl Model {
    pub fn new(config: Config) -> Self {
        Self {
            streams: None,
            decks: [u32::MAX; 2],
            fade: 50,
            usage: Default::default(),
            desktop: Default::default(),
            draft: Default::default(),
            section: 0,
            lesson: 0,
            tab: 0,
            samples: VecDeque::new(),
            focus: None,
            song_since: None,
            banners: vec![],
            track: Default::default(),
            square_cover: false,
            spectrum: [0.; 32],
            windows: vec![],
            quick: vec![],
            tray: vec![],
            tray_since: None,
            tray_id: String::new(),
            tray_rows: vec![],
            tray_parent: 0,
            tray_offset: 0,
            gallery: Default::default(),
            accent: config.theme.accent(),
            config,
            stats: Stats::default(),
            desktops: Desktops::default(),
            apps: vec![],
            query: String::new(),
            selected: 0,
            page: None,
            month: 0,
            notices: VecDeque::new(),
            active: HashMap::new(),
            dnd: false,
            toast: None,
            clock: chrono::Local::now(),
        }
    }
    pub fn toggle(&mut self, p: Page) {
        if p == Page::Settings {
            self.draft = self.desktop;
            self.section = 0;
        }
        self.page = (self.page != Some(p)).then_some(p);
        self.query.clear();
        self.selected = 0;
        self.month = 0;
    }
    pub fn index(&mut self, apps: Vec<App>) {
        let c = &self.config;
        let exe = std::env::current_exe()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.quick = [
            ("Настройки", "settings"),
            ("Панель и расположение", "panel"),
            ("Рабочие столы", "workspaces"),
            ("Обои", "wallpapers"),
            ("Обучение", "tour"),
            ("Таймер фокуса", "focus"),
            ("Системная панель", "dashboard"),
            ("Окна", "windows"),
            ("Производительность", "performance"),
            ("Музыка", "media"),
            ("Показать / скрыть HUD", "hud"),
            ("Терминал сверху", "scratch"),
            ("Не мешать", "dnd"),
            ("Календарь", "calendar"),
            ("Перечитать конфиг", "reload"),
            ("Питание", "power"),
        ]
        .into_iter()
        .map(|(s, k)| App::new(s, k, &[exe.clone(), k.into()]))
        .collect();
        let native_files = c
            .files
            .first()
            .is_some_and(|bin| std::path::Path::new(bin).ends_with("nivra-files"));
        let file_name = if native_files {
            "Nivra Files"
        } else {
            "Файлы"
        };
        self.apps = vec![
            App::new("Kitty", "Терминал · Fish", &c.terminal),
            App::new(file_name, "Файлы · Домашняя папка", &c.files),
            App::new("Браузер", "Веб", &c.browser),
        ];
        for entry in &mut self.apps {
            if let Some(icon) = apps
                .iter()
                .find(|app| {
                    app.name.eq_ignore_ascii_case(&entry.name)
                        || app
                            .argv
                            .first()
                            .is_some_and(|bin| Some(bin) == entry.argv.first())
                })
                .and_then(|app| app.icon.clone())
            {
                entry.icon = Some(icon);
            }
        }
        self.apps.extend(apps.into_iter().filter(|app| {
            !app.name.eq_ignore_ascii_case("kitty")
                && !(native_files && matches!(app.name.as_str(), "Nivra Files" | "Файлы" | "Files"))
        }));
        self.selected = 0;
    }
    pub fn catalog(&self) -> &[App] {
        if self.page == Some(Page::Windows) {
            &self.windows
        } else if self.query.starts_with('>') {
            &self.quick
        } else {
            &self.apps
        }
    }
    pub fn remaining(&self) -> Option<String> {
        let t = self
            .focus?
            .saturating_duration_since(Instant::now())
            .as_secs();
        Some(format!("{:02}:{:02}", t / 60, t % 60))
    }
    pub fn matches(&self) -> Vec<usize> {
        let q = self.query.trim_start_matches('>').trim().to_lowercase();
        let mut results = vec![];
        for (i, a) in self.catalog().iter().enumerate() {
            let name = a.name.to_lowercase();
            let rank = if name.starts_with(&q) {
                0
            } else if name.contains(&q) {
                1
            } else if a.detail.to_lowercase().contains(&q) {
                2
            } else {
                continue;
            };
            let count = if self.page == Some(Page::Launcher) && !self.query.starts_with('>') {
                self.usage.get(&a.name).copied().unwrap_or(0)
            } else {
                0
            };
            results.push((rank, std::cmp::Reverse(count), i));
        }
        results.sort_unstable();
        results.into_iter().map(|(_, _, i)| i).collect()
    }
    pub fn step(&mut self, delta: isize) {
        let count = match self.page {
            Some(Page::Gallery) => self
                .gallery
                .files
                .len()
                .saturating_sub(self.gallery.offset)
                .min(6),
            Some(Page::Launcher | Page::Windows) => self.matches().len(),
            Some(Page::Power) => POWER.len(),
            _ => 0,
        };
        if count > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(count as isize) as usize
        }
    }
    pub fn enter(&self) -> Option<Action> {
        match self.page? {
            Page::Gallery => Some(Action::Choose(self.selected)),
            Page::Launcher if self.query.starts_with('=') => Some(Action::Copy),
            Page::Launcher | Page::Windows => {
                Some(Action::App(*self.matches().get(self.selected)?))
            }
            Page::Power => Some(Action::Power(self.selected)),
            Page::Confirm(n) => Some(Action::Power(n)),
            _ => None,
        }
    }
    pub fn push(&mut self, n: Notice) -> Option<u32> {
        self.notices.retain(|v| v.id != n.id);
        self.active.insert(n.id, n.expires);
        self.notices.push_front(n);
        if self.notices.len() > 50 {
            return self.notices.pop_back().map(|v| v.id);
        }
        None
    }
    #[cfg(test)]
    pub fn current(&self) -> Option<&Notice> {
        if self.dnd || self.page.is_some() {
            return None;
        }
        self.notices
            .iter()
            .find(|n| self.active.contains_key(&n.id))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn model() -> Model {
        Model::new(Config::parse(crate::config::DEFAULT).unwrap())
    }
    #[test]
    fn frequent_apps_only_break_ties() {
        let mut m = model();
        m.index(vec![]);
        m.toggle(Page::Launcher);
        m.usage.insert("Браузер".into(), 7);
        assert_eq!(m.enter(), Some(Action::App(2)));
        m.query = "фай".into();
        assert_eq!(m.enter(), Some(Action::App(1)));
    }
    #[test]
    fn launcher() {
        let mut m = model();
        m.index(vec![]);
        m.toggle(Page::Launcher);
        m.step(-1);
        assert_eq!(m.selected, 2);
        m.query = "фАЙ".into();
        m.selected = 0;
        assert_eq!(m.enter(), Some(Action::App(1)));
        m.query = "zzz".into();
        assert_eq!(m.enter(), None);
        m.toggle(Page::Launcher);
        assert_eq!(m.page, None);
    }
    #[test]
    fn stack_moves_and_expires() {
        let mut m = model();
        let now = Instant::now();
        for id in 1..=4 {
            m.push(Notice {
                id,
                app: "App".into(),
                title: id.to_string(),
                body: String::new(),
                expires: None,
            });
        }
        m.sync_banners(now);
        assert_eq!(m.banners.len(), 3);
        let later = now + std::time::Duration::from_secs(1);
        m.active.remove(&4);
        m.sync_banners(later);
        let middle = later + std::time::Duration::from_millis(100);
        let (y, a, moving) = m
            .banners
            .iter()
            .find(|b| b.notice.id == 3)
            .unwrap()
            .sample(middle);
        assert!(moving && a == 1. && y > 0. && y < 96.);
        m.sync_banners(later + std::time::Duration::from_secs(1));
        assert_eq!(m.banners.len(), 3);
        m.dnd = true;
        m.sync_banners(later);
        assert!(m.banners.is_empty());
    }
    #[test]
    fn song_collapses() {
        let mut m = model();
        let now = Instant::now();
        m.song_since = Some(now);
        assert_eq!(
            m.song_phase(now + std::time::Duration::from_secs(1)),
            (1., false)
        );
        assert_eq!(
            m.song_phase(now + std::time::Duration::from_secs(4)),
            (0., false)
        );
    }
    #[test]
    fn limits() {
        let mut m = model();
        for id in 0..55 {
            if let Some(i) = m.push(Notice {
                id,
                app: String::new(),
                title: String::new(),
                body: String::new(),
                expires: None,
            }) {
                m.active.remove(&i);
            }
        }
        assert_eq!(m.notices.len(), 50);
        assert_eq!(m.current().unwrap().id, 54);
        m.dnd = true;
        assert!(m.current().is_none());
    }
}
#[test]
fn commands_do_not_launch_shell_input() {
    let mut m = Model::new(Config::parse(crate::config::DEFAULT).unwrap());
    m.index(vec![]);
    m.toggle(Page::Launcher);
    m.query = "> hud".into();
    let i = m.matches()[0];
    assert_eq!(m.catalog()[i].argv[1], "hud");
    m.query = "> ; arbitrary".into();
    assert_eq!(m.enter(), None);
    m.query = "=12/2".into();
    assert_eq!(m.enter(), Some(Action::Copy));
    m.toggle(Page::Windows);
    assert_eq!(m.enter(), None);
}
