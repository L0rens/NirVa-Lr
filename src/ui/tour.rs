use super::*;
pub(crate) struct Step {
    title: &'static str,
    hint: &'static str,
    keys: [(&'static str, &'static str); 3],
}
pub(crate) const STEPS: [Step; 4] = [
    Step {
        title: "Привет! Это Nivra",
        hint: "Super — клавиша с логотипом Windows. Начни с неё.",
        keys: [
            ("Super + A", "Найти приложение"),
            ("Super + Enter", "Открыть Kitty с Fish"),
            ("Super + /", "Показать все сочетания"),
        ],
    },
    Step {
        title: "Окна и рабочие столы",
        hint: "Римские цифры на панели переключают рабочие столы.",
        keys: [
            ("Super + 2", "Перейти на второй стол"),
            ("Super + Shift + 2", "Перенести туда окно"),
            ("Super + Q", "Закрыть активное окно"),
        ],
    },
    Step {
        title: "Музыка и управление",
        hint: "Запусти музыку в плеере с поддержкой MPRIS.",
        keys: [
            ("Super + M", "Показать плеер и спектр"),
            ("Super + D", "Настроить звук и яркость"),
            ("Super + L", "Заблокировать экран"),
        ],
    },
    Step {
        title: "Выбери свои обои",
        hint: "В галерее нажми «+ Добавить» и выбери картинку.",
        keys: [
            ("Super + Shift + W", "Открыть галерею"),
            ("Enter", "Применить выбранный фон"),
            ("Super + Shift + T", "Сменить тему и её фон"),
        ],
    },
];
pub(super) fn draw(c: &mut Canvas, i: usize) {
    let s = &STEPS[i];
    for j in 0..STEPS.len() {
        c.rect(
            30 + 36 * j as i32,
            26,
            29,
            4,
            2,
            if j <= i { c.accent } else { LINE },
        );
    }
    c.button(Hit(473, 12, 120, 33, Close), "Пропустить", false);
    c.label(30, 71, 560, s.title, 26, true, TEXT);
    c.label(30, 105, 566, s.hint, 15, false, MUTED);
    for (n, (key, label)) in s.keys.iter().enumerate() {
        let y = 151 + n as i32 * 44;
        c.rect(30, y - 16, 181, 33, 10, TILE);
        c.center(120, y, key, 14, c.accent);
        c.label(233, y, 355, label, 16, false, TEXT);
    }
    c.rect(30, 270, 560, 1, 0, LINE);
    if i > 0 {
        c.button(Hit(30, 288, 104, 40, Lesson(i - 1)), "Назад", false);
    }
    c.label(157, 308, 224, "Esc  ·  Закрыть", 14, false, MUTED);
    c.button(
        Hit(390, 288, 200, 40, Lesson(i + 1)),
        if i + 1 == STEPS.len() {
            "Открыть галерею"
        } else {
            "Дальше"
        },
        true,
    );
}
