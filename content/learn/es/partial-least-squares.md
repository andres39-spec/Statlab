---
title: Regresión por mínimos cuadrados parciales (PLS), con ejemplo
description: Cómo la regresión PLS predice una respuesta a partir de muchas variables de proceso correlacionadas, cómo elegir los componentes por validación cruzada.
slug: minimos-cuadrados-parciales
category: regression
tools: stat.regression.pls
related: regression-analysis, best-subsets, principal-components, correlation, matrix-plot
updated: 2026-12-27
---

La **regresión por mínimos cuadrados parciales (PLS)** predice una respuesta a partir de muchos predictores muy correlacionados entre sí, o que superan en número a las observaciones. En lugar de usar los predictores directamente, construye unas cuantas variables nuevas, llamadas componentes, como sumas ponderadas de los predictores elegidas para explicar la respuesta, y hace la regresión de la respuesta sobre ellas. Decides cuántos componentes conservar revisando qué tan bien predice el modelo datos que no ha visto.

## En palabras sencillas

A veces quieres predecir un resultado a partir de muchas señales que suben y bajan juntas, como cinco zonas de calentamiento que siempre van calientes o frías como grupo. Una ecuación ajustada común se confunde ahí y puede dar disparates, como darle el crédito a un calentador y culpar a su vecino. Los mínimos cuadrados parciales primero combinan las señales en unas cuantas puntuaciones resumen, elegidas porque ayudan a predecir el resultado, y luego predicen a partir de ellas. Conservas solo las puntuaciones que mejoran las predicciones en datos que el modelo no ha visto.

## Cuándo usarla

- Tus predictores se mueven juntos: temperaturas de zona a lo largo de un cañón, lecturas de sensores vecinos, absorbancias en longitudes de onda cercanas de un espectro.
- El [análisis de regresión](learn:regression-analysis) da un R² alto pero ningún coeficiente significativo, factores de inflación de la varianza (FIV) enormes y coeficientes con signos sin sentido físico.
- Tienes más predictores que filas, algo que los mínimos cuadrados ordinarios no pueden manejar.
- La meta es predecir (un sensor virtual, una prueba rápida de liberación) más que aislar el efecto de cada entrada.

Si los predictores solo están algo correlacionados y quieres saber cuáles importan, [mejores subconjuntos](learn:best-subsets) es más fácil de leer. Si quieres describir solo la estructura de los predictores, sin respuesta, usa [componentes principales](learn:principal-components).

## Cómo funciona

PLS trabaja con predictores estandarizados (cada uno centrado y dividido entre su desviación estándar) y con la respuesta tratada igual. Un algoritmo común, NIPALS para una sola respuesta, repite estos pasos para cada componente:

1. Calcula un vector de pesos w proporcional a Xᵀy, la covarianza de cada predictor con la respuesta, escalado a longitud 1.
2. Forma las puntuaciones del componente t = Xw: un número por fila, una suma ponderada de los predictores.
3. Hace la regresión de y sobre t, y de cada columna de predictores sobre t.
4. Quita de X y de y lo que t explica (deflación) y vuelve a empezar con el siguiente componente.

Después de A componentes, el modelo se puede reescribir como coeficientes comunes sobre los predictores estandarizados, o en unidades originales:

```formula
ŷ = ȳ + s(y)·(b₁z₁ + b₂z₂ + … + bₖzₖ),    zⱼ = (xⱼ − x̄ⱼ) / sⱼ
```

La diferencia con la regresión por [componentes principales](learn:principal-components) está en el paso 1: los componentes principales resumen X sin mirar y, mientras que PLS pondera los predictores según cómo se relacionan con y.

Con todos los componentes posibles, PLS da el mismo ajuste que los mínimos cuadrados, con todo y sus problemas de colinealidad. La ventaja viene de detenerse antes. Para elegir A, usa **validación cruzada dejando uno fuera**: reajusta el modelo n veces, dejando fuera una fila cada vez, predice esa fila y suma los errores de predicción al cuadrado en PRESS. Luego:

```formula
R²(pred) = 1 − PRESS / SCT
```

Elige el número de componentes con el R² predicho más alto, o el menor que quede cerca de él.

## Cómo hacerlo en StatLab

1. Pon una fila por lote (o muestra): una columna para cada señal y una para la respuesta. Deja vacía la respuesta en las filas que quieras predecir.
2. Elige **Estadísticas › Regresión › Mínimos cuadrados parciales…**, luego las **Respuestas (Y)** y los **Predictores continuos** (y los **Predictores categóricos**, como una máquina, si los hay).
3. En **Para elegir el número de componentes, apartar**, deja **Una fila a la vez**, o elige tramos de filas o los grupos de una columna cuando las filas vecinas se parecen (varias muestras de un mismo lote).
4. Marca **Predecir las filas que tienen todos los predictores pero ninguna respuesta** si escribiste alguna, y elige **Aceptar**.

