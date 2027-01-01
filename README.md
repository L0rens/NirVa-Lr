# Nivra

![Nivra — горы в сумерках и эмблема Fireside](docs/nivra.svg)

<p align="center">
  <a href="#пробный-запуск">Пробный запуск</a>　·　
  <a href="#установка">Установка</a>　·　
  <a href="docs/guide.md">Руководство</a>　·　
  <a href="browser/README.md">Nivra Browser</a>　·　
  <a href="docs/architecture.md">Архитектура</a>
</p>

**Nivra** — оболочка для Hyprland на Rust. Слева живут рабочие столы и приложения, сверху — мини-плеер. Нажми на часы, чтобы открыть календарь, переключить трек или посмотреть нагрузку на систему.

## Nivra Browser

[Готовая сборка для Linux x86_64](https://github.com/L0rens/NirVa-Lr/releases/tag/browser-v162.0.2-1) · [Инструкция и исходники](browser/README.md)

Чтобы установить или обновить браузер, закрой окна Nivra Browser и выполни одну команду. Установщик сам скачает архив с GitHub и проверит SHA-256.

```sh
cd ~/NirVa-Lr && git pull --ff-only && ./browser.sh --install
```

## Kitty и Fastfetch

[![Fireside · Fastfetch на Arch Linux с тремя дисками](docs/gallery/Fastfetch-Fireside.png)](docs/gallery/Fastfetch-Fireside.png)

В Kitty воспроизведён вывод Fastfetch с компьютера автора на Arch Linux и Hyprland.

## Шесть тем

Для галереи окна Kitty и рабочий стол Nivra сняты отдельно под Sway на Debian. Скругление углов, рамка и размытие фона добавлены при оформлении превью по образцу Hyprland. Нажми на снимок, чтобы открыть его в разрешении 1920×1080. [Другие экраны оболочки](docs/guide.md#скриншоты) собраны в руководстве.

| Fireside | Sumire |
| :-: | :-: |
| [![Fireside](docs/gallery/Fireside.jpg)](docs/gallery/Fireside.jpg) | [![Sumire](docs/gallery/Sumire.jpg)](docs/gallery/Sumire.jpg) |

| Momiji | Sakura |
| :-: | :-: |
| [![Momiji](docs/gallery/Momiji.jpg)](docs/gallery/Momiji.jpg) | [![Sakura](docs/gallery/Sakura.jpg)](docs/gallery/Sakura.jpg) |

| Momo | Asa |
| :-: | :-: |
| [![Momo](docs/gallery/Momo.jpg)](docs/gallery/Momo.jpg) | [![Asa](docs/gallery/Asa.jpg)](docs/gallery/Asa.jpg) |

Нажми на листок в панели, чтобы сменить палитру. Для зимней **Fireside** есть [отдельная настройка](docs/guide.md#fireside--новый-год). Оформление Steam, Telegram и других приложений подключается отдельно.

## Пробный запуск

Во время сеанса Wayland можно открыть Nivra в окне и сохранить текущий профиль Hyprland. Понадобятся [зависимости для сборки и запуска](docs/guide.md#пробный-запуск-внутри-hyde).

```sh
git clone https://github.com/L0rens/NirVa-Lr.git
cd NirVa-Lr
cargo run --release --locked -- dev
```

В тестовом окне нажми **F8** для поиска приложений. В установленном профиле работает **Super + A**. Введи `=` для расчётов или `>` для команд.

## Установка

На Arch Linux из каталога проекта запусти от обычного пользователя

```sh
./install.sh
```

Скрипт установит зависимости через pacman, соберёт Nivra в `~/.local/bin` и запустит диагностику. Для перехода на профиль Nivra [открой инструкцию по установке и откату](docs/guide.md#замена-hyde). Этот шаг заменяет каталог настроек Hyprland с сохранением резервной копии.

## Под рукой

- [Сочетания клавиш](docs/guide.md#горячие-клавиши) · [Окна и терминал](docs/guide.md#окна-и-терминал)
- [Экраны и панель](docs/guide.md#панель-и-экраны) · [Настройки окружения](docs/desktop.md)
- [Загрузка и экран входа](docs/startup.md) · [Обновление](docs/guide.md#обновление)
