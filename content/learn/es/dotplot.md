---
title: Gráfica de puntos (dotplot): qué es y cómo interpretarla
description: Qué muestra una gráfica de puntos, cómo se apilan los puntos sobre una recta numérica, un ejemplo con 25 tiempos de ciclo y cuándo supera a un histograma.
slug: grafica-de-puntos
category: graphs
tools: graph.dotplot
related: histogram, individual-value-plot, boxplot, descriptive-statistics, run-chart
updated: 2026-12-02
---

Una **gráfica de puntos** (dotplot) coloca un punto por cada valor sobre una recta numérica y apila los puntos que caen en el mismo lugar. Muestra cada observación, así que ves de una vez el centro, la dispersión, los grupos, los huecos y los valores sueltos, sin nada escondido dentro de una barra. Funciona mejor con muestras pequeñas y medianas, de unos 10 a 100 valores.

## En palabras sencillas

Una gráfica de puntos pone un punto por cada valor sobre una recta numérica y apila los puntos que caen en el mismo lugar, como canicas que se acumulan en ranuras. Como cada valor queda a la vista, ves de inmediato dónde están la mayoría de los valores, qué tanto se dispersan y cualquier grupo, hueco o valor suelto. Funciona mejor con unos 10 a 100 valores.

## Cuándo usarla

- Tienes muy pocos valores para un [histograma](learn:histogram) confiable, digamos menos de 30 a 50.
- Quieres ver cada resultado individual, por ejemplo las últimas 20 mediciones de una inspección de primera pieza.
- Quieres comparar algunos grupos en la misma escala, como tiempos de ciclo de dos operadores o dos dispositivos, con una fila de puntos por grupo.
- Necesitas detectar valores repetidos, que a menudo revelan redondeo o un instrumento de poca resolución.

## Cómo funciona

1. Dibuja un eje horizontal que cubra el rango de los datos.
2. Divide el eje en intervalos angostos. Si los datos se registran con una resolución fija, el intervalo natural es esa resolución, y cada valor posible tiene su propia columna.
3. Coloca un punto sobre el eje por cada valor, apilándolo encima de cualquier punto que ya esté en el mismo intervalo.

Una gráfica de puntos es un histograma con intervalos muy angostos en el que cada unidad de altura es un punto visible. Con muestras grandes las pilas crecen demasiado, así que cada punto puede representar varias observaciones; la gráfica debe indicarlo en su leyenda. Cuando graficas varios grupos, cada uno tiene su propia fila (o panel) con la misma escala horizontal, lo que hace justa la comparación.

Otra gráfica, también llamada gráfica de puntos, muestra un valor resumen por categoría como un punto sobre una línea, como alternativa ligera a una [gráfica de barras](learn:bar-chart). Este artículo trata la versión de distribución.

## Ejemplo

Una estación de ensamble tiene un takt time de 48 segundos. Un supervisor cronometra 25 ciclos consecutivos, en segundos:

| Tiempo de ciclo (s) | | | | |
| --- | --- | --- | --- | --- |
| 44 | 45 | 43 | 46 | 44 |
| 45 | 47 | 44 | 45 | 43 |
| 46 | 45 | 44 | 52 | 45 |
| 46 | 44 | 43 | 45 | 47 |
| 45 | 44 | 58 | 46 | 45 |

Como el cronómetro marca segundos enteros, cada segundo tiene su propia columna de puntos:

```chart
{"type": "scatter", "title": "Gráfica de puntos del tiempo de ciclo", "x": [43, 43, 43, 44, 44, 44, 44, 44, 44, 45, 45, 45, 45, 45, 45, 45, 45, 46, 46, 46, 46, 47, 47, 52, 58], "y": [1, 2, 3, 1, 2, 3, 4, 5, 6, 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 1, 2, 1, 1], "xLabel": "Tiempo de ciclo (s)", "yLabel": "Frecuencia"}
```

Las frecuencias por segundo son 3, 6, 8, 4 y 2 de 43 a 47 s, y luego un ciclo de 52 s y otro de 58 s. La gráfica muestra dos cosas distintas de un vistazo:

- Un grupo principal compacto de 43 a 47 s, centrado en 45 s, holgadamente dentro del takt de 48 s.
- Dos ciclos largos, de 52 y 58 s, separados del resto por un hueco claro.

