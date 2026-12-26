---
title: Estadísticas tabuladas: medias y dispersión por grupo en una tabla
description: Cómo resumir mediciones por uno, dos o tres factores, por qué un margen no es el promedio de los promedios, y un ejemplo de recubrimiento por línea y turno.
slug: estadisticas-tabuladas
category: basic-statistics
tools: stat.tables.tabulated
related: descriptive-statistics, tally, cross-tabulation-chi-square, graph-builder, heatmap, one-way-anova
updated: 2026-12-25
---

Las **estadísticas tabuladas** acomodan estadísticos de resumen, como la cantidad, la media y la desviación estándar, en una tabla con una línea o celda por grupo: por línea de producción, por línea y turno, o por línea, turno y proveedor. Responden la pregunta de todos los días, "¿cómo está cada grupo?", con números que puedes citar, y agregan márgenes: los mismos estadísticos de todos los grupos juntos.

## En palabras sencillas

Tienes un montón de mediciones y quieres verlas ordenadas: el promedio de esta máquina, el de aquel turno, en cuántas piezas descansa cada uno. Las estadísticas tabuladas reparten las filas en grupos y calculan los mismos pocos números para cada uno, como una boleta con una línea por alumno y otra para todo el salón. Muestran cómo está cada grupo; no dicen si sus diferencias son más que suerte.

## Cuándo usarlo

- Quieres la cantidad, el promedio y la dispersión de una medición por máquina, turno, proveedor o producto.
- Quieres ver dos factores a la vez: ¿el tercer turno sale alto en todas las líneas, o en una?
- Necesitas cifras para un informe junto a una gráfica, como una [gráfica de caja](learn:boxplot) o un [mapa de calor](learn:heatmap).
- Estás por hacer un ANOVA y quieres revisar cuántos valores tiene cada grupo.

Para contar categorías en vez de resumir mediciones, usa un [recuento](learn:tally) o una [tabulación cruzada](learn:cross-tabulation-chi-square).

## Cómo funciona

1. Elige de uno a tres factores: columnas de categorías, como texto o números. Un factor da una línea por grupo; dos, una cuadrícula de filas por columnas; tres, una cuadrícula por cada nivel del tercero y otra con todos.
2. Elige las columnas por resumir y los estadísticos: cantidad, valores faltantes, suma, media, desviación estándar, varianza, mínimo, cuartiles, mediana, máximo, y el porcentaje de cada celda en su fila, su columna o su tabla.
3. Cada celda toma los valores de sus propias filas, y cada margen los valores de todas sus filas juntas.

El margen no es el promedio de los promedios de las celdas. Pesa cada celda por cuántos valores tiene:

```formula
x̄(margen) = Σ nᵢ x̄ᵢ / Σ nᵢ
```

Con grupos iguales coinciden. Con grupos desiguales pueden separarse, incluso tanto como para invertir una comparación: una máquina mejor en cada producto puede verse peor en total porque le tocó más del difícil. Esa es la paradoja de Simpson, y las celdas junto a los márgenes son la forma de detectarla.

## Ejemplo

Una planta de recubrimiento trabaja con dos líneas, A y B, en tres turnos. Un ingeniero mide 4 paneles por línea y turno, 24 en total, y registra el espesor del recubrimiento (µm) y la temperatura del horno (°C):

| Línea | Turno | Espesor (µm) | Temperatura del horno (°C) |
| --- | --- | --- | --- |
| A | 1 | 51.7 · 49.8 · 50.2 · 52.1 | 182.8 · 181.9 · 182.6 · 183.4 |
| A | 2 | 52.2 · 51.0 · 51.9 · 50.7 | 183.2 · 182.4 · 181.5 · 181.1 |
| A | 3 | 50.4 · 51.2 · 50.8 · 50.9 | 180.9 · 181.5 · 181.6 · 181.1 |
| B | 1 | 52.0 · 53.1 · 54.5 · 51.2 | 184.0 · 188.0 · 185.9 · 184.5 |
| B | 2 | 53.6 · 53.3 · 53.2 · 51.3 | 185.4 · 189.1 · 186.9 · 185.1 |
| B | 3 | 55.4 · 55.5 · 57.1 · 54.5 | 187.5 · 186.4 · 188.8 · 184.3 |

Media del espesor por línea y turno:

| Línea | Turno 1 | Turno 2 | Turno 3 | Todos |
| --- | --- | --- | --- | --- |
| A | 50.95 | 51.45 | 50.83 | 51.08 |
| B | 52.70 | 52.85 | 55.63 | 53.73 |
| Todos | 51.83 | 52.15 | 53.23 | 52.40 |

