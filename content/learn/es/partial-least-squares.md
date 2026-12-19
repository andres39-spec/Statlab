---
title: Regresión por mínimos cuadrados parciales (PLS), con ejemplo
description: Cómo la regresión PLS predice una respuesta a partir de muchas variables de proceso correlacionadas, cómo elegir los componentes por validación cruzada.
slug: minimos-cuadrados-parciales
category: regression
tools: stat.regression.pls
related: regression-analysis, best-subsets, principal-components, correlation, matrix-plot
updated: 2026-12-02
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

PLS trabaja con predictores estandarizados (cada uno centrado y dividido entre su desviación estándar) y una respuesta centrada. Un algoritmo común, NIPALS para una sola respuesta, repite estos pasos para cada componente:

1. Calcula un vector de pesos w proporcional a Xᵀy, la covarianza de cada predictor con la respuesta, escalado a longitud 1.
2. Forma las puntuaciones del componente t = Xw: un número por fila, una suma ponderada de los predictores.
3. Hace la regresión de y sobre t, y de cada columna de predictores sobre t.
4. Quita de X y de y lo que t explica (deflación) y vuelve a empezar con el siguiente componente.

Después de A componentes, el modelo se puede reescribir como coeficientes comunes sobre los predictores estandarizados, o en unidades originales:

```formula
ŷ = ȳ + b₁z₁ + b₂z₂ + … + bₖzₖ,    zⱼ = (xⱼ − x̄ⱼ) / sⱼ
```

La diferencia con la regresión por [componentes principales](learn:principal-components) está en el paso 1: los componentes principales resumen X sin mirar y, mientras que PLS pondera los predictores según cómo se relacionan con y.

Con todos los componentes posibles, PLS da el mismo ajuste que los mínimos cuadrados, con todo y sus problemas de colinealidad. La ventaja viene de detenerse antes. Para elegir A, usa **validación cruzada dejando uno fuera**: reajusta el modelo n veces, dejando fuera una fila cada vez, predice esa fila y suma los errores de predicción al cuadrado en PRESS. Luego:

```formula
R²(pred) = 1 − PRESS / SCT
```

Elige el número de componentes con el R² predicho más alto, o el menor que quede cerca de él.

## Ejemplo

Una línea de compuestos quiere predecir el índice de fluidez (IF, g/10 min) de cada lote de polipropileno a partir de ocho señales del extrusor, para corregir antes de que llegue el resultado del laboratorio. Tiene 20 lotes con el promedio de cada señal y el IF del laboratorio. Los primeros cinco:

| Lote | Zona 1 (°C) | Zona 2 (°C) | Zona 3 (°C) | Zona 4 (°C) | Dado (°C) | Husillo (rpm) | Motor (A) | Presión de fundido (MPa) | IF |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 194.0 | 203.1 | 215.0 | 218.8 | 221.6 | 81 | 47.4 | 16.0 | 10.67 |
| 2 | 194.0 | 204.1 | 215.0 | 218.4 | 224.6 | 83 | 45.0 | 15.6 | 10.56 |
| 3 | 193.3 | 205.4 | 215.6 | 219.3 | 222.2 | 67 | 38.5 | 13.5 | 11.84 |
| 4 | 197.5 | 208.3 | 218.2 | 223.3 | 227.0 | 80 | 45.5 | 14.9 | 11.41 |
| 5 | 190.7 | 202.2 | 212.2 | 215.9 | 220.1 | 78 | 44.7 | 15.5 | 9.66 |

Las cinco temperaturas se correlacionan entre sí de 0.96 a 0.99, y la corriente del motor con la presión de fundido a 0.95. El IF va de 9.66 a 13.89, con una desviación estándar de 1.085 g/10 min.

**Los mínimos cuadrados con los ocho predictores** dan R² = 94.7%, pero ninguno de los ocho predictores tiene un valor p menor que 0.2, los FIV van de 18 a 81 y la temperatura del dado recibe un coeficiente negativo aunque el fundido más caliente fluye mejor (su correlación con el IF es +0.82). El R² predicho cae a 81.9%.

**PLS**, con validación cruzada dejando uno fuera:

| Componentes | R² (%) | R² pred. (%) |
| --- | --- | --- |
| 1 | 88.48 | 85.35 |
| 2 | 91.47 | 88.11 |
| 3 | 94.14 | 87.24 |
| 4 | 94.48 | 86.12 |
| 5 | 94.65 | 83.10 |
| 6 | 94.68 | 82.16 |

```chart
{"type": "lines", "title": "R² ajustado y de validación cruzada por número de componentes PLS", "x": ["1", "2", "3", "4", "5", "6"], "series": [{"name": "R²", "y": [88.48, 91.47, 94.14, 94.48, 94.65, 94.68]}, {"name": "R² predicho", "y": [85.35, 88.11, 87.24, 86.12, 83.1, 82.16]}], "xLabel": "Número de componentes", "yLabel": "Porcentaje"}
```

Dos componentes dan las mejores predicciones. Sus coeficientes estandarizados:

| Predictor | Zona 1 | Zona 2 | Zona 3 | Zona 4 | Dado | Husillo | Motor | Presión de fundido |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Coeficiente | 0.162 | 0.166 | 0.164 | 0.181 | 0.157 | −0.126 | −0.195 | −0.214 |

El error de predicción con validación cruzada, √(PRESS/n), es de 0.365 g/10 min para el modelo de dos componentes y de 0.451 g/10 min para los mínimos cuadrados.

## Cómo interpretar los resultados

### En palabras sencillas

Dos puntuaciones resumen predicen mejor el índice de fluidez: una tercera o cuarta ajusta un poco mejor los 20 lotes pero predice peor los lotes nuevos, porque empieza a ajustar ruido. Los pesos tienen sentido físico: las cinco temperaturas suben la fluidez en cantidades parecidas, y las tres señales de carga la bajan, mientras que la ecuación ajustada común tenía un dado más caliente bajando la fluidez. Su error típico de predicción, probado en lotes que se dejaron fuera, es de unos 0.37 g/10 min, menor que el 0.45 de la ecuación común. Eso puede bastar para dirigir la línea, pero no para liberar producto sin el resultado del laboratorio.

### Los detalles

- **Elige los componentes por el R² predicho, no por el R².** El R² sigue subiendo con cada componente; el R² predicho llega a su máximo con dos y luego baja, porque los componentes siguientes empiezan a ajustar ruido.
- **Lee los coeficientes como un patrón.** Las cinco temperaturas reciben pesos positivos parecidos, y las tres señales de carga reciben pesos negativos. El modelo dice "el fundido más caliente fluye más, la carga más pesada fluye menos", lo que cuadra con la física, en lugar de premiar una zona y castigar a su vecina.
- **No busques valores p en los coeficientes PLS.** La salida estándar de PLS no tiene pruebas t. Para juzgar qué predictores importan, mira el tamaño de los coeficientes estandarizados o las puntuaciones VIP (importancia de la variable en la proyección), y confirma con datos nuevos.
- **Compara el error de predicción con lo que necesitas.** Un error de unos 0.37 g/10 min frente a una especificación de, digamos, ±1.0 g/10 min puede bastar para guiar la línea, no para liberar producto.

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

Sí. Es uno de sus usos principales, por ejemplo con cientos de longitudes de onda de un espectrómetro y unas pocas decenas de muestras.

### ¿PLS necesita datos con distribución normal?

No para ajustar y predecir. La distribución normal solo importa si construyes intervalos de predicción, que entonces son aproximados.
