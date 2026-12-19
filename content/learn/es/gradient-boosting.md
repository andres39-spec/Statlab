---
title: Potenciación del gradiente: tasa de aprendizaje y árboles
description: Cómo la potenciación del gradiente suma árboles chicos uno a uno para corregir errores previos, y cómo se relacionan la tasa de aprendizaje y los árboles.
slug: potenciacion-del-gradiente
category: predictive
tools: stat.predictive.gradient-boosting
related: decision-tree, random-forest, automated-model-comparison, regression-analysis, binary-logistic-regression
updated: 2026-12-02
---

La **potenciación del gradiente** (gradient boosting) construye una predicción como la suma de muchos [árboles de decisión](learn:decision-tree) chicos, cada uno ajustado a los errores que dejaron todos los árboles anteriores. Una tasa de aprendizaje reduce el aporte de cada árbol para que el modelo mejore en pasos chicos, y el número de árboles se elige donde el error en datos reservados deja de bajar. Bien ajustada, suele ser el método más exacto para datos de proceso en tabla; mal ajustada, memoriza los datos de entrenamiento.

## En palabras sencillas

El gradient boosting hace una predicción sumando muchos árboles de decisión pequeños, cada uno construido para corregir los errores que dejaron los árboles anteriores. Es como un equipo de editores, cada uno corrigiendo lo que se les pasó a los anteriores, con cada corrección pequeña para que nadie se exceda. Si paras muy pronto quedan errores; si sigues demasiado, el modelo empieza a memorizar las peculiaridades de los datos con los que aprendió en lugar del patrón real. Por eso el número de árboles se elige con piezas apartadas del aprendizaje.

## Cuándo usarla

- Necesitas la mejor predicción posible a partir de datos de proceso, por ejemplo para predecir un resultado de laboratorio con mediciones en línea antes de que el laboratorio lo reporte.
- Los efectos son no lineales e incluyen interacciones.
- Tienes datos suficientes para reservar una parte para validación, o para hacer validación cruzada.
- Ya probaste un modelo más sencillo y quieres saber cuánta exactitud queda sobre la mesa. Consulta la [comparación automática de modelos](learn:automated-model-comparison).

## Cómo funciona

```formula
F₀(x) = ȳ
Para m = 1, 2, …, M:
    rᵢ = yᵢ − Fₘ₋₁(xᵢ)                (residuos actuales)
    ajusta un árbol chico hₘ a los residuos rᵢ
    Fₘ(x) = Fₘ₋₁(x) + η · hₘ(x)
```

Con pérdida de error cuadrático, los residuos son el gradiente negativo de la pérdida respecto a las predicciones, de ahí el nombre del método. Para un resultado pasa/no pasa la misma idea usa la pérdida logarítmica: cada árbol ajusta su gradiente, y la salida del modelo es un logaritmo de momios.

Cuatro ajustes controlan el modelo:

- **Tasa de aprendizaje η** (contracción), normalmente de 0.01 a 0.3. Los pasos chicos necesitan más árboles pero suelen generalizar un poco mejor.
- **Número de árboles M.** Con muy pocos el modelo se queda corto; con demasiados empieza a ajustar ruido. Se elige con paro temprano: sigue el error en los datos de validación y quédate con el número de árboles donde es menor.
- **Profundidad del árbol.** Un árbol de profundidad d puede representar interacciones de hasta d entradas. Profundidades de 2 a 4 son lo típico.
- **Tamaño mínimo de hoja** y, si quieres, una submuestra aleatoria de filas para cada árbol; ambos frenan el sobreajuste.

## Ejemplo

Los datos son las mismas 200 piezas moldeadas del artículo de [bosque aleatorio](learn:random-forest): alabeo (mm) con cinco entradas, simulado con una desviación estándar de ruido conocida de 0.08 mm. 150 piezas, elegidas al azar, se usan para entrenar y 50 se reservan para validación. Los árboles tienen profundidad 2 y al menos 5 piezas por hoja.

**Un paso a mano.** La predicción inicial es la media de entrenamiento, F₀ = 1.279 mm. Para ver un solo paso, ajusta un árbol de una división a los residuos: divide el tiempo de enfriamiento en 14.9 s. Las 33 piezas con enfriamiento más corto tienen un residuo promedio de +0.327 mm y las otras 117, de −0.092 mm. Con η = 0.1, sus predicciones pasan a 1.279 + 0.0327 = 1.312 mm y 1.279 − 0.0092 = 1.270 mm. El siguiente árbol ajusta lo que todavía queda.

**Tasa de aprendizaje y número de árboles.** RMSE de validación para cuatro tasas de aprendizaje:

| Tasa de aprendizaje | 10 árboles | 50 árboles | 100 árboles | 200 árboles | 500 árboles | Mejor (árboles) |
| --- | --- | --- | --- | --- | --- | --- |
| 0.05 | 0.196 | 0.120 | 0.096 | 0.088 | 0.087 | 0.0865 (358) |
| 0.1 | 0.167 | 0.095 | 0.087 | 0.086 | 0.092 | 0.0863 (181) |
| 0.5 | 0.102 | 0.099 | 0.099 | 0.101 | 0.101 | 0.0973 (65) |
| 1.0 | 0.109 | 0.119 | 0.121 | 0.120 | 0.120 | 0.0999 (6) |

