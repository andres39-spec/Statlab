---
title: Regresión de mejores subconjuntos y Cp de Mallows
description: Cómo la regresión de mejores subconjuntos compara todas las combinaciones de predictores y cómo leer R², R² ajustado, R² predicho, S y Cp de Mallows.
slug: regresion-de-mejores-subconjuntos
category: regression
tools: stat.regression.best-subsets
related: regression-analysis, fitted-line-plot, partial-least-squares, correlation, matrix-plot
updated: 2026-12-02
---

La **regresión de mejores subconjuntos** ajusta un modelo de regresión para cada combinación de tus predictores candidatos y lista los mejores de cada tamaño, para que veas qué entradas se ganan su lugar antes de quedarte con un modelo. No elige el modelo final por ti. Te da una lista corta, con estadísticos como el R² ajustado y el Cp de Mallows, para escoger con criterio de ingeniería.

## En palabras sencillas

Cuando cinco ajustes podrían afectar un resultado, ¿cuáles deben entrar en tu fórmula? Los mejores subconjuntos prueban todas las combinaciones, cada ajuste solo, cada par, cada trío y así, y listan las pocas mejores de cada tamaño. Ves cuánto aporta de verdad cada ajuste adicional, así que puedes detenerte donde agregar más ya no ayuda. Te da una lista corta para elegir con tu conocimiento del proceso, no una respuesta final.

## Cuándo usarla

- Tienes de cinco a quince predictores candidatos, a menudo de registros históricos del proceso, y no sabes cuáles importan.
- Varios predictores están relacionados entre sí y quieres ver cuál de un grupo relacionado funciona mejor.
- Quieres verificar una regresión por pasos, que agrega o quita un término a la vez y puede pasar por alto una buena combinación.
- Quieres un modelo pequeño que prediga casi tan bien como el completo, porque cada predictor del modelo es una cosa más que controlar y medir.

Con k candidatos hay 2ᵏ − 1 modelos, así que el método sirve para un número moderado de predictores. Con decenas de predictores correlacionados, mejor revisa [mínimos cuadrados parciales](learn:partial-least-squares).

## Cómo funciona

Para cada tamaño de modelo (1 predictor, 2 predictores, etc.), el método ajusta cada combinación por mínimos cuadrados, como en el [análisis de regresión](learn:regression-analysis), y conserva la o las dos con el R² más alto. Para cada una reporta:

- **R²**: la proporción de la variación explicada. Siempre sube con más términos, así que úsalo solo para comparar modelos del mismo tamaño.
- **R² (ajustado)**: el R² penalizado por el número de términos. Puede bajar cuando un término aporta poco.
- **R² (predicho)**: qué tan bien predice el modelo cada fila cuando esa fila se deja fuera del ajuste. Delata el sobreajuste.
- **S**: la desviación estándar de los residuos, en las unidades de la respuesta.
- **Cp de Mallows**: compara el error del modelo con el del modelo completo, que sirve como estimación del ruido puro:

```formula
Cp = SCEₚ / MCE(completo) − (n − 2p)
```

Aquí SCEₚ es la suma de cuadrados del error del modelo candidato, p el número de sus coeficientes contando la constante y MCE(completo) el cuadrado medio del error del modelo con todos los predictores. Un modelo que no deja fuera nada importante tiene un Cp cercano a p. Un Cp muy por encima de p indica que el modelo está sesgado: le falta un término que importa. El modelo completo siempre tiene Cp = p exactamente, así que el Cp no puede juzgarlo.

## Ejemplo

Una celda de moldeo tiene registros de 20 corridas de una tapa de polipropileno, con cinco predictores candidatos y el alabeo medido (mm):

