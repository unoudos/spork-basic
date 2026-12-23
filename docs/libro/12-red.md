# 12. Tiempo, eventos y red

## Tiempo

```sb
import time

let inicio = time.millis()
var suma = 0
for i in 0..1000000 { suma += 1 }
print(suma, time.millis() - inicio >= 0)
```

Salida:

```
1000000 true
```

## Temporizadores

`evt` llama a tus funciones más tarde. `evt.run()` se queda esperando hasta que no quede nada pendiente.

```sb
import evt

evt.after(100, fn() => print("han pasado 100 ms"))
print("esto sale antes")
evt.run()
```

Salida:

```
esto sale antes
han pasado 100 ms
```

## Pedir datos a una web

```sb
import net

let pagina = net.get("https://example.com")
print(len(pagina))
```

Si la web da JSON, pásalo por `json.parse`.

## WebSocket: un servidor de eco

```sb
import net

let srv = net.ws_listen(3001)
var [int] clientes = []

while true {
    if net.ws_ready(srv, 10) { push(clientes, net.ws_accept(srv)) }
    for c in clientes {
        while net.ws_ready(c, 0) {
            let m = net.ws_recv(c)
            try { net.ws_send(c, "eco: " + m) } catch e { }
        }
    }
}
```

El servidor escucha en toda tu red y **sin contraseña**: úsalo solo en redes de confianza. Ejemplo que además quita a los que se van: ver el manual, apartado `net`.
