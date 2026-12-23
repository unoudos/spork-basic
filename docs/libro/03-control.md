# 3. Decidir y repetir

## if

La condición va **sin paréntesis** y las llaves son obligatorias.

```sb
let nota = 7

if nota >= 9 {
    print("sobresaliente")
} else if nota >= 5 {
    print("aprobado")
} else {
    print("suspenso")
}
```

Salida:

```
aprobado
```

Comparaciones: `== != < > <= >=`. Para combinarlas: `&&` (y), `||` (o), `!` (no).

## while

Repite mientras la condición se cumpla.

```sb
var n = 3
while n > 0 {
    print(n)
    n--
}
print("¡Ya!")
```

Salida:

```
3
2
1
¡Ya!
```

## for

Recorre un rango o una lista. En `0..5` el 5 **no** entra.

```sb
for i in 0..3 { print("vuelta", i) }
for fruta in ["pera", "uva"] { print(fruta) }
```

Salida:

```
vuelta 0
vuelta 1
vuelta 2
pera
uva
```

## break: salir del bucle

`break` termina el bucle en ese momento. El programa sigue por la línea de después.

```sb
for i in 1..10 {
    if i == 5 { break }
    print(i)
}
print("fin")
```

Salida:

```
1
2
3
4
fin
```

Al llegar a 5 se sale: ni el 5 ni los siguientes se escriben.

## continue: saltar a la siguiente vuelta

`continue` no termina el bucle. Solo se salta lo que queda de **esa** vuelta.

```sb
for i in 1..6 {
    if i == 3 { continue }
    print(i)
}
print("fin")
```

Salida:

```
1
2
4
5
fin
```

Falta el 3, pero el bucle continúa.

Los dos valen en `for`, `while` y `loop`. Si hay un bucle dentro de otro, afectan solo al de dentro. En un `while`, cambia el contador **antes** del `continue`, o el bucle no acabará nunca.

## loop: repetir sin condición

`loop` repite para siempre, así que necesita un `break` para salir.

```sb
var n = 0
loop {
    n++
    if n > 3 { break }
    print(n)
}
```

Salida:

```
1
2
3
```

**Prueba tú:** escribe los números del 1 al 20 que sean múltiplos de 3.
