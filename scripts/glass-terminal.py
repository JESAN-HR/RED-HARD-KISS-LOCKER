"""Real GTK/VTE terminal under the locker on the disposable display."""
import os
from pathlib import Path
import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Vte", "2.91")
from gi.repository import Gtk, Gdk, Vte, Pango, GLib

assert os.getenv("RHK_COMPOSITOR_LAB") == "1"
term = Vte.Terminal()
window = Gtk.Window()
window.set_title("Local terminal")
window.set_decorated(False)
window.set_default_size(1280, 880)
window.add(term)
term.set_font(Pango.FontDescription("Ubuntu Mono 14"))


def color(value):
    c = Gdk.RGBA()
    assert c.parse(value)
    return c


def commands():
    term.feed_child(b"clear; pygmentize -f terminal256 -O style=monokai Cargo.toml\n./target/release/rhk --help\n")
    return False


def watch():
    if (Path.home() / "switch").is_file():
        term.set_color_background(color("#4ac998"))
        return False
    return True


term.set_color_background(color("#45265c"))
term.set_color_foreground(color("#ded3f4"))
term.connect("button-press-event", lambda *_: (Path.home() / "background-click").touch() or False)
window.show_all()
term.spawn_async(Vte.PtyFlags.DEFAULT, os.getcwd(), ["/bin/bash", "--noprofile", "--norc"],
                 ["PS1=❯ ", "HISTFILE=/dev/null"], GLib.SpawnFlags.DEFAULT, None, None, -1, None, None, None)
GLib.timeout_add(450, commands)
GLib.timeout_add(100, watch)
Gtk.main()
