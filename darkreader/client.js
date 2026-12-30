// ==UserScript==
// @name Nivra · Dark Reader
// @namespace nivra.local
// @version 1.0.0
// @match https://*/*
// @match http://*/*
// @exclude http://127.0.0.1:19438/*
// @inject-into content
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
const exports = {}, module = {exports};
// ENGINE
const engine = module.exports;
const key = 'skip:' + location.hostname;
let active = '', busy = false;
function sync() {
    if (document.hidden || busy) return;
    if (GM_getValue(key, false)) {
        if (active) engine.disable();
        active = '';
        return;
    }
    busy = true;
    GM_xmlhttpRequest({
        method:'GET', url:'http://127.0.0.1:19438/theme', timeout:3000,
        anonymous:true,
        onload(r) {
            if (r.status !== 200 || GM_getValue(key,false)) return;
            const [name,t] = JSON.parse(r.responseText);
            if (active === name) return;
            const opts = {mode:t.mode,styleSystemControls:true};
            for (const k of ['darkSchemeBackgroundColor','darkSchemeTextColor','lightSchemeBackgroundColor','lightSchemeTextColor','selectionColor','scrollbarColor']) {
                if (!/^#[a-f0-9]{6}$/i.test(t[k])) return;
                opts[k] = t[k];
            }
            engine.enable(opts);
            active = name;
        },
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
