mod bar;
pub mod examples;
mod gallery;
mod hud;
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
}
pub fn size(page: Page) -> (i32, i32) {
    match page {
        Page::Settings => (632, 540),
        Page::PanelSettings => (414, 390),
        Page::Tour => (626, 488),
        Page::Dash => (866, 386),
        Page::Gallery => (750, 480),
        Page::Launcher | Page::Windows => (548, 444),
        Page::Player => (520, 178),
        Page::Control => (447, 574),
        Page::Calendar => (364, 346),
        Page::History => (412, 436),
        Page::Power => (354, 358),
        Page::Confirm(_) => (354, 145),
    }
}
pub struct View<'a> {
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
            return (
                landscape::draw((w * s) as u32, (h * s) as u32, m.config.theme, self.photo),
                vec![],
            );
        }
        let mut c = Canvas::new(w, h, s, self.fonts, m.accent, self.hover);
        if matches!(kind, Kind::Popup | Kind::Toast) {
            c.card();
        }
        match kind {
            Kind::Clock => hud::clock(&mut c, m),
            Kind::Island => rail::island(&mut c, m),
            Kind::Graph => hud::graph(&mut c, m),
            Kind::Bar if m.config.panel == crate::config::Panel::Rail => {
                rail::draw(&mut c, m, output)
            }
            Kind::Bar => bar::bar(&mut c, m, output, self.phase),
            Kind::Popup => match m.page {
                Some(Page::Player) => hud::media(&mut c, m, true),
                Some(Page::Settings) => settings::draw(&mut c, m),
                Some(Page::PanelSettings) => rail::settings(&mut c, m),
                Some(Page::Tour) => tour::draw(&mut c, m, self.photo),
                Some(Page::Dash) => hud::dashboard(&mut c, m),
                Some(Page::Gallery) => gallery::draw(&mut c, m),
                Some(Page::Launcher | Page::Windows) => launcher(&mut c, m),
                Some(Page::Control) if m.config.panel == crate::config::Panel::Rail => {
                    rail::control(&mut c, m)
                }
                Some(Page::Control) => hud::control(&mut c, m),
                Some(Page::Calendar) => calendar(&mut c, m),
                Some(Page::Power) => power(&mut c, m),
                Some(Page::History) => history(&mut c, m),
                Some(Page::Confirm(n)) => {
                    c.label(22, 39, c.w - 45, &format!("{}?", POWER[n]), 20, true, TEXT);
                    c.button(Hit(20, 82, 145, 42, Close), "Отмена", false);
                    c.button(Hit(178, 82, 155, 42, Power(n)), "Подтвердить", true);
                }
                None => {}
            },
            Kind::Toast => {
                if let Some((msg, _)) = &m.toast {
                    c.logo(19, c.h / 2, c.accent);
                    c.label(54, c.h / 2, c.w - 70, msg, 15, true, TEXT);
                } else if let Some(n) = m.current() {
                    c.hot(Hit(0, 0, w, h, Dismiss(n.id)));
                    c.label(18, 20, w - 55, &n.app, 12, true, c.accent);
                    if m.desktop.previews {
                        c.label(18, 43, w - 36, &n.title, 15, true, TEXT);
                        c.label(18, 67, w - 36, &n.body, 13, false, MUTED);
                    } else {
                        c.label(18, 51, w - 36, "Новое уведомление", 15, true, TEXT);
                    }
                    c.center(w - 22, 20, "×", 18, MUTED);
                }
            }
            _ => {}
        }
        (c.pix, c.hits)
    }
}
fn launcher(c: &mut Canvas, m: &Model) {
    c.image(19, 13, 40, 40, tour::mark(m.config.theme));
    c.label(
        68,
        33,
        160,
        if m.page == Some(Page::Windows) {
            "Окна"
        } else {
            "Приложения"
        },
        17,
        true,
        TEXT,
    );
    c.label(c.w - 132, 33, 120, "Esc    Закрыть", 12, false, MUTED);
    c.rect(18, 58, c.w - 36, 53, 14, TILE);
    c.center(42, 84, "", 16, c.accent);
    let empty = m.query.is_empty();
    let windows = m.page == Some(Page::Windows);
    c.label(
        64,
        84,
        c.w - 105,
        if empty && windows {
            "Поиск по окнам…"
        } else if empty {
            "Найти приложение…"
        } else {
            &m.query
        },
        18,
        false,
        if empty { MUTED } else { TEXT },
    );
    if !windows && m.query.starts_with('=') {
        let val = crate::calc::eval(&m.query);
        c.label(29, 164, 470, "Результат", 14, true, c.accent);
        c.label(
            29,
            232,
            485,
            val.as_deref().unwrap_or("..."),
            33,
            true,
            TEXT,
        );
        if val.is_some() {
            c.button(Hit(29, 350, 490, 55, Copy), "Копировать", true)
        }
        return;
    }
    let matches = m.matches();
    if matches.is_empty() {
        c.center(c.w / 2, 215, "Ничего не найдено", 16, MUTED)
    }
    for (i, &id) in matches
        .iter()
        .enumerate()
        .skip(m.selected.saturating_sub(4))
        .take(5)
    {
        let app = &m.catalog()[id];
        let y = 124 + 55 * (i - m.selected.saturating_sub(4)) as i32;
        let on = i == m.selected;
        let hot = c.hot(Hit(18, y, c.w - 36, 51, App(id)));
        if on || hot {
            c.rect(18, y, c.w - 36, 51, 13, TILE);
            if on {
                c.rect(18, y + 12, 3, 27, 1, c.accent);
            }
        }
        let ink = if on { c.accent } else { TEXT };
        c.rect(29, y + 8, 35, 35, 11, if on { BG } else { TILE });
        let icon = if id == 0 && !windows && !m.query.starts_with('>') {
            "".into()
        } else {
            app.name.chars().take(1).collect::<String>().to_uppercase()
        };
        c.center(46, y + 25, &icon, 15, if on { c.accent } else { MUTED });
        c.label(78, y + 24, c.w - 153, &app.name, 16, true, ink);
        if on {
            c.label(c.w - 89, y + 25, 64, "Enter", 13, true, c.accent)
        }
    }
    c.rect(25, 404, c.w - 50, 1, 0, LINE);
    c.label(
        29,
        423,
        c.w - 120,
        "↑ ↓    Выбор      ·      Enter    Запустить",
        12,
        false,
        MUTED,
    );
    c.label(
        c.w - 75,
        423,
        65,
        &matches.len().to_string(),
        12,
        true,
        c.accent,
    );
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
