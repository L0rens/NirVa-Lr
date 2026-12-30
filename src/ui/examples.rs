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

#[test]
fn tray_themes() {
    let mut m = Model::new(Config::parse(DEFAULT).unwrap());
    m.config.panel = Panel::Rail;
    let fonts = Fonts::load(&m.config.font).unwrap();
    let mut sheet = Pixmap::new(888, 660).unwrap();
    sheet.fill(tiny_skia::Color::from_rgba8(53, 46, 57, 255));
    for (i, t) in Theme::STYLES.into_iter().enumerate() {
        m.config.theme = t;
        m.accent = t.accent();
        m.tray = ["L0reVPN · Подключён", "Music", "Chat"]
            .iter()
            .map(|name| crate::services::tray::Item {
                id: name.to_string(),
                title: name.to_string(),
                icon: None,
                attention: name == &"Chat",
                menu_only: false,
            })
            .collect();
        let v = View {
            workspace: None,
            tray_phase: 1.,
            phase: 1.,
            model: &m,
            fonts: &fonts,
            photo: None,
            hover: Some(TrayOpen(0)),
        };
        let (bar, hits) = v.render(Kind::Bar, "DP", 46, 900, 2);
        let (early, targets) = View {
            phase: 0.,
            workspace: Some(2.5),
            tray_phase: 0.,
            ..v
        }
        .render(Kind::Bar, "DP", 46, 900, 2);
        assert!(early.data() != bar.data());
        assert!(
            targets
                .iter()
                .map(|h| (h.1, h.4))
                .eq(hits.iter().map(|h| (h.1, h.4)))
        );
        assert_eq!(
            hits.iter().filter(|h| matches!(h.4, TrayOpen(_))).count(),
            3
        );
        sheet.draw_pixmap(
            28 + i as i32 * 148,
            -1160,
            bar.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        m.tray = m.tray.iter().cycle().take(15).cloned().collect();
        let (_, hits) = View {
            workspace: None,
            tray_phase: 1.,
            phase: 1.,
            model: &m,
            fonts: &fonts,
            photo: None,
            hover: None,
        }
        .render(Kind::Bar, "DP", 46, 720, 1);
        assert!(hits.iter().any(|h| h.4 == Toggle(Page::Tray)));
    }
    if let Ok(path) = std::env::var("NIVRA_TRAY_PREVIEW") {
        sheet.save_png(path).unwrap();
    }
}
