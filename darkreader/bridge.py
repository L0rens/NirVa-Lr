from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import json, subprocess, time, threading, secrets

root = Path(__file__).resolve().parent
host = '127.0.0.1:19438'
themes = {p.stem: json.loads(p.read_text())['theme'] for p in root.glob('*.json')}
token = secrets.token_hex(24)
choice = root / 'choice'
lock = threading.Lock()
last = 0

def current():
    global last, cached
    with lock:
        if time.monotonic() >= last:
            selected = choice.read_text().strip() if choice.exists() else 'Auto'
            name = subprocess.check_output([root/'theme-name'], text=True).strip() if selected == 'Auto' else selected
            cached = (selected, name, themes[name])
            last = time.monotonic() + 1
        return cached

class Handler(BaseHTTPRequestHandler):
    def reply(self, body, mime='text/html'):
        data = body.encode()
        self.send_response(200)
        self.send_header('Content-Type', mime+'; charset=utf-8')
        self.send_header('Cache-Control', 'no-store')
        self.send_header('X-Frame-Options', 'DENY')
        self.send_header('X-Content-Type-Options', 'nosniff')
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.headers.get('Host') != host:
            return self.send_error(403)
        if self.path == '/nivra.user.js':
            return self.reply((root/'nivra.user.js').read_text(), 'application/javascript')
        selected, name, theme = current()
        if self.path == '/theme':
            return self.reply(json.dumps([name,theme]),'application/json')
        if self.path != '/':
            return self.send_error(404)
        def colors(t):
            prefix = 'dark' if t['mode'] else 'light'
            return t[prefix+'SchemeBackgroundColor'], t[prefix+'SchemeTextColor']
        bg,fg = colors(theme)
        buttons = ''
        for key,t in [('Auto',theme),*themes.items()]:
            a,b = colors(t)
            title = 'Как в системе' if key == 'Auto' else key
            buttons += f'<button name="{token}" value="{key}" style="background:{a};color:{b}">{title} {"✓" if selected==key else ""}</button>'
        self.reply(f'''<!doctype html><meta charset=utf-8><title>Nivra</title>
<style>body{{background:{bg};color:{fg};font:16px/1.5 system-ui;margin:12vh auto;width:min(90%,560px)}}
form{{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin:32px 0}}
button{{border:1px solid #8886;border-radius:14px;text-align:left;padding:22px;font:600 17px system-ui;cursor:pointer;transition:transform .16s}}
button:first-child{{grid-column:span 2}}button:hover{{transform:translateY(-2px);outline:2px solid currentColor}}a{{color:inherit}}</style>
<h1>Сайты · {name}</h1><form method=post>{buttons}</form>
<p>Перетащи <a href="/">Nivra</a> на панель закладок Zen для быстрого доступа.</p>
<p><a href="/nivra.user.js">Установить скрипт в Violentmonkey</a></p>''')

    def do_POST(self):
        global last
        if self.headers.get('Host') != host or self.path != '/' or self.headers.get('Origin') not in (None,'http://'+host):
            return self.send_error(403)
        size = self.headers.get('Content-Length','')
        if not size.isdigit() or int(size)>100:
            return self.send_error(400)
        key,_,value = self.rfile.read(int(size)).decode('ascii').partition('=')
        if key != token or value not in ['Auto',*themes]:
            return self.send_error(403)
        with lock:
            choice.write_text(value)
            last = 0
        self.send_response(303)
        self.send_header('Location','/')
        self.end_headers()

    def log_message(self,*args):
        pass

ThreadingHTTPServer(('127.0.0.1',19438),Handler).serve_forever()
