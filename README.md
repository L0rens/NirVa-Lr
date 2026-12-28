# NirVa-Lr

**Nivra** — оболочка для Hyprland на Rust. Три островка, рабочие столы I–X, HUD, галерея с подбором акцента, лаунчер, шторка и центр управления. Kitty запускается с Fish. Их конфиги остаются на месте.

[![Рабочий стол Nivra с тремя островками, часами и телеметрией](docs/screens/base.png)](docs/screens/base.png)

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

[Календарь](docs/screens/calendar.png) · [Уведомления](docs/screens/notice.png) · [История](docs/screens/history.png) · [Меню питания](docs/screens/power.png) · [Все снимки](docs/screens/) · [Обои Dusk](assets/Dusk.png) · [Обои Nocturne](assets/Nocturne.png)

[Сравнить три раскладки панели](panels.png) на одном фоне. Это демонстрация с условными данными. По умолчанию выбрана B, три островка сверху.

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
~/.local/bin/nivra wallpaper add assets/Nocturne.png assets/Dusk.png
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

Слева кнопка запуска приложений и заголовок активного окна. Клик по заголовку открывает терминал. Справа видны доступные показатели и кнопка уведомлений. Правый клик по панели открывает шторку. Колесо над панелью меняет громкость. Escape закрывает меню.

## Обои и настройки

В галерее нажми **+ Добавить**, открой папку и выбери файл. Оригинал сохранится на месте. Стрелки перемещают выделение, Enter открывает папку или применяет фон. Backspace ведёт наверх, Page Up и Page Down листают страницы. Сброс возвращает фоновое изображение из конфига либо встроенный пейзаж.

```fish
~/.local/bin/nivra wallpaper add ~/Pictures/city.jpg ~/Pictures/night.webp
~/.local/bin/nivra wallpaper list
~/.local/bin/nivra wallpaper reset
```

Галерея хранится в `~/.local/share/nivra/wallpapers`. Учитывается XDG_DATA_HOME. Цвет интерфейса подбирается автоматически. Рамки окон Hyprland и Hyprlock задаются отдельно в профиле. Обои Dusk и Nocturne сгенерированы для проекта и подключаются командой из инструкции по сборке.

В [nivra.toml](profile/nivra.toml) можно изменить вид панели (`split`, `line` или `dock`), шрифт, количество рабочих столов на панели, HUD, длительность фокуса и программы. После установки редактируй `~/.config/hypr/nivra.toml`. Super + Shift + T меняет палитру процедурного пейзажа, когда нет выбранной картинки.

## Обновление

В каталоге проекта выполни `git pull --ff-only`, затем `cargo install --locked --path . --root ~/.local --force` и перезайди в сеанс. Обновление бинарника оставляет пользовательские настройки на месте. Чтобы получить новые сочетания, перенеси блок клавиш из [profile](profile/) в соответствующий файл ~/.config/hypr/hyprland.lua или hyprland.conf с заменой старых конфликтующих сочетаний. Для редактора и пипетки нужны nano и hyprpicker. Повторно запускать установку профиля не нужно.

[Архитектура, обработка данных, ограничения и тесты](docs/architecture.md)

### Переход на оформление Dusk

После обновления бинарника выполни из корня проекта `~/.local/bin/nivra wallpaper add assets/Dusk.png`. Для новой типографики установи `font = "DejaVu Sans"` в `~/.config/hypr/nivra.toml` и нажми Super + Shift + R. Для окон в профиле Hyprland использованы радиус 10 и цвет активной рамки `rgba(ffab90ff)`. Старые настройки не перезаписываются.
