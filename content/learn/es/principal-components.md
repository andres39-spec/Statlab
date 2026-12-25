---
title: Análisis de componentes principales (PCA) con un ejemplo
description: Qué son los componentes principales, cómo los obtiene el PCA de la matriz de correlación y cómo leer valores propios, cargas y puntuaciones, con un ejemplo.
slug: componentes-principales
category: multivariate
tools: stat.multivariate.principal-components
related: factor-analysis, cluster-variables, matrix-plot, t-squared-chart, correlation
updated: 2026-12-02
---

El **análisis de componentes principales** (PCA) reemplaza un conjunto de variables correlacionadas por unas pocas variables nuevas, los componentes principales, que no están correlacionadas entre sí y recogen la mayor parte de la variación. Cada componente es una suma ponderada de las variables originales. Cuando cinco pruebas de calidad de un material se mueven juntas por una o dos causas de fondo, el PCA muestra esas causas como uno o dos componentes, y puedes vigilar dos números en lugar de cinco.

## En palabras sencillas

Cuando sigues muchas mediciones que tienden a subir y bajar juntas, como cinco pruebas de laboratorio en cada lote de material, a menudo reflejan solo una o dos causas escondidas. Los componentes principales encuentran esas pocas direcciones de fondo y convierten las muchas mediciones en un par de puntuaciones resumen, así como la estatura y la complexión resumen casi todo lo que mide un sastre. Así puedes vigilar dos números en vez de cinco y detectar los lotes que son raros en conjunto.

## Cuándo usarlo

- Mides muchas características correlacionadas en cada pieza, lote o batch y quieres ver los patrones principales.
- Quieres reducir muchas variables a pocas antes de graficar, agrupar o hacer una regresión.
- Quieres encontrar lotes raros que se ven normales en cada variable por separado pero extraños en combinación.
- Quieres entradas para una gráfica de control multivariada, como una [gráfica T²](learn:t-squared-chart) de las puntuaciones de los componentes.

## Cómo funciona

1. **Estandariza.** Cuando las variables están en unidades distintas (g/10 min, MPa, %), el PCA trabaja con la matriz de correlación R, que es la matriz de covarianza de las variables estandarizadas. Usa la matriz de covarianza solo si todas las variables comparten unidad y escala.
2. **Descomposición en valores propios.** Resuelve R·v = λ·v. Cada vector propio v contiene los coeficientes de un componente; su valor propio λ es la varianza de ese componente. Con p variables estandarizadas, los valores propios suman p.
3. **Proporción de la variación.** El componente k explica λₖ / p de la variación total.
4. **Puntuaciones.** Cada observación recibe una puntuación en cada componente:

```formula
CPₖ = vₖ₁·z₁ + vₖ₂·z₂ + … + vₖₚ·zₚ
```

donde z son los valores estandarizados. La **carga** de una variable en un componente, v·√λ, es su correlación con ese componente.

En NumPy el núcleo es una línea: `w, V = np.linalg.eigh(R)`, y luego se ordenan los valores propios de mayor a menor.

El signo de un vector propio es arbitrario: multiplicar todo un componente por −1 da la misma solución, así que distintos programas pueden mostrar signos opuestos.

## Cómo hacerlo en StatLab

Pon una fila por pieza, lote o tanda y una columna por medición. Elige **Estadísticas › Multivariado › Componentes principales**, escoge de 2 a 50 columnas y elige la matriz de **correlación** (la predeterminada, para columnas en unidades distintas) o la de **covarianza** (para columnas en las mismas unidades). Las filas con un valor faltante en cualquiera de las columnas elegidas se dejan fuera, y StatLab dice cuántas. Si quieres, indica cuántos componentes describir y marca **Listar las puntuaciones de cada fila**. StatLab da los valores propios con sus proporciones y proporciones acumuladas, los vectores propios, la media y la desviación estándar de cada columna, la matriz misma, una gráfica de sedimentación con una línea en el valor propio promedio, una gráfica de las puntuaciones de los dos primeros componentes y una gráfica de cargas con los coeficientes de cada columna en ellos.

StatLab hace positivo el coeficiente más grande de cada vector propio (el primero, si dos son igual de grandes), así que los signos no cambian de una corrida a otra; otro programa puede mostrar cualquier componente con todos sus signos invertidos, y es el mismo componente. Sus puntuaciones se calculan con los valores centrados (estandarizados con la matriz de correlación), así que las puntuaciones de cada componente promedian 0; un programa que puntúa los valores crudos da puntuaciones que difieren de estas en una constante por componente. Cuando dos valores propios son iguales, cualquier dirección de su plano sirve igual que otra, así que StatLab no da vectores propios ni puntuaciones para esos componentes en lugar de un par arbitrario.

## Ejemplo

Una planta de compuestos analiza 30 lotes de una resina de polipropileno: índice de fluidez (MFI, g/10 min), densidad (g/cm³), resistencia a la tensión (MPa), elongación a la ruptura (%) y resistencia al impacto con muesca (kJ/m²):