Predecir cada pieza de validación con la media de entrenamiento da un RMSE de 0.263 mm.

```chart
{"type": "lines", "title": "Error de validación de la potenciación del gradiente por tasa de aprendizaje", "x": ["1", "5", "10", "25", "50", "100", "200", "300", "500"], "series": [{"name": "η = 0.05", "y": [0.2531, 0.2223, 0.1957, 0.156, 0.1196, 0.0958, 0.0883, 0.0872, 0.0874]}, {"name": "η = 0.1", "y": [0.2438, 0.1964, 0.1671, 0.1161, 0.0951, 0.0865, 0.0864, 0.0875, 0.0924]}, {"name": "η = 0.5", "y": [0.1811, 0.1145, 0.1022, 0.0997, 0.0991, 0.0994, 0.1006, 0.1009, 0.1008]}, {"name": "η = 1.0", "y": [0.1583, 0.1012, 0.1093, 0.1196, 0.1193, 0.1211, 0.1196, 0.1196, 0.1196]}], "xLabel": "Número de árboles", "yLabel": "RMSE de validación (mm)"}
```

Con η = 0.1, el error de validación toca fondo en 0.086 mm cerca de 181 árboles y luego sube poco a poco hasta 0.092 mm con 500, mientras el error de entrenamiento sigue bajando, de 0.052 mm con 100 árboles a 0.019 mm con 500. Esa brecha es sobreajuste. η = 0.05 llega al mismo mínimo con cerca del doble de árboles y una curva más plana, así que el punto exacto de paro importa menos. η = 0.5 y 1.0 bajan rápido pero se quedan en un error peor. El mejor resultado, 0.086 mm, está cerca del piso de ruido de 0.08 mm: queda poco por encontrar.

## Cómo interpretar los resultados

### En palabras sencillas

En las piezas apartadas, el error bajó de 0.263 mm, cuando cada pieza se predice simplemente con el promedio, a 0.086 mm con unos 181 árboles, cerca de un tercio. Más árboles después de eso hicieron que el error en las piezas apartadas subiera poco a poco mientras el error en las piezas de aprendizaje seguía bajando, la señal de que memoriza. Un paso más pequeño llegó al mismo error con el doble de árboles y una curva más plana, así que el punto de parada importó menos. El mejor error está cerca del ruido de medición conocido de 0.08 mm, así que queda poco por encontrar en estas entradas.

### Los detalles

- **Lee la curva de validación, no la de entrenamiento.** El error de entrenamiento siempre baja; el de validación tiene un mínimo.
- **Un mínimo plano es buena señal.** Quiere decir que el resultado no depende del número exacto de árboles.
- **Compara con una referencia y con modelos más sencillos.** Aquí el error bajó de 0.263 a 0.086 mm, cerca de un tercio.
- **Las entradas se ordenan igual que en un bosque,** por importancia por permutación en datos reservados.

## Errores comunes

- **No usar paro temprano.** Con 500 árboles y η = 1.0 el error de entrenamiento es prácticamente cero y el de validación es 20% peor que su mejor valor.
- **Reportar el error de los mismos datos que se usaron para elegir el número de árboles.** El mínimo de una curva es un poco optimista. Guarda un conjunto de prueba aparte, o anida el ajuste dentro de la validación cruzada.
- **Dividir al azar datos ordenados en el tiempo o repetidos.** Si el proceso deriva, valida con datos posteriores; si las piezas se midieron varias veces, deja todas las mediciones de una pieza del mismo lado.
- **Confiar en predicciones fuera de los datos.** Como cualquier modelo de árboles, la potenciación predice valores planos fuera del rango que vio.

## Preguntas frecuentes

### ¿En qué se distingue la potenciación de un bosque aleatorio?

Un bosque construye árboles profundos por separado y los promedia, lo que sobre todo reduce la varianza y necesita poco ajuste. La potenciación construye árboles chicos en secuencia, cada uno corrigiendo al anterior, lo que sobre todo reduce el sesgo. Con las mismas piezas, el RMSE con validación cruzada fue de 0.095 mm para la potenciación y de 0.118 mm para un bosque (consulta la [comparación automática de modelos](learn:automated-model-comparison)).

### ¿Con qué tasa de aprendizaje empiezo?

De 0.05 a 0.1 es un inicio común. Bájala si puedes pagar más árboles, y deja que el paro temprano elija cuántos.

### ¿Qué tan profundos deben ser los árboles?

Empieza con profundidad 2 o 3. Auméntala solo si mejora el error de validación; los árboles más profundos sobreajustan más rápido.

### ¿La potenciación del gradiente sirve para resultados pasa/no pasa?

Sí. Con la pérdida logarítmica, el modelo predice el logaritmo de los momios de fallar, que se convierte en una probabilidad. Júzgalo por la pérdida logarítmica o por cuántas fallas atrapa, no por la exactitud simple.
