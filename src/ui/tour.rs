use super::*;
use crate::config::Theme as Palette;
use shortcuts::GROUPS;
pub const COUNT: usize = 2 + GROUPS.len();

fn mark(t: Palette) -> &'static Pixmap {
    use std::sync::OnceLock;
    static MARKS: [OnceLock<Pixmap>; 5] = [const { OnceLock::new() }; 5];
    let i = Palette::STYLES.iter().position(|&x| x == t).unwrap_or(0);
    MARKS[i].get_or_init(|| Pixmap::decode_png(crate::fetch::logo(t)).expect("bundled logo"))
}

pub(super) fn draw(c: &mut Canvas, m: &Model, photo: Option<&Pixmap>) {
    let i = m.lesson;
    let t = m.config.theme;
    c.rect(204, 20, 1, 508, 0, LINE);
    c.image(22, 21, 48, 48, mark(t));
    c.label(78, 45, 115, "Nivra", 22, true, TEXT);
    for (j, name) in ["Оформление", "После HyDE"]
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
        0 => "Выбери тему",
        1 => "Что меняется после HyDE",
        _ => GROUPS[i - 2].0,
    };
    c.label(238, 46, 572, title, 25, true, TEXT);
    match i {
        0 => {
            c.label(
                238,
                83,
                576,
                "Нажми на название или клавишу от 1 до 5. Выбор сохранится.",
                15,
                false,
                MUTED,
            );
            for (j, p) in Palette::STYLES.into_iter().enumerate() {
                let y = 143 + j as i32 * 58;
                let hot = c.hot(Hit(230, y - 26, 204, 52, Style(p)));
                if hot || p == t {
                    c.rect(230, y - 26, 204, 52, 12, TILE);
                }
                c.label(243, y, 20, &(j + 1).to_string(), 13, false, MUTED);
                c.label(
                    267,
                    y,
                    94,
                    p.name(),
                    16,
                    p == t,
                    if p == t { c.accent } else { TEXT },
                );
                for (k, v) in [p.colors()[0], p.colors()[2], p.accent()]
                    .into_iter()
                    .enumerate()
                {
                    c.rect(361 + 20 * k as i32, y - 8, 16, 16, 8, v);
                }
            }
            let preview = landscape::draw(342, 196, t, photo);
            c.image(464, 118, 342, 196, &preview);
            if photo.is_none() {
                c.image(565, 148, 140, 140, mark(t));
            }
            c.label(464, 343, 328, t.name(), 21, true, TEXT);
            c.label(
                464,
                377,
                340,
                if photo.is_some() {
                    "Фон этой темы"
                } else {
                    "Пока без обоев"
                },
                14,
                false,
                MUTED,
            );
            c.button(
                Hit(237, 414, 196, 38, Toggle(Page::Gallery)),
                "Выбрать обои",
                false,
            );
            c.label(
                464,
                432,
                336,
                "Super + Shift + T   ·   Сменить тему",
                14,
                false,
                MUTED,
            );
        }
        1 => {
            for (j, (heading, a, b)) in [
                (
                    "Одна оболочка на Rust",
                    "Nivra рисует панель, меню приложений и уведомления.",
                    "Для них не нужно отдельно запускать Waybar и Rofi.",
                ),
                (
                    "Знакомые клавиши",
                    "Super + T открывает Kitty с Fish. Их настройки остаются.",
                    "Super + / возвращает к списку клавиш в любой момент.",
                ),
                (
                    "Свои обои и эмблемы",
                    "Для каждой темы можно сохранить отдельный фон.",
                    "В Kitty набери fastfetch, чтобы увидеть эмблему темы.",
                ),
                (
                    "Возврат к HyDE",
                    "Если профиль установлен через nivra install, команда",
                    "nivra restore вернёт сохранённый профиль. Перезайди в сеанс.",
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
