use super::*;
use crate::config::Theme as Palette;
use shortcuts::GROUPS;
pub const HELP: usize = 4;
pub const COUNT: usize = HELP + GROUPS.len();
pub fn previous(i: usize) -> usize {
    if i == HELP { 1 } else { i.saturating_sub(1) }
}
pub fn next(i: usize) -> usize {
    if i == 3 {
        COUNT
    } else if i + 1 == COUNT {
        1
    } else {
        i + 1
    }
}

pub(crate) fn mark(t: Palette) -> &'static Pixmap {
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
fn appearance(c: &mut Canvas, m: &Model, photo: bool) {
    let t = m.config.theme;
    let r = m.config.rail;
    let g = &m.gallery;
    for (j, p) in Palette::STYLES.into_iter().enumerate() {
        let x = 89 + 112 * j as i32;
        let hot = c.hot(Hit(x - 51, 74, 102, 89, Style(p)));
        if t == p || hot {
            c.rect(x - 50, 74, 100, 89, 12, TILE);
        }
        c.image(x - 24, 82, 48, 48, mark(p));
        c.center(x, 144, p.name(), 14, if t == p { c.accent } else { TEXT });
        if t == p {
            c.rect(x - 14, 160, 28, 3, 1, c.accent);
        }
    }
    c.label(34, 193, 192, "Обои", 15, true, TEXT);
    let status = if !g.status.is_empty() {
        &g.status
    } else if photo {
        "Фон выбран"
    } else {
        "Выбери изображение"
    };
    c.label(122, 193, 260, status, 13, false, MUTED);
    let library = g.dir == crate::services::walls::library();
    link(
        c,
        Hit(365, 175, 114, 36, Browse(if library { 1 } else { 0 })),
        if library {
            "+ Добавить"
        } else {
            "Коллекция"
        },
    );
    if !library {
        link(c, Hit(480, 175, 54, 36, Browse(2)), "Вверх");
    }
    if g.offset > 0 {
        link(c, Hit(533, 175, 32, 36, Browse(-1)), "‹");
    }
    if g.offset + 6 < g.files.len() {
        link(c, Hit(565, 175, 32, 36, Browse(4)), "›");
    }
    if g.files.is_empty() {
        c.rect(34, 218, 558, 60, 10, TILE);
        c.center(
            313,
            248,
            if library {
                "Добавь обои из своей папки"
            } else {
                "В этой папке нет изображений"
            },
            14,
            MUTED,
        );
    }
    for (j, p) in g.files.iter().skip(g.offset).take(6).enumerate() {
        let x = 34 + 94 * j as i32;
        let hot = c.hot(Hit(x, 213, 88, 79, Choose(j)));
        c.rect(x, 215, 88, 45, 5, if hot { c.accent } else { TILE });
        if let Some(img) = g.thumbs.get(j).and_then(Option::as_ref) {
            c.image(x + 2, 217, 84, 41, img);
        } else {
            c.center(x + 44, 237, if p.is_dir() { "" } else { "" }, 17, MUTED);
        }
        c.label(
            x + 2,
            276,
            86,
            &p.file_name().unwrap_or_default().to_string_lossy(),
            11,
            false,
            MUTED,
        );
    }
    c.rect(34, 298, 558, 1, 0, LINE);
    c.label(34, 331, 168, "Акцент", 15, true, TEXT);
    for j in 0..5 {
        let x = 370 + 51 * j;
        let hot = c.hot(Hit(
            x - 21,
            311,
            42,
            40,
            RailSettings(crate::config::Rail { tint: j as u8, ..r }),
        ));
        if hot || r.tint == j as u8 {
            c.rect(x - 17, 314, 34, 34, 17, TEXT);
            c.rect(x - 15, 316, 30, 30, 15, BG);
        }
        c.rect(x - 12, 319, 24, 24, 12, t.tint(j as u8));
    }
    c.label(34, 385, 230, "Панель", 15, true, TEXT);
    for (j, right) in [false, true].into_iter().enumerate() {
        c.button(
            Hit(
                360 + 119 * j as i32,
                366,
                112,
                38,
                RailSettings(crate::config::Rail { right, ..r }),
            ),
            if right { "Справа" } else { "Слева" },
            right == r.right,
        );
    }
}

