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

#[test]
#[ignore = "manual CPU benchmark: cargo test --release frame_cost -- --ignored --nocapture"]
fn frame_cost() {
    let mut m = Model::new(Config::parse(DEFAULT).unwrap());
    m.config.panel = Panel::Rail;
    m.config.theme = Theme::Fireside;
    m.stats.volume = Some(68);
    m.page = Some(Page::Dash);
    m.tab = 0;
    let fonts = Fonts::load(&m.config.font).unwrap();
    let view = View {
        workspace: Some(1.5),
        phase: 0.6,
        tray_phase: 1.,
        model: &m,
        fonts: &fonts,
        photo: None,
        hover: Some(Terminal),
    };
    for (kind, w, h) in [
        (Kind::Bar, 46, 1080),
        (Kind::Bar, 46, 1440),
        (Kind::Popup, 866, 386),
    ] {
        let mut times = Vec::new();
        for i in 0..220 {
            let start = std::time::Instant::now();
            let (mut pix, hits) = view.render(kind, "DP", w, h, 1);
            for px in pix.data_mut().chunks_exact_mut(4) {
                px.swap(0, 2);
            }
            let elapsed = start.elapsed().as_nanos();
            if i >= 20 {
                times.push(elapsed);
            }
            if i == 0 {
                println!(
                    "pixels {w}x{h} {:x}",
                    pix.data()
                        .iter()
                        .fold(0u64, |acc, &b| acc.wrapping_mul(31).wrapping_add(b as u64))
                );
            }
            std::hint::black_box((pix, hits));
        }
        times.sort_unstable();
        println!("{w}x{h} median {} ns p95 {} ns", times[100], times[189]);
    }
}

#[test]
fn check_island_stack() {
    let mut m = Model::new(Config::parse(DEFAULT).unwrap());
    m.config.theme = Theme::Fireside;
    m.accent = m.config.theme.accent();
    let f = Fonts::load(&m.config.font).unwrap();
    let start = std::time::Instant::now() - std::time::Duration::from_secs(1);
    m.song_since = Some(start);
    m.track.title = "KATAMARI".into();
    m.track.artist = "femtanyl".into();
    for (id, app, title, body) in [
        (1, "Telegram", "Избранное", "Ссылка сохранена"),
        (2, "Nivra", "Снимок экрана", "Скопирован в буфер обмена"),
        (3, "Steam", "Загрузка завершена", "Можно играть"),
    ] {
        m.push(crate::model::Notice {
            id,
            app: app.into(),
            title: title.into(),
            body: body.into(),
            expires: None,
        });
    }
    m.sync_banners(start);
    let v = View {
        model: &m,
        fonts: &f,
        photo: None,
        workspace: None,
        phase: 1.,
        tray_phase: 1.,
        hover: None,
    };
    let (a, hits) = v.render(Kind::Island, "DP", 336, 64, 1);
    assert_eq!(hits.len(), 1);
    let (b, hits) = v.render(Kind::Toast, "DP", 356, 280, 1);
    assert_eq!(hits.len(), 3);
    if let Some(dir) = std::env::var_os("NIVRA_STACK_PREVIEW") {
        a.save_png(std::path::Path::new(&dir).join("island.png"))
            .unwrap();
        b.save_png(std::path::Path::new(&dir).join("stack.png"))
            .unwrap();
    }
}
