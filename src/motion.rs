use std::time::Instant;

#[derive(Default)]
pub struct Meter {
    levels: [f32; 32],
    last: Option<Instant>,
}

impl Meter {
    pub fn advance(&mut self, target: &[f32; 32], now: Instant) -> bool {
        let dt = self
            .last
            .replace(now)
            .map_or(1. / 60., |t| now.saturating_duration_since(t).as_secs_f32())
            .min(0.05);
        let rise = 1. - (-dt / 0.038).exp();
        let fall = 1. - (-dt / 0.135).exp();
        let mut moving = false;
        for (v, &goal) in self.levels.iter_mut().zip(target) {
            let goal = goal.clamp(0., 1.);
            let delta = goal - *v;
            if delta.abs() < 0.002 {
                *v = goal;
            } else {
                *v += delta * if delta > 0. { rise } else { fall };
                moving = true;
            }
        }
        moving
    }

    // The static layer is already in Wayland's little-endian BGRA format.
    pub fn paint(
        &self,
        mut dst: tiny_skia::PixmapMut<'_>,
        compact: bool,
        scale: i32,
        offset: i32,
        accent: u32,
        alpha: u16,
    ) {
        use tiny_skia::{LineCap, Paint, PathBuilder, Stroke, Transform};
        let mut b = PathBuilder::new();
        let width = if compact { 2.3 } else { 4.5 };
        if compact {
            for i in 0..7 {
                let x = 405. + i as f32 * 4.5;
                let h = 1. + self.levels[i * 4] * 9.;
                b.move_to(x, 123. - h);
                b.line_to(x, 123. + h);
            }
        } else {
            let (x, y, r, amp) = (201., 202., 99., 27.);
            for i in 0..64 {
                let (dy, dx) = (i as f32 * std::f32::consts::TAU / 64.).sin_cos();
                let tip = r + 3. + self.levels[i.min(63 - i)] * amp;
                b.move_to(x + dx * r, y + dy * r);
                b.line_to(x + dx * tip, y + dy * tip);
            }
        }
        let mut p = Paint::default();
        p.set_color_rgba8(
            accent as u8,
            (accent >> 8) as u8,
            (accent >> 16) as u8,
            (230 * alpha / 255) as u8,
        );
        let k = scale as f32;
        dst.stroke_path(
            &b.finish().unwrap(),
            &p,
            &Stroke {
                width,
                line_cap: LineCap::Round,
                ..Default::default()
            },
            Transform::from_row(k, 0., 0., k, 0., offset as f32),
            None,
        );
    }
}

#[test]
fn refresh_independent_and_settles() {
    use std::time::Duration;
    let start = Instant::now();
    for hz in [60, 120, 144] {
        let mut m = Meter::default();
        m.advance(&[0.; 32], start);
        for i in 1..=hz / 6 {
            m.advance(
                &[1.; 32],
                start + Duration::from_secs_f32(i as f32 / hz as f32),
            );
        }
        assert!((m.levels[0] - 0.9875).abs() < 0.001);
        for i in 1..=hz {
            m.advance(
                &[0.; 32],
                start + Duration::from_secs_f32(1. / 6. + i as f32 / hz as f32),
            );
        }
        assert_eq!(m.levels, [0.; 32]);
    }
}

pub fn vinyl(img: &tiny_skia::Pixmap) -> tiny_skia::Pixmap {
    use tiny_skia::*;
    let mut p = Pixmap::new(360, 360).unwrap();
    for (i, pixel) in p.pixels_mut().iter_mut().enumerate() {
        let x = (i % 360) as f32 - 180.;
        let y = (i / 360) as f32 - 180.;
        let r = x.hypot(y);
        if r > 179. {
            continue;
        }
        let gloss = ((x * 0.55 + y * 0.835) / r.max(1.)).abs().powi(19);
        let v = (20. + gloss * 34. + (r * 1.1).sin() * 6.) as u8;
        *pixel = ColorU8::from_rgba(v + 6, v + 2, v, 255).premultiply();
    }
    let mut mask = Mask::new(360, 360).unwrap();
    mask.fill_path(
        &PathBuilder::from_circle(180., 180., 114.).unwrap(),
        FillRule::Winding,
        true,
        Transform::identity(),
    );
    let k = 228. / img.width().min(img.height()) as f32;
    p.draw_pixmap(
        0,
        0,
        img.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        },
        Transform::from_row(
            k,
            0.,
            0.,
            k,
            180. - img.width() as f32 * k / 2.,
            180. - img.height() as f32 * k / 2.,
        ),
        Some(&mask),
    );
    for px in p.data_mut().as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    p
}
