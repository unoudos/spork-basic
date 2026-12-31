# Manual de spk (spork-basic)

`spk` ejecuta programas `.sb`: un lenguaje pequeño, con tipos, llaves `{}` en vez de indentación, intérprete y compilador JIT, ventanas incluidas.

## Índice

1. [Instalar](#1-instalar)
2. [Primer programa](#2-primer-programa)
3. [La línea de órdenes](#3-la-línea-de-órdenes)
4. [Lo básico del lenguaje](#4-lo-básico-del-lenguaje)
5. [Control de flujo](#5-control-de-flujo)
6. [Funciones](#6-funciones)
7. [Structs, arrays y diccionarios](#7-structs-arrays-y-diccionarios)
8. [Errores](#8-errores)
9. [Módulos](#9-módulos)
10. [Referencia de módulos](#10-referencia-de-módulos)
11. [Ventanas y dibujo](#11-ventanas-y-dibujo)
12. [Modo formulario (estilo VB6 / Delphi)](#12-modo-formulario-estilo-vb6--delphi)
13. [Juegos](#13-juegos)
14. [Otros destinos y empaquetado](#14-otros-destinos-y-empaquetado)
15. [WebAssembly](#15-webassembly)
16. [Tropiezos habituales](#16-tropiezos-habituales)

---

## 1. Instalar

Necesitas Rust (`cargo`).

- `compila.cmd`: compila y copia `spk.exe` y `spkw.exe` a `C:\spork`.
- `compila.sh`: lo mismo en Linux, copiando a `~/.local/bin` (o a `SPK_DESTINO`).
- `ins-dependencias.cmd` (Windows) y `sh ins-dependencias.sh` (Linux; en macOS sin probar) instalan antes lo que hace falta: Rust, el compilador de C, WebView, Java, Kotlin, Gradle y Android Studio. Con `basico` al final, solo lo necesario para compilar `spk`.

`spkw` es lo mismo que `spk` pero sin consola, para abrir apps de ventana.

## 2. Primer programa

`hola.sb`:

```sb
print("Hola, mundo")
```

```
spk run hola.sb
```

No hace falta `main`: las instrucciones sueltas se ejecutan de arriba abajo. También puedes escribir `fn main() { }`, pero entonces las variables declaradas dentro dejan de ser globales (§4).

## 3. La línea de órdenes

| Orden | Qué hace |
|---|---|
| `spk programa.sb` / `spk run programa.sb` | Comprueba tipos y ejecuta (con JIT) |
| `spk check programa.sb` | Solo comprueba errores |
| `spk interp programa.sb` | Ejecuta con el intérprete |
| `spk kt programa.sb [-o x.kt] [--stdout]` | Genera Kotlin en la carpeta `programa_kt/` (tu programa y `SbRuntime.kt`); con `--stdout`, todo junto por la salida estándar |
| `spk rs programa.sb [-o x.rs] [--stdout] [--build]` | Genera Rust (experimental) en la carpeta `programa_rs/`; con `--build` además compila y deja el ejecutable junto al `.sb` (ver §14) |
| `spk ts` / `js programa.sb [-o salida]` | Genera TypeScript o JavaScript |
| `spk html programa.sb [-o x.html] [--inline] [--stdout]` | Genera la página en la carpeta `programa_html/`; `--inline`, con el CSS y el JavaScript dentro del HTML; `--stdout`, por la salida estándar |
| `spk html programa.sb --single --pwa` | Opciones de publicación opcionales: un solo archivo con los assets en base64, y PWA con `manifest` y `service worker` (ver §14) |
| `spk serve programa.sb [--port N] [--host 0.0.0.0] [--pwa] [--single] [--open]` | Servidor web local para probar o enseñar la página; también sirve una carpeta o un `.html` (ver §14) |
| `spk pack app.sb [-o salida.wsk] [--exe]` | Empaqueta una app (ver §14) |
| `spk unpack app.wsk [carpeta]` | Desempaqueta |
| `spk pagina.htx` (`.htv .html .spk .wsk`) | Abre la página o app en una ventana |

Opciones:

- `--devtools`: abre las herramientas de desarrollo en las ventanas WebView.

Los argumentos que pongas detrás del `.sb` llegan al programa (`os.args()`).

## 4. Lo básico del lenguaje

### Comentarios y líneas

```sb
// comentario
# también comentario
<# y este para
   varias líneas #>
var a = 1  var b = 2     // varias instrucciones en una línea valen
print(a + b); print(a)   // el punto y coma se ignora
```

### Variables

```sb
let x = 5              // no cambia
var y = 10             // se puede cambiar
var int z = 0          // con tipo (también: var z: int = 0)
var puntos = 0
y++                    // también y--, y += 2...
print(x, y, z, puntos)
```

Las funciones ven las variables de fuera, las del nivel superior del programa:

```sb
var total = 0
fn sumar(int n) { total += n }
sumar(5)
print(total)           // 5
```

En un programa no hace falta escribir `global` (sigue valiendo). **En un módulo sí es obligatorio**: solo puede declarar funciones, structs y `global let`/`global var`. Una variable declarada dentro de `fn main()` o de un bloque no es global.

(En los programas de formulario, §12, las variables sueltas ya valen para todos los eventos.)

Tipos: `int`, `float`, `string` (o `str`), `bool`, `json`, `[T]` (array), `{string: T}` y `{int: T}` (diccionarios) y los `struct`.

### Números

Al mezclar `int` y `float`, el `int` se convierte solo a `float`. Al revés no: hay que pedirlo con `int(x)`.

```sb
let n = 7
print(n / 2)            // 3   (división entera)
print(n / 2.0)          // 3.5
print(n % 2)            // 1
print(sqrt(16))         // 4.0
```

Operadores: `+ - * / %`, `== != < > <= >=`, `&& || !`, `= += -= *= /= %=`. `x++` y `x--` son sentencias: no se pueden usar dentro de una expresión (`y = x++` no vale).

Un entero que se desborda o una división entre cero detienen el programa con un error.

#### `#@int53`: enteros rápidos en JavaScript

En las salidas JavaScript (`spk js`, `spk ts`, `spk html`, `#@html`, `#@htv`), `int` es de 64 bits y se genera como `BigInt`, que es lento en bucles de cálculo. Una línea `#@int53` en el programa principal (en cualquier sitio; si la primera línea es otra directiva, ponla debajo) lo genera como `number`, varias veces más rápido:

```sb
#@htv min
#@int53
```

A cambio:

- Un `int` solo es exacto hasta 9007199254740991 (2^53-1). Al pasarse, el programa se detiene con un error; un número más grande escrito en el código no compila.
- Todos los tipos tienen que poder deducirse. Si no, sale el error `int53 no puede saber el tipo...` con la línea: decláralo en una variable con su tipo.
- No vale en `#@spk3d`, y dentro de `js{}` los `int` llegan como `number`.

Con la directiva, además, algunos `for` se generan dos veces: una copia sin comprobaciones de índice, que se usa cuando antes de empezar se ve que todos caben, y la normal para el resto (mismos errores). Pasa con `v[i]` (la variable del `for`) y con índices circulares escritos así, en bucles sin otros bucles dentro ni llamadas a funciones (salvo `math.*`, `sqrt`, `float`, `int`, `abs` y `len`):

```sb
k += 1
if k == L { k = 0 }
```

El intérprete, el JIT y Kotlin ignoran la línea.

#### Matemáticas sin `import`

```sb
print(sin(PI / 2), ln(E), pow(2, 10))       // 1.0 1.0 1024.0
print(floor(2.7), int(floor(2.7)))          // 2.0 2
print(max(3, 5), max(3, 5.5))               // 5 5.5
print(clamp(15, 0, 10), sign(-2.5))         // 10 -1
print(lerp(10, 20, 0.25))                   // 12.5
```

- `sin cos tan asin acos atan atan2 exp ln log2 log10 pow floor ceil round trunc` devuelven `float` (usa `int(x)` si quieres un entero). `PI` y `E`, igual.
- `min max clamp` devuelven `int` si todos los argumentos son `int`, y `float` si alguno es `float`. `sign` devuelve -1, 0 o 1, y `lerp(a, b, t)` un `float`.
- Si tu programa declara algo con uno de esos nombres, manda lo tuyo.
- Con el JIT son llamadas nativas: se pueden usar en bucles grandes.

#### Vectores: `[float]`

```sb
var pos = [0.0, 0.0]
let vel = [3.0, -1.5]
pos += vel * 0.5
print(pos, -vel, vel - [1, 1])              // [1.5, -0.75] [-3.0, 1.5] [2.0, -2.5]
print(dot(vel, vel))                        // 11.25
print(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]))   // [0.0, 0.0, 1.0]

let m = [2.0, 2.0, 1.0, 2.0, 3.0, 4.0]      // matriz 2x2: [filas, columnas, datos...]
print(matmul(m, transpose(m)))              // [2.0, 2.0, 5.0, 11.0, 11.0, 25.0]
```

- Entre dos vectores: `+` y `-` (mismo tamaño, o el programa se detiene). Con un número: `v * k`, `k * v`, `v / k`. También `-v` y `+= -= *= /=`.
- `a * b` entre vectores no existe: usa `dot(a, b)`.
- Cada operación crea un vector nuevo. En bucles muy grandes es más rápido operar elemento a elemento.
- `dot`, `cross`, `matmul` y `transpose` no necesitan `import`. Son las de `mat` (`matmul` es `mat.mul`), así que las matrices usan su formato.

### Textos

Siempre entre comillas dobles. Admiten varias líneas, `\n \t \r \" \\` e interpolación `#{ }` (para escribir `#{` tal cual: `\#{`).

```sb
let nombre = "Ana"
print("Hola #{nombre}, 2+3=#{2 + 3}")
print("edad: " + str(31))      // para unir con + hay que convertir
print(len(nombre), upper(nombre), nombre[0])
print(substr("Hola mundo", 0, 4))          // Hola
print(find("Hola mundo", "mundo"))         // 5   (-1 si no está)
print(split("a,b,c", ","))                 // ["a", "b", "c"]
print(join(["a", "b"], "-"))               // a-b
print(repeat("ab", 3), chr(65), ord("A"))  // ababab A 65
```

También: `lower`, `trim`, `contains`, `starts_with`, `ends_with`, `replace`. Las posiciones cuentan caracteres.

### Conversiones, entrada y azar

```sb
print(int("42") + 1, float("2.5"), str(true), int(3.9), abs(-3))
print(random(6) + 1)              // dado: random(n) da de 0 a n-1
```

```sb
let quien = input("¿Cómo te llamas? ")
print("Hola " + quien)
```

## 5. Control de flujo

Las condiciones van sin paréntesis y las llaves son obligatorias.

```sb
var n = 0
while n < 3 { n += 1 }

if n == 3 {
    print("tres")
} else if n > 3 {
    print("más")
} else {
    print("menos")
}

for i in 0..5 { print(i) }            // 0 1 2 3 4
for x in [10, 20, 30] { print(x) }

loop {                                // bucle sin fin
    n += 1
    if n > 5 { break }
}
```

`continue` salta a la siguiente vuelta.

### Rangos

Como en Rust: `a..b` no incluye el final y `a..=b` sí.

```sb
for i in 0..3  { print(i) }           // 0 1 2
for i in 0..=3 { print(i) }           // 0 1 2 3
```

La variable del `for` es nueva y solo existe dentro del bucle: si fuera había otra con el mismo nombre, no cambia.

### `case`

Elige una rama según un valor. Cada `when` admite varios valores separados por comas, rangos o las dos cosas; `else` es opcional y va el último.

```sb
let n = 3
case n {
    when 1, 2  { print("bajo") }
    when 3..=5 { print("medio") }
    when 6..10, 100 { print("alto") }  // 6 a 9, o 100
    else       { print("otro") }
}

case "sábado" {
    when "sábado", "domingo" { print("finde") }
    else { print("laborable") }
}
```

- Solo se ejecuta la primera rama que encaja: no hace falta `break`. Un `break` o `continue` dentro actúa sobre el bucle que haya alrededor.
- El valor se calcula una sola vez.
- `case` es una sentencia, no devuelve un valor: se asigna o se hace `return` dentro de cada rama. En una función, pon el `return` de reserva en el `else`.
- `case` y `when` no son palabras reservadas.

## 6. Funciones

`func` y `fn` son lo mismo. El tipo va delante del nombre.

```sb
fn suma(int a, int b) -> int {
    return a + b
}

@memo                          // recuerda los resultados ya calculados
fn fib(int n) -> int {
    if n < 2 { return n }
    return fib(n - 1) + fib(n - 2)
}

print(suma(2, 3), fib(50))
```

### Decoradores

Una línea con `@` justo encima de un `fn` cambia cómo se ejecuta esa función. Hay cuatro:

| Decorador | Qué hace | Cuándo |
|---|---|---|
| `@memo` | Guarda el resultado de cada llamada y, si se repite con los mismos argumentos, lo devuelve sin recalcular. | Funciones puras y recursivas (`fib`). |
| `@fast` | El JIT omite las comprobaciones de índice y de desbordamiento de `int` dentro de esa función. Entre un 35 y un 45 % más rápido. Ver «`@fast`» más abajo. | Bucles numéricos ya probados (FIR, FFT, demodulación). |
| `@acelera("núcleo")` | El JIT cambia el cuerpo de la función por código nativo (SIMD). Ver «`@acelera`» más abajo. | Lo usan `numspk` y `mat`. |
| `@native("nombre")` | Enlaza la función con una función nativa del intérprete. | Solo en las librerías (`fs`, `net`...). |

```sb
@memo
fn fib(int n) -> int { if n < 2 { return n }  return fib(n - 1) + fib(n - 2) }

@fast
fn suma_cuadrados([float] x) -> float {
    var float s = 0.0
    for i in 0..len(x) { s += x[i] * x[i] }
    return s
}
```

Las librerías como `sdr` ya llevan `@fast` en sus bucles internos: con `import sdr` no tienes que poner nada. Solo lo necesitas en tus propios bucles pesados. El intérprete ignora `@fast`.

### Parámetros `ref` (buffers que la función rellena)

Los parámetros no se modifican. Si una función debe escribir en un array del que llama (típico en DSP: un buffer de salida reutilizado), declara ese parámetro con `ref`. El array se pasa sin copiar y la función lo modifica en el sitio, así que no hay reservas por llamada (con `push` a un array nuevo cada bloque, el mismo FIR tarda un 40 % más).

```sb
fn fir([float] taps, [float] x, ref [float] out) -> int {
    var int j = 0
    for i in len(taps)..len(x) {
        var float acc = 0.0
        for k in 0..len(taps) { acc += taps[k] * x[i - k] }
        out[j] = acc
        j += 1
    }
    return j
}

var [float] salida = [0.0, 0.0, 0.0, 0.0]   // se crea una vez
var n = fir(taps, entrada, salida)           // salida se modifica
```

Reglas: `ref` vale para arrays, diccionarios y structs. El argumento tiene que ser una variable `var` (no un `let` ni una expresión), o un campo o elemento de una variable `var`: `llena(w.ur, 4)`, `llena(d["x"], 4)`, `llena(w.inn.v, 4)`. No puede aparecer dos veces en la misma llamada. Funciona igual en el intérprete, el JIT y `#@html`/TS.

Un struct puede tener campos array (`struct W { [float] ur  [float] ui }`): se copian por valor como cualquier array (`var b = a` clona también `ur` y `ui`). Con el JIT, un array de structs que contienen arrays y los diccionarios dentro de structs aún no se admiten y el programa pasa al intérprete.

### `@fast` (kernels numéricos)

Por seguridad el JIT comprueba cada índice de array (`a[i]`) y cada desbordamiento de `int`. En bucles muy calientes (FIR, FFT, demodulación) esas comprobaciones cuestan entre un 35 y un 45 %. Con `@fast` encima de una función, el JIT las omite solo dentro de ella:

```sb
@fast
fn fir([float] taps, [float] x, ref [float] out) -> int { ... }
```

Medido (2000 FFT de 4096 puntos): 180 ms → 91 ms; Node 146 ms. Un FIR de 64 taps a 2,4 MSPS: 253 ms → 145 ms; Node 300 ms.

**Úsalo solo en funciones ya probadas:** un índice fuera de rango dentro de una función `@fast` no da error, lee o escribe memoria ajena (puede cerrar el programa o corromper datos), y un `int` que desborde se envuelve en silencio. El intérprete ignora `@fast` y sigue comprobando todo, así que prueba primero con `spk interp programa.sb`. Va de una función a la vez; las funciones que llama no se ven afectadas.

### `@acelera` (núcleos nativos)

Sustituye el cuerpo de una función por un núcleo escrito en Rust. Solo hay cinco y la función tiene que declarar exactamente estos parámetros:

| Núcleo | Parámetros | Qué hace |
|---|---|---|
| `"raiz"` | `([float] a, ref [float] r)` | `r[i] = sqrt(a[i])` |
| `"suma"` | `([float] a, [float] b, ref [float] r)` | `r[i] = a[i] + b[i]` |
| `"punto"` | `([float] a, [float] b) -> float` | producto escalar |
| `"matmul"` | `([float] a, [float] b, ref [float] c, int n, int m, int p)` | `c += a (n×m) · b (m×p)`, por filas; usa varios núcleos |
| `"matmul_mat"` | los mismos | igual, con las matrices de `mat` (filas y columnas en las dos primeras casillas) |

```sb
@acelera("punto") @fast
fn producto([float] a, [float] b) -> float {
    var s = 0.0
    for i in 0..len(a) { s += a[i] * b[i] }
    return s
}
```

El cuerpo en spk no sobra: es lo que se ejecuta en el intérprete y en las salidas TS, JS, HTML, Kotlin y Rust, así que tiene que hacer lo mismo que el núcleo. Con el JIT, los últimos decimales pueden variar respecto al bucle.

### Funciones como valores

```sb
let k = 10
let f = fn(int x) -> int => x + k     // anónima; captura k por valor
fn aplica(fn(int) -> int g, int v) -> int { return g(v) }
print(f(1), aplica(f, 5))             // 11 15
```

Si la anónima devuelve algo, **escribe el `-> tipo`**: sin él se entiende que no devuelve nada.

### Tuberías y listas

`x | f(a)` es lo mismo que `f(x, a)`. Para filtrar y transformar, `_` es cada elemento:

```sb
fn doble(int x) -> int { return x * 2 }
print(3 | doble | doble)                              // 12
let [int] v = [1, 2, 3]
print(v | filter -> { _ > 1 } | map -> { _ * 10 })    // [20, 30]
```

## 7. Structs, arrays y diccionarios

```sb
struct Punto { int x, int y }

var p = Punto { x: 3, y: 4 }
p.x += 1
print(p.x * p.x + p.y * p.y)     // 32
```

### Arrays

```sb
var [int] v = []
push(v, 3)              // añade al final de v
push(v, 1)
v[0] = 9
print(v, len(v))        // [9, 1] 2
let w = push(v, 7)      // usado como valor, devuelve una copia: v no cambia
```

### Diccionarios

```sb
var {string: int} edades = {"Ana": 31}
edades["Leo"] = 8
print(has(edades, "Leo"), get(edades, "Eva", 0))   // true 0
print(keys(edades), values(edades))
edades = remove(edades, "Ana")                     // también devuelve uno nuevo
for nombre, edad in edades { print(nombre, edad) }
```

### Valores por defecto, métodos y `for ref`

Un campo puede llevar un valor por defecto con `= expr`; al crear el struct puedes omitirlo. Los campos sin valor por defecto son obligatorios.

```sb
struct Ent {
    int kind
    float x = 0.0
    float vx = 1.0
    int hp = 3
    bool dead = false
}
var e = Ent { kind: 1, hp: 5 }       // x, vx y dead toman su valor por defecto
```

**Varias declaraciones juntas.** Sirve para ahorrar líneas: `let` y `var` aceptan varias declaraciones en la misma línea separadas por comas, y el bloque `{ }` permite seguir en las líneas siguientes sin repetir `let`. Cada una puede usar las anteriores. En el bloque la coma es opcional, pero se recomienda. En un struct, los nombres que siguen a una coma comparten el tipo:

```sb
let S = 2, W = 224, H = 384                      // varias en una línea
let { TOP = 22, BOT = H - 26, SPD = 0.7,         // o en un bloque, con varias por línea
      float G = 9.8, LIM = SPD * 10 }

struct Ent {
    int kind, hp = 3                   // varios campos del mismo tipo, con o sin valor por defecto
    float x, y, vx = 0.5, vy = 0.0
    [float] hist
    bool dead = false, boss
}
```

Es solo una forma más corta de escribir declaraciones separadas: sirve igual en `global let` y en todos los destinos. Para dos tipos distintos en la misma línea, repite el tipo: `int a, float b`.

Dentro del struct puedes declarar **métodos** con `func nombre(self, …)` y llamarlos como `e.nombre(…)`. `self` es la propia instancia. Si el método le asigna algo (`self.x += …`), `self` se pasa por `ref` sin que lo escribas y el cambio se ve fuera. Un método que solo lee no modifica nada. Funciona igual con elementos (`es[i].golpe()`), campos (`a.b.golpe()`) y structs de otros módulos.

```sb
struct Ent {
    int kind
    float x = 0.0
    float vx = 1.0
    int hp = 3
    bool dead = false

    func mueve(self, float dt) { self.x += self.vx * dt }
    func golpe(self) {
        self.hp -= 1
        if self.hp <= 0 { self.dead = true }
    }
    func lejos(self) -> bool { return self.x > 5.0 }
}

var e = Ent { kind: 1 }
e.mueve(2.0)
e.golpe()
print(e.x, e.hp, e.lejos())          // 2.0 2 false
```

Un campo cuyo tipo es una función se escribe `fn(int) -> int f`, y no se confunde con un método.

**`self` opcional y `@campo`.** Al declarar un método puedes omitir `self`: dentro de un struct toda `func` es un método. En su cuerpo, `@campo` es `self.campo` y `@metodo(…)` es `self.metodo(…)`. `@` solo vale dentro de un método. `self` sigue valiendo si lo escribes.

```sb
struct Ent {
    float x = 0.0
    float vx = 1.0
    int hp = 3
    bool dead = false
    func mueve(float dt) { @x += @vx * dt }
    func golpe() {
        @hp -= 1
        if @hp <= 0 { @dead = true }
    }
}
```

**`ref self`.** `self` se pasa como `ref` solo si el método le asigna algo directamente (`@x += …`). Si el método modifica la instancia de otra forma, por ejemplo llamando a otro método que la cambia o pasando `@campo` a un parámetro `ref` de una función, decláralo con `ref self`:

```sb
    func paso(ref self, float dt) -> float { @mueve(dt)  return @x }
    func pasos(ref self, int n) { kernel(@n, @ur, @ui, n) }     // @ur y @ui son parámetros ref de kernel
```

**Nombres de módulos.** `a.f()` es una función del módulo `a` o un método de la variable `a`. Para que no sea ambiguo, una variable global no puede llamarse como un módulo importado (`import text as t` y `var t = …` dan error en esa línea). Una variable local con ese nombre sí vale y tiene prioridad.

**`for ref e in L`** recorre `L` y deja modificar cada elemento en su sitio, sin escribir `L[i]`. `L` tiene que ser una variable `var`, o un campo o elemento de una (como en los parámetros `ref`). Dentro del bucle puedes llamar métodos y pasar `e` a una función con parámetro `ref`:

```sb
var [Ent] es = [Ent { kind: 1 }, Ent { kind: 2, hp: 1 }]
for ref q in es {
    q.mueve(1.0)
    q.x += 0.5
}
es[1].golpe()
es = filter(es, !_.dead)               // quita los muertos
print(len(es))                          // 1
```

`filter`, `map` y `reduce` ya existían (ver *Tuberías y listas*). Con `filter(xs, !_.dead)` sustituyes el bloque de «crear lista nueva, recorrer y hacer `push`». Todo esto se traduce a código normal antes de compilar, así que vale en el intérprete, el JIT y los demás destinos.

## 8. Errores

Un error de ejecución (índice fuera de rango, archivo que no existe...) detiene el programa. Con `try` lo recoges:

```sb
try {
    fail("algo va mal")
} catch e {
    print("error: " + e)
}
```

## 9. Módulos

```sb
import math
import text as t
from math import sqrt pow

print(math.PI, t.fixed(3.14159, 2), pow(2.0, 10.0))
```

**Sin comillas se importa una librería; con comillas, un archivo.**

| Se escribe | Carga |
|---|---|
| `import mat` | la librería `mat`: la de la carpeta `lib/` de tu programa o la que trae spk |
| `import "geometria"` | tu archivo `geometria.sb` |
| `import "util/geometria.sb" as geo` | un archivo de una subcarpeta, con otro nombre |
| `from "geometria" import area` | solo `area` de tu archivo |

La ruta es relativa al archivo que importa (o a la carpeta del programa) y `.sb` se puede omitir. Usa `/` para separar carpetas. El nombre del módulo es el del archivo.

> **Aviso:** no llames a tus archivos como una librería de spk (`mat`, `math`, `ui`, `game`, `json`…; la lista está en §10). `import "mat"` da error.

`geometria.sb`:

```
fn area(float r) -> float { return PI * r * r }
```

y en el programa: `import "geometria"` → `geometria.area(2.0)`.

`download(url, ruta)`, `fail(mensaje)` y las ayudas de juegos de §13 se pueden usar sin `import`.

### Bloques en Rust

```
import rs

rs {
    pub fn suma(a: i64, b: i64) -> i64 { a + b }
}

print(rs.suma(2, 40))
```

Necesita Rust instalado. Las dependencias se piden con `#@crate nombre = "versión"`.

Al ejecutar `programa.sb`, los bloques `rs{}` y `c{}` del programa principal dejan la DLL a su lado: `programa.dll` (`.so` en Linux); si hay de los dos, la de C es `programa_c.dll`. Solo se recompila si cambia el código, y no se pisa una DLL con ese nombre que no haya hecho spk. Sus funciones usan la convención interna de spk, así que la DLL es para spk, no para llamarla desde otros lenguajes.

### Bloques en C

Lo mismo que `rs { }`, pero con C. Necesita `gcc`, `clang` o `cc` en el PATH (o el que indiques en la variable `SPK_CC`). Compila en segundos y no usa cargo.

```
c {
    #include <math.h>
    long long fib(long long n) { long long a = 0, b = 1; while (n-- > 0) { long long t = a + b; a = b; b = t; } return a; }
    double hip(double a, double b) { return sqrt(a*a + b*b); }
    const char *saluda(const char *nombre) { static char buf[100]; snprintf(buf, sizeof buf, "Hola, %s", nombre); return buf; }
}

print(fib(50))
print(saluda("Victor"))
```

- Todas las funciones de nivel superior que no sean `static` y usen tipos admitidos quedan disponibles. Las `static` y las que usen otros tipos (por ejemplo punteros a `int`) son internas.
- Tipos: enteros (`long long`, `int`, `long`, `int64_t`, `size_t`…), `double`/`float`, `bool` y `const char *` / `char *`. Retorno `void` también.
- Un `char *` devuelto se copia y spk no lo libera: devuelve un literal o un buffer `static`.
- En el programa principal se llaman directamente. En un módulo (`mate.sb` con un bloque `c { }`) se llaman como `mate.fib(10)` desde un programa con `import "mate"`, y la DLL queda al lado (`mate.dll`, `mate.so` en Linux, más `mate.json`); solo se recompila si cambia el código. Si el módulo tiene también `rs { }`, la de C se llama `mate_c.dll`.
- `#@cflags -lgmp -O3` añade opciones al compilador (librerías, optimización…).
- `#@cc C:/msys64/mingw64/bin/gcc.exe` elige el compilador de ese programa o módulo (si tienes varios `gcc`). Orden: `#@cc`, variable `SPK_CC`, y luego `gcc`, `clang` o `cc` del PATH.
- No funciona en las salidas TypeScript, JavaScript, HTML, Kotlin ni WebAssembly.

### Bloques `html { }` y `js { }`

Para las salidas en página (`#@html`, `#@htv`, `#@htx`, `spk html`). La directiva solo cuenta en la **primera línea** del programa.

```
#@htv
#@int53
html{ <script src="https://unpkg.com/three@0.160.0/build/three.min.js"></script> }

var version = ""
js{ version = THREE.REVISION }
print(version)
```

- `js { }` comparte las variables del programa: puede leerlas y cambiarlas.
- Desde `.sb` no se llama directamente a una función de JavaScript: envuélvela en una `fn` con un `js { }` dentro.
- Un `html { }` de nivel superior queda escrito en la página antes del programa, así que sus `<script>` se ejecutan y la librería ya está cargada cuando empieza el `.sb`.
- Un `html { }` dentro de una `fn`, un `if` o un bucle se inserta mientras el programa corre, y sus `<script>` **no** se ejecutan.
- En `spk run` (intérprete) `html { }` se ignora, y `js { }` se envía a la ventana como texto, sin las variables del programa.
- Un módulo no puede tener `html { }` suelto: la etiqueta `<script>` va en el programa principal.

#### 3D con Three.js: el módulo `b3d`

`example/b3d/b3d.sb` no forma parte de spk: cópialo junto a tu programa. Pone una escena 3D a pantalla completa, con lo que dibujes con `draw` o `ui` por encima.

```
#@htv
#@int53
html{ <script src="https://unpkg.com/three@0.160.0/build/three.min.js"></script> }
import "b3d"
import ui

b3d.inicia()
let cubo = b3d.caja("red")

loop {
  b3d.gira(cubo, 0.01, 0.02)
  b3d.borra()
  ui.text(16, 28, "Hola 3D", "white")
  frame(60)
}
```

| Función | Qué hace |
|---|---|
| `b3d.inicia()` | crea la escena; llámala antes que las demás |
| `b3d.caja(color)` / `b3d.esfera(color)` | crea una figura y devuelve su `id` |
| `b3d.pon(id, x, y, z)` | la coloca (decimales) |
| `b3d.gira(id, x, y)` | suma un giro, en radianes |
| `b3d.escala(id, x, y, z)` | cambia su tamaño en cada eje |
| `b3d.toque() -> bool` | hubo un toque o clic en la escena |
| `b3d.lado() -> int` | `-1` o `1` mientras se pulsa la mitad izquierda o derecha; `0` si no |
| `b3d.borra()` | borra lo dibujado con `draw`/`ui` sin tapar el 3D; úsala en lugar de `draw.clear` |

- Three.js se descarga de internet, así que hace falta conexión.
- Usa la versión 0.160.0: es la que se ha probado, y las versiones nuevas necesitan módulos ES.
- Ejemplos en `example/b3d/`: `cubo.sb`, `dibujo.sb`, `esquiva.sb` (juego) y `arecibo.sb` (usa Three.js sin `b3d`).

#### Física 3D con cannon-es: el módulo `fisica3d`

`example/b3d/fisica3d.sb` se usa junto a `b3d` (copia los dos junto a tu programa). `fisica3d.inicia()` descarga cannon-es; no crees nada hasta que `fisica3d.listo()` sea `true`. Ejemplo completo: `example/b3d/torre3d.sb`.

| Función | Qué hace |
|---|---|
| `fisica3d.caja(x, y, z, ancho, alto, fondo, masa)` / `bola(x, y, z, radio, masa)` | crea un cuerpo y devuelve su `id`; masa 0 = fijo |
| `fisica3d.une(cuerpo, figura)` | la figura de `b3d` sigue al cuerpo |
| `fisica3d.lanza(id, vx, vy, vz)` | velocidad en unidades por segundo |
| `fisica3d.pon(id, x, y, z)` / `duerme(id)` | recoloca, o deja inmóvil hasta que algo lo toque |
| `fisica3d.paso()` / `pos_y(id)` | avanza 1/60 s; altura del cuerpo |

`b3d` tiene además `camara(x, y, z, mx, my, mz)` y `toque_x(z)` / `toque_y(z)` (punto tocado sobre el plano a profundidad `z`).

#### Física 2D con Matter.js: el módulo `fisica`

`example/fisica/fisica.sb` no forma parte de spk: cópialo junto a tu programa. En el programa principal hace falta `html{ <script src="https://unpkg.com/matter-js@0.20.0/build/matter.min.js"></script> }`. Las coordenadas son las de la ventana de `ui`, y `x`, `y` son el centro de cada cuerpo. Ejemplo completo: `example/fisica/torre.sb`.

| Función | Qué hace |
|---|---|
| `fisica.inicia()` | crea el mundo; llámala antes que las demás |
| `fisica.suelo(x, y, ancho, alto)` | cuerpo fijo; devuelve `id` |
| `fisica.caja(x, y, ancho, alto)` / `fisica.bola(x, y, radio)` | cuerpo que cae y choca; devuelve `id` |
| `fisica.lanza(id, vx, vy)` | le da velocidad, en píxeles por fotograma |
| `fisica.paso()` | avanza 1/60 s; una vez por fotograma |
| `fisica.pos_x(id)` / `fisica.pos_y(id)` / `fisica.angulo(id)` | posición y giro (radianes) |
| `fisica.pinta(id, color)` | lo dibuja relleno; después de `ui.clear` |
| `fisica.limpia()` | quita todos los cuerpos |

## 10. Referencia de módulos

**Calendario.** `import calendario as cal` (fechas), `calendarios` (chino, hebreo, islámico, lunas, eclipses...), `cal_datos` (todo lo de un día en un diccionario), `cal_sol`, `cal_horas`, `cal_festivos` (Málaga, escritos a mano), `cal_curio` y `cal_agenda` (citas e `.ics`). Ejemplos en `example/calendario/`.

**Rutas.** `import path`: `unir(a, b)`, `nombre(r)`, `carpeta(r)`, `extension(r)`, `sin_extension(r)`, `con_extension(r, "png")`, `absoluta(r)` y `partes(r)`. Admite `\` y `/` y devuelve `/`.

**Azar.** `import azar`: `semilla(n)`, `entero(a, b)` (los dos incluidos), `decimal()`, `moneda()`, `barajar_int(xs)`, `barajar_texto(xs)`, `orden(n)`, `elegir_int(xs)` y `elegir_texto(xs)`. Con la misma semilla sale lo mismo. No vale para contraseñas.

**Decimal.** `import decimal`: cálculos exactos para dinero. Ver «decimal (cálculos exactos)» más abajo.

**Huellas y zip.** `import hash`: `sha256`, `md5`, `crc32` de un texto, y `sha256_archivo`… de un archivo. `import zip`: `crear(destino, rutas)`, `lista(z)`, `leer(z, nombre)` y `extraer(z, carpeta)`, que sobrescribe. Las dos funcionan solo en `spk`, no en las salidas TS, JS, HTML ni Kotlin.

**Ajustes y colecciones.** `import config` lee y guarda `.ini` como `{"seccion.nombre": valor}`. `import coleccion as col` trae conjuntos (`conjunto`, `union`, `interseccion`, `diferencia`), `contar`, y `cola()`, `pila()`, `cola_num()`, `pila_num()` con `meter`, `sacar`, `vacia` y `largo`.

Los tipos de la izquierda son los argumentos; `→` indica lo que devuelve.

### math
`PI TAU E` · `sqrt abs floor ceil round trunc cbrt exp log ln log2 log10 sin cos tan asin acos atan sinh cosh tanh (float) → float` · `pow atan2 min max hypot (float, float) → float` · `lerp(a, b, t) → float` · `imin imax ipow gcd (int, int) → int` · `abs_i(int) → int`

### text
- Formato: `pad_left pad_right center (s, ancho, relleno)`, `fixed(x, decimales)`, `format(plantilla, [valores])` (cada `{}` se sustituye)
- Buscar: `count(s, sub)`, `index_of(s, sub, desde)`, `last_index_of(s, sub)`
- Cortar: `left right (s, n)`, `strip_prefix`, `strip_suffix`, `trim_left`, `trim_right`
- Cambiar: `replace_first(s, de, a)`, `reverse`, `capitalize`, `title`
- Partir: `lines(s)`, `words(s)`
- Comprobar: `is_int is_float is_blank is_alpha is_digit (s) → bool`
- Bases: `hex bin (int)`, `from_hex from_bin (s)`, `base64`, `from_base64`

### fs (archivos)
`read(ruta) → string` · `read_bytes(ruta, inicio, cuantos) → [int]` (bytes 0..255 por trozos; menos si se acaba el archivo) · `write(ruta, texto)` · `write_bytes(ruta, [int])` (bytes 0..255, se recortan) · `write_png(ruta, ancho, alto, [int])` (RGB, 3 bytes por píxel) · `append(ruta, texto)` · `exists is_dir (ruta) → bool` · `size(ruta) → int` · `remove mkdir (ruta)` · `lines list (ruta) → [string]`

### os
`args() → [string]` · `env(nombre)` · `has_env(nombre)` · `set_env(nombre, valor)` · `platform()` · `cwd()` · `chdir(ruta)` · `exit(codigo)` · `run(orden) → int` · `output(orden) → string`

Móvil: `gps_start() → bool` · `gps_next() → string` · `gps_stop()` · `vibrate(ms)` · `background(activo) → bool`

| | `#@kt-and` | `#@html` (navegador) | PC |
|---|---|---|---|
| `gps_*` | GPS del móvil | `navigator.geolocation` (necesita `https` o `localhost`) | `false` |
| `vibrate` | sí | donde haya `navigator.vibrate` (iPhone no) | nada |
| `background` | sigue con la pantalla apagada | `false` | `false` |

`gps_next()` devuelve `""` o un JSON `{"lat", "lon", "vel", "precision", "hora"}` (`vel` en m/s, `-1` si no se sabe; `hora` en segundos).
En Android `gps_start` y `background` piden el permiso y esperan la respuesta. `background(true)` muestra una notificación fija;
quitar la app de las recientes la cierra. Ejemplo: `example/caminata/prueba_fondo.sb`. Los permisos, en `docs/permisos_android.md`.
`spk` los añade según las llamadas; para lo que use la propia página: `#@perm gps vibrar` (también `camara`, `micro`).

### local_storage y session_storage
`import local_storage` · `import session_storage` — pares clave/valor de **texto**, como el `localStorage` y el `sessionStorage` del navegador. Los dos tienen las mismas funciones:

`get(clave) → string` (`""` si no existe) · `has(clave) → bool` · `set(clave, valor)` · `remove(clave)` · `clear()` · `keys() → [string]` (ordenadas)

```
import local_storage
local_storage.set("visitas", str(int(local_storage.get("visitas") + "0") + 1))
print("visitas:", local_storage.get("visitas"))
```

- En una página (`#@html`, `#@htv`) son los del navegador. Si el navegador no deja usarlos, viven en memoria.
- En `spk`, `bun` y `node`, `local_storage` se guarda en `spork_local_storage.json` (en la carpeta actual) y sigue ahí en la próxima ejecución. `session_storage` vive solo mientras corre el programa.
- Para números, convierte con `str()` y `int()`. En Kotlin no están disponibles.

### sql (SQLite)
`import sql` — bases de datos SQLite: un archivo por base, o `":memory:"` para una temporal.

`open(ruta) → int` · `close(db)` · `run(db, sentencias)` (una o varias, sin parámetros: `CREATE TABLE…`) · `exec(db, sentencia) → int` (filas afectadas) · `exec_with(db, sentencia, [valores]) → int` · `last_id(db) → int` · `query(db, sentencia) → string` · `query_with(db, sentencia, [valores]) → string`

```
import sql
import json
let db = sql.open("datos.db")
sql.run(db, "CREATE TABLE IF NOT EXISTS notas (id INTEGER PRIMARY KEY, texto TEXT)")
sql.exec_with(db, "INSERT INTO notas (texto) VALUES (?)", ["comprar pan"])
let filas = json.parse(sql.query(db, "SELECT id, texto FROM notas"))
for i in 0..json.len(filas) { print(json.to_int(filas[i]["id"]), json.to_str(filas[i]["texto"])) }
sql.close(db)
```

- Los valores van en `?` con una lista de textos (`exec_with`, `query_with`); SQLite los convierte al tipo de la columna. No pegues datos del usuario dentro de la sentencia.
- `query` devuelve las filas como JSON (un array de objetos, uno por fila), para leerlo con `json`. Los BLOB salen como `"<blob N bytes>"`.
- Funciona en `spk` (consola y ventana) y en las páginas que abre spk (`#@htv`, `#@htx` y `#@html` en ventana), siempre con el SQLite de spk. En una página las llamadas esperan solas. No hay SQLite en un navegador normal, en TypeScript/JavaScript con bun o node, ni en Kotlin.
- En una página, una ruta relativa cuelga de la carpeta desde la que se lanzó spk; usa una ruta completa si importa.

### time
`now() → float` (segundos desde 1970) · `millis()` · `clock()` (cronómetro) · `sleep(segundos)` · `local(t) utc(t) → [año, mes, día, hora, min, seg, díaSemana]` · `format(t, "%Y-%m-%d %H:%M:%S")` · `format_utc` · `make(año, mes, día, h, m, s)` · `make_utc`

### json
- `parse(texto)`, `read(ruta)`, `write(ruta, valor)`, `encode(valor)`, `pretty(valor)`, `of(valor)`
- Consultar: `j["clave"]`, `j[0]`, `kind len keys items (j)`, `has(j, clave)`, `get(j, clave)`
- Convertir: `to_str to_int to_float to_bool (j)`
- Crear copias modificadas: `set(j, clave, valor)`, `push(j, valor)`

```sb
import json

let j = json.parse("{\"nombre\": \"Ana\", \"edad\": 31}")
print(json.to_str(j["nombre"]), json.to_int(j["edad"]))
print(json.encode({"a": 1}))
```

### net
- HTTP: `get(url)`, `get_h(url, cabecera)`, `post(url, cuerpo, tipo)`, `status(url)`, `download(url, ruta)`, `encode(texto)`, `timeout(segundos)`
- En una página (HTML, `.htv`) solo hay `get`, `download` y las del cliente WebSocket (no las del servidor); ver §14
- WebSocket: `ws_connect(url)`, `ws_send(c, texto)`, `ws_recv(c)` (un mensaje entero; `""` si se cerró), `ws_ready(c, ms)`, `ws_open(c)`, `ws_close(c)`. Valen en `spk` y en páginas (HTML, `.htv`, `.htx`)
- Servidor WebSocket (solo en `spk`): `ws_listen(puerto)`, `ws_ready(servidor, ms)` (¿llama alguien?), `ws_accept(servidor)`, `ws_port(servidor)`; cada cliente se usa con `ws_send`, `ws_recv`, `ws_ready`, `ws_open` y `ws_close`
- TCP: `connect(host, puerto)`, `listen(puerto)`, `accept(servidor)`, `send(c, texto)`, `recv(c, max)`, `recv_line(c)`, `send_bytes`, `recv_bytes`, `eof(c)`, `ready(h, ms)`, `conn_timeout(c, ms)`, `port(h)`, `peer(c)`, `close(h)`

```sb
// cliente: recibe mensajes hasta que el servidor cierre
import net

let c = net.ws_connect("ws://localhost:3001/ws/sensing")
net.ws_send(c, "hola")
while net.ws_open(c) {
    if net.ws_ready(c, 100) { print(net.ws_recv(c)) }
}
net.ws_close(c)
```

```sb
// servidor de eco para varios clientes a la vez
import net

let srv = net.ws_listen(3001)
var [int] clientes = []
while true {
    if net.ws_ready(srv, 10) { push(clientes, net.ws_accept(srv)) }
    var [int] vivos = []
    for c in clientes {
        while net.ws_ready(c, 0) {
            let m = net.ws_recv(c)
            try { net.ws_send(c, "eco: " + m) } catch e { }
        }
        if net.ws_open(c) { push(vivos, c) } else { net.ws_close(c) }
    }
    clientes = vivos
}
```

- En un programa con ventana usa `ws_ready(c, 0)` antes de leer, para no parar el dibujo.
- El servidor escucha en toda la red local y sin contraseña; solo `ws://`.

### re (expresiones regulares)
El patrón va primero: `is_match pos find (patron, s)`, `groups`, `find_all`, `replace replace_first (patron, s, por)`, `split(patron, s)`, `escape(s)`

### evt (temporizadores y eventos)
`after(ms, f)` · `every(ms, f)` · `on_accept(servidor, f)` · `on_readable(c, f)` · `cancel(id)` · `run()` · `stop()` · `pending()`

```sb
import evt

evt.after(100, fn() => print("100 ms después"))
evt.run()
```

### csv
`parse(texto) → [[string]]` · `read(ruta)` · `write(ruta, filas)` · `encode(filas)` · con otro separador: `parse_sep read_sep encode_sep write_sep` · `quote(v, sep)` · `records(filas)`

### xml
`parse(texto) read(ruta) → json` · `name children text (e)` · `attr(e, clave)` · `has_attr` · `child(e, nombre)` · `find_all(e, nombre)` · `element(nombre, texto)` · `set_attr` · `add(e, hijo)` · `encode pretty (e)` · `write(ruta, e)`

### Cálculo
- **stats**: `sum mean variance stddev smallest largest median (xs)`, `sorted(xs)`, `corr(xs, ys)`
- **mat** (matrices en `[float]`): `zeros identity from_flat`, `rows cols at get set`, `add sub mul scale transpose`, `det inv solve`; con vectores `[float]` normales, `dot(a, b)` y `cross(a, b)`
- **calc**: `linspace cumsum trapz simpson derivative interp`, `poly_eval poly_deriv poly_integ newton_poly bisect_poly`, y con funciones `sample integrate slope root_bisect root_newton minimize`
- **complex**: `make(re, im)`, `from_polar`, `add sub mul div scale conj`, `magnitude arg exp root powi show`
- **sdr** (radio por software y señal): `fir_decim cfir_decim cic_decim mix fm_demod am_demod fft power_db`, `lowpass_taps ssb_taps`, `u8_to_iq zeros`; ver abajo
- **numspk** (listas y matrices al estilo NumPy): ver abajo

### decimal (cálculos exactos)

`float` no puede guardar exactamente `0.1`, así que `0.1 + 0.2 == 0.3` da `false` (aunque `print` muestre `0.3`). `import decimal` trabaja con **4 decimales fijos** y es para dinero: precios, IVA, facturas y saldos.

```sb
import decimal

let precio = decimal.nuevo("19.99")
let total = precio.veces(3).por(decimal.nuevo("1.21"))
print(total.texto())        // 72.5637
print(total.fijo(2))        // 72.56

let a = decimal.nuevo("0.1"), b = decimal.nuevo("0,2")
print(a.mas(b).igual(decimal.nuevo("0.3")))     // true
```

No hay nada automático: un número es `float` salvo que lo crees con `decimal`. **Dinero, `decimal`; medidas, física, gráficos, estadística o números muy grandes o muy pequeños, `float`.**

| Crear | |
|---|---|
| `decimal.nuevo("19.99")` | desde un texto, con punto o coma, sin separador de miles |
| `decimal.entero(n)` | desde un `int` |
| `decimal.de_float(x)` | desde un `float`, al valor de 4 decimales más cercano |
| `decimal.suma(lista)` | suma una lista de `decimal.Decimal` |
| `decimal.tasa("0.0325")` | un tipo o cambio, con 8 decimales (`decimal.Tasa`) |

| Método | |
|---|---|
| `mas(b) menos(b) por(b) entre(b)` | las cuatro operaciones |
| `veces(n)` | multiplica por un `int` |
| `neg() absoluto()` | signo |
| `igual(b) menor(b) mayor(b) cero()` | comparar |
| `redondea(n)` | a `n` decimales (0 a 4) |
| `redondea_par(n)` | redondeo bancario: la mitad justa va a la cifra par |
| `reparte(partes)` | divide en partes de céntimos que suman justo el total |
| `formato(n)` | como se escribe en España: `"1.234.567,89"` |
| `por_tasa(t) entre_tasa(t)` | multiplicar o dividir por una `Tasa` |
| `decimal.cuota(capital, anual, meses)` | cuota fija mensual de un préstamo, al céntimo |
| `decimal.cuadro(capital, anual, meses)` | cuadro de amortización, una lista de `decimal.Plazo` |
| `texto()` | al menos 2 decimales y hasta 4: `"24.00"`, `"24.1879"` |
| `fijo(n)` | redondeado, con `n` decimales justos |
| `a_float() a_int()` | convertir (`a_int` quita los decimales) |

- El tipo es `decimal.Decimal`. No hay `+ - * /` entre decimales y, para verlos, se usa `texto()` o `fijo(n)`.
- Sumar y restar es exacto. Multiplicar, dividir y redondear van al más cercano (la mitad, alejándose del cero): `1 / 3` da `0.3333`.
- Llega hasta unos 922 billones. Si se pasa, o se divide entre cero, da error.
- Con `#@int53`, en JavaScript el límite baja a unos 900.000 millones.
- Ejemplo: `example/decimal.sb`.

#### Banca: intereses, cambios y cuotas

`Tasa` guarda 8 decimales (hasta 92.233.720.368) y el importe sigue con 4. Sus métodos son `mas menos veces(n) entre(n) igual menor mayor texto a_float`; `entre(12)` pasa de anual a mensual.

```sb
import decimal

let mensual = decimal.tasa("0.0325").entre(12)                 // 0.00270833
let interes = decimal.entero(150000).por_tasa(mensual)
print(interes.formato(2))                                      // 406,25
for cuota in decimal.entero(100).reparte(3) { print(cuota.formato(2)) }   // 33,34  33,33  33,33
```

**Potencias y préstamos.** `Tasa` tiene también `por(t)` y `potencia(n)` (`n` puede ser negativo). Se calcula con 24 decimales y se redondea a 8 al final. `decimal.cuota` usa el sistema francés (cuota fija) con el tipo anual dividido entre 12, sin redondear por el camino; no incluye comisiones ni seguros.

```sb
import decimal

print(decimal.tasa("1.03").potencia(10).texto())                                   // 1.34391638
print(decimal.cuota(decimal.entero(150000), decimal.tasa("0.0325"), 360).formato(2))  // 652,81
```

**Cuadro de amortización.** Cada `Plazo` tiene `mes`, `cuota`, `interes`, `capital` (lo devuelto ese mes) y `pendiente`. El interés de cada mes se redondea al céntimo y el último mes se ajusta para dejar el pendiente a cero, así que su cuota puede variar en unos céntimos.

```sb
import decimal

for p in decimal.cuadro(decimal.entero(1000), decimal.tasa("0.12"), 3) {
    print(p.mes, p.cuota.formato(2), p.interes.formato(2), p.capital.formato(2), p.pendiente.formato(2))
}
// 1 340,02 10,00 330,02 669,98
// 2 340,02 6,70 333,32 336,66
// 3 340,03 3,37 336,66 0,00
```

- `redondea_par` se aplica sobre el resultado ya guardado con 4 decimales.
- `reparte` da los céntimos que sobran a las primeras partes, y pide un importe sin fracciones de céntimo.

### numspk (listas y matrices al estilo NumPy)

`import numspk as np`. Trabaja con listas `[float]` y con `Matriz { filas, cols, d }` (datos por filas).

| Para | Funciones |
|---|---|
| Crear | `ceros(n) unos(n) lleno(n, v) rango(n) linspace(a, b, n)` |
| Elemento a elemento | `suma resta por entre (a, b)`, `mas escala (a, x)`, `raiz cuadrado absoluto seno coseno exponencial (a)` |
| Sin crear listas nuevas | las mismas acabadas en `_en`, con la lista de destino al final: `np.suma_en(a, b, r)` |
| Resumen | `total punto media desviacion maximo minimo posmax posmin acumulada` |
| Filtrar | `mayores menores (a, x)`, `cuenta(m)`, `filtra(a, m)`, `donde(m, a, b)`, `ordena(a)` |
| Matrices | `matriz(filas, cols, datos) ceros_m identidad elem(m, i, j) traspuesta matmul` |
| Por filas | `sumas_filas medias_filas maximos_filas minimos_filas (m)` |
| Por columnas | `sumas_cols medias_cols maximos_cols minimos_cols (m)` |

```sb
import numspk as np

let m = np.matriz(2, 3, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
print(np.sumas_filas(m))      // [6.0, 15.0]
print(np.medias_cols(m))      // [2.5, 3.5, 4.5]
```

### panda (tablas al estilo pandas)

`import panda`. Lee CSV (separado por `,` `;` o tabulador), filtra, ordena, agrupa y une tablas. Admite decimales con coma o punto, y cada operación devuelve una tabla nueva.

| Para | Métodos |
|---|---|
| Crear | `panda.leer(ruta)`, `panda.de_filas([[cabecera...], [fila...]])` |
| Mirar | `n() filas() col(c) nums(c) elegir([c, ...]) cabeza(n)` |
| Filtrar y ordenar | `donde(c, op, valor)` (`== != > >= < <= contiene`), `ordenar(c) ordenar_desc(c)` |
| Calcular | `calcular(nueva, a, op, b)`, `suma media maximo minimo (c)`, `suma_dec(c)` (exacta, para dinero) |
| Agrupar y unir | `agrupar(por, c, que)` (`suma suma_dec media cuenta max min`), `unir(otra, c) unir_izq(otra, c)` |
| Sacar | `mostrar() mostrar_n(tope) guardar(ruta)` |

Ejemplo en `example/demo_panda.sb`.

### plt (gráficas al estilo matplotlib)

Lleva Chart.js dentro: no necesita internet. `show()` abre una ventana y espera, así que va al final del programa.

```
import plt

fn main() {
    let x = [1.0, 2.0, 3.0]
    plt.plot(x, [4.0, 9.0, 1.0])
    plt.label("ventas")
    plt.estilo("r--o")
    plt.title("Mi gráfica")
    plt.show()
}
```

- Series: `plot plot_cat scatter scatter_canvas bar barh step hist(datos, cajas) pie fill_between errorbar boxplot violinplot stackplot quiver imshow contourf contour`.
- La última serie se cambia con `label color estilo linewidth alpha cmap` (no hay argumentos con nombre).
- Adornos: `title suptitle xlabel ylabel legend grid(true) xlim ylim xticks yticks xscale yscale axhline axvline text annotate twinx`.
- Varias gráficas: `subplot(filas, columnas, n)` o `figure()`. `style("ggplot")`, también `dark_background` y `seaborn`. `clf()` borra todo.
- `savefig("g.html")` guarda la página; el PNG se baja con el botón de cada gráfica.
- No hay `animation`.
- Con `panda`: `plt.bar(t.col("familia"), t.nums("importe"))` (ver `example/plot/demo_plt_panda.sb`).
- Destinos: intérprete, JIT y Rust abren la ventana. En JavaScript (`spk js`, con node) y en Kotlin de PC (`#@kt`) `show()` abre la página en el navegador y el programa termina. En Android (`#@kt-and`) se abre en la propia app (si el proyecto ya existía, borra su `MainActivity.kt` para que se regenere; ahí el botón PNG puede no bajar nada). No funciona con `compose` ni con `spk html`.

### adsb (decodificar aviones desde un SDR)

`import adsb`. Decodifica ADS-B (1090 MHz) a partir de muestras I/Q de 8 bits a 2 millones por segundo, o de mensajes en hexadecimal: `adsb.mensaje_hex(hex, time.millis())` y `adsb.json_aviones(time.millis())`. Ejemplo sin antena en `example/demo_adsb.sb`.

### aviones y mapa (radar sobre OpenStreetMap)

`import aviones`: `aviones.leer(lat, lon, millas)` devuelve los aviones cercanos (`id nombre lat lon rumbo altura`), desde dump1090/readsb si está en marcha y si no desde internet. `aviones.fuente()` dice de dónde salieron.

`import mapa`: mapas de OpenStreetMap en páginas `#@htv` / `#@html`. El programa principal carga Leaflet; después `mapa.inicia(lat, lon, zoom)`, `noche marca icono circulo onda quita caducan`. Ejemplo completo en `example/radar.sb`.

### sdr (señal digital y radio por software)

Filtros, decimación, mezclador, demoduladores y FFT para un receptor SDR (RTL-SDR, audio, instrumentación). Está pensado para trabajar a millones de muestras por segundo: los núcleos de cálculo van con `@fast` y escriben en buffers que reservas tú una sola vez.

```sb
import sdr
```

**Convenciones**
- La señal I/Q va en **dos arrays** `[float]` (`i` y `q`). Las frecuencias son **fracciones de la tasa de muestreo** (ciclos por muestra): 0.125 = fs/8, y 0.5 es el máximo.
- Las funciones que producen señal escriben en un array de salida `ref` que pasas ya creado (`sdr.zeros(n)`), y devuelven cuántas muestras escribieron. No se reserva memoria por bloque.
- `n` es cuántas muestras usar del array, así que un buffer grande sirve para bloques de cualquier tamaño.
- Los filtros y demoduladores con memoria llevan un **estado** (un array que creas una vez por canal: I y Q llevan cada uno el suyo). Con él un bloque continúa exactamente donde acabó el anterior, sea cual sea el tamaño de los bloques.
- Los argumentos `ref` tienen que ser variables `var`. Los tamaños mal puestos dan un error normal (`sdr.fir_decim: out es demasiado corto`) que se puede capturar con `try`; no escriben fuera del array.

| Función | Qué hace |
|---|---|
| `zeros(n) → [float]` | array de n ceros (buffers y estados) |
| `u8_to_iq(raw, n, i, q)` | bytes del RTL-SDR (`[int]` 0..255, I,Q,I,Q…) a floats en [-1, 1) |
| `hann hamming blackman (n) → [float]` · `window_apply(x, w, n)` | ventanas; `x[k] *= w[k]` |
| `lowpass_taps(ntaps, cutoff) → [float]` | paso bajo de seno cardinal con ventana Blackman, ganancia 1 en continua; `0 < cutoff < 0.5` |
| `ssb_taps(ntaps, f_lo, f_hi, usb, hi, hq)` | taps complejos de banda lateral (USB si `usb`, LSB si no); `hi` y `hq` con `ntaps` elementos |
| `fir_state(ntaps) → [float]` | estado de un FIR |
| `fir_decim(taps, st, x, n, d, out) → int` | FIR real con decimación entre `d` (`d = 1` no decima); caben `(n + d - 1) / d` salidas |
| `cfir_decim(hi, hq, sti, stq, xi, xq, n, d, oi, oq) → int` | FIR complejo sobre I/Q (SSB); `sti` y `stq` son `fir_state(ntaps)` |
| `cic_state(stages) → [float]` · `cic_decim(st, x, n, r, stages, out) → int` | decimador CIC entre `r`, ganancia 1; salen como mucho `n / r + 1` |
| `mix(i, q, n, freq, phase) → float` | multiplica I/Q por `e^(j·2π·(phase + freq·k))` en el sitio; devuelve la fase final para el bloque siguiente |
| `fm_demod(i, q, n, out, st)` | FM: ángulo entre muestras / π, en [-1, 1]; `st = zeros(2)` |
| `am_demod(i, q, n, out)` | AM: envolvente `√(i² + q²)` |
| `fft_init(n)` · `fft(re, im)` | FFT de n puntos (potencia de 2) en el sitio; un tono de amplitud 1 da un pico de n/2 |
| `power_db(re, im, n, out)` · `fft_shift(x, n)` | `10·log10(re² + im²)` para el waterfall; la frecuencia 0 pasa al centro |

`fft_init` guarda las tablas del último tamaño pedido; vuelve a llamarla si cambias de tamaño.

**Receptor de FM (el esquema completo está en `tools/bench_sdr/sdr_cadena.sb`)**

```sb
import sdr

var n = 240000                                  // 0,1 s a 2,4 MSPS
var [float] i0 = sdr.zeros(n)
var [float] q0 = sdr.zeros(n)
var [float] i1 = sdr.zeros(n / 8 + 1)           // tras el CIC: 300 kS/s
var [float] q1 = sdr.zeros(n / 8 + 1)
var [float] i2 = sdr.zeros(n / 16 + 1)          // tras el FIR: 150 kS/s
var [float] q2 = sdr.zeros(n / 16 + 1)
var [float] audio = sdr.zeros(n / 16 + 1)
var [float] cicI = sdr.cic_state(3)
var [float] cicQ = sdr.cic_state(3)
var taps = sdr.lowpass_taps(65, 0.2)
var [float] fI = sdr.fir_state(65)
var [float] fQ = sdr.fir_state(65)
var [float] fm = sdr.zeros(2)
var fase = 0.0

fn bloque([int] raw) -> int {                   // raw: 2·n bytes del RTL-SDR
    sdr.u8_to_iq(raw, n, i0, q0)
    fase = sdr.mix(i0, q0, n, -0.125, fase)     // la emisora estaba a +300 kHz: bajarla a 0
    var c1 = sdr.cic_decim(cicI, i0, n, 8, 3, i1)
    sdr.cic_decim(cicQ, q0, n, 8, 3, q1)
    var c2 = sdr.fir_decim(taps, fI, i1, c1, 2, i2)
    sdr.fir_decim(taps, fQ, q1, c1, 2, q2)
    sdr.fm_demod(i2, q2, c2, audio, fm)
    return c2                                   // muestras de audio en `audio[0..c2]`
}
```

**SSB.** Filtra con `ssb_taps` + `cfir_decim`; el audio es la parte real de la salida (`oi`):

```sb
var hi = sdr.zeros(201)
var hq = sdr.zeros(201)
sdr.ssb_taps(201, 0.01, 0.1, true, hi, hq)      // USB, de 0,01·fs a 0,1·fs; false para LSB
var [float] sI = sdr.fir_state(201)
var [float] sQ = sdr.fir_state(201)
var c = sdr.cfir_decim(hi, hq, sI, sQ, xi, xq, n, 4, oi, oq)   // oi[0..c] es el audio
```
Antes hay que dejar la portadora en 0 con `mix`.

**Velocidad** (JIT de `spk` de escritorio, un solo hilo): la cadena FM de arriba, con 100 FFT de 4096 por segundo para el waterfall, procesa 1 s de señal a 2,4 MSPS en unos 43 ms (unas 23 veces el tiempo real). Por piezas, por cada segundo de señal a 2,4 MSPS: un FIR de 64 taps sobre I y Q, 173 ms sin decimar y 17 ms decimando entre 10; una FFT de 4096 puntos, unos 42 µs. Los núcleos van sin comprobar límites, por eso solo se llega a esas cifras con el JIT: `spk interp` tarda unos 5,4 s en la misma cadena (0,19 veces el tiempo real), así que sirve para probar y no para recibir. En las salidas JavaScript (`#@html`) el módulo funciona, pero no se ha medido su velocidad.

**De dónde salen los datos**

*En vivo, con `rtl_tcp`* (el servidor que acompaña a las herramientas del RTL-SDR; se arranca aparte con `rtl_tcp -a 127.0.0.1 -p 1234`). Da una cabecera de 12 bytes (`RTL0`, tipo de sintonizador, número de ganancias) y después los bytes I/Q sin parar. Las órdenes son 5 bytes: un código (1 = frecuencia, 2 = tasa de muestreo, 3 = modo de ganancia, 4 = ganancia) y un entero de 32 bits en big-endian. `net.recv_bytes` puede devolver menos de lo pedido, así que hay que acumular hasta tener el bloque:

```sb
import sdr
import net

fn orden(int c, int cmd, int p) {
    net.send_bytes(c, [cmd, (p / 16777216) % 256, (p / 65536) % 256, (p / 256) % 256, p % 256])
}

fn leer(int c, int nbytes, ref [int] raw) {             // llena raw con exactamente nbytes
    var got = 0
    while got < nbytes {
        for b in net.recv_bytes(c, nbytes - got) {
            raw[got] = b
            got += 1
        }
    }
}

var c = net.connect("127.0.0.1", 1234)
var cab = []
while len(cab) < 12 { for b in net.recv_bytes(c, 12 - len(cab)) { push(cab, b) } }
orden(c, 2, 2400000)        // 2,4 MSPS
orden(c, 1, 100000000)      // sintonizar 100 MHz
orden(c, 3, 0)              // ganancia automática
// y por cada bloque: leer(c, 2 * n, raw); sdr.u8_to_iq(raw, n, i0, q0); ...
```

Está probado de punta a punta contra `tools/bench_sdr/falso_rtl_tcp.sb`, que imita el protocolo (arráncalo en una terminal y `receptor_rtl_tcp.sb` en otra): recibe y procesa 3 s de señal en unos 165 ms. **No se ha probado con una radio real.**

*Una grabación* hecha con `rtl_sdr` (archivo de bytes I,Q,I,Q…): se lee por trozos con `fs.read_bytes(ruta, inicio, 2 * n)` y cada trozo se pasa a `sdr.u8_to_iq`. No leas el archivo entero: cada byte ocupa 8 en un `[int]`, y 1 s a 2,4 MSPS son unos 38 MB.

**Notas**
- El CIC trabaja en coma flotante: en emisiones de muchas horas el error de los integradores crece muy despacio; para eso, vuelve a crear el estado de vez en cuando.
- Las primeras salidas de un filtro con estado recién creado incluyen el transitorio (la historia empieza a cero).
- Las funciones acabadas en `_k` son los núcleos `@fast` internos: usa siempre las que no llevan el sufijo, que comprueban los tamaños.
- En `#@kt` (Kotlin) `sdr`, `ref` y `fs.read_bytes` funcionan y dan las mismas salidas que el intérprete (los 31 controles de `sdr_prueba` coinciden). El emisor guarda los `[float]` y `[int]` en `DoubleArray`/`LongArray` (sin cajas) sin que cambies nada en tu código; `@fast` se ignora. La cadena FM completa tarda unos 205 ms por segundo de señal a 2,4 MSPS (medida en un PC, con la JVM recién arrancada), frente a 44 ms del JIT. En un móvil, mídelo.
- Las pruebas están en `example/sdr/sdr_prueba.sb` (señales de respuesta conocida, FFT contra la DFT directa y continuidad entre bloques).

### Hardware y juegos 3D
- **serial**: `list open(puerto, baudios) close read read_line write read_bytes write_bytes available eof timeout ready set_dtr set_rts`
- **wifi**: `scan() current() connect(ssid, clave) disconnect()`
- **spk3d**: guiones para Spk3d (`#@spk3d`).

## 11. Ventanas y dibujo

```sb
import ui

fn main() {
    ui.window("Dibujo", 400, 300)
    var x = 20
    while true {
        ui.clear("black")
        ui.circle(x, 150, 20, "orange")
        ui.text(10, 20, "Flechas para mover", "white")
        if ui.key_down("left") { x -= 4 }
        if ui.key_down("right") { x += 4 }
        ui.wait(16)
    }
}
```

`ui.wait(ms)` muestra lo dibujado y atiende los eventos: **todo bucle de ventana necesita uno**.

| Dibujo | |
|---|---|
| `clear(color)` | borrar la ventana |
| `text(x, y, texto, color)` / `text_size(x, y, texto, tam, color)` | texto |
| `circle(x, y, radio, color)` | círculo relleno |
| `rect(x, y, ancho, alto, color)` | rectángulo |
| `line(x1, y1, x2, y2, color)` | línea |
| `image(ruta, x, y)` / `image_size(ruta, x, y, ancho, alto)` | imagen |
| `sprite(ruta, sx, sy, sw, sh, x, y, w, h)` | trozo de una hoja de sprites |
| `sprite_ex(..., grados, volteo)` | igual, girado o volteado |

| Entrada y sonido | |
|---|---|
| `key_down(tecla) → bool` | tecla pulsada (`"up" "down" "left" "right"`...) |
| `mouse_x()` / `mouse_y()` | ratón o dedo |
| `tone(hz, ms)` | pitido |
| `play_sound play_sound_loop (ruta)`, `play_sound_loop_volume(ruta, vol)`, `stop_sound()` | audio |

`theme("light")` o `theme("dark")` cambia el aspecto (claro u oscuro).

**Colores de acento.** `theme("verde")`, `theme("azul")`, `theme("ambar")` y `theme("azulado")` cambian el color de acento (deslizadores, interruptores, barras, foco) y dan un tono suave al fondo claro. Valen con el tema claro y con el oscuro, y se pueden cambiar en marcha; `theme("estandar")` vuelve al de siempre (violeta en claro, plata en oscuro). Para un color propio: `theme("primary:#4caf50")`. Si usas `ui.clear(color)`, ese fondo lo pintas tú: elige uno claro u oscuro a juego. Ejemplo mínimo: `example/temas/temas.sb`. En `--fltk` los acentos todavía no están.

### Estilo al modo p5.js (`draw`)

Primero se elige el estilo y luego se dibuja; el estilo se mantiene hasta que lo cambies.

```
import draw
import ui

ui.window("p5", 420, 200)
ui.clear("white")
draw.push()                        // guarda el estilo
draw.fill(230, 60, 60)             // relleno
draw.stroke(20)                    // borde (un número = gris)
draw.stroke_weight(4)              // grosor del borde
draw.rect(30, 50, 90, 90)          // x, y (esquina), ancho, alto
draw.pop()                         // recupera el estilo

draw.no_fill()
draw.circle(200, 95, 90)           // centro y DIÁMETRO
draw.no_stroke()
draw.fill(40, 180, 110, 200)       // el cuarto número es la opacidad (0..255)
draw.ellipse(320, 95, 100, 70)     // centro, ancho, alto
while true { ui.wait(50) }
```

| Función | Qué hace |
|---|---|
| `fill(gris)`, `fill(r, g, b)`, `fill(r, g, b, a)` | color de relleno |
| `stroke(gris)`, `stroke(r, g, b)`, `stroke(r, g, b, a)` | color del borde |
| `no_fill()`, `no_stroke()`, `stroke_weight(n)` | sin relleno, sin borde, grosor |
| `push()`, `pop()` | guardar y recuperar el estilo |
| `rect`, `square(x, y, lado)`, `ellipse`, `circle`, `line` | figuras (solo en `draw` está `square`) |

Al empezar: relleno blanco, borde negro, grosor 1. Las coordenadas son enteros.

`ui` tiene las mismas funciones de estilo y comparte el estilo con `draw`. En `ui`, las figuras **sin color** usan el estilo (`ui.rect(x, y, w, h)`, `ui.circle(x, y, radio)`, `ui.line(x1, y1, x2, y2)`, `ui.ellipse(x, y, w, h)`) y **con color** siguen como siempre. Ojo: `ui.circle` recibe el radio y `draw.circle` el diámetro, como en p5.js.

El ejemplo completo está en `example/ui/dibujo_p5.sb`.

### Fotos, música y vídeos

Desde la línea de órdenes: `spk foto.jpg`, `spk cancion.mp3`, `spk video.mp4`.

Desde un programa:

```
import ui
ui.window("Álbum", 800, 600)
ui.media("portada.png", 20, 20, 320, 240)   // en un hueco: x, y, ancho, alto
ui.media("tema.mp3", 20, 280, 320, 80)      // reproductor con sus botones
while true { ui.wait(50) }
```

- `ui.open(ruta)` ocupa toda la ventana y la abre si no la había.
- `ui.close_media()` los quita y deja de sonar.
- En `ispk`: `ui.open("foto.jpg")` o `.abrir C:\fotos\foto.jpg`.
- Las rutas valen tal cual, junto al programa o en `assets/`.
- Fotos: png, jpg, gif, webp, bmp, svg. Música: mp3, wav, ogg, opus, m4a, aac, flac. Vídeo: mp4, m4v, webm, ogv, mov, mkv. Que un vídeo se vea depende de los códecs de la ventana (H.264 y VP8/VP9 suelen ir).
- En `#@html` las rutas son las de la página: los archivos de `assets/`, `img/`, `sound/` y `snd/` se copian; el resto hay que copiarlo a mano.

### Cámara y micrófono

```
import ui
ui.window("Cámara", 640, 520)
let cam = ui.camera(0, 0, 640, 480)
let mic = ui.mic(10, 490, 620, 20)
while true {
    if ui.value(mic) > 50 { print("¡Ruido!") }
    ui.wait(100)
}
```

- `ui.camera(x, y, ancho, alto)` muestra la cámara frontal; `ui.camera_back(...)` la trasera. `ui.value(id)` vale 1 cuando ya se ve.
- `ui.mic(x, y, ancho, alto)` dibuja una barra con el volumen; `ui.value(id)` lo da de 0 a 100.
- `ui.camera_stop(id)` y `ui.mic_stop(id)` los apagan.
- La primera vez puede salir un aviso pidiendo permiso. En una página web hace falta `https` o `localhost`.
- No graban: solo ven y miden.

**Tu propio vúmetro.** `ui.mic` pinta una barra verde: cada 80 ms mide el volumen del micrófono y la ensancha. Si quieres otro dibujo, esconde esa barra y pinta con `ui.value(mic)`:

```
import ui

ui.window("Vúmetro", 640, 560)
let cam = ui.camera(0, 0, 640, 480)
let mic = ui.mic(0, 0, 10, 10)
ui.prop(mic, "visible", "false")   // escondemos la barra de serie
ui.theme("primary:#4caf50")         // color de acento de los botones y controles

while true {
    let nivel = ui.value(mic)      // de 0 a 100
    ui.clear("black")
    var i = 0
    while i < 20 {
        var color = "#333333"      // led apagado
        if nivel > i * 5 {
            color = "lime"
            if i >= 12 { color = "yellow" }
            if i >= 17 { color = "red" }
        }
        ui.rect(12 + i * 31, 500, 26, 40, color)
        i = i + 1
    }
    ui.wait(50)
}
```

### Tamaño de la ventana y modo SVG

En `spk run`, HTML, `.htv` y Kotlin. Todos usan el mismo motor de ventana (`ts/ui_web.js`):

- Al estirar la ventana abierta con spk o Kotlin, todo crece sin deformarse. En un navegador normal no se agranda; solo se encoge si no cabe.
- Con `col`, `row` o `grid` no se agranda: la ventana se adapta, como se explica en «Diseño automático».
- El color de `ui.clear` cubre también el margen que sobre.
- El lienzo se redibuja con más resolución al agrandar. Las imágenes pequeñas se ven suaves.
- Si algo falla en `spk run`, la ventana anterior sigue disponible con `set SPK_VENTANA_ANTIGUA=1` (en PowerShell, `$env:SPK_VENTANA_ANTIGUA=1`).

Añade `svg` para dibujar en vectorial en vez de en un lienzo:

```sb
ui.window("Málaga Clima", 420, 440, svg)
```

```
window "Málaga Clima" 420 440 svg
```

El programa no cambia: las mismas funciones de dibujo sirven. Úsalo en pantallas de aplicación; en juegos con muchos elementos es más rápido el lienzo (sin `svg`).

### Tipo de letra y texto centrado

```sb
import ui

ui.window("Letras", 420, 220)
ui.font("Segoe UI")
let b = ui.button(140, 150, 140, 36, "Aceptar")
b.BackColor = "#0d47a1"
b.ForeColor = "white"
b.FontSize = 18
while true {
    ui.clear("#B3E5FC")
    ui.text_center(60, "Título centrado", 32, "#0d47a1")
    ui.text_center(100, "y un subtítulo", 18, "#0d47a1")
    ui.wait(100)
}
```

- `ui.font(nombre)` cambia la letra del texto que se dibuje a partir de ahí y la de los controles. Si el equipo no tiene esa letra, se usa la monoespaciada. `ui.font("")` vuelve a la normal.
- `ui.text_center(y, texto, tam, color)` centra la línea a lo ancho de la ventana, con cualquier letra.
- `ui.font` y `ui.text_center` funcionan en la ventana normal, HTML y Kotlin.

### Columna automática (sin `x`, `y`)

```sb
import ui

ui.window("Columna", 420, 300)
let boton = ui.button(0, 0, 140, 36, "Aceptar")
var veces = 0
while true {
    if ui.clicked(boton) { veces++ }
    ui.clear("white")
    ui.stack(10)
    ui.add_text("Título", 32, "black")
    ui.add_text("pulsado #{veces}", 18, "black")
    ui.add_space(12)
    ui.add(boton)
    ui.stack_end()
    ui.wait(100)
}
```

Entre `ui.stack(separación)` y `ui.stack_end()` los elementos se apilan en el orden en que se escriben, y la columna entera queda centrada en la ventana. No hace falta `center`.

| Función | Añade |
|---|---|
| `add_text(texto, tam, color)` | una línea centrada; si no cabe, se parte por palabras |
| `add_image(ruta, ancho, alto)` | una imagen; las que van seguidas comparten fila |
| `add_space(alto)` | un hueco |
| `add(control)` | un control ya creado (créalo fuera del bucle, con `x` e `y` a 0) |

Si la columna es más alta que la ventana, lo de abajo se corta: no hay desplazamiento. Funciona en la ventana normal, HTML y Kotlin.

### Controles

Cada función devuelve un número que identifica el control:

```sb
import ui

ui.window("Saludo", 320, 200)
let caja = ui.textbox(16, 16, 200, 30)
let boton = ui.button(16, 56, 100, 36, "Saludar")
let msg = ui.label(16, 104, 280, 24, "")
while true {
    if ui.clicked(boton) { ui.set_text(msg, "Hola " + ui.get_text(caja)) }
    ui.wait(20)
}
```

`button textbox textarea label checkbox select slider` · `set_text get_text clicked checked value`

En `select` las opciones van en un texto separado por `|`; `slider` recibe además `minimo, maximo, valor`.

### Diseño automático

Dentro de `col`, `row` o `grid` las posiciones se ignoran y la ventana se adapta al redimensionarla (solo WebView):

```sb
import ui

ui.window("Registro", 400, 240)
ui.col(10)
    ui.label(0, 0, 0, 0, "Nombre")
    let nombre = ui.textbox(0, 0, 0, 0)
    ui.row(8)
        let ok = ui.button(0, 0, 100, 0, "Guardar")
    ui.end()
ui.end()
while true { ui.wait(50) }
```

### Tu propia página HTML

`ui.web("pagina.htv", "Título", ancho, alto)` abre tu HTML; `ui.js(codigo)` ejecuta JavaScript en él y `ui.web_next()` lee lo que la página manda con `spork.send(nombre, datos)`.

#### En Android (`#@kt-and`)

La ventana la pone **spkui** (`libspkui.so`), no un WebView propio: la página se sirve en `http://127.0.0.1` y `fetch` no tiene CORS (`XMLHttpRequest` sí). `spk` busca las `.so` en `SPKUI_ANDROID`, en `android-libs/` junto a `spk` o en la carpeta del código. Con `compose` no se usa.

`ui.web`, `ui.js` y `ui.web_next` funcionan en `#@kt-and` (WebView). La página y sus archivos van en la carpeta `assets/`, junto al `.sb`, y se meten en el APK:

```
#@kt-and
import ui

ui.web("assets/juego/index.html", "Mi juego", 800, 450)
```

- Páginas `.html`, o `.htv`/`.htx` de HTML normal (estas también pueden estar junto al `.sb`), con rutas relativas (módulos ES, `fetch`, imágenes y sonidos).
- Se abre a pantalla completa, sin que se apague la pantalla; apaisada si el ancho es mayor que el alto.
- `window.spork.send(nombre, datos)` llega a `ui.web_next()`. Si la página lo usa nada más cargar, hazlo dentro del evento `load`.
- La página puede conectar con un servidor de tu wifi (`ws://IP-DEL-PC:8080`): los proyectos con `ui.web` permiten tráfico sin cifrar.
- `ui.web_serve("assets/juego", 8080)` hace del móvil el servidor: cualquiera en su wifi abre `http://IP:8080` en el navegador y juega sin instalar
  nada. Sirve esa carpeta (HTTP) y reenvía mensajes por salas en `/ws` (WebSocket, mismo protocolo que `servidor.ts` de Spk3d). Devuelve
  `"IP:puerto"`, o `""` si el puerto está ocupado. Cualquiera en esa red puede conectarse mientras la app esté abierta.
- No está en `#@kt` (PC) ni en `#@kt-and compose`: dan un error al generar.

### Android con Jetpack Compose (experimental)

Con `#@kt-and compose` en la primera línea (`norun` para generar sin lanzar), el mismo programa pinta su ventana con Compose en lugar de un WebView.

Para probar sin emulador, `#@kt compose`: crea `<nombre>_compose/` (Compose para escritorio) y lo ejecuta con `gradle run`. Usa el mismo `SbUi.kt` que Android.

- Funciona: el modo formulario, los controles de `ui.*`, `col` / `row` / `grid`, `clear`, `text`, `circle`, `rect`, `line`, las figuras de `import draw`, el ratón y el tema claro, oscuro o `bg:color`.
- Todavía no: `ui.stack`, imágenes, sprites, sonido, teclado, `ui.font` y páginas propias. Usarlas da un error en el registro (`logcat`).
- El programa se detiene mientras la app está en segundo plano.

## 12. Modo formulario (estilo VB6 / Delphi)

Escribes los controles y los eventos; `spk` pone la ventana y el bucle. No se escribe `main`.

```sb
window "Contador" 320 260

label    Label1  "Pulsa el botón"      16 16 280 24
button   Button1 "Contar"              16 52
textbox  Edit1                         16 100
slider   Slider1 0..100 = 30           16 142
checkbox Check1  "Contar solo"         16 180
timer    Timer1  500 off

var n = 0

fn Button1_Click() { n += 1  Label1.Caption = "Van #{n}" }
fn Edit1_Change() { Label1.Caption = "Hola, " + Edit1.Text }
fn Slider1_Change() { Label1.Caption = "Slider: #{Slider1.Value}" }
fn Check1_Click() { Timer1.Enabled = Check1.Checked }
fn Timer1_Timer() { Button1_Click() }
```

- Primera línea: `window "Título" ancho alto [dark] [center] [svg] [acento]` (o `form`). El acento es `verde`, `azul`, `ambar`, `azulado` o `estandar`: `window "Login" 360 340 center azul`.
- `svg` (también `ui.window("Título", 420, 440, svg)`) dibuja en vectorial: texto y figuras nítidos a cualquier tamaño en HTML y Kotlin. Para juegos es mejor el lienzo normal (sin `svg`).
- Controles: `label button textbox textarea checkbox combo slider timer` (`edit`, `memo`, `check` y `select` también valen).
- Variantes: `h1` y `h2` (etiqueta grande en negrita), `radio` (casilla redonda; excluyentes entre sí, o por grupos con `radio R1 "A" 16 40 group color`: cada `group` es una elección independiente), `switch` (interruptor), `number` (cuadro de texto numérico) y `password` (cuadro que muestra puntos en lugar de lo escrito; `Pass1.Text` devuelve el texto real). Se usan igual que `label`, `checkbox` y `textbox` (`Radio1.Checked`, `Num1.Text`...). Tamaños por defecto: h1 320x44, h2 280x36, switch 200x28.
- Posición opcional: `x y` o `x y ancho alto`. Sin ella se apilan solos.
- Eventos: `fn Nombre.click { }`, `.change`, `.tick`, y `fn window.load { }`; o al estilo VB6/Delphi: `Nombre_Click`, `Nombre_Change`, `Nombre_Timer`, `Form_Load`.
- Propiedades: `.Caption .Text .Checked .Value .Enabled .Visible .Left .Top .Width .Height .BackColor .ForeColor .FontSize`.
- **Temas y colores de acento en un formulario.** El acento se pone en la línea `window` (arriba) y se puede cambiar en cualquier momento con `ui.theme(...)`, desde un botón, un temporizador o `fn window.load`. Para eso hace falta `import ui` (puede ir antes de `window`):

  ```
  import ui
  window "Login" 360 340 center azul

  button BtnLuz "Claro / oscuro"
  button BtnVerde "Verde"
  var oscuro = false

  fn BtnVerde.click { ui.theme("verde") }
  fn BtnLuz.click {
      oscuro = !oscuro
      if oscuro { ui.theme("dark") } else { ui.theme("light") }
  }
  ```

  El acento y el claro/oscuro son independientes: cambiar uno no quita el otro. El acento da color a deslizadores, casillas, interruptores, barras y foco; **los botones se quedan en gris** a propósito. Para colorear un control concreto usa `.BackColor` y `.ForeColor`. Ejemplo completo: `example/temas/temas_form.sb`.
- El nombre del control vale por su contenido: `caja = "hola"`, `if casilla { }`.
- Opciones de un `combo`: `"rojo|verde|azul"`.
- Si existe `assets/<programa>.ui.json` (diseñador de Spork Studio), el formulario sale de ahí.

### Modo centrado

Añade `center` al final de la línea `window` para que no se quede todo pegado a la izquierda:

```sb
window "Saludo" 390 300 center

label    "Escribe tu nombre"
textbox  Nombre
button   Saludar
label    Resultado "..."

fn Saludar.click { Resultado = "Hola " + Nombre }
```

- Los controles **sin posición** se centran uno a uno y se apilan.
- Los que tienen `x y` se centran **juntos, como un bloque**, y conservan la distancia entre ellos.
- El conjunto se centra también en vertical. Si no cabe, no se mueve.
- El texto de las etiquetas y casillas sin posición también va centrado.

Se puede combinar con `dark`: `window "App" 390 300 dark center`.

#### Centrado con `ui.window`

En los programas normales se pone como cuarto argumento de la ventana:

```sb
import ui

ui.window("Hola", 400, 300, center)
while true {
    ui.clear("black")
    ui.text(10, 20, "Centrado", "white")
    ui.wait(50)
}
```

Aquí se centra **todo junto como un bloque** (lo dibujado desde el último `clear` y los controles), sin cambiar las distancias entre ellos; `mouse_x()` y `mouse_y()` siguen dando las coordenadas de tu dibujo. Es para pantallas de aplicación: en un juego el bloque se movería al moverse los objetos. Con `col`/`row`/`grid` no actúa, y de momento no está en `--fltk` ni en Kotlin o HTML.

La forma corta, sin nombres (cada control se llama como su tipo):

```sb
window "Hola" 360 240

button "Saludar"   16 16
textbox            16 70
label              16 112 300 24

var n = 0

fn button.click {
    n += 1
    textbox = "hola"
    label = "clics: #{n}"
}

fn textbox.change {
    label = "escribes: " + textbox
}
```

## 13. Juegos

El módulo `game` da ritmo constante, colisiones y utilidades. Sus funciones se pueden llamar con o sin `game.` delante.

```sb
import ui
import game

ui.window("Pelota", 800, 500)
var x = 400.0
var vx = 300.0
while true {
    let s = game.secs(game.frame(60))     // segundos desde el fotograma anterior
    x += vx * s
    if x < 8.0 || x > 792.0 { vx = -vx }
    ui.clear("black")
    ui.circle(int(x), 250, 8, "white")
}
```

| Función | Para qué |
|---|---|
| `frame(fps) → ms`, `secs(ms) → float` | ritmo igual en cualquier equipo |
| `pressed() → bool` | clic o toque |
| `hit_point_rect hit_rect hit_circle hit_circle_rect` | colisiones |
| `clamp(v, min, max)`, `sign(v)` | utilidades |
| `sprite_frame sprite_cell anim_frame` | animaciones |
| `tilemap_draw`, `tile_at` | mapas de casillas |
| `beep() boom() coin()` | sonidos listos |

Hay un Pong completo en `example/pong/pong_game.sb`.

**Partículas.** Nieve (`"snow"`), chispas (`"spark"`), humo (`"smoke"`) y fuego (`"fire"`). El programa guarda la lista:

```sb
import game
import ui

ui.window("Nieve", 800, 500)
var [game.Particle] nieve = []
while true {
    let dt = game.frame(60)
    game.emit(nieve, "snow", random(800), 0, 2, 500)   // tipo, x, y, cuántas, máximo de la lista
    nieve = game.update_particles(nieve, dt, 20.0)     // dt en ms; viento en píxeles por segundo
    ui.clear("black")
    game.draw_particles(nieve)
}
```

El máximo de `emit` cuenta todas las partículas de la lista: para mezclar efectos, usa una lista por efecto. Demo en `example/particulas/particulas.sb`. En `compose`, `game.pressed()` funciona; las teclas todavía no.

## 14. Otros destinos y empaquetado

La **primera línea** del programa puede pedir otro destino al hacer `spk run`:

Kotlin, HTML, HTV y HTX escriben en su propia carpeta junto al `.sb` (`programa_kt/`, `programa_html/`, `programa_htv/` y `programa_htx/`). Las páginas se llevan una copia de `assets/`, `img/`, `sound/` y `snd/`; otros archivos sueltos que use el programa hay que copiarlos a mano.

| Directiva | Resultado |
|---|---|
| `#@kt` | Kotlin para la JVM; compila con `kotlinc` y ejecuta (runtime aparte, en `SbRuntime.kt`) |
| `#@kt-and` / `#@kt-and run` (o `#@and`) | Kotlin para Android / además crea el proyecto Gradle y lo lanza en el emulador |
| `#@kt compose` | Ventana de Jetpack Compose en el PC, sin emulador (necesita `gradle`) |
| `#@kt-and compose` | Como `#@kt-and`, pero la ventana es Jetpack Compose, sin WebView (experimental) |
| `#@ts`, `#@js` | TypeScript / JavaScript, ejecutado con Bun o Node |
| `#@html`, `#@htv`, `#@htx` | página web (`inline`, `min`, `noopen`; y las opciones de publicación de abajo: `single`, `pwa`, `serve`) |
| `#@wasm` | compila los bloques `rs{}` a WebAssembly (ver §15) |
| `#@rs` | genera Rust, lo compila con `rustc` (o `cargo`) y lo ejecuta; `#@rs norun` solo compila (experimental) |
| `#@mimalloc` | con `spk rs` / `#@rs`, el ejecutable usa mimalloc como gestor de memoria (ver abajo) |
| `#@spk3d` | guion para Spk3d |

**Rust (`spk rs` / `#@rs`, experimental).** Traduce el programa a Rust. Sin dependencias sale un `.rs` que compila `rustc`; si usa `re`, hora local o `#@crate`, sale un proyecto de `cargo`. Admite tipos básicos, arrays, diccionarios, structs, `ref`, globales, funciones como valor y anónimas, `try/catch` y `fail`, `@memo`, `rs{}`, `json`, `xml`, `text`, `math`, `fs`, `os`, `time` y `random`. `mix`, `audio`, `ui.pixels`, `net`, `sql`, `local_storage`, `session_storage` y `fs.write_png` también van por esa biblioteca (el mismo código que en `spk`), con o sin ventana; la primera vez que se usan tarda varios minutos en compilar. Los programas con ventana (ventana, dibujo, widgets, sonido, teclado y ratón) usan `rs/ui`, que es el mismo código de ventana de `spk` compilado como biblioteca: la primera vez tarda varios minutos (compila `spkui`), y el ejecutable se copia junto al `.sb`. No admite GPS, `serial` ni bloques `c{}`, `js{}`, `kt{}` o `html{}`: da un error al generar. Algún mensaje de error de ejecución puede no coincidir con el de spk. Ejemplo: `example/emit_rs/rs_basico.sb`.

**Memoria: `#@mimalloc` (opcional).** El ejecutable de `spk rs` usa el gestor de memoria del sistema. En Windows puede ser lento cuando el programa crea y libera muchas veces bloques grandes, como un array que crece con `push` dentro de una función llamada en bucle. La línea `#@mimalloc` le pone mimalloc, el mismo gestor que lleva `spk`:

```
#@rs
#@mimalloc

fn criba(int n) -> int {
    var [int] comp = []
    for i in 0..n + 1 { push(comp, 0) }
    return len(comp)
}

var suma = 0
for v in 0..50 { suma += criba(2000000) }
print(suma)
```

- **Cuándo ponerla:** si el programa mueve mucha memoria. Mide el tiempo con y sin ella: en programas de puro cálculo no cambia casi nada.
- **Ejemplo medido:** una criba de Eratóstenes repetida 50 veces, en Windows, bajó de 665 a 446 ms.
- **Lo que cuesta:** se compila con `cargo` en vez de solo `rustc`, la primera vez descarga la librería y necesita un compilador de C (en Windows, el de las Build Tools de Visual Studio), así que compilar tarda más.
- **A qué afecta:** solo a `spk rs` / `#@rs`. El intérprete, el JIT y los demás destinos ignoran la línea.
- Si un bloque `rs{}` ya declara su propio `#[global_allocator]`, se respeta el suyo.

**Rust directo en `#@rs`.** Aquí `rs{}` no crea ninguna DLL: el código entra tal cual en el Rust generado.

- Un bloque con solo declaraciones (`use`, `fn`, `struct`, `impl`…) va fuera de `main`. Sus `pub fn` con tipos `i64`, `f64`, `bool`, `String` o `&str` se llaman desde spk; el resto se usa desde otros bloques `rs{}`.
- Un bloque con sentencias se copia donde está escrito y ve las variables locales con su nombre (`int` es `i64`, `float` es `f64`, `string` es `String`). Solo puede cambiar las declaradas con `var`. Lo que declare con `let` no se ve desde spk.
- Las librerías se piden con `#@crate` y se usan en cualquier bloque.

```
#@rs
#@crate itoa = "1"

var total = 0
rs {
    let mut b = itoa::Buffer::new();
    println!("{}", b.format(40));
    total = 42;
}
print(total)
```

Un programa con bloques de sentencias solo funciona en `#@rs` / `spk rs`, no en el intérprete. Las globales no se ven por su nombre dentro de `rs{}`.

**Kotlin directo en `#@kt`.** `kt{}` se copia donde está escrito; sus líneas `import` se suben al principio del archivo y un bloque que solo declare `fun`, `class`, `object`… va fuera de las funciones (no ve las variables locales). Las librerías se piden así:

- `#@jar ruta.jar` (relativa al `.sb`): se compila con `kotlinc`.
- `#@maven grupo:artefacto:versión`: necesita `gradle`; con `#@kt` crea `nombre_gradle/`. También vale en `#@kt compose` y `#@kt-and`.

No todo está disponible en todos los destinos:

| Función | Ventana normal (`spk run`) | HTML | Kotlin |
|---|---|---|---|
| `ui.font`, `ui.text_center` | sí | sí | sí |
| `ui.stack` (columna automática) | sí | sí | sí |
| `center` en `ui.window` | sí | no | no |
| `json` | sí | sí, menos `read` y `write` | sí |
| `xml` | sí | sí, menos `read`, `write`, `encode` y `pretty` | sí |
| HTTP de `net` | sí | solo `get` y `download` | sí |
| Modo `svg` de `ui.window` | sí | sí | sí |

`#@ts` y `#@js` se ejecutan en la consola: no abren ventana.

En una página (`#@html`, `#@htv`):

- `net.download` guarda el archivo en memoria, no en el disco. Su ruta sirve en `ui.image` y las demás funciones de imagen, y se pierde al cerrar.
- `fs.mkdir` no hace nada, y `fs.is_dir` siempre da `false`.
- Abierta con spk, `net` puede pedir a cualquier web. En un navegador normal, el servidor tiene que permitirlo (CORS).

El icono de la ventana es `icon.ico` o `icon.png`, junto al programa o en `assets/`. Si no hay ninguno, sale el rayo de spkui. El mismo icono se usa solo en el APK de `#@kt-and` y, en Windows, dentro del `.exe` de `spk rs` cuando el programa se compila con cargo (con ventana o con `#@crate`). Basta con uno de los dos archivos: un `.ico` sirve para el APK si lleva dentro una imagen PNG, y un `.png` sirve para el `.exe` si mide 256x256 o menos.

### Opciones de publicación de una página (todas opcionales)

Sin ellas, la página sale como siempre. Se ponen tras `#@html` (o `#@htv`, `#@htx`), o como `--opción` en `spk html` y `spk serve`:

| Opción | Qué hace |
|---|---|
| `inline` | El CSS y el JavaScript van dentro del HTML; las imágenes y sonidos **siguen aparte** en `assets/`. Sirve para cambiarlos sin recompilar. |
| `single` | **Un solo archivo**: la página lleva dentro el runtime y las imágenes y sonidos de `assets/`, `img/`, `sound/` y `snd/` en base64. Pesa más (un 33 % más que los archivos sueltos), pero se reparte, se manda o se abre con doble clic. Los nombres de `ui.image`, `ui.play`, el fondo de ventana y `net.get` siguen siendo los de siempre |
| `pwa` | **App instalable que funciona sin conexión**: añade `manifest.webmanifest`, `sw.js` (service worker que guarda todos los archivos), un icono y `index.html`. El icono es `assets/icon-192.png` y `assets/icon-512.png` si los tienes; si no, genera `icon.svg` con la inicial del programa |
| `serve` | Al generar, deja la carpeta sirviéndose en un servidor local (equivale a `spk serve`) |
| `theme=#rrggbb` | Color de la PWA (por defecto `#1e1e2e`) |
| `port=N`, `host=H`, `open` | Puerto (8080 por defecto; si está ocupado prueba el siguiente), dirección (`127.0.0.1`; con `0.0.0.0` se ve desde tu red) y abrir el navegador |

```
#@html pwa single theme=#203040
```

`spk serve` es un servidor de archivos: no ejecuta `.sb` en el servidor. Para un servidor propio usa `net.listen`. Se puede combinar: `spk serve programa.sb --pwa --open`, o `spk serve carpeta/` para servir una carpeta cualquiera.

Los navegadores solo activan el service worker en `https://` y en `localhost`; con `file://` la página funciona, pero sin modo sin conexión. Cada vez que regeneras la página, el service worker cambia de versión y los usuarios reciben la nueva al recargar.

### Publicar una app Spork-Basic en tres pasos

1. **Genera la página.** Pon en la primera línea `#@html` (añade `pwa` si quieres que se instale, o `single` si la quieres en un solo archivo) y ejecuta `spk programa.sb`. Sale la carpeta `programa_html/`.
2. **Pruébala.** `spk serve programa.sb --open` la abre en `http://localhost:8080/`. Comprueba con el navegador (F12) que no hay errores y, si es una PWA, que se puede instalar.
3. **Súbela.** Copia el contenido de `programa_html/` a cualquier alojamiento de archivos estáticos (GitHub Pages, Netlify, Cloudflare Pages, tu propio Nginx…). Una PWA necesita `https://`, que esos servicios ya dan. Con `single`, basta con ese único `.html`. Si prefieres un programa para Windows, `spk pack programa.sb --exe`.

Para repartir una app, empaquétala:

```
spk pack miapp.sb -o miapp.wsk     # paquete
spk pack miapp.sb --exe            # ejecutable (sin ventana de consola)
spk unpack miapp.wsk [carpeta]     # ver qué lleva
```

- Con `#@html`, `#@htv` o `#@htx` en la primera línea, el `.wsk` lleva la página generada (`app.htv`) más `assets/` y los recursos sueltos (png, mp3, json…).
- Sin esa directiva (un programa normal de `spk`), el `.wsk` lleva el propio `.sb` más `assets/` y los recursos sueltos de su carpeta, y `spk` lo ejecuta al abrirlo. Los demás `.sb` que importe no se incluyen.
- Un `.wsk` se abre con `spk app.wsk` o con doble clic (ejecuta `asociar.cmd` una vez para asociar `.wsk` a `spk`). Un `.wsk` es un ZIP: un `.wsk` hecho a mano con un `.sb` y `assets/` en la raíz también vale.
- El `.exe` generado es una app de ventana: no abre consola y no muestra `print` ni errores. Para depurar, usa `spk app.wsk` desde cmd, o `--devtools`.
- Los `.wsk` del Spork antiguo con `run.json` (Python o TS con `import vspk`) no se ejecutan con `spk`.

## 15. WebAssembly

Con `#@wasm` en la primera línea, `spk run` compila con Rust los bloques `rs{}` del programa a WebAssembly. El código `.sb` de fuera de `rs{}` no entra en el wasm. Necesitas Rust y:

```
rustup target add wasm32-unknown-unknown
```

```
#@wasm
rs {
    pub fn suma(a: i64, b: i64) -> i64 { a + b }
    pub fn saluda(nombre: &str) -> String { format!("hola {}", nombre) }
}
```

Genera junto al programa (con el nombre `calc.sb`):

| Archivo | Para qué |
|---|---|
| `calc.rs.wasm` | tus funciones compiladas |
| `calc.rs.js` | las carga desde JavaScript |
| `calc.rs.json` | nombres y tipos de las funciones |
| `calc.rs.html` | página de prueba; se abre con doble clic |

```js
import load from './calc.rs.js';
const m = await load();
m.suma(2, 40);
```

Los parámetros y resultados pueden ser enteros, decimales, `bool` y cadenas.

## 16. Tropiezos habituales

| Te pasa | Por qué |
|---|---|
| `no se puede asignar float a int` | usa `int(x)` |
| `'+' no vale entre string y int` | usa `str(n)` o `"... #{n}"` |
| `'x' es let (inmutable)` | decláralo con `var` |
| `variable 'x' no declarada` dentro de una función | declárala fuera de las funciones, en el nivel superior |
| `push` sobre un parámetro da `es let` | los parámetros no se modifican: copia a un `var` y devuélvelo |
| La función anónima no devuelve nada | falta el `-> tipo` |
| La ventana no pinta o se cuelga | falta `ui.wait(ms)` o `game.frame(fps)` en el bucle |
| Comillas simples | `'` no vale: comenta con `//` y escribe los textos con `"` |

Más ejemplos en la carpeta `example/`.

## Modo interactivo

`ispk` (igual que `spk ispk`, o `spk` sin nada) abre una consola donde se escribe código línea a línea. `spk ispk programa.sb` carga antes el archivo.

```
ispk:001> var x = 10
ispk:002> x * 2
20
ispk:003> fn doble(int n) -> int {
    ...>   return n * 2
    ...> }
ispk:004> doble(x)
20
```

Una expresión suelta muestra su valor, las variables se conservan entre líneas y redefinir una función la sustituye. Comandos: `.vars`, `.funcs`, `.load archivo.sb`, `.reset`, `.ayuda` y `.salir`.

También dibuja. `ui` ya viene importado, y la primera vez que se dibuja o se crea un control se abre una ventana (640x480, o la que pidas con `ui.window`):

```
ispk:001> ui.circle(100, 100, 40, "red")
ispk:002> ui.rect(200, 80, 120, 60, "blue")
ispk:003> var caja = ui.textbox(20, 200, 200, 32)
ispk:004> ui.set_text(caja, "hola")
ispk:005> ui.get_text(caja)
hola
```

Para escribir hay que volver a la consola. Cerrar la ventana (o `.cerrar`) no sale de `ispk`; un bucle que use `ui.wait` se corta al cerrarla.

Limitaciones: usa el intérprete (sin JIT), no admite bloques `rs{}` ni `kt{}`, y para cambiar un struct o el tipo de una variable hay que hacer `.reset`.