StatLab da el R² y el R² predicho de cada número de componentes, el análisis de varianza, los coeficientes sin estandarizar y estandarizados con su VIP, los pesos y las cargas, las filas lejos del resto, las predicciones, y gráficas de la selección, de las predicciones hechas sin cada fila, de los coeficientes, de las puntuaciones, de las cargas y de los residuos.

## Ejemplo

Una línea de compuestos quiere predecir el índice de fluidez (IF, g/10 min) de cada lote de polipropileno a partir de ocho señales del extrusor, para corregir antes de que llegue el resultado del laboratorio. Tiene 20 lotes con el promedio de cada señal y el IF del laboratorio:

| Lote | Zona 1 (°C) | Zona 2 (°C) | Zona 3 (°C) | Zona 4 (°C) | Dado (°C) | Husillo (rpm) | Motor (A) | Presión de fundido (MPa) | IF |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 194.0 | 203.1 | 215.0 | 218.8 | 221.6 | 81 | 47.4 | 16.0 | 10.67 |
| 2 | 194.0 | 204.1 | 215.0 | 218.4 | 224.6 | 83 | 45.0 | 15.6 | 10.56 |
| 3 | 193.3 | 205.4 | 215.6 | 219.3 | 222.2 | 67 | 38.5 | 13.5 | 11.84 |
| 4 | 197.5 | 208.3 | 218.2 | 223.3 | 227.0 | 80 | 45.5 | 14.9 | 11.41 |
| 5 | 190.7 | 202.2 | 212.2 | 215.9 | 220.1 | 78 | 44.7 | 15.5 | 9.66 |
| 6 | 200.8 | 211.2 | 221.4 | 226.3 | 230.8 | 84 | 46.5 | 15.7 | 12.49 |
| 7 | 185.4 | 196.3 | 207.0 | 211.8 | 214.2 | 71 | 41.4 | 14.5 | 9.67 |
| 8 | 191.6 | 201.1 | 211.6 | 215.3 | 220.6 | 72 | 41.7 | 14.8 | 10.15 |
| 9 | 197.4 | 209.1 | 218.8 | 223.6 | 226.1 | 67 | 38.9 | 13.9 | 13.04 |
| 10 | 193.2 | 202.5 | 213.7 | 217.4 | 221.0 | 68 | 38.4 | 13.7 | 11.40 |
| 11 | 197.4 | 208.3 | 218.7 | 221.9 | 225.4 | 83 | 46.3 | 15.8 | 11.13 |
| 12 | 197.4 | 207.6 | 218.1 | 222.0 | 224.9 | 70 | 40.5 | 14.2 | 12.23 |
| 13 | 197.3 | 207.7 | 218.1 | 221.8 | 225.6 | 82 | 44.7 | 15.5 | 11.81 |
| 14 | 194.5 | 204.9 | 215.7 | 219.2 | 223.8 | 77 | 44.8 | 15.2 | 11.22 |
| 15 | 194.1 | 203.6 | 214.3 | 218.1 | 221.8 | 82 | 47.2 | 15.7 | 10.75 |
| 16 | 204.1 | 214.5 | 224.7 | 228.5 | 231.9 | 71 | 39.3 | 14.0 | 13.97 |
| 17 | 194.1 | 203.3 | 214.9 | 218.9 | 222.1 | 81 | 47.1 | 15.9 | 10.30 |
| 18 | 192.9 | 203.4 | 214.1 | 218.8 | 222.0 | 82 | 48.5 | 15.9 | 10.07 |
| 19 | 190.1 | 200.2 | 211.0 | 215.1 | 218.9 | 75 | 44.8 | 15.1 | 10.01 |
| 20 | 196.2 | 206.2 | 216.5 | 220.5 | 225.2 | 68 | 39.7 | 13.9 | 12.28 |

Las cinco temperaturas se correlacionan entre sí de 0.97 a 0.99, y la corriente del motor con la presión de fundido a 0.97. El IF va de 9.66 a 13.97, con una desviación estándar de 1.170 g/10 min.

**Los mínimos cuadrados con los ocho predictores** dan R² = 96.2%, pero ninguno de los ocho predictores tiene un valor p menor que 0.16, los FIV van de 21 a 224 y la temperatura del dado recibe un coeficiente negativo aunque el fundido más caliente fluye mejor (su correlación con el IF es +0.83). El R² predicho cae a 86.3%.

**PLS**, con validación cruzada dejando uno fuera:

| Componentes | R² (%) | R² pred. (%) |
| --- | --- | --- |
| 1 | 92.55 | 90.23 |
| 2 | 95.23 | 93.41 |
| 3 | 95.75 | 90.83 |
| 4 | 96.07 | 86.79 |
| 5 | 96.15 | 87.17 |
| 6 | 96.16 | 87.52 |

```chart
{"type": "lines", "title": "R² ajustado y de validación cruzada por número de componentes PLS", "x": ["1", "2", "3", "4", "5", "6"], "series": [{"name": "R²", "y": [92.55, 95.23, 95.75, 96.07, 96.15, 96.16]}, {"name": "R² predicho", "y": [90.23, 93.41, 90.83, 86.79, 87.17, 87.52]}], "xLabel": "Número de componentes", "yLabel": "Porcentaje"}
```

