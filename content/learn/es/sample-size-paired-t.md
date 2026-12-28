---
title: Tamaño de muestra para la prueba t pareada: por qué ahorra piezas
description: Cuántos pares necesita una prueba t pareada: la t no central sobre las diferencias, cómo la correlación reduce la muestra, un ejemplo y curvas de potencia.
slug: tamano-de-muestra-t-pareada
category: power
tools: stat.power.paired-t
related: paired-t-test, sample-size-1-sample-t, sample-size-2-sample-t, how-many-samples, equivalence-test-paired
updated: 2026-12-02
---

El **tamaño de muestra para una prueba t pareada** es el número de pares que necesitas para que una [prueba t pareada](learn:paired-t-test) detecte una diferencia media dada con la potencia elegida. Cada par son dos mediciones sobre la misma unidad, como antes y después de un tratamiento, o la misma pieza en dos instrumentos. La prueba trabaja con las diferencias, así que el cálculo es el mismo que el de una [prueba t de 1 muestra](learn:sample-size-1-sample-t), con la desviación estándar de las diferencias, σ_d, en lugar de σ.

## En palabras sencillas

Cuando cada unidad se puede medir dos veces, como una pieza en dos medidores, comparar cada unidad consigo misma quita las diferencias entre unidades, y se necesitan muchas menos unidades. Este cálculo encuentra cuántos pares dan una buena probabilidad de notar una diferencia promedio que importa, usando una idea aproximada de cuánto se dispersan las diferencias dentro de cada par, como probar dos termómetros en la misma taza de agua en vez de en tazas distintas.

## Cuándo usarlo

- Cada unidad se puede medir en las dos condiciones: dos instrumentos, dos operadores, antes y después de un paso del proceso, lado izquierdo y derecho de la misma pieza.
- La variación de unidad a unidad es grande comparada con la diferencia que quieres encontrar. El pareo la quita de la comparación.
- Necesitas decidir entre un diseño pareado y dos grupos independientes, y quieres ver el costo de cada uno.

## Cómo funciona

Con n pares de diferencias dᵢ, el estadístico t pareado sigue una distribución t no central con n − 1 grados de libertad y parámetro de no centralidad

```formula
λ = δ √n / σ_d
```

donde δ es la diferencia media real. La potencia bilateral es P(T′ > t₁₋α/₂, n−1) + P(T′ < −t₁₋α/₂, n−1). Aumenta n hasta que la potencia llegue a la meta.

El número clave para planear es σ_d. Si las dos mediciones tienen la misma desviación estándar σ y se correlacionan entre unidades con coeficiente ρ:

```formula
σ_d = σ √( 2 (1 − ρ) )
```

Cuando las dos lecturas de una unidad se siguen de cerca (ρ cerca de 1), σ_d es pequeña y se necesitan pocos pares. Cuando ρ está cerca de 0, el pareo no gana nada. La mejor fuente de σ_d es un pequeño piloto de pares; si no lo hay, estima σ y ρ con datos anteriores.

Una aproximación normal, n ≈ ((z₁₋α/₂ + z₁₋β) σ_d / δ)², más la corrección de Guenther z²₁₋α/₂ / 2, suele dar la respuesta exacta.

## Ejemplo

Una celda de maquinado quiere saber si un nuevo calibrador neumático lee los diámetros interiores distinto del calibrador de referencia. Cada pieza se medirá en ambos. Un piloto de ocho piezas dio una desviación estándar de las diferencias de σ_d ≈ 0.8 µm, mientras que los diámetros varían de pieza a pieza con σ ≈ 1.5 µm. Un sesgo de 0.6 µm importaría. Plan: prueba bilateral, α = 0.05, potencia 0.80.

- Aproximación normal: ((1.960 + 0.842) × 0.8 / 0.6)² = 13.95, o sea 14 piezas. La potencia exacta con 14 es solo 0.737.
- Corrección de Guenther: 13.95 + 1.960²/2 = 15.87, o sea 16.
- t no central exacta: 15 piezas dan 0.771; **16 piezas dan 0.801**.

Una simulación de 200,000 conjuntos de 16 diferencias con media 0.6 µm y σ_d = 0.8 µm (NumPy, semilla 11) rechazó en 80.2% de los conjuntos.

