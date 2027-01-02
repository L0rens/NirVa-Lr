      case "NivraSites": {
        const context = this.browsingContext;
        if (context !== context.top || context.usePrivateBrowsing ||
            !["about:home","about:newtab"].includes(this.manager.documentURI.spec)) return [];
        const key = "nivra.home.sites";
        const valid = item => {
          if (typeof item?.url !== "string" || item.url.length > 2048 ||
              typeof item.title !== "string" || !item.title.length || item.title.length > 48) return false;
          try {
            const uri = Services.io.newURI(item.url);
            return ["http","https"].includes(uri.scheme) && uri.host && !uri.userPass;
          } catch { return false; }
        };
        let sites = [];
        try {
          sites = JSON.parse(Services.prefs.getStringPref(key, "[]")).filter(valid).slice(0,24);
        } catch {}
        const file = id => PathUtils.join(PathUtils.profileDir, "nivra-tiles", id);
        const safeID = id => typeof id === "string" && /^[a-f0-9-]{36}$/.test(id);
        if (!message.data) return sites;
        if (message.data.picture) {
          const item = sites.find(s => s.url === message.data.picture);
          if (!item) return "";
          try {
            if (safeID(item.art)) return await IOUtils.readUTF8(file(item.art));
            const {PlacesUtils} = ChromeUtils.importESModule("resource://gre/modules/PlacesUtils.sys.mjs");
            const uri = Services.io.newURI(item.url);
            const icon = await PlacesUtils.favicons.getFaviconForPage(uri, 96) ||
                         await PlacesUtils.favicons.getFaviconForPage(Services.io.newURI(uri.prePath + "/"), 96);
            return icon?.dataURI?.spec || "";
          } catch { return ""; }
        }
        const {old, site} = message.data;
        if (site !== null && !valid(site)) return null;
        const index = sites.findIndex(s => s.url === (old || site?.url));
        if (old && index < 0) return null;
        const previous = sites[index]?.art;
        let art;
        if (site === null) {
          if (index < 0) return null;
          sites.splice(index, 1);
        } else {
          if (sites.some((s,i) => i !== index && s.url === site.url)) return null;
          if (index < 0 && sites.length === 24) return null;
          if (site.upload) {
            const data = site.upload;
            if (typeof data !== "string" || data.length > 11200000 ||
                !/^data:image\/(png|jpeg|webp|gif);base64,[A-Za-z0-9+/]+=*$/.test(data)) return null;
            art = Services.uuid.generateUUID().toString().slice(1,-1);
            await IOUtils.makeDirectory(PathUtils.join(PathUtils.profileDir, "nivra-tiles"));
            await IOUtils.writeUTF8(file(art), data, {mode:"create"});
          } else if (site.keep && safeID(previous)) art = previous;
          const clamp = (n, min, max, fallback) => Number.isInteger(n) && n >= min && n <= max ? n : fallback;
          sites[index < 0 ? sites.length : index] = {
            url:site.url, title:site.title, art, hide:!!site.hide,
            zoom:clamp(site.zoom,100,300,100), x:clamp(site.x,0,100,50), y:clamp(site.y,0,100,50)
          };
        }
        Services.prefs.setStringPref(key, JSON.stringify(sites));
        if (safeID(previous) && !sites.some(s => s.art === previous))
          await IOUtils.remove(file(previous), {ignoreAbsent:true}).catch(console.warn);
        return sites;
      }
