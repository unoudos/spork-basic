"""Mini editor: lista de archivos, texto que se estira y diálogos."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import spkui_native as ui

FILTRO = "Texto|txt,md,sb,py|Todos|*"
abiertos = []

lista = ui.listbox(10, 10, 160, 330)
texto = ui.textarea(180, 10, 410, 330)
abrir = ui.button(180, 355, 100, 34, "Abrir")
guardar = ui.button(290, 355, 100, 34, "Guardar")
salir = ui.button(490, 355, 100, 34, "Salir")

ui.set(lista, "anchor", "left top bottom")
ui.set(texto, "anchor", "left top right bottom")
ui.set(abrir, "anchor", "left bottom")
ui.set(guardar, "anchor", "left bottom")
ui.set(salir, "anchor", "right bottom")


def cargar(ruta):
    try:
        with open(ruta, encoding="utf-8") as f:
            ui.set(texto, "text", f.read())
    except (OSError, UnicodeDecodeError) as e:
        ui.message("No se puede abrir", str(e))


@ui.on(abrir, "click")
def al_abrir(_):
    ruta = ui.open_file("Abrir", FILTRO)
    if ruta:
        if ruta not in abiertos:
            abiertos.append(ruta)
        ui.set(lista, "items", [os.path.basename(r) for r in abiertos])
        ui.set(lista, "value", os.path.basename(ruta))
        cargar(ruta)


@ui.on(lista, "change")
def al_elegir(nombre):
    cargar(next(r for r in abiertos if os.path.basename(r) == nombre))


@ui.on(guardar, "click")
def al_guardar(_):
    ruta = ui.save_file("Guardar como", FILTRO, ui.get(lista) or "nuevo.txt")
    if ruta:
        with open(ruta, "w", encoding="utf-8") as f:
            f.write(ui.get(texto))
        ui.message("Guardado", ruta)


@ui.on(salir, "click")
def al_salir(_):
    if ui.confirm("Salir", "¿Cerrar el editor?"):
        ui.close()


ui.run("Mini editor", 600, 400)
