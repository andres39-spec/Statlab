---
title: Gráfica de dispersión: cómo ver la relación entre dos variables
description: Cómo una gráfica de dispersión muestra la relación entre dos variables, cómo leer dirección, fuerza y curvatura, y un ejemplo de avance contra rugosidad.
slug: grafica-de-dispersion
category: graphs
tools: graph.scatterplot
related: correlation, fitted-line-plot, regression-analysis, matrix-plot, bubble-plot, binned-scatterplot
updated: 2026-12-02
---

Una **gráfica de dispersión** dibuja pares de mediciones como puntos: una variable en el eje horizontal, la otra en el vertical, un punto por cada fila de datos. Es la imagen básica de una relación. En unos segundos muestra si las dos variables se mueven juntas, qué tan estrechamente, si el patrón es recto o curvo y si algún punto rompe el patrón.

## En palabras sencillas

Una gráfica de dispersión pone un punto por artículo, con una medición a lo ancho y la otra hacia arriba, como graficar la estatura de cada persona contra su talla de zapato. En unos segundos muestra si las dos mediciones suben y bajan juntas, qué tan de cerca, si el patrón es recto o curvo, y si algún punto se aparta de él.

## Cuándo usarla

- Sospechas que una entrada del proceso influye en una salida: temperatura y dureza, avance y rugosidad, humedad y adherencia.
- Quieres revisar una relación antes de calcular una [correlación](learn:correlation) o ajustar una [regresión](learn:regression-analysis), ya que ambas resumen un patrón que quizá no existe.
- Comparas dos mediciones de las mismas piezas, como un medidor en línea contra el laboratorio.
- Buscas grupos o valores atípicos que solo aparecen al ver dos variables juntas.

## Cómo funciona

1. Pon en el eje horizontal la variable que controlas o que sospechas que es la causa (X), y en el vertical el resultado (Y).
2. Dibuja un punto por fila en (x, y).
3. Si quieres, añade una recta de mínimos cuadrados, ŷ = b₀ + b₁x, que minimiza la suma de las distancias verticales al cuadrado entre los puntos y la recta.
4. Si quieres, marca los grupos (máquina, turno, lote) con símbolos o colores distintos.

La correlación de Pearson r resume qué tan cerca de una recta quedan los puntos, de −1 a +1:

```formula
r = Σ (xᵢ − x̄)(yᵢ − ȳ) / √( Σ (xᵢ − x̄)² × Σ (yᵢ − ȳ)² )
```

r² es la parte de la variación de Y que explica la recta. Ambos solo tienen sentido cuando la imagen muestra un patrón más o menos recto y sin puntos extremos.

## Ejemplo

Un taller da el acabado a flechas de acero en un torno CNC. El plano permite una rugosidad máxima de Ra 1.6 µm. Para elegir el avance de acabado, un programador tornea dos flechas con cada uno de ocho avances y mide Ra:

| Avance (mm/rev) | 0.10 | 0.12 | 0.14 | 0.16 | 0.18 | 0.20 | 0.22 | 0.24 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Ra, flecha 1 (µm) | 1.07 | 1.53 | 1.31 | 1.62 | 1.68 | 2.08 | 2.27 | 2.23 |
| Ra, flecha 2 (µm) | 1.13 | 1.41 | 1.51 | 1.71 | 1.90 | 2.24 | 2.29 | 2.68 |

```chart
{"type": "scatter", "title": "Gráfica de dispersión de rugosidad contra avance", "x": [0.10, 0.10, 0.12, 0.12, 0.14, 0.14, 0.16, 0.16, 0.18, 0.18, 0.20, 0.20, 0.22, 0.22, 0.24, 0.24], "y": [1.07, 1.13, 1.53, 1.41, 1.31, 1.51, 1.62, 1.71, 1.68, 1.9, 2.08, 2.24, 2.27, 2.29, 2.23, 2.68], "fit": true, "xLabel": "Avance (mm/rev)", "yLabel": "Ra (µm)"}
```

Los puntos suben de forma constante de izquierda a derecha, con una dispersión moderada alrededor de la recta. Los números coinciden con la imagen:

- Correlación r = 0.957, así que r² = 0.917: la recta explica cerca del 92% de la variación de la rugosidad en este rango.
- Recta de mínimos cuadrados: Ra = 0.181 + 9.470 × avance. Cada 0.01 mm/rev adicional de avance añade unos 0.095 µm de rugosidad.
- Los puntos se dispersan alrededor de la recta con una desviación estándar de 0.140 µm.

