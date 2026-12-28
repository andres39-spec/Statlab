---
title: Extraer día de la semana, hora o semana de una columna de fecha
description: Cómo extraer año, mes, día de la semana, semana ISO, hora o solo la fecha de una columna de fecha y hora en StatLab, con un ejemplo de paros.
slug: extraer-de-fecha-hora
category: data
tools: data.extract-date
related: recode-values, change-data-type, calculator, pareto-chart, time-series-plot
updated: 2026-12-02
---

**Extraer de fecha/hora** toma una parte de cada fecha de una columna de fechas y la pone en una columna nueva: el año, el trimestre, el mes, el día del mes, el día de la semana, el número de semana ISO, la hora, el minuto o el segundo, o la fecha sin la hora. Una marca de tiempo sola es difícil de agrupar; su hora o su día de la semana, no. Así respondes preguntas como "¿los defectos se juntan en lunes?" o "¿los paros del turno de noche duran más?".

## En palabras sencillas

Una marca de tiempo completa es difícil de agrupar: cada paro ocurre en un momento distinto. Sacar una parte de ella, como la hora, el día de la semana o el mes, la convierte en algo por lo que puedes contar. Así respondes preguntas como "¿los paros se juntan de noche?" o "¿los lunes son peores?". La nueva parte va en una columna nueva, y las fechas originales quedan como estaban.

## Cuándo usarlo

- Tienes marcas de tiempo de eventos (paros, alarmas, defectos, quejas) y quieres ver si dependen de la hora, del día de la semana o de la semana.
- Quieres grupos diarios, semanales o mensuales para un reporte, como defectos por semana ISO.
- Las lecturas se registraron con hora y necesitas agruparlas por día, por ejemplo para comparar días en una [gráfica de series de tiempo](learn:time-series-plot).
- Quieres un turno o una temporada, que puedes armar extrayendo la hora o el mes y luego [recodificándolos](learn:recode-values).

## Cómo hacerlo en StatLab

1. Selecciona una celda de la columna de fechas y elige **Datos › Extraer de fecha/hora…**. Solo se ofrecen columnas de fechas (etiquetas que terminan en -D); si una columna de fechas muestra -T, conviértela antes con [Cambiar tipo de datos](learn:change-data-type).
2. Elige la **Columna**.
3. En **Extraer**, elige la parte:
   - **Año**, **Trimestre** (1 a 4), **Mes** (1 a 12), **Día del mes**;
   - **Día de la semana (lunes = 1)**, de 1 para lunes a 7 para domingo;
   - **Semana del año (ISO)**: las semanas empiezan en lunes, y la semana 1 es la que contiene el primer jueves del año;
   - **Hora** (0 a 23), **Minuto**, **Segundo**;
   - **Fecha sin la hora**, que da una columna de fechas en lugar de números.
4. Presiona **Aceptar**. La columna nueva va después de la última columna en uso, con un nombre hecho de la original y la parte, como *Paro_hora*. <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

Las fechas faltantes dan valores faltantes en la columna nueva.

## Ejemplo

Una línea de empaque registra cada paro no planeado con su hora de inicio y su duración en minutos. La jefa de mantenimiento sospecha que las noches son peores, pero no tiene números. Diez paros en diez días:

| C1-D Paro | C2 Minutos |
| --- | --- |
| 2026-11-23 06:40 | 12 |
| 2026-11-23 22:15 | 35 |
| 2026-11-24 14:05 | 8 |
| 2026-11-26 23:50 | 41 |
| 2026-11-27 03:20 | 18 |
| 2026-11-28 07:30 | 9 |
| 2026-11-30 05:55 | 27 |
| 2026-11-30 22:40 | 33 |
| 2026-12-01 15:10 | 6 |
| 2026-12-02 01:25 | 22 |

(Aquí las fechas van como año-mes-día; la hoja las muestra en el orden de tu región).

Extrae tres partes, una por una: **Hora**, **Día de la semana (lunes = 1)** y **Fecha sin la hora**. Resultados para la primera: *Se extrajo hora de C1-D Paro en C3.*