Dos componentes dan las mejores predicciones. Sus coeficientes estandarizados:

| Predictor | Zona 1 | Zona 2 | Zona 3 | Zona 4 | Dado | Husillo | Motor | Presión de fundido |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Coeficiente | 0.171 | 0.176 | 0.174 | 0.176 | 0.158 | −0.131 | −0.160 | −0.162 |
| VIP | 1.148 | 1.175 | 1.161 | 1.164 | 1.105 | 0.547 | 0.726 | 0.742 |

El error de predicción con validación cruzada, √(PRESS/n), es de 0.293 g/10 min para el modelo de dos componentes y de 0.422 g/10 min para los mínimos cuadrados.

Para un lote con las zonas a 196.0, 206.0, 216.5 y 220.5 °C, el dado a 224.5 °C, el husillo a 75 rpm, 43.0 A y 15.0 MPa, el modelo predice un IF de 11.51, y una medición nueva probablemente entre 10.93 y 12.10 g/10 min.

## Cómo interpretar los resultados

### En palabras sencillas

Dos puntuaciones resumen predicen mejor el índice de fluidez: una tercera o cuarta ajusta un poco mejor los 20 lotes pero predice peor los lotes nuevos, porque empieza a ajustar ruido. Los pesos tienen sentido físico: las cinco temperaturas suben la fluidez en cantidades parecidas, y las tres señales de carga la bajan, mientras que la ecuación ajustada común tenía un dado más caliente bajando la fluidez. Su error típico de predicción, probado en lotes que se dejaron fuera, es de unos 0.29 g/10 min, menor que el 0.42 de la ecuación común. Eso puede bastar para dirigir la línea, pero no para liberar producto sin el resultado del laboratorio.

### Los detalles

- **Elige los componentes por el R² predicho, no por el R².** El R² sigue subiendo con cada componente; el R² predicho llega a su máximo con dos y luego baja, porque los componentes siguientes empiezan a ajustar ruido.
- **Lee los coeficientes como un patrón.** Las cinco temperaturas reciben pesos positivos parecidos, y las tres señales de carga reciben pesos negativos. El modelo dice "el fundido más caliente fluye más, la carga más pesada fluye menos", lo que cuadra con la física, en lugar de premiar una zona y castigar a su vecina.
- **No busques valores p en los coeficientes PLS.** PLS no tiene pruebas t de sus coeficientes, y la prueba F del modelo completo es optimista, porque los componentes se construyeron mirando la respuesta. Para juzgar qué predictores importan, mira el tamaño de los coeficientes estandarizados o el VIP (importancia de la variable en la proyección), cuyos cuadrados promedian 1: aquí las cinco temperaturas pasan de 1. Después confirma con datos nuevos.
- **Compara el error de predicción con lo que necesitas.** Un error de unos 0.29 g/10 min frente a una especificación de, digamos, ±1.0 g/10 min puede bastar para guiar la línea, no para liberar producto.

## Errores comunes

- **Conservar demasiados componentes.** Con todos, PLS vuelve a ser mínimos cuadrados, con los mismos coeficientes inestables.
- **Saltarse la estandarización.** Sin ella, un predictor en unidades grandes (rpm) pesa más que uno en unidades pequeñas (MPa) sin razón.
- **Validar con los mismos datos.** La validación cruzada es lo mínimo; es mejor una prueba con lotes posteriores, porque los procesos derivan.
- **Usar PLS para probar causas.** Predice bien a partir de señales correlacionadas, pero no puede decir qué zona mueve de verdad el IF. Un experimento sí.
- **Ignorar valores atípicos.** Una lectura mala de un sensor puede doblar un componente. Grafica las puntuaciones y los residuos.

## Preguntas frecuentes

### ¿Qué diferencia hay entre PLS y la regresión por componentes principales?

Las dos comprimen predictores correlacionados en pocos componentes. Los componentes principales se eligen para explicar solo X; los componentes PLS se eligen para explicar y. PLS suele necesitar menos componentes para la misma predicción.

### ¿Cuántos componentes debo usar?

El número que maximiza el R² predicho con validación cruzada, o el menor que quede a uno o dos puntos de él. Aquí, dos.

### ¿PLS puede manejar más predictores que observaciones?

Sí. Es uno de sus usos principales, por ejemplo con cientos de longitudes de onda de un espectrómetro y unas pocas decenas de muestras. StatLab admite hasta 300 columnas de predictores.

### ¿PLS necesita datos con distribución normal?

No para ajustar y predecir. La distribución normal solo importa para los intervalos de predicción, que de todos modos son aproximados.

### ¿En qué difiere StatLab del software de calidad habitual?

El modelo es el mismo. StatLab vuelve a centrar y escalar las filas restantes cada vez que aparta algunas, así que una fila no opina en su propia predicción; muestra un R² predicho menor que 0 como es, donde otros escriben 0; y da el VIP de cada predictor. Con dos o más respuestas halla los pesos de cada componente exactamente, en vez de repetir un paso hasta que se asienta.