Las estadísticas resumen desdibujan esta imagen. La media de los 25 ciclos es 45.64 s y la desviación estándar 3.15 s. Sin los dos ciclos largos, la media es 44.83 s y la desviación estándar solo 1.15 s. Los dos ciclos largos casi triplican la desviación estándar, así que un plan de capacidad basado en 3.15 s trataría los ciclos normales como mucho más variables de lo que son. La siguiente pregunta del supervisor no es "¿por qué varía la estación?", sino "¿qué pasó en los ciclos 14 y 23?". En este caso, el operador recordó que las dos veces se atascó el alimentador de tornillos.

## Cómo interpretar los resultados

### En palabras sencillas

La mayoría de los ciclos se acumulan entre 43 y 47 segundos, centrados en 45, holgadamente dentro del takt de 48 segundos. Dos ciclos, de 52 y 58 segundos, quedan aparte tras un hueco claro. Solo esos dos casi triplican la dispersión típica: con ellos la desviación estándar, la distancia típica de un ciclo al promedio, es de 3.15 segundos; sin ellos es de 1.15. Así que la pregunta útil no es por qué varía la estación, sino qué pasó en esos dos ciclos. Rastréalos en sus registros antes de planear la producción con la dispersión más ancha.

### Los detalles

- **Centro y dispersión del grupo principal.** ¿Dónde se amontona la mayoría de los puntos y qué tan ancho es el montón?
- **Huecos.** Un tramo vacío entre grupos de puntos sugiere dos condiciones distintas, no un solo proceso con una cola larga.
- **Puntos aislados.** Vale la pena rastrear en su registro un punto solitario lejos del resto. Si los datos están en orden de tiempo, anota su posición y revisa también una [gráfica de corridas](learn:run-chart).
- **Columnas altas con vecinas vacías.** Valores que se amontonan en pocas posiciones con huecos entre ellas indican redondeo o un instrumento de poca resolución, más que algo del proceso.
- **Comparación de grupos.** Con una fila por grupo en una sola escala, compara directamente sus centros y dispersiones, y revisa si un grupo concentra todos los puntos inusuales.

## Errores comunes

- **Usar una gráfica de puntos para cientos de valores.** Las pilas se vuelven torres y los puntos empiezan a representar varios valores. Cambia a un histograma o a una [gráfica de caja](learn:boxplot).
- **Graficar grupos en escalas distintas.** Dos filas solo se comparan con justicia cuando comparten el mismo eje.
- **Ver grupos donde solo hay redondeo.** Si los valores se registraron a 0.5 mm, los puntos solo pueden caer en posiciones de medio milímetro; las columnas regulares son un rasgo del instrumento, no del proceso.
- **Ignorar el orden en el tiempo.** Una gráfica de puntos, como un histograma, descarta el orden de los datos. Una deriva y un proceso estable pueden verse igual.
- **Borrar los puntos sueltos.** Los valores alejados suelen ser los más informativos. Elimina un valor solo cuando sepas que es un error de captura o de medición.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de puntos y un histograma?

Ambos muestran la distribución de una variable. Un histograma agrupa los valores en intervalos y dibuja barras; una gráfica de puntos mantiene visible cada valor como un punto. Usa una gráfica de puntos para muestras pequeñas y un histograma cuando tengas más de unos 50 a 100 valores.

### ¿Cuántos datos puede mostrar una gráfica de puntos?

Es más clara con unos 10 a 100 valores. Más allá, las pilas crecen y cada punto puede representar varios valores, lo que la hace más difícil de leer que un histograma.

### ¿Qué diferencia hay entre una gráfica de puntos y una gráfica de valores individuales?

Una gráfica de puntos apila los puntos a lo largo de un eje horizontal. Una [gráfica de valores individuales](learn:individual-value-plot) muestra cada grupo como una columna vertical de puntos, por lo general con un pequeño desplazamiento lateral, y facilita comparar muchos grupos lado a lado.

### ¿Por qué mis puntos forman columnas espaciadas con regularidad?

Porque los datos se registraron con una resolución fija, como segundos enteros o 0.01 mm. Cada columna es una lectura posible. Si solo aparecen tres o cuatro columnas, la medición puede ser demasiado gruesa para mostrar la variación del proceso.