| Lote | MFI | Densidad | Tensión | Elongación | Impacto |
| --- | --- | --- | --- | --- | --- |
| 1 | 11.5 | 0.9060 | 34.2 | 437 | 4.42 |
| 2 | 12.0 | 0.9054 | 32.8 | 429 | 4.72 |
| 3 | 12.2 | 0.9074 | 34.4 | 397 | 3.85 |
| 4 | 11.8 | 0.9038 | 32.9 | 487 | 4.70 |
| 5 | 10.4 | 0.9063 | 33.1 | 460 | 4.87 |
| 6 | 10.1 | 0.9051 | 33.4 | 471 | 5.42 |
| 7 | 15.5 | 0.9033 | 30.2 | 441 | 3.79 |
| 8 | 11.5 | 0.9024 | 31.1 | 482 | 4.83 |
| 9 | 13.2 | 0.9058 | 34.1 | 403 | 4.07 |
| 10 | 13.8 | 0.9095 | 36.3 | 331 | 3.44 |
| 11 | 11.0 | 0.9073 | 34.4 | 422 | 4.27 |
| 12 | 11.7 | 0.9021 | 31.0 | 475 | 5.03 |
| 13 | 12.4 | 0.9068 | 34.2 | 427 | 4.20 |
| 14 | 11.1 | 0.9044 | 33.9 | 488 | 4.62 |
| 15 | 13.1 | 0.9069 | 33.5 | 405 | 4.15 |
| 16 | 11.7 | 0.9061 | 34.8 | 449 | 4.57 |
| 17 | 10.8 | 0.9050 | 34.9 | 468 | 4.65 |
| 18 | 13.7 | 0.9036 | 32.2 | 426 | 3.95 |
| 19 | 10.1 | 0.9055 | 34.2 | 489 | 5.13 |
| 20 | 12.6 | 0.9042 | 32.7 | 452 | 4.30 |
| 21 | 11.6 | 0.9044 | 31.5 | 483 | 4.79 |
| 22 | 13.2 | 0.9060 | 32.5 | 378 | 3.81 |
| 23 | 11.6 | 0.9053 | 34.2 | 453 | 4.49 |
| 24 | 10.8 | 0.9053 | 33.3 | 505 | 5.04 |
| 25 | 12.1 | 0.9035 | 31.1 | 463 | 4.18 |
| 26 | 11.2 | 0.9038 | 30.4 | 500 | 4.63 |
| 27 | 11.4 | 0.9063 | 35.2 | 450 | 4.36 |
| 28 | 11.6 | 0.9086 | 35.9 | 403 | 3.99 |
| 29 | 11.6 | 0.9039 | 33.4 | 450 | 4.53 |
| 30 | 11.6 | 0.9050 | 33.0 | 469 | 4.59 |

Las pruebas están en unidades distintas, así que el análisis usa la matriz de correlación:

| | MFI | Densidad | Tensión | Elongación | Impacto |
| --- | --- | --- | --- | --- | --- |
| MFI | 1 | 0.02 | −0.20 | −0.60 | −0.79 |
| Densidad | 0.02 | 1 | 0.82 | −0.69 | −0.45 |
| Tensión | −0.20 | 0.82 | 1 | −0.46 | −0.22 |
| Elongación | −0.60 | −0.69 | −0.46 | 1 | 0.82 |
| Impacto | −0.79 | −0.45 | −0.22 | 0.82 | 1 |

Sus valores propios:

| Componente | Valor propio | Proporción | Acumulada |
| --- | --- | --- | --- |
| CP1 | 2.973 | 0.595 | 0.595 |
| CP2 | 1.658 | 0.332 | 0.926 |
| CP3 | 0.169 | 0.034 | 0.960 |
| CP4 | 0.116 | 0.023 | 0.983 |
| CP5 | 0.084 | 0.017 | 1.000 |

```chart
{"type": "bar", "title": "Gráfica de sedimentación de la matriz de correlación de la resina", "categories": ["CP1", "CP2", "CP3", "CP4", "CP5"], "values": [2.973, 1.658, 0.169, 0.116, 0.084], "yLabel": "Valor propio"}
```

Dos componentes explican el 92.6% de la variación, y son los únicos dos por encima del valor propio promedio de 1; los otros tres son pequeños. Sus coeficientes (vectores propios):

| Variable | CP1 | CP2 |
| --- | --- | --- |
| MFI | −0.341 | 0.602 |
| Densidad | −0.453 | −0.439 |
| Tensión | −0.338 | −0.587 |
| Elongación | 0.553 | −0.061 |
| Impacto | 0.507 | −0.312 |

- **CP1** es alto en lotes con mucha elongación y mucho impacto, y poca densidad y poca resistencia a la tensión: un eje tenaz contra rígido, congruente con diferencias de cristalinidad entre lotes.
- **CP2** es alto en lotes con mucha fluidez y poca resistencia a la tensión y densidad: un eje de fluidez, congruente con diferencias de peso molecular.

