mod bar;
mod depth;
pub mod examples;
mod gallery;
mod hud;
mod i18n;
pub mod landscape;
mod paint;
mod rail;
mod settings;
mod shortcuts;
pub mod tour;
use crate::model::{
    Action::{self, *},
    Model, POWER, Page, percent,
};
use chrono::{Datelike, Months};
use paint::*;
pub use paint::{Fonts, Hit};
use tiny_skia::Pixmap;

pub const HEIGHT: i32 = 54;
const MONTHS: [&str; 12] = [
    "Январь",
    "Февраль",
    "Март",
    "Апрель",
    "Май",
    "Июнь",
    "Июль",
    "Август",
    "Сентябрь",
    "Октябрь",
    "Ноябрь",
    "Декабрь",
];
const DAYS: [&str; 7] = ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"];
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    Clock,
    Graph,
    Island,
    Wallpaper,
    Bar,
    Popup,
    Toast,
    Tip(usize, i32),
}
pub fn size(page: Page) -> (i32, i32) {
    match page {
        Page::Settings => (632, 540),
        Page::PanelSettings => (414, 439),
        Page::Tour | Page::Themes => (626, 488),
        Page::Dash => (866, 386),
        Page::Gallery => (750, 480),
        Page::Launcher | Page::Windows => (482, 458),
        Page::Player => (456, 158),
        Page::Control => (447, 528),
        Page::Calendar => (364, 346),
        Page::Tray => (300, 294),
        Page::History => (412, 436),
        Page::Power => (354, 358),
        Page::Confirm(_) => (354, 145),
    }
}
pub struct View<'a> {
    pub workspace: Option<f32>,
    pub tray_phase: f32,
    pub phase: f32,
    pub model: &'a Model,
    pub fonts: &'a Fonts,
    pub photo: Option<&'a Pixmap>,
    pub hover: Option<Action>,
}
impl View<'_> {
    pub fn render(&self, kind: Kind, output: &str, w: i32, h: i32, s: i32) -> (Pixmap, Vec<Hit>) {
        let m = self.model;
        if kind == Kind::Wallpaper {
            let mut p = landscape::draw((w * s) as u32, (h * s) as u32, m.config.theme, self.photo);
            if let Some(photo) = self.photo {
                depth::paint(&mut p, m, self.fonts, photo);
            }
            return (p, vec![]);
        }
        let mut c = Canvas::new(w, h, s, self.fonts, m.accent, self.hover);
        c.base_accent = m.config.theme.accent();
        if kind == Kind::Popup || (kind == Kind::Toast && m.toast.is_some()) {
            c.card();
        }
        match kind {
            Kind::Clock => hud::clock(&mut c, m),
            Kind::Island => rail::island(&mut c, m),
            Kind::Graph => hud::graph(&mut c, m),
            Kind::Bar if m.config.panel == crate::config::Panel::Rail => rail::draw(
                &mut c,
                m,
                output,
                self.phase,
                self.tray_phase,
                self.workspace,
            ),
            Kind::Bar => bar::bar(&mut c, m, output, self.phase),
            Kind::Popup => match m.page {
                Some(Page::Player) => hud::media(&mut c, m, true),
                Some(Page::Settings) => settings::draw(&mut c, m),
                Some(Page::PanelSettings) => rail::settings(&mut c, m),
                Some(Page::Themes) => tour::themes(&mut c, m, self.photo.is_some()),
                Some(Page::Tour) => tour::draw(&mut c, m, self.photo),
                Some(Page::Dash) => hud::dashboard(&mut c, m),
                Some(Page::Gallery) => gallery::draw(&mut c, m),
                Some(Page::Launcher | Page::Windows) => launcher(&mut c, m, self.phase),
                Some(Page::Control) if m.config.panel == crate::config::Panel::Rail => {
                    rail::control(&mut c, m)
                }
                Some(Page::Control) => hud::control(&mut c, m),
                Some(Page::Calendar) => calendar(&mut c, m),
                Some(Page::Power) => power(&mut c, m),
                Some(Page::Tray) => rail::tray(&mut c, m),
                Some(Page::History) => history(&mut c, m),
                Some(Page::Confirm(n)) => {
                    c.label(22, 39, c.w - 45, &format!("{}?", POWER[n]), 20, true, TEXT);
                    c.button(Hit(20, 82, 145, 42, Close), "Отмена", false);
                    c.button(Hit(178, 82, 155, 42, Power(n)), "Подтвердить", true);
                }
                None => {}
            },
            Kind::Tip(i, _) => {
                if let Some(item) = m.tray.get(i) {
                    c.surface(0, 0, w, h, 12, BG, 248);
                    c.surface(10, 12, 3, h - 24, 1, c.accent, 255);
                    c.label(22, h / 2, w - 32, &item.title, 14, true, TEXT);
                }
            }
            Kind::Toast => {
                if let Some((msg, _)) = &m.toast {
                    c.logo(19, c.h / 2, c.accent);
                    c.label(54, c.h / 2, c.w - 70, msg, 15, true, TEXT);
                } else {
                    let now = std::time::Instant::now();
                    for banner in &m.banners {
                        let (y, opacity, _) = banner.sample(now);
                        let n = &banner.notice;
                        let mut card = Canvas::new(w, 88, s, self.fonts, m.accent, None);
                        card.language = c.language;
                        card.base_accent = c.base_accent;
                        card.card();
                        card.label(18, 20, w - 55, &n.app, 12, true, card.accent);
                        if m.desktop.previews {
                            card.label(18, 43, w - 36, &n.title, 15, true, TEXT);
                            card.label(18, 67, w - 36, &n.body, 13, false, MUTED);
                        } else {
                            card.label(18, 51, w - 36, "Новое уведомление", 15, true, TEXT);
                        }
                        card.center(w - 22, 20, "×", 18, MUTED);
                        let x = ((1. - opacity) * 38.).round() as i32;
                        let y = y.round() as i32;
                        c.pix.draw_pixmap(
                            x * s,
                            y * s,
                            card.pix.as_ref(),
                            &tiny_skia::PixmapPaint {
                                opacity: opacity.clamp(0., 1.),
                                ..Default::default()
                            },
                            tiny_skia::Transform::identity(),
                            None,
                        );
                        if opacity > 0.25 && m.active.contains_key(&n.id) {
                            c.hot(Hit(x, y, w - x, 88, Dismiss(n.id)));
                        }
                    }
                    c.hits.reverse();
                }
            }
            _ => {}
        }
        (c.pix, c.hits)
    }
}
fn launcher(c: &mut Canvas, m: &Model, phase: f32) {
    const ROWS: usize = 8;
    let windows = m.page == Some(Page::Windows);
    let quick = !windows && m.query.starts_with('>');
    let empty = m.query.is_empty();
    c.rect(0, 0, c.w, c.h, 18, BG);
    c.surface(10, 9, c.w - 20, 44, 13, c.accent, 20);
    c.rect(23, 21, 15, 15, 8, c.accent);
    c.rect(25, 23, 11, 11, 6, BG);
    c.spoke(30.5, 28.5, std::f32::consts::FRAC_PI_4, 7., 6., 2.);
    let prompt = if windows {
        "Найти окно"
    } else {
        "Найти приложение"
    };
    c.label(
        55,
        30,
        c.w - 194,
        if empty { prompt } else { &m.query },
        17,
        false,
        if empty { MUTED } else { TEXT },
    );
    c.button(Hit(c.w - 46, 14, 31, 31, Close), "×", false);

    if !windows && m.query.starts_with('=') {
        let val = crate::calc::eval(&m.query);
        c.label(29, 121, c.w - 58, "Результат", 14, true, c.accent);
        c.label(
            29,
            188,
            c.w - 58,
            val.as_deref().unwrap_or("..."),
            33,
            true,
            TEXT,
        );
        if val.is_some() {
            c.button(Hit(24, 270, c.w - 48, 48, Copy), "Копировать", true)
        }
        return;
    }
    let matches = m.matches();
    if matches.is_empty() {
        c.center(
            c.w / 2,
            179,
            if windows && empty {
                "Нет открытых окон"
            } else {
                "Ничего не найдено"
            },
            16,
            MUTED,
        );
        return;
    }
    let start = m
        .selected
        .saturating_sub(4)
        .min(matches.len().saturating_sub(ROWS));
    if matches.len() > ROWS {
        c.center(
            c.w - 101,
            30,
            &format!("{} / {}", m.selected + 1, matches.len()),
            12,
            MUTED,
        );
        let h = (384 * ROWS as i32 / matches.len() as i32).max(16);
        let y = 66 + (384 - h) * start as i32 / (matches.len() as i32 - ROWS as i32);
        c.rect(c.w - 7, y, 3, h, 1, c.accent);
    }
    for (row, &id) in matches.iter().skip(start).take(ROWS).enumerate() {
        let app = &m.catalog()[id];
        let y = 66 + row as i32 * 48;
        let on = start + row == m.selected;
        let hot = c.hot(Hit(10, y, c.w - 24, 44, App(id)));
        let ease = if hot {
            1.0 - (1.0 - phase).powi(3)
        } else {
            0.0
        };
        let shift = (5.0 * ease).round() as i32;
        if on || hot {
            let opacity = if on { 35 } else { 0 };
            c.surface(
                10,
                y,
                c.w - 24,
                44,
                12,
                c.accent,
                opacity + (25.0 * ease) as u8,
            );
        }
        if on {
            c.rect(11, y + 12, 3, 20, 2, c.accent);
        }
        let y = y + 2;
        if !windows && !quick && app.name == "Nivra Files" {
            c.image(23 + shift, y + 5, 30, 30, files_mark(m.config.theme));
        } else if let Some(img) = &app.icon {
            c.image(23 + shift, y + 5, 30, 30, img);
        } else {
            let glyph = if windows {
                ""
            } else if quick {
                ""
            } else {
                match id {
                    0 => "",
                    1 => "",
                    2 => "",
                    _ => "",
                }
            };
            c.center(
                38 + shift,
                y + 20,
                glyph,
                16,
                if on { c.accent } else { MUTED },
            );
        }
        c.label(
            67 + shift,
            y + 20,
            c.w - if empty && on && !windows { 190 } else { 128 },
            &app.name,
            15,
            on,
            TEXT,
        );
        if on {
            if empty && !windows && m.usage.contains_key(&app.name) {
                c.label(c.w - 106, y + 20, 65, "Часто", 12, false, MUTED);
            }
            c.center(c.w - 36 + shift, y + 20, "›", 20, c.accent);
        }
    }
}
fn header(c: &mut Canvas, s: &str) {
    c.label(20, 31, c.w - 68, s, 20, true, TEXT);
    c.button(Hit(c.w - 52, 14, 34, 34, Close), "×", false);
}
fn power(c: &mut Canvas, m: &Model) {
    header(c, "Сеанс");
    for (i, title) in POWER.iter().enumerate() {
        c.button(
            Hit(18, 64 + i as i32 * 56, c.w - 36, 48, Power(i)),
            title,
            i == m.selected,
        )
    }
}
fn history(c: &mut Canvas, m: &Model) {
    header(c, "Уведомления");
    if m.notices.is_empty() {
        c.center(c.w / 2, 198, "Пока тихо", 18, MUTED)
    }
    for (i, n) in m.notices.iter().skip(m.selected).take(4).enumerate() {
        let y = 62 + i as i32 * 78;
        c.rect(17, y, c.w - 34, 71, 12, TILE);
        c.label(31, y + 16, c.w - 65, &n.app, 11, true, c.accent);
        c.label(31, y + 36, c.w - 65, &n.title, 14, true, TEXT);
        c.label(31, y + 55, c.w - 65, &n.body, 12, false, MUTED);
    }
    c.button(Hit(17, 383, 120, 36, Clear), "Очистить", false);
    c.button(Hit(151, 383, 118, 36, Dnd), "Не мешать", m.dnd);
    c.button(Hit(282, 383, 50, 36, Month(-1)), "↑", false);
    c.button(Hit(343, 383, 50, 36, Month(1)), "↓", false);
}
fn calendar(c: &mut Canvas, m: &Model) {
    let today = m.clock.date_naive();
    let first = today.with_day(1).unwrap();
    let n = Months::new(m.month.unsigned_abs());
    let start = if m.month >= 0 { first + n } else { first - n };
    let label = format!("{} {}", MONTHS[start.month0() as usize], start.year());
    c.center(c.w / 2, 34, &label, 18, TEXT);
    c.button(Hit(17, 17, 34, 34, Month(-1)), "<", false);
    c.button(Hit(c.w - 51, 17, 34, 34, Month(1)), ">", false);
    for (i, d) in DAYS.iter().enumerate() {
        c.center(41 + i as i32 * 47, 80, d, 13, MUTED)
    }
    for d in 1..=31 {
        let Some(date) = start.with_day(d) else { break };
        let j = start.weekday().num_days_from_monday() as i32 + d as i32 - 1;
        let (x, y) = (41 + j % 7 * 47, 117 + j / 7 * 39);
        if today == date {
            c.rect(x - 17, y - 17, 34, 34, 13, c.accent)
        }
        c.center(
            x,
            y,
            &d.to_string(),
            14,
            if today == date {
                INK
            } else if j % 7 > 4 {
                c.accent
            } else {
                TEXT
            },
        );
    }
}

