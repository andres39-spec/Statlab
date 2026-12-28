---
title: Gráfica de concordancia de mediciones: evalúa un instrumento
description: Cómo revisar un sistema de medición graficando dos lecturas de cada pieza, una contra otra, y comparando el ancho de la banda con la dispersión de las piezas.
slug: grafica-de-concordancia-de-mediciones
category: dominant-cause
tools: stat.dominant-cause.measurement-agreement
related: measurement-system-analysis-explained, gage-rr-crossed, type-1-gage-study, scatterplot, dominant-cause-search-explained
updated: 2026-12-24
---

Una **gráfica de concordancia de mediciones** revisa si un sistema de medición puede distinguir unas piezas de otras. Mides dos veces cada pieza de un conjunto, graficas la segunda lectura contra la primera y observas la nube de puntos alrededor de la línea de 45°. El largo de la nube a lo largo de la línea muestra cuánto difieren las piezas; su ancho a través de la línea muestra cuánto difiere la medición consigo misma. Si el largo es varias veces el ancho (una razón de 6 o más es una guía común), el instrumento sirve para estudiar el proceso. El método aparece en *World Class Quality* de Keki y Adi Bhote (2.ª ed., 2000) como la primera revisión de una [búsqueda de causa dominante](learn:dominant-cause-search-explained).

## En palabras sencillas

Antes de estudiar cómo varían las piezas, revisa que el instrumento pueda distinguirlas. Mide cada pieza dos veces y grafica la segunda lectura contra la primera. Si el instrumento es bueno, los puntos forman una banda larga y delgada a lo largo de la diagonal: larga porque las piezas de verdad difieren, delgada porque las dos lecturas de cada pieza coinciden. La razón entre el largo y el ancho de la banda dice si el instrumento es suficientemente bueno; una razón de 6 o más es una guía común.

## Cuándo usarla

- Antes de cualquier estudio que dependa de mediciones, como una [gráfica multi-vari](learn:multi-vari-chart), comparaciones pareadas o un experimento. Si el instrumento no ve las diferencias, todas las herramientas posteriores fallan.
- Quieres una revisión rápida que solo necesita una persona, un instrumento y unos minutos por pieza.
- Quieres comparar dos instrumentos, dos operadores o dos laboratorios con las mismas piezas: grafica uno contra el otro.
- Quieres una imagen del error de medición que todo el equipo entienda de un vistazo.

## Cómo funciona

1. **Elige las piezas.** Escoge de 15 a 30 piezas que cubran el rango de la producción, no solo las típicas.
2. **Mide cada pieza dos veces**, en orden aleatorio, sin que el operador vea la primera lectura. Para comparar dos instrumentos o dos operadores, mide cada pieza una vez con cada uno.
3. **Grafica la lectura 2 contra la lectura 1**, con la misma escala en ambos ejes, y traza la línea de 45° donde las dos lecturas coincidirían exactamente.
4. **Traza la banda.** Encierra los puntos en una banda angosta a lo largo de la línea de 45°. Su largo a lo largo de la línea, L, refleja la dispersión de las piezas; su ancho a través de la línea, W, refleja el error de medición.
5. **Compara.** Una guía común pide L/W ≥ 6. Una banda desplazada de la línea de 45°, paralela a ella, muestra un sesgo entre las dos lecturas.

Para calcular la banda en lugar de trazarla, usa el promedio y la diferencia de cada par. La posición de un punto a lo largo de la línea de 45° es proporcional al promedio de sus dos lecturas, y su distancia a través de la línea es proporcional a su diferencia. Así:

```formula
L = √2 × (promedio mayor − promedio menor)
W = (diferencia mayor − diferencia menor) / √2
L / W = 2 × rango de los promedios / rango de las diferencias
```

Los mismos datos dan desviaciones estándar, si las prefieres. La desviación estándar de la medición es la desviación estándar de las diferencias dividida entre √2, y la desviación estándar de pieza a pieza sale de la varianza de los promedios menos la mitad de la varianza de la medición.

## Ejemplo

Una línea de extrusión fabrica tubos de plástico con un espesor de pared nominal de 3.0 mm. Antes de estudiar la variación del espesor, el ingeniero revisa el medidor ultrasónico. Un operador mide 15 tubos en un punto marcado y luego los vuelve a medir todos en otro orden:

| Tubo | Lectura 1 | Lectura 2 | Tubo | Lectura 1 | Lectura 2 |
| --- | --- | --- | --- | --- | --- |
| 1 | 3.03 | 3.01 | 9 | 3.06 | 3.03 |
| 2 | 2.89 | 2.92 | 10 | 3.10 | 3.12 |
| 3 | 3.15 | 3.17 | 11 | 2.96 | 2.97 |
| 4 | 2.86 | 2.83 | 12 | 3.18 | 3.17 |
| 5 | 3.07 | 3.09 | 13 | 2.85 | 2.87 |
| 6 | 2.98 | 2.97 | 14 | 3.02 | 3.00 |
| 7 | 3.20 | 3.23 | 15 | 3.09 | 3.11 |
| 8 | 2.88 | 2.86 | | | |

Espesor de pared en mm.

