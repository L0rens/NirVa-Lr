use crate::config::Theme;
use tiny_skia::{Color, FilterQuality, Pixmap, PixmapPaint, Transform};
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
                quality: if s == 1. {
                    FilterQuality::Nearest
                } else {
                    FilterQuality::Bicubic
                },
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
    } else {
        p.fill(if Theme::STYLES.contains(&theme) {
            let v = theme.colors()[1];
            Color::from_rgba8((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
        } else if theme == Theme::Sumi {
            Color::from_rgba8(229, 216, 199, 255)
        } else {
            Color::from_rgba8(35, 27, 42, 255)
        });
    }
    p
}
#[test]
fn native_pixels_preserved() {
    let mut p = Pixmap::new(13, 7).unwrap();
    for (i, px) in p.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        *px = [i as u8, 255 - i as u8, 19, 255];
    }
    assert_eq!(draw(13, 7, Theme::Sumire, Some(&p)).data(), p.data());
}
