---
title: Mapa de calor: patrones en una tabla de valores por color
description: Cómo un mapa de calor convierte una tabla en celdas de color, cómo elegir la escala y un ejemplo de rechazos por prensa y día que los promedios esconden.
slug: mapa-de-calor
category: graphs
tools: graph.advanced.heatmap
related: correlogram, contour-plot, wafer-plot, multi-vari-chart, cross-tabulation-chi-square, bar-chart
updated: 2026-12-25
---

Un **mapa de calor** muestra una tabla de números como una cuadrícula de celdas de color: filas para una categoría, columnas para otra y un color para cada valor. Las celdas más oscuras o intensas representan valores mayores, así que el ojo encuentra los puntos calientes, las franjas y los bloques en segundos, incluso en una tabla demasiado grande para leerla celda por celda. Sirve para cualquier tabla de dos entradas: tasa de defectos por máquina y hora, tiempo muerto por línea y semana, o las correlaciones entre muchas variables.

## En palabras sencillas

Un mapa de calor convierte una tabla de números en una cuadrícula de cuadros de color, más oscuros para valores más grandes, como un mapa del clima de una tabla. El ojo encuentra en segundos los puntos calientes, las franjas y los bloques, incluso en una tabla demasiado grande para leerla celda por celda. Sirve para cualquier tabla con una categoría a un lado y otra arriba, como los rechazos por máquina y día de la semana.

## Cuándo usarlo

- Tienes un valor para cada combinación de dos categorías, como prensa y día de la semana, y quieres ver dónde es alto.
- La tabla es demasiado grande para revisarla como números: 10 máquinas × 24 horas son 240 celdas.
- Buscas estructura: una fila completa (una máquina), una columna completa (un horario) o una sola celda que destaca.
- Quieres un panorama compacto para decidir dónde profundizar, antes de una [gráfica multi-vari](learn:multi-vari-chart) o una prueba formal.

## Cómo funciona

1. Organiza los datos como tabla: una fila por nivel de la primera categoría, una columna por nivel de la segunda, un valor por celda (un conteo, una tasa, una media).
2. Asigna a cada valor un color mediante una escala de color y rellena cada celda.
3. Añade una leyenda de color con valores, e imprime los números en las celdas cuando haya espacio.

Tres decisiones determinan lo que ve el lector:

- **Escala de color.** Una escala secuencial, de claro a oscuro en un solo tono, sirve para valores que van de bajo a alto, como las tasas. Una escala divergente, con dos tonos que se encuentran en un centro neutro, sirve para valores con un centro con significado, como desviaciones respecto al objetivo o correlaciones alrededor de cero. Las escalas de arcoíris no tienen un orden natural y crean fronteras falsas; evítalas. Revisa que la escala también se lea para personas con deficiencias en la visión del color.
- **Rango de la escala.** Una celda extrema puede dejar todas las demás del mismo color pálido. Considera recortar la escala, o mostrar un segundo mapa sin el valor extremo.
- **Orden de filas y columnas.** Conserva los órdenes naturales (horas, días, posiciones). Para categorías sin orden, ordenar por los promedios de filas y columnas, o agrupar las filas parecidas, hace visibles los bloques.

## Ejemplo

Una planta registra los rechazos por cada 1,000 piezas en cuatro prensas de estampado. Para buscar patrones por día, el ingeniero promedia ocho semanas de datos por prensa y día de la semana:

| Prensa | Lun | Mar | Mié | Jue | Vie | Sáb | Media |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | 4.2 | 3.1 | 2.8 | 2.6 | 2.3 | 3.0 | 3.00 |
| P2 | 3.9 | 3.1 | 3.3 | 3.4 | 3.0 | 4.9 | 3.60 |
| P3 | 8.4 | 3.5 | 3.0 | 2.6 | 3.3 | 2.8 | 3.93 |
| P4 | 4.2 | 3.2 | 3.6 | 3.6 | 2.9 | 3.0 | 3.42 |
| Media | 5.18 | 3.23 | 3.18 | 3.05 | 2.88 | 3.43 | 3.49 |

Dibujado como mapa de calor con una escala secuencial, aparecen tres rasgos a la vez:

1. **Una celda muy oscura:** P3 el lunes, con 8.4 rechazos por mil, más del doble del promedio de la planta de 3.49.
2. **Una columna del lunes más oscura.** Todas las prensas empeoran el lunes: 4.2, 3.9 y 4.2 para P1, P2 y P4, frente a sus promedios de martes a sábado de 2.76, 3.54 y 3.26. Eso apunta al arranque después del paro de fin de semana, como troqueles fríos o lubricación seca.
3. **Una celda medio oscura en sábado:** P2 con 4.9, lo que sugiere algo propio del equipo de fin de semana de P2 o del estado de la herramienta al final de la semana.

