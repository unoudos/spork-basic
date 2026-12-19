"""spkui_native: controles nativos (FLTK), sin WebView ni HTML. EXPERIMENTAL.

    import spkui_native as ui
    nombre = ui.textbox(20, 20, 200, 30)
    saludo = ui.label(20, 100, 200, 24)
    boton = ui.button(20, 60, 100, 32, "Saludar")

    @ui.on(boton, "click")
    def saludar(valor):
        ui.set(saludo, "text", "Hola " + ui.get(nombre))

    ui.run("Demo", 260, 150)

Busca la librería en SPKUI_NATIVE_DLL o en target/release (cargo build --release).
spkui is based in part on the work of the FLTK project (https://www.fltk.org).
"""
import ctypes as C
import os
import sys
import traceback

def _load():
    name = {"win32": "spkui_native.dll", "darwin": "libspkui_native.dylib"}.get(sys.platform, "libspkui_native.so")
    here = os.path.dirname(os.path.abspath(__file__))
    path = os.environ.get("SPKUI_NATIVE_DLL") or os.path.join(here, "..", "target", "release", name)
    return C.CDLL(os.path.abspath(path))


_lib = _load()


_CB = C.CFUNCTYPE(None, C.c_int64, C.c_char_p, C.c_char_p, C.c_void_p)


def _fn(name, res, *args):
    f = getattr(_lib, "spkui_native_" + name)
    f.restype, f.argtypes = res, list(args)
    return f


_i, _s, _id = C.c_int, C.c_char_p, C.c_int64
_label = _fn("label", _id, _i, _i, _i, _i, _s)
_button = _fn("button", _id, _i, _i, _i, _i, _s)
_textbox = _fn("textbox", _id, _i, _i, _i, _i)
_textarea = _fn("textarea", _id, _i, _i, _i, _i)
_checkbox = _fn("checkbox", _id, _i, _i, _i, _i, _s)
_combo = _fn("combo", _id, _i, _i, _i, _i, _s)
_slider = _fn("slider", _id, _i, _i, _i, _i, _i, _i, _i)
_window = _fn("window", _id, _s, _i, _i)
use_window = _fn("use_window", None, _id)
_credits = _fn("credits", _s)
_listbox = _fn("listbox", _id, _i, _i, _i, _i, _s)
_message = _fn("message", None, _s, _s)
_confirm = _fn("confirm", _i, _s, _s)
_open_file = _fn("open_file", _i, _s, _s, C.c_char_p, _i)
_save_file = _fn("save_file", _i, _s, _s, _s, C.c_char_p, _i)
_set = _fn("set", None, _id, _s, _s)
_get = _fn("get", _i, _id, C.c_char_p, _i)
_theme = _fn("theme", None, _s)
_callback = _fn("set_event_callback", None, _CB, C.c_void_p)
_timer = _fn("timer", None, _id, _i)
_clear = _fn("clear", None, _s)
_rect = _fn("rect", None, _i, _i, _i, _i, _s)
_circle = _fn("circle", None, _i, _i, _i, _s)
_line = _fn("line", None, _i, _i, _i, _i, _s)
_text = _fn("text", None, _i, _i, _s, _i, _s)
_image = _fn("image", None, _s, *[_i] * 10)
present = _fn("present", None)
close = _fn("close", None)
_key = _fn("key_down", _i, _s)
mouse_x = _fn("mouse_x", _i)
mouse_y = _fn("mouse_y", _i)
_run = _fn("run", _i, _s, _i, _i, _s)


def _b(v):
    return str(v).encode("utf-8")


def window(title, width, height):
    """Otra ventana: devuelve su id y la deja como actual (use_window(0) vuelve a la principal)."""
    return _window(_b(title), width, height)


def label(x, y, w, h, text=""): return _label(x, y, w, h, _b(text))
def button(x, y, w, h, text): return _button(x, y, w, h, _b(text))
def textbox(x, y, w, h): return _textbox(x, y, w, h)
def textarea(x, y, w, h): return _textarea(x, y, w, h)
def checkbox(x, y, w, h, text=""): return _checkbox(x, y, w, h, _b(text))
def combo(x, y, w, h, options): return _combo(x, y, w, h, _b("|".join(options) if not isinstance(options, str) else options))
def slider(x, y, w, h, min=0, max=100, value=0): return _slider(x, y, w, h, min, max, value)


def listbox(x, y, w, h, items=()): return _listbox(x, y, w, h, _b(items if isinstance(items, str) else "|".join(items)))


def credits(): return _credits().decode("utf-8")


def message(title, text): _message(_b(title), _b(text))
def confirm(title, text): return bool(_confirm(_b(title), _b(text)))


def open_file(title="Abrir", filters=""):
    """filters: "Texto|txt,md|Todos|*". Devuelve la ruta, o None si se cancela."""
    buf = C.create_string_buffer(4096)
    return buf.value.decode("utf-8", "replace") if _open_file(_b(title), _b(filters), buf, len(buf)) else None


def save_file(title="Guardar", filters="", name=""):
    buf = C.create_string_buffer(4096)
    return buf.value.decode("utf-8", "replace") if _save_file(_b(title), _b(filters), _b(name), buf, len(buf)) else None


def set(id, prop, value):
    if isinstance(value, (list, tuple)):
        value = "|".join(str(v) for v in value)
    _set(id, _b(prop), _b(("true" if value else "false") if isinstance(value, bool) else value))


def get(id):
    buf = C.create_string_buffer(256)
    n = _get(id, buf, len(buf))
    if n >= len(buf):
        buf = C.create_string_buffer(n + 1)
        _get(id, buf, len(buf))
    return buf.value.decode("utf-8", "replace")


def theme(name): _theme(_b(name))
def clear(color): _clear(_b(color))
def rect(x, y, w, h, color): _rect(x, y, w, h, _b(color))
def circle(x, y, r, color): _circle(x, y, r, _b(color))
def line(x, y, x2, y2, color): _line(x, y, x2, y2, _b(color))
def text(x, y, value, color, size=16): _text(x, y, _b(value), size, _b(color))
def image(path, x, y, w=0, h=0, src=(0, 0, 0, 0), angle=0, flip=0): _image(_b(path), *src, x, y, w, h, angle, flip)
def key_down(name): return bool(_key(_b(name)))


_handlers = {}


def on(id, event):
    """Decorador: la función recibe el valor nuevo. El evento "load" va con id 0."""
    def register(f):
        _handlers[(id, event)] = f
        return f
    return register


def timer(ms, f):
    """Llama a f() cada ms milisegundos."""
    tid = -(len(_handlers) + 1)
    _handlers[(tid, "timer")] = lambda _value: f()
    _timer(tid, ms)
    return tid


@_CB
def _dispatch(id, event, value, _user):
    f = _handlers.get((id, event.decode()))
    if f:
        try:
            f(value.decode("utf-8", "replace"))
        except Exception:
            traceback.print_exc()


def run(title, width, height, base_dir=None):
    _callback(_dispatch, None)
    if base_dir is None:
        base_dir = os.path.dirname(os.path.abspath(sys.argv[0]))
    if _run(_b(title), width, height, _b(base_dir)) != 0:
        raise RuntimeError("spkui.native no pudo abrir la ventana")
