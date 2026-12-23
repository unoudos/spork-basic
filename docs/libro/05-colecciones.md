# 5. Listas y diccionarios

## Listas (arrays)

Todos los elementos son del mismo tipo. Se numeran desde 0.

```sb
var [int] v = []
push(v, 3)
push(v, 1)
push(v, 4)
v[0] = 9
print(v, len(v), v[1])
```

Salida:

```
[9, 1, 4] 3 1
```

Pedir una posición que no existe detiene el programa con un error.

## Recorrer y transformar

```sb
let precios = [12, 5, 30]
var total = 0
for p in precios { total += p }
print("total", total)
print(precios | filter -> { _ < 20 })
print(precios | map -> { _ * 2 })
```

Salida:

```
total 47
[12, 5]
[24, 10, 60]
```

## Diccionarios

Guardan parejas clave → valor. La clave es un texto o un entero.

```sb
var {string: int} edades = {"Ana": 31}
edades["Leo"] = 8

print(edades["Ana"])
print(has(edades, "Eva"), get(edades, "Eva", 0))
for nombre, edad in edades { print(nombre, edad) }
```

Salida:

```
31
false 0
Ana 31
Leo 8
```

Usa `get` con un valor por defecto cuando la clave pueda faltar.

## Ejemplo: contar palabras

```sb
let frase = "uno dos uno tres uno"
var {string: int} veces = {}

for p in split(frase, " ") {
    veces[p] = get(veces, p, 0) + 1
}

for palabra, n in veces { print(palabra, n) }
```

Salida:

```
uno 3
dos 1
tres 1
```

**Prueba tú:** ¿cuál es la palabra que más se repite? Guárdala mientras recorres.
