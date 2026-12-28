// Procedural desktop background. Coordinates are normalized to the output, including ultrawide.
use crate::config::Theme;
use tiny_skia::{
    Color, FillRule, FilterQuality, Paint, PathBuilder, Pixmap, PixmapPaint, Transform,
};
fn rgb(v: u32) -> [f32; 3] {
    [(v >> 16) as f32, ((v >> 8) & 255) as f32, (v & 255) as f32]
}
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0., 1.))
}
fn random(s: &mut u32) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    (*s as f32) / (u32::MAX as f32)
}
fn shape(p: &mut Pixmap, pts: &[(f32, f32)], color: u32) {
    let mut b = PathBuilder::new();
    b.move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] {
        b.line_to(x, y)
    }
    b.close();
    let mut paint = Paint::default();
    paint.set_color_rgba8((color >> 16) as u8, (color >> 8) as u8, color as u8, 255);
    if let Some(path) = b.finish() {
        p.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}
fn ridge(x: f32, i: f32) -> f32 {
    let t = x * 9. + i * 5.2;
    (x - 0.688).abs().powf(0.65) * (0.29 - 0.022 * i)
        + (t * 1.7).sin() * 0.039
        + (t * 3.4).cos() * 0.018
        + (t * 6.4).sin() * 0.008
        + (t * 13.).sin() * 0.003
        + (t * 37.).sin() * 0.0015
}
pub fn draw(width: u32, height: u32, theme: Theme, photo: Option<&Pixmap>) -> Pixmap {
    let mut p = Pixmap::new(width, height).unwrap();
    let (w, h) = (width as f32, height as f32);
    if let Some(img) = photo {
        p.fill(Color::BLACK);
        let s = (w / img.width() as f32).max(h / img.height() as f32);
        p.draw_pixmap(
            0,
            0,
            img.as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..Default::default()
            },
            Transform::from_row(
                s,
                0.,
                0.,
                s,
                (w - img.width() as f32 * s) * 0.5,
                (h - img.height() as f32 * s) * 0.5,
            ),
            None,
        );
        return p;
    }
    let mut seed = 987654321;
    let (top, mid, glow, sun, hills) = match theme {
        Theme::Sumi | Theme::Yume | Theme::Ember => (
            0x10162e,
            0x96658c,
            0xff965f,
            0xffedbb,
            [0xb56170, 0x844b69, 0x53375a, 0x322941, 0x1e1e37, 0x101526],
        ),
        Theme::Iris => (
            0x110e2a,
            0x63589b,
            0xeb89bb,
            0xffefe3,
            [0x915c98, 0x6a4987, 0x4c3a72, 0x322751, 0x1e1e37, 0x101526],
        ),
        Theme::Mint => (
            0x071829,
            0x396982,
            0x6fe3c4,
            0xfff5d3,
            [0x519595, 0x3a7280, 0x285069, 0x1c3852, 0x15283d, 0x0b1626],
        ),
    };
    let r = h.min(w) * 0.105;
    for (j, row) in p
        .data_mut()
        .chunks_exact_mut(width as usize * 4)
        .enumerate()
    {
        let y = j as f32 / h;
        let base = mix(rgb(top), rgb(mid), y * 1.88);
        let mut streak = 0.;
        let flicker = random(&mut seed);
        for (i, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = i as f32 / w;
            let dx = (x - 0.69) * w;
            let dy = (y - 0.39) * h;
            let d2 = (dx * dx + dy * dy) / (r * r);
            let mut c = mix(base, rgb(glow), 1.25 / (1. + d2 * 0.17));
            c = mix(c, rgb(sun), ((1. - d2) * r * 0.5 + 0.5).clamp(0., 1.));
            if y > 0.652 {
                if random(&mut seed) < 0.04 {
                    streak = random(&mut seed) - 0.5
                }
                c = mix(rgb(mid), rgb(top), (y - 0.65) * 2.8);
                let u = dx / r + streak * 0.75;
                c = mix(
                    c,
                    rgb(glow),
                    ((0.94 - y) * 3.9) / (1. + u * u) + (flicker + streak - 0.55) * 0.11,
                );
                if u.abs() < 0.8 && flicker + streak > 1.0 {
                    c = mix(c, rgb(sun), (0.96 - y) * 3.5)
                }
            }
            let grain = (random(&mut seed) - 0.5) * 5.;
            for k in 0..3 {
                pixel[k] = (c[k] + grain) as u8
            }
            pixel[3] = 255;
        }
    }
    let mut star = Paint::default();
    for _ in 0..(w * 0.15) as usize {
        let x = random(&mut seed) * w;
        let y = random(&mut seed) * 0.32;
        star.set_color_rgba8(
            255,
            244,
            215,
            (random(&mut seed) * (1. - y * 3.) * 220.) as u8,
        );
        let path =
            PathBuilder::from_circle(x, y * h, (0.00045 + random(&mut seed) * 0.0009) * h).unwrap();
        p.fill_path(&path, &star, FillRule::Winding, Transform::identity(), None);
    }
    for (i, &col) in hills.iter().enumerate() {
        let mut pts = vec![];
        let bottom = if i < 3 { 0.653 } else { 1. };
        for j in 0..=width {
            let x = j as f32 / w;
            let k = i as f32;
            let mut y = 0.547 + k * 0.049 - ridge(x, k);
            if i >= 3 {
                y += 0.19 + k * 0.005 - (x - 0.64).abs() * 0.17;
            }
            pts.push((j as f32, y.min(bottom) * h));
        }
        pts.extend([(w, h * bottom), (0., h * bottom)]);
        shape(&mut p, &pts, col);
        if i >= 3 {
            for _ in 0..(w * 0.33) as usize {
                let x = random(&mut seed) * w;
                let y = pts[x as usize].1;
                let height = (0.007 + random(&mut seed).powi(4) * 0.08)
                    * (i as f32 - 2.7)
                    * h
                    * (0.2 + (x / w - 0.64).abs());
                let mut tree = vec![(x, y - height)];
                for side in [1., -1.] {
                    for j in 0..9 {
                        let f = (if side > 0. { j } else { 8 - j }) as f32 / 9.;
                        let bw = height * (0.027 + 0.113 * f);
                        let t = y - height * (0.9 - f);
                        tree.push((x + bw * side, t + height * 0.065));
                        tree.push((x + bw * side * 0.5, t + height * 0.055));
                    }
                }
                shape(&mut p, &tree, col)
            }
        }
    }
    for (x, y, k) in [
        (0.51, 0.31, 1.),
        (0.535, 0.324, 0.72),
        (0.55, 0.29, 0.6),
        (0.564, 0.316, 0.44),
        (0.485, 0.339, 0.55),
    ] {
        let (x, y, s) = (x * w, y * h, k * h * 0.014);
        shape(
            &mut p,
            &[
                (x - s, y - s * 0.45),
                (x, y - s * 0.1),
                (x + s, y - s * 0.57),
                (x, y + s * 0.14),
            ],
            0x242038,
        )
    }
    p
}
