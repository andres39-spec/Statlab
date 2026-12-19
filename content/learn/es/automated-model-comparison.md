---
title: Comparación automática de modelos con validación cruzada
description: Cómo comparar con justicia regresión, árboles, bosques y potenciación con validación cruzada de k grupos y R² de prueba, y cómo elegir el modelo a usar.
slug: comparacion-automatica-de-modelos
category: predictive
tools: stat.predictive.model-comparison
related: gradient-boosting, random-forest, decision-tree, regression-analysis, best-subsets
updated: 2026-12-02
---

La **comparación automática de modelos** ajusta varios modelos candidatos a los mismos datos y los ordena según qué tan bien predicen filas con las que no se ajustaron, normalmente con validación cruzada de k grupos. Te protege de elegir el modelo que solo memoriza los datos, y muestra si un modelo complejo de verdad le gana a uno sencillo por lo suficiente para que valga la pena. La decisión final sigue siendo tuya: la exactitud es un criterio, y el uso que tendrá el modelo es otro.

## En palabras sencillas

Cuando varios tipos de modelo podrían predecir lo mismo, ¿en cuál confiar? Un modelo puede verse excelente solo porque memorizó los datos con los que se construyó, como un estudiante que memorizó el examen del año pasado y reprueba uno nuevo. La comparación automática de modelos prueba cada modelo con datos que no ha visto: esconde una parte de los datos, construye el modelo con el resto, revisa sus predicciones en la parte escondida y repite hasta que cada parte se escondió una vez. Gana el modelo que mejor predice los datos escondidos, y tú decides si su ventaja vale su complejidad.

## Cuándo usarla

- Quieres predecir una respuesta con datos de proceso y no sabes qué tipo de modelo le queda.
- Necesitas evidencia de que un modelo de aprendizaje automático justifica su complejidad frente a una ecuación de [regresión](learn:regression-analysis).
- Tienes que reportar qué tan exacto será un modelo de predicción con piezas nuevas.

## Cómo funciona

**Validación cruzada de k grupos.** Divide las filas al azar en k grupos, normalmente 5 o 10. Para cada grupo, ajusta el modelo con los otros k − 1 grupos y predice el grupo reservado. Cada fila termina con exactamente una predicción fuera de grupo, hecha por un modelo que nunca la vio.

```formula
ŷ₍₋ₖ₎ᵢ = predicción para la fila i del modelo ajustado sin su grupo k
R² de prueba = 1 − Σ (yᵢ − ŷ₍₋ₖ₎ᵢ)² / Σ (yᵢ − ȳ)²
RMSE = √( Σ (yᵢ − ŷ₍₋ₖ₎ᵢ)² / n )
```

Tres reglas hacen justa la comparación:

- **Los mismos grupos para todos los modelos.** Así las diferencias vienen de los modelos y no de la suerte de la división, y puedes comparar grupo por grupo.
- **Todo lo que aprende de los datos ocurre dentro de los grupos.** Eso incluye elegir términos, el número de árboles o la profundidad. Ajustar con todos los datos y luego validar filtra información y favorece al modelo. Ajustar dentro de cada grupo de entrenamiento se llama validación cruzada anidada.
- **Las filas que van juntas se quedan juntas.** Las mediciones repetidas de una pieza, o las piezas consecutivas de una corrida, van al mismo grupo; si el proceso deriva, valida con datos posteriores.

Para un resultado pasa/no pasa, usa la pérdida logarítmica o la fracción de defectos atrapados con una tasa de falsas alarmas aceptable, no la exactitud simple.

## Ejemplo

Los datos son 200 piezas moldeadas con su alabeo (mm) y cinco entradas de proceso, simulados con una estructura conocida (los mismos datos de los artículos de [bosque aleatorio](learn:random-forest) y [potenciación del gradiente](learn:gradient-boosting)). Se compararon cinco modelos con los mismos 5 grupos:

| Modelo | R² de entrenamiento | R² de VC | RMSE de VC (mm) | Rango de R² por grupo |
| --- | --- | --- | --- | --- |
| Lineal, efectos principales | 0.719 | 0.696 | 0.147 | 0.63 a 0.79 |
| Lineal, cuadrático completo (21 términos) | 0.865 | 0.834 | 0.108 | 0.77 a 0.88 |
| Árbol de decisión, profundidad 4 | 0.863 | 0.735 | 0.137 | 0.70 a 0.77 |
| Bosque aleatorio, 300 árboles | 0.922 | 0.804 | 0.118 | 0.78 a 0.83 |
| Potenciación, 200 árboles de profundidad 2, η = 0.1 | 0.976 | 0.871 | 0.095 | 0.84 a 0.89 |

