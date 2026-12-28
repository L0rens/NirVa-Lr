# NirVa-Lr

**Nivra** — оболочка для Hyprland на Rust. Слева узкая панель с приложениями и рабочими столами, справа открывается управление, сверху — мини-плеер. Kitty и Fish сохраняют свои настройки.

## Пробный запуск внутри HyDE

Открой терминал в текущем сеансе Wayland. Из каталога исходников можно запустить вложенный Hyprland без установки профиля и без изменения PATH.

```fish
cargo run --release --locked -- dev --2k
```

Нужны Rust с Cargo, компилятор и линковщик, pkgconf, libxkbcommon, fontconfig, шрифт DejaVu Sans, dbus-run-session и Hyprland. При первом запуске Cargo скачает и соберёт зависимости. Для версии 1920×1080 опусти размер, для 2560×1440 укажи `--2k`. Фактический размер окна зависит от размещения в основном композиторе. Если установлен Sway, есть запасной режим `cargo run --release --locked -- dev --sway --2k` для проверки самой оболочки без IPC Hyprland.

[![Тестовый сеанс внутри Sway](docs/screens/dev.png)](docs/screens/dev.png)

Сфокусируй окно. F2 открывает настройки, F3 открывает рабочие столы, F4 — настройки панели, F5 закрывает тестовый композитор, F6 запускает Kitty с Fish, F7 открывает обучение, F8 — поиск приложений, F9 — обзор. Основной HyDE может перехватывать сочетания с Super. Если Fastfetch или Kitty нужны для теста, они должны быть установлены в системе.

Тестовый профиль хранится в `$XDG_STATE_HOME/nivra/dev` (обычно `~/.local/state/nivra/dev`). Внутри него лежат `session.log` и `home/.config/hypr/nivra.toml`. TOML перечитывается при сохранении. Для обновления кода Rust выйди из тестового окна и повтори запуск. Свою коллекцию можно скопировать в `home/.local/share/nivra/wallpapers` внутри тестового профиля.

Вложенный сеанс использует отдельные HOME, XDG и сеансовую шину D-Bus. Оболочка не запускает hypridle, блокировку, питание, изменение громкости и яркости в dev. Это не песочница. Программы и команды в терминале сохраняют права твоего пользователя. Не запускай `nivra install` в основном сеансе для теста.

## Настройки

**F2** в тестовом окне, **Super + I** в новом профиле Hyprland или `nivra settings`. Выбери параметры, затем нажми Enter. Если есть задержки, попробуй «Эффекты» → «Убрать эффекты» → «Применить».

| Окна | Ввод |
|---|---|
| ![Окна](docs/screens/set-windows.png) | ![Ввод](docs/screens/set-input.png) |
| Эффекты | Сеанс |
| ![Эффекты](docs/screens/set-effects.png) | ![Сеанс](docs/screens/set-session.png) |

[Параметры, отличия от других сборок и ограничения Sway](docs/desktop.md)

## Панель и экраны

Открой **F4** в тестовом окне или нажми правой кнопкой на листок в панели. Также работает `nivra panel`. Стрелки ← → меняют ширину (34–58 px), ↑ ↓ меняют отступ (0–32 px). Можно перенести панель вправо, заменить номера точками и скрыть часы. Изменения применяются сразу и сохраняются в `$XDG_DATA_HOME/nivra/rail.json`. У тестового сеанса свой файл.

![Настройки панели](docs/screens/panel.png)

В тестовом окне нажми **F3**, затем цифру **1–9** или **0** для десятого стола. Также работают Ctrl + Alt + цифра, клик и колесо над номерами. В обычной сессии используй Super + цифра или `nivra workspaces`. Номер открытого стола подписан именем выхода.

