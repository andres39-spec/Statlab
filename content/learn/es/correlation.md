---
title: Coeficiente de correlación: r de Pearson, valor p e intervalo
description: Qué mide el coeficiente de correlación de Pearson, cómo probarlo y ponerle un intervalo de confianza, cuándo usar la rho de Spearman y un ejemplo de sellado.
slug: correlacion
category: basic-statistics
tools: stat.basic.correlation
related: covariance, scatterplot, fitted-line-plot, regression-analysis, matrix-plot, realistic-tolerance-parallelogram
updated: 2026-12-02
---

El **coeficiente de correlación** mide qué tanto se mueven juntas dos variables en línea recta. La r de Pearson va de −1 (una recta perfecta que baja) pasando por 0 (sin relación lineal) hasta +1 (una recta perfecta que sube). Una prueba de r contra 0 te dice si la relación podría ser casualidad, y un intervalo de confianza te dice qué tan fuerte es probablemente. La rho de Spearman hace lo mismo con rangos, para relaciones monótonas que no son rectas.

## En palabras sencillas

La correlación mide qué tan de cerca se mueven juntas dos cosas en línea recta: cuando una sube, ¿la otra tiende a subir también, o a bajar? Va de menos 1, una línea perfecta que baja, pasando por 0, ningún vínculo en línea recta, hasta más 1, una línea perfecta que sube. Viene con una revisión de si el vínculo podría ser suerte y un rango de qué tan fuerte es en realidad. Un vínculo fuerte muestra que dos cosas se mueven juntas, no que una cause la otra.

## Cuándo usarla

- Quieres saber si una entrada del proceso (temperatura, presión, velocidad) se relaciona con una salida (resistencia, dimensión, rendimiento).
- Estás filtrando muchas variables para encontrar las que vale la pena estudiar, a menudo con una [gráfica de matriz](learn:matrix-plot).
- Quieres revisar si dos mediciones de la misma característica ordenan igual a las piezas.
- Cuando necesitas predecir una variable a partir de la otra o fijar una tolerancia para la entrada, pasa a la [regresión](learn:regression-analysis) o a una [gráfica de línea ajustada](learn:fitted-line-plot).

## Cómo funciona

Para n pares (xᵢ, yᵢ), la correlación de Pearson es la [covarianza](learn:covariance) dividida entre el producto de las dos desviaciones estándar:

```formula
r = Σ (xᵢ − x̄)(yᵢ − ȳ) / √( Σ (xᵢ − x̄)² · Σ (yᵢ − ȳ)² )
```

**Prueba.** H₀: ρ = 0 (sin relación lineal en el proceso) contra H₁: ρ ≠ 0. Si los pares vienen de una distribución normal bivariada, este estadístico sigue una distribución t bajo H₀:

```formula
t = r √(n − 2) / √(1 − r²),   gl = n − 2
```

**Intervalo de confianza** (transformación z de Fisher): z = artanh(r) es casi normal con error estándar 1/√(n − 3). Construye el intervalo en la escala z y regresa con tanh:

```formula
tanh( artanh(r) ± z(1 − α/2) / √(n − 3) )
```

**r²** es la fracción de la variación de y que explica una recta sobre x.

La **rho de Spearman** es la r de Pearson calculada sobre los rangos de x y de y (los valores empatados comparten el rango promedio). Mide cualquier relación monótona, creciente o decreciente, y resiste los valores atípicos.

Supuestos: pares independientes; para el valor p y el intervalo, datos más o menos normales bivariados. La r de Pearson en sí solo mide asociación en línea recta.

Pruébalo: cambia la correlación y mira qué tan de cerca siguen los puntos a la línea.

```demo
{"type": "correlation", "title": "Temperatura del horno y dureza", "r": 0.8, "xLabel": "Temperatura del horno (°C)", "yLabel": "Dureza (HRC)", "xMean": 180, "xSd": 8, "yMean": 42, "ySd": 2.5}
```

## Ejemplo

Una línea de empaque sella bolsas con mordazas calientes. La ingeniera sospecha que la temperatura de las mordazas se desvía durante el turno y afecta la resistencia del sello. Registra la temperatura de las mordazas y toma una bolsa en cada uno de 15 momentos del turno, midiendo la resistencia del sello en N por 15 mm:

| Temp. mordaza (°C) | 150 | 140 | 154 | 162 | 142 | 168 | 156 | 158 | 154 | 169 | 163 | 156 | 169 | 169 | 148 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Resistencia (N/15 mm) | 2.25 | 2.48 | 2.77 | 2.49 | 1.64 | 2.88 | 2.70 | 2.65 | 2.32 | 3.08 | 2.93 | 2.46 | 2.75 | 3.05 | 2.38 |

