# NirVa-Lr

**Nivra** — оболочка для Hyprland на Rust. Слева узкая панель с приложениями и рабочими столами, справа открывается управление, сверху — мини-плеер. Kitty и Fish сохраняют свои настройки.

## Первые шаги

При первом запуске откроется обучение. Повторить его можно через `nivra tour` или в поиске по командам через `>Обучение`. Стрелки переключают шаги, Enter ведёт дальше, Esc закрывает окно. В последнем шаге открой галерею и нажми **+ Добавить**.

| [Запуск приложений](docs/screens/tour.png) | [Окна](docs/screens/lesson2.png) | [Музыка](docs/screens/lesson3.png) | [Обои](docs/screens/lesson4.png) |
|---|---|---|---|
| ![Начало](docs/screens/tour.png) | ![Окна](docs/screens/lesson2.png) | ![Управление](docs/screens/lesson3.png) | ![Обои](docs/screens/lesson4.png) |

| Yume · тёмная тема | Sumi · светлая тема |
|---|---|
| [![Yume](docs/screens/yume.png)](docs/screens/yume.png) | [![Sumi](docs/screens/sumi.png)](docs/screens/sumi.png) |

**Super + Shift + T** или листок на панели переключает темы. Для каждой сохраняется свой фон. [Рабочий стол без меню](docs/screens/base.png).

[![Kitty с Fish в Nivra](docs/screens/live.png)](docs/screens/live.png)

## Скриншоты

Снимки сделаны в запущенной Nivra под Sway на виртуальном экране 1440 × 900. Клик по изображению открывает исходный PNG. В тестовом сеансе нет активного MPRIS-плеера и устройств звука и подсветки. Рабочие столы на вкладке показаны без подключения к IPC Hyprland.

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
sudo pacman -S --needed base-devel rust pkgconf libxkbcommon fontconfig ttf-dejavu kitty fish glib2 xdg-utils hyprlock hypridle hyprpolkitagent brightnessctl playerctl grim slurp wl-clipboard pavucontrol blueman libpulse
cargo install --locked --path . --root ~/.local
~/.local/bin/nivra doctor
~/.local/bin/nivra theme yume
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
| Super + Space | Шторка с четырьмя вкладками. Внутри работают Tab и стрелки |
| Super + D / M | Быстрые настройки / музыка |
| Super + A | Поиск приложений. Префикс `>` открывает команды, `=` включает калькулятор |
| Super + Tab | Поиск по заголовкам и классам окон Hyprland |
| Super + Shift + W | Галерея обоев |
| Super + Shift + T | Переключить Yume и Sumi |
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

Клик по часам открывает календарь. Правый клик по панели открывает шторку. Колесо над панелью меняет громкость. Escape закрывает меню.

## Обои и настройки

В галерее нажми **+ Добавить**, открой папку и выбери файл. Оригинал сохранится на месте. Стрелки перемещают выделение, Enter открывает папку или применяет фон. Backspace ведёт наверх, Page Up и Page Down листают страницы. Сброс возвращает фоновое изображение из конфига либо однотонную заливку.

```fish
~/.local/bin/nivra wallpaper add ~/Pictures/city.jpg ~/Pictures/night.webp
~/.local/bin/nivra wallpaper list
~/.local/bin/nivra wallpaper reset
```

Галерея хранится в `~/.local/share/nivra/wallpapers`. Учитывается XDG_DATA_HOME. Yume и Sumi используют фиксированные палитры. Встроенных обоев нет. Цвет рамок Hyprland и Hyprlock задаётся отдельно.

Команды `nivra theme yume` и `nivra theme sumi` включают боковую панель и отключают HUD. Чтобы вернуть настройки из `~/.config/hypr/nivra.toml`, выполни `nivra theme config`. В [профиле](profile/nivra.toml) доступны панели rail, split, line и dock.

## Обновление

В каталоге проекта выполни `git pull --ff-only`, затем `cargo install --locked --path . --root ~/.local --force` и перезайди в сеанс. Обновление бинарника оставляет пользовательские настройки на месте. Чтобы получить новые сочетания, перенеси блок клавиш из [profile](profile/) в соответствующий файл ~/.config/hypr/hyprland.lua или hyprland.conf с заменой старых конфликтующих сочетаний. Для редактора и пипетки нужны nano и hyprpicker. Повторно запускать установку профиля не нужно.

[Архитектура, обработка данных, ограничения и тесты](docs/architecture.md)

## Загрузка и вход

[Настройка Plymouth, SDDM и Hyprlock](docs/startup.md). Системные темы подключаются отдельно. Снимки входа получены из QML в Qt 6 с тестовыми данными, без авторизации.

| Заставка · кадр анимации | Вход · Yume | Вход · Sumi |
|---|---|---|
| ![Рассвет](docs/screens/boot.png) | ![Yume](docs/screens/login-Yume.png) | ![Sumi](docs/screens/login-Sumi.png) |
