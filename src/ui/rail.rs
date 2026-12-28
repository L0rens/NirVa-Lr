use super::*;
pub fn draw(c: &mut Canvas, m: &Model, output: &str) {
    let x = c.w / 2;
    c.rect(0, 0, c.w, c.h, 0, BG);
    c.rect(c.w - 1, 0, 1, c.h, 0, LINE);
    let gap = (c.h / 20).clamp(25, 46);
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
        let y = gap * 2 / 3 + i as i32 * gap;
        let hot = c.hot(Hit(2, y - gap / 2, c.w - 4, gap, act));
        if hot {
            c.rect(9, y - gap / 2 + 2, 40, gap - 4, 10, TILE)
        }
        c.center(x, y, icon, 18, if hot || i == 0 { c.accent } else { TEXT });
    }
    let active = m.desktops.active.get(output).copied().unwrap_or(1);
    let n = m.config.workspaces.max(active.clamp(1, 10) as usize) as i32;
    let top = gap * 6 + 10;
    let bottom = c.h - 4 * gap - 20;
    let step = ((bottom - top) / n).clamp(16, 44);
    c.rect(15, top, 28, 1, 0, LINE);
    for i in 0..n {
        let y = (top + bottom - (n - 1) * step) / 2 + i * step;
        let on = active == i as i64 + 1;
        let hot = c.hot(Hit(3, y - step / 2, 52, step, Workspace(i as i64 + 1)));
        if hot || on {
            c.rect(
                12,
                y - step / 2 + 1,
                34,
                step - 2,
                9,
                if on { c.accent } else { TILE },
            )
        }
        c.center(x, y, bar::NUM[i as usize], 13, if on { INK } else { TEXT });
        if m.desktops.used.contains(&(i as i64 + 1)) && !on {
            c.rect(5, y - 2, 4, 4, 2, c.accent)
        }
    }
    c.rect(15, bottom, 28, 1, 0, LINE);
    for (i, (s, a)) in [
        (if m.dnd { "" } else { "" }, Toggle(Page::History)),
        ("", Theme),
        ("", Toggle(Page::Power)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = c.h - gap * (4 - i as i32) + gap / 2;
        let hot = c.hot(Hit(0, y - gap / 2, c.w, gap, a));
        c.center(x, y, s, 17, if hot || i == 1 { c.accent } else { TEXT });
    }
    c.hot(Hit(0, c.h - gap, c.w, gap, Toggle(Page::Calendar)));
    c.center(
        x,
        c.h - gap / 2,
        &m.clock.format("%H:%M").to_string(),
        13,
        TEXT,
    );
}
pub fn player(c: &mut Canvas, m: &Model, photo: Option<&Pixmap>) {
    let t = &m.track;
    let art = t.art.as_deref().or(photo);
    if let Some(img) = art {
        let size = img.width().min(img.height());
        if let Some(square) = img.clone_rect(
            tiny_skia::IntRect::from_xywh(((img.width() - size) / 2) as i32, 0, size, size)
                .unwrap(),
        ) {
            c.image(16, 16, 146, 146, &square);
        }
    }
    c.label(
        185,
        38,
        278,
        if t.title.is_empty() {
            "Музыка"
        } else {
            &t.title
        },
        19,
        true,
        TEXT,
    );
    c.label(
        185,
        67,
        283,
        if t.artist.is_empty() {
            "Ожидание плеера"
        } else {
            &t.artist
        },
        14,
        false,
        MUTED,
    );
    c.button(Hit(474, 14, 30, 30, Close), "×", false);
    for (i, &v) in m.spectrum.iter().enumerate() {
        let h = (v * 24.) as i32 + 3;
        c.rect(186 + i as i32 * 9, 99 - h / 2, 5, h, 2, c.accent);
    }
    if t.duration > 0.0 {
        let width = (284.0 * (t.position / t.duration).clamp(0.0, 1.0)) as i32;
        c.rect(186, 119, 284, 3, 1, LINE);
        if width > 0 {
            c.rect(186, 119, width, 3, 1, c.accent);
        }
    }
    for (i, (key, s)) in [
        ("prev", ""),
        ("play", if t.playing { "" } else { "" }),
        ("next", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 238 + i as i32 * 87;
        let hot = c.hot(Hit(x - 31, 120, 62, 47, Adjust(key)));
        c.center(
            x,
            148,
            s,
            if i == 1 { 23 } else { 17 },
            if hot { TEXT } else { c.accent },
        );
    }
}
pub fn control(c: &mut Canvas, m: &Model, photo: Option<&Pixmap>) {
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
    if let Some(img) = t.art.as_deref().or(photo) {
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
    for (y, icon, k, v) in [
        (372, "", "vol", m.stats.volume),
        (412, "", "lux", m.stats.light),
    ] {
        c.center(36, y, icon, 17, TEXT);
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