```chart
{"type": "scatter", "title": "Resistencia del sello contra temperatura de la mordaza", "x": [150, 140, 154, 162, 142, 168, 156, 158, 154, 169, 163, 156, 169, 169, 148], "y": [2.25, 2.48, 2.77, 2.49, 1.64, 2.88, 2.70, 2.65, 2.32, 3.08, 2.93, 2.46, 2.75, 3.05, 2.38], "fit": true, "xLabel": "Temperatura de la mordaza (°C)", "yLabel": "Resistencia del sello (N/15 mm)"}
```

Resultados:

- r = 0.787, así que r² = 0.620.
- t = 0.787 × √13 / √(1 − 0.620) = 4.60 con 13 grados de libertad; p = 0.0005.
- z de Fisher: artanh(0.787) = 1.064, error estándar 1/√12 = 0.289, así que el intervalo de 95% es tanh(1.064 ± 1.960 × 0.289) = 0.46 a 0.93.
- Rho de Spearman = 0.81.
- La recta de mínimos cuadrados tiene una pendiente de 0.030 N/15 mm por °C.

## Cómo interpretar los resultados

### En palabras sencillas

La resistencia del sello se mueve con la temperatura de las mordazas: mordazas más calientes dieron sellos más fuertes, cerca de 0.3 N por 15 mm más por cada 10 grados. La correlación, qué tan de cerca se mueven juntas las dos, es 0.787, y el valor p, la probabilidad de un vínculo así de fuerte si la temperatura y la resistencia no tuvieran relación, es 0.0005, así que los datos dan buenas razones para concluir que las dos están ligadas. Con solo 15 bolsas, la fuerza real del vínculo podría estar entre cerca de 0.46 y 0.93. Los sellos más fríos, cerca de 140 °C, corren riesgo de fallar, así que controla la temperatura de las mordazas.

### Los detalles

- **La relación es real.** Con p = 0.0005, una correlación así de fuerte sería muy improbable si la temperatura y la resistencia no estuvieran relacionadas.
- **Es fuerte pero no exacta.** r² = 0.62 significa que la temperatura explica alrededor de 62% de la variación de la resistencia del sello en esta muestra; el resto viene de otras fuentes (espesor de la película, tiempo de sellado, presión, la propia prueba).
- **El intervalo es ancho.** Con solo 15 pares, la correlación real podría ser tan baja como 0.46. No cites r = 0.79 como si fuera exacta.
- **En términos del proceso**, cada 10 °C que baja la temperatura de la mordaza cuestan unos 0.3 N/15 mm de resistencia. Si la especificación inferior es 2.0 N/15 mm, los sellos más fríos (alrededor de 140 °C) están en riesgo. El siguiente paso es controlar la temperatura de la mordaza y, de ser posible, fijar su ventana de operación a partir de la resistencia requerida con un [paralelogramo de tolerancia realista](learn:realistic-tolerance-parallelogram) o con regresión.
- **Spearman coincide** (0.81), así que el resultado no depende de uno o dos puntos raros.

## Errores comunes

- **Leer la correlación como causa.** Aquí la física respalda una relación causal, pero en datos observacionales ambas variables pueden seguir a una tercera, como la hora del día.
- **Saltarse la gráfica.** Un solo valor atípico puede crear o destruir una correlación, y una relación curva fuerte puede tener r cercana a 0. Mira siempre una [gráfica de dispersión](learn:scatterplot).
- **Usar r para comparar métodos de medición.** Dos instrumentos pueden correlacionar a 0.99 y aun así diferir por una constante. Usa una [prueba t pareada](learn:paired-t-test) o un estudio de sesgo.
- **Restringir el rango.** Si la temperatura solo se hubiera muestreado entre 155 y 160 °C, la correlación se vería débil aunque el efecto sea el mismo.

## Preguntas frecuentes

### ¿Qué es una correlación fuerte?

Depende del propósito. Para una entrada y una salida físicas de un proceso, una |r| mayor que unos 0.8 suele indicar que la entrada es una causa dominante; de 0.3 a 0.6 indica que importa, pero que otras fuentes también. Acompaña siempre r con su intervalo de confianza y la gráfica.

### ¿Qué diferencia hay entre la correlación de Pearson y la de Spearman?

Pearson mide la asociación en línea recta con los valores originales. Spearman mide la asociación monótona con rangos, así que maneja relaciones curvas que suben o bajan de forma constante y le afectan menos los valores atípicos.

### ¿Una correlación significativa es una correlación importante?

No necesariamente. Con cientos de pares, r = 0.1 puede ser significativa y explicar solo 1% de la variación. Mira r² y la pendiente en unidades de ingeniería.

### ¿Qué diferencia hay entre correlación y regresión?

La correlación mide la fuerza de una relación lineal y trata igual a las dos variables. La regresión ajusta una ecuación para predecir una variable a partir de la otra y da la pendiente, los intervalos de predicción y los residuos.
