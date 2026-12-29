// Read only the local file written by "spicetify refresh". No remote API.
(() => {
  const root = document.documentElement;
  let previous = "";
  async function sync() {
    try {
      const response = await fetch("/spicetify-config.json", {cache: "no-store"});
      if (!response.ok) return;
      const {theme_name, scheme_name, schemes} = await response.json();
      if (theme_name !== "Nivra" || !schemes?.[scheme_name]) return;
      const colors = schemes[scheme_name];
      const signature = JSON.stringify([scheme_name, colors]);
      if (signature === previous) return;
      for (const [key, hex] of Object.entries(colors)) {
        if (!/^[a-z-]+$/.test(key) || !/^[0-9a-f]{6}$/i.test(hex)) continue;
        root.style.setProperty("--spice-" + key, "#" + hex);
        root.style.setProperty("--spice-rgb-" + key, hex.match(/../g).map(v => parseInt(v,16)).join(","));
      }
      root.dataset.nivra = scheme_name;
      previous = signature;
    } catch { /* The file may be mid-write. Retry on the next tick. */ }
    finally { setTimeout(sync, document.hidden ? 12000 : 2500); }
  }
  sync();
})();
