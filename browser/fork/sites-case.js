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
        if (!message.data) return sites;
        const {old, site} = message.data;
        if (site !== null && !valid(site)) return null;
        const index = sites.findIndex(s => s.url === (old || site?.url));
        if (old && index < 0) return null;
        if (site === null) {
          if (index < 0) return null;
          sites.splice(index, 1);
        } else {
          if (sites.some((s,i) => i !== index && s.url === site.url)) return null;
          if (index < 0 && sites.length === 24) return null;
          sites[index < 0 ? sites.length : index] = {url:site.url, title:site.title};
        }
        Services.prefs.setStringPref(key, JSON.stringify(sites));
        return sites;
      }
