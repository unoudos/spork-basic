import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import spkui_native as ui

ui.label(20, 20, 240, 24, "Ventana principal")
abrir = ui.button(20, 60, 160, 36, "Abrir ajustes")

ajustes = ui.window("Ajustes", 260, 140)
nombre = ui.textbox(20, 20, 220, 30)
aceptar = ui.button(20, 70, 100, 36, "Aceptar")
ui.set(ajustes, "visible", False)
ui.use_window(0)
saludo = ui.label(20, 110, 240, 24, "")


@ui.on(abrir, "click")
def mostrar(_):
    ui.set(ajustes, "visible", True)
    print("abierta", flush=True)


@ui.on(aceptar, "click")
def guardar(_):
    ui.set(saludo, "text", "Hola " + ui.get(nombre))
    ui.set(ajustes, "visible", False)
    print("Hola " + ui.get(nombre), flush=True)


@ui.on(ajustes, "close")
def cerrada(_):
    print("cerrada con la X", flush=True)


ui.run("Principal", 280, 150)
