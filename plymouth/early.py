"""Enable early Plymouth on the currently booted systemd-boot Type #1 entry."""
from pathlib import Path
import os, re, sys, tempfile

FLAGS = b" plymouth.use-simpledrm=1 plymouth.splash-delay=0"


QUIET = b" loglevel=4 systemd.show_status=error rd.systemd.show_status=error rd.udev.log_level=err udev.log_level=err"


def edit(data, undo=False, retire=False, quiet=None):
    lines = data.splitlines(keepends=True)
    options = [i for i, line in enumerate(lines) if re.match(rb"^options[ \t]+", line)]
    if len(options) != 1 or not any(line.split() == [b"linux", b"/vmlinuz-linux"] for line in lines):
        raise SystemExit("Ожидается обычная запись Arch Linux с одной строкой options")
    i = options[0]
    line = lines[i].rstrip(b"\r\n")
    ending = lines[i][len(line):]
    if quiet is not None:
        if b'"' in line or b"'" in line or b"\0" in data:
            raise SystemExit("Нестандартные options")
        if line.endswith(QUIET):
            if quiet:
                return data
            line = line[:-len(QUIET)]
        elif not quiet:
            raise SystemExit("Нет параметров тихой загрузки Nivra")
        else:
            keys = {arg.split(b"=")[0] for arg in QUIET.split()}
            if any(arg.split(b"=")[0] in keys for arg in line.split()):
                raise SystemExit("Есть свои настройки журнала. Изменений нет.")
            if b"quiet" not in line.split():
                raise SystemExit("Ожидается профиль Arch с quiet")
            line += QUIET
    elif retire:
        if b'"' in line or b"'" in line or b"\0" in data:
            raise SystemExit("Нестандартные options. Изменений нет.")
        for flag in [b"splash", *FLAGS.split()]:
            line = re.sub(rb"[ \t]+" + re.escape(flag) + rb"(?=[ \t]|$)", b"", line)
    elif line.endswith(FLAGS):
        if not undo:
            return data
        line = line[:-len(FLAGS)]
    elif undo:
        raise SystemExit("Параметры Nivra не найдены в конце options")
    else:
        if b"splash" not in line.split() or b"plymouth." in line or b"\0" in data:
            raise SystemExit("Проверь параметры Plymouth в options. Изменений нет.")
        line += FLAGS
    lines[i] = line + ending
    return b"".join(lines)


def main():
    if sys.argv[1:] not in (["--early"], ["--undo-early"], ["--retire"], ["--quiet"], ["--undo-quiet"]):
        raise SystemExit("Укажи --early или --undo-early")
    var = Path("/sys/firmware/efi/efivars/LoaderEntrySelected-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f")
    if not var.exists():
        raise SystemExit("Не удалось определить активную запись systemd-boot. Изменений нет.")
    name = var.read_bytes()[4:].decode("utf-16-le").rstrip("\0")
    if not re.fullmatch(r"[a-zA-Z0-9_+.-]+\.conf", name):
        raise SystemExit("Неизвестный формат загрузочной записи")
    entry = Path("/boot/loader/entries") / name
    if not entry.is_file() or entry.is_symlink():
        raise SystemExit(f"Нет обычного файла {entry}")
    old = entry.read_bytes()
    new = edit(old, sys.argv[1] == "--undo-early", sys.argv[1] == "--retire",
               {"--quiet": True, "--undo-quiet": False}.get(sys.argv[1]))
    if new == old:
        print("Изменения не нужны")
        return
    root = Path("/var/backups")
    root.mkdir(exist_ok=True)
    backup = Path(tempfile.mkdtemp(prefix="nivra-entry-", dir=root)) / name
    backup.write_bytes(old)
    print("Копия записи:", backup)
    with tempfile.NamedTemporaryFile(dir=entry.parent, delete=False) as out:
        tmp = Path(out.name)
        out.write(new)
        out.flush()
        os.fsync(out.fileno())
    try:
        if tmp.read_bytes() != new or entry.read_bytes() != old:
            raise SystemExit("Проверка записи не пройдена")
        os.replace(tmp, entry)
    finally:
        tmp.unlink(missing_ok=True)
    print("Обновлено:", entry)


if __name__ == "__main__":
    main()
