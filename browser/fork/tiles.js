  async #nivraTiles() {
    const doc = this.document;
    const find = id => doc.getElementById(id);
    const grid = find("sites");
    if (!grid || PrivateBrowsingUtils.isContentWindowPrivate(this.contentWindow)) return;
    const dialog = find("site-editor");
    const address = find("site-address");
    const title = find("site-title");
    const remove = find("site-remove");
    const read = () => this.sendQuery("NivraSites");
    const picker = find("art"), notice = find("notice"), hide = find("hide-name");
    const submit = doc.querySelector("#site-form button[type=submit]");
    let editing, upload, keep, generation = 0;
    const frame = () => ({
      zoom:+find("zoom").value, x:+find("x").value, y:+find("y").value, hide:hide.checked
    });
    function position(img, site) {
      const anchor = (site.x ?? 50) + "% " + (site.y ?? 50) + "%";
      img.style.objectPosition = anchor;
      img.style.transformOrigin = anchor;
      img.style.transform = "scale(" + (site.zoom || 100)/100 + ")";
    }
    function face(el, site, custom, src) {
      el.replaceChildren();
      el.className = "tile-face";
      el.classList.toggle("bare", !!site.hide);
      const mark = doc.createElement("strong");
      mark.textContent = site.title.slice(0,2).toUpperCase();
      el.append(mark);
      if (!site.hide) {
        const label = doc.createElement("span");
        label.textContent = site.title;
        el.append(label);
      }
      if (!src) return;
      const img = doc.createElement("img");
      img.alt = "";
      img.referrerPolicy = "no-referrer";
      img.loading = el === find("sample") ? "eager" : "lazy";
      img.addEventListener("load", () => {
        if (img.parentNode !== el) return;
        mark.remove();
        el.classList.toggle("cover",custom);
      });
      img.addEventListener("error", () => img.remove());
      if (custom) position(img,site);
      el.prepend(img);
      img.src = src;
    }
    const picture = async site => {
      const src = await this.sendQuery("NivraSites", {picture:site.url});
      if (src || site.art) return src;
      const url = new URL(site.url);
      return url.protocol === "https:" ? url.origin + "/favicon.ico" : "";
    };
    let previewSrc;
    function preview() {
      find("framing").hidden = !(keep || upload);
      face(find("sample"), {...frame(), title:title.value.trim() || address.value.trim() || "Сайт"},
           !!(keep || upload), upload || previewSrc);
    }
    for (const id of ["zoom","x","y"]) find(id).addEventListener("input", () => {
      const img = find("sample").querySelector("img");
      if (img) position(img, frame());
    });
    hide.addEventListener("change",preview);
    title.addEventListener("input",preview);
    address.addEventListener("input", () => { if (!title.value) preview(); });
    function resetFrame(site) {
      find("zoom").value = site?.zoom ?? 100;
      find("x").value = site?.x ?? 50;
      find("y").value = site?.y ?? 50;
    }
    const hint = "PNG, JPG, WebP или GIF до 8 МБ";
    find("auto").addEventListener("click", () => {
      generation++;
      upload = previewSrc = "";
      keep = false;
      picker.value = "";
      submit.disabled = false;
      notice.textContent = "Значок сайта появится после сохранения. Если его нет, останутся инициалы.";
      resetFrame();
      preview();
    });
    picker.addEventListener("change", async () => {
      const file = picker.files[0];
      if (!file) return;
      const token = ++generation;
      submit.disabled = true;
      try {
        if (!/^image\/(png|jpeg|webp|gif)$/.test(file.type) || file.size > 8388608) throw Error();
        const reader = new doc.defaultView.FileReader();
        const data = await new Promise((resolve,reject) => {
          reader.onload = () => resolve(reader.result);
          reader.onerror = reject;
          reader.readAsDataURL(file);
        });
        const img = doc.createElement("img");
        img.src = data;
        await img.decode();
        if (token !== generation) return;
        upload = data;
        keep = false;
        notice.textContent = file.name;
        resetFrame();
        preview();
      } catch {
        if (token === generation) notice.textContent = "Не удалось открыть файл. " + hint;
      } finally {
        if (token === generation) submit.disabled = false;
      }
    });
    function edit(site) {
      const token = ++generation;
      editing = site;
      remove.hidden = !site;
      title.value = site?.title || "";
      address.value = site?.url || "";
      address.setCustomValidity("");
      upload = previewSrc = picker.value = "";
      keep = !!site?.art;
      hide.checked = !!site?.hide;
      resetFrame(site);
      notice.textContent = hint;
      submit.disabled = false;
      preview();
      if (site) picture(site).then(src => {
        if (token === generation) {previewSrc = src; preview();}
      });
      find("site-heading").textContent = site ? "Изменить сайт" : "Добавить сайт";
      dialog.showModal();
      address.focus();
    }
    function render(sites) {
      grid.replaceChildren();
      for (const site of sites) {
        const card = doc.createElement("div");
        const link = doc.createElement("a");
        link.href = site.url;
        link.title = site.url;
        link.setAttribute("aria-label", site.title);
        face(link, site, false, "");
        picture(site).then(src => {
          if (link.isConnected) face(link, site, !!site.art, src);
        });
        const menu = doc.createElement("button");
        menu.textContent = "•••";
        menu.setAttribute("aria-label", "Изменить " + site.title);
        menu.addEventListener("click", () => edit(site));
        card.append(link, menu);
        grid.append(card);
      }
      if (sites.length < 24) {
        const add = doc.createElement("button");
        add.id = "add-site";
        add.textContent = "+ Добавить";
        add.addEventListener("click", () => edit(null));
        grid.append(add);
      }
    }
    const save = async site => {
      if (submit.disabled && site) return;
      const token = ++generation;
      submit.disabled = true;
      const result = await this.sendQuery("NivraSites", {old: editing?.url, site}).catch(() => null);
      if (token !== generation) return;
      submit.disabled = false;
      if (!result) {
        address.setCustomValidity("Не удалось сохранить. Проверьте адрес или обновите вкладку.");
        address.reportValidity();
        return;
      }
      render(result);
      dialog.close();
    };
    find("site-cancel").addEventListener("click", () => dialog.close());
    remove.addEventListener("click", () => save(null));
    address.addEventListener("input", () => address.setCustomValidity(""));
    find("site-form").addEventListener("submit", event => {
      event.preventDefault();
      try {
        const raw = address.value.trim();
        const url = new URL(/^[a-z][a-z0-9+.-]*:/i.test(raw) ? raw : "https://" + raw);
        if (!["http:", "https:"].includes(url.protocol) || url.username || url.password) throw Error();
        save({...frame(), keep, upload, url:url.href, title:title.value.trim() || url.hostname.replace(/^www\./, "").slice(0,48)});
      } catch {
        address.setCustomValidity("Введите адрес сайта без логина и пароля");
        address.reportValidity();
      }
    });
    const refresh = async () => {
      if (!doc.hidden) render(await read());
    };
    doc.addEventListener("visibilitychange", refresh);
    await refresh();
  }