pub(super) fn draw(c: &mut Canvas, m: &Model, photo: Option<&Pixmap>) {
    let i = m.lesson;
    let r = m.config.rail;
    c.language = r.language;
    if i == 3 {
        return finish(c, m.config.theme);
    }
    c.rect(0, 0, c.w, c.h, 20, BG);
    link(c, Hit(565, 13, 44, 44, Close), "×");
    if i == 0 {
        c.image(253, 42, 120, 120, mark(m.config.theme));
        c.center(313, 209, "Добро пожаловать в Nivra", 28, TEXT);
        c.center(
            313,
            252,
            "Освой управление окнами и выбери оформление.",
            16,
            MUTED,
        );
        for (j, name) in ["Русский", "Українська", "English", "Magyar"]
            .iter()
            .enumerate()
        {
            c.button(
                Hit(
                    37 + 140 * j as i32,
                    305,
                    132,
                    42,
                    RailSettings(crate::config::Rail {
                        language: j as u8,
                        ..r
                    }),
                ),
                name,
                r.language == j as u8,
            );
        }
        c.center(
            313,
            389,
            "Вернуться сюда можно командой nivra tour.",
            14,
            MUTED,
        );
    } else {
        let title = match i {
            1 => "Горячие клавиши",
            2 => "Оформление",
            _ => GROUPS[i - HELP].0,
        };
        c.label(34, 38, 510, title, 24, true, TEXT);
        if i == 1 {
            let dev = crate::dev::active();
            for (j, (desc, k)) in [
                ("Открыть терминал", if dev { "F6" } else { "Super + Enter" }),
                ("Найти приложение", if dev { "F8" } else { "Super + A" }),
                ("Закрыть окно", "Alt + F4"),
                (
                    "Перейти на другой стол",
                    if dev {
                        "Ctrl + Alt + 1–0"
                    } else {
                        "Super + 1–0"
                    },
                ),
                ("Открепить окно или вернуть в сетку", "Ctrl + W"),
                ("Разделить Kitty вправо или вниз", "Ctrl + Shift + → / ↓"),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 96 + j as i32 * 48;
                c.label(34, y, 350, desc, 15, false, TEXT);
                let width = c.measure(k, 14, true) + 26;
                c.rect(592 - width, y - 16, width, 32, 8, TILE);
                c.center(592 - width / 2, y, k, 14, c.accent);
            }
            link(
                c,
                Hit(28, 364, 214, 44, Lesson(HELP)),
                "Все сочетания клавиш  →",
            );
        } else if i == 2 {
            appearance(c, m, photo.is_some());
        } else {
            for (j, (k, desc)) in GROUPS[i - HELP].1.iter().enumerate() {
                let y = 86 + 27 * j as i32;
                c.label(32, y, 308, desc, 14, false, TEXT);
                c.label(
                    593 - c.measure(k, 14, true).min(250),
                    y,
                    251,
                    k,
                    14,
                    true,
                    c.accent,
                );
            }
        }
    }
    c.rect(30, 423, 566, 1, 0, LINE);
    if i > 0 {
        link(c, Hit(16, 435, 126, 42, Lesson(previous(i))), "←  Назад");
    }
    let (start, end) = if i < HELP { (0, HELP) } else { (HELP, COUNT) };
    for j in start..end {
        let x = 313 + ((j - start) as i32 * 2 - (end - start) as i32 + 1) * 12;
        let hot = c.hot(Hit(x - 12, 436, 24, 40, Lesson(j)));
        let d = if i == j { 14 } else { 6 };
        c.rect(
            x - d / 2,
            453,
            d,
            6,
            3,
            if hot || i == j { c.accent } else { LINE },
        );
    }
    let label = match i {
        0 => "Начать",

        n if n + 1 == COUNT => "К обзору",
        _ => "Далее  →",
    };
    c.button(Hit(460, 436, 136, 40, Lesson(next(i))), label, true);
}

