use super::*;
use crate::config::Panel;
pub(super) const NUM: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];

pub fn bar(c: &mut Canvas, m: &Model, output: &str, phase: f32) {
    let h = c.h / 2;
    let active = *m.desktops.active.get(output).unwrap_or(&1);
    let count = m.config.workspaces.max(active.clamp(1, 10) as usize) as i32;
    let dock = m.config.panel == Panel::Dock;
    let split = m.config.panel == Panel::Split && c.w > 960;
    let width = if dock { c.w.min(880) } else { c.w };
    let left = (c.w - width) / 2;
    let right = left + width;
    let step = ((width - if dock { 385 } else { 484 }) / count).clamp(23, 44);
    let work = step * count + 12;
    let start = if dock { left + 108 } else { (c.w - work) / 2 };
    let animated = 1. - (1. - phase).powi(3);
    let mut block = |x: i32, w: i32| {
        c.rect(x, 0, w, c.h, 0, LINE);
        c.rect(x + 1, 1, w - 2, c.h - 2, 0, BG);
        c.rect(x, 0, 16, 2, 0, c.accent);
        if phase < 1. {
            let beam = ((w - 36) as f32 * animated) as i32;
            c.rect(x + beam, 1, 36, 2, 0, c.accent);
            c.rect(x + w - 36 - beam, c.h - 3, 36, 2, 0, c.accent)
        }
        c.rect(x + c.w.min(w) - 16, c.h - 2, 16, 2, 0, c.accent);
    };
    if split {
        let extra = if m.stats.battery.is_some() && width > 1350 {
            180
        } else if width > 1110 && !m.desktops.layout.is_empty() {
            55
        } else {
            0
        };
        block(0, 200);
        block(start, work);
        block(right - 238 - extra, 238 + extra)
    } else {
        block(left, width)
    }
    let start = if width < 700 { left + 46 } else { start };
    let tile = if dock {
        52
    } else if width < 700 {
        38
    } else {
        119
    };
    if c.hot(Hit(left + 2, 1, tile, 40, Toggle(Page::Launcher))) {
        c.rect(left + 3, 4, tile - 2, 36, 0, TILE)
    }
    c.logo(left + 13, h, c.accent);
    if tile > 60 {
        c.label(left + 44, h, 75, "NIVRA", 16, true, TEXT)
    }
    if width > 700 {
        let x = left + tile;
        c.hot(Hit(x, 1, 44, 40, Terminal));
        c.rect(x, 12, 1, 20, 0, LINE);
        c.center(x + 25, h, ">_", 15, c.accent);
        if !dock && width > 960 {
            c.hot(Hit(x + 43, 1, 36, 40, Toggle(Page::Gallery)));
            c.center(x + 59, h, "//", 13, MUTED)
        }
    }
    if split {
        c.hot(Hit(start, 0, work, 6, Toggle(Page::Dash)));
    }
    for i in 0..count {
        let x = start + 6 + step * i;
        if x + step > right - if width > 700 { 230 } else { 100 } {
            break;
        }
        let n = i as i64 + 1;
        let hover = c.hot(Hit(x, 1, step, 42, Workspace(n)));
        let on = active == n;
        if hover || on {
            let padding = ((1. - animated) * 6.) as i32;
            c.rect(
                x + 2,
                7 + padding,
                step - 4,
                30 - padding * 2,
                0,
                if on { c.accent } else { TILE },
            )
        }
        let used = m.desktops.used.contains(&n);
        c.center(
            x + step / 2,
            h,
            NUM[i as usize],
            if step < 38 { 11 } else { 13 },
            if on {
                INK
            } else if used {
                TEXT
            } else {
                MUTED
            },
        );
        if used && !on {
            c.rect(x + step / 2 - 5, 35, 10, 2, 0, c.accent)
        }
    }
    c.hot(Hit(right - 83, 0, 83, c.h, Toggle(Page::Calendar)));
    c.center(
        right - 43,
        h,
        &m.clock.format("%H:%M").to_string(),
        16,
        TEXT,
    );
    if width < 700 {
        return;
    }
    let x = right - 227;
    c.hot(Hit(x, 0, 46, c.h, Toggle(Page::History)));
    c.center(
        x + 17,
        h,
        &if m.dnd {
            "--".into()
        } else {
            format!("{:02}", m.notices.len())
        },
        13,
        c.accent,
    );
    c.hot(Hit(x + 46, 0, 98, c.h, Toggle(Page::Control)));
    for (i, k) in [5, 10, 15, 20].into_iter().enumerate() {
        c.rect(x + 49 + 4 * i as i32, h + 10 - k, 2, k, 0, c.accent)
    }
    c.label(x + 73, h, 62, &m.stats.volume(), 13, true, TEXT);
    c.rect(right - 86, 12, 1, 20, 0, LINE);
    if !dock && width > 1110 {
        c.label(x - 65, h, 54, &m.desktops.layout, 13, true, MUTED);
        if m.stats.battery.is_some() && width > 1350 {
            c.label(
                x - 177,
                h,
                120,
                &format!(
                    "{} {}",
                    if m.stats.charging { "CHG" } else { "BAT" },
                    percent(m.stats.battery)
                ),
                13,
                true,
                MUTED,
            );
        }
    }
}
