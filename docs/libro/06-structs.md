# 6. Structs y métodos

Un `struct` agrupa datos que van juntos. `spk` no tiene clases: usa structs y funciones.

```sb
struct Punto { int x, int y }

var p = Punto { x: 3, y: 4 }
p.x += 1
print(p.x, p.y)
```

Salida:

```
4 4
```

## Valores por defecto

```sb
struct Enemigo {
    string nombre
    int vida = 3
    bool muerto = false
}

let e = Enemigo { nombre: "slime" }
print(e.nombre, e.vida, e.muerto)
```

Salida:

```
slime 3 false
```

Los campos sin valor por defecto son obligatorios.

## Métodos

Una función dentro del struct es un método. `@campo` significa «el campo de este».

```sb
struct Enemigo {
    int vida = 3
    bool muerto = false

    func golpe() {
        @vida -= 1
        if @vida <= 0 { @muerto = true }
    }
}

var e = Enemigo { vida: 2 }
e.golpe()
e.golpe()
print(e.vida, e.muerto)
```

Salida:

```
0 true
```

## Listas de structs

`for ref` permite cambiar cada elemento mientras recorres.

```sb
struct Bala { int x, int vx }

var [Bala] balas = [Bala { x: 0, vx: 5 }, Bala { x: 90, vx: 20 }]
for ref b in balas { b.x += b.vx }
balas = filter(balas, _.x < 100)
print(len(balas), balas[0].x)
```

Salida:

```
1 5
```

**Prueba tú:** un struct `Cuenta` con un método `ingresa(int euros)`.