Ahora compáralo con un diseño no pareado: medir un grupo de piezas en el calibrador nuevo y otro grupo distinto en el de referencia. La comparación carga entonces la σ de pieza a pieza de 1.5 µm, y el [cálculo de t de 2 muestras](learn:sample-size-2-sample-t) pide **100 piezas por calibrador** (potencia 0.804), 200 piezas en total. El pareo lo resuelve con 16 piezas, cada una medida dos veces. La correlación implícita entre las lecturas de los dos calibradores es ρ = 1 − 0.8²/(2 × 1.5²) = 0.86.

```chart
{"type": "lines", "title": "Potencia de una prueba t pareada bilateral, σ_d = 0.8 µm, α = 0.05", "x": ["5", "10", "16", "20", "30"], "series": [{"name": "δ = 0.4 µm", "y": [0.141, 0.293, 0.465, 0.565, 0.754]}, {"name": "δ = 0.6 µm", "y": [0.254, 0.562, 0.801, 0.889, 0.978]}, {"name": "δ = 0.8 µm", "y": [0.401, 0.803, 0.962, 0.989, 1.0]}], "xLabel": "Número de pares", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Dieciséis piezas, cada una medida en ambos medidores, dan 80% de probabilidad de notar un sesgo de 0.6 micrómetros entre ellos, si las diferencias suelen dispersarse unos 0.8 micrómetros; una simulación de 200,000 juegos coincide. Medir piezas distintas en cada medidor requeriría 200 piezas, porque los tamaños de las propias piezas difieren mucho más que los medidores, y emparejar cancela eso. Un sesgo mayor, de 0.8 micrómetros, ya se detecta con 10 piezas. Si la meta es demostrar que los medidores coinciden en lugar de encontrar una diferencia, planea mejor una prueba de equivalencia: no encontrar un sesgo no prueba que no exista.

### Los detalles

- **Dieciséis piezas medidas en ambos calibradores** dan 80% de probabilidad de detectar un sesgo de 0.6 µm.
- **Las curvas muestran el intercambio.** Un sesgo de 0.8 µm ya se encontraría 80% de las veces con 10 piezas; uno de 0.4 µm necesita unas 30 piezas para 75%.
- **El ahorro viene de ρ.** Aquí la variación de pieza a pieza la comparten ambas lecturas y se cancela en la diferencia. Por eso el pareo bajó las piezas de 200 a 16.
- **Si la meta es demostrar que los calibradores coinciden, no encontrar una diferencia,** planea una [prueba de equivalencia](learn:equivalence-test-paired). No encontrar un sesgo no prueba que no exista.

## Errores comunes

- **Planear con σ en lugar de σ_d.** Usar la desviación estándar de pieza a pieza en un diseño pareado exagera el tamaño de muestra. En el ejemplo, σ = 1.5 µm en lugar de σ_d = 0.8 µm pediría 52 piezas en lugar de 16.
- **Parear unidades que en realidad no están ligadas.** Dos piezas que solo quedan juntas en una lista no son un par. Un par comparte la unidad (o el lote, o el momento) que quieres cancelar.
- **Efectos de orden.** Si todas las piezas van primero al calibrador A, cualquier cambio por manejo o temperatura se vuelve parte de la diferencia. Alterna o aleatoriza el orden.
- **Contar lecturas repetidas como pares.** Diez lecturas de una pieza en cada calibrador son un par, no diez.

## Preguntas frecuentes

### ¿Cómo obtengo σ_d antes de tener los datos?

Corre un piloto pequeño de cinco a diez pares, o estima σ y la correlación ρ con estudios anteriores y usa σ_d = σ√(2(1 − ρ)). Si el piloto es pequeño, planea con un valor algo mayor que su estimación.

### ¿Una prueba pareada siempre es mejor?

Es mejor siempre que las lecturas pareadas estén correlacionadas positivamente, que es lo usual. Si ρ está cerca de cero, el diseño pareado no gana nada y pierde la mitad de los grados de libertad de un diseño de 2 muestras.

### ¿Las diferencias tienen que ser normales?

La prueba t supone que las diferencias son aproximadamente normales. Con 15 pares o más, las desviaciones moderadas hacen poco daño; con diferencias muy sesgadas, considera una [prueba de Wilcoxon de los rangos con signo](learn:wilcoxon-signed-rank-test) y dimensiónala con simulación.

### ¿Sirve para mediciones antes y después?

Sí, si las mismas unidades se miden las dos veces. Asegúrate de que nada más cambió entre las dos mediciones, o la diferencia lo incluirá.
