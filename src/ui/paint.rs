use crate::model::Action;
use anyhow::{Context, Result};
use fontdue::Font;
use std::{fs, process::Command};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

pub const BG: u32 = 0x1b1823;
pub const LINE: u32 = 0x494150;
pub const TILE: u32 = 0x2d2936;
pub const TEXT: u32 = 0xf5f2ee;
pub const MUTED: u32 = 0xbfb8c8;
pub const INK: u32 = 0x1b1821;
// Shared between outputs, invalidated with the font set. Only alpha is cached.
#[derive(Default)]
struct Glyphs {
    masks: std::collections::HashMap<(usize, i32, char), (fontdue::Metrics, Vec<u8>)>,
    bytes: usize,
}
impl Glyphs {
    fn get(
        &mut self,
        fonts: &[Font; 3],
        index: usize,
        px: i32,
        ch: char,
    ) -> &(fontdue::Metrics, Vec<u8>) {
        const LIMIT: usize = 2 * 1024 * 1024;
        let key = (index, px, ch);
        if !self.masks.contains_key(&key) {
            let glyph = fonts[index].rasterize(ch, px as f32);
            if self.bytes + glyph.1.len() > LIMIT || self.masks.len() >= 4096 {
                self.masks.clear();
                self.bytes = 0;
            }
            self.bytes += glyph.1.len();
            self.masks.insert(key, glyph);
        }
        &self.masks[&key]
    }
}
pub struct Fonts([Font; 3], std::cell::RefCell<Glyphs>);
impl Fonts {
    pub fn load(name: &str) -> Result<Self> {
        let load = |style: &str| -> Result<Font> {
            if name == "Manrope" {
                let bytes: &[u8] = if style == "Bold" {
                    include_bytes!("../../assets/Manrope-Bold.ttf")
                } else {
                    include_bytes!("../../assets/Manrope-Medium.ttf")
                };
                return Font::from_bytes(bytes, Default::default()).map_err(anyhow::Error::msg);
            }
            let out = Command::new("fc-match")
                .args([
                    "-s",
                    "-f",
                    "%{file}\n",
                    "--",
                    &format!("{name}:style={style}:lang=ru"),
                ])
                .output()
                .context("Установи fontconfig")?;
            String::from_utf8(out.stdout)?
                .lines()
                .filter(|p| p.ends_with(".ttf") || p.ends_with(".otf"))
                .filter_map(|path| Font::from_bytes(fs::read(path).ok()?, Default::default()).ok())
                .find(|f| f.has_glyph('Я') && f.has_glyph('a'))
                .context("Установи Noto Sans или DejaVu Sans")
        };
        Ok(Self(
            [
                load("Regular")?,
                load("Bold")?,
                Font::from_bytes(
                    include_bytes!("../../assets/icons.ttf") as &[u8],
                    Default::default(),
                )
                .map_err(anyhow::Error::msg)?,
            ],
            Default::default(),
        ))
    }
}
#[derive(Clone, Copy)]
pub struct Hit(pub i32, pub i32, pub i32, pub i32, pub Action);
impl Hit {
    pub fn test(self, x: i32, y: i32) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
}
pub struct Canvas<'a> {
    pub pix: Pixmap,
    pub hits: Vec<Hit>,
    pub w: i32,
    pub h: i32,
    pub accent: u32,
    pub base_accent: u32,
    pub language: u8,
    scale: i32,
    fonts: &'a Fonts,
    hover: Option<Action>,
}
impl<'a> Canvas<'a> {
    pub fn new(
        w: i32,
        h: i32,
        scale: i32,
        fonts: &'a Fonts,
        accent: u32,
        hover: Option<Action>,
    ) -> Self {
        Self {
            pix: Pixmap::new((w * scale) as u32, (h * scale) as u32).unwrap(),
            hits: vec![],
            w,
            h,
            scale,
            fonts,
            accent,
            base_accent: accent,
            language: 0,
            hover,
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        self.surface(x, y, w, h, r, color, 255)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn surface(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32, alpha: u8) {
        if w < 1 || h < 1 {
            return;
        }
        let (x, y, w, h, r) = (
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            r.min(w / 2).min(h / 2) as f32,
        );
        let mut b = PathBuilder::new();
        b.move_to(x + r, y);
        b.line_to(x + w - r, y);
        b.quad_to(x + w, y, x + w, y + r);
        b.line_to(x + w, y + h - r);
        b.quad_to(x + w, y + h, x + w - r, y + h);
        b.line_to(x + r, y + h);
        b.quad_to(x, y + h, x, y + h - r);
        b.line_to(x, y + r);
        b.quad_to(x, y, x + r, y);
        b.close();
        let mut p = Paint::default();
        let color = self.color(color);
        p.set_color_rgba8((color >> 16) as u8, (color >> 8) as u8, color as u8, alpha);
        let s = self.scale as f32;
        self.pix.fill_path(
            &b.finish().unwrap(),
            &p,
            FillRule::Winding,
            Transform::from_scale(s, s),
            None,
        );
    }
    fn color(&self, v: u32) -> u32 {
        if let Some(t) = crate::config::Theme::STYLES
            .into_iter()
            .find(|t| t.accent() == self.base_accent)
            && let Some(i) = [BG, TILE, TEXT, MUTED, INK, LINE]
                .iter()
                .position(|&x| x == v)
        {
            return t.colors()[i];
        }
        match (self.base_accent, v) {
            (0x9d4736, BG) => 0xf8efdf,
            (0x9d4736, TILE) => 0xeee0ca,
            (0x9d4736, TEXT) => 0x403330,
            (0x9d4736, MUTED) => 0x725e53,
            (0x9d4736, INK) => 0xfff8ec,
            (0x9d4736, LINE) => 0xd8c6ae,
            (0xf2bcda, BG) => 0x302535,
            (0xf2bcda, TILE) => 0x47374d,
            (0xf2bcda, TEXT) => 0xffedf5,
            (0xf2bcda, LINE) => 0x68516c,
            (0xf2bcda, MUTED) => 0xd9bfd9,
            _ => v,
        }
    }
    pub fn spoke(&mut self, x: f32, y: f32, angle: f32, r: f32, len: f32, width: f32) {
        let (dy, dx) = angle.sin_cos();
        let mut b = PathBuilder::new();
        b.move_to(x + dx * r, y + dy * r);
        b.line_to(x + dx * (r + len), y + dy * (r + len));
        let mut p = Paint::default();
        let v = self.accent;
        p.set_color_rgba8((v >> 16) as u8, (v >> 8) as u8, v as u8, 230);
        let scale = self.scale as f32;
        self.pix.stroke_path(
            &b.finish().unwrap(),
            &p,
            &tiny_skia::Stroke {
                width,
                line_cap: tiny_skia::LineCap::Round,
                ..Default::default()
            },
            Transform::from_scale(scale, scale),
            None,
        );
    }
    pub fn card(&mut self) {
        self.surface(0, 0, self.w, self.h, 20, BG, 241);
    }
    pub(super) fn measure(&self, s: &str, size: i32, bold: bool) -> i32 {
        let s = super::i18n::tr(self.language, s);
        let px = (size * self.scale) as f32;
        (s.chars()
            .map(|c| {
                self.fonts.0[if s.starts_with(|ch: char| (0xf000..0xf300).contains(&(ch as u32))) {
                    2
                } else {
                    bold as usize
                }]
                .metrics(c, px)
                .advance_width
            })
            .sum::<f32>()
            / self.scale as f32)
            .ceil() as i32
    }
    // Text positions use the visual centre line, in logical pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn label(&mut self, x: i32, y: i32, max: i32, s: &str, size: i32, bold: bool, color: u32) {
        let s = super::i18n::tr(self.language, s);
        let px = (size * self.scale) as f32;
        let index = if s.starts_with(|ch: char| (0xf000..0xf300).contains(&(ch as u32))) {
            2
        } else {
            bold as usize
        };
        let f = &self.fonts.0[index];
        let mut cache = self.fonts.1.borrow_mut();
        let mut pen = (x * self.scale) as f32;
        let end = ((x + max) * self.scale) as f32;
        let base = y * self.scale + (px * 0.35).round() as i32;
        let color = self.color(color);
        let ink = [(color >> 16) as u8, (color >> 8) as u8, color as u8];
        let (w, h) = (self.w * self.scale, self.h * self.scale);
        let data = self.pix.data_mut();
        let mut iter = s.chars().peekable();
        while let Some(mut ch) = iter.next() {
            let cut = pen
                + f.metrics(ch, px).advance_width
                + if iter.peek().is_some() { px * 0.85 } else { 0. }
                > end;
            if cut {
                ch = '…'
            }
            let (m, alpha) = cache.get(&self.fonts.0, index, size * self.scale, ch);
            if pen + m.advance_width > end + 0.5 {
                break;
            }
            let left = pen.round() as i32 + m.xmin;
            let top = base - m.ymin - m.height as i32;
            for (row, mask) in alpha.chunks_exact(m.width.max(1)).enumerate() {
                let v = top + row as i32;
                if v < 0 || v >= h {
                    continue;
                }
                for (col, &a) in mask.iter().enumerate() {
                    let u = left + col as i32;
                    if a == 0 || u < 0 || u >= w {
                        continue;
                    }
                    let k = ((v * w + u) * 4) as usize;
                    if a == 255 {
                        data[k..k + 3].copy_from_slice(&ink);
                        data[k + 3] = 255;
                        continue;
                    }
                    for l in 0..3 {
                        data[k + l] = ((ink[l] as u32 * a as u32
                            + data[k + l] as u32 * (255 - a as u32))
                            / 255) as u8;
                    }
                    data[k + 3] = (a as u16 + data[k + 3] as u16 * (255 - a as u16) / 255) as u8;
                }
            }
            if cut {
                break;
            }
            pen += m.advance_width;
        }
    }
    pub fn center(&mut self, x: i32, y: i32, s: &str, size: i32, color: u32) {
        let w = self.measure(s, size, true);
        self.label(x - w / 2, y, w + size, s, size, true, color);
    }
    pub fn hot(&mut self, hit: Hit) -> bool {
        self.hits.push(hit);
        self.hover == Some(hit.4)
    }
    pub fn button(&mut self, hit: Hit, s: &str, active: bool) {
        let Hit(x, y, w, h, _) = hit;
        let hover = self.hot(hit);
        self.rect(
            x,
            y,
            w,
            h,
            11,
            if active {
                self.accent
            } else if hover {
                LINE
            } else {
                TILE
            },
        );
        self.center(x + w / 2, y + h / 2, s, 14, if active { INK } else { TEXT });
    }
    pub fn logo(&mut self, x: i32, y: i32, c: u32) {
        self.rect(x, y - 8, 17, 17, 8, c);
        self.rect(x - 1, y + 1, 19, 2, 0, BG);
        self.rect(x - 1, y + 5, 19, 2, 0, BG);
    }
}
impl Canvas<'_> {
    pub fn image(&mut self, x: i32, y: i32, w: i32, h: i32, img: &Pixmap) {
        let s = self.scale as f32;
        self.pix.draw_pixmap(
            0,
            0,
            img.as_ref(),
            &tiny_skia::PixmapPaint {
                quality: tiny_skia::FilterQuality::Bilinear,
                ..Default::default()
            },
            Transform::from_row(
                w as f32 * s / img.width() as f32,
                0.,
                0.,
                h as f32 * s / img.height() as f32,
                x as f32 * s,
                y as f32 * s,
            ),
            None,
        );
    }
}

