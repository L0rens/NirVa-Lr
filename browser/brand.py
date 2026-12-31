"""Apply the Nivra Linux branding to an unpacked Firefox release."""
from pathlib import Path
import subprocess
import sys

base = Path(sys.argv[1]) / "browser/branding/unofficial"
logo = Path(__file__).with_name("nivra-browser.svg").resolve()
config = base/"configure.sh"
config.write_text(config.read_text().replace("MOZ_APP_DISPLAYNAME=Nightly","MOZ_APP_DISPLAYNAME='Nivra Browser'"))
for file in ("brand.ftl","brand.properties"):
    path = base/"locales/en-US"/file
    lines = path.read_text().splitlines(keepends=True)
    path.write_text("".join(line.replace("Nightly","Nivra Browser").replace("Firefox","Nivra Browser")
                            if line.startswith(("-brand-", "brand")) else line for line in lines))
for size in (16,32,48,64,128):
    subprocess.run(["rsvg-convert","-w",str(size),"-o",str(base/f"default{size}.png"),str(logo)],check=True)
(base/"content/about-logo.svg").write_bytes(logo.read_bytes())
for name in ("about-wordmark","firefox-wordmark"):
    (base/f"content/{name}.svg").write_text('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 310 50"><text x="2" y="39" font-family="sans-serif" font-weight="bold" font-size="40" fill="#ffc787">Nivra Browser</text></svg>')
