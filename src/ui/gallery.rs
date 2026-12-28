use super::*;
use crate::services::walls;
pub(super) fn draw(c: &mut Canvas, m: &Model) {
    let g = &m.gallery;
    let lib = g.dir == walls::library();
    header(
        c,
        if lib {
            "NIVRA   /   Обои"
        } else {
            "NIVRA   /   Добавить обои"
        },
    );
    c.button(Hit(18, 60, 158, 36, Browse(0)), "Коллекция", lib);
    c.button(Hit(184, 60, 147, 36, Browse(1)), "+ Добавить", !lib);
    c.button(Hit(339, 60, 96, 36, Browse(2)), "Вверх", false);
    c.button(Hit(443, 60, 106, 36, Browse(3)), "Сброс", false);
    c.button(Hit(610, 60, 54, 36, Browse(-1)), "<", false);
    c.button(Hit(674, 60, 54, 36, Browse(4)), ">", false);
    if g.files.is_empty() {
        c.center(
            c.w / 2,
            215,
            if lib {
                "Коллекция пока пуста"
            } else {
                "В папке нет изображений"
            },
            19,
            TEXT,
        );
        c.center(c.w / 2, 252, "PNG  /  JPEG  /  WEBP", 14, MUTED);
    }
    for (i, p) in g.files.iter().skip(g.offset).take(6).enumerate() {
        let x = 18 + 240 * (i % 3) as i32;
        let y = 116 + 151 * (i / 3) as i32;
        let hot = c.hot(Hit(x, y, 230, 141, Choose(i)));
        let on = hot || m.selected == i;
        c.rect(x, y, 230, 141, 0, if on { c.accent } else { LINE });
        c.rect(x + 1, y + 1, 228, 139, 0, TILE);
        if let Some(img) = &g.thumbs[i] {
            c.image(x + 5, y + 5, 220, 104, img)
        } else {
            c.center(
                x + 115,
                y + 54,
                if p.is_dir() { "[ DIR ]" } else { "..." },
                17,
                MUTED,
            )
        }
        let text = p.file_name().unwrap_or_default().to_string_lossy();
        c.label(
            x + 10,
            y + 123,
            210,
            &text,
            13,
            true,
            if on { c.accent } else { TEXT },
        );
    }
    let status = if !g.status.is_empty() {
        g.status.clone()
    } else if lib {
        "Выбери фон или добавь свой файл".into()
    } else {
        g.dir.display().to_string()
    };
    c.label(20, 448, 594, &status, 13, false, MUTED);
    c.label(
        624,
        448,
        110,
        &format!(
            "{:02} / {:02}",
            1 + g.offset / 6,
            g.files.len().div_ceil(6).max(1)
        ),
        14,
        true,
        c.accent,
    );
}
