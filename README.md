# NirVa-Lr

**Nivra** — оболочка для Hyprland на Rust. Три островка, рабочие столы I–X, HUD, галерея с подбором акцента, лаунчер, шторка и центр управления. Kitty запускается с Fish. Их конфиги остаются на месте.

## Сборка

Для Arch Linux с установленным Hyprland, PipeWire и WirePlumber нужны Rust stable, системные библиотеки и утилиты. Если Rust уже установлен через rustup, пропусти пакет `rust`.

```fish
sudo pacman -S --needed base-devel rust pkgconf libxkbcommon fontconfig ttf-dejavu kitty fish glib2 xdg-utils hyprlock hypridle hyprpolkitagent brightnessctl playerctl grim slurp wl-clipboard pavucontrol blueman libpulse
cargo install --locked --path . --root ~/.local
~/.local/bin/nivra doctor
~/.local/bin/nivra wallpaper add assets/Nocturne.png
```

Для кнопки сети нужен NetworkManager с nmtui. На другой системе используй пакетный менеджер своего дистрибутива.

## Замена HyDE

Сохрани работу и выйди из графической сессии. В TTY выполни от обычного пользователя:

```fish
~/.local/bin/nivra install
```

Установщик проверяет конфиг командой Hyprland, переносит весь каталог `~/.config/hypr` в `~/.config/hypr.before-nivra` и устанавливает чистый профиль. Учитывается XDG_CONFIG_HOME. При следующем входе выбери обычную сессию Hyprland. Пакеты и внешние службы HyDE остаются на диске. Прежние настройки мониторов и бинды останутся в резервной копии.

Откат из TTY:

```fish
~/.local/bin/nivra restore
```

Профиль Nivra при откате сохраняется рядом с восстановленным каталогом. Проверено в тестовом сеансе Sway. Запуск профиля на реальном Hyprland ещё требует проверки.