| Corrida | Fusión (°C) | Molde (°C) | Presión de sostenimiento (MPa) | Tiempo de sostenimiento (s) | Enfriamiento (s) | Alabeo (mm) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 216 | 45 | 51 | 2.7 | 25 | 1.92 |
| 2 | 221 | 60 | 58 | 3.7 | 24 | 1.79 |
| 3 | 235 | 65 | 64 | 3.4 | 15 | 2.01 |
| 4 | 214 | 40 | 69 | 3.9 | 17 | 2.10 |
| 5 | 209 | 45 | 86 | 5.2 | 15 | 1.90 |
| 6 | 234 | 75 | 78 | 4.0 | 21 | 1.41 |
| 7 | 218 | 45 | 64 | 4.0 | 11 | 2.29 |
| 8 | 214 | 45 | 51 | 2.8 | 11 | 2.54 |
| 9 | 233 | 80 | 56 | 3.5 | 16 | 1.84 |
| 10 | 233 | 65 | 90 | 4.9 | 14 | 1.63 |
| 11 | 232 | 55 | 68 | 4.5 | 23 | 1.87 |
| 12 | 229 | 60 | 78 | 4.8 | 21 | 1.71 |
| 13 | 229 | 65 | 52 | 2.8 | 18 | 2.15 |
| 14 | 226 | 50 | 51 | 3.2 | 20 | 2.12 |
| 15 | 225 | 45 | 84 | 5.6 | 20 | 1.77 |
| 16 | 234 | 70 | 74 | 5.3 | 22 | 1.47 |
| 17 | 236 | 65 | 62 | 2.6 | 24 | 1.79 |
| 18 | 236 | 60 | 63 | 4.1 | 12 | 2.35 |
| 19 | 238 | 75 | 54 | 3.3 | 19 | 1.79 |
| 20 | 225 | 60 | 57 | 3.2 | 12 | 2.16 |

En estos registros la temperatura de fusión y la del molde se mueven juntas (correlación 0.82), y lo mismo la presión y el tiempo de sostenimiento (0.87), porque los operadores suelen cambiarlas en pareja. Los dos mejores modelos de cada tamaño:

| Vars | Predictores | R² (%) | R² ajust. (%) | R² pred. (%) | Cp | S (mm) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Enfriamiento | 40.1 | 36.8 | 25.6 | 137.1 | 0.2285 |
| 1 | Presión de sost. | 30.7 | 26.9 | 16.3 | 161.1 | 0.2457 |
| 2 | Presión de sost., Enfriamiento | 71.5 | 68.2 | 61.7 | 58.7 | 0.1620 |
| 2 | Tiempo de sost., Enfriamiento | 61.5 | 57.0 | 48.8 | 84.3 | 0.1884 |
| 3 | Molde, Presión de sost., Enfriamiento | 92.4 | 91.0 | 88.6 | 7.4 | 0.0862 |
| 3 | Molde, Tiempo de sost., Enfriamiento | 84.5 | 81.5 | 76.7 | 27.7 | 0.1234 |
| 4 | Fusión, Molde, Presión de sost., Enfriamiento | 94.5 | 93.0 | 89.8 | 4.1 | 0.0759 |
| 4 | Molde, Presión de sost., Tiempo de sost., Enfriamiento | 92.4 | 90.4 | 86.2 | 9.4 | 0.0890 |
| 5 | Los cinco | 94.5 | 92.6 | 88.4 | 6.0 | 0.0783 |

```chart
{"type": "lines", "title": "R² ajustado y predicho del mejor modelo de cada tamaño", "x": ["1", "2", "3", "4", "5"], "series": [{"name": "R² ajustado", "y": [36.8, 68.2, 91.0, 93.0, 92.6]}, {"name": "R² predicho", "y": [25.6, 61.7, 88.6, 89.8, 88.4]}], "xLabel": "Número de predictores", "yLabel": "Porcentaje"}
```

Destaca el modelo de cuatro predictores con temperatura de fusión, temperatura del molde, presión de sostenimiento y tiempo de enfriamiento: tiene el R² ajustado y el predicho más altos, la S más pequeña y Cp = 4.1, cerca de su p = 5. Ajustado por sí solo da:

```formula
Alabeo = 2.536 + 0.00845·Fusión − 0.01634·Molde − 0.01372·Presión − 0.03705·Enfriamiento
```

