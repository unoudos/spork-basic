# 4. Funciones

Una función es un trozo de programa con nombre. El tipo de cada parámetro va **delante** del nombre, y lo que devuelve, detrás de `->`.

```sb
fn suma(int a, int b) -> int {
    return a + b
}

fn saluda(string quien) {
    print("Hola", quien)
}

saluda("Ana")
print(suma(2, 3))
```

Salida:

```
Hola Ana
5
```

También puedes escribir `func`: es lo mismo que `fn`. En este libro usamos `fn` para las funciones y `func` para los métodos de un struct (capítulo 6).

## Variables de fuera

Una función ve las variables del nivel superior del programa y puede cambiarlas.

```sb
var total = 0
fn anota(int n) { total += n }

anota(5)
anota(3)
print(total)
```

Salida:

```
8
```

Los **parámetros**, en cambio, no se pueden modificar.

## Funciones que se llaman a sí mismas

Con `@memo` encima, la función recuerda lo que ya calculó.

```sb
@memo
fn fib(int n) -> int {
    if n < 2 { return n }
    return fib(n - 1) + fib(n - 2)
}

print(fib(50))
```

Salida:

```
12586269025
```

Sin `@memo` tardaría muchísimo.

## Funciones como valores

Una función sin nombre se puede guardar en una variable o pasar a otra. Si devuelve algo, **escribe el `-> tipo`**.

```sb
let k = 10
let suma_k = fn(int x) -> int => x + k

fn aplica(fn(int) -> int f, int v) -> int { return f(v) }

print(suma_k(1), aplica(suma_k, 5))
```

Salida:

```
11 15
```

## Tuberías

`x | f(a)` es lo mismo que `f(x, a)`. Con `filter` y `map`, `_` es cada elemento.

```sb
fn doble(int x) -> int { return x * 2 }

print(3 | doble | doble)
let numeros = [1, 2, 3, 4]
print(numeros | filter -> { _ > 2 } | map -> { _ * 10 })
```

Salida:

```
12
[30, 40]
```

**Prueba tú:** escribe `es_par(int n) -> bool` y úsala con `filter`.
