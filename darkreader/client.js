// ==UserScript==
// @name Nivra · Dark Reader
// @namespace nivra.local
// @version 1.1.0
// @match https://*/*
// @match http://*/*
// @exclude http://127.0.0.1:19438/*
// @inject-into content
// @grant GM_addStyle
// @grant GM_xmlhttpRequest
// @grant GM_openInTab
// @grant GM_registerMenuCommand
// @grant GM_getValue
// @grant GM_setValue
// @connect 127.0.0.1
// @noframes
// @run-at document-end
// ==/UserScript==
(() => {
// Keep the library's runtime shim local in Firefox content sandboxes.
const chrome = {};
let engine;
try {
const exports = {}, module = {exports};
// ENGINE
engine = module.exports;
engine.setFetchMethod(url => fetch(url, {credentials:'omit', referrerPolicy:'no-referrer'}));
} catch (error) { console.warn('Nivra Reader', error); }
let override;
function fandom(t) {
    if (!/(^|\.)fandom\.com$/i.test(location.hostname)) return;
    const prefix = t.mode ? 'dark' : 'light';
    const bg = t[prefix+'SchemeBackgroundColor'], fg = t[prefix+'SchemeTextColor'];
    override?.remove();
    override = GM_addStyle(`
      html body, html body :is(.main-container,.page,.page__main,.page-content,.page__right-rail,
        .global-navigation,.global-navigation__content,.fandom-sticky-header,.category-page__members,
        .category-page__members-wrapper,.category-page__first-char,.wds-dropdown__content) {
        --theme-page-background-color:${bg} !important;
        --theme-page-text-color:${fg} !important;
        --theme-link-color:${t.scrollbarColor} !important;
        background-color:${bg} !important;
        color:${fg} !important;
      }
      html body :is(.category-page__member-link,.page-content a,.global-navigation a,.page-header__title) {
        color:${t.scrollbarColor} !important;
      }
    `);
    override?.classList.add("darkreader");
}
const key = 'skip:' + location.hostname;
let active = '', busy = false;
function sync() {
    if (document.hidden || busy) return;
    if (GM_getValue(key, false)) {
        override?.remove();
        if (active) engine?.disable();
        active = '';
        return;
    }
    busy = true;
    GM_xmlhttpRequest({
        method:'GET', url:'http://127.0.0.1:19438/theme', timeout:3000,
        anonymous:true,
        onload(r) {
            busy = false;
            if (r.status !== 200 || GM_getValue(key,false)) return;
            const [name,t] = JSON.parse(r.responseText);
            if (active === name) return;
            const opts = {mode:t.mode,styleSystemControls:true};
            for (const k of ['darkSchemeBackgroundColor','darkSchemeTextColor','lightSchemeBackgroundColor','lightSchemeTextColor','selectionColor','scrollbarColor']) {
                if (!/^#[a-f0-9]{6}$/i.test(t[k])) return;
                opts[k] = t[k];
            }
            override?.remove();
            try {
                if (active) engine?.disable();
                engine?.enable(opts);
            }
            catch (error) { console.warn('Nivra Reader', error); }
            fandom(opts);
            active = name;
        },
        onerror(){ busy = false; },
        ontimeout(){ busy = false; },
        onloadend(){ busy = false; }
    });
}
GM_registerMenuCommand('Nivra · темы', () => GM_openInTab('http://127.0.0.1:19438/',{active:true}));
GM_registerMenuCommand('Nivra · вкл/выкл на сайте', () => {
    GM_setValue(key,!GM_getValue(key,false));
    sync();
});
document.addEventListener('visibilitychange',sync);
setInterval(sync,2000);
sync();
})();
