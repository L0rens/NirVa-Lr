"""Offline regression checks. Run python3 -m unittest browser.test_browser."""
import argparse
import fcntl
import hashlib
import io
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch
from xml.etree import ElementTree

from . import install, start


class BrowserTests(unittest.TestCase):
    def test_mascot_overlays(self):
        from .mascots import replacements
        packaged = replacements()
        sources = replacements(source=True)
        self.assertEqual(len(packaged), len(sources))
        offline = packaged["contentaccessible/illustrations/no-connection.svg"]
        self.assertEqual(offline, sources["toolkit/themes/shared/illustrations/no-connection.svg"])
        self.assertNotEqual(offline, packaged["contentaccessible/illustrations/security-error.svg"])
        for path, data in packaged.items():
            if path.endswith(".svg"):
                ElementTree.fromstring(data)
            else:
                self.assertTrue(data.startswith(b"GIF" if path.endswith(".gif") else b"\x89PNG"), path)

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.base = self.root/"nivra/browser"
        self.base.mkdir(parents=True)
        self.profile = self.base/"profile"
        self.release = install.RELEASE["version"]
        self.archive = self.root/"test.tar.xz"
        self.link = self.base/"built"
        self.link.symlink_to(self.root/"previous")
        self.install_mock = patch.object(start, "DATA", self.base.parent)
        self.install_mock.start()
        self.addCleanup(self.install_mock.stop)
        self.make_package()

    def make_package(self, name="Nivra", failure=0):
        with tarfile.open(self.archive, "w:xz") as pack:
            files = {
                "application.ini": f"[App]\nName={name}\nVendor=Nivra\nVersion={self.release}\nCodeName=Nivra Browser\nBuildID=20261230000000\nRemotingName=nivra-browser\n",
                "nivra-browser": f"#!/bin/sh\necho 'Nivra Browser {self.release}'\nexit {failure}\n",
                "libxul.so": "fixture",
                "omni.ja": "fixture",
                "browser/omni.ja": "fixture",
            }
            for key, value in files.items():
                data = value.encode()
                member = tarfile.TarInfo("nivra-browser/"+key)
                member.size = len(data)
                member.mode = 0o755 if key == "nivra-browser" else 0o644
                pack.addfile(member, io.BytesIO(data))

    def apply(self):
        with patch.dict(install.RELEASE, {"package_sha256": hashlib.sha256(self.archive.read_bytes()).hexdigest()}):
            install.install(self.archive, base=self.base)

    def test_downloads_on_another_disk(self):
        external = self.root / "storage"
        external.mkdir()
        (self.root / "Downloads").symlink_to(external, target_is_directory=True)
        other = external / "unrelated.tar.xz"
        other.touch()
        with patch.object(Path, "home", return_value=self.root), patch.object(shutil, "which", return_value=None):
            self.assertIsNone(install.find_download())
            path = external / install.RELEASE["package_name"]
            path.touch()
            self.assertTrue(path.samefile(install.find_download()))

    def test_xdg_downloads(self):
        folder = self.root / "Загрузки"
        folder.mkdir()
        downloaded = folder / install.RELEASE["package_name"]
        downloaded.touch()
        with patch.object(shutil, "which", return_value="xdg-user-dir"), \
                patch.object(subprocess, "check_output", return_value=str(folder) + "\n"):
            self.assertEqual(downloaded, install.find_download())

    def test_bad_checksum(self):
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            install.install(self.archive, base=self.base)
        self.assertEqual(self.link.readlink(), self.root/"previous")

    def test_auto_install_fetches_once_and_reuses_release_offline(self):
        digest = hashlib.sha256(self.archive.read_bytes()).hexdigest()
        with patch.dict(install.RELEASE, package_sha256=digest), \
                patch.object(install, "find_download", return_value=None) as local, \
                patch.object(install, "fetch_package", return_value=self.archive) as fetch:
            install.install(base=self.base)
            self.assertTrue(self.link.is_file())
            install.install(base=self.base)
            local.assert_called_once()
            fetch.assert_called_once()
            self.assertFalse(fetch.call_args.args[0].exists())

    def test_local_copy_does_not_need_network(self):
        digest = hashlib.sha256(self.archive.read_bytes()).hexdigest()
        with patch.dict(install.RELEASE, package_sha256=digest), \
                patch.object(install, "find_download", return_value=self.archive), \
                patch.object(install, "fetch_package") as fetch:
            install.install(base=self.base)
            fetch.assert_not_called()
            self.assertTrue(self.link.is_file())

    def test_old_local_copy_is_not_overwritten(self):
        stale = self.root / "old.tar.xz"
        stale.write_bytes(b"old")
        digest = hashlib.sha256(self.archive.read_bytes()).hexdigest()
        with patch.dict(install.RELEASE, package_sha256=digest), \
                patch.object(install, "find_download", return_value=stale), \
                patch.object(install, "fetch_package", return_value=self.archive) as fetch:
            install.install(base=self.base)
            self.assertEqual(stale.read_bytes(), b"old")
            fetch.assert_called_once()
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                install.install(stale, base=self.base)
            fetch.assert_called_once()

    def test_bad_remote_digest_never_unpacked(self):
        with patch.object(install, "find_download", return_value=None), \
                patch.object(install, "fetch_package", return_value=self.archive), \
                patch.object(install, "unpack") as unpack:
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                install.install(base=self.base)
            unpack.assert_not_called()
            self.assertEqual(self.link.readlink(), self.root/"previous")
            self.assertEqual(list((self.base/"releases").iterdir()), [])

    def test_failed_transfer_preserves_previous_installation(self):
        def partial(args, **kwargs):
            if args[0] == "curl":
                Path(args[args.index("--output") + 1]).write_bytes(b"partial")
            raise subprocess.CalledProcessError(18, args)
        with patch.object(install, "find_download", return_value=None), \
                patch.object(subprocess, "run", side_effect=partial) as curl:
            with self.assertRaisesRegex(ValueError, "Не удалось скачать"):
                install.install(base=self.base)
            cmd = curl.call_args_list[0].args[0]
            self.assertEqual(cmd[0], "curl")
            self.assertEqual(cmd[cmd.index("--proto-redir") + 1], "=https")
            self.assertEqual(cmd[cmd.index("--max-filesize") + 1], str(install.RELEASE["package_bytes"]))
            self.assertEqual(cmd[-1], "https://raw.githubusercontent.com/L0rens/NirVa-Lr/refs/tags/"
                             f"browser-bin-v{self.release}-{install.RELEASE['edition']}/{install.RELEASE['package_name']}")
            self.assertEqual(self.link.readlink(), self.root/"previous")
            self.assertEqual(list((self.base/"releases").iterdir()), [])

    def test_git_fallback_uses_binary_tag_and_still_verifies_digest(self):
        def fake_network(args, **kwargs):
            if args[0] == "curl":
                raise FileNotFoundError("curl")
            if args[:2] == ["git", "clone"]:
                self.assertIn("--no-checkout", args)
                self.assertEqual(args[args.index("--branch") + 1],
                                 f"browser-bin-v{self.release}-{install.RELEASE['edition']}")
                self.assertEqual(args[-2], "https://github.com/L0rens/NirVa-Lr.git")
            else:
                self.assertEqual(args[-3:], ["cat-file", "blob", "HEAD:" + install.RELEASE["package_name"]])
                kwargs["stdout"].write(b"wrong file")

        with patch.object(install, "find_download", return_value=None), \
                patch.object(subprocess, "run", side_effect=fake_network), \
                patch.object(install, "unpack") as unpack:
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                install.install(base=self.base)
            unpack.assert_not_called()
            self.assertEqual(self.link.readlink(), self.root/"previous")

    def test_no_fetch_for_unmanaged_profile_or_missing_local_build(self):
        self.profile.mkdir()
        (self.profile / "places.sqlite").touch()
        with patch.object(install, "fetch_package") as fetch:
            with self.assertRaisesRegex(ValueError, "занята"):
                install.install(base=self.base)
            with self.assertRaisesRegex(ValueError, "локальной сборки"):
                install.install(local_build=True, base=self.base)
            fetch.assert_not_called()

    def test_wrong_product_and_failed_smoke_test(self):
        self.make_package("Firefox")
        with self.assertRaisesRegex(ValueError, "Ожидалась"):
            self.apply()
        self.make_package(failure=1)
        with self.assertRaises(ValueError):
            self.apply()
        self.assertEqual(self.link.readlink(), self.root/"previous")

    def test_profile_and_reinstall(self):
        self.profile.mkdir()
        (self.profile/".nivra").touch()
        sentinel = self.profile/"places.sqlite"
        sentinel.write_bytes(b"untouched")
        self.apply()
        location = self.link.readlink()
        self.assertTrue(location.is_file())
        self.apply()
        self.assertEqual(location, self.link.readlink())
        self.assertEqual(sentinel.read_bytes(), b"untouched")

    def test_locked_profile(self):
        self.profile.mkdir()
        (self.profile/".nivra").touch()
        with (self.profile/".parentlock").open("w") as stream:
            fcntl.lockf(stream, fcntl.LOCK_EX)
            result = subprocess.run([sys.executable, "-c",
                "from browser.install import check_profile; from pathlib import Path; import sys; check_profile(Path(sys.argv[1]),'162.0.2')",
                str(self.profile)], cwd=start.ROOT, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("закрой", result.stderr)

    def test_unmanaged_and_newer(self):
        self.profile.mkdir()
        info = self.profile/"compatibility.ini"
        info.write_text("[Compatibility]\nLastVersion=999.0.1_123/123\n")
        with self.assertRaisesRegex(ValueError, "занята"):
            self.apply()
        (self.profile/".nivra").touch()
        with self.assertRaisesRegex(ValueError, "новой"):
            self.apply()
        self.assertEqual(self.link.readlink(), self.root/"previous")

    def test_invalid_tar(self):
        with tarfile.open(self.archive, "w") as pack:
            pack.addfile(tarfile.TarInfo("nivra-browser/../../unsafe"))
        with self.assertRaises(ValueError):
            self.apply()
        self.assertFalse((self.root/"unsafe").exists())

    def test_refuse_link_and_unmanaged_binary(self):
        elsewhere = self.root/"elsewhere"
        elsewhere.mkdir()
        self.profile.symlink_to(elsewhere)
        with self.assertRaisesRegex(ValueError, "занята"):
            self.apply()
        self.profile.unlink()
        self.link.unlink()
        self.link.write_text("unmanaged")
        with self.assertRaisesRegex(ValueError, "уже занят"):
            self.apply()
        self.assertEqual(self.link.read_text(), "unmanaged")

    def test_existing_preferences_survive_migration(self):
        self.profile.mkdir()
        (self.profile/".nivra").touch()
        userjs = self.profile/"user.js"
        extra = '// From user\nuser_pref("browser.startup.page", 3);\n'
        home = (self.profile/"home.html").as_uri()
        userjs.write_text(f'user_pref("browser.startup.homepage", "{home}");\n' + extra)
        start.prepare()
        text = userjs.read_text()
        self.assertNotIn("home.html", text)
        self.assertIn('"about:home"', text)
        self.assertTrue(text.endswith(extra))
        start.prepare()
        self.assertEqual(text, userjs.read_text())

    def test_open_only_web_links(self):
        for value in ("https://example.org/a?c=1", "http://localhost:8000/"):
            self.assertEqual(start.web_url(value), value)
        for value in ("--profile", "file:///etc/hosts", "about:config", "https:", "https://foo\n"):
            with self.assertRaises(argparse.ArgumentTypeError):
                start.web_url(value)

    def test_wallpaper_selection(self):
        folder = start.DATA/"wallpapers"
        folder.mkdir()
        (folder/"Momiji-4k.png").touch()
        (folder/"Oak leaves.webp").touch()
        active = start.DATA/"active-momiji"
        active.write_text("Oak leaves.webp")
        self.assertEqual(start.wallpaper("Momiji"), folder/"Oak leaves.webp")
        (start.DATA/"outside.png").touch()
        active.write_text("../outside.png")
        self.assertEqual(start.wallpaper("Momiji"), folder/"Momiji-4k.png")

    def test_desktop_entry(self):
        start.prepare()
        entry = self.root/"applications/nivra-browser.desktop"
        content = entry.read_text()
        self.assertIn("Name=Nivra Browser", content)
        self.assertIn("Icon=nivra-browser", content)
        self.assertIn("x-scheme-handler/https;", content)
        if shutil.which("desktop-file-validate"):
            subprocess.run(["desktop-file-validate", entry], check=True)

    def test_live_presets_and_scope(self):
        (start.DATA/"preset").write_text("Asa")
        chrome = start.prepare()/"chrome"
        config = json.loads((chrome/"nivra-themes.json").read_text())
        self.assertEqual(config["fallback"], "asa")
        self.assertNotIn("http", config["scope"])
        self.assertIn('url("about:newtab")', config["scope"])
        self.assertIn('url("chrome://browser/content/browser.xhtml")', config["scope"])
        for name, palette in start.PALETTES.items():
            css = config["themes"][name.lower()]["vars"]
            for color in palette.split():
                self.assertIn("#"+color, css)
            self.assertTrue((chrome/("lynx-"+name+".svg")).is_file())
        motion = (chrome/"userChrome.css").read_text()
        self.assertIn("prefers-reduced-motion:no-preference", motion)
        self.assertIn("--sidebar-launcher-collapsed-width", motion)

    def test_themes(self):
        marks = set()
        for theme, colors in start.PALETTES.items():
            (start.DATA/"preset").write_text(theme)
            profile = start.prepare()
            prefs = (profile/"user.js").read_text()
            self.assertIn('user_pref("browser.startup.homepage", "about:home");', prefs)
            self.assertNotIn("home.html", prefs)
            for css in ("userChrome.css", "userContent.css"):
                content = (profile/"chrome"/css).read_text()
                self.assertNotIn("PALETTE", content)
                self.assertIn("#"+colors.split()[0], content)
            icon = (profile/"chrome/nivra-browser.svg").read_text()
            ElementTree.fromstring(icon)
            marks.add(icon)
            self.assertEqual(icon,(self.root/"icons/hicolor/scalable/apps/nivra-browser.svg").read_text())
        self.assertEqual(len(marks), 6)

if __name__ == "__main__":
    unittest.main()
