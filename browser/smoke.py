"""Optional UI check via Gecko's own WebDriver client and a temporary profile.

In the Gecko tree: ./mach python /path/to/browser/smoke.py /path/to/nivra-browser
"""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

from marionette_driver.marionette import Marionette


def until(predicate, process, timeout=40):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"Browser exited with status {process.returncode}")
        value = predicate()
        if value:
            return value
        time.sleep(0.15)
    raise RuntimeError("Browser did not reach the expected state")


def check_media(browser, process, home):
    """Generate silent color bars locally, then require more than metadata."""
    for suffix, codec in (("webm", "libvpx-vp9"), ("mp4", "libx264")):
        clip = home / f"bars.{suffix}"
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-f", "lavfi",
                        "-i", "testsrc2=size=160x90:rate=12:duration=1",
                        "-an", "-threads", "1", "-c:v", codec, clip], check=True)
        html = home / f"test-{suffix}.html"
        html.write_text(f'<!doctype html><title>Media</title><video muted autoplay src="{clip.name}"></video>')
        browser.navigate(html.as_uri())
        def result():
            return browser.execute_script("""
                const v = document.querySelector("video");
                if (v.error) return {error: v.error.message};
                if (!v.ended) return null;
                return {width: v.videoWidth, height: v.videoHeight,
                        frames: v.getVideoPlaybackQuality().totalVideoFrames};
            """, sandbox=None)
        info = until(result, process, timeout=20)
        assert info.get("width") == 160 and info["height"] == 90 and info["frames"] > 1, info
        print(f"OK {suffix} · {info['frames']} frames", flush=True)


def rgb(color):
    return "rgb(%d, %d, %d)" % tuple(bytes.fromhex(color))


def check_search(browser, script, proc, palette):
    """Test the actual input handoff and both halves of Gecko's popover."""
    selector = ("document.querySelector('content-search-handoff-ui')"
                "?.shadowRoot?.querySelector('.search-handoff-button')")
    until(lambda: script(selector + "?.offsetHeight"), proc)
    with browser.using_context("chrome"):
        assert not script("gBrowser.selectedBrowser.contentPrincipal.isSystemPrincipal")
        script("gURLBar.blur()")
    script(selector + ".click()")
    with browser.using_context("chrome"):
        until(lambda: script("document.activeElement === gURLBar.inputField"), proc)
        script("gURLBar.search('test nivra browser')")
        until(lambda: script("gURLBar.view.isOpen && document.querySelector('.urlbarView-title')?.offsetHeight"), proc)
        bg, _, fg, _ = palette.split()
        for selector, prop, expected in (
            ("#urlbar .urlbar-background", "backgroundColor", bg),
            (".urlbarView-background", "backgroundColor", bg),
            ("#urlbar-input", "color", fg),
            (".urlbarView-title", "color", fg),
        ):
            actual = script(f"getComputedStyle(document.querySelector('{selector}')).{prop}")
            assert actual == rgb(expected), (selector, actual, expected)
        script("gURLBar.view.close()")
        script("gURLBar.handleRevert()")
        script("gURLBar.blur()")
    print("OK search handoff and address bar colors", flush=True)


