use super::*;
use crate::config::{Config, DEFAULT, Panel, Theme};
use tiny_skia::{PixmapPaint, Transform};
pub fn examples() -> anyhow::Result<()> {
    let mut m = Model::new(Config::parse(DEFAULT)?);
    m.config.theme = Theme::Mint;
    let f = Fonts::load(&m.config.font)?;
    let color = m.config.theme.accent();
    let mut sheet = Canvas::new(1152, 3 * 490, 1, &f, color, None);
    sheet.rect(0, 0, sheet.w, sheet.h, 0, 0x0b0d13);
    let bg = landscape::draw(1112, 420, m.config.theme, None);
    m.desktops.active.insert("DP".into(), 4);
    m.desktops.used.extend([1, 2, 4, 7]);
    m.desktops.layout = "RU".into();
    m.stats.volume = Some(68);
    for (i, (panel, name)) in [
        (Panel::Line, "A    /    STRIP     +     Верхняя панель"),
        (Panel::Split, "B    /    SPLIT     +     Три островка"),
        (Panel::Dock, "C    /    DOCK      +     Нижний док"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 490 * i as i32;
        m.config.panel = panel;
        sheet.label(22, y + 27, 970, name, 17, true, TEXT);
        sheet.label(1005, y + 27, 134, "NIVRA  /  01", 15, true, color);
        sheet.pix.draw_pixmap(
            20,
            y + 52,
            bg.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        let mut c = Canvas::new(1088, 44, 1, &f, color, None);
        bar::bar(&mut c, &m, "DP", 1.);
        sheet.pix.draw_pixmap(
            32,
            y + if panel == Panel::Dock { 418 } else { 62 },
            c.pix.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    sheet.pix.save_png("panels.png")?;
    Ok(())
}
