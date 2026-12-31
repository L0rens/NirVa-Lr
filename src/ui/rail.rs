use super::*;
pub fn draw(
    c: &mut Canvas,
    m: &Model,
    output: &str,
    phase: f32,
    arrival: f32,
    workspace: Option<f32>,
) {
    let ease = 1. - (1. - phase).powi(3);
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
        let lift = if hot { ease } else { 0. };
        if hot {
            let inset = ((1. - lift) * 4.).round() as i32;
            c.surface(
                4 + inset,
                y - gap / 2 + 2 + inset,
                c.w - 8 - 2 * inset,
                gap - 4 - 2 * inset,
                10,
                c.accent,
                (54. * lift) as u8,
            );
        }
        let y = y - (lift * 2.).round() as i32;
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
    let end = c.h - 3 * gap - 24;
    let slots = ((end - top - 12 * n - 8) / gap).clamp(0, 6) as usize;
    let count = m.tray.len().min(slots);
    let bottom = end - count as i32 * gap;
    if count > 0 {
        c.surface(x - 9, end + 3, 18, 1, 0, c.accent, 105);
        for i in 0..count {
            let cy = bottom + i as i32 * gap + gap / 2;
            let more = i + 1 == count && count < m.tray.len();
            let action = if more {
                Toggle(Page::Tray)
            } else {
                TrayOpen(i)
            };
            let hot = c.hot(Hit(1, cy - gap / 2, c.w - 2, gap, action));
            let t = (arrival * 1.35 - i as f32 * 0.07).clamp(0., 1.);
            let lift = if hot { 1. - (1. - phase).powi(3) } else { 0. };
            let cy = cy + ((1. - t).powi(3) * 9. - lift * 2.).round() as i32;
            if hot {
                let inset = ((1. - lift) * 5.).round() as i32;
                c.surface(
                    3 + inset,
                    cy - gap / 2 + 2 + inset,
                    c.w - 6 - 2 * inset,
                    gap - 4 - 2 * inset,
                    10,
                    c.accent,
                    (62. * lift) as u8,
                )
            }
            if more {
                c.center(x, cy, "•••", 13, c.accent)
            } else {
                badge(
                    c,
                    &m.tray[i],
                    x,
                    cy,
                    (gap - 6).min(21) + (lift * 2. - (1. - t).powi(3) * 7.).round() as i32,
                );
            }
        }
    }
    let step = ((bottom - top) / n).clamp(12, c.w * 4 / 5);
    let mid = (c.h / 2).clamp(top.min(bottom), bottom);
    let first = (mid - (n - 1) * step / 2)
        .max(top + step / 2)
        .min(bottom - n * step + step / 2);
    if (1..=i64::from(n)).contains(&active) {
        let pos = workspace.unwrap_or(active as f32).clamp(1., n as f32);
        let y = first + ((pos - 1.) * step as f32).round() as i32;
        c.surface(4, y - step / 2 + 1, c.w - 8, step - 2, 11, c.accent, 42);
        c.rect(
            if m.config.rail.right { c.w - 4 } else { 1 },
            y - 10,
            3,
            20,
            1,
            c.accent,
        );
    }
    for i in 0..n {
        let y = first + i * step;
        let id = i as i64 + 1;
        let on = active == id;
        let hot = c.hot(Hit(0, y - step / 2, c.w, step, Workspace(id)));
        if hot && !on {
            c.surface(
                4,
                y - step / 2 + 1,
                c.w - 8,
                step - 2,
                11,
                c.accent,
                (23. * ease) as u8,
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
        if hot {
            c.surface(
                3,
                y - gap / 2 + 1,
                c.w - 6,
                gap - 2,
                10,
                c.accent,
                (55. * ease) as u8,
            )
        }
        c.center(
            x,
            y - if hot { (2. * ease).round() as i32 } else { 0 },
            s,
            icon_size,
            if hot || i == 1 { c.accent } else { TEXT },
        );
    }
}
pub fn island(c: &mut Canvas, m: &Model) {
    let phase = m.song_phase(std::time::Instant::now()).0;
    let width = 175 + (161. * phase).round() as i32;
    let height = 27 + (37. * phase).round() as i32;
    let left = (c.w - width) / 2;
    c.surface(
        left,
        0,
        width,
        height,
        10 + (8. * phase) as i32,
        BG,
        220 + (25. * phase) as u8,
    );
    if phase > 0. {
        c.hot(Hit(left, 0, width, height, Toggle(Page::Player)));
        let d = height - 12;
        if let Some(art) = m.track.art.as_deref() {
            c.image(left + 6, 6, d, d, art);
        } else {
            c.center(left + 6 + d / 2, height / 2, "", 16, c.accent);
        }
        let start = left + d + 16;
        let space = width - d - 34;
        let two = height >= 48;
        c.label(
            start,
            if two { height / 2 - 10 } else { height / 2 },
            space,
            &m.track.title,
            15,
            true,
            TEXT,
        );
        if two {
            c.label(
                start,
                height / 2 + 10,
                space,
                &m.track.artist,
                13,
                false,
                c.accent,
            );
        }
        return;
    }
    let x = left;
    let hot = c.hot(Hit(x, 0, 30, 27, Toggle(Page::Player)));
    c.center(x + 15, 13, "", 12, if hot { TEXT } else { c.accent });
    let hot = c.hot(Hit(x + 30, 0, 87, 27, Tab(0)));
    let date = format!(
        "{}  {}",
        DAYS[m.clock.weekday().num_days_from_monday() as usize],
        m.clock.format("%d.%m")
    );
    let song = if m.track.title.is_empty() {
        m.stats.music.as_str()
    } else {
        m.track.title.as_str()
    };
    let song = song.trim_matches([' ', '·']);
    c.label(
        x + 33,
        13,
        80,
        if song.is_empty() { &date } else { song },
        12,
        false,
        if hot { c.accent } else { TEXT },
    );
    c.rect(x + 117, 7, 1, 13, 0, LINE);
    let hot = c.hot(Hit(x + 118, 0, 57, 27, Toggle(Page::Calendar)));
    c.center(
        x + 146,
        13,
        &m.clock.format("%H:%M").to_string(),
        12,
        if hot { c.accent } else { TEXT },
    );
}
pub fn control(c: &mut Canvas, m: &Model) {
    let t = &m.track;
    // Keep footer hit targets inside the compact panel.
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
            c.h - 31,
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
    c.center(36, 372, if m.stats.mute { "" } else { "" }, 17, TEXT);
    c.hot(Hit(16, 354, 40, 36, Adjust("mute")));
    if let Some(v) = m.stats.volume {
        hud::volume_track(c, 64, 372, 208, v, c.accent);
    } else {
        c.label(64, 372, 210, "Недоступно", 13, false, MUTED);
    }
    let sample = m.samples.back().copied().unwrap_or_default();
    for (x, s, v) in [
        (60, "CPU", sample.cpu),
        (150, "RAM", sample.ram),
        (240, "SSD", m.stats.disk as f32),
    ] {
        c.hot(Hit(x - 41, 407, 82, 90, Tab(2)));
        hud::ring(c, x, 451, 34, v, c.accent);
        c.center(x, 444, &format!("{v:.0}%"), 14, TEXT);
        c.center(x, 462, s, 11, MUTED);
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
fn badge(c: &mut Canvas, item: &crate::services::tray::Item, x: i32, y: i32, d: i32) {
    if let Some(pic) = &item.icon {
        c.image(x - d / 2, y - d / 2, d, d, pic)
    } else if item.title.to_lowercase().contains("vpn") {
        c.center(x, y, "", d, c.accent)
    } else {
        c.surface(x - d / 2, y - d / 2, d, d, 7, c.accent, 52);
        c.center(
            x,
            y,
            &item.title.chars().take(1).collect::<String>(),
            d * 2 / 3,
            TEXT,
        )
    }
    if item.attention {
        c.rect(x + d / 2 - 3, y - d / 2 - 2, 7, 7, 3, c.accent)
    }
}
pub fn tray(c: &mut Canvas, m: &Model) {
    let list = m.tray_id.is_empty();
    let title = m
        .tray
        .iter()
        .find(|it| it.id == m.tray_id)
        .map_or("Трей", |it| &it.title);
    if !list {
        c.button(
            Hit(
                8,
                8,
                32,
                32,
                if m.tray_parent != 0 {
                    TrayBranch(0)
                } else {
                    Toggle(Page::Tray)
                },
            ),
            "‹",
            false,
        );
    }
    c.label(if list { 16 } else { 46 }, 24, 205, title, 15, true, TEXT);
    c.button(Hit(259, 8, 32, 32, Close), "×", false);
    let n = if list {
        m.tray.len()
    } else {
        m.tray_rows.len()
    };
    if n == 0 {
        c.center(150, 145, "Трей пуст", 14, MUTED)
    }
    let start = m.tray_offset.min(n.saturating_sub(6));
    for i in start..n.min(start + 6) {
        let y = 66 + (i - start) as i32 * 36;
        let (label, action, enabled, branch) = if list {
            (&m.tray[i].title, TrayOpen(i), true, false)
        } else {
            let row = &m.tray_rows[i];
            (
                &row.label,
                if row.branch {
                    TrayBranch(row.id)
                } else {
                    TrayClick(row.id)
                },
                row.enabled,
                row.branch,
            )
        };
        let hot = enabled && c.hot(Hit(8, y - 17, 284, 34, action));
        if hot {
            c.surface(8, y - 17, 284, 34, 9, c.accent, 52)
        }
        if list {
            badge(c, &m.tray[i], 28, y, 20)
        }
        c.label(
            if list { 48 } else { 18 },
            y,
            225,
            label,
            14,
            false,
            if !enabled {
                MUTED
            } else if hot {
                c.accent
            } else {
                TEXT
            },
        );
        if branch {
            c.center(275, y, "›", 16, c.accent)
        }
    }
    if n > 6 {
        c.button(Hit(10, 263, 60, 26, TrayScroll(-6)), "↑", false);
        c.center(
            150,
            276,
            &format!("{}–{} / {}", start + 1, start + 6, n),
            12,
            MUTED,
        );
        c.button(Hit(230, 263, 60, 26, TrayScroll(6)), "↓", false)
    }
}

#[test]
fn control_buttons_inside_panel() {
    let m = Model::new(crate::config::Config::parse(crate::config::DEFAULT).unwrap());
    let f = Fonts::load(&m.config.font).unwrap();
    let mut c = Canvas::new(300, 566, 1, &f, m.config.theme.accent(), None);
    control(&mut c, &m);
    assert!(c.hits.iter().any(|h| h.4 == Mixer && h.test(48, 535)));
    assert!(c.hits.iter().all(|h| h.1 >= 0 && h.1 + h.3 <= c.h));
}