impl Canvas<'_> {
    pub fn round_album(&mut self, x: i32, y: i32, d: i32, img: &Pixmap) {
        let k = self.scale as f32;
        let mut mask = tiny_skia::Mask::new(self.pix.width(), self.pix.height()).unwrap();
        let mut path = PathBuilder::new();
        let (x, y, d, r) = (x as f32, y as f32, d as f32, 13.);
        path.move_to(x + r, y);
        path.line_to(x + d - r, y);
        path.quad_to(x + d, y, x + d, y + r);
        path.line_to(x + d, y + d - r);
        path.quad_to(x + d, y + d, x + d - r, y + d);
        path.line_to(x + r, y + d);
        path.quad_to(x, y + d, x, y + d - r);
        path.line_to(x, y + r);
        path.quad_to(x, y, x + r, y);
        path.close();
        mask.fill_path(
            &path.finish().unwrap(),
            FillRule::Winding,
            true,
            Transform::from_scale(k, k),
        );
        self.pix.draw_pixmap(
            0,
            0,
            img.as_ref(),
            &tiny_skia::PixmapPaint {
                quality: tiny_skia::FilterQuality::Bilinear,
                ..Default::default()
            },
            Transform::from_row(
                d * k / img.width() as f32,
                0.,
                0.,
                d * k / img.height() as f32,
                k * x,
                k * y,
            ),
            Some(&mask),
        );
    }
}

#[test]
fn glyphs_preserve_masks_across_scales_and_faces() {
    let fonts = Fonts::load("Manrope").unwrap();
    let mut masks = Glyphs::default();
    for px in [14, 28, 14] {
        for index in 0..3 {
            for ch in ['А', 'A', '…', ' ', ''] {
                let (metrics, alpha) = masks.get(&fonts.0, index, px, ch);
                let (reference, mask) = fonts.0[index].rasterize(ch, px as f32);
                assert_eq!(metrics.advance_width, reference.advance_width);
                assert_eq!(*alpha, mask);
            }
        }
    }
    assert_eq!(masks.masks.len(), 30);
    masks.bytes = 2 * 1024 * 1024;
    masks.get(&fonts.0, 0, 20, 'B');
    assert_eq!(masks.masks.len(), 1);
}
