# calendario: librería de fechas para spk

Van dentro de `spk` (carpeta `lib/calendario/` del proyecto): se importan sin comillas desde cualquier carpeta. Para todo lo de un día:

```sb
import cal_datos as datos
import calendario as cal

for nombre, valor in datos.de_fecha(cal.de(2027, 3, 1), 36.72, -4.42, "madrid") {
    print(nombre + ": " + valor)
}
```

| archivo | qué da |
|---|---|
| `calendario` | fechas, sumar y restar, semana ISO, Pascua, maya, salto de 1582 |
| `calendarios` | chino, hebreo, islámico, persa, copto, etíope, juliano, francés, lunas, solsticios, eclipses |
| `cal_sol` | salida, puesta, mediodía solar y luz civil |
| `cal_horas` | instantes y 21 zonas horarias con horario de verano |
| `cal_festivos` | festivos de Málaga y días laborables |
| `cal_curio` | santoral principal, lluvias de estrellas, cambio de hora |
| `cal_agenda` | citas con repetición, importar y exportar `.ics` |
| `cal_datos` | todo lo anterior en un diccionario |

Programas: `calendario_consola.sb` (las órdenes están en su cabecera) y `calendario_ventana.sb`.

## Fiabilidad

- `lib/calendario/cal_festivos.sb` se edita a mano (y hay que recompilar, o copiarlo en una carpeta `lib/` junto a tu programa). 2027 sale del decreto 84/2026 (BOJA) y del comunicado del Ayuntamiento.
  **2026 sale de la lista de la Universidad de Málaga**: conviene contrastarlo.
- Sol: difiere menos de 1 minuto de la librería `ephem` de Python (cinco ciudades, 2026-2027). Cerca de los polos fallará más.
- Zonas horarias: solo las reglas de verano actuales (UE desde 1996, EE. UU. desde 2007). No sirven para fechas antiguas.
  En la hora que se repite en otoño se elige una de las dos.
- Islámico: es el calculado; el oficial depende de ver la luna y puede variar uno o dos días.
- Lluvias de estrellas: fecha aproximada. Santoral: solo lo más conocido.
- `.ics`: lee fecha, hora, título y repetición simple; no `COUNT`, `UNTIL`, `INTERVAL` ni excepciones.
  Las horas en UTC pasan a hora peninsular; las de otras zonas se toman tal cual.