def check(exe, home, theme, captures, media, wallpapers):
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    os.environ.update(HOME=str(home), XDG_CONFIG_HOME=str(home / "config"),
                      XDG_CACHE_HOME=str(home / "cache"), XDG_DATA_HOME=str(home / "data"))
    import start
    from install import app_info
    app = app_info(exe.parent)
    from interface import updated_runtime
    exe = updated_runtime(exe)
    start.DATA.mkdir(parents=True)
    (start.DATA / "preset").write_text(theme)
    if wallpapers:
        (start.DATA / "wallpapers").symlink_to(wallpapers.resolve(), target_is_directory=True)
    profile = start.prepare()
    with (profile / "user.js").open("a") as prefs:
        prefs.write('user_pref("marionette.port", 0);\n')
        prefs.write('user_pref("browser.search.suggest.enabled", false);\n')
    # Gecko requires this test switch for WebDriver navigation to about: pages.
    # It is scoped to this disposable, headless profile and the loopback session.
    env = dict(os.environ, MOZ_HEADLESS="1", MOZ_HEADLESS_WIDTH="1440",
               MOZ_HEADLESS_HEIGHT="900", MOZ_CRASHREPORTER_DISABLE="1",
               MOZ_REMOTE_ALLOW_SYSTEM_ACCESS="1")
    proc = subprocess.Popen([exe, "--no-remote", "--headless", "--marionette",
                             "--profile", profile, "about:home"], env=env)
    try:
        port_file = profile / "MarionetteActivePort"
        port = until(lambda: port_file.is_file() and port_file.read_text().strip(), proc)
        browser = Marionette(port=int(port), socket_timeout=45)
        browser.start_session(timeout=40)
        try:
            def script(js):
                return browser.execute_script("return " + js, sandbox=None)

            with browser.using_context("chrome"):
                assert script("Services.appinfo.name") == "Nivra"
                assert script("Services.locale.appLocaleAsBCP47") == "ru"
                for pref in ("extensions.getAddons.showPane", "datareporting.policy.dataSubmissionEnabled",
                             "browser.urlbar.suggest.topsites", "browser.newtabpage.activity-stream.showSponsored"):
                    assert not script(f"Services.prefs.getBoolPref('{pref}')"), pref

            until(lambda: script("!!document.querySelector('#add-site')"), proc)
            script("document.querySelector('#add-site').click()")
            picture = home/"test.gif"
            import base64
            picture.write_bytes(base64.b64decode("R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw=="))
            browser.find_element("id", "art").send_keys(str(picture))
            until(lambda: script("document.getElementById('notice').textContent") == picture.name,proc)
            script("(document.getElementById('zoom').value=150,document.getElementById('hide-name').click())")
            script("(document.querySelector('#site-address').value='example.org',document.querySelector('#site-form').requestSubmit())")
            until(lambda: script("document.querySelector('#sites a')?.hostname === 'example.org'"), proc)
            until(lambda: script("!!document.querySelector('#sites a.cover img')"),proc)
            print("OK added", flush=True)
            browser.navigate("about:newtab")
            until(lambda: script("document.documentURI === 'about:newtab' && document.readyState === 'complete'"),proc)
            until(lambda: script("document.querySelector('#sites a')?.hostname === 'example.org'"), proc)
            script("document.querySelector('#sites div button').click()")
            assert script("document.querySelector('#site-editor').open")
            assert script("document.getElementById('zoom').value === '150' && document.getElementById('hide-name').checked")
            script("document.getElementById('hide-name').click()")
            until(lambda: script("!!document.querySelector('#sample.cover img')"),proc)
            print("OK shared", flush=True)
            if captures:
                script("document.querySelector('#site-cancel').click()")
                time.sleep(1)
                with browser.using_context('chrome'):
                    (captures / f'{theme}-tiles.png').write_bytes(browser.screenshot(format='binary', full=False))
                script("document.querySelector('#sites div button').click()")
            if script("document.getElementById('hide-name').checked"):
                script("document.getElementById('hide-name').click()")
            script("(document.querySelector('#site-title').value='Example',document.querySelector('#site-form').requestSubmit())")
            time.sleep(.6)
            until(lambda: script("document.querySelector('#sites span')?.textContent === 'Example'"), proc)
            script("document.querySelector('#sites div button').click()")
            script("document.querySelector('#site-remove').click()")
            until(lambda: script("!document.querySelector('#sites a')"), proc)
            assert not list((profile/"nivra-tiles").iterdir())
            # Exercise the automatic logo without contacting a remote site.
            with browser.using_context("chrome"):
                browser.execute_async_script("""
                  const done = arguments[arguments.length - 1];
                  const {PlacesUtils} = ChromeUtils.importESModule("resource://gre/modules/PlacesUtils.sys.mjs");
                  const url = "https://example.org/";
                  const canvas = document.createElementNS("http://www.w3.org/1999/xhtml","canvas");
                  canvas.width = canvas.height = 32;
                  canvas.getContext("2d").fillRect(0,0,32,32);
                  PlacesUtils.history.insert({url, visits:[{date:new Date()}]}).then(() =>
                    PlacesUtils.favicons.setFaviconForPage(Services.io.newURI(url),
                      Services.io.newURI(url+"favicon.ico"), Services.io.newURI(canvas.toDataURL()))
                  ).then(() => done(true), () => done(false));
                """)
            script("document.querySelector('#add-site').click()")
            script("(document.querySelector('#site-address').value='example.org',document.querySelector('#site-form').requestSubmit())")
            until(lambda: script("document.querySelector('#sites img')?.src.startsWith('data:image/')"),proc)
            print("OK tiles and cached icon", flush=True)
            color = "getComputedStyle(document.documentElement).getPropertyValue('--nb').trim()"
            with browser.using_context("chrome"):
                bounds = "gBrowser.selectedBrowser.getBoundingClientRect().toJSON()"
                time.sleep(2)
                initial = script(bounds)
                if captures:
                    (captures / f"{theme}-before.png").write_bytes(browser.screenshot(format="binary", full=False))
                script("(SidebarController.toggle('viewCustomizeSidebar'),true)")
                panel = "document.getElementById('sidebar').contentDocument.querySelector('sidebar-customize')"
                until(lambda: script(panel + "?.shadowRoot?.querySelector('moz-checkbox') != null"), proc)
                if captures:
                    time.sleep(.6)
                    (captures / f"{theme}-sidebar.png").write_bytes(browser.screenshot(format="binary", full=False))
                assert script(bounds) == initial, (initial, script(bounds))
                assert script("document.elementFromPoint(150,180).closest('#sidebar-box') !== null")
            for name in [*start.PALETTES, theme]:
                (start.DATA / "preset").write_text(name)
                expected = "#" + start.PALETTES[name].split()[0]
                until(lambda: script(color) == expected, proc)
                with browser.using_context("chrome"):
                    until(lambda: script(color) == expected, proc)
                    labels = script(
                        "Array.from(" + panel + ".shadowRoot.querySelectorAll('moz-checkbox, moz-fieldset'),"
                        " e => [e.disabled, e.ownerDocument.defaultView.getComputedStyle("
                        "e.shadowRoot?.querySelector('label,legend') || e).color])"
                    )
                    accent = rgb(start.PALETTES[name].split()[3])
                    assert labels and all(c == accent for disabled, c in labels if not disabled), labels
            print("OK sidebar settings match Fastfetch across all themes", flush=True)
            with browser.using_context("chrome"):
                script("SidebarController.hide()")
                geometry = """(() => {
                    let rect = document.getElementById("tabbrowser-tabbox").getBoundingClientRect();
                    return [rect.x, rect.width];
                })()"""
                before = script(geometry)
                script("(SidebarController.onMouseEnter(), SidebarController.debouncedMouseEnter())")
                until(lambda: script("document.getElementById('sidebar-container').hasAttribute('sidebar-launcher-expanded')"), proc)
                assert script(geometry) == before
                time.sleep(.25)
                assert script(geometry) == before
                count = script("gBrowser.tabs.length")
                script("(gBrowser.addTrustedTab('about:blank'), true)")
                extra = "gBrowser.tabs[gBrowser.tabs.length-1].querySelector('.tab-close-button')"
                until(lambda: script(extra + ".getBoundingClientRect().width") >= 18, proc)
                assert script("getComputedStyle(" + extra + ").visibility") == "visible"
                script(extra + ".click()")
                until(lambda: script("gBrowser.tabs.length") == count, proc)
                button = "gBrowser.selectedTab.querySelector('.tab-close-button')"
                assert script(button + ".getBoundingClientRect().width") >= 18
                assert script("getComputedStyle(" + button + ").visibility") == "visible"
                script("SidebarController.onMouseLeave()")
                assert script("!!SidebarController._nivraClosing")
                script("SidebarController.onMouseEnter()")
                assert not script("SidebarController._nivraClosing")
                time.sleep(.25)
                script("SidebarController.onMouseLeave()")
                until(lambda: script("!document.getElementById('sidebar-container').hasAttribute('sidebar-launcher-expanded')"), proc)
                assert script(geometry) == before
            print("OK live palette changes and stable sidebar geometry", flush=True)

            for page in ("home", "newtab", "preferences", "preferences#about", "addons",
                         "downloads", "logins", "firefoxview", "protections", "support"):
                browser.navigate("about:" + page)
                until(lambda: script("document.readyState === 'complete'"), proc)
                if page in ("home", "newtab"):
                    until(lambda: script("document.querySelector('.nivra-island time')?.textContent"), proc)
                    until(lambda: script("document.documentElement.style.getPropertyValue('--nivra-insets')"), proc)
                    assert script("document.querySelector('.nivra-island h1').textContent") == "Nivra Browser"
                    assert script("document.querySelector('.search-inner-wrapper').offsetWidth") > 0
                    assert script("document.querySelector('.nivra-island time').offsetHeight") > 0
                if page == "preferences":
                    until(lambda: "Настройки" in browser.title, proc)
                    with browser.using_context("chrome"):
                        icon = "gBrowser.selectedTab.querySelector('.tab-icon-image')"
                        until(lambda: script(icon + ".getAttribute('src')?.endsWith('/settings.svg')"), proc)
                        fill = script(f"getComputedStyle({icon}).fill")
                        assert fill == rgb(start.PALETTES[theme].split()[2]), fill
                    print("OK settings tab icon matches the theme foreground", flush=True)
                if page == "preferences#about":
                    until(lambda: "Nivra Browser" in script("document.body.innerText"), proc)
                if page == "support":
                    until(lambda: app["Version"] in script("document.body.innerText"), proc)
                    assert "Nivra" in script("document.body.innerText")
                if page != "support":
                    color = script("getComputedStyle(document.documentElement).getPropertyValue('--nb').trim()")
                    assert color == "#" + start.PALETTES[theme].split()[0], (page, color)
                if page in ("home", "newtab"):
                    until(lambda: script("document.querySelector('content-search-handoff-ui')?.shadowRoot?.querySelector('.fake-textbox')?.textContent"), proc)
                if captures:
                    time.sleep(.4)  # let the entrance transition finish before capture
                    (captures / f"{theme}-{page}.png").write_bytes(browser.screenshot(format="binary", full=False))
                if page == "newtab":
                    check_search(browser, script, proc, start.PALETTES[theme])
                print(f"OK about:{page} · {browser.title}", flush=True)

            browser.navigate("data:text/html;charset=utf-8,<title>Test</title><p>Nivra</p>")
            with browser.using_context("chrome"):
                assert script("getComputedStyle(document.getElementById('browser')).backgroundImage") == "none"
            assert not script("getComputedStyle(document.documentElement).getPropertyValue('--nb')")
            assert script("document.querySelector('p').textContent") == "Nivra"
            print("OK content is outside the UI theme")
            if media:
                check_media(browser, proc, home)
        finally:
            browser.delete_session()
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=15)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()


if __name__ == "__main__":
    cli = argparse.ArgumentParser()
    cli.add_argument("executable", type=Path)
    cli.add_argument("--theme", default="Fireside")
    cli.add_argument("--captures", type=Path)
    cli.add_argument("--wallpapers", type=Path, help="Nivra wallpaper directory for a visual check")
    cli.add_argument("--media", action="store_true", help="test VP9 and H.264 with ffmpeg")
    options = cli.parse_args()
    if options.captures:
        options.captures.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="nivra-check-") as directory:
        check(options.executable.resolve(), Path(directory), options.theme, options.captures, options.media, options.wallpapers)
