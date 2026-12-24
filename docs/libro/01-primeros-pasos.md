# 1. Primeros pasos

## Qué es spk

`spk` ejecuta programas escritos en archivos `.sb`. Es un lenguaje pequeño y **con tipos**: antes de ejecutar comprueba que no mezcles, por ejemplo, un número con un texto. Los bloques van entre llaves `{}`, así que la indentación es cosa tuya.

## Por qué tiene tipos

No es casualidad. El tipado dinámico hacía el lenguaje lento, y ese fue uno de los errores que se quisieron corregir al diseñar `spk`. Como cada variable tiene un tipo que no cambia:

- el programa no tiene que mirarlo mientras corre, así que va más rápido;
- muchos errores salen antes de ejecutar.

Y casi nunca hay que escribirlo: `spk` lo deduce.

## Instalar

Necesitas [Rust](https://rustup.rs). En Windows, ejecuta `compila.cmd` en la carpeta del proyecto: compila y deja `spk.exe` en `C:\spork`. En Linux, ejecuta `sh compila.sh`: compila y deja `spk` en `~/.local/bin` (otra carpeta con `SPK_DESTINO`). En macOS no se ha probado.

## Tu primer programa

Crea un archivo `hola.sb`:

```sb
print("Hola, mundo")
```

Salida:

```
Hola, mundo
```

Y ejecútalo:

```
spk hola.sb
```

No hay que escribir una función `main`: las instrucciones se ejecutan de arriba abajo.

## Preguntar algo

`input` muestra un mensaje y espera a que escribas:

```sb
let nombre = input("¿Cómo te llamas? ")
print("Encantado, #{nombre}")
```

Dentro de un texto, `#{ }` se sustituye por el valor de lo que pongas.

## Dos órdenes que usarás mucho

| Orden | Para qué |
|---|---|
| `spk programa.sb` | Comprueba y ejecuta |
| `spk check programa.sb` | Solo busca errores |

Y si quieres probar cosas sueltas, escribe `spk` sin nada: se abre una consola interactiva.

```
ispk:001> var x = 10
ispk:002> x * 2
20
```

Se sale con `.salir`.

**Prueba tú:** cambia el primer programa para que escriba tres líneas distintas.
