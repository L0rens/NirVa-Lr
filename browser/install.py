"""Install a verified Linux package under XDG_DATA_HOME, without touching profiles."""
import argparse
import configparser
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

HERE = Path(__file__).resolve().parent
RELEASE = json.loads((HERE / "fork/version.json").read_text())
BASE = Path(os.environ.get("XDG_DATA_HOME") or Path.home()/".local/share")/"nivra/browser"
EXE = "nivra-browser"


def find_download():
    """Only choose the pinned file name. install() independently checks its SHA-256."""
    folders = [Path.home() / "Downloads"]
    if shutil.which("xdg-user-dir"):
        try:
            path = subprocess.check_output(
                ["xdg-user-dir", "DOWNLOAD"], text=True, timeout=3, stderr=subprocess.DEVNULL,
            ).strip()
            if Path(path).is_absolute():
                folders.insert(0, Path(path))
        except (OSError, subprocess.SubprocessError):
            pass
    name = RELEASE["package_name"]
    for folder in folders:
        candidate = folder / name
        if candidate.is_file():
            return candidate
    return None


def fetch_package(directory):
    """Fetch only the archive pinned by this checkout into a private work directory."""
    name = RELEASE["package_name"]
    tag = f"browser-bin-v{RELEASE['version']}-{RELEASE['edition']}"
    url = f"https://raw.githubusercontent.com/L0rens/NirVa-Lr/refs/tags/{tag}/{name}"
    output = directory / "download.tar.xz"
    print(f"Скачиваю {name} с GitHub…", flush=True)
    try:
        subprocess.run([
            "curl", "--disable", "--fail", "--location", "--show-error",
            "--progress-bar" if sys.stderr.isatty() else "--silent",
            "--proto", "=https", "--proto-redir", "=https", "--max-redirs", "5",
            "--connect-timeout", "20", "--retry", "2", "--speed-limit", "1024",
            "--speed-time", "60", "--max-filesize", str(RELEASE["package_bytes"]),
            "--output", str(output), url,
        ], check=True)
    except (FileNotFoundError, subprocess.CalledProcessError):
        # GitHub's raw file host can be unreachable while Git over HTTPS works.
        # Fetch the standalone binary tag without touching the user's checkout.
        print("Прямая загрузка недоступна. Скачиваю сборку через Git…", flush=True)
        repo = directory / "binary"
        try:
            subprocess.run([
                "git", "clone", "--no-checkout", "--depth=1", "--single-branch",
                "--branch", tag, "https://github.com/L0rens/NirVa-Lr.git", repo,
            ], check=True, env={**os.environ, "GIT_TERMINAL_PROMPT": "0"}, timeout=900)
            with output.open("wb") as stream:
                subprocess.run(["git", "-C", repo, "cat-file", "blob", f"HEAD:{name}"],
                               stdout=stream, check=True, timeout=120)
        except (FileNotFoundError, subprocess.SubprocessError) as exc:
            raise ValueError(f"Не удалось скачать сборку. Повтори команду или укажи архив после --install.\n{url}") from exc
    return output


def package_for_install(directory):
    archive = find_download()
    if archive:
        with archive.open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() == RELEASE["package_sha256"]:
                return archive
        print("Файл в загрузках не совпадает с выпуском. Сохраняю его без изменений.", flush=True)
    return fetch_package(directory)


def app_info(path):
    ini = configparser.ConfigParser(interpolation=None)
    with (path / "application.ini").open() as stream:
        ini.read_file(stream)
    app = ini["App"]
    if (app.get("Vendor"), app.get("Name"), app.get("CodeName"), app.get("RemotingName")) != (
        "Nivra", "Nivra", "Nivra Browser", EXE
    ) or "AppUpdate" in ini:
        raise ValueError("Ожидалась сборка Nivra Browser с ручными обновлениями")
    if not re.fullmatch(r"[0-9]+(?:\.[0-9]+)+", app["Version"]):
        raise ValueError("Некорректная версия браузера")
    if not re.fullmatch(r"[0-9]{14}", app["BuildID"]):
        raise ValueError("Не удалось определить номер сборки")
    return app


