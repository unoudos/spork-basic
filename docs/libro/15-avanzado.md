# 15. Rendimiento y otros lenguajes

## JIT e intérprete

`spk programa.sb` compila a código máquina sobre la marcha (JIT). `spk interp programa.sb` interpreta: es más lento pero sirve para comparar.

## Parámetros ref

Normalmente una función no modifica lo que le pasas. Con `ref` sí, y sin copiarlo: útil para rellenar un buffer muchas veces.

```sb
fn dobla(ref [int] v) {
    for i in 0..len(v) { v[i] *= 2 }
}

var datos = [1, 2, 3]
dobla(datos)
print(datos)
```

Salida:

```
[2, 4, 6]
```

El argumento tiene que ser una variable `var`.

## @fast

Para bucles numéricos muy pesados. El JIT deja de comprobar índices y desbordamientos dentro de la función.

```sb
@fast
fn suma_cuadrados([float] x) -> float {
    var float s = 0.0
    for i in 0..len(x) { s += x[i] * x[i] }
    return s
}

print(suma_cuadrados([1.0, 2.0, 3.0]))
```

Salida:

```
14.0
```

**Cuidado:** con `@fast`, un índice fuera de rango no da error; corrompe memoria. Pruébalo antes sin él.

## Vectores

```sb
var pos = [0.0, 0.0]
let vel = [3.0, -1.5]
pos += vel * 0.5
print(pos)
print(dot(vel, vel))
```

Salida:

```
[1.5, -0.75]
11.25
```

## Bloques en C

Si necesitas una librería de C. Hace falta `gcc` o `clang`.

```sb
c {
    long long factorial(long long n) { long long r = 1; while (n > 1) r *= n--; return r; }
}

print(factorial(10))
```

Salida:

```
3628800
```

## Bloques en Rust

Con Rust instalado:

```sb
import rs

rs {
    pub fn suma(a: i64, b: i64) -> i64 { a + b }
}

print(rs.suma(2, 40))
```

Los bloques `c{}` y `rs{}` no funcionan en las salidas web ni en Android.

## Tu código en una DLL

Los bloques `c{}` y `rs{}` se compilan a una librería (`.dll` en Windows, `.so` en Linux). Si los pones en un módulo, la librería queda junto a él y solo se vuelve a compilar cuando cambias el código. Si están en el programa principal, como el `factorial` de arriba, la librería también se crea, pero en la carpeta temporal (en Windows, dentro de `%TEMP%\spk_rs\`), no junto al programa.

`mate.sb`:

```sb
c {
    long long doble(long long n) { return n * 2; }
}
rs {
    pub fn triple(n: i64) -> i64 { n * 3 }
}
```

El programa:

```sb
import "mate"

print(mate.doble(21), mate.triple(14))
```

Salida:

```
42 42
```

En Windows aparecen `mate.dll` (Rust) y `mate_c.dll` (C), cada una con su `.json`. Si el módulo solo tiene C, la librería se llama `mate.dll`.

## WebAssembly

Con `#@wasm` en la primera línea, los bloques `rs{}` se compilan a WebAssembly para usarlos desde una web. El código `.sb` de fuera de `rs{}` no entra. Necesitas Rust y, una sola vez:

```
rustup target add wasm32-unknown-unknown
```

`calc.sb`:

```sb
#@wasm
rs {
    pub fn suma(a: i64, b: i64) -> i64 { a + b }
    pub fn saluda(nombre: &str) -> String { format!("hola {}", nombre) }
}
```

`spk calc.sb` genera:

| Archivo | Para qué |
|---|---|
| `calc.rs.wasm` | tus funciones compiladas |
| `calc.rs.js` | las carga desde JavaScript |
| `calc.rs.json` | nombres y tipos |
| `calc.rs.html` | página de prueba |

En JavaScript:

```js
import load from './calc.rs.js';
const m = await load();
console.log(m.suma(2, 40), m.saluda("Ana"));
```

Salida:

```
42 hola Ana
```

El archivo `.wasm` se pide con `fetch`: en una web hay que servirlo (por ejemplo con `spk serve`). Se pueden pasar enteros, decimales, `bool` y textos.

## JavaScript dentro de la página

En las salidas web, `js { }` comparte las variables del programa:

```sb
#@htv
var titulo = ""
js{ titulo = document.title }
print(titulo)
```

## Y ahora

Mira la carpeta `example/`: hay juegos, radio por software, 3D y más. La referencia completa está en el [manual](../../MANUAL.md).