```chart
{"type": "boxplot", "title": "R² de validación cruzada por grupo para cinco modelos", "groups": [{"name": "Lineal", "values": [0.794, 0.65, 0.626, 0.652, 0.733]}, {"name": "Cuadrático", "values": [0.877, 0.775, 0.768, 0.879, 0.852]}, {"name": "Árbol", "values": [0.698, 0.767, 0.746, 0.697, 0.749]}, {"name": "Bosque", "values": [0.795, 0.779, 0.785, 0.816, 0.828]}, {"name": "Potenciación", "values": [0.867, 0.873, 0.843, 0.89, 0.869]}], "yLabel": "R² de prueba en cada grupo"}
```

**El R² de entrenamiento habría engañado.** El árbol de profundidad 4 ajusta los datos de entrenamiento tan bien como el modelo cuadrático (0.863 contra 0.865) pero predice piezas nuevas mucho peor (0.735 contra 0.834). El R² de entrenamiento del bosque, 0.922, también es mucho mayor que su 0.804 con validación cruzada.

**La potenciación gana, por un margen modesto.** Su R² de VC es 0.871 contra 0.834 del modelo cuadrático, su RMSE es 12% menor, y es mejor en 4 de los 5 grupos.

**Se revisó el ajuste.** Los ajustes de la potenciación salieron de una revisión previa de los mismos datos, lo que podría favorecerla. Al repetir la comparación eligiendo el número de árboles dentro de cada grupo de entrenamiento (validación cruzada anidada, 4 grupos internos), se eligieron de 124 a 156 árboles y el resultado fue un R² de VC de 0.874 y un RMSE de 0.094 mm, el mismo resultado.

**La elección.** Si el modelo va a funcionar como sensor virtual que marca las piezas con probabilidad de alabearse, la potenciación predice mejor. Si el equipo quiere una ecuación para entender el proceso y encontrar ajustes con el [optimizador de respuesta](learn:response-optimizer), el modelo cuadrático es casi igual de bueno y mucho más fácil de explicar. En cualquier caso, vuelve a ajustar el modelo elegido con las 200 piezas.

## Cómo interpretar los resultados

### En palabras sencillas

Juzgado con los datos con que se construyó, el árbol de decisión parecía tan bueno como la fórmula curva, pero en las piezas escondidas explicó solo cerca de 74% del alabeo contra cerca de 83%. El gradient boosting predijo mejor las piezas escondidas, con cerca de 87% del alabeo explicado, una ventaja modesta, y ganó en 4 de las 5 rondas. Si el modelo va a señalar piezas que probablemente se alabeen, usa boosting. Si el equipo quiere una fórmula que pueda entender y usar para elegir ajustes, la fórmula curva es casi igual de buena y mucho más fácil de explicar.

### Los detalles

- **Ordena por el puntaje de validación cruzada, nunca por el de entrenamiento.** La brecha entre ambos muestra cuánto sobreajusta un modelo.
- **Mira la dispersión entre grupos.** Si los rangos de dos modelos se traslapan mucho y ninguno gana la mayoría de los grupos, trátalos como empate y prefiere el más sencillo.
- **Compara con una referencia.** Un R² de prueba de 0 significa no ser mejor que predecir la media para cada pieza.
- **El mejor puntaje no es toda la decisión.** También cuentan qué tan explicable es, cómo se comporta fuera de los datos y lo que cuesta mantener el modelo.

## Errores comunes

- **Elegir entradas o ajustes con todos los datos y después hacer validación cruzada.** Haz cada paso que use datos dentro de los grupos.
- **Usar divisiones al azar distintas para cada modelo.** Parte de la diferencia es entonces solo la división.
- **Repartir mediciones repetidas de la misma pieza entre grupos.** El modelo "predice" piezas que ya vio.
- **Declarar un ganador por una diferencia mínima.** Una brecha de 0.005 en R² queda muy dentro del ruido entre grupos de este ejemplo.

## Preguntas frecuentes

### ¿Cuántos grupos debo usar?

5 o 10 es lo usual. Con conjuntos de datos chicos, repite la validación cruzada con varias divisiones al azar y promedia los puntajes.

### ¿El R² de prueba puede ser negativo?

Sí. Es negativo cuando el modelo predice las filas nuevas peor que su media, señal de un sobreajuste grave o de un modelo descompuesto.

### ¿Todavía necesito un conjunto de prueba aparte?

Si comparaste muchos modelos y ajustes, el mejor puntaje de validación cruzada es un poco optimista. La validación cruzada anidada o un conjunto de prueba final sin tocar da el número honesto.

### ¿Qué modelo se usa para predecir después de la comparación?

El tipo de modelo elegido, ajustado de nuevo con todos los datos y los ajustes elegidos. Los modelos de cada grupo solo existen para medir la exactitud.
