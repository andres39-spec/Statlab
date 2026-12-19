---
title: Tamaño de muestra para la prueba t de 1 muestra, con ejemplo
description: Cómo calcular el tamaño de muestra y la potencia de una prueba t de 1 muestra con la t no central, con un ejemplo, una simulación y curvas de potencia.
slug: tamano-de-muestra-t-1-muestra
category: power
tools: stat.power.one-t
related: one-sample-t-test, sample-size-1-sample-z, sample-size-paired-t, how-many-samples, hypothesis-testing-explained
updated: 2026-12-02
---

El **tamaño de muestra para una prueba t de 1 muestra** te dice cuántas unidades medir para que una [prueba t de 1 muestra](learn:one-sample-t-test) tenga una probabilidad elegida (potencia) de detectar una diferencia dada entre la media del proceso y una meta. A diferencia del caso Z, σ es desconocida y se estimará con la misma muestra, así que el cálculo usa la **distribución t no central** y necesita un valor de planeación para σ.

## En palabras sencillas

Antes de revisar si un proceso da en su objetivo, decide cuántas piezas medir. Este cálculo encuentra el número que da una buena probabilidad de detectar un promedio desviado por una cantidad que te importa, dada una idea aproximada de cuánto se dispersan las piezas sueltas. Es como decidir cuántas veces probar una sopa antes de declararla salada: entre más sutil la diferencia, más probadas necesitas.

## Cuándo usarlo

- Planeas comparar una media con una meta o un valor de especificación y estimarás la desviación estándar con la muestra.
- Quieres la potencia de un tamaño de muestra que alguien ya propuso, o la menor diferencia que puede detectar.
- Planeas un estudio pareado: una [prueba t pareada](learn:sample-size-paired-t) es una prueba t de 1 muestra sobre las diferencias, así que se aplica el mismo método.

## Cómo funciona

Bajo la alternativa, el estadístico t sigue una distribución t no central con n − 1 grados de libertad y parámetro de no centralidad

```formula
λ = δ √n / σ
```

donde δ es la diferencia real respecto a la meta y σ la desviación estándar de planeación. Para una prueba bilateral con nivel α, la potencia es

```formula
Potencia = P(T′ > t₁₋α/₂, n−1) + P(T′ < −t₁₋α/₂, n−1),   T′ ~ t no central(n − 1, λ)
```

No hay una fórmula cerrada para n, así que aumentas n de uno en uno hasta que la potencia llega a la meta. Dos atajos ayudan a empezar:

- La fórmula normal, n ≈ ((z₁₋α/₂ + z₁₋β) σ/δ)², siempre sale un poco baja, porque ignora que σ se estima.
- Sumarle z²₁₋α/₂ / 2 (una corrección que publicó W. C. Guenther en 1981) suele dar la respuesta exacta o quedar a una unidad.

Solo importa la razón δ/σ. Una diferencia de 2 µm con σ = 2.5 µm es el mismo problema que 0.8 mm con σ = 1 mm.

## Ejemplo

Una línea de recubrimiento electrolítico debe mantener un espesor medio de recubrimiento de 25 µm. Un estudio de capacidad del trimestre pasado dio σ ≈ 2.5 µm. Antes de aprobar un baño nuevo, el ingeniero quiere una prueba t bilateral con α = 0.05 y 80% de potencia para detectar una media desviada 2.0 µm (δ/σ = 0.8).

- Fórmula normal: ((1.960 + 0.842) × 2.5 / 2.0)² = 12.26, o sea 13 piezas. La potencia exacta con 13 piezas es solo 0.754.
- Con la corrección de Guenther: 12.26 + 1.960²/2 = 14.18, o sea 15 piezas.
- Búsqueda exacta con la t no central: 14 piezas dan potencia 0.790; **15 piezas dan 0.821**. La respuesta es 15.

Una simulación lo confirma. Al sacar 200,000 muestras de 15 de un proceso normal con media 27 µm y σ = 2.5 µm (NumPy, semilla 2026) y probar cada una contra 25 µm con t₀.₉₇₅,₁₄ = 2.145, se rechazó la hipótesis nula en 82.1% de las muestras, contra el 0.821 calculado.

