use crate::{
    controller::Controller,
    model::{Action, Page},
    services,
    ui::{self, Hit, Kind, View},
};
use anyhow::{Context, Result};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_compositor, delegate_keyboard, delegate_layer, delegate_output, delegate_pointer,
    delegate_registry, delegate_seat, delegate_shm,
    output::{OutputHandler, OutputState},
    reexports::{
        calloop::{EventLoop, channel},
        calloop_wayland_source::WaylandSource,
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers},
        pointer::{
            CursorIcon, PointerEvent, PointerEventKind, PointerHandler, ThemeSpec, ThemedPointer,
        },
    },
    shell::{
        WaylandSurface,
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
    },
    shm::{Shm, ShmHandler, slot::SlotPool},
};
use std::time::Duration;
use wayland_client::{
    Connection, QueueHandle,
    globals::registry_queue_init,
    protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_shm, wl_surface},
};
use wl_output::WlOutput;

#[derive(Default)]
struct WorkspaceSlide {
    transition: Option<(f32, f32, std::time::Instant)>,
}
impl WorkspaceSlide {
    fn sample(&mut self, target: f32, now: std::time::Instant, duration: f32) -> (f32, bool) {
        let (from, to, start) = self.transition.unwrap_or((target, target, now));
        if duration <= 0. || (from == to && to == target) {
            self.transition = Some((target, target, now));
            return (target, false);
        }
        let t = (now.duration_since(start).as_secs_f32() / duration).min(1.);
        let pos = from + (to - from) * (1. - (1. - t).powi(3));
        if to != target {
            self.transition = Some((pos, target, now));
            return (pos, pos != target);
        }
        if t >= 1. {
            self.transition = Some((target, target, now));
            return (target, false);
        }
        (pos, true)
    }
}
#[test]
fn continuous_workspace_retarget() {
    let mut slide = WorkspaceSlide::default();
    let t = std::time::Instant::now();
    assert_eq!(slide.sample(1., t, 0.15), (1., false));
    assert_eq!(slide.sample(4., t, 0.15), (1., true));
    let mid = t + Duration::from_millis(60);
    let pos = slide.sample(4., mid, 0.15);
    assert!(pos.0 > 1. && pos.0 < 4.);
    assert_eq!(slide.sample(2., mid, 0.15), pos);
    assert_eq!(
        slide.sample(2., mid + Duration::from_millis(160), 0.15),
        (2., false)
    );
    assert_eq!(
        slide.sample(5., mid + Duration::from_millis(170), 0.),
        (5., false)
    );
}

struct TabFade {
    old: tiny_skia::Pixmap,
    start: std::time::Instant,
}
fn blend_body(dst: &mut [u8], old: &[u8], start: usize, progress: f32) {
    if dst.len() != old.len() || start >= dst.len() || progress >= 1. {
        return;
    }
    let mix = (progress * 256.).round() as u16;
    for (a, b) in dst[start..].iter_mut().zip(&old[start..]) {
        *a = ((u16::from(*a) * mix + u16::from(*b) * (256 - mix) + 128) >> 8) as u8;
    }
}
#[test]
fn dashboard_blend_preserves_header_and_opacity() {
    let mut dst = [6, 7, 8, 255, 140, 100, 20, 255];
    blend_body(&mut dst, &[0, 0, 0, 0, 40, 20, 10, 255], 4, 0.5);
    assert_eq!(dst, [6, 7, 8, 255, 90, 60, 15, 255]);
}