fn files_mark(theme: crate::config::Theme) -> &'static tiny_skia::Pixmap {
    use crate::config::Theme;
    use std::sync::OnceLock;
    static CACHE: [OnceLock<tiny_skia::Pixmap>; 6] = [const { OnceLock::new() }; 6];
    let index = Theme::STYLES.iter().position(|t| *t == theme).unwrap_or(0);
    CACHE[index].get_or_init(|| {
        let svg: &[u8] = match theme {
            Theme::Fireside => include_bytes!("../../files/icons/Fireside.svg"),
            Theme::Momo => include_bytes!("../../files/icons/Momo.svg"),
            Theme::Asa => include_bytes!("../../files/icons/Asa.svg"),
            Theme::Momiji => include_bytes!("../../files/icons/Momiji.svg"),
            Theme::Sakura => include_bytes!("../../files/icons/Sakura.svg"),
            _ => include_bytes!("../../files/icons/Sumire.svg"),
        };
        let tree = resvg::usvg::Tree::from_data(svg, &Default::default()).expect("Files icon");
        let mut img = tiny_skia::Pixmap::new(96, 96).unwrap();
        let k = 96.0 / tree.size().width();
        resvg::render(&tree, tiny_skia::Transform::from_scale(k, k), &mut img.as_mut());
        img
    })
}

#[test]
fn files_icons_render() {
    for theme in crate::config::Theme::STYLES {
        let icon = files_mark(theme);
        assert!(icon.pixels().iter().any(|p| p.alpha() == 255));
        assert_eq!(icon.pixels()[0].alpha(), 0);
    }
}
