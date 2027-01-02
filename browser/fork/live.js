
// One observer per process. Only read data belonging to the Nivra profile.
(() => {
  const dir = PathUtils.join(PathUtils.profileDir, "chrome");
  const file = PathUtils.join(dir, "nivra-themes.json");
  const sheets = Cc["@mozilla.org/content/style-sheet-service;1"].getService(Ci.nsIStyleSheetService);
  let current, previous;
  async function sync() {
    const windows = Services.wm.getEnumerator("navigator:browser");
    if (window.closed || !windows.hasMoreElements() || windows.getNext() !== window) return;
    const {themes, fallback, scope} = await IOUtils.readJSON(file);
    const root = PathUtils.parent(PathUtils.parent(PathUtils.profileDir));
    const read = async name => {
      const path = PathUtils.join(root, name);
      return await IOUtils.exists(path) ? (await IOUtils.readUTF8(path)).trim() : "";
    };
    const preset = (await read("preset")).toLowerCase();
    const name = Object.hasOwn(themes, preset) ? preset : fallback;
    const theme = themes[name];
    const active = await read("active-" + name);
    let wall = theme.wall;
    if (wall && wall === theme.bundled) wall = "chrome://branding/content/nivra-fireside.png";
    if (/^[^/\\\x00-\x1f]+\.(png|jpe?g|webp)$/i.test(active)) {
      const path = PathUtils.join(root, "wallpapers", active);
      if (await IOUtils.exists(path)) wall = PathUtils.toFileURI(path);
    }
    const key = JSON.stringify([name, theme, wall]);
    if (window.closed || key === previous) return;
    const image = wall ? 'url("' + wall + '")' : "linear-gradient(130deg,var(--np),var(--nb))";
    const css = scope + "{:root:root:root{" + theme.vars + "--wall:" + image + "!important;}}";
    const uri = Services.io.newURI("data:text/css;charset=UTF-8," + encodeURIComponent(css));
    if (!sheets.sheetRegistered(uri, sheets.USER_SHEET)) sheets.loadAndRegisterSheet(uri, sheets.USER_SHEET);
    if (current && !current.equals(uri)) sheets.unregisterSheet(current, sheets.USER_SHEET);
    current = uri;
    previous = key;
  }
  async function tick() {
    if (window.closed) return;
    try {
      if (await IOUtils.exists(file)) await sync();
    } catch (error) {
      console.warn("Nivra theme", error);
    }
    if (!window.closed) window.setTimeout(tick, 750);
  }
  window.addEventListener("load", tick, {once:true});
  window.addEventListener("unload", () => {
    if (current && sheets.sheetRegistered(current, sheets.USER_SHEET)) sheets.unregisterSheet(current, sheets.USER_SHEET);
  }, {once:true});
})();
