use super::*;
pub fn draw(c: &mut Canvas, m: &Model, output: &str) {
    let x = c.w / 2;
    let gap = (c.h / 18).clamp(22, c.w - 3);
    let icon_size = c.w * 2 / 5;
    c.surface(
        0,
        0,
        c.w,
        c.h,
        if m.config.rail.inset == 0 { 0 } else { 15 },
        BG,
        204,
    );
    for (i, (icon, act)) in [
        ("", Toggle(Page::Launcher)),
        ("", Terminal),
        ("", Files),
        ("", Toggle(Page::Player)),
        ("", Toggle(Page::Gallery)),
        ("", Toggle(Page::Control)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 11 + gap / 2 + i as i32 * gap;
        let hot = c.hot(Hit(2, y - gap / 2, c.w - 4, gap, act));
        if hot {
            c.rect(4, y - gap / 2 + 2, c.w - 8, gap - 4, 10, TILE)
        }
        if i == 0 {
            let d = gap.min(c.w * 3 / 4);
            c.image(x - d / 2, y - d / 2, d, d, tour::mark(m.config.theme));
            continue;
        }
        c.center(x, y, icon, icon_size, if hot { c.accent } else { TEXT });
    }
    let active = m.desktops.active.get(output).copied().unwrap_or(1);
    let n = m.desktops.visible_count(m.config.workspaces) as i32;
    let top = gap * 6 + 24;
    let bottom = c.h - 3 * gap - 24;
    let step = ((bottom - top) / n).clamp(12, c.w * 4 / 5);
    let mid = (c.h / 2).clamp(top.min(bottom), bottom);
    let first = (mid - (n - 1) * step / 2)
        .max(top + step / 2)
        .min(bottom - n * step + step / 2);
    for i in 0..n {
        let y = first + i * step;
        let id = i as i64 + 1;
        let on = active == id;
        if on {
            c.surface(4, y - step / 2 + 1, c.w - 8, step - 2, 11, c.accent, 42);
        }
        let hot = c.hot(Hit(0, y - step / 2, c.w, step, Workspace(id)));
        if on {
            c.rect(
                if m.config.rail.right { c.w - 4 } else { 1 },
                y - 10,
                3,
                20,
                1,
                c.accent,
            );
        }
        let ink = if on || hot {
            c.accent
        } else if m.desktops.used.contains(&id) {
            TEXT
        } else {
            MUTED
        };
        if m.config.rail.numbers {
            c.center(x, y, bar::NUM[i as usize], (c.w / 3).min(step - 1), ink);
        } else {
            let d = if on { 10 } else { 6 };
            c.rect(x - d / 2, y - d / 2, d, d, d / 2, ink);
        }
    }
    for (i, (s, a)) in [
        (if m.dnd { "" } else { "" }, Toggle(Page::History)),
        ("", Toggle(Page::Themes)),
        ("", Toggle(Page::Power)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = c.h - 11 - gap * (3 - i as i32) + gap / 2;
        let hot = c.hot(Hit(0, y - gap / 2, c.w, gap, a));
        c.center(
            x,
            y,
            s,
            icon_size,
            if hot || i == 1 { c.accent } else { TEXT },
        );
    }
}
pub fn island(c: &mut Canvas, m: &Model) {
    c.surface(0, 0, c.w, c.h, 10, BG, 220);
    let hot = c.hot(Hit(0, 0, 30, 27, Toggle(Page::Player)));
    c.center(15, 13, "", 12, if hot { TEXT } else { c.accent });
    let hot = c.hot(Hit(30, 0, 87, 27, Tab(0)));
    let date = format!(
        "{}  {}",
        DAYS[m.clock.weekday().num_days_from_monday() as usize],
        m.clock.format("%d.%m")
    );
    let song = m.stats.music.trim_matches([' ', '·']);
    c.label(
        33,
        13,
        80,
        if song.is_empty() { &date } else { song },
        12,
        false,
        if hot { c.accent } else { TEXT },
    );
    c.rect(117, 7, 1, 13, 0, LINE);
    let hot = c.hot(Hit(118, 0, 57, 27, Toggle(Page::Calendar)));
    c.center(
        146,
        13,
        &m.clock.format("%H:%M").to_string(),
        12,
        if hot { c.accent } else { TEXT },
    );
}
pub fn control(c: &mut Canvas, m: &Model) {
    let t = &m.track;
    for y in [65, 340, 442, 540] {
        c.rect(23, y, 254, 1, 0, LINE);
    }
    for (y, items) in [
        (
            34,
            [
                ("", Network),
                ("", Bluetooth),
                ("", Toggle(Page::History)),
                ("", Dnd),
            ],
        ),
        (
            572,
            [
                ("", Mixer),
                ("", Toggle(Page::Dash)),
                ("", Power(0)),
                ("", Toggle(Page::Power)),
            ],
        ),
    ] {
        for (i, (icon, a)) in items.into_iter().enumerate() {
            let x = 48 + i as i32 * 68;
            let hot = c.hot(Hit(x - 27, y - 23, 54, 46, a));
            c.center(
                x,
                y,
                icon,
                18,
                if hot || a == Dnd && m.dnd {
                    c.accent
                } else {
                    TEXT
                },
            );
        }
    }
    for r in (26..=63).rev() {
        c.rect(
            183 - r,
            149 - r,
            2 * r,
            2 * r,
            r,
            if r % 5 == 0 { 0x302a35 } else { 0x211c24 },
        );
    }
    c.rect(157, 123, 52, 52, 26, c.accent);
    c.rect(180, 146, 6, 6, 3, INK);
    if let Some(img) = t
        .art
        .as_deref()
        .or_else(|| Some(tour::mark(m.config.theme)))
    {
        let size = img.width().min(img.height());
        if let Some(square) = img.clone_rect(
            tiny_skia::IntRect::from_xywh(((img.width() - size) / 2) as i32, 0, size, size)
                .unwrap(),
        ) {
            c.image(54, 82, 134, 134, &square);
        }
    }
    c.hot(Hit(50, 80, 200, 198, Tab(1)));
    for (y, s, size, col) in [
        (
            242,
            if t.title.is_empty() {
                "Музыка"
            } else {
                &t.title
            },
            17,
            TEXT,
        ),
        (
            266,
            if t.artist.is_empty() {
                "Ожидание плеера"
            } else {
                &t.artist
            },
            13,
            MUTED,
        ),
    ] {
        let w = c.measure(s, size, true).min(254);
        c.label(150 - w / 2, y, 254, s, size, true, col);
    }
    if t.player.is_empty() {
        c.button(
            Hit(44, 287, 212, 38, Toggle(Page::Launcher)),
            "Открыть приложения",
            false,
        );
    } else {
        for (x, k, icon) in [
            (81, "prev", ""),
            (150, "play", if t.playing { "" } else { "" }),
            (219, "next", ""),
        ] {
            let hot = c.hot(Hit(x - 29, 281, 58, 52, Adjust(k)));
            c.center(
                x,
                306,
                icon,
                if x == 150 { 24 } else { 17 },
                if hot { c.accent } else { TEXT },
            );
        }
    }
    for (y, icon, k, v) in [
        (372, "", "vol", m.stats.volume),
        (412, "", "lux", m.stats.light),
    ] {
        c.center(36, y, icon, 17, TEXT);
        if v.is_none() {
            c.label(64, y, 210, "Недоступно", 13, false, MUTED);
            continue;
        }
        c.rect(64, y - 3, 208, 6, 3, LINE);
        if let Some(v) = v {
            let w = 208 * i32::from(v.min(100)) / 100;
            c.rect(64, y - 3, w, 6, 3, c.accent);
            c.rect(57 + w, y - 7, 14, 14, 7, TEXT);
        }
        for j in 0..53 {
            c.hot(Hit(62 + j * 4, y - 17, 4, 34, Set(k, (j * 100 / 52) as u8)));
        }
    }
    let sample = m.samples.back().copied().unwrap_or_default();
    for (x, s, v) in [
        (60, "CPU", sample.cpu),
        (150, "RAM", sample.ram),
        (240, "SSD", m.stats.disk as f32),
    ] {
        c.hot(Hit(x - 41, 447, 82, 90, Tab(2)));
        hud::ring(c, x, 491, 34, v, c.accent);
        c.center(x, 484, &format!("{v:.0}%"), 14, TEXT);
        c.center(x, 502, s, 11, MUTED);
    }
}

pub fn settings(c: &mut Canvas, m: &Model) {
    use crate::config::Rail;
    let r = m.config.rail;
    c.label(24, 30, 130, "Панель", 22, true, TEXT);
    let hot = c.hot(Hit(169, 9, 180, 42, Toggle(Page::Settings)));
    c.center(
        259,
        30,
        "Все настройки  →",
        15,
        if hot { c.accent } else { MUTED },
    );
    let hot = c.hot(Hit(360, 9, 42, 42, Close));
    c.center(381, 30, "×", 21, if hot { TEXT } else { MUTED });
    for (y, name, value, lo, hi) in [
        (84, "Ширина", r.width, 34, 58),
        (133, "Отступ от края", r.inset, 0, 32),
    ] {
        c.label(25, y, 195, name, 15, true, TEXT);
        c.center(300, y, &format!("{value} px"), 15, TEXT);
        for (x, d, s) in [(222, -2, "−"), (352, 2, "+")] {
            let v = (value + d).clamp(lo, hi);
            let next = if y == 84 {
                Rail { width: v, ..r }
            } else {
                Rail { inset: v, ..r }
            };
            c.button(Hit(x, y - 17, 38, 34, RailSettings(next)), s, false);
        }
    }
    for (y, name, l, rgt, a, b) in [
        (
            182,
            "Сторона",
            "Слева",
            "Справа",
            Rail { right: false, ..r },
            Rail { right: true, ..r },
        ),
        (
            231,
            "Рабочие столы",
            "I – X",
            "Точки",
            Rail { numbers: true, ..r },
            Rail {
                numbers: false,
                ..r
            },
        ),
        (
            329,
            "Часы на обоях",
            "Вкл",
            "Выкл",
            Rail { depth: true, ..r },
            Rail { depth: false, ..r },
        ),
        (
            280,
            "Часы сверху",
            "Вкл",
            "Выкл",
            Rail { clock: true, ..r },
            Rail { clock: false, ..r },
        ),
    ] {
        c.label(25, y, 180, name, 15, true, TEXT);
        for (x, text, next) in [(192, l, a), (295, rgt, b)] {
            c.button(Hit(x, y - 18, 95, 36, RailSettings(next)), text, next == r);
        }
    }
    c.rect(25, 367, 365, 1, 0, LINE);
    c.button(
        Hit(
            24,
            383,
            134,
            37,
            RailSettings(Rail {
                language: r.language,
                tint: r.tint,
                ..Rail::default()
            }),
        ),
        "Сбросить",
        false,
    );
    c.button(Hit(174, 383, 216, 37, Tab(3)), "Столы и мониторы", false);
}
