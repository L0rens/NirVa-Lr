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
    let editing;
    function edit(site) {
      editing = site;
      remove.hidden = !site;
      title.value = site?.title || "";
      address.value = site?.url || "";
      address.setCustomValidity("");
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
        const mark = doc.createElement("strong");
        mark.textContent = site.title.slice(0, 2).toUpperCase();
        const label = doc.createElement("span");
        label.textContent = site.title;
        link.append(mark, label);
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
        add.textContent = "＋ Добавить";
        add.addEventListener("click", () => edit(null));
        grid.append(add);
      }
    }
    const save = async site => {
      const result = await this.sendQuery("NivraSites", {old: editing?.url, site});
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
        save({url:url.href, title:title.value.trim() || url.hostname.replace(/^www\./, "").slice(0,48)});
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