Los cuatro términos tienen valores p menores que 0.05 (la temperatura de fusión es el más débil, con 0.031), y los FIV de las temperaturas de fusión y del molde son de alrededor de 3.2 por su correlación. Los criterios AICc y BIC descritos en el [análisis de regresión](learn:regression-analysis) apuntan al mismo modelo.

## Cómo interpretar los resultados

### En palabras sencillas

Tres ajustes explican la mayor parte del alabeo: la temperatura del molde, la presión de sostenimiento y el tiempo de enfriamiento juntos explican cerca de 92%, mientras que el mejor ajuste solo explica cerca de 40%. Agregar la temperatura de fusión sube eso un poco, a cerca de 94.5%, y todavía vale la pena; el quinto ajuste ya no ayuda. La presión y el tiempo de sostenimiento suben y bajan juntos en estos registros, así que los datos no pueden decir cuál actúa de verdad; eso se resuelve con un experimento.

### Los detalles

- **Busca el codo.** El R² ajustado sube con fuerza hasta tres predictores y luego casi no se mueve. Un modelo más allá del codo compra poca predicción a cambio de otra entrada que controlar.
- **Compara Cp con p.** El modelo de tres predictores tiene Cp = 7.4 frente a p = 4, señal de que deja fuera algo real (la temperatura de fusión). El 4.1 del modelo de cuatro predictores está cerca de su 5.
- **Lee los pares de modelos parecidos.** La presión y el tiempo de sostenimiento compiten por el mismo lugar: con la presión dentro, el tiempo no aporta nada (compara las dos filas de cuatro predictores). Los datos no alcanzan a separarlos del todo, así que confirma con un experimento cuál de los dos actúa.
- **Prefiere el R² predicho cuando no coincide con el ajustado.** El R² ajustado del modelo completo está cerca del mejor, pero su R² predicho baja, señal típica de un término que ajusta ruido.
- **Reajusta y revisa el modelo elegido.** Mejores subconjuntos no muestra gráficas de residuos. Ajusta el modelo que escogiste con el [análisis de regresión](learn:regression-analysis) y revisa sus residuos.

## Errores comunes

- **Tomar la primera fila como la respuesta.** Dos modelos separados por un pelo de R² pueden diferir mucho en costo y en sentido. Elige entre los cercanos con conocimiento del proceso.
- **Juzgar el modelo completo por su Cp.** Su Cp siempre es igual a p, por construcción.
- **Meter demasiados candidatos para los datos.** Con 20 filas y 15 candidatos, alguna combinación ajustará bien el ruido por casualidad.
- **Leer causalidad en los registros.** La temperatura de fusión se gana su lugar aquí, pero en estos registros se mueve junto con la del molde. Solo un experimento diseñado puede separarlas con confianza.

## Preguntas frecuentes

### ¿Qué es un buen Cp de Mallows?

Un valor cercano a p, el número de coeficientes contando la constante, y de preferencia pequeño. Un Cp mucho mayor que p indica que al modelo le falta un término importante. Un Cp menor que p suele ser solo variación aleatoria.

### ¿Es mejor que la regresión por pasos?

Revisa todas las combinaciones, así que no puede perder el mejor modelo de cada tamaño como puede pasarle a la regresión por pasos. Por pasos es más rápida con muchos predictores. Muchos ingenieros corren ambas y se fijan en dónde coinciden.

### ¿Puede incluir términos cuadráticos o interacciones?

Sí, si los agregas como columnas candidatas. Respeta la jerarquía: un modelo con un término cuadrático también debe tener el término lineal.

### ¿Por qué cambia un coeficiente de un modelo a otro?

Los predictores correlacionados se reparten el crédito. Aquí el coeficiente de la temperatura del molde es −0.0126 mm/°C cuando está sola y −0.0163 mm/°C en el modelo de cuatro predictores, porque la temperatura de fusión, que sube con la del molde en estos registros, empuja el alabeo en sentido contrario. Compara coeficientes solo dentro del modelo que elegiste.