Desviación estándar del espesor:

| Línea | Turno 1 | Turno 2 | Turno 3 | Todos |
| --- | --- | --- | --- | --- |
| A | 1.12 | 0.71 | 0.33 | 0.77 |
| B | 1.43 | 1.05 | 1.08 | 1.77 |
| Todos | 1.51 | 1.12 | 2.67 | 1.90 |

La línea B recubre en promedio 2.65 µm más grueso que la A. Las celdas dicen dónde: los turnos 1 y 2 de la línea B promedian 52.70 y 52.85 µm, mientras que su turno 3 promedia 55.63. La línea A no muestra nada parecido, 50.83 µm en el turno 3. Así que la fila "Todos", donde el turno 3 parece apenas 1 µm más alto, esconde un problema que es de una línea en un turno.

Las dispersiones cuentan lo mismo desde otro lado. Dentro de una celda la desviación estándar es de cerca de 1 µm, pero la de todo el turno 3 junto es de 2.67 µm, porque mezcla dos líneas separadas por casi 5 µm.

## Cómo interpretar los resultados

### En palabras sencillas

La línea B deja una capa más gruesa que la A, 53.73 contra 51.08 micrómetros en promedio. La mayor parte viene de un solo lugar: la línea B en su tercer turno, con 55.63, mientras sus otros dos turnos andan cerca de 53. El tercer turno de la línea A no sale más grueso que los demás, así que la causa es algo que hace la línea B en ese turno, no el turno en sí. Cada grupo tiene solo 4 paneles, así que mide más antes de cambiar algo, y haz una prueba que distinga una diferencia real de la suerte.

### Los detalles

- **Lee las celdas antes que los márgenes.** Un margen promedia sobre el otro factor y puede esconder o inventar una diferencia.
- **Mira la N de cada celda.** Una media de 4 valores con desviación estándar de 1 µm se mueve cerca de 0.5 µm por puro azar (s/√n).
- **Compara la dispersión dentro de las celdas con la de un margen.** La desviación estándar de un margen suma las diferencias entre sus celdas a la dispersión dentro de ellas, así que un margen mucho más ancho que sus celdas es señal de que las celdas están en niveles distintos.
- **Prueba antes de actuar.** Para un factor, el [ANOVA de un factor](learn:one-way-anova) compara las medias y la [prueba de varianzas iguales](learn:test-for-equal-variances) las dispersiones. Para dos o tres, el [modelo lineal general](learn:general-linear-model) separa el efecto de cada factor de su interacción, y sigue siendo justo cuando los grupos tienen tamaños distintos.

## Errores comunes

- **Promediar los promedios.** La media de las medias de las celdas es la media total solo cuando cada celda tiene la misma cantidad de valores.
- **Citar una media sin su cantidad.** Un promedio de 2 piezas y uno de 200 se ven iguales en una tabla.
- **Partir los datos hasta que algo destaque.** Tres factores de cinco niveles hacen 125 celdas, y la más alta de 125 es alta por pura suerte. Decide qué comparar antes de mirar.
- **Olvidar los valores faltantes.** Agrega N* para ver qué grupos perdieron lecturas; si uno perdió muchas, pregunta por qué.

## Preguntas frecuentes

### ¿Qué diferencia hay entre las estadísticas tabuladas y las descriptivas?

Las [estadísticas descriptivas](learn:descriptive-statistics) resumen columnas completas. Las tabuladas dan los mismos números para cada grupo y combinación de grupos, acomodados para compararlos.

### ¿Qué da StatLab?

Estadísticas › Tablas › Estadísticas tabuladas toma de uno a tres factores, hasta 20 columnas numéricas y cualquiera de 14 estadísticos. Un factor da una tabla por columna, con una línea por nivel y un estadístico en cada columna; dos factores, una tabla por estadístico, filas por columnas con los márgenes; tres factores, esas tablas para cada nivel del tercero y para todos juntos. Las filas a las que les falta un factor se dejan fuera y se cuentan.

### ¿Por qué una celda aparece como un asterisco?

No tiene de dónde calcular: la combinación nunca ocurrió, o se pidió la desviación estándar de un solo valor.

### ¿Cuántos factores conviene usar?

Uno o dos, casi siempre. Con tres, cada celda descansa en pocos valores y las tablas cuestan de leer; un [mapa de calor](learn:heatmap) o una [gráfica de interacción](learn:interaction-plot) muestra dos factores más rápido.
