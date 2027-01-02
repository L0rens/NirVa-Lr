"""Reproducible source overlays for the Linux Nivra Browser build (MPL-2.0)."""
from pathlib import Path
import json
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
PROJECT = "https://github.com/L0rens/NirVa-Lr"
DOC = PROJECT + "/tree/main/browser"
BRAND = "browser/branding/unofficial"


def write(path, content):
    data = content.encode() if isinstance(content, str) else content
    if not path.exists() or path.read_bytes() != data:
        path.write_bytes(data)


def replace(path, needle, replacement, count=1):
    text = path.read_text()
    if replacement in text:
        return
    if text.count(needle) != count:
        raise ValueError(f"Upstream changed: {path} (expected {count} {needle!r})")
    write(path, text.replace(needle, replacement))


def append(path, marker, content):
    text = path.read_text().split(marker, 1)[0].rstrip()
    write(path, text + "\n\n" + marker + "\n" + content.rstrip() + "\n")


def png(path, size, logo):
    data = subprocess.run(
        ["rsvg-convert", "-w", str(size), "-h", str(size), "-a"],
        check=True, input=logo.encode(), stdout=subprocess.PIPE,
    ).stdout
    write(path, data)


def apply(tree, l10n):
    brand = tree / BRAND
    content = brand / "content"
    logo = HERE / "nivra-browser.svg"
    replace(tree/"browser/moz.configure", 'imply_option("MOZ_APP_VENDOR", "Mozilla")',
            'imply_option("MOZ_APP_VENDOR", "Nivra")')
    replace(brand/"configure.sh", "MOZ_APP_DISPLAYNAME=Nightly",
            "MOZ_APP_DISPLAYNAME='Nivra Browser'")
    # Both --version and --full-version normally concatenate vendor and name.
    replace(tree/"toolkit/xre/nsAppRunner.cpp", '''  if (gAppData->vendor && *gAppData->vendor) {
    printf("%s ", (const char*)gAppData->vendor);
  }
  printf("%s ", (const char*)gAppData->name);''',
            '  printf("%s ", MOZ_APP_DISPLAYNAME);', count=2)
    locale = brand / "locales/en-US"
    for filename in ("brand.ftl", "brand.properties"):
        path = locale / filename
        text = path.read_text()
        text = re.sub(r"^((?:-brand-|brand)[^=\n]*= *)(?:Nightly|Firefox)$",
                      r"\g<1>Nivra Browser", text, flags=re.M)
        if "Nivra Browser" not in text:
            raise ValueError(f"Unexpected branding file: {path}")
        write(path, text)
    normal = logo.read_text()
    private = normal.replace("#ffb452", "#89a5ff").replace("#e5544b", "#b877da").replace("#ffeac8", "#eee3ff")
    # Replace the empty-state artwork, leaving security indicators, import
    # source icons and the private-window mask intact.
    for artwork in (
        "toolkit/themes/shared/extensions/kit-addons.svg",
        "toolkit/themes/shared/extensions/kit-themes.svg",
        "toolkit/components/satchel/megalist/content/icons/cpm-fox-illustration.svg",
        "browser/themes/shared/sidebar/kit-page-history.svg",
        "browser/themes/shared/sidebar/kit-tabs-devices.svg",
        "browser/themes/shared/sidebar/kit-tabs-devices-error.svg",
    ):
        if not (tree/artwork).is_file():
            raise ValueError(f"Missing illustration: {artwork}")
        write(tree/artwork, normal)
    write(tree/"browser/themes/shared/privatebrowsing/kit-pbw.svg", private)
    if __package__:
        from .mascots import replacements
    else:
        from mascots import replacements
    for name, image in replacements(source=True).items():
        write(tree/name, image)
    for size in (16, 22, 24, 32, 48, 64, 128, 256):
        png(brand/f"default{size}.png", size, normal)
    for suffix, size in (("", 192), ("@2x", 384)):
        png(content/f"about-logo{suffix}.png", size, normal)
        png(content/f"about-logo-private{suffix}.png", size, private)
    png(content/"about.png", 236, normal)
    write(content/"about-logo.svg", logo.read_bytes())
    for name, title, width in (("about-wordmark", "Nivra Browser", 340), ("firefox-wordmark", "Nivra", 134)):
        write(content/f"{name}.svg", '<svg xmlns="http://www.w3.org/2000/svg" '
              f'viewBox="0 0 {width} 52"><text x="1" y="40" font-family="sans-serif" '
              f'font-weight="bold" font-size="40" fill="context-fill #ffc787">{title}</text></svg>\n')
    css = content/"aboutDialog.css"
    write(css, css.read_text().replace("#130829", "#261d22").replace("hsla(235, 43%, 10%, 0.5)", "#20181e"))
    prefs = brand/"pref/firefox-branding.js"
    text = prefs.read_text().replace("https://nightly.mozilla.org", DOC)
    text = text.replace('pref("devtools.selfxss.count", 5);', 'pref("devtools.selfxss.count", 0);')
    write(prefs, text)
    append(prefs, "// Nivra defaults", (HERE/"fork/defaults.js").read_text())

    main = tree/"browser/base/content/browser.xhtml"
    rule = '<link rel="stylesheet" href="chrome://browser/skin/" />'
    replace(main, rule, rule + '\n  <link rel="stylesheet" href="chrome://branding/content/island.css" />')
    append(content/"jar.mn", "# Nivra Island", """  content/branding/island.css
  content/branding/home.html
  content/branding/home.css
  content/branding/home.js""")
    for filename in ("home.html", "home.css", "home.js"):
        write(content/filename, (HERE/"fork"/filename).read_bytes())
    base = (':root{--nb:#261d22;--np:#453032;--nf:#fff0db;--na:#ffc787;'
            '--wall:none;--nivra-lynx:url("about-logo.svg");}\n')
    island = (HERE/"ui.css").read_text()
    island = island.replace('@-moz-document url("chrome://browser/content/browser.xhtml") {', '@media all {')
    write(content/"island.css", base + island)
    # Track chrome location rather than matching tab titles supplied by websites.
    location = """    if (!aWebProgress.isTopLevel) {
      return;
    }

    this.setOverLink("", { hideStatusPanelImmediately: true });"""
    replace(tree/"browser/base/content/browser.js", location,
            location + """
    document.documentElement.toggleAttribute(
      "nivra-home",
      location === "about:home" || location === "about:newtab"
    );""")
    prefs_dir = tree/"browser/components/preferences/config"
    prefs_js = prefs_dir.parent/"preferences.js"
    for path in (prefs_js, prefs_dir.parent/"preferences.xhtml",
                 tree/"browser/components/sidebar/sidebar-pins-promo.mjs"):
        write(path, path.read_text().replace("chrome://browser/skin/sidebar/firefox.svg",
                                            "chrome://branding/content/about-logo.svg"))
    replace(prefs_js, 'groupIds: ["updates", "support", "newsletter"]',
            'groupIds: ["updates", "support"]')
    about_pane = prefs_dir/"about-firefox.mjs"
    replace(about_pane, 'supportPage: "preferences",',
            f'controlAttrs: {{ href: "{DOC}" }},')
    replace(about_pane, 'href: "https://connect.mozilla.org/"',
            f'href: "{PROJECT}/issues"')
    for file in ("default-browser", "browser-icon", "aiFeatures", "appearance", "languages", "home-startup"):
        path = prefs_dir/f"{file}.mjs"
        write(path, re.sub(
            r'chrome://(?:global/skin/illustrations/kit-(?:happy|concerned|holding-lock|confetti)|browser/skin/(?:preferences/fox-ai|sidebar/firefox|window-firefox))\.svg',
            "chrome://branding/content/about-logo.svg", path.read_text()))

    # Keep the about: URIs and their original content principals. Use Gecko's
    # search component, without loading Activity Stream or a remote renderer.
    redirect = tree/"browser/components/newtab/AboutNewTabRedirector.sys.mjs"
    text = redirect.read_text()
    begin = text.index("  get defaultURL() {")
    end = text.index("  newChannel() {", begin)
    write(redirect, text[:begin] + """  get defaultURL() {
    return "chrome://branding/content/home.html";
  }

""" + text[end:])
    # GTK includes invisible resize handles in outerWidth/outerHeight. Measure
    # the viewport in browser chrome. Only the two internal pages use this
    # actor, which returns CSS insets without exposing screen coordinates.
    parent = tree/"browser/actors/AboutNewTabParent.sys.mjs"
    replace(parent, '      case "AboutNewTabVisible":', """      case "NivraIslandInsets": {
        const browser = this.browsingContext.top.embedderElement;
        if (!browser?.isConnected) {
          return null;
        }
        const { innerWidth, innerHeight } = browser.documentGlobal;
        const { top, right, bottom, left, width, height } = browser.getBoundingClientRect();
        if (!width || !height) {
          return null;
        }
        return [-top / height, (right - innerWidth) / width,
                (bottom - innerHeight) / height, -left / width]
          .map(fraction => (fraction * 100).toFixed(5) + "%").join(" ");
      }
      case "AboutNewTabVisible":""")
    child = tree/"browser/actors/AboutNewTabChild.sys.mjs"
    replace(child, '  async handleEvent(event) {', """  async #alignNivraIsland() {
    const doc = this.document;
    if (doc.hidden) {
      return;
    }
    try {
      const insets = await this.sendQuery("NivraIslandInsets");
      if (insets && doc.defaultView) {
        doc.documentElement.style.setProperty("--nivra-insets", insets);
      }
    } catch (error) {
      // The window actor may be destroyed during a navigation.
      if (doc.defaultView && !doc.hidden) {
        console.warn("Nivra Island", error);
      }
    }
  }

  async handleEvent(event) {
    if (this.document?.documentElement?.hasAttribute("data-nivra-island")) {
      if (event.type == "DOMContentLoaded") {
        this.contentWindow.addEventListener("resize", this);
        return this.#alignNivraIsland();
      }
      if (event.type == "resize" || event.type == "pageshow" || event.type == "visibilitychange") {
        return this.#alignNivraIsland();
      }
    }""")
    append(tree/"browser/components/search/content/contentSearchHandoffUI.css",
           "/* Nivra Island */", """
:host([data-nivra]) .fake-textbox {
  opacity: .9;
  font-family: NivraManrope, system-ui, sans-serif;
  font-weight: 500;
}
:host([data-nivra]) .search-handoff-button {
  box-shadow: 0 6px 26px #1a101a42;
  cursor: text;
}
""")

    about = tree/"browser/base/content/aboutDialog.xhtml"
    replace(about, 'href="https://www.mozilla.org/?utm_source=firefox-browser&#38;utm_medium=firefox-desktop&#38;utm_campaign=about-dialog" data-l10n-name="community-mozillaLink"',
            f'href="{DOC}" data-l10n-name="community-mozillaLink"')
    replace(about, 'href="https://www.mozilla.org/contribute/?utm_source=firefox-browser&#38;utm_medium=firefox-desktop&#38;utm_campaign=about-dialog" data-l10n-name="helpus-getInvolvedLink"',
            f'href="{DOC}" data-l10n-name="helpus-getInvolvedLink"', count=2)
    dialog = l10n / "ru/browser/browser/aboutDialog.ftl"
    messages = {
        "community-2": '<label data-l10n-name="community-mozillaLink">Nivra Browser</label> для Linux работает на движке Gecko. Благодарим <label data-l10n-name="community-creditsLink">участников проекта</label>.',
        "helpus": 'Обновления устанавливаются вручную. <label data-l10n-name="helpus-getInvolvedLink">Инструкция и исходный код</label>',
    }
    text = dialog.read_text()
    for key, message in messages.items():
        text, count = re.subn(rf"^{key} = .*", f"{key} = {message}", text, flags=re.M)
        if count != 1:
            raise ValueError(f"Missing Russian message {key}")
    write(dialog, text)
    labels = l10n / "ru/toolkit/toolkit/branding/brandings.ftl"
    text = labels.read_text()
    for key, name in {
        "firefoxview": "Обзор Nivra",
        "firefoxlabs": "Лаборатория Nivra",
        "firefox-suggest": "Подсказки Nivra",
        "screenshots": "Снимки экрана Nivra",
    }.items():
        text = re.sub(rf"^-{key}-brand-name = .+$", f"-{key}-brand-name = {name}", text, flags=re.M)
    text = re.sub(r"(страниц[а-я]+ )Firefox$", r"\1Nivra", text, flags=re.M)
    write(labels, text)
    settings = l10n / "ru/browser/browser/preferences/preferences.ftl"
    version = json.loads((HERE/"fork/version.json").read_text())["version"]
    text = settings.read_text().replace(
        "Расширения и темы для Firefox на компьютере", "Расширения и темы Nivra Browser")
    for key, attr, message in (
        ("update-application-heading", "description",
         "Проверяйте новые выпуски и устанавливайте исправления безопасности вручную."),
        ("update-application-updates-managed-by-os", "message",
         f"Nivra Browser {version} · Linux x86_64 · Автообновление браузера отключено."),
        ("support-get-help", "label", "Исходный код и инструкция по обновлению"),
        ("support-share-ideas", "label", "Сообщить о проблеме в Nivra"),
    ):
        pattern = rf"^({key} =\n +\.{attr} = ).+$"
        text, count = re.subn(pattern, rf"\g<1>{message}", text, flags=re.M)
        if count != 1:
            raise ValueError(f"Missing Russian message {key}.{attr}")
    write(settings, text)


if __name__ == "__main__":
    apply(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