La recta llega a 1.6 µm con un avance de 0.150 mm/rev. Ese avance pondría la flecha promedio justo en el límite, así que cerca de la mitad de las flechas fallaría. Con 0.12 mm/rev la recta predice 1.32 µm, dos desviaciones estándar residuales por debajo del límite, que es una elección más segura. Observa que una flecha a 0.12 ya marcó 1.53 µm: las piezas individuales varían alrededor de la recta, y el margen tiene que cubrir eso.

La teoría de maquinado dice que la rugosidad crece con el cuadrado del avance, así que la curva real se dobla hacia arriba. En este rango angosto una recta es una aproximación razonable, pero no debe extenderse a avances fuera de 0.10 a 0.24 mm/rev.

## Cómo interpretar los resultados

### En palabras sencillas

La rugosidad sube de forma constante conforme aumenta el avance, y la línea recta explica cerca de 92% de las diferencias de rugosidad en el rango probado: cada 0.01 mm por vuelta extra añade unos 0.095 micrómetros. La línea alcanza el límite de 1.6 micrómetros con 0.15 mm por vuelta, pero ahí cerca de la mitad de las flechas fallarían, porque las flechas sueltas se dispersan alrededor de la línea. Con 0.12 mm por vuelta la línea predice 1.32, un margen más seguro, aunque una flecha ahí ya marcó 1.53. La rugosidad en realidad se curva hacia arriba con el avance, así que no extiendas la línea más allá de los avances probados.

### Los detalles

- **Dirección.** Puntos que suben hacia la derecha indican una relación positiva; que bajan, una negativa.
- **Fuerza.** Una banda angosta indica una relación fuerte; una nube redonda, poca o ninguna.
- **Forma.** Busca curvas, mesetas o umbrales. Una recta y r solo describen patrones rectos.
- **Dispersión a lo largo de X.** Un abanico que se abre al crecer X indica que la variación depende de X, lo cual importa para predecir.
- **Puntos inusuales.** Un punto lejos del patrón, sobre todo en un extremo de X, puede cambiar mucho por sí solo la recta y r.
- **Grupos.** Dos nubes separadas, por ejemplo una por máquina, pueden crear una correlación que no existe dentro de ninguno de los grupos. Marca los grupos y vuelve a mirar.

## Errores comunes

- **Confundir correlación con causa.** Aquí el avance se fijó a propósito, así que una lectura causal es razonable. Con datos recogidos tal como llegaron, una tercera variable, como el desgaste de la herramienta o el lote de material, puede mover a ambas.
- **Extrapolar la recta.** El ajuste solo describe el rango que probaste.
- **Confiar en r sin ver la gráfica.** Imágenes muy distintas, incluida una curva o un solo punto extremo, pueden tener la misma r.
- **Puntos encimados.** Con miles de filas, los puntos se amontonan y esconden la densidad. Usa una [gráfica de dispersión agrupada](learn:binned-scatterplot) o transparencia.
- **Invertir los ejes para un ajuste.** Hacer la regresión de Y sobre X no es lo mismo que de X sobre Y. Pon la respuesta en el eje vertical.

## Preguntas frecuentes

### ¿Qué muestra una gráfica de dispersión?

La relación entre dos variables numéricas medidas en los mismos elementos: dirección, fuerza, forma y puntos inusuales.

### ¿Cuál es un buen valor de correlación?

Depende del propósito. Para verificar una calibración quizá necesites r mayor que 0.99; para una entrada del proceso entre varias, r = 0.5 puede importar. Mira siempre la gráfica y prueba si r difiere de cero con el análisis de [correlación](learn:correlation).

### ¿Cómo grafico más de dos variables?

Usa una [gráfica de matriz](learn:matrix-plot) para todos los pares a la vez, una [gráfica de burbujas](learn:bubble-plot) para añadir una tercera variable como tamaño del punto, o símbolos distintos para una variable de agrupación.

### ¿Qué diferencia hay entre una gráfica de dispersión y una gráfica de línea ajustada?

Una gráfica de dispersión muestra los puntos, con una recta simple si quieres. Una [gráfica de línea ajustada](learn:fitted-line-plot) es parte de un análisis de regresión: muestra la ecuación ajustada y el R², y puede añadir bandas de confianza y de predicción y ajustes curvos (cuadráticos o cúbicos).
