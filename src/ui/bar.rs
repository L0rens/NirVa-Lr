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
        c.rect(x, 1, w, c.h - 2, 17, BG);
    };
    let space = if dock { 227 } else { start - 12 };
    let lw = if dock || width < 700 {
        48
    } else {
        space.min(if m.desktops.title.is_empty() {
            195
        } else {
            (m.desktops.title.chars().count() as i32 * 10 + 84).min(325)
        })
    };
    let s = &m.stats;
    let net = if s.network.is_empty() {
        0
    } else {
        (s.network.chars().count() as i32 * 9 + 40).min(111)
    };
    let needed = net
        + 38 * i32::from(!m.desktops.layout.is_empty())
        + 68 * i32::from(s.volume.is_some())
        + 68 * i32::from(s.battery.is_some());
    let rw = space
        .min(if needed == 0 { 230 } else { needed + 66 })
        .max(105);
    if split {
        block(0, lw);
        block(start, work);
        block(right - rw, rw)
    } else {
        block(left, width)
    }
    let start = if width < 700 { left + 46 } else { start };
    c.hot(Hit(left, 0, 45, 44, Toggle(Page::Launcher)));
    c.center(left + 24, h, "", 18, c.accent);
    if lw > 90 {
        c.hot(Hit(left + 45, 0, lw - 45, 44, Terminal));
        c.label(
            left + 49,
            h,
            lw - 60,
            if m.desktops.title.is_empty() {
                "Рабочий стол"
            } else {
                &m.desktops.title
            },
            14,
            true,
            TEXT,
        );
    }
    if split {
        c.hot(Hit(start, 0, work, 6, Toggle(Page::Dash)));
    }
    for i in 0..count {
        let x = start + 6 + step * i;
        if x + step
            > right
                - if dock {
                    230
                } else if width >= 700 {
                    rw
                } else {
                    100
                }
        {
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
                15,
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
    let mut x = right - 14;
    if width > 700 {
        c.hot(Hit(x - 34, 0, 42, 44, Toggle(Page::History)));
        c.center(
            x - 13,
            h,
            if m.dnd { "" } else { "" },
            15,
            if m.notices.is_empty() {
                MUTED
            } else {
                c.accent
            },
        );
        x -= 40;
        let edge = right - rw;
        c.hot(Hit(edge, 0, x - edge, 44, Toggle(Page::Control)));

        for (icon, text) in [
            ("", m.desktops.layout.clone()),
            ("", s.battery.map(|n| format!("{n}%")).unwrap_or_default()),
            (
                if s.mute { "" } else { "" },
                s.volume.map(|_| s.volume()).unwrap_or_default(),
            ),
            ("", s.network.clone()),
        ] {
            if text.is_empty() {
                continue;
            }
            let size = if icon.is_empty() {
                38
            } else if icon == "" {
                (x - edge - 8).min(net)
            } else {
                68
            };
            if size < 36 || x - size < edge {
                continue;
            }
            x -= size;
            if !icon.is_empty() {
                c.center(x + 11, h, icon, 15, c.accent)
            }
            let gap = if icon.is_empty() { 2 } else { 25 };
            c.label(x + gap, h, size - gap, &text, 12, true, TEXT);
        }
        if x == right - 54 {
            c.center(edge + 40, h, "", 17, c.accent);
            c.label(edge + 70, h, rw - 126, "Управление", 14, true, TEXT);
        }
    } else {
        c.center(
            right - 50,
            h,
            &m.clock.format("%H:%M").to_string(),
            14,
            TEXT,
        );
    }
}
