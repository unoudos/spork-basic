import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import spkui_native as ui

texto = ui.label(20, 20, 240, 24, "Sin pulsar")
boton = ui.button(20, 60, 120, 36, "Pulsar")
clics = 0


@ui.on(boton, "click")
def pulsar(_):
    global clics
    clics += 1
    ui.set(texto, "text", f"Pulsado {clics} veces")
    print(f"Pulsado {clics} veces", flush=True)


ui.run("Contador (Python)", 280, 130)
