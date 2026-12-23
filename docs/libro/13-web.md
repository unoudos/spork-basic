# 13. Web y empaquetado

## El mismo programa, en el navegador

Pon en la **primera línea** el destino:

```sb
#@html
import ui

ui.window("En la web", 400, 300)
while true {
    ui.clear("black")
    ui.text(20, 40, "Hola desde el navegador", "white")
    ui.wait(100)
}
```

Al ejecutarlo se genera la carpeta `programa_html/`, que puedes subir a cualquier alojamiento de archivos.

| Opción | Qué hace |
|---|---|
| `#@html single` | Todo en un solo archivo |
| `#@html pwa` | App instalable que funciona sin conexión |

Para probarlo en local: `spk serve programa.sb --open`.

En un navegador, `net` solo tiene `get`, `download` y el cliente WebSocket, y el servidor al que llames tiene que permitirlo (CORS).

## Repartir tu app

```
spk pack miapp.sb -o miapp.wsk     # paquete
spk pack miapp.sb --exe            # ejecutable de Windows
```

Las imágenes y sonidos van en la carpeta `assets/`.

## Tu propio HTML

Si prefieres diseñar en HTML y que `spk` ponga la lógica:

```sb
import ui

ui.web("pagina.htv", "Mi app", 800, 450)

while true {
    let m = ui.web_next()
    if m != "" {
        print(m)
        ui.js("saludo()")
    }
    ui.wait(100)
}
```

La página envía mensajes con `spork.send(nombre, datos)` y el programa ejecuta JavaScript en ella con `ui.js`.
