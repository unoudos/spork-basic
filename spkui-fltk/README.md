# spkui_fltk (experimental)

Ventana nativa con [FLTK](https://www.fltk.org), **sin WebView**, como librería (`spkui_fltk.dll` /
`libspkui_fltk.so`) para C, Python, PHP o Rust. Tiene las mismas funciones que `spkui_egui`, con otro
prefijo, para poder comparar las dos.

> spkui_fltk is based in part on the work of the FLTK project (https://www.fltk.org).
> This software is based in part on the work of the Independent JPEG Group.

## Compilar

    crea.cmd                 (Windows: deja spkui_fltk.dll en esta carpeta)
    cargo build --release    (cualquier sistema: la librería queda en target/release)

La primera vez baja las librerías de FLTK ya compiladas que publica `fltk-rs`. Para compilar FLTK desde
su código (hacen falta CMake y un compilador de C++): `cargo build --release --no-default-features`.
En Linux hacen falta además los paquetes de desarrollo de X11 y Pango.

## Usar

```python
import spkui_fltk as ui

texto = ui.label(20, 20, 240, 24, "Sin pulsar")
boton = ui.button(20, 60, 120, 36, "Pulsar")

@ui.on(boton, "click")
def pulsar(_):
    ui.set(texto, "text", "Pulsado")

ui.run("Contador", 280, 130)
```

Ejemplos: `python/contador.py`, `python/ventanas.py`, `python/editor.py`, `php/contador.php` (extensión
FFI) y `c/contador.c`. La cabecera de C es `include/spkui_fltk.h`. Si el módulo no encuentra la librería,
pon su ruta en `SPKUI_FLTK_DLL`.

## API

- Controles: `label`, `button`, `textbox`, `textarea`, `checkbox`, `combo`, `listbox`, `slider`.
- `set(id, propiedad, valor)`: `text`, `value`, `checked`, `enabled`, `visible`, `left`, `top`, `width`,
  `height`, `backcolor`, `forecolor`, `fontsize`, `align`, `anchor`, `items`. `get(id)` devuelve lo que vale.
- Anclajes: `set(id, "anchor", "left top right bottom")`. Con dos bordes opuestos el control se estira,
  con `right` o `bottom` se mueve. Por defecto `left top`.
- Eventos: `load` (id 0), `click`, `change`, `close` (id de la ventana) y `timer`.
- Ventanas: `window(título, ancho, alto)` y `use_window(id)`.
- Diálogos: `message`, `confirm`, `open_file`, `save_file`. Filtros: `"Texto|txt,md|Todos|*"`.
- Dibujo: `clear`, `rect`, `circle`, `line`, `text`, `image` (PNG, JPG, GIF, BMP); se ven con `present`.
- Entrada: `key_down`, `mouse_x`, `mouse_y`.
- `credits()`: la frase de la licencia, para "Acerca de".

## Diferencias con spkui_egui

- No gasta CPU cuando no pasa nada.
- Los colores de los dibujos no admiten transparencia, y no carga imágenes WEBP.
- `run` solo se puede llamar una vez por proceso, desde el hilo principal. Los controles se pueden crear
  y cambiar desde cualquier hilo.
- No hay sonido, HTML ni contenedores.

## Licencias

Este proyecto es MIT (`LICENSE`). La librería incluye FLTK (LGPL con excepción para enlace estático) y
otras: si la repartes, lee `THIRD_PARTY_LICENSES.md`.
