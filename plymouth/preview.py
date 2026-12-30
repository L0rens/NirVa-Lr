"""Desktop simulation only. Never start, stop or signal the system Plymouth daemon."""
import math
from pathlib import Path
import signal
import subprocess
import tempfile
import time
import cairo

ROOT = Path(__file__).resolve().parents[1]


def scaled(name, width, height):
    src = cairo.ImageSurface.create_from_png(str(ROOT / name))
    dest = cairo.ImageSurface(cairo.FORMAT_ARGB32, width, height)
    ctx = cairo.Context(dest)
    ctx.scale(width / src.get_width(), height / src.get_height())
    ctx.set_source_surface(src)
    ctx.paint()
    return dest


art = scaled("assets/Fireside-4k.png", 1920, 1080)
logo = scaled("assets/marks/Fireside.png", 148, 148)
snow = [scaled("plymouth/snow.png", r, r) for r in (4, 6, 8)]


def paint(ctx, w, h, t):
    ctx.save()
    ctx.translate(w/2, h/2)
    ctx.scale(h/900, h/900)
    width = 900*w/h
    p = min(1, t)
    p = p*p*(3-2*p)
    bg = cairo.LinearGradient(0, -450, 0, 450)
    bg.add_color_stop_rgb(0, .09, .065, .08)
    bg.add_color_stop_rgb(1, .045, .032, .04)
    ctx.set_source(bg)
    ctx.paint()
    ctx.save()
    scale = max(width/1920, 900/1080)
    ctx.scale(scale, scale)
    ctx.set_source_surface(art, -960, -540)
    ctx.paint_with_alpha(.31*p)
    ctx.restore()
    for k in range(54):
        z = k % 3
        x = width*((k*.618034)%1-.5)+(13+5*z)*math.sin(k*1.7+t*.72)
        y = (900*((k*.414214)%1)+t*(17+11*z))%920-460
        ctx.set_source_surface(snow[z], x, y)
        ctx.paint_with_alpha(p*(.31+.2*z))
    ctx.set_source_surface(logo, -74, -111+18*(1-p))
    ctx.paint_with_alpha(p)
    ctx.select_font_face('Sans', cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
    ctx.set_font_size(21)
    label = 'N  I  V  R  A'
    ctx.move_to(-ctx.text_extents(label)[2]/2, 76)
    ctx.set_source_rgba(1, .94, .84, p*p)
    ctx.show_text(label)
    for j in range(3):
        v = .5+.5*math.sin(4*t-j*1.1)
        ctx.set_source_rgba(1, .78, .51, p*(.25+.75*v))
        ctx.arc((j-1)*21, 129-5*v, 3, 0, math.tau)
        ctx.fill()
    ctx.restore()


def main():
    import gi
    gi.require_version('Gtk', '3.0')
    from gi.repository import Gtk, Gdk, GLib
    window = Gtk.Window(title="Nivra · Fireside")
    window.connect('destroy', lambda *_: Gtk.main_quit())
    window.connect('key-press-event', lambda _, event: event.keyval == Gdk.KEY_Escape and window.destroy())
    window.connect('button-press-event', lambda *_: window.destroy())
    window.add_events(Gdk.EventMask.BUTTON_PRESS_MASK)
    window.fullscreen()
    with tempfile.TemporaryDirectory() as folder:
        wav = Path(folder)/'Ember.wav'
        subprocess.run(['ffmpeg','-nostdin','-v','error','-i',str(ROOT/'assets/Ember.mp3'),
                        '-af','volume=0.28,afade=t=in:d=0.35,afade=t=out:st=8:d=2',
                        '-t','10','-ar','48000','-ac','1',str(wav)],check=True)
        start = time.monotonic()
        window.connect('draw', lambda win, ctx: paint(ctx, win.get_allocated_width(),
                       win.get_allocated_height(), time.monotonic()-start))
        player = None
        def tick():
            nonlocal player
            if time.monotonic()-start >= 10:
                Gtk.main_quit()
                return False
            if player is None and window.get_mapped():
                player = subprocess.Popen(['pw-play', str(wav)])
            window.queue_draw()
            return True
        GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGINT, Gtk.main_quit)
        GLib.timeout_add(33, tick)
        window.show_all()
        try:
            Gtk.main()
        finally:
            if player and player.poll() is None:
                player.terminate()
                player.wait()


if __name__ == '__main__':
    main()
