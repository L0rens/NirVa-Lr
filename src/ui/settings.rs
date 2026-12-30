use super::*;
use crate::desktop::Desktop;

fn row(c: &mut Canvas, y: i32, title: &str, value: &str, less: Desktop, more: Desktop) {
    c.label(32, y, 330, title, 16, false, TEXT);
    c.center(490, y, value, 15, TEXT);
    for (x, text, next) in [(380, "−", less), (564, "+", more)] {
        c.button(Hit(x, y - 17, 38, 34, EditDesktop(next)), text, false);
    }
}
fn toggle(c: &mut Canvas, y: i32, title: &str, on: bool, next: Desktop) {
    c.label(32, y, 460, title, 16, false, TEXT);
    let hot = c.hot(Hit(24, y - 21, 586, 42, EditDesktop(next)));
    c.rect(
        548,
        y - 13,
        52,
        26,
        13,
        if on {
            c.accent
        } else if hot {
            MUTED
        } else {
            LINE
        },
    );
    c.rect(
        if on { 576 } else { 552 },
        y - 10,
        20,
        20,
        10,
        if on { INK } else { TEXT },
    );
}
pub fn draw(c: &mut Canvas, m: &Model) {
    let d = m.draft;
    c.label(30, 34, 300, "Настройки", 23, true, TEXT);
    c.button(Hit(430, 14, 132, 38, Toggle(Page::Themes)), "Темы", false);
    let hot = c.hot(Hit(575, 12, 42, 42, Close));
    c.center(596, 33, "×", 24, if hot { TEXT } else { MUTED });
    c.rect(29, 102, 574, 1, 0, LINE);
    for (i, s) in ["Окна", "Ввод", "Эффекты", "Сеанс"].into_iter().enumerate() {
        let x = 93 + i as i32 * 148;
        let active = m.section == i;
        let hot = c.hot(Hit(x - 69, 56, 138, 46, Section(i)));
        c.center(
            x,
            78,
            s,
            16,
            if active {
                c.accent
            } else if hot {
                TEXT
            } else {
                MUTED
            },
        );
        if active {
            c.rect(x - 31, 100, 62, 3, 1, c.accent);
        }
    }
    macro_rules! number {
        ($y:expr,$title:expr,$key:ident,$step:expr,$min:expr,$max:expr,$unit:expr) => {
            row(
                c,
                $y,
                $title,
                &format!("{} {}", d.$key, $unit),
                Desktop {
                    $key: d.$key.saturating_sub($step).max($min),
                    ..d
                },
                Desktop {
                    $key: d.$key.saturating_add($step).min($max),
                    ..d
                },
            )
        };
    }
    macro_rules! switch {
        ($y:expr,$title:expr,$key:ident) => {
            toggle(c, $y, $title, d.$key, Desktop { $key: !d.$key, ..d })
        };
    }
    match m.section {
        0 => {
            number!(138, "Между окнами", inner, 1, 0, 20, "px");
            number!(184, "До края экрана", outer, 2, 0, 36, "px");
            number!(230, "Толщина рамки", border, 1, 0, 6, "px");
            number!(276, "Скругление", radius, 2, 0, 30, "px");
            switch!(326, "Менять размер за край окна", resize);
            switch!(372, "Сохранять направление разделения", preserve);
        }
        1 => {
            number!(135, "Повтор клавиш", repeat, 5, 10, 60, "Гц");
            number!(179, "Задержка повтора", delay, 25, 150, 650, "мс");
            switch!(223, "Фокус следует за курсором", follow);
            switch!(267, "Мышь без ускорения", flat);
            switch!(311, "Естественная прокрутка тачпада", natural);
            switch!(355, "Касание вместо щелчка", tap);
            switch!(399, "Отключать тачпад при наборе", typing);
        }
        2 => {
            c.label(32, 144, 215, "Анимации", 16, false, TEXT);
            for (i, t) in ["Нет", "Быстро", "Плавно"].into_iter().enumerate() {
                c.button(
                    Hit(
                        284 + i as i32 * 108,
                        126,
                        101,
                        36,
                        EditDesktop(Desktop {
                            motion: i as u8,
                            ..d
                        }),
                    ),
                    t,
                    d.motion == i as u8,
                );
            }
            number!(
                198,
                "Непрозрачность неактивных окон",
                opacity,
                5,
                60,
                100,
                "%"
            );
            switch!(247, "Размытие", blur);
            switch!(294, "Тени окон", shadows);
            switch!(339, "Аудиоспектр в плеере", spectrum);
            switch!(383, "Nivra Ambient · частицы на обоях", ambient);
            c.button(
                Hit(
                    260,
                    14,
                    157,
                    38,
                    EditDesktop(Desktop {
                        motion: 0,
                        ambient: false,
                        blur: false,
                        shadows: false,
                        spectrum: false,
                        opacity: 100,
                        ..d
                    }),
                ),
                "Убрать эффекты",
                false,
            );
        }
        _ => {
            switch!(143, "Не беспокоить при запуске", quiet);
            switch!(
                189,
                "Показывать текст во всплывающих уведомлениях",
                previews
            );
            switch!(233, "Nivra Sounds · системные звуки", sounds);
            for (i, (s, a)) in [
                ("Панель и часы", Toggle(Page::PanelSettings)),
                ("Рабочие столы и мониторы", Tab(3)),
                ("Темы", Toggle(Page::Themes)),
                ("Обои", Toggle(Page::Gallery)),
                ("Сочетания клавиш", Lesson(tour::HELP)),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 269 + 35 * i as i32;
                let hot = c.hot(Hit(23, y - 17, 586, 34, a));
                c.label(32, y, 430, s, 15, true, if hot { c.accent } else { TEXT });
                c.center(578, y, "→", 19, c.accent);
            }
        }
    }
    c.rect(29, 429, 574, 1, 0, LINE);
    c.label(
        31,
        454,
        580,
        if d != m.desktop {
            "Есть изменения. Esc отменит их."
        } else if std::env::var_os("SWAYSOCK").is_some()
            && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none()
        {
            "Sway поддерживает только часть настроек Hyprland."
        } else {
            "Настройки сохраняются отдельно для тестового сеанса."
        },
        13,
        false,
        MUTED,
    );
    c.button(
        Hit(29, 479, 145, 38, EditDesktop(Desktop::default())),
        "Стандартные",
        false,
    );
    c.button(
        Hit(308, 479, 120, 38, EditDesktop(m.desktop)),
        "Отменить",
        false,
    );
    c.button(Hit(440, 479, 163, 38, ApplyDesktop), "Применить", true);
}