Los promedios por fila, solos, habrían señalado a P3 como la peor prensa (3.93). El mapa de calor muestra que P3 es normal de martes a sábado, con un promedio de 3.04, y que todo su problema es el lunes. Las preguntas útiles son sobre el arranque de P3 los lunes, no sobre P3 en general.

## Cómo interpretar los resultados

### En palabras sencillas

Saltan a la vista tres cosas. Una celda muy oscura: la prensa P3 los lunes, con 8.4 rechazos por millar, más del doble del promedio de la planta. Una columna de lunes más oscura: todas las prensas salen peor los lunes, lo que apunta al arranque después del fin de semana, como troqueles fríos o lubricación seca. Y una celda medio oscura: la prensa P2 los sábados. Mirando solo el promedio de cada prensa, la P3 parecería la peor en general, pero de martes a sábado es normal; todo su problema es el lunes. Así que estudia el arranque de los lunes de la P3 en lugar de la prensa en general, y revisa que cada celda oscura se base en suficientes piezas antes de actuar.

### Los detalles

- **Celdas sueltas** que destacan apuntan a una combinación específica: una máquina en un momento.
- **Filas o columnas completas** apuntan a un factor que actúa en todas partes: una máquina siempre peor, o un horario malo para todas.
- **Bloques** de color parecido, después de ordenar, muestran grupos de filas y columnas que se comportan igual.
- **Revisa los conteos detrás de cada celda.** Una tasa basada en pocas piezas es ruidosa, y una celda oscura puede ser azar. Confirma las celdas importantes con más datos o con una prueba como la [tabulación cruzada y chi-cuadrada](learn:cross-tabulation-chi-square) sobre los conteos.

## Errores comunes

- **Una escala de arcoíris.** El lector no puede saber si el amarillo es mayor que el verde; usa una escala de claro a oscuro.
- **Dejar que un valor extremo fije la escala.** Todo lo demás queda del mismo color. Recorta la escala o muestra esa celda aparte.
- **Esconder los números.** Los colores dan el patrón; imprime los valores cuando la tabla sea lo bastante pequeña, como aquí.
- **Comparar mapas con escalas distintas.** Dos mapas de calor lado a lado deben compartir una sola leyenda.
- **Mezclar denominadores muy distintos.** Una celda con 50 piezas y otra con 50,000 merecen distinta confianza. Señala las celdas de bajo volumen.

## Preguntas frecuentes

### ¿Qué dibuja StatLab con esta tabla?

Gráfica › Gráficas avanzadas › Mapa de calor toma los 24 promedios como filas de Prensa, Día y Tasa de rechazo. Cada celda es la media de sus filas (o su mediana, suma, cantidad, mínimo, máximo o desviación estándar; sin columna de valor, cuántas filas caen en ella), escrita en la celda cuando cabe, y las bandas de color se separan en números redondos. Junto al mapa da la media de cada fila y columna, la celda más alta, P3 el lunes con 8.4, con el promedio del resto de la fila de P3 (3.04) y del resto de la columna del lunes (4.1), para distinguir una celda caliente de una columna caliente, y la más baja, P1 el viernes con 2.3. Avisa que aquí cada celda tiene un solo valor; una celda con menos de 5 valores lleva un punto cuando otras tienen más. Una escala divergente alrededor de un centro que tú das, topes para los colores, y filas y columnas en el orden de los datos, ordenadas, por media o agrupadas son opciones del diálogo. El mapa no prueba nada: sigue con una [tabulación cruzada y chi-cuadrada](learn:cross-tabulation-chi-square) sobre los conteos.

### ¿Para qué se usa un mapa de calor en manufactura?

Para ver dónde y cuándo se concentran los problemas: defectos por máquina y turno, tiempo muerto por línea y semana, temperatura por zonas o correlaciones entre variables del proceso, como en un [correlograma](learn:correlogram).

### ¿Qué diferencia hay entre un mapa de calor y una gráfica de contorno?

Un mapa de calor colorea las celdas de una tabla cuyas filas y columnas pueden ser categorías. Una [gráfica de contorno](learn:contour-plot) muestra una respuesta continua sobre dos variables continuas, con líneas de igual valor.

### ¿Qué escala de color uso?

Secuencial (de claro a oscuro) para valores de bajo a alto; divergente (dos tonos alrededor de un centro neutro) para valores arriba y abajo de una referencia, como un objetivo o cero.

### ¿Debo ordenar filas y columnas?

Conserva los órdenes naturales, como el tiempo. Si no los hay, ordena por promedios o agrupa las filas parecidas para que los patrones formen bloques.
