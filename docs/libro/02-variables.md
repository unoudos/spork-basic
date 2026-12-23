# 2. Variables, números y textos

## Guardar valores

- `let` crea un valor que **no cambia**.
- `var` crea uno que **sí** puede cambiar.

```sb
let edad = 30
var puntos = 0
puntos += 10
puntos++
print(edad, puntos)
```

Salida:

```
30 11
```

Usa `let` por defecto y `var` cuando de verdad vaya a cambiar.

No se puede declarar dos veces el mismo nombre en el mismo bloque: `spk` da el error `ya está declarada en este bloque`.

## Tipos

`spk` deduce el tipo del primer valor, y ya no cambia.

| Tipo | Ejemplo |
|---|---|
| `int` | `7` |
| `float` | `3.5` |
| `string` | `"hola"` |
| `bool` | `true`, `false` |

También puedes escribirlo: `var int total = 0`.

### Cuándo hay que escribir el tipo

Casi nunca en una variable. **Siempre** en estos casos:

| Dónde | Ejemplo |
|---|---|
| Parámetros de una función | `fn suma(int a, int b)` |
| Lo que devuelve una función | `-> int` |
| Campos de un struct | `struct Punto { int x, int y }` |

Y conviene escribirlo cuando el primer valor no dice lo que quieres:

```sb
var float total = 0      // sin "float" sería int
total = 2.5
var [int] edades = []    // se ve de qué es la lista vacía
push(edades, 30)
print(total, edades)
```

Salida:

```
2.5 [30]
```

Sin el `float`, la segunda línea daría `no se puede asignar float a int`. Además, toda variable necesita un valor al declararla: `var int x` a secas no vale.

## Números

```sb
let n = 7
print(n / 2)
print(n / 2.0)
print(n % 2)
print(sqrt(16), pow(2, 10))
```

Salida:

```
3
3.5
1
4.0 1024.0
```

Fíjate en la primera: **entre enteros, la división es entera**. Si quieres decimales, que uno de los dos lo sea.

Un `int` pasa solo a `float`. Al revés hay que pedirlo con `int(x)`.

## Textos

Siempre entre comillas dobles.

```sb
let nombre = "Ana"
print("Hola #{nombre}, 2+3=#{2 + 3}")
print(len(nombre), upper(nombre))
print(split("a,b,c", ","))
print(join(["a", "b"], "-"))
print(find("Hola mundo", "mundo"))
```

Salida:

```
Hola Ana, 2+3=5
3 ANA
["a", "b", "c"]
a-b
5
```

No se puede unir texto y número con `+`. Usa `str()` o la interpolación:

```sb
let edad = 31
print("Edad: " + str(edad))
print("Edad: #{edad}")
```

Salida:

```
Edad: 31
Edad: 31
```

## Convertir y sortear

```sb
print(int("42") + 1, float("2.5"), int(3.9))
let dado = random(6) + 1
print(dado >= 1 && dado <= 6)
```

Salida:

```
43 2.5 3
true
```

`random(n)` da un número entre 0 y n-1.

**Prueba tú:** pide dos números con `input`, conviértelos con `int` y escribe su suma.