def check_profile(profile, version):
    if profile.is_symlink():
        raise ValueError("Папка профиля занята")
    if not profile.exists():
        return
    if (profile/".nivra").is_symlink() or (any(profile.iterdir()) and not (profile/".nivra").is_file()):
        raise ValueError("Папка профиля занята")
    lock = profile / ".parentlock"
    if lock.is_file():
        with lock.open("r+") as stream:
            try:
                fcntl.lockf(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as exc:
                raise ValueError("Полностью закрой Nivra Browser перед установкой") from exc
    compat = configparser.ConfigParser(interpolation=None)
    compat.read(profile/"compatibility.ini")
    last = compat.get("Compatibility", "LastVersion", fallback="").split("_")[0]
    if re.fullmatch(r"\d+(?:\.\d+)+", last):
        if tuple(map(int, last.split("."))) > tuple(map(int, version.split("."))):
            raise ValueError(f"Профиль открывался в более новой версии {last}. Установка отменена.")


def unpack(file, target):
    with tarfile.open(fileobj=file, mode="r|*") as archive:
        for member in archive:
            parts = Path(member.name).parts
            if (not parts or parts[0] != EXE or ".." in parts
                    or not (member.isfile() or member.isdir() or member.islnk() or member.issym())):
                raise ValueError(f"Неожиданный файл в архиве: {member.name}")
            archive.extract(member, target, filter="data")


def release_dir(releases, digest):
    target = releases / (RELEASE["version"] + "-" + digest[:16])
    if target.is_symlink():
        raise ValueError("Неожиданная ссылка в каталоге версии")
    return target


def install(archive=None, local_build=False, base=BASE):
    if local_build and not archive:
        raise ValueError("Для локальной сборки укажи путь к архиву")
    if (platform.system(), platform.machine()) != ("Linux", "x86_64"):
        raise ValueError("Требуется Linux x86_64")
    if not hasattr(tarfile, "data_filter"):
        raise ValueError("Обнови Python до 3.12 или новее")
    if base.is_symlink() or (base / "releases").is_symlink():
        raise ValueError("Неожиданная ссылка в каталоге установки")
    base.mkdir(parents=True, mode=0o700, exist_ok=True)
    with (base.parent/"browser.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        check_profile(base/"profile", RELEASE["version"])
        if (base/"built").exists() and not (base/"built").is_symlink():
            raise ValueError("Путь built уже занят. Файл сохранён.")
        releases = base/"releases"
        releases.mkdir(mode=0o700, exist_ok=True)
        target = release_dir(releases, RELEASE["package_sha256"])
        with tempfile.TemporaryDirectory(prefix=".install-", dir=releases) as work:
            temp = Path(work)
            # Reuse an installed release offline. Explicit files always go through verification.
            if archive is not None or not target.exists():
                source = archive if archive is not None else package_for_install(temp)
                with source.open("rb") as stream:
                    digest = hashlib.file_digest(stream, "sha256").hexdigest()
                    if not local_build and digest != RELEASE["package_sha256"]:
                        raise ValueError("SHA-256 архива не совпадает с версией в репозитории. Обнови репозиторий и проверь загрузку.")
                    target = release_dir(releases, digest)
                    if not target.exists():
                        stream.seek(0)
                        unpack(stream, temp)
            candidate = target if target.exists() else temp/EXE
            app = app_info(candidate)
            if app["Version"] != RELEASE["version"]:
                raise ValueError("Версия пакета не соответствует исходникам")
            if (candidate/"updater").exists():
                raise ValueError("В сборке есть автоматическое обновление")
            for name in (EXE, "libxul.so", "omni.ja", "browser/omni.ja"):
                if not (candidate/name).is_file():
                    raise ValueError(f"В пакете отсутствует {name}")
            check = subprocess.run([candidate/EXE, "--version"], text=True, capture_output=True, timeout=30)
            if check.returncode or f"Nivra Browser {app['Version']}" not in check.stdout:
                raise ValueError(check.stderr or check.stdout or "Не удалось запустить браузер")
            if candidate != target:
                candidate.rename(target)
            link = temp/"next"
            link.symlink_to(target/EXE)
            link.replace(base/"built")
            print("Установлен", check.stdout.strip())


if __name__ == "__main__":
    cli = argparse.ArgumentParser()
    cli.add_argument("--local-build", action="store_true", help=argparse.SUPPRESS)
    cli.add_argument("archive", nargs="?", type=Path)
    try:
        args = cli.parse_args()
        install(args.archive.expanduser() if args.archive else None, args.local_build)
    except (OSError, ValueError, tarfile.TarError, configparser.Error, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"Nivra · {error}")
