# 11. Formularios

Hay otra forma de hacer apps, al estilo de Visual Basic o Delphi: describes los controles y escribes qué pasa en cada **evento**. No hay bucle: lo pone `spk`.

```sb
window "Contador" 320 260

label    Label1  "Pulsa el botón"      16 16 280 24
button   Button1 "Contar"              16 52
textbox  Edit1                         16 100
slider   Slider1 0..100 = 30           16 142

var n = 0

fn Button1_Click() { n += 1  Label1.Caption = "Van #{n}" }
fn Edit1_Change() { Label1.Caption = "Hola, " + Edit1.Text }
fn Slider1_Change() { Label1.Caption = "Valor: #{Slider1.Value}" }
```

## Centrado y sin posiciones

Si no das posiciones, los controles se apilan. Con `center` quedan en medio.

```sb
window "Saludo" 390 300 center

label    "Escribe tu nombre"
textbox  Nombre
button   Saludar
label    Resultado "..."

fn Saludar.click { Resultado = "Hola " + Nombre }
```

## Cuál elegir

| Formulario | `ui` con bucle |
|---|---|
| Pantallas con botones y campos | Juegos, animaciones, dibujo |
| Reaccionas a eventos | Controlas cada fotograma |
