use super::*;
use crate::services::metrics::Sample;
use chrono::Timelike;
use std::f32::consts::TAU;

fn ring(c: &mut Canvas, x: i32, y: i32, r: i32, percent: f32, ink: u32) {
    let steps = if r > 60 { 112 } else { 48 };
    for k in 0..steps {
        let a = k as f32 / steps as f32;
        let (u, v) = (a * TAU).sin_cos();
        let col = if a * 100. < percent { ink } else { LINE };
        let size = if r > 60 { 4 } else { 3 };
        for j in 0..if r > 60 { 7 } else { 3 } {
            let d = (r + j) as f32;
            c.rect(
                x + (d * u).round() as i32 - 1,
                y - (d * v).round() as i32 - 1,
                size,
                size,
                0,
                col,
            );
        }
    }
}
fn back(c: &mut Canvas) {
    c.rect(0, 0, c.w, c.h, 0, 0x080f19);
    for px in c.pix.data_mut().as_chunks_mut::<4>().0 {
        px[3] = 211;
    }
    c.rect(0, 0, 3, 28, 0, c.accent);
    c.rect(0, 0, 29, 2, 0, c.accent);
    c.rect(c.w - 22, c.h - 2, 22, 2, 0, c.accent);
    c.rect(c.w - 2, c.h - 18, 2, 18, 0, c.accent);
}
pub fn clock(c: &mut Canvas, m: &Model) {
    back(c);
    c.label(20, 25, 240, "N I V R A   //   LOCAL", 12, true, c.accent);
    for i in 0..9 {
        c.rect(
            259 + i * 5,
            18,
            if i % 3 == 0 { 3 } else { 1 },
            13,
            0,
            MUTED,
        )
    }
    c.label(
        15,
        76,
        250,
        &m.clock.format("%H:%M").to_string(),
        71,
        true,
        TEXT,
    );
    c.label(
        240,
        88,
        68,
        &m.clock.format("%S").to_string(),
        32,
        true,
        c.accent,
    );
    for i in 0..60 {
        c.rect(
            18 + 5 * i,
            126,
            3,
            if i % 5 == 0 { 11 } else { 6 },
            0,
            if i <= m.clock.second() as i32 {
                c.accent
            } else {
                LINE
            },
        )
    }
    let day = DAYS[m.clock.weekday().num_days_from_monday() as usize];
    c.label(
        18,
        161,
        185,
        &format!("{}  {}", day, m.clock.format("%d.%m.%Y")),
        15,
        true,
        TEXT,
    );
    c.label(
        207,
        161,
        110,
        &m.remaining()
            .map_or_else(|| "ONLINE".into(), |v| format!("F  {v}")),
        14,
        true,
        c.accent,
    );
}
fn spark(
    c: &mut Canvas,
    m: &Model,
    hit: (i32, i32, i32, i32),
    metric: fn(&Sample) -> f32,
    max: f32,
    ink: u32,
) {
    let (x, y, w, h) = hit;
    for i in 0..=4 {
        c.rect(x, y + i * h / 4, w, 1, 0, 0x223342)
    }
    let bw = (w / 60).max(1);
    for (i, s) in m.samples.iter().rev().take(60).enumerate() {
        let n = (metric(s) / max * h as f32).round().clamp(1., h as f32) as i32;
        let u = x + w - (i as i32 + 1) * bw;
        c.rect(u, y + h - n, (bw - 1).max(1), n, 0, 0x234453);
        c.rect(u, y + h - n, (bw - 1).max(1), 2, 0, ink);
    }
}
fn uptime(s: &Sample) -> String {
    format!("UP  {:02}h {:02}m", s.uptime / 3600, s.uptime / 60 % 60)
}
pub fn graph(c: &mut Canvas, m: &Model) {
    back(c);
    let s = m.samples.back().copied().unwrap_or_default();
    c.label(17, 21, 160, "SYS  /  METRICS", 13, true, c.accent);
    c.label(208, 21, 130, &uptime(&s), 12, false, MUTED);
    c.label(
        17,
        55,
        139,
        &format!("CPU  {:>3.0}%", s.cpu),
        15,
        true,
        TEXT,
    );
    c.label(
        182,
        55,
        140,
        &format!("RAM  {:>3.0}%", s.ram),
        15,
        true,
        TEXT,
    );
    spark(c, m, (17, 76, 132, 35), |s| s.cpu, 100., c.accent);
    spark(c, m, (182, 76, 132, 35), |s| s.ram, 100., 0xb697ff);
    c.label(
        17,
        134,
        168,
        &format!("NET  {:.0} KB/s", s.rx + s.tx),
        13,
        true,
        c.accent,
    );
    if let Some(t) = s.temp {
        c.label(212, 134, 111, &format!("CPU {t:.0} °C"), 13, true, TEXT)
    } else {
        c.label(
            212,
            134,
            111,
            &format!("SSD  {}%", m.stats.disk),
            13,
            true,
            MUTED,
        )
    }
}
pub fn dashboard(c: &mut Canvas, m: &Model) {
    for (i, name) in ["01  Обзор", "02  Музыка", "03  Система", "04  Столы"]
        .into_iter()
        .enumerate()
    {
        let x = 15 + i as i32 * 198;
        let hot = c.hot(Hit(x, 12, 190, 49, Tab(i)));
        let on = m.tab == i;
        if hot || on {
            c.rect(x, 12, 190, 49, 0, TILE)
        }
        c.center(x + 95, 36, name, 15, if on { c.accent } else { TEXT });
        c.rect(
            x,
            61,
            190,
            if on { 3 } else { 1 },
            0,
            if on { c.accent } else { LINE },
        )
    }
    c.button(Hit(807, 17, 40, 39, Close), "×", false);
    let s = m.samples.back().copied().unwrap_or_default();
    match m.tab {
        0 => {
            c.label(32, 115, 365, "SESSION   //   NIVRA", 15, true, c.accent);
            c.label(
                28,
                186,
                402,
                &m.clock.format("%H:%M:%S").to_string(),
                64,
                true,
                TEXT,
            );
            c.label(
                34,
                246,
                371,
                &format!("{}     {}", m.clock.format("%d.%m.%Y"), uptime(&s)),
                17,
                false,
                MUTED,
            );
            c.button(
                Hit(31, 294, 358, 54, Focus),
                &m.remaining().map_or_else(
                    || format!("Фокус   /   {} мин", m.config.focus_minutes),
                    |t| format!("Стоп   /   {t}"),
                ),
                true,
            );
            for (i, (a, name)) in [
                (Toggle(Page::Gallery), "Обои"),
                (Toggle(Page::Control), "Управление"),
                (Toggle(Page::Calendar), "Календарь"),
                (Toggle(Page::History), "Уведомления"),
                (Hud, "HUD"),
                (Toggle(Page::Power), "Питание"),
            ]
            .into_iter()
            .enumerate()
            {
                c.button(
                    Hit(
                        428 + i as i32 % 2 * 207,
                        105 + i as i32 / 2 * 85,
                        193,
                        70,
                        a,
                    ),
                    name,
                    a == Hud && m.config.hud,
                );
            }
        }
        1 => media(c, m),
        2 => {
            let rate = m.samples.iter().map(|s| s.rx + s.tx).fold(1., f32::max);
            for i in 0..4 {
                let x = 28 + i % 2 * 416;
                let y = 106 + i / 2 * 139;
                type Metric = fn(&Sample) -> f32;
                let (label, value, metric, max, color): (&str, String, Metric, f32, u32) = match i {
                    0 => ("CPU", format!("{:.1} %", s.cpu), |p| p.cpu, 100., c.accent),
                    1 => ("RAM", format!("{:.1} %", s.ram), |p| p.ram, 100., 0xb69bff),
                    2 => (
                        "NET",
                        format!("{:.0} KB/s", s.rx + s.tx),
                        |p| p.rx + p.tx,
                        rate,
                        0x76ffc4,
                    ),
                    _ if s.temp.is_some() => (
                        "THERMAL",
                        format!("{:.0} °C", s.temp.unwrap_or_default()),
                        |p| p.temp.unwrap_or_default(),
                        110.,
                        0xff9a72,
                    ),
                    _ => ("TX", format!("{:.0} KB/s", s.tx), |p| p.tx, rate, 0xff9a72),
                };
                c.label(x, y, 180, label, 15, true, color);
                c.label(x + 242, y, 148, &value, 16, true, TEXT);
                spark(c, m, (x, y + 24, 385, 75), metric, max, color)
            }
        }
        _ => {
            for i in 0..10 {
                let n = i as i64 + 1;
                let x = 22 + i % 5 * 166;
                let y = 91 + i / 5 * 134;
                let active = m.desktops.active.values().any(|v| *v == n);
                let used = m.desktops.used.contains(&n);
                let hot = c.hot(Hit(x, y, 154, 119, Workspace(n)));
                c.rect(
                    x,
                    y,
                    154,
                    119,
                    0,
                    if active {
                        c.accent
                    } else if hot {
                        LINE
                    } else {
                        TILE
                    },
                );
                c.center(
                    x + 77,
                    y + 47,
                    bar::NUM[i as usize],
                    30,
                    if active { INK } else { TEXT },
                );
                c.center(
                    x + 77,
                    y + 90,
                    if active {
                        "ACTIVE"
                    } else if used {
                        "IN USE"
                    } else {
                        "FREE"
                    },
                    11,
                    if active { INK } else { MUTED },
                );
            }
        }
    }
}
fn media(c: &mut Canvas, m: &Model) {
    let t = &m.track;
    let pct = if t.duration > 0. {
        (t.position / t.duration).clamp(0., 1.)
    } else {
        0.
    };
    let stamp = |f: f32| format!("{:02}:{:02}", f as u32 / 60, f as u32 % 60);
    ring(c, 153, 220, 104, pct * 100., c.accent);
    if let Some(img) = &t.art {
        c.image(86, 153, 134, 134, img)
    } else {
        c.rect(90, 157, 126, 126, 0, TILE);
        for (i, n) in [13, 26, 38, 19, 51, 39, 17, 28, 13].iter().enumerate() {
            c.rect(117 + i as i32 * 8, 220 - n / 2, 5, *n, 0, c.accent)
        }
        c.center(153, 263, "N I V R A", 11, TEXT);
    }
    c.label(
        305,
        118,
        269,
        if t.player.is_empty() {
            "MPRIS   //   OFFLINE"
        } else {
            &t.player
        },
        13,
        true,
        c.accent,
    );
    c.label(
        303,
        162,
        291,
        if t.title.is_empty() {
            "Нет трека"
        } else {
            &t.title
        },
        23,
        true,
        TEXT,
    );
    c.label(
        305,
        197,
        288,
        if t.artist.is_empty() {
            "Ожидание плеера"
        } else {
            &t.artist
        },
        14,
        false,
        MUTED,
    );
    c.rect(305, 237, 274, 5, 0, LINE);
    c.rect(305, 237, (274. * pct) as i32, 5, 0, c.accent);
    if t.duration > 0. {
        for i in 0..55 {
            c.hot(Hit(305 + i * 5, 229, 5, 20, Seek((i * 100 / 54) as u8)));
        }
    }
    c.label(305, 261, 74, &stamp(t.position), 13, false, TEXT);
    c.label(530, 261, 77, &stamp(t.duration), 13, false, TEXT);
    for (i, (key, label)) in [
        ("prev", "|<"),
        ("play", if t.playing { "II" } else { ">" }),
        ("next", ">|"),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            Hit(304 + i as i32 * 95, 297, 84, 46, Adjust(key)),
            label,
            i == 1,
        )
    }
    c.label(635, 118, 203, "SPEC   //   OUT", 13, true, c.accent);
    for j in 0..7 {
        c.rect(634, 155 + j * 23, 192, 1, 0, LINE)
    }
    for (i, v) in m.spectrum.iter().enumerate() {
        let h = (v * 136.) as i32;
        c.rect(634 + i as i32 * 6, 293 - h, 4, h + 2, 0, c.accent);
    }
    c.label(634, 328, 218, "65 Hz        6.8 kHz", 12, false, MUTED);
}
pub fn control(c: &mut Canvas, m: &Model) {
    let sample = m.samples.back().copied().unwrap_or_default();
    let s = &m.stats;
    c.rect(17, 18, 62, 62, 0, TILE);
    c.center(48, 49, "N/", 24, c.accent);
    c.label(
        94,
        32,
        220,
        &std::env::var("USER").unwrap_or_else(|_| "Nivra".into()),
        19,
        true,
        TEXT,
    );
    c.label(94, 63, 200, &uptime(&sample), 13, false, MUTED);
    c.button(Hit(308, 20, 71, 48, Toggle(Page::Power)), "PWR", false);
    c.button(Hit(388, 20, 40, 48, Close), "×", false);
    c.rect(18, 96, 411, 1, 0, LINE);
    if s.battery.is_some() {
        c.label(
            21,
            120,
            165,
            &format!("BAT   {}", percent(s.battery)),
            14,
            true,
            0x76ffc4,
        );
        c.label(
            201,
            120,
            200,
            if s.charging { "CHARGING" } else { "ON BATTERY" },
            13,
            false,
            TEXT,
        )
    } else {
        c.label(21, 120, 170, "SYS  /  LOCAL", 13, true, c.accent);
        c.label(
            227,
            120,
            180,
            &m.clock.format("%d.%m.%Y").to_string(),
            13,
            false,
            MUTED,
        )
    }
    for (i, (key, val, col)) in [
        ("CPU", sample.cpu, 0xff777b),
        ("RAM", sample.ram, 0x80baff),
        ("DISK", s.disk as f32, 0x76ffc4),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 83 + i as i32 * 140;
        c.hot(Hit(x - 60, 144, 122, 123, Tab(2)));
        ring(c, x, 193, 37, val, col);
        c.center(x, 193, &format!("{val:.0}%"), 15, TEXT);
        c.center(x, 252, key, 13, col)
    }
    for (i, (name, v, desc, k, less, more, ink)) in [
        (
            "VOL",
            s.volume,
            s.volume(),
            "vol",
            "quieter",
            "louder",
            0xbb9aff,
        ),
        (
            "LUX",
            s.light,
            percent(s.light),
            "lux",
            "dimmer",
            "brighter",
            0xffd989,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 297 + 46 * i as i32;
        c.hot(Hit(
            15,
            y - 16,
            52,
            32,
            Adjust(if i == 0 { "mute" } else { "brighter" }),
        ));
        c.label(20, y, 46, name, 14, true, ink);
        c.button(Hit(66, y - 15, 30, 30, Adjust(less)), "-", false);
        c.rect(109, y - 3, 212, 7, 0, LINE);
        c.rect(
            109,
            y - 3,
            212 * v.unwrap_or(0).min(100) as i32 / 100,
            7,
            0,
            ink,
        );
        for j in 0..53 {
            c.hot(Hit(
                109 + j * 4,
                y - 15,
                4,
                30,
                Action::Set(k, (j * 100 / 52) as u8),
            ));
        }
        c.button(Hit(332, y - 15, 30, 30, Adjust(more)), "+", false);
        c.label(376, y, 62, &desc, 13, true, TEXT);
    }
    for (i, (label, a)) in [
        ("Сеть", Network),
        ("BT", Bluetooth),
        ("Микшер", Mixer),
        ("Обои", Toggle(Page::Gallery)),
        ("Тишина", Dnd),
        ("Лента", Toggle(Page::History)),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            Hit(18 + i as i32 % 3 * 140, 380 + i as i32 / 3 * 48, 130, 39, a),
            label,
            a == Dnd && m.dnd,
        )
    }
    let y = if let Some(t) = sample.temp {
        c.label(
            20,
            494,
            300,
            &format!("CORE   /   {t:.0} °C"),
            14,
            true,
            c.accent,
        );
        spark(
            c,
            m,
            (21, 517, 405, 43),
            |s| s.temp.unwrap_or(0.),
            110.,
            c.accent,
        );
        583
    } else {
        487
    };
    c.rect(18, y, 412, 60, 0, TILE);
    c.hot(Hit(18, y, 238, 60, Tab(1)));
    c.label(30, y + 18, 200, "MEDIA  /  OPEN", 11, true, c.accent);
    c.label(
        30,
        y + 39,
        218,
        if s.music.is_empty() {
            "Нет трека"
        } else {
            &s.music
        },
        13,
        false,
        TEXT,
    );
    for (i, (label, key)) in [("<", "prev"), ("II >", "play"), (">", "next")]
        .into_iter()
        .enumerate()
    {
        c.button(
            Hit(259 + i as i32 * 54, y + 10, 49, 40, Adjust(key)),
            label,
            i == 1,
        )
    }
    if c.h > y + 85 {
        c.label(
            20,
            y + 94,
            391,
            if s.network.is_empty() {
                "NET   /   OFFLINE"
            } else {
                &s.network
            },
            12,
            true,
            MUTED,
        )
    }
}
