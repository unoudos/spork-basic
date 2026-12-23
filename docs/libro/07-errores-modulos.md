# 7. Errores y módulos

## Errores

Cuando algo falla (un índice que no existe, un archivo que no está), el programa se detiene. Con `try` puedes recoger el error.

```sb
fn divide(int a, int b) -> int {
    if b == 0 { fail("no se puede dividir entre cero") }
    return a / b
}

try {
    print(divide(10, 2))
    print(divide(1, 0))
} catch e {
    print("error: " + e)
}
print("el programa sigue")
```

Salida:

```
5
error: no se puede dividir entre cero
el programa sigue
```

## Módulos de la librería

Se importan **sin comillas**.

```sb
import math
import text as t
from math import sqrt

print(t.fixed(math.PI, 2))
print(sqrt(49.0))
```

Salida:

```
3.14
7.0
```

## Tus propios módulos

Para repartir el programa en archivos. Se importan **con comillas**.

`geometria.sb`:

<!--archivo geometria.sb-->
```sb
fn area(float radio) -> float { return PI * radio * radio }
```

`PI` se puede usar sin `import`, también dentro de un módulo.

El programa principal:

```sb
import "geometria"

print(geometria.area(2.0))
```

Salida:

```
12.5663706143592
```

Un módulo solo puede tener funciones, structs y variables marcadas con `global`. No llames a tus archivos como una librería de `spk` (`mat`, `ui`, `json`...).