| C3 Paro_hora | C4 Paro_díasem | C5-D Paro_fecha |
| --- | --- | --- |
| 6 | 1 | 2026-11-23 |
| 22 | 1 | 2026-11-23 |
| 14 | 2 | 2026-11-24 |
| 23 | 4 | 2026-11-26 |
| 3 | 5 | 2026-11-27 |
| 7 | 6 | 2026-11-28 |
| 5 | 1 | 2026-11-30 |
| 22 | 1 | 2026-11-30 |
| 15 | 2 | 2026-12-01 |
| 1 | 3 | 2026-12-02 |

La planta trabaja tres turnos: de 06:00 a 14:00, de 14:00 a 22:00 y de 22:00 a 06:00. [Recodifica](learn:recode-values) Paro_hora en una columna de turno con las reglas `6:13` → Mañana, `14:21` → Tarde, `22:23` → Noche y `0:5` → Noche. Al sumar los minutos de cada turno:

| Turno | Paros | Minutos |
| --- | --- | --- |
| Mañana | 2 | 21 |
| Tarde | 2 | 14 |
| Noche | 6 | 176 |

```chart
{"type": "bar", "title": "Tiempo muerto no planeado por turno", "categories": ["Mañana", "Tarde", "Noche"], "values": [21, 14, 176], "yLabel": "Minutos de tiempo muerto"}
```

El turno de noche tiene seis de los diez paros y 176 de los 211 minutos, el 83% del tiempo muerto. Diez paros no son una prueba, pero convierten una corazonada en una pregunta concreta para mantenimiento: ¿qué es distinto de noche (personal, temperatura, material de la entrega de la tarde)?

## Cómo interpretar los resultados

### En palabras sencillas

Con la hora extraída y agrupada en turnos, el turno de noche tiene 6 de los 10 paros y 176 de los 211 minutos de tiempo muerto, el 83%. Diez paros no son una prueba, pero convierten una corazonada en una pregunta clara para mantenimiento: ¿qué es diferente de noche? Los días de la semana requieren cuidado: los diez días incluyen dos lunes, dos martes y dos miércoles, así que compara paros por día en lugar de cuentas brutas.

### Los detalles

- **El día 1 es lunes y el 7 es domingo.** Cuatro de los diez paros empezaron en lunes, pero los diez días incluyen dos lunes, dos martes y dos miércoles y solo uno de cada otro día, así que compara paros por día, no conteos crudos.
- **La hora es la del reloj, de 0 a 23.** Un paro a las 23:50 tiene hora 23, y uno a la 01:25 tiene hora 1.
- **La fecha sin la hora sigue siendo una columna de fechas** (C5-D), lista para agrupar lecturas por día.

## Errores comunes

- **Partir los turnos de noche a medianoche.** Agrupar por **Fecha sin la hora** pone el paro de las 03:20 del 27 de noviembre en otro día que el de las 23:50 del 26, aunque los dos son del mismo turno de noche. Agrupa por turno, o recorre las horas seis horas hacia atrás con la [calculadora](learn:calculator) (`Paro - 0.25`, porque un cuarto de día son seis horas) antes de extraer la fecha.
- **Mezclar semanas ISO con años calendario.** El 1 de enero de 2027 está en la semana ISO 53, que pertenece a 2026, mientras que **Año** da 2027. Cerca de año nuevo, etiqueta las semanas con cuidado, o agrupa por **Fecha sin la hora**.
- **Comparar conteos crudos en periodos desiguales.** Si tus datos cubren dos lunes y un martes, los lunes se verán peor. Divide entre el número de días de cada tipo.
- **Extraer de una columna de texto.** No se puede extraer de fechas guardadas como texto. Convierte antes la columna a fechas.

## Preguntas frecuentes

### ¿Por qué el lunes sale como 1?

StatLab numera los días de la semana a la manera ISO: lunes 1 a domingo 7. La función `WEEKDAY` de la calculadora usa la misma numeración.

### ¿Qué es una semana ISO?

Una semana de lunes a domingo. La semana 1 de un año es la que contiene su primer jueves, así que algunos días de principios de enero pueden pertenecer a la semana 52 o 53 del año anterior, y algunos de fines de diciembre a la semana 1 del siguiente.

### ¿Puedo obtener el nombre del mes en lugar del número?

Extrae **Mes** y luego recodifica del 1 al 12 en nombres con [Recodificar valores](learn:recode-values).

### ¿Extraer cambia la columna de fechas original?

No. La parte va a una columna nueva; la original se queda como estaba.
