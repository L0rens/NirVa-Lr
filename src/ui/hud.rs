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
    c.rect(26, 62, 810, 1, 0, LINE);
    for (i, name) in ["Обзор", "Музыка", "Система", "Экраны"]
        .into_iter()
        .enumerate()
    {
        let x = 108 + i as i32 * 197;
        let hot = c.hot(Hit(x - 86, 8, 172, 54, Tab(i)));
        let on = m.tab == i;
        c.center(
            x,
            35,
            name,
            16,
            if on {
                c.accent
            } else if hot {
                TEXT
            } else {
                MUTED
            },
        );
        // The compositor-facing draw pass adds the moving underline.
    }
    let hot = c.hot(Hit(807, 13, 42, 42, Close));
    c.center(828, 34, "×", 21, if hot { TEXT } else { MUTED });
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
            c.label(
                421,
                113,
                160,
                &m.clock.format("%H:%M").to_string(),
                35,
                true,
                TEXT,
            );
            c.image(641, 93, 40, 40, tour::mark(m.config.theme));
            c.hot(Hit(630, 86, 202, 54, Toggle(Page::Themes)));
            c.label(695, 113, 134, m.config.theme.name(), 19, true, c.accent);
            for (i, (a, name, icon)) in [
                (Toggle(Page::Gallery), "Обои", ""),
                (Toggle(Page::Control), "Звук и сеть", ""),
                (Dnd, "Не беспокоить", ""),
                (Toggle(Page::Power), "Питание", ""),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 411 + i as i32 % 2 * 217;
                let y = 169 + i as i32 / 2 * 44;
                let hot = c.hot(Hit(x, y - 20, 202, 40, a));
                if hot || a == Dnd && m.dnd {
                    c.rect(x, y - 20, 202, 40, 14, TILE);
                }
                c.center(x + 21, y, icon, 17, c.accent);
                c.label(x + 46, y, 154, name, 15, true, TEXT);
            }
            let y = 294;
            if let Some(v) = m.stats.volume {
                c.center(432, y, if m.stats.mute { "" } else { "" }, 19, c.accent);
                c.hot(Hit(412, y - 19, 40, 38, Adjust("mute")));
                volume_track(c, 463, y, 300, v, c.accent);
                c.center(805, y, &format!("{v}%"), 14, TEXT);
            } else {
                c.button(Hit(412, y - 19, 410, 38, Mixer), "Открыть микшер", false);
            }
        }
        1 => {
            media(c, m, false);
            decks(c, m);
        }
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
            c.label(
                28,
                92,
                490,
                if crate::dev::active() {
                    "Виртуальный экран   ·   Ctrl + Alt + 1–0"
                } else {
                    "Выбери рабочий стол мышью или клавишами 1–0"
                },
                14,
                false,
                MUTED,
            );
            c.button(
                Hit(522, 75, 125, 35, Toggle(Page::PanelSettings)),
                "Панель",
                false,
            );
            if crate::dev::active() {
                c.center(749, 92, "Режим dev", 14, MUTED);
            } else {
                c.button(Hit(660, 75, 179, 35, Displays), "Мониторы", false);
            }
            for i in 0..10 {
                let n = i as i64 + 1;
                let x = 22 + i % 5 * 166;
                let y = 122 + i / 5 * 123;
                let output = m
                    .desktops
                    .active
                    .iter()
                    .find(|(_, id)| **id == n)
                    .map(|(name, _)| name.as_str());
                let active = output.is_some();
                let used = m.desktops.used.contains(&n);
                let hot = c.hot(Hit(x, y, 154, 112, Workspace(n)));
                c.rect(
                    x,
                    y,
                    154,
                    112,
                    12,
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
                    if let Some(name) = output {
                        name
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
fn mini_mix(c: &mut Canvas, m: &Model, page: usize) {
    let list = m.streams.as_deref().unwrap_or_default();
    let pages = list.len().max(1).div_ceil(3);
    let page = page.min(pages - 1);
    c.button(Hit(10, 6, 36, 32, MiniMix(None)), "‹", false);
    c.label(56, 22, 195, "Громкость приложений", 15, true, TEXT);
    if pages > 1 {
        c.button(
            Hit(266, 6, 32, 32, MiniMix(Some((page + pages - 1) % pages))),
            "‹",
            false,
        );
        c.center(333, 22, &format!("{}/{}", page + 1, pages), 13, MUTED);
        c.button(
            Hit(368, 6, 32, 32, MiniMix(Some((page + 1) % pages))),
            "›",
            false,
        );
    }
    c.button(Hit(412, 6, 34, 32, Close), "×", false);
    if list.is_empty() {
        let msg = if crate::dev::isolated() {
            "Запусти nivra dev --devices"
        } else if m.streams.is_none() {
            "Нет связи с аудиосервером · pactl"
        } else {
            "Нет приложений со звуком"
        };
        c.center(228, 92, msg, 15, MUTED);
    }
    for (i, s) in list.iter().skip(3 * page).take(3).enumerate() {
        let y = 60 + 36 * i as i32;
        c.label(18, y, 137, &s.name, 14, false, TEXT);
        let v = s.percent();
        c.label(394, y, 56, &format!("{v}%"), 13, true, TEXT);
        draw_track(c, 172, y, 202, v, c.accent, |n| StreamLevel(s.id, n));
    }
}
fn mini(c: &mut Canvas, m: &Model) {
    if let Some(page) = m.mix_page {
        return mini_mix(c, m, page);
    }
    let t = &m.track;
    let art = t
        .art
        .as_deref()
        .unwrap_or_else(|| tour::mark(m.config.theme));
    c.round_album(14, 14, 130, art);
    c.hot(Hit(14, 14, 130, 130, Tab(1)));
    let close = c.hot(Hit(414, 6, 36, 36, Close));
    c.center(432, 24, "×", 18, if close { TEXT } else { MUTED });
    let mix = c.hot(Hit(154, 103, 40, 40, MiniMix(Some(0))));
    c.center(174, 123, "", 15, if mix { c.accent } else { MUTED });
    if t.title.is_empty() && t.player.is_empty() {
        c.label(164, 39, 240, "Музыка", 20, true, TEXT);
        c.label(164, 66, 250, "Сейчас ничего не играет", 14, false, MUTED);
        c.button(
            Hit(212, 105, 219, 36, Toggle(Page::Launcher)),
            "Открыть приложения",
            false,
        );
        return;
    }
    c.label(
        164,
        30,
        244,
        if t.title.is_empty() {
            &t.player
        } else {
            &t.title
        },
        19,
        true,
        TEXT,
    );
    c.label(
        164,
        54,
        263,
        if t.artist.is_empty() {
            &t.player
        } else {
            &t.artist
        },
        14,
        false,
        MUTED,
    );
    if t.duration > 0. {
        let stamp = |v: f32| format!("{}:{:02}", v as u32 / 60, v as u32 % 60);
        c.label(164, 83, 47, &stamp(t.position), 11, false, MUTED);
        let end = stamp(t.duration);
        c.label(
            437 - c.measure(&end, 11, false),
            83,
            50,
            &end,
            11,
            false,
            MUTED,
        );
        let fill = (190. * (t.position / t.duration).clamp(0., 1.)) as i32;
        c.rect(205, 82, 190, 3, 2, LINE);
        c.rect(205, 82, fill, 3, 2, c.accent);
        for j in 0..=50 {
            if c.hot(Hit(203 + j * 190 / 50, 71, 4, 24, Seek((j * 2) as u8))) {
                c.rect(201 + fill, 79, 8, 8, 4, c.accent);
            }
        }
    }
    for (i, (key, icon)) in [
        ("prev", ""),
        ("play", if t.playing { "" } else { "" }),
        ("next", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 248 + i as i32 * 52;
        let hot = c.hot(Hit(x - 22, 101, 44, 44, Adjust(key)));
        if i == 1 {
            c.rect(x - 19, 104, 38, 38, 19, if hot { TEXT } else { c.accent });
        }
        c.center(
            x,
            123,
            icon,
            15,
            if i == 1 {
                INK
            } else if hot {
                c.accent
            } else {
                TEXT
            },
        );
    }
}
pub(super) fn media(c: &mut Canvas, m: &Model, compact: bool) {
    let t = &m.track;
    if compact {
        return mini(c, m);
    }
    let (cx, cy, x, y, w) = (201, 202, 389, 123, 388);
    if t.art.is_some() {
        c.hot(Hit(cx - 90, cy - 90, 180, 180, Cover));
    }
    if m.square_cover
        && let Some(img) = &t.art
    {
        c.image(cx - 84, cy - 84, 168, 168, img);
    } else if t.player.is_empty() && t.title.is_empty() {
        let d = 138;
        c.image(
            cx - d / 2,
            cy - d / 2,
            d,
            d,
            t.art
                .as_deref()
                .unwrap_or_else(|| tour::mark(m.config.theme)),
        );
    }
    if !t.line.is_empty() {
        c.label(x, 185, w, &t.line, 14, true, c.accent);
    }
    if t.player.is_empty() && t.title.is_empty() {
        c.label(x, cy - 26, w, "Музыка", 28, true, TEXT);
        c.button(
            Hit(x, cy + 10, 218, 40, Toggle(Page::Launcher)),
            "Открыть приложения",
            false,
        );
        return;
    }
    c.label(x, y, w, &t.title, 27, true, TEXT);
    c.label(
        x,
        y + 37,
        w,
        if t.artist.is_empty() {
            &t.player
        } else {
            &t.artist
        },
        15,
        false,
        MUTED,
    );
    let line = y + 84;
    if t.duration > 0. {
        let stamp = |f: f32| format!("{}:{:02}", f as u32 / 60, f as u32 % 60);
        let len = w - 100;
        c.center(x + 20, line, &stamp(t.position), 12, MUTED);
        c.center(x + w - 20, line, &stamp(t.duration), 12, MUTED);
        let fill = (len as f32 * (t.position / t.duration).clamp(0., 1.)) as i32;
        c.rect(x + 50, line - 2, len, 4, 2, LINE);
        c.rect(x + 50, line - 2, fill, 4, 2, c.accent);
        c.rect(x + 45 + fill, line - 5, 10, 10, 5, c.accent);
        for i in 0..=50 {
            c.hot(Hit(
                x + 48 + i * len / 50,
                line - 12,
                len / 50 + 2,
                24,
                Seek((i * 2) as u8),
            ));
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
        let a = x + w / 2 + (i as i32 - 1) * 76;
        let b = line + 70;
        let hot = c.hot(Hit(a - 28, b - 25, 56, 50, Adjust(key)));
        if i == 1 {
            c.rect(
                a - 22,
                b - 22,
                44,
                44,
                22,
                if hot { TEXT } else { c.accent },
            );
        }
        c.center(
            a,
            b,
            s,
            18,
            if i == 1 {
                INK
            } else if hot {
                c.accent
            } else {
                TEXT
            },
        );
    }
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
    let ink = 0xbb9aff;
    c.hot(Hit(15, 281, 51, 32, Adjust("mute")));
    c.label(20, 297, 46, "VOL", 14, true, ink);
    c.button(Hit(66, 282, 30, 30, Adjust("quieter")), "-", false);
    volume_track(c, 109, 297, 212, s.volume.unwrap_or(0), ink);
    c.button(Hit(332, 282, 30, 30, Adjust("louder")), "+", false);
    c.label(376, 297, 62, &s.volume(), 13, true, TEXT);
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
            Hit(18 + i as i32 % 3 * 140, 334 + i as i32 / 3 * 48, 130, 39, a),
            label,
            a == Dnd && m.dnd,
        )
    }
    let y = if let Some(t) = sample.temp {
        c.label(
            20,
            448,
            300,
            &format!("Процессор   {t:.0} °C"),
            14,
            true,
            c.accent,
        );
        spark(
            c,
            m,
            (21, 471, 405, 43),
            |s| s.temp.unwrap_or(0.),
            110.,
            c.accent,
        );
        537
    } else {
        441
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

#[test]
fn mixer_only_in_mini_player() {
    let mut m = Model::new(crate::config::Config::parse(crate::config::DEFAULT).unwrap());
    let f = Fonts::load(&m.config.font).unwrap();
    m.tab = 1;
    m.stats.volume = Some(62);
    for compact in [false, true] {
        let (w, h) = if compact { (456, 158) } else { (866, 386) };
        let mut c = Canvas::new(w, h, 1, &f, m.config.theme.accent(), None);
        media(&mut c, &m, compact);
        assert_eq!(c.hits.iter().any(|hit| hit.4 == MiniMix(Some(0))), compact);
        assert!(
            !c.hits
                .iter()
                .any(|hit| matches!(hit.4, Adjust("mute") | Set("vol", _)))
        );
    }
}

fn decks(c: &mut Canvas, m: &Model) {
    c.rect(28, 341, 810, 1, 0, LINE);
    let Some(list) = &m.streams else {
        c.center(
            433,
            363,
            if crate::dev::isolated() {
                "DJ   ·   nivra dev --devices"
            } else {
                "DJ   ·   Для сведения нужен pactl и сервер PulseAudio или PipeWire Pulse"
            },
            13,
            MUTED,
        );
        return;
    };
    if list.len() < 2 {
        c.center(
            433,
            363,
            "DJ   ·   Запусти звук в двух приложениях для сведения",
            13,
            MUTED,
        );
        return;
    }
    for (i, x) in [36, 612].into_iter().enumerate() {
        if let Some(s) = list.iter().find(|s| s.id == m.decks[i]) {
            let hot = list.len() > 2 && c.hot(Hit(x, 344, 215, 38, Deck(i)));
            c.rect(x, 351, 26, 24, 7, c.accent);
            c.center(x + 13, 363, if i == 0 { "A" } else { "B" }, 14, INK);
            c.label(
                x + 36,
                363,
                154,
                &s.name,
                14,
                true,
                if hot { c.accent } else { TEXT },
            );
            if list.len() > 2 {
                c.center(x + 200, 363, "›", 18, MUTED)
            }
        }
    }
    c.rect(283, 361, 300, 4, 2, LINE);
    for i in 0..=20 {
        let h = if i % 5 == 0 { 17 } else { 9 };
        c.rect(283 + i * 15, 363 - h / 2, 1, h, 0, MUTED);
    }
    for i in 0..=100 {
        c.hot(Hit(282 + i * 3, 345, 3, 36, Set("fade", i as u8)));
    }
    let x = 283 + i32::from(m.fade) * 3;
    c.rect(x - 8, 350, 16, 26, 4, c.accent);
    c.rect(x - 1, 354, 2, 18, 1, INK);
}

#[test]
fn mini_player_controls() {
    let mut m = Model::new(crate::config::Config::parse(crate::config::DEFAULT).unwrap());
    let f = Fonts::load(&m.config.font).unwrap();
    m.track.duration = 210.;
    m.track.title = "Track".into();
    let (w, h) = super::size(Page::Player);
    let mut c = Canvas::new(w, h, 1, &f, m.config.theme.accent(), None);
    mini(&mut c, &m);
    for (x, y, action) in [
        (70, 80, Tab(1)),
        (432, 24, Close),
        (174, 123, MiniMix(Some(0))),
        (248, 123, Adjust("prev")),
        (300, 123, Adjust("play")),
        (352, 123, Adjust("next")),
        (300, 83, Seek(50)),
    ] {
        assert_eq!(
            c.hits.iter().find(|h| h.test(x, y)).map(|h| h.4),
            Some(action)
        );
    }
}

pub(super) fn volume_track(c: &mut Canvas, x: i32, y: i32, width: i32, v: u16, ink: u32) {
    draw_track(c, x, y, width, v, ink, |n| Set("vol", n));
}
fn draw_track(
    c: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    v: u16,
    ink: u32,
    action: impl Fn(u8) -> Action,
) {
    let fill = (width * i32::from(v.min(100)) + 50) / 100;
    c.rect(x, y - 4, width, 8, 4, LINE);
    if fill > 0 {
        c.rect(x, y - 4, fill, 8, 4, ink);
    }
    c.rect(x + fill - 8, y - 8, 16, 16, 8, TEXT);
    for dx in -8..=width + 8 {
        let n = (dx.clamp(0, width) * 100 + width / 2) / width;
        c.hot(Hit(x + dx, y - 18, 1, 36, action(n as u8)));
    }
}

#[test]
fn volume_steps() {
    let m = Model::new(crate::config::Config::parse(crate::config::DEFAULT).unwrap());
    let f = Fonts::load(&m.config.font).unwrap();
    for width in [208, 212, 300] {
        let mut c = Canvas::new(340, 48, 1, &f, m.config.theme.accent(), None);
        volume_track(&mut c, 20, 24, width, 50, TEXT);
        for n in 0..=100 {
            assert!(c.hits.iter().any(|h| h.4 == Set("vol", n)));
        }
    }
}

#[test]
fn mini_mix_routes_per_stream() {
    let mut cfg = crate::config::Config::parse(crate::config::DEFAULT).unwrap();
    cfg.theme = crate::config::Theme::Fireside;
    let mut m = Model::new(cfg);
    let f = Fonts::load(&m.config.font).unwrap();
    let rows: Vec<_>=["Vesktop","Spotify","Zen Browser","Steam"].iter().enumerate().map(|(i,name)|serde_json::json!({"index":i+10,"properties":{"application.name":name},"channel_map":"mono","volume":{"mono":{"value":([65536,32768,45875,0][i])}}})).collect();
    m.streams = crate::services::dj::parse(&serde_json::to_vec(&rows).unwrap());
    for page in 0..2 {
        m.mix_page = Some(page);
        let mut c = Canvas::new(456, 158, 1, &f, m.config.theme.accent(), None);
        c.card();
        mini(&mut c, &m);
        let at = |x, y| c.hits.iter().find(|h| h.test(x, y)).map(|h| h.4);
        assert_eq!(at(26, 22), Some(MiniMix(None)));
        assert_eq!(at(384, 22), Some(MiniMix(Some(1 - page))));
        assert_eq!(at(273, 60), Some(StreamLevel(10 + 3 * page as u32, 50)));
        assert!(!c.hits.iter().any(|h| matches!(h.4, Mixer | Set("vol", _))));
        if page == 0 {
            assert_eq!(at(374, 96), Some(StreamLevel(11, 100)));
            assert_eq!(at(172, 132), Some(StreamLevel(12, 0)));
            if let Some(path) = std::env::var_os("NIVRA_MIX_PREVIEW") {
                c.pix.save_png(path).unwrap();
            }
        }
    }
}
