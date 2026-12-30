pub fn tr(language: u8, s: &str) -> &str {
    if language == 0 {
        return s;
    }
    let variants = match s {
        "Готово" => ["Готово", "Done", "Kész"],
        "Добро пожаловать в Nivra" => {
            ["Вітаємо в Nivra", "Welcome to Nivra", "Üdv a Nivrában!"]
        }
        "Освой управление окнами и выбери оформление." => [
            "Дізнайся, як керувати вікнами, і вибери оформлення.",
            "Learn the window controls and choose your look.",
            "Ismerd meg az ablakkezelést, és válassz témát.",
        ],
        "Вернуться сюда можно командой nivra tour." => [
            "Щоб повернутися сюди, виконай nivra tour.",
            "Run nivra tour to come back here.",
            "A nivra tour paranccsal bármikor visszatérhetsz.",
        ],
        "Начать" => ["Почати", "Get started", "Kezdés"],
        "Горячие клавиши" => [
            "Клавіатурні скорочення",
            "Keyboard shortcuts",
            "Gyorsbillentyűk",
        ],
        "Открыть терминал" => {
            ["Відкрити термінал", "Open terminal", "Terminál megnyitása"]
        }
        "Перейти на другой стол" => [
            "Перейти на інший стіл",
            "Switch workspace",
            "Munkaterület váltása",
        ],
        "Открепить окно или вернуть в сетку" => [
            "Відкріпити вікно або повернути в сітку",
            "Toggle floating mode",
            "Lebegő mód váltása",
        ],
        "Разделить Kitty вправо или вниз" => [
            "Розділити Kitty праворуч або вниз",
            "Split Kitty right or down",
            "Kitty felosztása jobbra vagy lefelé",
        ],
        "Все сочетания клавиш  →" => [
            "Усі скорочення  →",
            "All shortcuts  →",
            "Összes gyorsbillentyű  →",
        ],
        "←  Назад" => ["←  Назад", "←  Back", "←  Vissza"],
        "Далее  →" => ["Далі  →", "Next  →", "Tovább  →"],
        "К обзору" => ["До огляду", "Overview", "Áttekintés"],
        "Оформление" => ["Оформлення", "Appearance", "Megjelenés"],
        "Обои" => ["Шпалери", "Wallpaper", "Háttérkép"],
        "Фон выбран" => ["Фон вибрано", "Wallpaper selected", "Háttér kiválasztva"],
        "Выбери изображение" => {
            ["Вибери зображення", "Choose an image", "Válassz képet"]
        }
        "+ Добавить" => ["+ Додати", "+ Add", "+ Hozzáadás"],
        "Коллекция" => ["Колекція", "Collection", "Gyűjtemény"],
        "Вверх" => ["Вгору", "Up", "Fel"],
        "Добавь обои из своей папки" => [
            "Додай шпалери зі своєї теки",
            "Add a wallpaper from your files",
            "Adj hozzá saját háttérképet",
        ],
        "В этой папке нет изображений" => [
            "У цій теці немає зображень",
            "No images in this folder",
            "Nincs kép ebben a mappában",
        ],
        "Акцент" => ["Акцент", "Accent colour", "Kiemelőszín"],
        "Панель" => ["Панель", "Panel", "Panel"],
        "Справа" => ["Праворуч", "Right", "Jobbra"],
        "Слева" => ["Ліворуч", "Left", "Balra"],
        "NIVRA · ПЕРВЫЙ ЗАПУСК" => [
            "NIVRA · ПЕРШИЙ ЗАПУСК",
            "NIVRA · FIRST RUN",
            "NIVRA · ELSŐ INDÍTÁS",
        ],
        "Ты на месте." => ["Ти на місці.", "You’re here.", "Megérkeztél."],
        "Теперь сделай это пространство своим." => [
            "Тепер зроби цей простір своїм.",
            "Now make this space your own.",
            "Most tedd a sajátoddá ezt a teret.",
        ],
        "Рабочий стол, рождённый из любопытства и созданный для тех," => {
            [
                "Цей робочий стіл народився з цікавості. Він для тих,",
                "A desktop born of curiosity, made for people",
                "Ez az asztal kíváncsiságból született azoknak,",
            ]
        }
        "кто предпочитает идти своим путём." => [
            "хто обирає власний шлях.",
            "who prefer to go their own way.",
            "akik a saját útjukat járják.",
        ],
        "Создано emptyroom" => [
            "Автор — emptyroom",
            "Created by emptyroom",
            "Készítette emptyroom",
        ],
        "С гордостью — с украинскими корнями" => [
            "З гордістю за українське коріння",
            "Proud of our Ukrainian roots",
            "Büszkén vállaljuk ukrán gyökereinket",
        ],
        "Войти в Nivra →" => ["Увійти в Nivra →", "Enter Nivra →", "Belépés a Nivrába →"],
        "Спасибо, что ты здесь." => [
            "Дякуємо, що ти тут.",
            "Thanks for being here.",
            "Köszönjük, hogy itt vagy.",
        ],
        "Приложения" => ["Програми", "Applications", "Alkalmazások"],
        "Игровой режим" => ["Ігровий режим", "Game mode", "Játék mód"],
        "Выделить и скопировать область" => [
            "Виділити й скопіювати область",
            "Select and copy an area",
            "Terület kijelölése és másolása",
        ],
        "Найти приложение" => {
            ["Знайти програму", "Find an app", "Alkalmazás keresése"]
        }
        "Открыть Kitty с Fish" => [
            "Відкрити Kitty з Fish",
            "Open Kitty with Fish",
            "Kitty indítása Fish héjjal",
        ],
        "Выдвинуть или убрать терминал" => [
            "Показати або сховати термінал",
            "Toggle drop-down terminal",
            "Lenyíló terminál váltása",
        ],
        "Открыть браузер" => {
            ["Відкрити браузер", "Open browser", "Böngésző megnyitása"]
        }
        "Открыть nano в Kitty" => [
            "Відкрити nano в Kitty",
            "Open nano in Kitty",
            "Nano indítása Kittyben",
        ],
        "Открыть домашнюю папку" => [
            "Відкрити домашню теку",
            "Open home folder",
            "Saját mappa megnyitása",
        ],
        "Посчитать выражение" => [
            "Обчислити вираз",
            "Calculate expression",
            "Kifejezés kiszámítása",
        ],
        "Открыть этот справочник" => [
            "Відкрити цей довідник",
            "Open this guide",
            "Súgó megnyitása",
        ],
        "Сменить раскладку US / RU" => [
            "Змінити розкладку US / RU",
            "Switch US / RU layout",
            "US / RU kiosztás váltása",
        ],
        "Окна" => ["Вікна", "Windows", "Ablakok"],
        "Найти окно по названию" => [
            "Знайти вікно за назвою",
            "Find window by title",
            "Ablak keresése cím alapján",
        ],
        "Следующее окно" => ["Наступне вікно", "Next window", "Következő ablak"],
        "Предыдущее окно" => ["Попереднє вікно", "Previous window", "Előző ablak"],
        "Закрыть окно" => ["Закрити вікно", "Close window", "Ablak bezárása"],
        "Переключить плавающий режим" => [
            "Перемкнути рухомий режим",
            "Toggle floating mode",
            "Lebegő mód váltása",
        ],
        "Закрепить плавающее окно" => [
            "Закріпити рухоме вікно",
            "Pin floating window",
            "Lebegő ablak rögzítése",
        ],
        "Развернуть на весь экран" => [
            "На весь екран",
            "Toggle fullscreen",
            "Teljes képernyő váltása",
        ],
        "Сменить направление разделения" => [
            "Змінити напрям поділу",
            "Change split direction",
            "Felosztás irányának váltása",
        ],
        "Включить псевдотайлинг" => [
            "Увімкнути псевдомозаїку",
            "Toggle pseudotiling",
            "Álcsempézés váltása",
        ],
        "Super + стрелки" => ["Super + стрілки", "Super + arrows", "Super + nyilak"],
        "Переместить фокус" => {
            ["Перемістити фокус", "Move focus", "Fókusz mozgatása"]
        }
        "Super + Shift + стрелки" => [
            "Super + Shift + стрілки",
            "Super + Shift + arrows",
            "Super + Shift + nyilak",
        ],
        "Изменить размер окна" => [
            "Змінити розмір вікна",
            "Resize window",
            "Ablak átméretezése",
        ],
        "Super + Ctrl + Shift + стрелки" => [
            "Super + Ctrl + Shift + стрілки",
            "Super + Ctrl + Shift + arrows",
            "Super + Ctrl + Shift + nyilak",
        ],
        "Переместить окно" => {
            ["Перемістити вікно", "Move window", "Ablak mozgatása"]
        }
        "Свободные окна" => ["Рухомі вікна", "Floating windows", "Lebegő ablakok"],
        "Открепить или вернуть в сетку" => [
            "Відкріпити або повернути в сітку",
            "Float or tile window",
            "Lebegő vagy csempézett mód",
        ],
        "Ctrl + ЛКМ" => ["Ctrl + ЛКМ", "Ctrl + left click", "Ctrl + bal kattintás"],
        "Перетащить окно" => ["Перетягнути вікно", "Drag window", "Ablak húzása"],
        "Ctrl + ПКМ" => ["Ctrl + ПКМ", "Ctrl + right click", "Ctrl + jobb kattintás"],
        "Передать Ctrl + W приложению" => [
            "Передати Ctrl + W програмі",
            "Send Ctrl + W to the app",
            "Ctrl + W küldése az alkalmazásnak",
        ],
        "Рабочие столы" => ["Робочі столи", "Workspaces", "Munkaterületek"],
        "Перейти на стол I–X (0 — десятый)" => [
            "Перейти на стіл I–X (0 — десятий)",
            "Switch to workspace I–X (0 is X)",
            "Váltás az I–X. munkaterületre (0 = X)",
        ],
        "Перенести окно на стол I–X" => [
            "Перенести вікно на стіл I–X",
            "Move window to workspace I–X",
            "Ablak áthelyezése az I–X. területre",
        ],
        "Предыдущий занятый стол" => [
            "Попередній зайнятий стіл",
            "Previous occupied workspace",
            "Előző foglalt munkaterület",
        ],
        "Следующий занятый стол" => [
            "Наступний зайнятий стіл",
            "Next occupied workspace",
            "Következő foglalt munkaterület",
        ],
        "Первый пустой стол" => [
            "Перший вільний стіл",
            "First empty workspace",
            "Első üres munkaterület",
        ],
        "Super + колесо вверх" => [
            "Super + колесо вгору",
            "Super + scroll up",
            "Super + görgetés fel",
        ],
        "Super + колесо вниз" => [
            "Super + колесо вниз",
            "Super + scroll down",
            "Super + görgetés le",
        ],
        "Показать скрытое пространство" => [
            "Показати прихований простір",
            "Show hidden workspace",
            "Rejtett munkaterület megjelenítése",
        ],
        "Отправить туда активное окно" => [
            "Перенести туди активне вікно",
            "Send active window there",
            "Aktív ablak áthelyezése oda",
        ],
        "Super + ЛКМ" => ["Super + ЛКМ", "Super + left click", "Super + bal kattintás"],
        "Тянуть окно мышью" => [
            "Тягнути вікно мишею",
            "Drag with mouse",
            "Ablak húzása egérrel",
        ],
        "Super + ПКМ" => [
            "Super + ПКМ",
            "Super + right click",
            "Super + jobb kattintás",
        ],
        "Изменить размер мышью" => [
            "Змінити розмір мишею",
            "Resize with mouse",
            "Átméretezés egérrel",
        ],
        "Открыть обзор" => ["Відкрити огляд", "Open overview", "Áttekintés megnyitása"],
        "Все настройки" => ["Усі налаштування", "All settings", "Összes beállítás"],
        "Развернуть в рабочей области" => [
            "Розгорнути в робочій області",
            "Maximise in workspace",
            "Ablak maximalizálása",
        ],
        "Быстрые настройки" => {
            ["Швидкі налаштування", "Quick settings", "Gyorsbeállítások"]
        }
        "Показать плеер" => [
            "Показати програвач",
            "Show player",
            "Lejátszó megjelenítése",
        ],
        "История уведомлений" => [
            "Історія сповіщень",
            "Notification history",
            "Értesítési előzmények",
        ],
        "Календарь" => ["Календар", "Calendar", "Naptár"],
        "Галерея обоев" => ["Галерея шпалер", "Wallpaper gallery", "Háttérképek"],
        "Следующая тема" => ["Наступна тема", "Next theme", "Következő téma"],
        "Показать или скрыть виджеты" => [
            "Показати або сховати віджети",
            "Toggle widgets",
            "Widgetek megjelenítése vagy elrejtése",
        ],
        "Запустить или отменить таймер" => [
            "Запустити або скасувати таймер",
            "Start or cancel timer",
            "Időzítő indítása vagy leállítása",
        ],
        "Графики нагрузки" => [
            "Графіки навантаження",
            "Resource graphs",
            "Terhelési grafikonok",
        ],
        "Звук и экран" => ["Звук і екран", "Audio and display", "Hang és kijelző"],
        "Включить или выключить звук" => [
            "Увімкнути або вимкнути звук",
            "Toggle mute",
            "Némítás váltása",
        ],
        "Убавить громкость" => {
            ["Зменшити гучність", "Volume down", "Hangerő csökkentése"]
        }
        "Прибавить громкость" => {
            ["Збільшити гучність", "Volume up", "Hangerő növelése"]
        }
        "Переключить звук" => ["Перемкнути звук", "Toggle mute", "Némítás váltása"],
        "Переключить микрофон" => [
            "Перемкнути мікрофон",
            "Toggle microphone",
            "Mikrofon váltása",
        ],
        "Пауза или воспроизведение" => [
            "Пауза або відтворення",
            "Play or pause",
            "Lejátszás vagy szünet",
        ],
        "Предыдущий трек" => ["Попередня композиція", "Previous track", "Előző szám"],
        "Следующий трек" => ["Наступна композиція", "Next track", "Következő szám"],
        "Уменьшить яркость" => [
            "Зменшити яскравість",
            "Brightness down",
            "Fényerő csökkentése",
        ],
        "Увеличить яркость" => {
            ["Збільшити яскравість", "Brightness up", "Fényerő növelése"]
        }
        "Сеанс и снимки" => [
            "Сеанс і знімки",
            "Session and screenshots",
            "Munkamenet és képernyőképek",
        ],
        "Заблокировать экран" => {
            ["Заблокувати екран", "Lock screen", "Képernyő zárolása"]
        }
        "Меню питания" => ["Меню живлення", "Power menu", "Kikapcsolási menü"],
        "Перечитать настройки" => [
            "Перечитати налаштування",
            "Reload settings",
            "Beállítások újratöltése",
        ],
        "Запустить оболочку после сбоя" => [
            "Запустити оболонку після збою",
            "Restart shell after a crash",
            "Felület újraindítása hiba után",
        ],
        "Снимок всего экрана" => [
            "Знімок усього екрана",
            "Capture screen",
            "Teljes képernyő mentése",
        ],
        "Снимок области" => [
            "Знімок ділянки",
            "Capture region",
            "Kijelölt terület mentése",
        ],
        "Скопировать цвет с экрана" => [
            "Скопіювати колір з екрана",
            "Pick colour from screen",
            "Szín másolása a képernyőről",
        ],
        "Загрузка..." => ["Завантаження...", "Loading...", "Betöltés..."],
        _ => return s,
    };
    variants
        .get(usize::from(language - 1))
        .copied()
        .unwrap_or(s)
}
#[test]
fn shortcuts_have_translations() {
    for (title, rows) in super::shortcuts::GROUPS {
        for key in std::iter::once(title).chain(rows.iter().flat_map(|(a, b)| [a, b])) {
            if key.contains(|ch: char| ('А'..='я').contains(&ch)) {
                for lang in 1..=3 {
                    assert!(!tr(lang, key).is_empty());
                    if lang > 1 {
                        assert_ne!(tr(lang, key), *key);
                    }
                }
            }
        }
    }
}
