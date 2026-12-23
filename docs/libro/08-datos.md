# 8. Archivos y datos

## Archivos de texto

```sb
import fs

fs.write("notas.txt", "pan\nleche\n")
fs.append("notas.txt", "huevos\n")

for linea in fs.lines("notas.txt") { print("-", linea) }
print(fs.exists("notas.txt"), fs.exists("otra.txt"))
```

Salida:

```
- pan
- leche
- huevos
true false
```

## JSON

El formato de casi todas las webs.

```sb
import json

let j = json.parse("{\"nombre\": \"Ana\", \"edad\": 31}")
print(json.to_str(j["nombre"]), json.to_int(j["edad"]))
print(json.encode({"a": 1}))
```

Salida:

```
Ana 31
{"a":1}
```

Lo que sale de un JSON hay que convertirlo (`to_str`, `to_int`...) antes de usarlo.

## Base de datos

`sql` es SQLite: toda la base cabe en un archivo. Los valores van en `?`, nunca pegados dentro de la sentencia.

```sb
import sql
import json

let db = sql.open(":memory:")
sql.run(db, "CREATE TABLE notas (id INTEGER PRIMARY KEY, texto TEXT)")
sql.exec_with(db, "INSERT INTO notas (texto) VALUES (?)", ["comprar pan"])
sql.exec_with(db, "INSERT INTO notas (texto) VALUES (?)", ["llamar a Leo"])

let filas = json.parse(sql.query(db, "SELECT id, texto FROM notas"))
for i in 0..json.len(filas) {
    print(json.to_int(filas[i]["id"]), json.to_str(filas[i]["texto"]))
}
sql.close(db)
```

Salida:

```
1 comprar pan
2 llamar a Leo
```

`":memory:"` es una base temporal; pon `"datos.db"` para guardarla.

## Guardar ajustes

Para cosas pequeñas, parejas de texto como en el navegador:

```sb
import local_storage

local_storage.set("tema", "oscuro")
print(local_storage.get("tema"))
```

Salida:

```
oscuro
```

`sql` y `local_storage` no están disponibles en Android.

**Prueba tú:** una lista de la compra que se guarde en un archivo entre ejecuciones.