Для физических мониторов в основной сессии кнопка «Мониторы» запускает [wdisplays](https://archlinux.org/packages/extra/x86_64/wdisplays/) (`sudo pacman -S --needed wdisplays`). Программа требует поддержки wlr-output-management композитором. Настройки выходов после перезапуска зависят от конфига композитора. Вложенный сеанс видит только виртуальный экран.

## Первые шаги

Выбери тему мышью или клавишами 1–5. «Начать» закрывает выбор, «Знакомство» открывает подсказки. Внизу справочника можно нажать на точку, чтобы перейти к разделу. Стрелки переключают страницы, Enter ведёт дальше, Esc закрывает окно. Повторный запуск — `nivra tour`, справочник — **Super + /**.

В публичном репозитории личных обоев нет. Для теста положи папку `Nivra-Walls` рядом с `Cargo.toml`. При старте из этого каталога `dev` копирует Sumire.jpg, Momiji.jpg, Sakura.jpg, Momo.jpg и Asa.jpg в свой профиль. Недостающие файлы ищет в основной библиотеке Nivra. Существующие файлы сохраняются. Без изображения виден цвет темы.

Меню открываются с плавным сдвигом за 150 мс в режиме «Быстро» или за 250 мс в режиме «Плавно». Переходы между вкладками шторки и страницами справочника работают и под Sway. Анимациями окон и рабочих столов управляет Hyprland.

| [Оформление](docs/screens/tour.png) | [Знакомство](docs/screens/lesson2.png) | [Приложения](docs/screens/lesson3.png) | [Окна](docs/screens/lesson4.png) |
|---|---|---|---|
| ![Темы](docs/screens/tour.png) | ![Знакомство](docs/screens/lesson2.png) | ![Запуск](docs/screens/lesson3.png) | ![Окна](docs/screens/lesson4.png) |

[Столы](docs/screens/lesson5.png) · [Панель](docs/screens/lesson6.png) · [Звук и экран](docs/screens/lesson7.png) · [Сеанс и снимки](docs/screens/lesson8.png)

## Темы и Fastfetch

![Палитры и эмблемы](docs/screens/marks.png)

**Japanese Minimal** · Установи пакет `fastfetch`, запусти Nivra и набери `fastfetch` в Kitty. Эмблема занимает 32 × 16 ячеек. Для вывода рядом с ней оставь от 80 столбцов и 20 строк. Имя пользователя и хост выводятся в заголовке. Тонкие линии отделяют систему, окружение и железо. Storage показывает раздел `/`. При установленной переменной `NO_COLOR` Fastfetch может вывести ASCII. На снимке использованы демонстрационные данные.

![Fastfetch в Kitty](docs/screens/fastfetch.png)

Nivra создаёт стандартный `~/.config/fastfetch/config.jsonc`, если он отсутствует. При смене темы обновляется только профиль с первой строкой `// Nivra managed Fastfetch profile`. Удали эту строку для самостоятельной настройки. Существующий пользовательский профиль имеет приоритет. Fish не меняется. Логотип выводится по протоколу kitty-direct. [Прозрачные PNG и SVG](assets/marks/).

**Super + Shift + T** или листок на панели переключает темы. Для каждой сохраняется свой фон. [Рабочий стол без меню](docs/screens/base.png).

[![Kitty с Fish в Nivra](docs/screens/live.png)](docs/screens/live.png)

## Скриншоты

[![Музыка и круговой спектр](docs/screens/ring.png)](docs/screens/ring.png)

Для этого снимка запущенная оболочка получила тестовые метаданные трека и синтетический шум. На остальных снимках ниже плеер отключён.


Снимки сделаны в запущенной Nivra под Sway на виртуальном экране 1440 × 900. Клик по изображению открывает исходный PNG. В тестовом сеансе нет активного MPRIS-плеера и устройств звука и подсветки. Номера активных столов в этом сеансе приходят от Sway.

| Обзор · Super + Space | Управление · Super + D |
|---|---|
| [![Шторка с четырьмя вкладками](docs/screens/dashboard.png)](docs/screens/dashboard.png) | [![Центр управления](docs/screens/control.png)](docs/screens/control.png) |
| **Музыка · Super + M** | **Система · графики за минуту** |
| [![Медиаплеер в ожидании трека](docs/screens/media.png)](docs/screens/media.png) | [![Живые системные счётчики](docs/screens/performance.png)](docs/screens/performance.png) |
| **Лаунчер · Super + A** | **Обои · Super + Shift + W** |
| [![Поиск приложений](docs/screens/menu.png)](docs/screens/menu.png) | [![Галерея обоев](docs/screens/gallery.png)](docs/screens/gallery.png) |
| **Столы I–X** | **Калькулятор в поиске** |
| [![Рабочие столы](docs/screens/workspaces.png)](docs/screens/workspaces.png) | [![Арифметика](docs/screens/calc.png)](docs/screens/calc.png) |

[Календарь](docs/screens/calendar.png) · [Уведомления](docs/screens/notice.png) · [История](docs/screens/history.png) · [Меню питания](docs/screens/power.png) · [Все снимки](docs/screens/)


## Сборка

Склонируй проект либо выполни `git pull --ff-only` в уже существующей копии.

```fish
git clone https://github.com/L0rens/NirVa-Lr.git
cd NirVa-Lr
```

Для Arch Linux с установленным Hyprland, PipeWire и WirePlumber нужны Rust stable, системные библиотеки и утилиты. Если Rust уже установлен через rustup, пропусти пакет `rust`.

```fish
sudo pacman -S --needed base-devel rust pkgconf libxkbcommon fontconfig ttf-dejavu kitty fish fastfetch glib2 xdg-utils hyprlock hypridle hyprpolkitagent brightnessctl playerctl grim slurp wl-clipboard pavucontrol blueman libpulse
cargo install --locked --path . --root ~/.local
~/.local/bin/nivra doctor
~/.local/bin/nivra theme sumire
```

Для кнопки сети нужен NetworkManager с nmtui. На другой системе используй пакетный менеджер своего дистрибутива.

Команда `nivra doctor` показывает найденные программы. Знак `[-]` около необязательной программы означает, что соответствующая функция недоступна. Для спектра нужен `parec` и сервер PulseAudio или PipeWire-Pulse. Для аудиовыхода используется `wpctl`.

## Замена HyDE

Сохрани работу и выйди из графической сессии. В TTY выполни от обычного пользователя.

```fish
~/.local/bin/nivra install
```

Установщик проверяет конфиг командой Hyprland, переносит весь каталог `~/.config/hypr` в `~/.config/hypr.before-nivra` и устанавливает чистый профиль. Учитывается XDG_CONFIG_HOME. При следующем входе выбери обычную сессию Hyprland. Пакеты и внешние службы HyDE остаются на диске. Прежние настройки мониторов и бинды останутся в резервной копии.

Если вход не удался, перейди в TTY и восстанови предыдущий профиль.

```fish
~/.local/bin/nivra restore
```

Профиль Nivra при откате сохраняется рядом с восстановленным каталогом. Проверено в тестовом сеансе Sway. Запуск профиля на реальном Hyprland ещё требует проверки.

## Горячие клавиши

Основные комбинации взяты из [таблицы HyDE](https://github.com/HyDE-Project/HyDE/blob/master/KEYBINDINGS.md). Это частичная совместимость. Программы HyDE, история буфера обмена и переключатель тем HyDE не устанавливаются. [Подсказка](docs/screens/keys.png) открывается по Super + / или командой `nivra keys`.

В обзоре слева календарь с перелистыванием месяцев. Справа находятся обои, звук и сеть, режим «Не беспокоить» и питание. Ползунки можно перемещать мышью при доступном устройстве. Иконки взяты из [Nerd Fonts](https://github.com/ryanoasis/nerd-fonts) и встроены в бинарник как подмножество Symbols Nerd Font ([лицензия](assets/NerdFonts-LICENSE.md)).

| Клавиши | Действие |
|---|---|
| Super + T или Super + Enter | Kitty с Fish |
| Super + Alt + T | Выезжающий Kitty в специальном рабочем пространстве |
| Super + I | Настройки рабочего стола |
| Super + Alt + F | Развернуть в рабочей области |
| Super + Alt + P | Закрепить плавающее окно |
| Super + Space | Шторка с четырьмя вкладками. Внутри работают Tab и стрелки |
| Super + D / M | Быстрые настройки / музыка |
| Super + A | Поиск приложений. Префикс `>` открывает команды, `=` включает калькулятор |
| Super + Tab | Поиск по заголовкам и классам окон Hyprland |
| Super + Shift + W | Галерея обоев |
| Super + Shift + T | Перейти к следующей теме |
| Super + H / Super + Ctrl + P | Видимость HUD / запуск или отмена таймера фокуса |
| Super + Shift + C / Super + N | Календарь / журнал уведомлений |
| Super + E | Домашняя папка |
| Super + 1…0 | Рабочие столы I–X. С Shift переносит активное окно |
| Super + стрелки | Перемещение фокуса |
| Super + мышь | Левой кнопкой двигать окно, правой менять размер |
| Super + Q / W / F | Закрыть окно / плавающий режим / полный экран |
| Super + L / Esc | Блокировка / меню питания |
| Print / Super + P | Полный снимок / область. Сохранение в ~/Pictures/Screenshots и копирование через wl-copy |
| Super + Shift + R | Перечитать nivra.toml и список приложений |
| Super + Ctrl + R | Запустить оболочку, если она завершилась |
| Super + Shift + K | Калькулятор |
| Super + B / C | Браузер / Kitty с nano |
| Super + Shift + P | Выбор цвета через hyprpicker |
| Alt + Tab / Alt + Shift + Tab | Следующее / предыдущее окно |
| Super + J / Alt + P | Сменить направление разделения / псевдотайлинг |
| Super + Shift + стрелки | Изменить размер окна |
| Super + Ctrl + Shift + стрелки | Переместить окно |
| Super + Ctrl + ← или → | Соседний рабочий стол |
| Super + S / Super + Shift + S | Показать скрытое пространство / отправить в него окно |
| Ctrl + Shift + Esc | Системные графики |
| Ctrl + Alt + Delete | Меню сеанса |
| Alt + Shift | Переключение US/RU |

На рабочем столе вверху есть три области. Нота открывает мини-плеер, дата или название трека открывает обзор, часы открывают календарь. Виджет остаётся под окнами. В меню «Музыка» можно перематывать трек по шкале. Спектр показывает звук системного выхода и работает только при открытом плеере или вкладке «Музыка».

В новые профили встроен [Manrope](assets/Manrope-OFL.txt). Для старого профиля укажи `font = "Manrope"` в `~/.config/hypr/nivra.toml` и выполни `nivra reload`.

Правый клик по панели открывает шторку. Колесо над номерами столов переключает столы, над остальной панелью меняет громкость. Escape закрывает меню.

## Обои и настройки

В галерее нажми **+ Добавить**, открой папку и выбери файл. Оригинал сохранится на месте. Стрелки перемещают выделение, Enter открывает папку или применяет фон. Backspace ведёт наверх, Page Up и Page Down листают страницы. Сброс возвращает фон темы, затем пробует фон из конфига и в конце однотонную заливку.

```fish
~/.local/bin/nivra wallpaper add ~/Pictures/city.jpg ~/Pictures/night.webp
~/.local/bin/nivra wallpaper list
~/.local/bin/nivra wallpaper reset
```

Галерея хранится в `~/.local/share/nivra/wallpapers`. Учитывается XDG_DATA_HOME. В галерее можно задать свой фон каждой из пяти тем. При отсутствии выбора используются файлы Sumire.jpg, Momiji.jpg, Sakura.jpg, Momo.jpg и Asa.jpg из галереи, если они есть. Встроенных обоев нет. Цвет рамок Hyprland и Hyprlock задаётся отдельно.

Команды `nivra theme sumire`, `nivra theme momiji`, `nivra theme sakura`, `nivra theme momo` и `nivra theme asa` включают боковую панель и отключают HUD. Чтобы вернуть настройки из `~/.config/hypr/nivra.toml`, выполни `nivra theme config`. В [профиле](profile/nivra.toml) доступны панели rail, split, line и dock.

## Обновление

В каталоге проекта выполни `git pull --ff-only`, затем `cargo install --locked --path . --root ~/.local --force` и перезайди в сеанс. Обновление бинарника оставляет пользовательские настройки на месте. Чтобы получить новые сочетания, перенеси блок клавиш из [profile](profile/) в соответствующий файл ~/.config/hypr/hyprland.lua или hyprland.conf с заменой старых конфликтующих сочетаний. Для редактора и пипетки нужны nano и hyprpicker. Повторно запускать установку профиля не нужно.

[Архитектура, обработка данных, ограничения и тесты](docs/architecture.md)

## Загрузка и вход

[Настройка Plymouth, SDDM и Hyprlock](docs/startup.md). Системные темы подключаются отдельно. Снимки входа получены из QML в Qt 6 с тестовыми данными, без авторизации.

| Заставка · кадр анимации | Вход · Yume | Вход · Sumi |
|---|---|---|
| ![Рассвет](docs/screens/boot.png) | ![Yume](docs/screens/login-Yume.png) | ![Sumi](docs/screens/login-Sumi.png) |