```chart
{"type": "lines", "title": "Potencia de una prueba t bilateral de 1 muestra, σ = 2.5 µm, α = 0.05", "x": ["5", "10", "15", "20", "25", "30"], "series": [{"name": "δ = 2.0 µm", "y": [0.281, 0.616, 0.821, 0.924, 0.97, 0.988]}, {"name": "δ = 1.5 µm", "y": [0.181, 0.396, 0.58, 0.721, 0.821, 0.888]}, {"name": "δ = 1.0 µm", "y": [0.108, 0.205, 0.303, 0.397, 0.484, 0.563]}], "xLabel": "Tamaño de muestra n", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Quince piezas dan 82% de probabilidad de detectar un promedio desviado del objetivo por 2.0 micrómetros, si las piezas suelen quedar a unos 2.5 micrómetros de su promedio; una simulación de 200,000 estudios coincide. Desviaciones más pequeñas necesitan muchas más piezas: 1.5 micrómetros requiere 24 piezas para la misma probabilidad. Si la dispersión real resulta ser 3.0 en vez de 2.5, 15 piezas dan solo 67% de probabilidad, así que planea con una estimación cautelosa de la dispersión cuando no estés seguro. Después del estudio, reporta el rango de valores probables del promedio en vez de volver a calcular la probabilidad a partir del resultado.

### Los detalles

- **El diseño planeado es de 15 piezas.** Con ellas, una desviación de 2.0 µm se detecta cerca de 82% de las veces.
- **Las diferencias más pequeñas necesitan muchas más piezas.** Con δ = 1.5 µm, 15 piezas dan solo 58% de potencia y se necesitan 24 para llegar a 80%. Con δ = 1.0 µm, incluso 30 piezas dan 56%.
- **Revisa la sensibilidad a σ.** Si la σ real es 3.0 µm en lugar de 2.5, la potencia de 15 piezas baja a 0.671 y se necesitan 20 piezas para 80%. Cuando la σ de planeación es incierta, dimensiona con un valor pesimista.
- **Después del estudio, no recalcules la potencia con la diferencia observada.** La "potencia observada" no agrega nada al valor p. Reporta mejor un intervalo de confianza para la media.

## Errores comunes

- **Quedarse en la fórmula Z.** Subestima n, en dos unidades en este caso.
- **Usar una σ dentro de subgrupos para una prueba con piezas de muchos lotes.** La prueba verá la variación total; planea con la desviación estándar global.
- **Elegir δ para que n quepa en el presupuesto.** Si el presupuesto solo alcanza para una δ grande, dilo abiertamente: el estudio solo puede detectar diferencias grandes.
- **Medir la misma pieza varias veces.** Quince lecturas de una pieza estiman el ruido del instrumento, no la variación del proceso. Necesitas quince piezas independientes.

## Preguntas frecuentes

### ¿Por qué el tamaño de muestra de la prueba t es mayor que el de la Z?

Estimar σ con los datos agrega incertidumbre, así que el valor crítico t₁₋α/₂,n−1 es mayor que z₁₋α/₂ y la prueba necesita una diferencia un poco mayor, o una muestra un poco mayor, para rechazar. La diferencia es de unas dos unidades con α = 0.05.

### ¿De dónde saco la desviación estándar de planeación?

De datos históricos de la misma característica, una muestra piloto, un estudio de capacidad o una gráfica de control. Usa un valor que refleje las condiciones de la prueba e inclínate hacia arriba si tienes dudas.

### ¿Y si mis datos no son normales?

La prueba t es bastante robusta ante asimetría moderada cuando n pasa de unos 15 a 20. Con datos muy sesgados, considera una transformación o una prueba no paramétrica, y dimensiónala con simulación.

### ¿Cómo dimensiono una prueba unilateral?

Usa t₁₋α en lugar de t₁₋α/₂ y conserva solo la cola en la dirección de interés. En el ejemplo, una prueba unilateral llega a 80% de potencia con 12 piezas (potencia 0.829) en lugar de 15.