```chart
{"type": "scatter", "title": "Gráfica de concordancia de mediciones del espesor de pared", "x": [3.03, 2.89, 3.15, 2.86, 3.07, 2.98, 3.20, 2.88, 3.06, 3.10, 2.96, 3.18, 2.85, 3.02, 3.09], "y": [3.01, 2.92, 3.17, 2.83, 3.09, 2.97, 3.23, 2.86, 3.03, 3.12, 2.97, 3.17, 2.87, 3.00, 3.11], "xLabel": "Lectura 1 (mm)", "yLabel": "Lectura 2 (mm)"}
```

Los promedios de los pares van de 2.845 mm (tubo 4) a 3.215 mm (tubo 7), un rango de 0.37 mm. Las diferencias (lectura 2 − lectura 1) van de −0.03 a +0.03 mm, un rango de 0.06 mm, con un promedio de +0.002 mm.

- L = √2 × 0.37 = 0.523 mm
- W = 0.06 / √2 = 0.042 mm
- L / W = 2 × 0.37 / 0.06 = 12.3

En desviaciones estándar: medición 0.0159 mm, de pieza a pieza 0.118 mm. El error de medición es cerca del 13% de la desviación estándar total de una lectura individual.

## Cómo interpretar los resultados

### En palabras sencillas

El instrumento pasa: la banda es unas 12 veces más larga que ancha, el doble de la guía de 6. Las paredes de los tubos de verdad difieren, unos 0.37 mm de la más delgada a la más gruesa, mientras que las dos lecturas de un tubo difieren a lo más 0.03 mm. Las segundas lecturas no son más altas ni más bajas que las primeras en promedio, así que la banda queda justo sobre la diagonal. Por lo tanto, un estudio del espesor de pared estará estudiando la extrusora, no el instrumento. Si un punto hubiera quedado lejos de la banda, señalaría una mala lectura o un tubo que se movió, algo que conviene revisar antes de confiar en el resto.

### Los detalles

- **El instrumento pasa.** Una razón de largo a ancho de 12.3 es el doble de la guía de 6. El medidor puede distinguir estos tubos, así que un estudio de la variación del espesor estudiará el proceso, no el instrumento.
- **No hay sesgo entre lecturas.** La diferencia promedio de 0.002 mm es mínima comparada con las propias diferencias, así que la banda queda sobre la línea de 45°.
- **Cómo se ve una gráfica que no pasa.** Si las lecturas difirieran hasta ±0.10 mm, la banda sería unas tres veces más ancha y la razón bajaría a cerca de 4. Los puntos se verían como una nube gruesa y no como una línea delgada, y habría que mejorar la medición antes de cualquier estudio del proceso.
- **Busca puntos raros.** Un solo punto lejos de la línea apunta a una lectura mal tomada, una pieza que se movió o un problema de preparación en esa lectura. Averigua cuál antes de confiar en lo demás.
- **Lo que imprime StatLab.** Estadísticas › Herramientas de causa dominante › Gráfica de concordancia de mediciones con Lectura 1 y Lectura 2 da Δp = 0.52326 mm, Δm = 0.04243 mm y Δp/Δm = 12.33 para la banda que encierra todos los puntos (10.59 con seis desviaciones estándar), la desviación estándar de la medición, 0.01586 mm, frente a 0.11821 mm de los tubos, el 13.29% de la de una sola lectura, y la diferencia media de 0.00200 mm con una t pareada de 0.35 con 14 grados de libertad, p = 0.735: ninguna señal de que las segundas lecturas salgan más altas o más bajas que las primeras.

## Errores comunes

- **Elegir piezas demasiado parecidas.** Si los 15 tubos son casi iguales, L es pequeño y un instrumento perfectamente bueno no pasa la razón. Escoge piezas de todo el rango.
- **Dejar que el operador vea la primera lectura.** Conocer la primera respuesta jala la segunda hacia ella y hace que la banda parezca más angosta de lo que es.
- **Escalas distintas en los ejes.** En un eje estirado, la banda se inclina lejos de los 45° y su ancho es difícil de juzgar. Usa la misma escala en ambos ejes.
- **Confundirla con un estudio completo del sistema de medición.** Un operador midiendo dos veces solo muestra la repetibilidad. Las diferencias entre operadores, o entre días, necesitan un [estudio R&R](learn:gage-rr-crossed) o una gráfica que compare a un operador contra otro.

## Preguntas frecuentes

### ¿Por qué la guía es una razón de 6?

Es una regla práctica: cuando la dispersión de las piezas es al menos seis veces la dispersión del error de medición, la medición agrega poco a la variación que ves. La razón de rangos es una medida aproximada, así que trata los valores cercanos a 6 como límite y confirma con un [análisis del sistema de medición](learn:measurement-system-analysis-explained).

### ¿Cómo se compara con un estudio R&R?

Los dos separan la variación de la medición de la variación de las piezas. Un estudio R&R usa varios operadores y repeticiones y reporta desviaciones estándar y porcentajes. La gráfica de concordancia de mediciones es más rápida y más visual, y suele bastar para decidir si un instrumento puede sostener un estudio para generar pistas.

### ¿Puedo comparar dos instrumentos distintos con ella?

Sí. Mide cada pieza una vez en cada instrumento y grafica uno contra otro. Una banda paralela a la línea de 45° pero desplazada muestra un sesgo entre los instrumentos; una banda más ancha muestra que al menos uno de ellos repite mal.

### ¿Cuántas piezas necesito?

De quince a treinta piezas es lo típico. Más piezas dan una mejor imagen tanto del ancho de la banda como del rango de las piezas.
