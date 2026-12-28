use super::*;
use crate::config::Theme as Palette;
use shortcuts::GROUPS;
pub const COUNT: usize = 2 + GROUPS.len();

pub(super) fn mark(t: Palette) -> &'static Pixmap {
    use std::sync::OnceLock;
    static MARKS: [OnceLock<Pixmap>; 5] = [const { OnceLock::new() }; 5];
    let i = Palette::STYLES.iter().position(|&x| x == t).unwrap_or(0);
    MARKS[i].get_or_init(|| Pixmap::decode_png(crate::fetch::logo(t)).expect("bundled logo"))
}

fn link(c: &mut Canvas, hit: Hit, text: &str) {
    let hot = c.hot(hit);
    c.center(
        hit.0 + hit.2 / 2,
        hit.1 + hit.3 / 2,
        text,
        15,
        if hot { c.accent } else { TEXT },
    );
}
fn picker(c: &mut Canvas, t: Palette, photo: bool) {
    c.label(25, 28, 140, "Nivra", 20, true, TEXT);
    c.label(
        165,
        28,
        315,
        if photo {
            "Выбери тему клавишами 1–5"
        } else {
            "Обои не добавлены · выбери тему 1–5"
        },
        14,
        false,
        MUTED,
    );
    link(c, Hit(490, 6, 40, 40, Close), "×");
    for (j, p) in Palette::STYLES.into_iter().enumerate() {
        let x = 65 + 102 * j as i32;
        let hot = c.hot(Hit(x - 49, 49, 98, 87, Style(p)));
        let d = if hot { 58 } else { 52 };
        c.image(x - d / 2, 77 - d / 2, d, d, mark(p));
        c.center(
            x,
            119,
            p.name(),
            14,
            if t == p || hot { c.accent } else { TEXT },
        );
        if t == p {
            c.rect(x - 18, 136, 36, 3, 1, c.accent);
        }
    }
    c.rect(23, 140, 492, 1, 0, LINE);
    link(
        c,
        Hit(10, 145, 151, 43, Toggle(Page::Gallery)),
        if photo {
            "Сменить обои"
        } else {
            "Добавить обои"
        },
    );
    link(c, Hit(236, 145, 149, 43, Lesson(1)), "Знакомство  →");
    link(
        c,
        Hit(157, 145, 78, 43, Toggle(Page::PanelSettings)),
        "Панель",
    );
    c.button(Hit(396, 148, 121, 37, Close), "Начать", true);
}
pub(super) fn draw(c: &mut Canvas, m: &Model, photo: Option<&Pixmap>) {
    let i = m.lesson;
    if i == 0 {
        return picker(c, m.config.theme, photo.is_some());
    }
    let title = if i == 1 {
        "Первые шаги"
    } else {
        GROUPS[i - 2].0
    };
    c.label(30, 37, 405, title, 24, true, TEXT);
    c.label(
        477,
        38,
        86,
        &format!("{}  /  {}", i, COUNT - 1),
        14,
        false,
        MUTED,
    );
    link(c, Hit(565, 14, 44, 44, Close), "×");
    c.rect(29, 69, 568, 1, 0, LINE);
    if i == 1 {
        let dev = crate::dev::active();
        for (j, (icon, heading, key, body)) in [
            (
                "",
                "Найди приложение",
                if dev { "F8" } else { "Super + A" },
                "Введи первые буквы названия и нажми Enter.",
            ),
            (
                "",
                "Открой Kitty",
                if dev { "F6" } else { "Super + T" },
                "Ctrl + Shift + → / ↓ делит окно. Ctrl + Shift + 3 даёт три панели.",
            ),
            (
                "",
                "Открой шторку",
                if dev { "F9" } else { "Super + Space" },
                "Включи трек и перейди в «Музыку» клавишей Tab.",
            ),
            (
                "",
                "Подбери обои",
                "Super + Shift + W",
                "Каждая тема запоминает свой фон. Галерея есть и слева.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 106 + 83 * j as i32;
            c.center(44, y, icon, 17, c.accent);
            c.label(75, y, 312, heading, 17, true, TEXT);
            c.label(442, y, 158, key, 14, true, c.accent);
            c.label(75, y + 29, 515, body, 15, false, MUTED);
        }
    } else {
        for (j, (key, desc)) in GROUPS[i - 2].1.iter().enumerate() {
            let compact = crate::dev::active() && GROUPS[i - 2].0 == "Рабочие столы";
            if compact && j == 0 {
                c.label(
                    30,
                    394,
                    570,
                    "В dev    F3  Столы     F4  Панель     Ctrl + Alt + 1–0  Перейти",
                    14,
                    true,
                    c.accent,
                );
            }
            let y = 94 + if compact { 25 } else { 28 } * j as i32;
            c.label(30, y, 308, desc, 14, false, TEXT);
            let x = 595 - c.measure(key, 14, true).min(254);
            c.label(x, y, 254, key, 14, true, c.accent);
        }
    }
    c.rect(29, 427, 568, 1, 0, LINE);
    link(c, Hit(12, 435, 118, 44, Lesson(i - 1)), "←  Назад");
    for j in 1..COUNT {
        let x = 313 + (j as i32 - 4) * 24;
        let hot = c.hot(Hit(x - 12, 435, 24, 44, Lesson(j)));
        let d = if i == j { 14 } else { 5 };
        c.rect(
            x - d / 2,
            455,
            d,
            5,
            2,
            if hot || i == j { c.accent } else { LINE },
        );
    }
    link(
        c,
        Hit(456, 435, 155, 44, Lesson(i + 1)),
        if i + 1 == COUNT {
            "Готово"
        } else if i == 1 {
            "Все клавиши  →"
        } else {
            "Дальше  →"
        },
    );
}
