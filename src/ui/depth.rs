use super::*;
use crate::{
    config::{Panel, Theme},
    services::walls,
};
use tiny_skia::{PixmapPaint, Transform};

// Left contours in a 300 × 169 reference frame. Only mask the clock layer.
pub fn paint(p: &mut Pixmap, m: &Model, fonts: &Fonts, photo: &Pixmap) {
    let t = m.config.theme;
    if !m.config.rail.depth || m.config.panel != Panel::Rail {
        return;
    }
    let path = walls::active()
        .filter(|p| p.is_file())
        .unwrap_or_else(|| walls::library().join(format!("{}.jpg", t.name())));
    if !path.is_file() || path.file_stem().and_then(|s| s.to_str()) != Some(t.name()) {
        return;
    }
    let (edge, cy, ink): (&[i32], i32, u32) = match t {
        Theme::Sumire => (&[178, 168, 160, 154, 151, 148, 147, 147, 148], 83, 0xffefff),
        Theme::Momiji => (
            &[124, 118, 123, 128, 126, 126, 125, 124, 122],
            103,
            0x55231c,
        ),
        Theme::Sakura => (&[149, 139, 135, 130, 131, 136, 135, 140, 132], 70, 0x562343),
        Theme::Momo => (&[122, 117, 108, 100, 86, 98, 94, 105, 98], 65, 0x471a29),
        Theme::Asa => (&[105, 108, 113, 115, 116, 117, 118, 119, 119], 75, 0xfff9f0),
        _ => return,
    };
    let (w, h) = (p.width() as f32, p.height() as f32);
    let z = (w / photo.width() as f32).max(h / photo.height() as f32);
    let (sw, sh) = (photo.width() as f32 * z, photo.height() as f32 * z);
    let scale = sw / 300.;
    let size = (scale * if t == Theme::Momo { 18. } else { 25. }) as i32;
    let right = ((w - sw) * 0.5 + (edge[4] + 3) as f32 * scale) as i32;
    let y = ((h - sh) * 0.5 + cy as f32 * sh / 169.) as i32;
    if size < 18 || right - size * 3 < (w * 0.07) as i32 || y < size || y + size > h as i32 {
        return;
    }
    let mut layer = Canvas::new(size * 4, size * 2, 1, fonts, m.accent, None);
    let time = m.clock.format("%H:%M").to_string();
    let tw = layer.measure(&time, size, true);
    let x = right - layer.w;
    let shadow = if ink > 0x800000 { 0x241527 } else { 0xfff5ec };
    for (dx, dy, color) in [
        (-1, 0, shadow),
        (1, 0, shadow),
        (0, -1, shadow),
        (0, 2, shadow),
        (0, 0, ink),
    ] {
        layer.label(
            layer.w - tw + dx,
            size + dy,
            tw + size,
            &time,
            size,
            true,
            color,
        );
    }
    let stride = layer.w as usize * 4;
    for (row, data) in layer.pix.data_mut().chunks_exact_mut(stride).enumerate() {
        let u = ((row as f32 - size as f32) / scale / 5. + 4.).clamp(0., 7.999);
        let i = u as usize;
        let limit = edge[i] as f32 + (edge[i + 1] - edge[i]) as f32 * u.fract();
        let cut = ((w - sw) * 0.5 + limit * scale - x as f32).max(0.) as usize;
        if cut * 4 < stride {
            data[cut * 4..].fill(0)
        }
    }
    p.draw_pixmap(
        x,
        y - size,
        layer.pix.as_ref(),
        &PixmapPaint {
            opacity: 0.91,
            ..Default::default()
        },
        Transform::identity(),
        None,
    );
}
