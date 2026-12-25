---
title: Gráfica de dispersión agrupada: dispersión para miles de puntos
description: Cómo una gráfica de dispersión agrupada cuenta puntos en celdas para evitar la saturación, con 2,400 barrenos contra la temperatura del husillo.
slug: grafica-de-dispersion-agrupada
category: graphs
tools: graph.advanced.binned-scatterplot
related: scatterplot, heatmap, histogram, correlation, regression-analysis
updated: 2026-12-02
---

Una **gráfica de dispersión agrupada** es una [gráfica de dispersión](learn:scatterplot) para conjuntos de datos grandes. En lugar de dibujar cada punto, divide el plano en una cuadrícula de celdas pequeñas, rectángulos o hexágonos, cuenta los puntos de cada una y colorea cada celda según su conteo. Donde una gráfica de dispersión normal con miles de puntos se vuelve una mancha sólida, la versión agrupada muestra dónde los datos son densos y dónde escasos, como un [histograma](learn:histogram) en dos dimensiones.

## En palabras sencillas

Con miles de puntos, una gráfica de dispersión común se vuelve una mancha oscura donde los puntos se enciman, y no puedes saber dónde está la mayoría. Una gráfica de dispersión por casillas pone una cuadrícula sobre la gráfica, cuenta los puntos de cada cuadrito y lo colorea según su cuenta, más oscuro si hay más. Así ves dónde se amontonan los datos, hacia dónde se inclinan y dónde sale un rastro delgado de puntos raros.

## Cuándo usarla

- Tienes miles o millones de lecturas en pares, como datos de un medidor en línea, registros de sensores o de un banco de pruebas.
- Una gráfica de dispersión normal está saturada: los puntos se enciman tanto que 10 y 1,000 puntos en el mismo lugar se ven igual.
- Quieres ver la relación principal y también los grupos pequeños de puntos inusuales que una mancha escondería.
- Quieres resumir cómo cambia el promedio de Y a lo largo de X cuando hay demasiados puntos para juzgar a ojo.

## Cómo funciona

1. Elige un tamaño de celda en cada eje. Como en un histograma, celdas demasiado grandes esconden estructura y celdas demasiado pequeñas dejan casi todas con 0 o 1 punto.
2. Cuenta los puntos que caen en cada celda.
3. Colorea cada celda según su conteo con una escala secuencial, clara para pocos y oscura para muchos. Deja en blanco las celdas vacías. Cuando los conteos abarcan varios órdenes de magnitud, una escala de color logarítmica mantiene visibles las zonas escasas.
4. Las celdas hexagonales son una alternativa común a los rectángulos: cubren el plano con menos sesgo visual a lo largo de los ejes.

Otra gráfica, que a veces también se llama de dispersión agrupada, agrupa solo el eje X y dibuja la media de Y en cada intervalo de X. Muestra la forma de la relación promedio sin la dispersión. Ambas vistas ayudan, y el ejemplo usa las dos.

## Ejemplo

Una mandriladora da el acabado a un barreno con una tolerancia de ±10 µm. Un medidor en proceso registra la desviación respecto al nominal de cada pieza, junto con la temperatura del husillo. Dos semanas de producción dan 2,400 pares. Una gráfica de dispersión simple muestra una mancha diagonal oscura con algunos puntos sueltos a la izquierda. La versión agrupada, con celdas de 3 °C por 4 µm, cuenta:

| Desviación (µm) \ Temperatura | 22 a 25 °C | 25 a 28 °C | 28 a 31 °C | 31 a 34 °C | 34 a 37 °C |
| --- | --- | --- | --- | --- | --- |
| 8 a 12 | 0 | 0 | 0 | 1 | 0 |
| 4 a 8 | 0 | 0 | 30 | 144 | 11 |
| 0 a 4 | 2 | 22 | 504 | 660 | 14 |
| −4 a 0 | 32 | 102 | 485 | 186 | 1 |
| −8 a −4 | 93 | 48 | 31 | 3 | 0 |
| −12 a −8 | 30 | 1 | 0 | 0 | 0 |
| **Piezas** | 157 | 173 | 1,050 | 994 | 26 |

Coloreada por conteo, la cuadrícula muestra:

- **La masa principal** en dos celdas: 504 piezas a 28 a 31 °C y 660 a 31 a 34 °C, ambas con desviaciones de 0 a 4 µm. Casi la mitad de todas las piezas (48.5%) cae en estas dos celdas, algo que una gráfica de dispersión simple no puede mostrar porque ahí los puntos se dibujan unos sobre otros.
- **Una banda diagonal.** Las celdas densas suben hacia la derecha: a mayor temperatura, el barreno sale más grande.
- **Una cola escasa abajo a la izquierda.** Se fabricaron 330 piezas por debajo de 28 °C, casi todas en la primera hora después de cada arranque. Entre ellas están las 31 piezas por debajo de −8 µm, y 5 de esas quedan más allá del límite de −10 µm.

