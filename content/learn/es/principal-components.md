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

## Ejemplo

Una planta de compuestos analiza 30 lotes de una resina de polipropileno: índice de fluidez (MFI), densidad, resistencia a la tensión, elongación a la ruptura y resistencia al impacto con muesca. La matriz de correlación de las cinco pruebas:

| | MFI | Densidad | Tensión | Elongación | Impacto |
| --- | --- | --- | --- | --- | --- |
| MFI | 1 | −0.01 | −0.27 | −0.54 | −0.62 |
| Densidad | −0.01 | 1 | 0.77 | −0.66 | −0.51 |
| Tensión | −0.27 | 0.77 | 1 | −0.46 | −0.36 |
| Elongación | −0.54 | −0.66 | −0.46 | 1 | 0.86 |
| Impacto | −0.62 | −0.51 | −0.36 | 0.86 | 1 |

Los valores propios de esta matriz:

| Componente | Valor propio | Proporción | Acumulada |
| --- | --- | --- | --- |
| CP1 | 2.947 | 0.589 | 0.589 |
| CP2 | 1.571 | 0.314 | 0.904 |
| CP3 | 0.222 | 0.044 | 0.948 |
| CP4 | 0.149 | 0.030 | 0.978 |
| CP5 | 0.111 | 0.022 | 1.000 |

```chart
{"type": "bar", "title": "Gráfica de sedimentación de la matriz de correlación de la resina", "categories": ["CP1", "CP2", "CP3", "CP4", "CP5"], "values": [2.947, 1.571, 0.222, 0.149, 0.111], "yLabel": "Valor propio"}
```

Dos componentes explican el 90.4% de la variación; los otros tres son pequeños. Sus coeficientes (vectores propios):

| Variable | CP1 | CP2 |
| --- | --- | --- |
| MFI | 0.263 | 0.679 |
| Densidad | 0.469 | −0.378 |
| Tensión | 0.375 | −0.559 |
| Elongación | −0.549 | −0.138 |
| Impacto | −0.518 | −0.255 |

- **CP1** es alto en lotes densos y resistentes, con poca elongación y poco impacto: un eje rígido contra tenaz, congruente con diferencias de cristalinidad entre lotes.
- **CP2** es alto en lotes con mucha fluidez y poca resistencia a la tensión: un eje de fluidez, congruente con diferencias de peso molecular.

Graficar las puntuaciones de cada lote en los dos componentes muestra todos los lotes en una sola imagen:

```chart
{"type": "scatter", "title": "Puntuaciones de 30 lotes de resina en los dos primeros componentes", "x": [2.64, -3.79, -0.44, -0.71, -0.88, -1.61, 0.27, -0.92, -0.04, 5.59, 0.07, -1.48, 0.17, -0.08, -1.36, -0.67, -0.25, -1.45, 1.12, -1.31, -0.02, 2.92, -0.12, -1.26, -0.35, 1.1, 1.88, 1.73, -0.43, -0.31], "y": [-0.45, 1.8, -1.46, -0.15, -0.63, -0.59, 4.29, -0.8, 0.42, -0.46, -0.45, -0.6, 1.32, 1.29, 0.55, -0.13, -1.11, -0.73, -0.88, -1.8, 0.54, -0.01, -0.93, 0.17, 0.76, 0.51, -0.67, 2.19, -0.49, -1.48], "xLabel": "CP1 (rígido contra tenaz)", "yLabel": "CP2 (fluidez)"}
```

Dos lotes se separan. El lote 10 (CP1 = 5.59) es el más rígido y frágil: densidad 0.9106 g/cm³, elongación 318% e impacto 2.92 kJ/m², contra promedios de 0.9051, 449% y 4.48. El lote 7 (CP2 = 4.29) tiene la mayor fluidez, MFI de 15.7 g/10 min contra un promedio de 12.0, con baja resistencia a la tensión. Ambos ameritan una llamada al proveedor.

## Cómo interpretar los resultados

### En palabras sencillas

Dos puntuaciones resumen cargan 90% de las diferencias entre los 30 lotes; las otras tres añaden poco. La primera puntuación opone lotes rígidos, fuertes y densos contra lotes tenaces y elásticos, probablemente por cómo se cristalizó la resina. La segunda opone lotes que fluyen con facilidad contra lotes fuertes, probablemente por el largo de las moléculas del plástico. En la gráfica de las dos puntuaciones, el lote 10 se aparta como el más rígido y frágil, y el lote 7 como el más fluido y débil. Vale la pena llamar al proveedor por ambos. Recuerda que las puntuaciones son patrones en los datos; lo que las causa te toca confirmarlo a ti.

### Los detalles

- **Decide cuántos componentes conservar.** Reglas comunes: conservar los componentes con valor propio mayor que 1 (con matriz de correlación), buscar el codo en la gráfica de sedimentación, o conservar los suficientes para explicar de 80 a 90% de la variación. Aquí las tres apuntan a dos.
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

La carga de una variable en un componente es la correlación entre ambos, el coeficiente del vector propio por √λ. Aquí la densidad tiene una carga de 0.469 × √2.947 = 0.80 en CP1.

### ¿Se puede usar el PCA para monitorear un proceso?

Sí. Las puntuaciones de los primeros componentes se pueden graficar en una gráfica T², y la distancia de cada observación al espacio de los componentes (el error cuadrático de predicción) señala tipos nuevos de variación.
