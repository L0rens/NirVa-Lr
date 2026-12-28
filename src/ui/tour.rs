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

fn picker(c: &mut Canvas, t: Palette, has_photo: bool) {
    c.label(24, 36, 228, "Оформление", 23, true, TEXT);
    let close = c.hot(Hit(262, 12, 42, 42, Close));
    c.center(282, 33, "×", 21, if close { TEXT } else { MUTED });
    c.label(24, 70, 270, "Нажми 1–5 или выбери мышью", 14, false, MUTED);
    for (j, p) in Palette::STYLES.into_iter().enumerate() {
        let y = 118 + 54 * j as i32;
        let hot = c.hot(Hit(10, y - 26, 292, 52, Style(p)));
        let selected = t == p;
        if selected || hot {
            c.rect(12, y - 25, 288, 50, 12, TILE);
        }
        if selected {
            c.rect(12, y - 12, 3, 24, 1, c.accent);
        }
        c.image(22, y - 20, 40, 40, mark(p));
        c.label(
            76,
            y,
            124,
            p.name(),
            17,
            selected,
            if selected { c.accent } else { TEXT },
        );
        let colors = p.colors();
        for (k, v) in [colors[0], colors[2], p.accent()].into_iter().enumerate() {
            let x = 220 + 20 * k as i32;
            c.rect(x, y - 9, 18, 18, 9, LINE);
            c.rect(x + 1, y - 8, 16, 16, 8, v);
        }
    }
    c.rect(23, 377, 266, 1, 0, LINE);
    let wall = c.hot(Hit(14, 392, 144, 46, Toggle(Page::Gallery)));
    c.center(
        87,
        415,
        if has_photo {
            "Сменить обои"
        } else {
            "Добавить обои"
        },
        14,
        if wall { c.accent } else { TEXT },
    );
    c.button(Hit(167, 394, 122, 42, Lesson(1)), "Дальше  →", true);
}

pub(super) fn draw(c: &mut Canvas, m: &Model, photo: Option<&Pixmap>) {
    let i = m.lesson;
    let t = m.config.theme;
    if i == 0 {
        return picker(c, t, photo.is_some());
    }
    c.rect(204, 20, 1, 508, 0, LINE);
    c.image(22, 21, 48, 48, mark(t));
    c.label(78, 45, 115, "Nivra", 22, true, TEXT);
    for (j, name) in ["Оформление", "Знакомство"]
        .into_iter()
        .chain(GROUPS.iter().map(|g| g.0))
        .enumerate()
    {
        let y = 107 + 41 * j as i32 + if j >= 2 { 44 } else { 0 };
        let hot = c.hot(Hit(13, y - 19, 178, 38, Lesson(j)));
        if i == j || hot {
            c.rect(14, y - 18, 176, 36, 10, TILE);
        }
        c.label(
            27,
            y,
            159,
            name,
            15,
            i == j,
            if i == j { c.accent } else { TEXT },
        );
    }
    c.label(27, 189, 155, "КЛАВИШИ", 11, true, MUTED);
    c.button(Hit(19, 487, 166, 38, Close), "Закрыть   Esc", false);
    let title = match i {
        1 => "Как пользоваться Nivra",
        _ => GROUPS[i - 2].0,
    };
    c.label(238, 46, 572, title, 25, true, TEXT);
    match i {
        1 => {
            for (j, (heading, a, b)) in [
                (
                    "Открой приложение",
                    "Super — клавиша с логотипом Windows. Нажми Super + A,",
                    "начни вводить название и нажми Enter.",
                ),
                (
                    "Разложи окна по столам",
                    "Super + Shift + 2 перенесёт окно на второй стол.",
                    "Чтобы вернуться на первый, нажми Super + 1.",
                ),
                (
                    "Подбери фон к теме",
                    "Открой галерею по Super + Shift + W и выбери обои.",
                    "Каждая тема запоминает свой фон.",
                ),
                (
                    "Посмотри эмблему в Kitty",
                    "Нажми Super + T и введи fastfetch в терминале.",
                    "Все сочетания клавиш доступны по Super + /.",
                ),
            ]
            .iter()
            .enumerate()
            {
                let y = 109 + 96 * j as i32;
                c.label(238, y, 571, heading, 17, true, c.accent);
                c.label(238, y + 29, 571, a, 15, false, TEXT);
                c.label(238, y + 53, 571, b, 15, false, TEXT);
            }
        }
        _ => {
            for (j, (k, d)) in GROUPS[i - 2].1.iter().enumerate() {
                let y = 95 + 32 * j as i32;
                c.label(238, y, 263, k, 14, true, c.accent);
                c.label(506, y, 314, d, 14, false, TEXT);
            }
        }
    }
    c.rect(238, 472, 568, 1, 0, LINE);
    if i > 0 {
        c.button(Hit(238, 487, 105, 38, Lesson(i - 1)), "Назад", false);
    }
    c.label(365, 506, 282, "←  →    Листать разделы", 14, false, MUTED);
    c.button(
        Hit(663, 487, 143, 38, Lesson(i + 1)),
        if i + 1 == COUNT {
            "Готово"
        } else {
            "Дальше"
        },
        true,
    );
}
