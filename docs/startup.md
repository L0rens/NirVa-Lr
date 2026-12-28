# Загрузка, вход и блокировка на Arch

Проверка из терминала без изменения системы

```sh
readlink -f /etc/systemd/system/display-manager.service
bootctl status --no-pager
grep '^HOOKS=' /etc/mkinitcpio.conf
pacman -Q plymouth sddm mkinitcpio dracut
```

Если консоль просит ввести логин до запуска графики, это может быть вход через TTY. Plymouth его не заменяет. Команды установки ниже выполняй из корня репозитория только для соответствующих компонентов.

## Plymouth

[Кадр заставки](screens/boot.png) собран из слоёв темы. Заставка появляется после запуска ядра. Меню загрузчика и логотип UEFI остаются прежними. Esc переключает графику и сообщения Plymouth.

Для обычной установки Arch с mkinitcpio сохрани резервные копии конфигурации и рабочую загрузочную запись с отдельным проверенным initramfs. Если используется шифрование, UKI, Secure Boot, другой генератор initramfs или нестандартная схема загрузки, сначала проверь порядок хуков и способ восстановления для этой системы. Запрос пароля диска в теме не проверялся на оборудовании.

```sh
sudo pacman -S --needed plymouth
plymouth-set-default-theme
sudo install -Dm644 -t /usr/share/plymouth/themes/nivra plymouth/*
sudo plymouth-set-default-theme nivra
```

Запомни прежнюю тему. В /etc/mkinitcpio.conf добавь plymouth в HOOKS после udev или systemd и до encrypt или sd-encrypt, сохрани остальные хуки. Проверь доступность раннего KMS. Выполни `sudo mkinitcpio -P` и проверь отсутствие ошибок до перезагрузки.

Добавь `quiet splash` к существующим параметрам ядра. Для обычного systemd-boot с записью Type 1 это строка options в активной записи loader/entries. Для GRUB измени GRUB_CMDLINE_LINUX_DEFAULT в /etc/default/grub и выполни `sudo grub-mkconfig -o /boot/grub/grub.cfg`, если это путь активной конфигурации. Не удаляй параметры корня и шифрования. Для отката верни параметры ядра и HOOKS, прежнюю тему и пересобери initramfs и конфигурацию загрузчика.

## SDDM с Qt 6

Только для уже установленного SDDM. Проверяй тему в обычном пользовательском сеансе. Для Sumi замени Yume.png на Sumi.png в установленном theme.conf. Для раннего входа используются общедоступные иллюстрации проекта.

```sh
sudo install -Dm644 -t /usr/share/sddm/themes/nivra sddm/* assets/Yume.png assets/Sumi.png
sddm-greeter-qt6 --test-mode --theme /usr/share/sddm/themes/nivra
```

Если бинарник называется sddm-greeter, используй это имя. Проверь видимость поля пароля и выбор сеанса Hyprland. Только после проверки создай новый файл /etc/sddm.conf.d/90-nivra.conf через sudoedit, предварительно убедившись, что файл свободен и нет переопределения в /etc/sddm.conf.

```ini
[Theme]
Current=nivra
```

Сохрани работу перед перезагрузкой. При проблеме перейди в TTY через Ctrl+Alt+F3, войди и переименуй созданный файл в 90-nivra.conf.disabled. Не перезапускай display-manager из рабочего сеанса.

## Hypridle и Hyprlock

Новый профиль запускает hypridle. Super + L блокирует сразу. При отсутствии активности через 600 секунд запрашивается блокировка, через 720 секунд гаснет монитор. При движении мышью монитор включается, пароль остаётся нужен. Приложения могут удерживать запрет простоя. Таймеры независимы, отключение дисплея само по себе не защищает сеанс.

Для старого профиля после обновления бинарника сохрани копии ~/.config/hypr/hyprlock.conf и hypridle.conf, перенеси настройки из profile/ и перезайди в сеанс. При нестандартном XDG_CONFIG_HOME исправь путь к nivra-lock.png и условие обновления в src/services/walls.rs. Проверь ручную блокировку перед тем, как полагаться на таймер. Экран блокировки использует встроенную иллюстрацию выбранной темы.
