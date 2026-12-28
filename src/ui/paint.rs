use crate::model::Action;
use anyhow::{Context, Result};
use fontdue::Font;
use std::{fs, process::Command};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

pub const BG: u32 = 0x0b1018;
pub const LINE: u32 = 0x344352;
pub const TILE: u32 = 0x19232e;
pub const TEXT: u32 = 0xf5f2ee;
pub const MUTED: u32 = 0xb6b8ca;
pub const INK: u32 = 0x1b1821;
pub struct Fonts([Font; 2]);
impl Fonts {
    pub fn load(name: &str) -> Result<Self> {
        let load = |style: &str| -> Result<Font> {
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
        Ok(Self([load("Regular")?, load("Bold")?]))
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
            hover,
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        if w < 1 || h < 1 {
            return;
        }
        let (x, y, w, h, r) = (
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            r.min(1).min(w / 2).min(h / 2) as f32,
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
        p.set_color_rgba8((color >> 16) as u8, (color >> 8) as u8, color as u8, 255);
        let s = self.scale as f32;
        self.pix.fill_path(
            &b.finish().unwrap(),
            &p,
            FillRule::Winding,
            Transform::from_scale(s, s),
            None,
        );
    }
    pub fn card(&mut self) {
        self.rect(0, 0, self.w, self.h, 20, LINE);
        self.rect(1, 1, self.w - 2, self.h - 2, 0, BG);
        for x in (4..self.w).step_by(16) {
            for y in (4..self.h).step_by(16) {
                self.rect(x, y, 1, 1, 0, 0x253241)
            }
        }
        for (x, y) in [(0, 0), (self.w - 24, self.h - 2)] {
            self.rect(x, y, 24, 2, 0, self.accent)
        }
        self.rect(0, 0, 2, 17, 0, self.accent);
        self.rect(self.w - 2, self.h - 17, 2, 17, 0, self.accent);
    }
    fn measure(&self, s: &str, size: i32, bold: bool) -> i32 {
        let px = (size * self.scale) as f32;
        (s.chars()
            .map(|c| self.fonts.0[bold as usize].metrics(c, px).advance_width)
            .sum::<f32>()
            / self.scale as f32)
            .ceil() as i32
    }
    // Text positions use the visual centre line, in logical pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn label(&mut self, x: i32, y: i32, max: i32, s: &str, size: i32, bold: bool, color: u32) {
        let px = (size * self.scale) as f32;
        let f = &self.fonts.0[bold as usize];
        let mut pen = (x * self.scale) as f32;
        let end = ((x + max) * self.scale) as f32;
        let base = y * self.scale + (px * 0.35).round() as i32;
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
            let (m, alpha) = f.rasterize(ch, px);
            if pen + m.advance_width > end + 0.5 {
                break;
            }
            for (j, &a) in alpha.iter().enumerate() {
                if a == 0 {
                    continue;
                }
                let u = pen.round() as i32 + m.xmin + (j % m.width) as i32;
                let v = base - m.ymin - m.height as i32 + (j / m.width) as i32;
                if u < 0 || u >= w || v < 0 || v >= h {
                    continue;
                }
                let k = ((v * w + u) * 4) as usize;
                for l in 0..3 {
                    data[k + l] = ((ink[l] as u32 * a as u32
                        + data[k + l] as u32 * (255 - a as u32))
                        / 255) as u8;
                }
                data[k + 3] = 255;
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
        for (i, h) in [9, 16, 11, 17, 8].into_iter().enumerate() {
            self.rect(x + i as i32 * 4, y - h / 2, 3, h, 1, c);
        }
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
