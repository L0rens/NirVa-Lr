pub type Row = (&'static str, &'static str);
pub const GROUPS: &[(&str, &[Row])] = &[
    (
        "Приложения",
        &[
            ("Super + G", "Игровой режим"),
            ("Super + A", "Найти приложение"),
            ("Super + Enter", "Открыть Kitty с Fish"),
            ("Super + T", "Открыть Kitty с Fish"),
            ("Super + Alt + T", "Выдвинуть или убрать терминал"),
            ("Super + `", "Выдвинуть или убрать терминал"),
            ("Super + B", "Открыть браузер"),
            ("Super + C", "Открыть nano в Kitty"),
            ("Super + E", "Открыть домашнюю папку"),
            ("Super + Shift + K", "Посчитать выражение"),
            ("Super + /", "Открыть этот справочник"),
            ("Alt + Shift", "Сменить раскладку US / RU"),
        ],
    ),
    (
        "Окна",
        &[
            ("Super + Tab", "Найти окно по названию"),
            ("Alt + Tab", "Следующее окно"),
            ("Alt + Shift + Tab", "Предыдущее окно"),
            ("Super + Q", "Закрыть окно"),
            ("Alt + F4", "Закрыть окно"),
            ("Super + W", "Переключить плавающий режим"),
            ("Super + Alt + P", "Закрепить плавающее окно"),
            ("Super + F", "Развернуть на весь экран"),
            ("Super + J", "Сменить направление разделения"),
            ("Alt + P", "Включить псевдотайлинг"),
            ("Super + стрелки", "Переместить фокус"),
            ("Super + Shift + стрелки", "Изменить размер окна"),
            ("Super + Ctrl + Shift + стрелки", "Переместить окно"),
        ],
    ),
    (
        "Свободные окна",
        &[
            ("Ctrl + W", "Открепить или вернуть в сетку"),
            ("Ctrl + ЛКМ", "Перетащить окно"),
            ("Ctrl + ПКМ", "Изменить размер окна"),
            ("Ctrl + Alt + W", "Передать Ctrl + W приложению"),
        ],
    ),
    (
        "Рабочие столы",
        &[
            ("Super + 1…0", "Перейти на стол I–X (0 — десятый)"),
            ("Super + Shift + 1…0", "Перенести окно на стол I–X"),
            ("Super + Ctrl + ←", "Предыдущий занятый стол"),
            ("Super + Ctrl + →", "Следующий занятый стол"),
            ("Super + Ctrl + ↓", "Первый пустой стол"),
            ("Super + колесо вверх", "Предыдущий занятый стол"),
            ("Super + колесо вниз", "Следующий занятый стол"),
            ("Super + S", "Показать скрытое пространство"),
            ("Super + Shift + S", "Отправить туда активное окно"),
            ("Super + ЛКМ", "Тянуть окно мышью"),
            ("Super + ПКМ", "Изменить размер мышью"),
        ],
    ),
    (
        "Панель",
        &[
            ("Super + Space", "Открыть обзор"),
            ("Super + I", "Все настройки"),
            ("Super + Alt + F", "Развернуть в рабочей области"),
            ("Super + D", "Быстрые настройки"),
            ("Super + M", "Показать плеер"),
            ("Super + N", "История уведомлений"),
            ("Super + Shift + C", "Календарь"),
            ("Super + Shift + W", "Галерея обоев"),
            ("Super + Shift + T", "Следующая тема"),
            ("Super + H", "Показать или скрыть виджеты"),
            ("Super + Ctrl + P", "Запустить или отменить таймер"),
            ("Ctrl + Shift + Esc", "Графики нагрузки"),
        ],
    ),
    (
        "Звук и экран",
        &[
            ("F10", "Включить или выключить звук"),
            ("F11", "Убавить громкость"),
            ("F12", "Прибавить громкость"),
            ("XF86AudioMute", "Переключить звук"),
            ("XF86AudioMicMute", "Переключить микрофон"),
            ("XF86AudioLowerVolume", "Убавить громкость"),
            ("XF86AudioRaiseVolume", "Прибавить громкость"),
            ("XF86AudioPlay", "Пауза или воспроизведение"),
            ("XF86AudioPrev", "Предыдущий трек"),
            ("XF86AudioNext", "Следующий трек"),
            ("XF86MonBrightnessDown", "Уменьшить яркость"),
            ("XF86MonBrightnessUp", "Увеличить яркость"),
        ],
    ),
    (
        "Сеанс и снимки",
        &[
            ("Super + L", "Заблокировать экран"),
            ("Super + Esc", "Меню питания"),
            ("Super + Delete", "Меню питания"),
            ("Ctrl + Alt + Delete", "Меню питания"),
            ("Super + Shift + R", "Перечитать настройки"),
            ("Super + Ctrl + R", "Запустить оболочку после сбоя"),
            ("Print", "Выделить и скопировать область"),
            ("Shift + Print", "Снимок всего экрана"),
            ("Super + P", "Снимок области"),
            ("Super + Shift + P", "Скопировать цвет с экрана"),
        ],
    ),
];
#[test]
fn every_binding_is_documented() {
    use std::collections::BTreeSet;
    let mut actual = BTreeSet::new();
    for line in include_str!("../../profile/hyprland.conf")
        .lines()
        .filter(|l| l.starts_with("bind"))
    {
        let mut parts = line.split_once('=').unwrap().1.split(',').map(str::trim);
        let mods = parts.next().unwrap();
        let key = parts.next().unwrap();
        actual.insert(format!("{mods} {key}").trim().to_lowercase());
    }
    let mut shown = BTreeSet::new();
    for (key, _) in GROUPS.iter().flat_map(|(_, rows)| rows.iter()) {
        if *key == "Alt + Shift" {
            continue;
        }
        let s = key
            .to_lowercase()
            .replace(" + ", " ")
            .replace("enter", "return")
            .replace("esc", "escape")
            .replace('/', "slash")
            .replace('`', "grave")
            .replace("лкм", "mouse:272")
            .replace("пкм", "mouse:273")
            .replace("колесо вверх", "mouse_up")
            .replace("колесо вниз", "mouse_down")
            .replace('←', "left")
            .replace('→', "right")
            .replace('↓', "down");
        if s.ends_with("стрелки") {
            for d in ["left", "right", "up", "down"] {
                shown.insert(s.replace("стрелки", d));
            }
        } else if s.ends_with("1…0") {
            for d in 0..10 {
                shown.insert(s.replace("1…0", &d.to_string()));
            }
        } else {
            shown.insert(s);
        }
    }
    assert_eq!(actual, shown);
}
