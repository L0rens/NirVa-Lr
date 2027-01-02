"""Apply the UI revision to a private copy, retaining the installed release."""
import hashlib
import os
from pathlib import Path
import shutil
import tempfile
import zipfile


def updated_runtime(exe):
    live = Path(__file__).with_name("fork").joinpath("live.js").read_bytes()
    source = exe.parent
    jar = Path("browser/omni.ja")
    key = hashlib.sha256(os.fsencode(source) + live + Path(__file__).read_bytes()).hexdigest()[:20]
    dest = source.parent / ("interface-" + key)
    if not dest.exists():
        with tempfile.TemporaryDirectory(dir=source.parent) as tmp:
            staging = Path(tmp)/"app"
            shutil.copytree(source, staging, symlinks=True, copy_function=os.link,
                            ignore=lambda path, names: [jar.name] if Path(path) == source/jar.parent else [])
            prefix = "chrome/browser/content/browser/"
            main = prefix + "browser.js"
            sidebar = prefix + "sidebar/browser-sidebar.js"
            customize = prefix + "sidebar/sidebar-customize.css"
            with zipfile.ZipFile(source/jar) as src, zipfile.ZipFile(staging/jar, "w") as out:
                for name in (main, sidebar, customize):
                    src.getinfo(name)
                for info in src.infolist():
                    data = src.read(info)
                    if info.filename == main:
                        data += live
                    elif info.filename == customize:
                        # Keep the shadow tree legible even before the profile sheet loads.
                        data += b"""
:host, .sidebar-panel, moz-fieldset, moz-checkbox, .icon {
  color:var(--na, #ffc787) !important;
  --text-color:var(--na, #ffc787);
  --text-color-disabled:color-mix(in srgb,var(--na,#ffc787) 76%,var(--nb,#261d22));
  --sidebar-box-color:var(--na,#ffc787);
  --color-accent-primary:var(--na,#ffc787);
  accent-color:var(--na,#ffc787);
  color-scheme:var(--nivra-scheme,dark);
}
.sidebar-panel {
  background-color:var(--nb,#261d22);
}
"""
                    elif info.filename == sidebar:
                        # Keep Gecko transitions for pinning and other sidebar commands.
                        match = b"async _maybeAnimate(callback, types = []) {"
                        if data.count(match) != 1:
                            raise ValueError("Unsupported sidebar version")
                        data = data.replace(match, match + b'\n    if (types.includes("expand-on-hover")) return callback();')
                        # Reverse the existing reveal before Gecko swaps to compact layout.
                        leave = b"    this._collapseLauncher();\n  },\n\n  onMouseEnter() {"
                        if data.count(leave) != 1:
                            raise ValueError("Unsupported sidebar hover handler")
                        data = data.replace(leave, b"""
    const reveal = this.sidebarContainer.getAnimations()
      .find(a => a.animationName === "nivra-reveal");
    if (!reveal || !reveal.currentTime) {
      this._collapseLauncher();
      return;
    }
    if (this._nivraClosing) return;
    this._nivraClosing = reveal;
    reveal.reverse();
    const finish = () => {
      if (this._nivraClosing !== reveal) return;
      this._nivraClosing = null;
      if (this._state.launcherHoverActive) this._collapseLauncher();
    };
    reveal.finished.then(finish, finish);
  },

  onMouseEnter() {
    if (this._nivraClosing) {
      const reveal = this._nivraClosing;
      this._nivraClosing = null;
      if (reveal.playState !== "idle") reveal.reverse();
    }
""")
                    out.writestr(info, data, compresslevel=1)
            staging.rename(dest)
    return dest/exe.name
