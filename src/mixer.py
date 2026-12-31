"""Nivra mixer. Embedded by main.rs, GTK runs independently of the panel."""
import json
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
from gi.repository import Gdk, Gio, GLib, Gtk, Pango

TABS = [
    ("sink-input", "Приложения", "audio-x-generic-symbolic", "Вывод звука для каждого приложения"),
    ("source-output", "Запись", "media-record-symbolic", "Приложения, которые сейчас записывают звук"),
    ("sink", "Выходы", "audio-headphones-symbolic", "Наушники, колонки и другие выходы"),
    ("source", "Входы", "audio-input-microphone-symbolic", "Микрофоны и источники записи"),
    ("card", "Профили", "preferences-system-symbolic", "Режим работы каждой звуковой карты"),
]
ROOT = Path(os.getenv("XDG_DATA_HOME") or Path.home()/".local/share") / "nivra"
CSS = """
window, .main { background: @bg; color: @fg; }
* { font-family: Manrope, Cantarell, sans-serif; font-size: 14px; }
label {color: @fg;}
.side {background: alpha(@raised,.55);}
.brand {font-weight: 800; font-size: 20px; color: @accent;}
.title {font-size: 25px; font-weight: 800;}
.name {font-size: 16px; font-weight: 700;}
.sub {color: @secondary; font-size: 13px;}
.card {background: alpha(@raised,.64); border-radius: 16px;}
button, button:checked {background: transparent; color: @fg; box-shadow:none;
 border:none; text-shadow:none; padding: 8px 11px; border-radius:10px;}
button:hover {background:alpha(@accent,.12);}
button.active {background:alpha(@accent,.18); color:@accent;}
button.active label,.level {color:@accent; font-weight:700;}
button:focus {outline:1px solid alpha(@accent,.5); outline-offset:-2px;}
combobox button {background:alpha(@bg,.76); padding:5px 10px;}
combobox arrow {color:@accent;}
menu, menuitem, cellview {background-color:@bg; color:@fg;}
menuitem:hover {background-color:@raised;}
scale {padding: 8px;}
scale trough,scale highlight {border:none; min-height:7px; border-radius:5px; background:@line;}
scale highlight {background:@accent;}
scale slider {min-width:16px;min-height:16px;background:@fg;box-shadow:none;border:none;}
scale slider:hover {background:@accent;}
scrollbar, scrollbar trough {background:transparent;}
scrollbar slider {background:@line; min-width:5px;}
"""

def pact(*args):
    out = subprocess.run(["pactl", "-f", "json", *map(str,args)], text=True,
                         capture_output=True, timeout=3, env=dict(os.environ, LC_ALL="C.UTF-8"))
    if out.returncode:
        raise RuntimeError(out.stderr.strip() or "Нет связи с аудиосервером")
    return json.loads(out.stdout) if out.stdout.strip() else None


def box(parent, vertical=False, gap=8, grow=False, margin=0):
    b = Gtk.Box(orientation=Gtk.Orientation.VERTICAL if vertical else Gtk.Orientation.HORIZONTAL,
                spacing=gap, margin=margin)
    parent.pack_start(b,grow,grow,0)
    return b


def style(widget, name, on=True):
    ctx = widget.get_style_context()
    (ctx.add_class if on else ctx.remove_class)(name)


def label(parent, text, cls="sub", grow=False):
    l = Gtk.Label(label=text, xalign=0, ellipsize=Pango.EllipsizeMode.END)
    style(l,cls)
    parent.pack_start(l,grow,grow,0)
    return l


def button(parent, icon, text, callback, tip=None):
    b = Gtk.Button()
    if text:
        row=Gtk.Box(spacing=10)
        b.add(row)
        row.pack_start(Gtk.Image.new_from_icon_name(icon,Gtk.IconSize.BUTTON),False,False,0)
        row.pack_start(Gtk.Label(label=text,xalign=0),True,True,0)
    else:
        b.set_image(Gtk.Image.new_from_icon_name(icon,Gtk.IconSize.BUTTON))
    if tip:
        b.set_tooltip_text(tip)
    b.connect("clicked",lambda *_:callback())
    parent.pack_start(b,False,False,0)
    return b