#[test]
fn four_steps_without_forced_reference() {
    assert_eq!([next(0), next(1), next(2), next(3)], [1, 2, 3, COUNT]);
    assert_eq!(previous(HELP), 1);
    assert_eq!(next(COUNT - 1), 1);
    for (_, rows) in GROUPS {
        assert!(rows.len() <= 13);
    }
}

fn finish(c: &mut Canvas, theme: Palette) {
    c.rect(0, 0, c.w, c.h, 20, BG);
    c.label(28, 33, 420, "NIVRA · ПЕРВЫЙ ЗАПУСК", 13, true, MUTED);
    let back = c.hot(Hit(466, 12, 134, 42, Lesson(2)));
    c.center(536, 33, "←  Назад", 14, if back { c.accent } else { MUTED });
    c.label(28, 95, 570, "Ты на месте.", 28, true, TEXT);
    c.label(
        28,
        139,
        570,
        "Теперь сделай это пространство своим.",
        18,
        false,
        MUTED,
    );
    c.rect(28, 165, 570, 1, 0, LINE);
    c.label(
        28,
        195,
        570,
        "Рабочий стол, рождённый из любопытства и созданный для тех,",
        16,
        false,
        TEXT,
    );
    c.label(
        28,
        220,
        570,
        "кто предпочитает идти своим путём.",
        16,
        false,
        TEXT,
    );
    c.label(28, 275, 570, "Nivra.", 20, true, c.accent);
    c.label(28, 311, 570, "Создано emptyroom", 15, false, MUTED);
    let roots = "С гордостью — с украинскими корнями";
    c.label(28, 342, 520, roots, 15, false, MUTED);
    let x = 38 + c.measure(roots, 15, false);
    c.rect(x, 336, 20, 6, 0, 0x0057b7);
    c.rect(x, 342, 20, 6, 0, 0xffd700);
    c.image(488, 254, 100, 100, mark(theme));
    let hot = c.hot(Hit(28, 390, 570, 48, Lesson(COUNT)));
    c.rect(28, 390, 570, 48, 12, if hot { TEXT } else { c.accent });
    c.center(313, 414, "Войти в Nivra →", 17, if hot { BG } else { INK });
    c.center(313, 462, "Спасибо, что ты здесь.", 13, MUTED);
}

#[test]
fn finish_follows_theme() {
    let config = crate::config::Config::parse(crate::config::DEFAULT).unwrap();
    let fonts = Fonts::load(&config.font).unwrap();
    for theme in Palette::STYLES {
        let mut c = Canvas::new(626, 488, 1, &fonts, theme.accent(), None);
        c.language = 1;
        finish(&mut c, theme);
        for (y, rgb) in [(70, theme.colors()[0]), (410, theme.accent())] {
            let p = c.pix.pixel(50, y).unwrap().demultiply();
            assert_eq!(
                [p.red(), p.green(), p.blue()],
                [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8]
            );
        }
    }
}

pub(super) fn themes(c: &mut Canvas, m: &Model, photo: bool) {
    c.language = m.config.rail.language;
    c.rect(0, 0, c.w, c.h, 20, BG);
    c.label(34, 38, 510, "Оформление", 24, true, TEXT);
    link(c, Hit(565, 13, 44, 44, Close), "×");
    appearance(c, m, photo);
    c.rect(30, 423, 566, 1, 0, LINE);
    c.label(34, 456, 340, "1–5   ·   Esc", 14, false, MUTED);
    c.button(Hit(460, 436, 136, 40, Close), "Готово", true);
}
