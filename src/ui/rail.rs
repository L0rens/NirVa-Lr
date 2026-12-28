use super::*;
pub fn draw(c: &mut Canvas, m: &Model, output: &str) {
    let x = c.w / 2;
    let gap = (c.h / 20).clamp(23, 43);
    c.surface(5, 8, 42, 6 * gap + 6, 21, BG, 234);
    c.surface(5, c.h - 3 * gap - 14, 42, 3 * gap + 6, 21, BG, 234);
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
            c.rect(9, y - gap / 2 + 2, 34, gap - 4, 17, TILE)
        }
        if i == 0 {
            let d = gap.min(34);
            c.image(x - d / 2, y - d / 2, d, d, tour::mark(m.config.theme));
            continue;
        }
        c.center(x, y, icon, 16, if hot || i == 0 { c.accent } else { TEXT });
    }
    let active = m.desktops.active.get(output).copied().unwrap_or(1);
    let n = m.config.workspaces.max(active.clamp(1, 10) as usize) as i32;
    let top = gap * 6 + 24;
    let bottom = c.h - 3 * gap - 24;
    let step = ((bottom - top) / n).clamp(12, 36);
    c.surface(
        5,
        (top + bottom - n * step) / 2 - 5,
        42,
        n * step + 10,
        21,
        BG,
        234,
    );
    for i in 0..n {
        let y = (top + bottom - (n - 1) * step) / 2 + i * step;
        let on = active == i as i64 + 1;
        let hot = c.hot(Hit(3, y - step / 2, 52, step, Workspace(i as i64 + 1)));
        if hot || on {
            c.rect(
                10,
                y - step / 2 + 1,
                32,
                step - 2,
                16,
                if on { c.accent } else { TILE },
            )
        }
        c.center(x, y, bar::NUM[i as usize], 13, if on { INK } else { TEXT });
        if m.desktops.used.contains(&(i as i64 + 1)) && !on {
            c.rect(8, y - 2, 4, 4, 2, c.accent)
        }
    }

    for (i, (s, a)) in [
        (if m.dnd { "" } else { "" }, Toggle(Page::History)),
        ("", Theme),
        ("", Toggle(Page::Power)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = c.h - 11 - gap * (3 - i as i32) + gap / 2;
        let hot = c.hot(Hit(0, y - gap / 2, c.w, gap, a));
        c.center(x, y, s, 17, if hot || i == 1 { c.accent } else { TEXT });
    }
}
pub fn island(c: &mut Canvas, m: &Model) {
    c.surface(0, 0, c.w, 38, 19, BG, 236);
    let hot = c.hot(Hit(0, 0, 42, 38, Toggle(Page::Player)));
    c.center(22, 19, "", 15, if hot { TEXT } else { c.accent });
    let hot = c.hot(Hit(42, 0, 157, 38, Tab(0)));
    let date = format!(
        "{}, {}",
        DAYS[m.clock.weekday().num_days_from_monday() as usize],
        m.clock.format("%d.%m")
    );
    let song = m.stats.music.trim_matches([' ', '·']);
    c.label(
        45,
        19,
        148,
        if song.is_empty() { &date } else { song },
        14,
        true,
        if hot { c.accent } else { TEXT },
    );
    c.rect(199, 11, 1, 16, 0, LINE);
    let hot = c.hot(Hit(200, 0, 76, 38, Toggle(Page::Calendar)));
    c.center(
        236,
        19,
        &m.clock.format("%H:%M").to_string(),
        15,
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