Graficar las puntuaciones de cada lote en los dos componentes muestra todos los lotes en una sola imagen:

```chart
{"type": "scatter", "title": "Puntuaciones de 30 lotes de resina en los dos primeros componentes", "x": [-0.43, 0.11, -2.25, 1.37, 0.88, 1.99, -0.66, 2.3, -1.72, -5.08, -1.05, 2.47, -1.29, 1.12, -1.74, -0.31, 0.58, -0.68, 1.64, 0.13, 1.62, -2.07, 0.03, 1.81, 0.83, 2.19, -0.58, -2.48, 0.58, 0.71], "y": [-0.69, 0.05, -0.32, 0.25, -1.27, -1.62, 4.0, 1.05, 0.56, -0.37, -1.24, 1.14, -0.27, -0.59, 0.4, -0.97, -1.27, 2.15, -1.86, 0.96, 0.46, 1.33, -0.54, -1.07, 1.56, 0.91, -1.18, -1.61, 0.1, -0.1], "xLabel": "CP1 (tenaz contra rígido)", "yLabel": "CP2 (fluidez)"}
```

Dos lotes se separan. El lote 10 (CP1 = −5.08) es el más rígido y frágil: densidad 0.9095 g/cm³, elongación 331% e impacto 3.44 kJ/m², contra promedios de 0.9053, 446% y 4.45. El lote 7 (CP2 = 4.00) tiene la mayor fluidez, MFI de 15.5 g/10 min contra un promedio de 11.9, con la menor resistencia a la tensión, 30.2 MPa. Ambos ameritan una llamada al proveedor.

## Cómo interpretar los resultados

### En palabras sencillas

Dos puntuaciones resumen cargan 93% de las diferencias entre los 30 lotes; las otras tres añaden poco. La primera puntuación opone lotes tenaces y elásticos contra lotes rígidos, fuertes y densos, probablemente por cómo se cristalizó la resina. La segunda opone lotes que fluyen con facilidad contra lotes fuertes, probablemente por el largo de las moléculas del plástico. En la gráfica de las dos puntuaciones, el lote 10 se aparta como el más rígido y frágil, y el lote 7 como el más fluido y débil. Vale la pena llamar al proveedor por ambos. Recuerda que las puntuaciones son patrones en los datos; lo que las causa te toca confirmarlo a ti.

### Los detalles

- **Decide cuántos componentes conservar.** Reglas comunes: conservar los componentes con valor propio mayor que el promedio (1 con matriz de correlación, la regla de Kaiser), buscar el codo en la gráfica de sedimentación, o conservar los suficientes para explicar de 80 a 90% de la variación. Aquí las tres apuntan a dos.
- **Nombra los componentes por sus coeficientes grandes.** Busca variables con coeficientes grandes del mismo signo o de signo opuesto y pregúntate qué causa física las movería así.
- **Usa la gráfica de puntuaciones para encontrar observaciones raras.** Los puntos lejos del centro en cualquier dirección combinan valores que rara vez van juntos.
- **Recuerda que los componentes no son causas.** Son direcciones de variación conjunta; el significado físico es tu interpretación.

## Errores comunes

- **Hacer PCA con la matriz de covarianza y unidades mezcladas.** La elongación, en cientos de por ciento, dominaría a la densidad, en milésimas.
- **Sobreinterpretar los componentes pequeños.** Los últimos componentes suelen recoger ruido de medición.
- **Dar significado a los signos entre programas.** Un componente y su negativo son la misma solución.
- **Usar muy pocas observaciones.** Con menos de unas cinco observaciones por variable, la matriz de correlación y sus vectores propios son inestables.

## Preguntas frecuentes

### ¿Qué diferencia hay entre PCA y análisis factorial?

El PCA reescribe los datos exactamente como componentes no correlacionados y conserva los que llevan más varianza. El [análisis factorial](learn:factor-analysis) supone un modelo con unos pocos factores ocultos más un error único para cada variable, y por lo general rota la solución para que sea más fácil de interpretar.

### ¿Uso la matriz de correlación o la de covarianza?

Usa la de correlación cuando las variables tienen unidades distintas o dispersiones muy diferentes, que es lo usual en datos de calidad. Usa la de covarianza cuando todas las variables son el mismo tipo de medición en la misma escala, como varios diámetros en mm.

### ¿Qué es una carga?

La carga de una variable en un componente es la correlación entre ambos, el coeficiente del vector propio por √λ. Aquí la densidad tiene una carga de −0.453 × √2.973 = −0.78 en CP1.

### ¿Se puede usar el PCA para monitorear un proceso?

Sí. Las puntuaciones de los primeros componentes se pueden graficar en una gráfica T², y la distancia de cada observación al espacio de los componentes (el error cuadrático de predicción) señala tipos nuevos de variación.