La desviación promedio en cada columna de temperatura hace explícita la tendencia: −5.84, −2.85, −0.09, 1.81 y 3.58 µm, de la columna más fría a la más caliente. Una recta de mínimos cuadrados con los 2,400 puntos tiene una pendiente de 0.90 µm por °C, y la correlación es 0.753. El husillo crece con el calor, y las piezas hechas antes de que se caliente salen chicas.

Siguen dos acciones: un ciclo de calentamiento antes de empezar a producir y, tal vez, una compensación térmica de unos −0.9 µm por °C en el control de la máquina. Ambas apuntan a la cola que reveló la gráfica agrupada.

## Cómo interpretar los resultados

### En palabras sencillas

La mayoría de los barrenos salen cerca de la medida: casi la mitad de todas las piezas cae en solo dos cuadritos, hechas entre 28 y 34 °C. Los cuadritos densos suben hacia la derecha: entre más caliente el husillo, más grande el barreno, cerca de 0.9 micrómetros por grado. Un rastro delgado va hacia abajo a la izquierda: las piezas hechas abajo de 28 °C, sobre todo en la primera hora después del arranque, salen chicas, y 5 de ellas quedaron fuera del límite. Un ciclo de calentamiento antes de producir quitaría ese rastro.

### Los detalles

- **Las celdas más oscuras** muestran dónde está la mayoría de los datos, el punto de operación normal.
- **La dirección de la banda densa** muestra la relación, igual que en una gráfica de dispersión.
- **Celdas claras aisladas** lejos de la banda son grupos pequeños o valores atípicos que vale la pena rastrear.
- **La leyenda de color** te dice cuántos puntos representa un tono; revisa si es lineal o logarítmica.
- **Los promedios por columna o fila** resumen la relación cuando la nube es demasiado ancha para juzgarla a ojo.

## Cómo dibujarla en StatLab

Elige **Gráfica › Gráficas avanzadas › Gráfica de dispersión agrupada** y da las columnas X y Y. Las celdas son rectángulos o hexágonos, y su tamaño se fija de una de tres maneras:

- **Automático:** un ancho de 3.5·s·n^(−1/4) en cada eje, con s la desviación estándar de sus valores y n el número de puntos (la regla de Scott para dos variables), redondeado hacia abajo a 1, 2, 2.5 o 5 veces una potencia de 10, para que los bordes caigan en números redondos. Para los barrenos da celdas más angostas que las de la tabla del ejemplo.
- **Un número de celdas** en cada eje.
- **Tus propios anchos**, con un borde inicial si lo quieres: 3 desde 22 °C y 4 desde −12 µm dibujan la tabla de arriba.

```formula
ancho de celda = 3.5 × s / n^(1/4)
```

Un valor justo en un borde pertenece a la celda de arriba. La escala de color es lineal o logarítmica, y las celdas vacías quedan en blanco. Encima se pueden dibujar las medias de Y en cada franja de X con sus errores estándar, y también la recta de mínimos cuadrados. El resultado nombra las celdas más llenas y cuántas reúnen la mitad de los puntos, y da la correlación y la recta calculadas con los puntos mismos. Un millón de filas tarda un momento, no minutos.

## Errores comunes

- **Celdas demasiado grandes.** Una cuadrícula de 3 × 3 de una relación curva parece una mancha. Prueba celdas más finas.
- **Celdas demasiado pequeñas.** Si casi todas las celdas tienen un solo punto, la gráfica vuelve a parecer una dispersión ruidosa.
- **Una escala de color lineal con conteos muy desiguales.** Una celda con 5,000 puntos hace que todas las de menos de 100 parezcan vacías. Usa una escala logarítmica.
- **Olvidar que una zona densa no es una zona buena.** La densidad muestra dónde opera el proceso, no dónde debería operar. Compara con la especificación.
- **Mezclar fuentes.** Dos máquinas en una gráfica pueden formar dos bandas encimadas; colorea o separa por fuente.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de dispersión agrupada y un mapa de calor?

Se parecen. Una gráfica de dispersión agrupada agrupa dos variables continuas y colorea por conteo. Un [mapa de calor](learn:heatmap) colorea una tabla cuyas filas y columnas suelen ser categorías, y sus celdas pueden contener cualquier valor, como una tasa o una media.

### ¿Cuándo uso celdas hexagonales?

Cuando quieres una imagen más suave. Los hexágonos encajan sin los bordes horizontales y verticales marcados de los rectángulos, así que los patrones diagonales se ven más naturales. Los rectángulos son más fáciles de tabular, como en el ejemplo.

### ¿Cuántos puntos necesito para una gráfica de dispersión agrupada?

Vale la pena a partir de unos miles de puntos. Con menos de unos cientos, una gráfica de dispersión normal, quizá con puntos semitransparentes, muestra más.

### ¿Todavía puedo calcular una correlación o una regresión?

Sí, con los datos originales, no con las celdas. Agrupar es solo para la imagen. Consulta [correlación](learn:correlation) y [regresión](learn:regression-analysis).