struct Window {
    song_phase: f32,
    tab_fade: Option<TabFade>,
    slide: WorkspaceSlide,
    layer: LayerSurface,
    kind: Kind,
    output: WlOutput,
    name: String,
    width: i32,
    height: i32,
    scale: i32,
    hits: Vec<Hit>,
    hover: Option<Action>,
    hovered_at: std::time::Instant,
    dirty: bool,
    cached: Option<tiny_skia::Pixmap>,
    previous: Option<(tiny_skia::Pixmap, f32)>,
    appearance: u64,
    palette: (crate::config::Theme, u32),
    record: Option<(usize, tiny_skia::Pixmap)>,
    spin: f32,
    last_spin: std::time::Instant,
    meter: crate::motion::Meter,
    pending: bool,
    animate: bool,
    entrance: Option<std::time::Instant>,
    section: Option<usize>,
}
// A broad feathered front travels down the wallpaper. Rows outside the
// moving band are copied without recomputing individual color channels.
fn wave(progress: f32, row: usize, height: usize) -> f32 {
    let y = row as f32 / height.max(1) as f32;
    let v = ((progress - 0.78 * y) / 0.22).clamp(0., 1.);
    v * v * (3. - 2. * v)
}
#[test]
fn wave_reaches_every_row() {
    for y in 0..1440 {
        assert_eq!(wave(0., y, 1440), 0.);
        assert_eq!(wave(1., y, 1440), 1.);
        assert!(wave(0.7, y, 1440) >= wave(0.3, y, 1440));
    }
    assert!(wave(0.5, 10, 1080) > wave(0.5, 1000, 1080));
}
fn theme_mix(motion: u8, elapsed: f32) -> f32 {
    let seconds = match motion {
        0 => return 1.,
        1 => 0.58,
        _ => 0.95,
    };
    let t = (elapsed / seconds).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[test]
fn theme_curve() {
    assert_eq!(theme_mix(0, 0.), 1.);
    for (mode, seconds) in [(1, 0.58), (2, 0.95)] {
        assert_eq!(theme_mix(mode, 0.), 0.);
        assert_eq!(theme_mix(mode, seconds * 0.5), 0.5);
        assert_eq!(theme_mix(mode, seconds), 1.);
    }
}
// One deadline for every output, independent of frame callbacks on hidden layers.
#[derive(Default)]
struct ThemeClock {
    last: Option<std::time::Instant>,
    elapsed: Duration,
}
impl ThemeClock {
    const STEP: Duration = Duration::from_millis(12);
    fn wait(&self) -> Duration {
        self.last.map_or(Duration::from_millis(180), |last| {
            Self::STEP.saturating_sub(last.elapsed())
        })
    }
    fn advance(&mut self, now: std::time::Instant, motion: u8) -> (f32, bool) {
        let Some(last) = self.last else {
            return (1., false);
        };
        let delta = now.saturating_duration_since(last);
        let due = delta >= Self::STEP || motion == 0;
        if due {
            self.elapsed += delta.min(Duration::from_millis(40));
            self.last = Some(now);
        }
        let mix = theme_mix(motion, self.elapsed.as_secs_f32());
        if mix >= 1. {
            self.last = None;
        }
        (mix, due)
    }
}
#[test]
fn theme_without_surface_callbacks() {
    let start = std::time::Instant::now();
    let mut clock = ThemeClock {
        last: Some(start),
        elapsed: Duration::ZERO,
    };
    let mut now = start + Duration::from_secs(1);
    assert!(clock.advance(now, 2).0 < 0.1);
    let mut crossed = false;
    for _ in 0..90 {
        now += ThemeClock::STEP;
        let (mix, due) = clock.advance(now, 2);
        if (0.45..0.55).contains(&mix) {
            assert!(due);
            for h in [1080, 1440] {
                assert_eq!(wave(mix, h / 4, h), 1.);
                assert_eq!(wave(mix, h * 3 / 4, h), 0.);
            }
            crossed = true;
        }
    }
    assert!(crossed && clock.last.is_none());
}
struct Shell {
    theme_clock: ThemeClock,
    target: (u64, crate::config::Theme, u32),
    registry: RegistryState,
    seat: SeatState,
    outputs: OutputState,
    shm: Shm,
    compositor: CompositorState,
    layers: LayerShell,
    windows: Vec<Window>,
    pool: SlotPool,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    pointer: Option<ThemedPointer>,
    dragging: Option<&'static str>,
    rail: crate::config::Rail,
    panel: crate::config::Panel,
    app: Controller,
    shown: Option<(Page, WlOutput)>,
    toast: Option<(bool, WlOutput)>,
}
pub fn run() -> Result<()> {
    let conn = Connection::connect_to_env().context("Запусти nivra run внутри Wayland")?;
    let (globals, queue) = registry_queue_init(&conn)?;
    let qh = queue.handle();
    let mut ev = EventLoop::<Shell>::try_new()?;
    let handle = ev.handle();
    WaylandSource::new(conn, queue)
        .insert(handle.clone())
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let shm = Shm::bind(&globals, &qh)?;
    let (tx, rx) = channel::channel();
    let _lock = services::listen(tx.clone())?;
    if crate::dev::active() {
        crate::dev::watch(tx.clone())?;
    }
    handle
        .insert_source(rx, |e, _, s| {
            if let channel::Event::Msg(e) = e {
                s.app.event(e)
            }
        })
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let app = Controller::new(tx)?;
    let mut shell = Shell {
        theme_clock: ThemeClock::default(),
        target: (app.appearance, app.m.config.theme, app.m.accent),
        rail: app.m.config.rail,
        dragging: None,
        registry: RegistryState::new(&globals),
        seat: SeatState::new(&globals, &qh),
        outputs: OutputState::new(&globals, &qh),
        pool: SlotPool::new(1024, &shm)?,
        shm,
        compositor: CompositorState::bind(&globals, &qh)?,
        layers: LayerShell::bind(&globals, &qh)?,
        windows: vec![],
        keyboard: None,
        pointer: None,
        panel: app.m.config.panel,
        app,
        shown: None,
        toast: None,
    };
    loop {
        let idle = shell.theme_clock.wait();
        let wait = shell
            .app
            .m
            .song_since
            .and_then(|start| Duration::from_millis(2960).checked_sub(start.elapsed()))
            .map_or(idle, |left| left.min(idle));
        ev.dispatch(wait, &mut shell)?;
        shell.app.tick();
        shell.sync(&qh);
        shell.draw(&qh)?;
    }
}
impl Shell {
    fn add(&mut self, qh: &QueueHandle<Self>, output: WlOutput, kind: Kind) {
        let Some(info) = self.outputs.info(&output) else {
            return;
        };
        let (plane, ns) = match kind {
            Kind::Island | Kind::Clock | Kind::Graph => (Layer::Bottom, "nivra-hud"),
            Kind::Wallpaper => (Layer::Background, "nivra-wallpaper"),
            Kind::Bar => (Layer::Top, "nivra-bar"),
            Kind::Popup => (Layer::Overlay, "nivra-popup"),
            Kind::Tip(..) => (Layer::Overlay, "nivra-tip"),
            Kind::Toast => (Layer::Overlay, "nivra-toast"),
        };
        let surface = self.compositor.create_surface(qh);
        let layer = self
            .layers
            .create_layer_surface(qh, surface, plane, Some(ns), Some(&output));
        match kind {
            Kind::Clock | Kind::Graph => {
                if kind == Kind::Clock {
                    layer.set_size(334, 185);
                    layer.set_anchor(Anchor::TOP | Anchor::LEFT);
                    layer.set_margin(46, 0, 0, 32);
                } else {
                    layer.set_size(334, 50);
                    layer.set_anchor(Anchor::BOTTOM | Anchor::LEFT);
                    layer.set_margin(0, 0, 32, 32);
                }
                if let Ok(region) =
                    smithay_client_toolkit::compositor::Region::new(&self.compositor)
                {
                    layer
                        .wl_surface()
                        .set_input_region(Some(region.wl_region()));
                }
            }
            Kind::Island => {
                layer.set_anchor(Anchor::TOP);
                layer.set_size(336, 64);
                layer.set_margin(9, 0, 0, 0);
            }
            Kind::Wallpaper => {
                layer.set_anchor(Anchor::all());
                layer.set_exclusive_zone(-1);
                layer.set_size(0, 0);
            }
            Kind::Bar if self.app.m.config.panel == crate::config::Panel::Rail => {
                let r = self.app.m.config.rail;
                let side = if r.right { Anchor::RIGHT } else { Anchor::LEFT };
                layer.set_anchor(side | Anchor::TOP | Anchor::BOTTOM);
                let d = r.inset;
                layer.set_margin(
                    d,
                    if r.right { d } else { 0 },
                    d,
                    if r.right { 0 } else { d },
                );
                layer.set_size(r.width as u32, 0);
                layer.set_exclusive_zone(r.width);
            }
            Kind::Bar => {
                let dock = self.app.m.config.panel == crate::config::Panel::Dock;
                let edge = if dock { Anchor::BOTTOM } else { Anchor::TOP };
                layer.set_anchor(edge | Anchor::LEFT | Anchor::RIGHT);
                if dock {
                    layer.set_margin(0, 12, 10, 12)
                } else {
                    layer.set_margin(10, 12, 0, 12)
                }
                layer.set_size(0, (ui::HEIGHT - 10) as u32);
                layer.set_exclusive_zone(ui::HEIGHT - 4);
            }
            Kind::Popup => {
                let page = self.app.m.page.unwrap();
                let narrow =
                    page == Page::Control && self.app.m.config.panel == crate::config::Panel::Rail;
                let (w, h) = if narrow { (300, 566) } else { ui::size(page) };
                let h = if page == Page::Control
                    && !narrow
                    && self.app.m.samples.back().is_some_and(|s| s.temp.is_some())
                {
                    h + 78
                } else {
                    h
                };
                layer.set_size(w as u32, h as u32);
                layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
                match page {
                    Page::Tray => {
                        let r = self.app.m.config.rail;
                        let offset = r.width + r.inset + 8;
                        layer.set_anchor(
                            Anchor::BOTTOM | if r.right { Anchor::RIGHT } else { Anchor::LEFT },
                        );
                        layer.set_margin(
                            0,
                            if r.right { offset } else { 0 },
                            24,
                            if r.right { 0 } else { offset },
                        );
                    }
                    Page::Control | Page::History => {
                        layer.set_anchor(Anchor::TOP | Anchor::RIGHT);
                        layer.set_margin(5, 12, 0, 0)
                    }
                    Page::Player | Page::Calendar | Page::Dash => {
                        layer.set_anchor(Anchor::TOP);
                        layer.set_margin(5, 0, 0, 0)
                    }
                    _ => {}
                }
            }
            Kind::Tip(_, y) => {
                let r = self.app.m.config.rail;
                layer.set_anchor(Anchor::TOP | if r.right { Anchor::RIGHT } else { Anchor::LEFT });
                layer.set_size(226, 38);
                layer.set_exclusive_zone(-1);
                let side = r.inset + r.width + 8;
                layer.set_margin(
                    y + r.inset - 19,
                    if r.right { side } else { 0 },
                    0,
                    if r.right { 0 } else { side },
                );
            }
            Kind::Toast => {
                layer.set_size(356, if self.app.m.toast.is_some() { 54 } else { 280 });
                layer.set_anchor(Anchor::TOP | Anchor::RIGHT);
                layer.set_margin(6, 12, 0, 0);
            }
        }
        layer.commit();
        self.windows.push(Window {
            layer,
            kind,
            output,
            name: info.name.unwrap_or_default(),
            width: 0,
            height: 0,
            scale: info.scale_factor.max(1),
            hits: vec![],
            hover: None,
            song_phase: 0.,
            tab_fade: None,
            slide: Default::default(),
            hovered_at: std::time::Instant::now(),
            dirty: true,
            cached: None,
            previous: None,
            appearance: self.app.appearance,
            palette: (self.app.m.config.theme, self.app.m.accent),
            record: None,
            spin: 0.,
            last_spin: std::time::Instant::now(),
            meter: Default::default(),
            pending: false,
            animate: false,
            entrance: (matches!(kind, Kind::Tip(..)) && self.app.m.desktop.motion != 0)
                .then(std::time::Instant::now),
            section: None,
        });
    }
    fn sync(&mut self, qh: &QueueHandle<Self>) {
        let focused = &self.app.m.desktops.focused;
        let output = self
            .windows
            .iter()
            .find(|w| w.name == *focused)
            .or(self.windows.first())
            .map(|w| w.output.clone());
        let Some(out) = output else { return };
        // Keep the HUD out of the way of a popup on its own output only.
        let outputs = self
            .windows
            .iter()
            .filter(|w| w.kind == Kind::Wallpaper)
            .map(|w| w.output.clone())
            .collect::<Vec<_>>();
        let r = self.app.m.config.rail;
        if self.panel != self.app.m.config.panel
            || (r.width, r.inset, r.right) != (self.rail.width, self.rail.inset, self.rail.right)
        {
            self.rail = r;
            self.windows.retain(|w| w.kind != Kind::Bar);
            for output in &outputs {
                self.add(qh, output.clone(), Kind::Bar);
            }
            self.panel = self.app.m.config.panel;
        }
        for output in outputs {
            for kind in [Kind::Clock, Kind::Graph, Kind::Island] {
                let covered = out == output
                    && matches!(
                        (self.app.m.page, kind),
                        (
                            Some(Page::Dash | Page::Player | Page::Calendar),
                            Kind::Island
                        ) | (
                            Some(Page::Tour | Page::Themes | Page::Dash | Page::Gallery),
                            Kind::Clock
                        ) | (Some(Page::Control | Page::Gallery), Kind::Graph)
                    );
                if (kind == Kind::Island
                    && (!r.clock || self.app.m.config.panel != crate::config::Panel::Rail))
                    || (kind != Kind::Island && !self.app.m.config.hud)
                    || (self.app.m.config.panel == crate::config::Panel::Rail
                        && kind == Kind::Graph)
                    || covered
                {
                    self.windows
                        .retain(|w| w.kind != kind || w.output != output);
                } else if !self
                    .windows
                    .iter()
                    .any(|w| w.kind == kind && w.output == output)
                {
                    self.add(qh, output.clone(), kind);
                }
            }
        }
        let page = self.app.m.page.map(|p| (p, out.clone()));
        if page != self.shown {
            self.windows.retain(|w| w.kind != Kind::Popup);
            if page.is_some() {
                self.add(qh, out.clone(), Kind::Popup)
            }
            self.shown = page;
        }
        let tip = self.windows.iter().find_map(|w| {
            if w.kind != Kind::Bar
                || self.app.m.page.is_some()
                || w.hovered_at.elapsed() < Duration::from_millis(260)
            {
                return None;
            }
            let Action::TrayOpen(i) = w.hover? else {
                return None;
            };
            self.app.m.tray.get(i)?;
            let h = w.hits.iter().find(|h| Some(h.4) == w.hover)?;
            Some((Kind::Tip(i, h.1 + h.3 / 2), w.output.clone()))
        });
        self.windows.retain(|w| {
            !matches!(w.kind, Kind::Tip(..))
                || tip
                    .as_ref()
                    .is_some_and(|(k, o)| w.kind == *k && w.output == *o)
        });
        if let Some((kind, output)) = tip
            && !self.windows.iter().any(|w| w.kind == kind)
        {
            self.add(qh, output, kind)
        }
        let now = std::time::Instant::now();
        if self.app.m.dnd {
            self.app.m.song_since = None;
        }
        let song = self.app.m.song_phase(now).0;
        let notices = self.app.m.sync_banners(now);
        for w in &mut self.windows {
            if w.kind == Kind::Island && w.song_phase != song {
                w.song_phase = song;
                w.dirty = true;
            }
            if w.kind == Kind::Toast && notices {
                w.dirty = true;
            }
        }
        let toast = (self.app.m.page.is_none()
            && (self.app.m.toast.is_some() || !self.app.m.banners.is_empty()))
        .then_some((self.app.m.toast.is_some(), out.clone()));
        if toast != self.toast {
            self.windows.retain(|w| w.kind != Kind::Toast);
            if toast.is_some() {
                self.add(qh, out, Kind::Toast)
            }
            self.toast = toast;
        }
    }
    fn draw(&mut self, qh: &QueueHandle<Self>) -> Result<()> {
        let target = (
            self.app.appearance,
            self.app.m.config.theme,
            self.app.m.accent,
        );
        let switching = self.target != target;
        let motion = self.app.m.desktop.motion;
        let (mix, tick) = if switching {
            (theme_mix(motion, 0.), true)
        } else {
            self.theme_clock.advance(std::time::Instant::now(), motion)
        };
        for win in &mut self.windows {
            if win.width < 1 || win.height < 1 {
                continue;
            }
            let dirty = match win.kind {
                Kind::Wallpaper => self.app.background,
                Kind::Island => self.app.dirty || self.app.dash_dirty,
                Kind::Bar if self.panel == crate::config::Panel::Rail => self.app.dirty,
                Kind::Graph | Kind::Clock | Kind::Bar => self.app.dirty || self.app.hud_dirty,
                Kind::Popup
                    if matches!(
                        self.app.m.page,
                        Some(Page::Dash | Page::Player | Page::Control)
                    ) =>
                {
                    self.app.dirty || self.app.dash_dirty
                }
                _ => self.app.dirty,
            };
            if win.kind == Kind::Popup {
                let section = match self.app.m.page {
                    Some(Page::Settings) => self.app.m.section,
                    Some(Page::Tour) => 0,
                    Some(Page::Dash) => self.app.m.tab,
                    _ => 0,
                };
                if win.section != Some(section) {
                    if self.app.m.page == Some(Page::Dash) && win.section.is_some() {
                        win.entrance = None;
                        if let Some(mut old) = win.cached.take() {
                            let now = std::time::Instant::now();
                            let seconds = self.app.m.desktop.seconds();
                            if seconds > 0. {
                                if let Some(prev) = win.tab_fade.take() {
                                    let t = (now.duration_since(prev.start).as_secs_f32()
                                        / seconds)
                                        .min(1.);
                                    let start = old.width() as usize * 4 * 64 * win.scale as usize;
                                    blend_body(
                                        old.data_mut(),
                                        prev.old.data(),
                                        start,
                                        1. - (1. - t).powi(3),
                                    );
                                }
                                win.tab_fade = Some(TabFade { old, start: now });
                            }
                        }
                    } else {
                        win.entrance =
                            (self.app.m.desktop.motion != 0).then(std::time::Instant::now);
                        win.cached = None;
                    }
                    win.section = Some(section);
                    win.dirty = true;
                }
            }
            let m = &self.app.m;
            let meter = win.kind == Kind::Popup
                && m.desktop.spectrum
                && (m.page == Some(Page::Player) || (m.page == Some(Page::Dash) && m.tab == 1))
                && !(m.track.player.is_empty() && m.track.title.is_empty());
            let bar = win.kind == Kind::Bar && self.panel != crate::config::Panel::Rail;
            let now = std::time::Instant::now();
            let live = match win.kind {
                Kind::Toast => m.banners.iter().any(|b| b.sample(now).2),
                Kind::Island => m.song_phase(now).1,
                _ => false,
            };
            win.dirty |=
                dirty || live || (win.animate && matches!(win.kind, Kind::Toast | Kind::Island));
            win.animate |= meter && self.app.meter_dirty;
            let transition = switching || (tick && win.previous.is_some());
            if !transition && (win.pending || !(win.dirty || win.animate || win.entrance.is_some()))
            {
                continue;
            }
            let mut workspace = None;
            let mut sliding = false;
            if win.kind == Kind::Bar && !bar {
                let active = m.desktops.active.get(&win.name).copied().unwrap_or(1);
                let (pos, moving) = win.slide.sample(
                    active as f32,
                    std::time::Instant::now(),
                    m.desktop.seconds(),
                );
                workspace = Some(pos);
                sliding = moving;
                // Paint the final callback too, including after the pointer has left.
                win.dirty |= win.animate;
            }
            win.animate = false;
            let phase = if m.desktop.motion == 0 {
                1.
            } else {
                (self.app.scan.elapsed().as_secs_f32() / m.desktop.seconds()).min(1.)
            };
            let rail = win.kind == Kind::Bar && !bar && m.desktop.motion != 0;
            let app_hover = win.kind == Kind::Popup
                && m.desktop.motion != 0
                && matches!(win.hover, Some(Action::App(_)));
            let phase = if rail || app_hover {
                (win.hovered_at.elapsed().as_secs_f32() / 0.16).min(1.)
            } else {
                phase
            };
            let tray_phase = if rail {
                m.tray_since
                    .map_or(1., |s| (s.elapsed().as_secs_f32() / 0.32).min(1.))
            } else {
                1.
            };
            let hover_motion = rail && win.hover.is_some();
            let v = View {
                workspace,
                tray_phase,
                model: &self.app.m,
                fonts: &self.app.fonts,
                photo: self.app.photo.as_ref(),
                hover: win.hover,
                phase,
            };
            let palette = (m.config.theme, m.accent);
            let retain = matches!(
                win.kind,
                Kind::Wallpaper
                    | Kind::Bar
                    | Kind::Island
                    | Kind::Popup
                    | Kind::Clock
                    | Kind::Graph
            );
            let changed = win.palette != palette || win.appearance != self.app.appearance;
            win.appearance = self.app.appearance;
            win.dirty |= changed;
            win.palette = palette;
            let pix = if !win.dirty
                && !app_hover
                && !bar
                && let Some(pix) = win.cached.take()
            {
                pix
            } else {
                let (mut pix, hits) =
                    v.render(win.kind, &win.name, win.width, win.height, win.scale);
                for px in pix.data_mut().as_chunks_mut::<4>().0 {
                    px.swap(0, 2);
                }
                if matches!(win.kind, Kind::Toast | Kind::Island)
                    && let Ok(region) =
                        smithay_client_toolkit::compositor::Region::new(&self.compositor)
                {
                    for hit in &hits {
                        region.add(hit.0, hit.1, hit.2, hit.3);
                    }
                    win.layer
                        .wl_surface()
                        .set_input_region(Some(region.wl_region()));
                }
                win.hits = hits;
                pix
            };
            if changed && retain && mix < 1. {
                let mut origin = win
                    .cached
                    .take()
                    .filter(|old| old.width() == pix.width() && old.height() == pix.height());
                if let (Some(base), Some((prior, last))) = (&mut origin, win.previous.take()) {
                    // Continue from the visible blend when another theme interrupts.
                    if win.kind == Kind::Wallpaper
                        && base.width() == prior.width()
                        && base.height() == prior.height()
                    {
                        let stride = base.width() as usize * 4;
                        let height = base.height() as usize;
                        for (y, (row, old)) in base
                            .data_mut()
                            .chunks_exact_mut(stride)
                            .zip(prior.data().chunks_exact(stride))
                            .enumerate()
                        {
                            blend_body(row, old, 0, wave(last, y, height));
                        }
                    } else {
                        blend_body(base.data_mut(), prior.data(), 0, last);
                    }
                }
                win.previous = origin.map(|p| (p, 0.));
            }
            let (w, h) = (pix.width() as i32, pix.height() as i32);
            let (buf, canvas) = self
                .pool
                .create_buffer(w, h, w * 4, wl_shm::Format::Argb8888)?;
            // wl_shm slots may include alignment padding past the last pixel.
            let canvas = &mut canvas[..pix.data().len()];
            let mut offset = 0;
            let mut alpha = 255;
            if let Some(start) = win.entrance {
                let t = (start.elapsed().as_secs_f32() / self.app.m.desktop.seconds().max(0.001))
                    .min(1.);
                let remaining = (1. - t).powi(3);
                let direction = if matches!(
                    self.app.m.page,
                    Some(Page::Dash | Page::Player | Page::Calendar)
                ) {
                    -1
                } else {
                    1
                };
                offset = direction * (remaining * 19. * win.scale as f32).round() as i32;
                alpha = (255. * (1. - remaining)) as u16;
                if t >= 1. {
                    win.entrance = None;
                }
            }
            let stride = w as usize * 4;
            let shift = (offset.unsigned_abs() as usize * stride).min(canvas.len());
            // Only the uncovered strip needs clearing. The rest is overwritten below.
            if offset > 0 {
                canvas[..shift].fill(0);
            } else if offset < 0 {
                let end = canvas.len() - shift;
                canvas[end..].fill(0);
            }
            let start = if offset > 0 { shift } else { 0 };
            let source = if offset < 0 { shift } else { 0 };
            let len = canvas.len() - shift;
            let dst = &mut canvas[start..start + len];
            let src = &pix.data()[source..source + len];
            let mut next = live
                || sliding
                || win.entrance.is_some()
                || ((bar || hover_motion || app_hover) && phase < 1.)
                || tray_phase < 1.;
            if let Some((old, last)) = &mut win.previous
                && mix < 1.
                && old.width() == pix.width()
                && old.height() == pix.height()
            {
                let prior = &old.data()[source..source + len];
                for (y, ((row, prev), new)) in dst
                    .chunks_exact_mut(stride)
                    .zip(prior.chunks_exact(stride))
                    .zip(src.chunks_exact(stride))
                    .enumerate()
                {
                    let u = if win.kind == Kind::Wallpaper {
                        wave(mix, y, h as usize)
                    } else {
                        mix
                    };
                    let weight = (u * 256.).round() as u16;
                    match weight {
                        0 => row.copy_from_slice(prev),
                        256 => row.copy_from_slice(new),
                        _ => {
                            for ((d, &a), &b) in row.iter_mut().zip(prev).zip(new) {
                                *d = ((u16::from(a) * (256 - weight) + u16::from(b) * weight + 128)
                                    >> 8) as u8;
                            }
                        }
                    }
                }
                *last = mix;
            } else {
                win.previous = None;
                dst.copy_from_slice(src);
            }
            if alpha != 255 {
                for d in dst {
                    *d = (u16::from(*d) * alpha / 255) as u8;
                }
            }
            let vinyl = win.kind == Kind::Popup
                && !(m.square_cover && m.track.art.is_some())
                && m.page == Some(Page::Dash)
                && m.tab == 1
                && !(m.track.player.is_empty() && m.track.title.is_empty());
            if vinyl {
                let img = m
                    .track
                    .art
                    .as_deref()
                    .unwrap_or_else(|| ui::tour::mark(m.config.theme));
                let key = img as *const _ as usize;
                if win.record.as_ref().is_none_or(|(id, _)| *id != key) {
                    win.record = Some((key, crate::motion::vinyl(img)));
                }
                if m.track.playing && m.desktop.motion != 0 {
                    win.spin = (win.spin + win.last_spin.elapsed().as_secs_f32().min(0.06) * 0.63)
                        % std::f32::consts::TAU;
                    next = true;
                }
                win.last_spin = std::time::Instant::now();
                let (sin, cos) = win.spin.sin_cos();
                let k = win.scale as f32;
                let (a, b) = (cos * k * 0.5, sin * k * 0.5);
                let mut dst = tiny_skia::PixmapMut::from_bytes(canvas, w as u32, h as u32).unwrap();
                dst.draw_pixmap(
                    0,
                    0,
                    win.record.as_ref().unwrap().1.as_ref(),
                    &tiny_skia::PixmapPaint {
                        opacity: alpha as f32 / 255.,
                        quality: tiny_skia::FilterQuality::Bilinear,
                        ..Default::default()
                    },
                    tiny_skia::Transform::from_row(
                        a,
                        b,
                        -b,
                        a,
                        201. * k - 180. * (a - b),
                        202. * k + offset as f32 - 180. * (a + b),
                    ),
                    None,
                );
            } else {
                win.record = None
            }
            if meter {
                next |= win.meter.advance(&m.spectrum, std::time::Instant::now());
                win.meter.paint(
                    tiny_skia::PixmapMut::from_bytes(canvas, w as u32, h as u32).unwrap(),
                    m.page == Some(Page::Player),
                    win.scale,
                    offset,
                    m.accent,
                    alpha,
                );
            } else {
                win.meter = Default::default();
            }
            if win.kind == Kind::Popup && m.page == Some(Page::Dash) {
                let now = std::time::Instant::now();
                let duration = m.desktop.seconds();
                let (tab, moving) = win.slide.sample(m.tab as f32, now, duration);
                next |= moving;
                if let Some(fade) = &win.tab_fade {
                    let t = now.duration_since(fade.start).as_secs_f32() / duration.max(0.001);
                    if duration > 0.
                        && t < 1.
                        && fade.old.width() == pix.width()
                        && fade.old.height() == pix.height()
                    {
                        blend_body(
                            canvas,
                            fade.old.data(),
                            stride * 64 * win.scale as usize,
                            1. - (1. - t).powi(3),
                        );
                        next = true;
                    } else {
                        win.tab_fade = None;
                    }
                }
                // The shared-memory buffer is BGRA. Keep the header stationary.
                let k = win.scale as f32;
                let mut dst = tiny_skia::PixmapMut::from_bytes(canvas, w as u32, h as u32).unwrap();
                let mut paint = tiny_skia::Paint::default();
                paint.set_color_rgba8(
                    m.accent as u8,
                    (m.accent >> 8) as u8,
                    (m.accent >> 16) as u8,
                    alpha as u8,
                );
                let line = tiny_skia::Rect::from_xywh(
                    (74. + 197. * tab) * k,
                    60. * k + offset as f32,
                    68. * k,
                    3. * k,
                )
                .unwrap();
                dst.fill_rect(line, &paint, tiny_skia::Transform::identity(), None);
            }
            win.cached = (retain || meter || win.entrance.is_some()).then_some(pix);
            let surface = win.layer.wl_surface();
            if next && !win.pending {
                surface.frame(qh, surface.clone());
                win.pending = true;
            }
            surface.set_buffer_scale(win.scale);
            surface.damage_buffer(0, 0, w, h);
            buf.attach_to(surface)?;
            win.layer.commit();
            win.dirty = false;
        }
        if switching {
            // Start the shared clock after preparing both outputs.
            self.target = target;
            self.theme_clock = ThemeClock {
                last: (motion != 0 && self.windows.iter().any(|w| w.previous.is_some()))
                    .then(std::time::Instant::now),
                elapsed: Duration::ZERO,
            };
        }
        self.app.dirty = false;
        self.app.background = false;
        self.app.dash_dirty = false;
        self.app.meter_dirty = false;
        self.app.hud_dirty = false;
        Ok(())
    }
    fn key(&mut self, key: KeyEvent) {
        let m = &mut self.app.m;
        let Some(p) = m.page else { return };
        self.app.dirty = true;
        if p == Page::Settings {
            match key.keysym {
                Keysym::Right | Keysym::Tab => {
                    m.section = (m.section + 1) % 4;
                    return;
                }
                Keysym::Left => {
                    m.section = (m.section + 3) % 4;
                    return;
                }
                Keysym::Return | Keysym::KP_Enter => {
                    self.app.act(Action::ApplyDesktop);
                    return;
                }
                _ => {}
            }
        }
        if p == Page::PanelSettings {
            let mut r = m.config.rail;
            match key.keysym {
                Keysym::Right => r.width = (r.width + 2).min(58),
                Keysym::Left => r.width = (r.width - 2).max(34),
                Keysym::Up => r.inset = (r.inset + 2).min(32),
                Keysym::Down => r.inset = (r.inset - 2).max(0),
                _ => {}
            }
            if r != m.config.rail {
                self.app.act(Action::RailSettings(r));
                return;
            }
        }
        if p == Page::Dash
            && m.tab == 3
            && let Some(n) = key
                .utf8
                .as_deref()
                .and_then(|s| s.parse::<u8>().ok())
                .filter(|n| *n < 10)
        {
            self.app
                .act(Action::Workspace(if n == 0 { 10 } else { n.into() }));
            return;
        }
        match key.keysym {
            Keysym::Return | Keysym::KP_Enter if p == Page::Themes => self.app.act(Action::Close),
            _ if (p == Page::Themes || (p == Page::Tour && matches!(m.lesson, 0 | 2)))
                && key
                    .utf8
                    .as_deref()
                    .is_some_and(|s| matches!(s, "1" | "2" | "3" | "4" | "5" | "6")) =>
            {
                let i = (key.utf8.unwrap().as_bytes()[0] - b'1') as usize;
                if p == Page::Tour && m.lesson == 0 {
                    if i < 4 {
                        let rail = m.config.rail;
                        self.app.act(Action::RailSettings(crate::config::Rail {
                            language: i as u8,
                            ..rail
                        }));
                    }
                } else {
                    self.app.act(Action::Style(crate::config::Theme::STYLES[i]));
                }
            }
            Keysym::Up | Keysym::Left if p == Page::Tour => {
                let prev = ui::tour::previous(m.lesson);
                self.app.act(Action::Lesson(prev));
            }
            Keysym::Down | Keysym::Right | Keysym::Tab | Keysym::Return | Keysym::KP_Enter
                if p == Page::Tour =>
            {
                let next = ui::tour::next(m.lesson);
                self.app.act(Action::Lesson(next));
            }
            Keysym::Home | Keysym::End | Keysym::Insert
                if p == Page::Dash
                    && m.tab == 1
                    && m.streams.as_ref().is_some_and(|s| s.len() >= 2) =>
            {
                let pos = match key.keysym {
                    Keysym::Home => 0,
                    Keysym::End => 100,
                    _ => 50,
                };
                self.app.act(Action::Set("fade", pos));
            }
            Keysym::Tab | Keysym::Right if p == Page::Dash => m.tab = (m.tab + 1) % 4,
            Keysym::Left if p == Page::Dash => m.tab = (m.tab + 3) % 4,
            Keysym::BackSpace if p == Page::Gallery => self.app.act(Action::Browse(2)),
            Keysym::Left if p == Page::Gallery => m.step(-1),
            Keysym::Right if p == Page::Gallery => m.step(1),
            Keysym::Up if p == Page::Gallery => m.step(-3),
            Keysym::Down if p == Page::Gallery => m.step(3),
            Keysym::Page_Up if p == Page::Gallery => self.app.act(Action::Browse(-1)),
            Keysym::Page_Down if p == Page::Gallery => self.app.act(Action::Browse(4)),
            Keysym::Escape => m.page = None,
            Keysym::Return | Keysym::KP_Enter => {
                if let Some(action) = m.enter() {
                    self.app.act(action)
                }
            }
            Keysym::Up | Keysym::Left if matches!(p, Page::Calendar | Page::History) => {
                self.app.act(Action::Month(-1))
            }
            Keysym::Down | Keysym::Right if matches!(p, Page::Calendar | Page::History) => {
                self.app.act(Action::Month(1))
            }
            Keysym::Up => m.step(-1),
            Keysym::Down | Keysym::Tab => m.step(1),
            Keysym::BackSpace if matches!(p, Page::Launcher | Page::Windows) => {
                m.query.pop();
                m.selected = 0
            }
            _ if matches!(p, Page::Launcher | Page::Windows) => {
                if let Some(s) = key.utf8
                    && m.query.len() < 160
                {
                    m.query.extend(s.chars().filter(|v| !v.is_control()));
                    m.selected = 0;
                }
            }
            _ => {}
        }
    }
}
impl OutputHandler for Shell {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, qh: &QueueHandle<Self>, out: WlOutput) {
        self.add(qh, out.clone(), Kind::Wallpaper);
        self.add(qh, out, Kind::Bar)
    }
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, out: WlOutput) {
        if let Some(info) = self.outputs.info(&out) {
            for w in self.windows.iter_mut().filter(|w| w.output == out) {
                w.scale = info.scale_factor.max(1);
                w.name = info.name.clone().unwrap_or_default();
                w.dirty = true;
            }
        }
    }
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, out: WlOutput) {
        self.windows.retain(|w| w.output != out)
    }
}
impl CompositorHandler for Shell {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        s: &wl_surface::WlSurface,
        n: i32,
    ) {
        if let Some(w) = self.windows.iter_mut().find(|w| w.layer.wl_surface() == s) {
            w.scale = n.max(1);
            w.dirty = true
        }
    }
    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }
    fn frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        _: u32,
    ) {
        if let Some(win) = self
            .windows
            .iter_mut()
            .find(|w| w.layer.wl_surface() == surface)
        {
            win.pending = false;
            win.animate = true;
        }
    }
    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &WlOutput,
    ) {
    }
    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &WlOutput,
    ) {
    }
}
impl LayerShellHandler for Shell {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, l: &LayerSurface) {
        self.windows.retain(|w| &w.layer != l)
    }
    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        l: &LayerSurface,
        c: LayerSurfaceConfigure,
        _: u32,
    ) {
        if let Some(w) = self.windows.iter_mut().find(|w| &w.layer == l) {
            w.width = c.new_size.0 as i32;
            w.height = c.new_size.1 as i32;
            w.dirty = true;
        }
    }
}
impl SeatHandler for Shell {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        c: Capability,
    ) {
        if c == Capability::Keyboard && self.keyboard.is_none() {
            self.keyboard = self.seat.get_keyboard(qh, &seat, None).ok()
        }
        if c == Capability::Pointer && self.pointer.is_none() {
            self.pointer = self
                .seat
                .get_pointer_with_theme(
                    qh,
                    &seat,
                    self.shm.wl_shm(),
                    self.compositor.create_surface(qh),
                    ThemeSpec::default(),
                )
                .ok()
        }
    }
    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_seat::WlSeat,
        c: Capability,
    ) {
        if c == Capability::Keyboard
            && let Some(k) = self.keyboard.take()
        {
            k.release()
        }
        if c == Capability::Pointer
            && let Some(p) = self.pointer.take()
        {
            p.pointer().release()
        }
    }
}
impl KeyboardHandler for Shell {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: &wl_surface::WlSurface,
        _: u32,
        _: &[u32],
        _: &[Keysym],
    ) {
    }
    fn leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: &wl_surface::WlSurface,
        _: u32,
    ) {
    }
    fn press_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        key: KeyEvent,
    ) {
        self.key(key)
    }
    fn repeat_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        _: KeyEvent,
    ) {
    }
    fn release_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        _: KeyEvent,
    ) {
    }
    fn update_modifiers(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        _: Modifiers,
        _: RawModifiers,
        _: u32,
    ) {
    }
}
impl PointerHandler for Shell {
    fn pointer_frame(
        &mut self,
        conn: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        use PointerEventKind::*;
        for e in events {
            let Some(w) = self
                .windows
                .iter_mut()
                .find(|w| w.layer.wl_surface() == &e.surface)
            else {
                continue;
            };
            let (x, y) = e.position;
            let a = w
                .hits
                .iter()
                .find(|h| h.test(x as i32, y as i32))
                .map(|h| h.4);
            if self.dragging == Some("vol")
                && matches!(e.kind, Motion { .. } | Release { button: 272, .. })
            {
                if let Some(hit) = w
                    .hits
                    .iter()
                    .filter(|h| matches!(h.4, Action::Set("vol", _)))
                    .min_by_key(|h| h.0.abs_diff(x as i32))
                    && let Action::Set(_, n) = hit.4
                    && self.app.m.stats.volume != Some(n.into())
                {
                    self.app.act(hit.4);
                }
                if matches!(e.kind, Release { .. }) {
                    self.dragging = None;
                }
                continue;
            }
            match e.kind {
                Press { button: 272, .. } => {
                    if let Some(Action::Set(k, _)) = a {
                        self.dragging = Some(k)
                    }
                }
                Release { button: 272, .. } | Leave { .. } => self.dragging = None,
                Motion { .. } if a != w.hover => {
                    if let Some(Action::Set(k, v)) = a
                        && self.dragging == Some(k)
                    {
                        self.app.act(Action::Set(k, v))
                    }
                }
                _ => {}
            }
            match e.kind {
                Enter { .. } | Motion { .. } => {
                    if w.hover != a || matches!(e.kind, Enter { .. }) {
                        if let Some(ptr) = &self.pointer {
                            let _ = ptr.set_cursor(
                                conn,
                                if a.is_some() {
                                    CursorIcon::Pointer
                                } else {
                                    CursorIcon::Default
                                },
                            );
                        }
                        if w.kind == Kind::Bar {
                            self.app.scan = std::time::Instant::now()
                        }
                        w.hovered_at = std::time::Instant::now();
                        w.hover = a;
                        w.dirty = w.kind != Kind::Wallpaper;
                    }
                }
                Leave { .. } => {
                    w.hover = None;
                    w.dirty = w.kind != Kind::Wallpaper
                }
                Press { button: 272, .. } => {
                    if let Some(action) = a {
                        self.app.act(action)
                    } else if w.kind == Kind::Wallpaper {
                        self.app.act(Action::Close)
                    }
                }
                Press { button: 273, .. } if matches!(a, Some(Action::TrayOpen(_))) => {
                    if let Some(Action::TrayOpen(i)) = a {
                        self.app.act(Action::TrayMenu(i))
                    }
                }
                Press { button: 273, .. } if a == Some(Action::Toggle(Page::Themes)) => {
                    self.app.act(Action::Toggle(Page::PanelSettings))
                }
                Press { button: 273, .. } if w.kind == Kind::Bar => {
                    self.app.act(Action::Toggle(Page::Dash))
                }
                Press { button: 273, .. } => self.app.act(Action::Close),
                Axis { vertical, .. } if vertical.absolute != 0. => {
                    let delta = if vertical.absolute > 0. { 1 } else { -1 };
                    if matches!(a, Some(Action::Set("vol", _))) {
                        let n = i32::from(self.app.m.stats.volume.unwrap_or(0));
                        self.app
                            .act(Action::Set("vol", (n - delta * 2).clamp(0, 100) as u8));
                    } else if self.app.m.page == Some(Page::Tray) {
                        self.app.act(Action::TrayScroll(delta))
                    } else if w.kind == Kind::Bar && matches!(a, Some(Action::Workspace(_))) {
                        let current = self
                            .app
                            .m
                            .desktops
                            .active
                            .get(&w.name)
                            .copied()
                            .unwrap_or(1);
                        let count = self
                            .app
                            .m
                            .desktops
                            .visible_count(self.app.m.config.workspaces)
                            as i64;
                        self.app.act(Action::Workspace(
                            (current - 1 + i64::from(delta)).rem_euclid(count) + 1,
                        ));
                    } else if w.kind == Kind::Bar {
                        self.app
                            .act(Action::Adjust(if delta > 0 { "quieter" } else { "louder" }));
                    } else if matches!(self.app.m.page, Some(Page::Calendar | Page::History)) {
                        self.app.act(Action::Month(delta))
                    } else {
                        self.app.m.step(delta as isize);
                        self.app.dirty = true
                    }
                }
                _ => {}
            }
        }
    }
}
impl ShmHandler for Shell {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}
impl ProvidesRegistryState for Shell {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}
delegate_compositor!(Shell);
delegate_output!(Shell);
delegate_shm!(Shell);
delegate_seat!(Shell);
delegate_keyboard!(Shell);
delegate_pointer!(Shell);
delegate_layer!(Shell);
delegate_registry!(Shell);
