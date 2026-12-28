use super::*;
use crate::services::metrics::Sample;

use std::f32::consts::TAU;

pub(super) fn ring(c: &mut Canvas, x: i32, y: i32, r: i32, percent: f32, ink: u32) {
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
pub fn clock(c: &mut Canvas, m: &Model) {
    let day = [
        "Понедельник",
        "Вторник",
        "Среда",
        "Четверг",
        "Пятница",
        "Суббота",
        "Воскресенье",
    ][m.clock.weekday().num_days_from_monday() as usize];
    let month = [
        "января",
        "февраля",
        "марта",
        "апреля",
        "мая",
        "июня",
        "июля",
        "августа",
        "сентября",
        "октября",
        "ноября",
        "декабря",
    ][m.clock.month0() as usize];
    let date = format!("{day}, {} {month}", m.clock.day());
    let time = m.clock.format("%H:%M").to_string();
    for (offset, color) in [(2, INK), (0, TEXT)] {
        c.label(12, 65 + offset, 315, &time, 99, false, color);
        c.label(22, 144 + offset, 300, &date, 19, true, color);
    }
    c.rect(23, 116, 43, 3, 1, c.accent);
    if let Some(t) = m.remaining() {
        c.label(24, 173, 290, &format!("Фокус   {t}"), 15, true, c.accent);
    }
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
    format!(
        "Запущен  {:02}h {:02}m",
        s.uptime / 3600,
        s.uptime / 60 % 60
    )
}
pub fn graph(c: &mut Canvas, m: &Model) {
    let s = m.samples.back().copied().unwrap_or_default();
    c.rect(0, 0, 334, 50, 16, BG);
    for (i, (name, v)) in [
        ("CPU", s.cpu),
        ("RAM", s.ram),
        ("Диск", m.stats.disk as f32),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 18 + 108 * i as i32;
        c.label(x, 15, 70, name, 11, true, MUTED);
        c.rect(x, 30, 78, 5, 2, LINE);
        c.rect(x, 30, (v * 0.78) as i32, 5, 2, c.accent);
    }
}
pub fn dashboard(c: &mut Canvas, m: &Model) {
    for (i, name) in ["Обзор", "Музыка", "Система", "Экраны"]
        .into_iter()
        .enumerate()
    {
        let x = 15 + i as i32 * 198;
        let hot = c.hot(Hit(x, 12, 190, 49, Tab(i)));
        let on = m.tab == i;
        if hot || on {
            c.rect(x, 12, 190, 49, 12, TILE)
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
            let today = m.clock.date_naive();
            let first = today.with_day(1).unwrap();
            let n = Months::new(m.month.unsigned_abs());
            let start = if m.month >= 0 { first + n } else { first - n };
            c.label(
                31,
                103,
                230,
                &format!("{} {}", MONTHS[start.month0() as usize], start.year()),
                20,
                true,
                TEXT,
            );
            c.button(Hit(281, 86, 34, 32, Month(-1)), "‹", false);
            c.button(Hit(324, 86, 34, 32, Month(1)), "›", false);
            for (i, d) in DAYS.iter().enumerate() {
                c.center(47 + 48 * i as i32, 145, d, 12, MUTED)
            }
            for d in 1..=31 {
                let Some(date) = start.with_day(d) else { break };
                let k = (start.weekday().num_days_from_monday() + d - 1) as i32;
                let (x, y) = (47 + k % 7 * 48, 179 + k / 7 * 34);
                if date == today {
                    c.rect(x - 16, y - 16, 32, 32, 16, c.accent)
                }
                c.center(
                    x,
                    y,
                    &d.to_string(),
                    14,
                    if date == today {
                        INK
                    } else if k % 7 > 4 {
                        c.accent
                    } else {
                        TEXT
                    },
                );
            }
            c.rect(384, 94, 1, 260, 0, LINE);
            for (i, (a, name, icon)) in [
                (Toggle(Page::Gallery), "Обои", ""),
                (Toggle(Page::Control), "Звук и сеть", ""),
                (Dnd, "Не беспокоить", ""),
                (Toggle(Page::Power), "Питание", ""),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 412 + i as i32 % 2 * 217;
                let y = 94 + i as i32 / 2 * 72;
                let hot = c.hot(Hit(x, y, 204, 59, a));
                let on = a == Dnd && m.dnd;
                c.rect(
                    x,
                    y,
                    204,
                    59,
                    15,
                    if on {
                        c.accent
                    } else if hot {
                        LINE
                    } else {
                        TILE
                    },
                );
                c.center(x + 29, y + 29, icon, 18, if on { INK } else { c.accent });
                c.label(
                    x + 52,
                    y + 29,
                    150,
                    name,
                    14,
                    true,
                    if on { INK } else { TEXT },
                );
            }
            for (i, (icon, key, value)) in [
                (if m.stats.mute { "" } else { "" }, "vol", m.stats.volume),
                ("", "lux", m.stats.light),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 267 + i as i32 * 62;
                c.center(432, y, icon, 19, c.accent);
                if i == 0 {
                    c.hot(Hit(412, y - 19, 40, 38, Adjust("mute")));
                }
                c.rect(463, y - 4, 300, 8, 4, LINE);
                if let Some(v) = value {
                    let fill = v.min(100) as i32 * 3;
                    c.rect(463, y - 4, fill, 8, 4, c.accent);
                    c.rect(455 + fill, y - 8, 16, 16, 8, TEXT);
                    for j in 0..=100 {
                        c.hot(Hit(462 + j * 3, y - 17, 3, 34, Set(key, j as u8)));
                    }
                    c.center(805, y, &format!("{v}%"), 14, TEXT);
                } else {
                    c.center(805, y, "Нет", 12, MUTED)
                }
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
                        0xa5c7bf,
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
                        "Открыт"
                    } else if used {
                        "Занят"
                    } else {
                        "Свободен"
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
        c.center(153, 263, "Nivra", 11, TEXT);
    }
    c.label(
        305,
        118,
        269,
        if t.player.is_empty() {
            "Музыка"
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
    c.label(635, 118, 203, "Спектр", 13, true, c.accent);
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
    c.rect(17, 18, 62, 62, 20, TILE);
    c.center(48, 49, "N", 24, c.accent);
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
    c.button(Hit(308, 20, 71, 48, Toggle(Page::Power)), "Сеанс", false);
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
            0xa5c7bf,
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
        c.label(21, 120, 170, "Устройство", 13, true, c.accent);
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
        ("CPU", sample.cpu, c.accent),
        ("RAM", sample.ram, 0xbfa4da),
        ("DISK", s.disk as f32, 0xa5c7bf),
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
            &format!("Процессор   {t:.0} °C"),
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
    c.rect(18, y, 412, 60, 14, TILE);
    c.hot(Hit(18, y, 238, 60, Tab(1)));
    c.label(30, y + 18, 200, "Музыка", 11, true, c.accent);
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
                "Нет подключения"
            } else {
                &s.network
            },
            12,
            true,
            MUTED,
        )
    }
}

pub fn help(c: &mut Canvas) {
    header(c, "Клавиши Nivra");
    for (i, (key, label)) in [
        ("Super + T", "Терминал"),
        ("Super + Alt + T", "Выезжающий Kitty"),
        ("Super + A", "Приложения"),
        ("Super + Tab", "Окна"),
        ("Super + W", "Плавающее окно"),
        ("Super + P", "Снимок области"),
        ("Super + Shift + W", "Обои"),
        ("Super + D", "Управление"),
        ("Super + Space", "Обзор"),
        ("Super + M", "Музыка"),
        ("Super + N", "Уведомления"),
        ("Super + H", "Виджеты"),
        ("Super + L", "Блокировка"),
        ("Ctrl + Alt + Del", "Сеанс"),
    ]
    .iter()
    .enumerate()
    {
        let x = 25 + (i / 7) as i32 * 421;
        let y = 88 + (i % 7) as i32 * 42;
        c.label(x, y, 190, key, 15, true, c.accent);
        c.label(x + 193, y, 205, label, 15, false, TEXT);
    }
}