def choices(parent, options, selected, change):
    if not options:
        return
    combo=Gtk.ComboBoxText()
    for key,text in options:
        combo.append(str(key),text)
    combo.set_active_id(str(selected))
    for cell in combo.get_cells():
        cell.set_property("ellipsize",Pango.EllipsizeMode.END)
        cell.set_property("width-chars",18)
    combo.connect("changed",lambda c:change(c.get_active_id()))
    parent.pack_start(combo,True,True,0)


def options(data):
    if isinstance(data,dict):
        return [(k,v.get("description",k)) for k,v in data.items() if v.get("available")!="no"]
    return [(v["name"],v.get("description",v["name"])) for v in data or []
            if v.get("availability")!="not available"]


def levels(values, percent):
    peak=max(values,default=0)
    target=round(65536*percent/100)
    return [round(target*v/peak) if peak else target for v in values]


class Mixer(Gtk.Application):
    def __init__(self):
        super().__init__(application_id="io.nivra.Mixer",flags=Gio.ApplicationFlags.FLAGS_NONE)
        self.pool=ThreadPoolExecutor(max_workers=1)
        self.pending={}
        self.busy=False
        self.drag=False
        self.revision=0
        self.next_read=0
        self.theme=""
        self.palettes={p.split()[0].lower():p.split()[1:] for p in sys.argv[2:]}

    def do_activate(self):
        if self.get_windows():
            self.win.present()
            return
        self.win=Gtk.ApplicationWindow(application=self,title="Nivra · Микшер")
        self.win.set_default_size(900,610)
        self.win.set_type_hint(Gdk.WindowTypeHint.DIALOG)
        self.win.set_icon_name("audio-volume-high")
        self.win.connect("key-press-event",self.key)
        self.css=Gtk.CssProvider()
        Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(),self.css,800)
        root=Gtk.Box()
        self.win.add(root)
        side=box(root,True,0)
        style(side,"side")
        side.set_size_request(211,-1)
        nav=box(side,True,6,True,15)
        label(box(nav,margin=10),"Nivra  /  Звук","brand")
        self.buttons=[button(nav,t[2],t[1],lambda i=i:self.select(i)) for i,t in enumerate(TABS)]
        box(nav,grow=True)
        self.theme_label=label(box(nav,margin=9),"")
        main=box(root,True,8,True,24)
        head=box(main)
        handle=Gtk.EventBox()
        handle.set_visible_window(False)
        handle.add_events(Gdk.EventMask.BUTTON_PRESS_MASK)
        handle.connect("button-press-event",self.move_window)
        head.pack_start(handle,True,True,0)
        self.title=Gtk.Label(xalign=0,ellipsize=Pango.EllipsizeMode.END)
        style(self.title,"title")
        handle.add(self.title)
        button(head,"view-refresh-symbolic","",self.refresh,"Обновить")
        button(head,"window-close-symbolic","",self.win.close,"Закрыть")
        self.subtitle=label(main,"")
        self.scroll=Gtk.ScrolledWindow()
        self.scroll.set_policy(Gtk.PolicyType.NEVER,Gtk.PolicyType.AUTOMATIC)
        main.pack_start(self.scroll,True,True,6)
        self.rows=Gtk.Box(orientation=Gtk.Orientation.VERTICAL,spacing=12)
        self.scroll.add(self.rows)
        self.status=label(main,"")
        self.select(0)
        self.tick()
        GLib.timeout_add(32,self.tick)
        self.win.show_all()

    def move_window(self,widget,event):
        if event.button != 1:
            return False
        self.win.begin_move_drag(1,int(event.x_root),int(event.y_root),event.time)
        return True

    def key(self,w,e):
        if e.keyval==Gdk.KEY_Escape:
            w.close()
            return True
        return False

    def palette(self):
        try:
            name=(ROOT/"preset").read_text().strip().lower()
        except OSError:
            name=sys.argv[1].lower()
        if name not in self.palettes:
            name="sumire"
        if name==self.theme:
            return
        self.theme=name
        colors=zip("bg raised fg secondary ink line accent".split(),self.palettes[name])
        code="".join(f"@define-color {key} {value};" for key,value in colors)+CSS
        self.css.load_from_data(code.encode())
        self.theme_label.set_text("●   "+name.capitalize())

    def refresh(self):
        self.revision+=1
        self.next_read=0

    def select(self,i):
        self.tab=i
        self.drag=False
        self.signature=None
        for j,b in enumerate(self.buttons):
            style(b,"active",j==i)
        self.title.set_text(TABS[i][1])
        self.subtitle.set_text(TABS[i][3])
        self.clear()
        self.scroll.get_vadjustment().set_value(0)
        self.refresh()

    def clear(self):
        for row in self.rows.get_children():
            row.destroy()
        self.controls={}

    def send(self,*args):
        # Keep only the newest target per slider while pactl is running.
        self.pending[args[:2]]=args
        self.refresh()

    def tick(self):
        if self.busy:
            return True
        if self.drag:
            pointer=Gdk.Display.get_default().get_default_seat().get_pointer()
            window=self.win.get_window()
            if window and not window.get_device_position(pointer)[3] & Gdk.ModifierType.BUTTON1_MASK:
                self.drag=False
        if self.pending:
            cmd=self.pending.pop(next(iter(self.pending)))
        elif not self.drag and time.monotonic()>=self.next_read:
            self.palette()
            cmd=None
            self.next_read=time.monotonic()+1.25
        else:
            return True
        self.busy=True
        rev=self.revision
        f=self.pool.submit(pact,*cmd) if cmd else self.pool.submit(lambda:(pact("list"),pact("info")))
        f.add_done_callback(lambda future:GLib.idle_add(self.finish,future,rev,cmd))
        return True

    def finish(self,future,rev,cmd):
        self.busy=False
        if not self.get_windows():
            return
        try:
            result=future.result()
            if not cmd and rev==self.revision and not self.drag:
                self.render(*result)
                if time.monotonic()>=getattr(self,"error_until",0):
                    self.status.set_text(result[1].get("server_name","PulseAudio"))
        except Exception as exc:
            self.error_until=time.monotonic()+3
            self.status.set_text(str(exc).splitlines()[0])
            self.status.set_tooltip_text(str(exc))
            if not cmd and rev==self.revision:
                self.clear()
                self.signature=None
                label(self.rows,"Проверь подключение к PipeWire Pulse или PulseAudio")
        return False

    def render(self,data,info):
        kind=TABS[self.tab][0]
        rows=data.get(kind.replace("-","_")+"s",[])
        devices=data.get("sinks" if self.tab==0 else "sources",[]) if self.tab<2 else []
        routes=[(d["index"],d.get("description") or d["name"]) for d in devices]
        default=info.get("default_"+kind+"_name")
        signature=(self.tab,routes,default,[(s["index"],s.get("name"),s.get("description"),
            s.get("properties",{}).get("application.name"),s.get("properties",{}).get("media.name"),
            s.get("sink"),s.get("source"),s.get("active_port"),s.get("active_profile"),
            s.get("ports"),s.get("profiles"),list(s.get("volume") or {})) for s in rows])
        if signature!=self.signature:
            self.clear()
            for s in rows:
                self.card(kind,s,routes,default)
            if not rows:
                label(box(self.rows,margin=20),["Запусти музыку или видео","Запись сейчас не ведётся",
                      "Нет устройств вывода","Нет устройств ввода","Нет доступных карт"][self.tab])
            self.rows.show_all()
            self.signature=signature
        for s in rows:
            if s["index"] in self.controls:
                self.controls[s["index"]](s)

    def card(self,kind,s,routes,default):
        index=s["index"]
        props=s.get("properties",{})
        name=(props.get("application.name") or s.get("description") or props.get("device.description")
              or props.get("media.name") or s.get("name") or f"Поток {index}")
        outer=box(self.rows,True,0)
        style(outer,"card")
        body=box(outer,True,5,margin=14)
        head=box(body)
        icon=props.get("application.icon_name") or props.get("device.icon_name") or TABS[self.tab][2]
        if not Gtk.IconTheme.get_default().has_icon(icon):
            icon=TABS[self.tab][2]
        if self.tab<2 and icon==TABS[self.tab][2]:
            if "browser" in name.lower():
                icon="web-browser-symbolic"
            elif name.lower() in ("discord","vesktop","telegram"):
                icon="user-available-symbolic"
        head.pack_start(Gtk.Image.new_from_icon_name(icon,Gtk.IconSize.LARGE_TOOLBAR),False,False,0)
        title=label(head,name,"name",True)
        title.set_tooltip_text(name)
        if kind=="card":
            choices(body,options(s.get("profiles")),s.get("active_profile"),
                    lambda key:self.send("set-card-profile",index,key))
            return
        if self.tab<2:
            detail=props.get("media.name")
            if detail and detail not in (name,"Audio","Playback","Record") and not detail.startswith("audio-"):
                label(body,detail).set_tooltip_text(detail)
        else:
            active=default==s["name"]
            b=button(head,"emblem-default-symbolic" if active else "starred-symbolic",
                     "Основное" if active else "Сделать основным",
                     lambda:self.send("set-default-"+kind,s["name"]))
            style(b,"active",active)
        if self.tab<2:
            dest="sink" if self.tab==0 else "source"
            route=box(head)
            choices(route,routes,s.get(dest),lambda key:self.send("move-"+kind,index,key))
        row=box(body)
        mute=button(row,"audio-volume-high-symbolic","",
                    lambda:self.send("set-"+kind+"-mute",index,"toggle"),"Включить или отключить звук")
        scale=Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL,0,100,1)
        scale.set_draw_value(False)
        scale.set_sensitive(bool(s.get("volume")) and s.get("volume_writable",True))
        row.pack_start(scale,True,True,0)
        level=label(row,"","level")
        level.set_size_request(54,-1)
        values=[]
        def changed(widget):
            v=round(widget.get_value())
            level.set_text(f"{v}%")
            if values:
                self.send("set-"+kind+"-volume",index,*levels(values,v))
        handler=scale.connect("value-changed",changed)
        def drag(widget,event,pressed):
            self.drag=pressed
            if not pressed:
                self.refresh()
            return False
        scale.connect("button-press-event",drag,True)
        scale.connect("button-release-event",drag,False)
        scale.connect("grab-broken-event",drag,False)
        def update(item):
            values[:]=[v["value"] for v in (item.get("volume") or {}).values()]
            v=round(max(values,default=0)*100/65536)
            scale.handler_block(handler)
            scale.set_value(min(v,100))
            scale.handler_unblock(handler)
            level.set_text(f"{v}%" if values else "—")
            muted=item.get("mute",False)
            style(mute,"active",muted)
            mute.get_image().set_from_icon_name("audio-volume-muted-symbolic" if muted else
                                                "audio-volume-high-symbolic",Gtk.IconSize.BUTTON)
        self.controls[index]=update
        if self.tab>=2 and s.get("ports"):
            choices(body,options(s["ports"]),s.get("active_port"),
                    lambda key:self.send("set-"+kind+"-port",index,key))


if __name__=="__main__":
    GLib.set_prgname("nivra-mixer")
    GLib.set_application_name("Nivra · Микшер")
    app=Mixer()
    sys.exit(app.run(["nivra-mixer"]))
