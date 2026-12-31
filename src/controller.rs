mod sounds;
use crate::services::dj::Request;
use crate::{
    config::Config,
    model::{Action, Model, Page, percent},
    services::{self, Event, Tx, notify, system, walls},
    ui::Fonts,
};
use anyhow::Result;
use chrono::Timelike;
pub(crate) use sounds::login_sound;
use sounds::{Cue, Sounds};
use std::{
    sync::mpsc::Sender,
    time::{Duration, Instant},
};
use tiny_skia::Pixmap;

pub struct Controller {
    sounds: Sounds,
    prepare: Sender<(u64, Config)>,
    requested: Option<crate::config::Theme>,
    generation: u64,
    pub appearance: u64,
    pub m: Model,
    pub fonts: Fonts,
    pub photo: Option<Pixmap>,
    pub dirty: bool,
    pub background: bool,
    pub scan: Instant,
    pub hud_dirty: bool,
    pub dash_dirty: bool,
    pub meter_dirty: bool,
    media: services::media::Monitor,
    tx: Tx,
    dj: Sender<Request>,
    dj_poll: Option<Instant>,
    volume_at: Option<Instant>,
    adjust: Sender<String>,
    closed: Sender<(u32, u32)>,
}
pub fn photo(c: &Config) -> Result<Option<Pixmap>> {
    walls::from_config(c)
}
impl Controller {
    pub fn new(tx: Tx) -> Result<Self> {
        let c = Config::load().unwrap_or_else(|e| {
            eprintln!("{e:#}");
            Config::parse(crate::config::DEFAULT).unwrap()
        });
        walls::unpack(&walls::library())?;
        let fonts = Fonts::load(&c.font)?;
        let photo = photo(&c).unwrap_or_else(|e| {
            eprintln!("{e}");
            None
        });
        if let Err(e) = crate::fetch::sync(c.theme) {
            eprintln!("Fastfetch: {e}");
        }
        let mut m = Model::new(c);
        m.desktop = crate::desktop::Desktop::load(&crate::config::base()?.join("hypr"));
        m.draft = m.desktop;
        m.dnd = m.desktop.quiet;
        walls::apply(&mut m, photo.as_ref());
        m.usage = std::fs::read(walls::library().with_file_name("usage.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        m.index(vec![]);
        if first_visit(&walls::library().with_file_name("tour-seen")) {
            m.toggle(Page::Tour);
        }
        services::tray::start(tx.clone());
        services::metrics::start(tx.clone());
        let (prepare, queue) = std::sync::mpsc::channel::<(u64, Config)>();
        let ready = tx.clone();
        std::thread::spawn(move || {
            while let Ok(job) = queue.recv() {
                // Discard superseded selections before allocating another large image.
                let (id, config) = queue.try_iter().last().unwrap_or(job);
                let image = walls::from_config(&config);
                if ready
                    .send(Event::Prepared(id, Box::new(config), image))
                    .is_err()
                {
                    break;
                }
            }
        });
        Ok(Self {
            sounds: Sounds::new(&m),
            prepare,
            requested: None,
            generation: 0,
            appearance: 0,
            scan: Instant::now(),
            volume_at: None,
            hud_dirty: true,
            dash_dirty: true,
            meter_dirty: false,
            media: services::media::start(tx.clone()),
            m,
            fonts,
            photo,
            dirty: true,
            background: false,
            dj: services::dj::start(tx.clone()),
            dj_poll: None,
            adjust: system::start(tx.clone()),
            closed: notify::start(tx.clone()),
            tx,
        })
    }
    fn reload(&mut self) -> Result<()> {
        let c = Config::load()?;
        let id = self.generation.wrapping_add(1);
        let theme = c.theme;
        self.prepare
            .send((id, c))
            .map_err(|_| anyhow::anyhow!("Загрузчик обоев остановлен"))?;
        self.generation = id;
        self.requested = Some(theme);
        Ok(())
    }
    fn finish_reload(&mut self, c: Config, photo: Option<Pixmap>) -> Result<()> {
        if c.font != self.m.config.font {
            self.fonts = Fonts::load(&c.font)?;
        }
        let reindex = c.theme == self.m.config.theme;
        self.m.config = c;
        walls::apply(&mut self.m, photo.as_ref());
        self.photo = photo;
        self.appearance = self.appearance.wrapping_add(1);
        self.background = true;
        if !reindex {
            self.sounds.play(&self.m, Cue::ThemeChange);
            return Ok(());
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Event::Apps(services::apps::index()));
        });
        Ok(())
    }
    fn close(&mut self, id: u32, reason: u32) {
        if self.m.active.remove(&id).is_some() {
            let _ = self.closed.send((id, reason));
            self.dirty = true;
        }
    }
    pub fn tick(&mut self) {
        self.sounds.poll(&self.m);
        let now = Instant::now();
        if self
            .m
            .toast
            .as_ref()
            .is_some_and(|(_, until)| now >= *until)
        {
            self.m.toast = None;
            self.dirty = true
        }
        let clock = chrono::Local::now();
        if self.m.focus.is_some_and(|t| now >= t) {
            self.m.focus = None;
            self.toast("Фокус завершён. Перерыв!");
            self.dirty = true
        }
        if clock.second() != self.m.clock.second() {
            self.hud_dirty = true;
            self.dash_dirty = true;
        }
        if (self.m.page == Some(Page::Dash) && self.m.tab == 1
            || self.m.page == Some(Page::Player) && self.m.mix_page.is_some())
            && !crate::dev::isolated()
        {
            if self.dj_poll.is_none_or(|t| now >= t) {
                self.dj_poll = Some(now + Duration::from_secs(2));
                let _ = self.dj.send(Request::Scan);
            }
        } else if self.dj_poll.take().is_some() {
            let _ = self.dj.send(Request::Reset);
        }
        let playing =
            self.m.page == Some(Page::Player) || self.m.page == Some(Page::Dash) && self.m.tab == 1;
        self.media
            .island(self.m.config.panel == crate::config::Panel::Rail && self.m.config.rail.clock);
        self.media.set(
            playing && self.m.desktop.spectrum,
            playing
                || self.m.page == Some(Page::Control)
                    && self.m.config.panel == crate::config::Panel::Rail,
        );
        if self.m.clock.minute() != clock.minute() || self.m.clock.hour() != clock.hour() {
            self.background |= self.m.config.rail.depth && self.photo.is_some();
            self.dirty = true
        }
        self.m.clock = clock;
        let expired: Vec<u32> = self
            .m
            .active
            .iter()
            .filter_map(|(&id, until)| until.filter(|t| now >= *t).map(|_| id))
            .collect();
        for id in expired {
            self.close(id, 1)
        }
    }
    fn toast(&mut self, s: &str) {
        self.m.toast = Some((s.into(), Instant::now() + Duration::from_millis(1700)));
    }
    pub fn event(&mut self, e: Event) {
        match e {
            Event::Tray(items) => {
                if items
                    .iter()
                    .any(|item| !self.m.tray.iter().any(|old| old.id == item.id))
                {
                    self.m.tray_since = Some(Instant::now());
                }
                self.m.tray = items;
                if self.m.page == Some(Page::Tray)
                    && !self.m.tray_id.is_empty()
                    && !self.m.tray.iter().any(|i| i.id == self.m.tray_id)
                {
                    self.m.page = None
                }
            }
            Event::TrayError(name) => self.toast(&format!("Нет ответа от {name}")),
            Event::TrayMenu(id, rows, parent) => {
                if self.m.tray_id == id {
                    self.m.tray_rows = rows;
                    self.m.tray_parent = parent;
                    self.m.tray_offset = 0;
                    self.m.page = Some(Page::Tray);
                }
            }
            Event::DjCenter => self.m.fade = 50,
            Event::Decks(streams) => {
                let list = streams.as_deref().unwrap_or_default();
                for i in 0..2 {
                    if !list.iter().any(|s| s.id == self.m.decks[i]) {
                        self.m.decks[i] = list
                            .iter()
                            .find(|s| s.id != self.m.decks[1 - i])
                            .map_or(u32::MAX, |s| s.id);
                    }
                }
                self.m.streams = streams;
            }
            Event::Sample(s) => {
                self.m.samples.push_back(s);
                if self.m.samples.len() > 60 {
                    self.m.samples.pop_front();
                }
                self.hud_dirty = true;
                self.dash_dirty = true;
                return;
            }
            Event::Windows(w) => {
                self.m.windows = w;
                self.m.selected = 0;
            }
            Event::Spectrum(s) => {
                self.m.spectrum = s;
                self.meter_dirty = true;
                return;
            }
            Event::Media(t) => {
                let changed = self.m.track.title != t.title
                    || self.m.track.artist != t.artist
                    || self.m.track.player != t.player;
                if changed && t.playing && !t.title.trim().is_empty() && !self.m.dnd {
                    self.m.song_since = Some(Instant::now());
                } else if !t.playing {
                    self.m.song_since = None;
                }
                let art_changed = self.m.track.art.is_some() != t.art.is_some();
                self.m.track = t;
                self.dash_dirty |= changed
                    || art_changed
                    || matches!(self.m.page, Some(Page::Player | Page::Control))
                    || (self.m.page == Some(Page::Dash) && self.m.tab == 1);
                return;
            }
            Event::Thumb(g, i, pix) => {
                if self.m.gallery.generation != g {
                    return;
                }
                self.m.gallery.thumbs[i] = Some(pix)
            }
            Event::Prepared(id, c, result) => {
                if id != self.generation {
                    return;
                }
                self.requested = None;
                if let Err(e) = result.and_then(|image| self.finish_reload(*c, image)) {
                    self.toast(&format!("Не удалось применить тему: {e}"));
                }
            }
            Event::Wallpaper(r) => {
                self.m.gallery.busy = false;
                match r {
                    Ok((img, _)) => {
                        self.appearance = self.appearance.wrapping_add(1);
                        self.photo = Some(img);
                        walls::apply(&mut self.m, self.photo.as_ref());
                        self.background = true;
                        self.m.gallery.status.clear();
                        if self.m.page == Some(Page::Gallery) {
                            self.m.page = None;
                        }
                        self.toast("Обои применены");
                    }
                    Err(e) => self.m.gallery.status = e.to_string(),
                }
            }
            Event::Stats(mut s) => {
                if self
                    .volume_at
                    .is_some_and(|at| at.elapsed() < Duration::from_millis(100))
                {
                    s.volume = self.m.stats.volume;
                }
                if s == self.m.stats {
                    return;
                }
                self.m.stats = s
            }
            Event::Desktops(d) => {
                if d == self.m.desktops {
                    return;
                }
                self.scan = Instant::now();
                self.m.desktops = d
            }
            Event::Apps(apps) => self.m.index(apps),
            Event::Notice(n) => {
                if !self.m.active.contains_key(&n.id) {
                    self.sounds.play(&self.m, Cue::Notice);
                }
                if let Some(id) = self.m.push(n) {
                    self.close(id, 2)
                }
            }
            Event::Close(id) => self.close(id, 3),
            Event::Cmd(key) => match key.as_str() {
                "files" => self.act(Action::Files),
                "windows" => {
                    self.m.toggle(Page::Windows);
                    self.m.windows.clear();
                    let tx = self.tx.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(Event::Windows(system::windows()));
                    });
                }
                "hud" => self.act(Action::Hud),
                "focus" => self.act(Action::Focus),
                "media" if self.m.config.panel == crate::config::Panel::Rail => {
                    self.m.toggle(Page::Player)
                }
                "dashboard" | "media" | "performance" | "workspaces" => {
                    let n = match key.as_str() {
                        "media" => 1,
                        "performance" => 2,
                        "workspaces" => 3,
                        _ => 0,
                    };
                    if self.m.page == Some(Page::Dash) && self.m.tab == n {
                        self.m.page = None
                    } else {
                        self.act(Action::Tab(n))
                    }
                }
                "wallpapers" => self.act(Action::Toggle(Page::Gallery)),
                "tour" => self.act(Action::Lesson(0)),
                "keys" => {
                    if self.m.page == Some(Page::Tour) && self.m.lesson >= crate::ui::tour::HELP {
                        self.m.page = None
                    } else {
                        self.act(Action::Lesson(crate::ui::tour::HELP))
                    }
                }
                "calc" => {
                    self.m.page = Some(Page::Launcher);
                    self.m.query = "=".into();
                    self.m.selected = 0;
                }
                "launcher" => self.m.toggle(Page::Launcher),
                "settings" => self.m.toggle(Page::Settings),
                "panel" => self.m.toggle(Page::PanelSettings),
                "control" => self.m.toggle(Page::Control),
                "ping" => return,
                "tray" => self.act(Action::Toggle(Page::Tray)),
                "history" => self.m.toggle(Page::History),
                "calendar" => self.m.toggle(Page::Calendar),
                "power" => self.m.toggle(Page::Power),
                "close" => self.m.page = None,
                "themes" => self.act(Action::Toggle(Page::Themes)),
                "theme" => self.act(Action::Theme),
                "dnd" => self.act(Action::Dnd),
                "reload" => match self.reload() {
                    Ok(()) => {}
                    Err(e) => {
                        eprintln!("{e:#}");
                        self.toast("Ошибка в конфигурации")
                    }
                },
                k if k.starts_with("osd ") => self.toast(&k[4..]),
                k if k.starts_with("level ") => {
                    let s = &self.m.stats;
                    let message = match &k[6..] {
                        "brighter" | "dimmer" => format!("Яркость     {}", percent(s.light)),
                        "mute" | "louder" | "quieter" => format!("Звук     {}", s.volume()),
                        "mic" => "Микрофон переключён".to_owned(),
                        _ => s.music.clone(),
                    };
                    if !message.is_empty() {
                        self.toast(&message)
                    }
                }
                _ => {
                    let _ = self.adjust.send(key);
                }
            },
        }
        self.dirty = true;
    }
    pub fn act(&mut self, a: Action) {
        use Action::*;
        // Rail has no volume readout. A drag only invalidates the open popup.
        if matches!(a, Set("fade", _))
            || (matches!(a, Set("vol", _)) && self.m.config.panel == crate::config::Panel::Rail)
        {
            self.dash_dirty = true;
        } else {
            self.dirty = true;
        }
        let c = &self.m.config;
        if crate::dev::isolated() && matches!(a, Mixer) {
            self.toast("Для микшера запусти nivra dev --devices");
            return;
        }
        if crate::dev::active() && matches!(a, Power(_) | Network | Bluetooth) {
            self.toast("В режиме разработки это действие отключено");
            return;
        }
        let cmd = match a {
            TrayScroll(d) => {
                let n = if self.m.tray_id.is_empty() {
                    self.m.tray.len()
                } else {
                    self.m.tray_rows.len()
                };
                self.m.tray_offset = self
                    .m
                    .tray_offset
                    .saturating_add_signed(d as isize)
                    .min(n.saturating_sub(6));
                return;
            }
            TrayOpen(_) | TrayMenu(_) | TrayBranch(_) | TrayClick(_) => {
                let item = match a {
                    TrayOpen(i) | TrayMenu(i) => self.m.tray.get(i),
                    _ => self.m.tray.iter().find(|it| it.id == self.m.tray_id),
                };
                if let Some(it) = item {
                    self.m.tray_id = it.id.clone();
                    services::tray::invoke(self.tx.clone(), it.clone(), a);
                    if !matches!(a, TrayBranch(_)) {
                        self.m.page = None;
                    }
                }
                return;
            }
            Section(i) => {
                self.m.section = i % 4;
                return;
            }
            EditDesktop(d) => {
                self.m.draft = d;
                return;
            }
            ApplyDesktop => {
                match self.m.draft.save() {
                    Ok(backend) => {
                        let enabled = !self.m.desktop.sounds && self.m.draft.sounds;
                        self.m.desktop = self.m.draft;
                        if enabled {
                            self.sounds.play(&self.m, Cue::Start);
                        }
                        if !self.m.desktop.spectrum {
                            self.m.spectrum = [0.; 32];
                        }
                        if let Some(bin) = backend {
                            services::run(&[bin.into(), "reload".into()], self.tx.clone());
                            self.toast("Настройки сохранены");
                        } else {
                            self.toast("Сохранено. Для окон нужен профиль Nivra");
                        }
                    }
                    Err(e) => self.toast(&format!("Не удалось сохранить: {e}")),
                }
                return;
            }
            RailSettings(r) => {
                match r.save() {
                    Ok(()) => {
                        self.background |= r.depth != self.m.config.rail.depth;
                        self.m.config.rail = r;
                        walls::apply(&mut self.m, self.photo.as_ref());
                    }
                    Err(e) => self.toast(&e.to_string()),
                }
                return;
            }
            MiniMix(page) => {
                self.m.mix_page = page;
                if page.is_some() {
                    self.dj_poll = None;
                }
                return;
            }
            StreamLevel(id, n) => {
                if !crate::dev::isolated()
                    && let Some(s) = self.m.streams.iter_mut().flatten().find(|s| s.id == id)
                {
                    s.change(n);
                    let _ = self.dj.send(Request::Level(id, s.name.clone(), n));
                }
                return;
            }
            Deck(i) => {
                if let Some(list) = &self.m.streams
                    && list.len() > 2
                    && let Some(n) = list.iter().position(|s| s.id == self.m.decks[i])
                    && let Some(t) = list
                        .iter()
                        .cycle()
                        .skip(n + 1)
                        .take(list.len())
                        .find(|s| s.id != self.m.decks[1 - i])
                {
                    let _ = self.dj.send(Request::Reset);
                    self.m.decks[i] = t.id;
                    self.m.fade = 50;
                }
                return;
            }
            Set("fade", n) => {
                self.m.fade = n;
                let _ = self.dj.send(Request::Fade(self.m.decks, n));
                return;
            }
            Set(k, n) => {
                if k == "vol" && !crate::dev::isolated() {
                    self.m.stats.volume = Some(n.into());
                    self.volume_at = Some(Instant::now());
                }
                let _ = self.adjust.send(format!("{k}{n}"));
                return;
            }
            Lesson(i) => {
                if i < crate::ui::tour::COUNT {
                    self.m.lesson = i;
                    self.m.page = Some(Page::Tour);
                    if i == 2 {
                        self.act(Browse(0));
                    }
                } else {
                    self.m.page = None;
                }
                return;
            }
            Tab(n) => {
                self.m.page = Some(Page::Dash);
                self.m.tab = n % 4;
                self.m.selected = 0;
                self.media
                    .set(self.m.tab == 1 && self.m.desktop.spectrum, self.m.tab == 1);
                return;
            }
            Focus => {
                if self.m.focus.is_some() {
                    self.m.focus = None;
                    self.toast("Таймер остановлен")
                } else {
                    self.m.focus = Some(Instant::now() + Duration::from_secs(c.focus_minutes * 60));
                    self.toast("Фокус включён")
                }
                return;
            }
            Hud => {
                self.m.config.hud = !self.m.config.hud;
                return;
            }
            Seek(n) => {
                services::run(
                    &[
                        "playerctl".into(),
                        "position".into(),
                        format!("{:.2}", self.m.track.duration * n as f32 / 100.),
                    ],
                    self.tx.clone(),
                );
                return;
            }
            Copy => {
                if let Some(result) = crate::calc::eval(&self.m.query) {
                    self.m.page = None;
                    services::run(
                        &["wl-copy".into(), "--".into(), result.clone()],
                        self.tx.clone(),
                    );
                    self.toast(&format!("= {result}"));
                }
                return;
            }
            Toggle(p) => {
                if p == Page::Tray {
                    if !self.m.tray_id.is_empty() {
                        self.m.page = None
                    }
                    self.m.tray_id.clear();
                    self.m.tray_offset = 0;
                }
                self.m.toggle(p);
                if matches!(self.m.page, Some(Page::Gallery | Page::Themes)) {
                    self.act(Browse(0))
                }
                return;
            }
            Browse(k) => {
                let g = &mut self.m.gallery;
                if g.busy {
                    return;
                }
                let (dir, offset) = match k {
                    0 => (walls::library(), 0),
                    1 => {
                        let p = walls::home().join("Pictures");
                        (if p.is_dir() { p } else { walls::home() }, 0)
                    }
                    2 => (
                        g.dir
                            .parent()
                            .map(|p| p.to_owned())
                            .unwrap_or_else(walls::home),
                        0,
                    ),
                    -1 => (g.dir.clone(), g.offset.saturating_sub(6)),
                    4 => (g.dir.clone(), g.offset + 6),
                    3 => {
                        if let Err(e) = walls::reset().and_then(|_| self.reload()) {
                            self.m.gallery.status = e.to_string()
                        } else {
                            self.m.page = None;
                        }
                        return;
                    }
                    _ => return,
                };
                g.browse(dir, offset, self.tx.clone());
                self.m.selected = 0;
                return;
            }
            Choose(i) => {
                let g = &mut self.m.gallery;
                if g.busy {
                    return;
                }
                if let Some(p) = g.files.get(g.offset + i).cloned() {
                    if p.is_dir() {
                        g.browse(p, 0, self.tx.clone());
                        self.m.selected = 0
                    } else {
                        let tx = self.tx.clone();
                        self.generation = self.generation.wrapping_add(1);
                        self.requested = None;
                        g.busy = true;
                        g.status = "Загрузка...".into();
                        std::thread::spawn(move || {
                            let _ = tx.send(Event::Wallpaper(walls::import(&p)));
                        });
                    }
                }
                return;
            }
            Close => {
                self.m.page = None;
                return;
            }
            Dismiss(id) => {
                self.close(id, 2);
                return;
            }
            Clear => {
                for id in self.m.active.keys().copied().collect::<Vec<_>>() {
                    self.close(id, 2)
                }
                self.m.notices.clear();
                self.m.selected = 0;
                return;
            }
            Dnd => {
                self.m.dnd = !self.m.dnd;
                return;
            }
            Theme => {
                let styles = crate::config::Theme::STYLES;
                let next = styles
                    .iter()
                    .position(|&t| t == self.requested.unwrap_or(c.theme))
                    .map_or(0, |i| (i + 1) % styles.len());
                self.act(Style(styles[next]));
                return;
            }
            Style(t) => {
                if self.m.gallery.busy {
                    return;
                }
                let name = t.name();
                if let Err(e) = walls::select(name).and_then(|_| self.reload()) {
                    self.toast(&e.to_string());
                }
                return;
            }
            Adjust(k) => {
                let _ = self.adjust.send(k.into());
                return;
            }
            Month(n) => {
                if self.m.page == Some(Page::History) {
                    self.m.selected = self
                        .m
                        .selected
                        .saturating_add_signed(n as isize)
                        .min(self.m.notices.len().saturating_sub(4));
                } else {
                    self.m.month = (self.m.month + n).clamp(-1200, 1200)
                }
                return;
            }
            Power(0) => vec!["hyprlock".into()],
            Power(n) if self.m.page != Some(Page::Confirm(n)) => {
                self.m.toggle(Page::Confirm(n));
                return;
            }
            Power(2) => system::dispatch(0),
            Power(n) => vec![
                "systemctl".into(),
                (match n {
                    1 => "suspend",
                    3 => "reboot",
                    4 => "poweroff",
                    _ => return,
                })
                .into(),
            ],
            Network => c.network.clone(),
            Bluetooth => c.bluetooth.clone(),
            Cover => {
                self.m.square_cover = !self.m.square_cover;
                return;
            }
            Mixer => c.mixer.clone(),
            Displays => {
                if crate::dev::active() {
                    self.toast("В dev доступен только виртуальный экран");
                    return;
                }
                vec!["wdisplays".into()]
            }
            Workspace(n) => system::dispatch(n),
            Files => c.files.clone(),
            Terminal => c.terminal.clone(),
            App(i) => {
                let Some(app) = self.m.catalog().get(i) else {
                    return;
                };
                let cmd = app.argv.clone();
                if self.m.page == Some(Page::Launcher) && !self.m.query.starts_with('>') {
                    let name = app.name.clone();
                    let count = self.m.usage.entry(name).or_default();
                    *count = count.saturating_add(1);
                    let path = walls::library().with_file_name("usage.json");
                    if let Some(dir) = path.parent()
                        && std::fs::create_dir_all(dir).is_ok()
                        && let Ok(mut f) = tempfile::NamedTempFile::new_in(dir)
                        && serde_json::to_writer(&mut f, &self.m.usage).is_ok()
                    {
                        let _ = f.persist(path);
                    }
                }
                cmd
            }
        };
        self.m.page = None;
        services::run(&cmd, self.tx.clone());
    }
}

fn first_visit(marker: &std::path::Path) -> bool {
    marker
        .parent()
        .is_some_and(|p| std::fs::create_dir_all(p).is_ok())
        && std::fs::File::create_new(marker).is_ok()
}
#[test]
fn tour_only_once() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("nivra/tour-seen");
    assert!(first_visit(&marker));
    assert!(!first_visit(&marker));
}
