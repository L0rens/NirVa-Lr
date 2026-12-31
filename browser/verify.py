"""Verify what ships in the two omnijars, using the source tree's jar reader."""
from pathlib import Path
import sys


def check_jar(jar, path, *expected):
    if path not in jar:
        raise ValueError(f"В пакете нет {path}")
    contents = jar[path].read().decode("utf-8")
    for fragment in expected:
        if fragment not in contents:
            raise ValueError(f"Нет строки {fragment!r} в {path}")


def verify(obj):
    from mozpack.mozjar import JarReader

    dist = obj / "dist"
    package = dist / "nivra-browser"
    defines = (dist / "include/mozilla-config.h").read_text().splitlines()
    for flag in ("MOZ_SANDBOX", "MOZ_REQUIRE_SIGNING"):
        if f"#define {flag} 1" not in defines:
            raise ValueError(f"Отключена защита {flag}")
    if (package / "updater").exists() or "#define MOZ_UPDATER 1" in defines:
        raise ValueError("Ожидалась сборка с ручными обновлениями")

    engine = JarReader(str(package / "omni.ja"))
    browser = JarReader(str(package / "browser/omni.ja"))
    check_jar(engine, "default.locale", "ru")
    check_jar(engine, "localization/ru/toolkit/branding/brandings.ftl", "Обзор Nivra")
    locale = "localization/ru/"
    check_jar(browser, locale + "branding/brand.ftl", "-brand-full-name = Nivra Browser")
    check_jar(browser, locale + "browser/aboutDialog.ftl", "Обновления устанавливаются вручную")
    check_jar(browser, locale + "browser/preferences/preferences.ftl", "settings-page-title = Настройки")
    chrome = "chrome/browser/content/"
    check_jar(browser, chrome + "browser/browser.xhtml", "chrome://branding/content/island.css")
    check_jar(browser, chrome + "branding/island.css", "#nav-bar", "--nb", ".urlbarView-background",
              '.tab-icon-image:is([src^="chrome://"]')
    check_jar(browser, "defaults/preferences/firefox-branding.js",
              'pref("browser.newtabpage.activity-stream.showSponsored", false)',
              'pref("datareporting.policy.dataSubmissionEnabled", false)',
              'pref("browser.startup.homepage.abouthome_cache.enabled", false)')
    check_jar(browser, "actors/AboutNewTabChild.sys.mjs", "NivraIslandInsets", "--nivra-insets")
    check_jar(browser, "actors/AboutNewTabParent.sys.mjs", "NivraIslandInsets")
    check_jar(browser, chrome + "branding/about-logo.svg", "<svg")
    check_jar(browser, chrome + "branding/home.html", "nivra-island", "Nivra Browser",
              "contentSearchHandoffUI.mjs", "default-src 'none'")
    check_jar(browser, chrome + "branding/home.js", "visibilitychange", "Intl.DateTimeFormat")
    check_jar(browser, chrome + "branding/home.css", ".nivra-island", "prefers-reduced-motion")
    check_jar(browser, "modules/AboutNewTabRedirector.sys.mjs", "chrome://branding/content/home.html")
    print("Nivra Browser · русский интерфейс, Island, новая вкладка и параметры защиты проверены")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
