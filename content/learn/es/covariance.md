---
title: Covarianza y matriz de covarianza, con un ejemplo de ingeniería
description: Qué mide la covarianza, cómo calcular una matriz de covarianza, su relación con la correlación y su efecto en un apilamiento de tolerancias.
slug: covarianza
category: basic-statistics
tools: stat.basic.covariance
related: correlation, scatterplot, matrix-plot, principal-components, t-squared-chart, descriptive-statistics
updated: 2026-12-02
---

La **covarianza** mide cómo varían juntas dos variables, en el producto de sus unidades. Es positiva cuando ambas tienden a estar arriba de su media al mismo tiempo, negativa cuando una tiende a estar alta mientras la otra está baja, y cercana a cero cuando no hay relación lineal. Una **matriz de covarianza** lista la covarianza de cada par de variables, con la varianza de cada variable en la diagonal. Es la materia prima de la [correlación](learn:correlation), la regresión, los [componentes principales](learn:principal-components) y las gráficas multivariadas como la [gráfica T²](learn:t-squared-chart).

## En palabras sencillas

La covarianza mide cómo varían juntas dos mediciones: es positiva cuando las dos tienden a estar altas al mismo tiempo, negativa cuando una está alta mientras la otra está baja, y cercana a cero cuando no están ligadas en línea recta. Viene en el producto de las dos unidades, como grados por micrómetros, lo que la hace difícil de leer por sí sola. Su uso real está tras bambalinas, por ejemplo para calcular cuánto varía de verdad una diferencia entre dos dimensiones.

## Cuándo usarla

- Necesitas la varianza de una suma o una diferencia de dimensiones correlacionadas, como en un apilamiento de tolerancias.
- Estás preparando un análisis o una gráfica multivariada que recibe la matriz de covarianza como entrada.
- Quieres ver la variación conjunta de varias mediciones en sus propias unidades antes de estandarizarla como correlaciones.
- Para juzgar qué tan fuerte es una relación, la correlación es más fácil de leer, porque la covarianza depende de las unidades.

## Cómo funciona

Para n pares (xᵢ, yᵢ), la covarianza muestral es:

```formula
cov(x, y) = Σ (xᵢ − x̄)(yᵢ − ȳ) / (n − 1)
```

Igual que la varianza muestral, divide entre n − 1. La covarianza de una variable consigo misma es su varianza.

Si divides entre las dos desviaciones estándar, quitas las unidades y obtienes la correlación de Pearson:

```formula
r = cov(x, y) / (sₓ · s_y)
```

La propiedad más útil en ingeniería es la varianza de una suma o una diferencia:

```formula
var(X ± Y) = var(X) + var(Y) ± 2 cov(X, Y)
```

Los apilamientos de tolerancias suelen suponer que las piezas son independientes, así que el término de covarianza vale cero. Cuando dos dimensiones comparten una causa, como el mismo montaje en la máquina o la misma temperatura, ese supuesto puede fallar mucho en cualquier dirección.

## Ejemplo

Una rectificadora termina dos diámetros de la misma flecha en un solo montaje: D1 (nominal 25.000 mm) y D2 (nominal 20.000 mm). El escalón entre ellos, D1 − D2, controla el ajuste de un espaciador de rodamiento. La ingeniera sospecha que la temperatura del refrigerante mueve ambos diámetros juntos. En 12 flechas registra la temperatura del refrigerante y ambos diámetros como desviaciones respecto al nominal, en µm:

| Flecha | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Refrigerante (°C) | 21.9 | 20.7 | 22.7 | 22.6 | 22.1 | 20.6 | 21.2 | 21.3 | 21.9 | 22.9 | 23.9 | 20.7 |
| D1 (µm) | 1.1 | −3.8 | 1.4 | 2.0 | 1.8 | −1.1 | −0.5 | 0.1 | 1.0 | 2.3 | 5.4 | −1.5 |
| D2 (µm) | 1.6 | −3.8 | 0.9 | 2.1 | 0.6 | −1.3 | −2.8 | −0.1 | −1.9 | 4.0 | 4.0 | −3.1 |

La matriz de covarianza (unidades: °C², °C·µm y µm²):

| | Refrigerante | D1 | D2 |
| --- | --- | --- | --- |
| Refrigerante | 1.053 | 2.206 | 2.391 |
| D1 | 2.206 | 5.311 | 5.361 |
| D2 | 2.391 | 5.361 | 7.031 |

La diagonal contiene las varianzas, así que las desviaciones estándar son 1.03 °C, 2.30 µm y 2.65 µm. Si divides cada covarianza entre las dos desviaciones estándar, obtienes la matriz de correlación:

| | Refrigerante | D1 | D2 |
| --- | --- | --- | --- |
| Refrigerante | 1 | 0.933 | 0.879 |
| D1 | 0.933 | 1 | 0.877 |
| D2 | 0.879 | 0.877 | 1 |

```chart
{"type": "scatter", "title": "Desviación de D2 contra D1 en la misma flecha", "x": [1.1, -3.8, 1.4, 2.0, 1.8, -1.1, -0.5, 0.1, 1.0, 2.3, 5.4, -1.5], "y": [1.6, -3.8, 0.9, 2.1, 0.6, -1.3, -2.8, -0.1, -1.9, 4.0, 4.0, -3.1], "fit": true, "xLabel": "Desviación de D1 (µm)", "yLabel": "Desviación de D2 (µm)"}
```

Ahora el escalón D1 − D2:

- Suponiendo independencia: var = 5.311 + 7.031 = 12.34 µm², una desviación estándar de 3.51 µm.
- Con la covarianza: var = 5.311 + 7.031 − 2 × 5.361 = 1.62 µm², una desviación estándar de 1.27 µm.

Si calculas directamente la desviación estándar de los 12 valores del escalón, obtienes el mismo 1.27 µm.

## Cómo interpretar los resultados

### En palabras sencillas

El refrigerante caliente hace que los dos diámetros salgan grandes, así que los dos diámetros suben y bajan juntos. Por eso, el escalón entre ellos varía mucho menos de lo que esperarías de cada diámetro por separado: una distancia típica de 1.27 micrómetros de su promedio, en lugar de 3.51 si no estuvieran relacionados. Un cálculo de tolerancias que ignorara esto exageraría la variación del escalón casi tres veces y podría pedir un cambio costoso que no hace falta.

### Los detalles

- **Todas las covarianzas son positivas**: cuando el refrigerante está más caliente, ambos diámetros salen grandes. La covarianza de 2.21 °C·µm entre el refrigerante y D1 significa que D1 sube unos 2.21/1.053 = 2.1 µm por °C.
- **Las unidades hacen difícil comparar covarianzas.** 5.36 µm² entre los diámetros y 2.21 °C·µm entre el refrigerante y D1 no se pueden ordenar por tamaño. La matriz de correlación sí: las tres relaciones son fuertes (de 0.88 a 0.93).
- **El apilamiento es la ganancia práctica.** Como D1 y D2 se mueven juntos, el escalón varía mucho menos de lo que predice un apilamiento independiente: 1.27 µm en lugar de 3.51 µm. Un análisis de tolerancias que ignorara la covarianza exageraría casi tres veces la variación del escalón y podría pedir un cambio de proceso costoso que no hace falta.
- **La misma lógica puede jugar en tu contra.** En una suma de dos dimensiones con correlación positiva, o en una diferencia de dimensiones con correlación negativa, la variación real es mayor que la estimación independiente.

## Errores comunes

- **Comparar covarianzas con unidades distintas.** Una covarianza de 5 no es "más fuerte" que una de 2 si las unidades difieren. Usa la correlación para medir la fuerza.
- **Suponer independencia en un apilamiento.** Las dimensiones hechas en el mismo montaje, con el mismo lote de material o a la misma temperatura casi nunca son independientes. Mídelas en las mismas piezas y calcula la covarianza.
- **Estimar la covarianza con muestras separadas.** La covarianza necesita los dos valores de la misma unidad. Diámetros medidos en flechas distintas no pueden mostrar cómo se mueven juntos.
- **Confiar en una matriz de covarianza con muy pocas filas.** Con 12 piezas, cada covarianza es incierta. Trata los números como estimaciones y revísalos con más datos antes de apoyarte en ellos.

## Preguntas frecuentes

### ¿Qué diferencia hay entre covarianza y correlación?

La covarianza está en las unidades de las dos variables multiplicadas, así que su tamaño depende de las unidades. La correlación divide la covarianza entre ambas desviaciones estándar, lo que la deja sin unidades y siempre entre −1 y +1.

### ¿Por qué la matriz de covarianza tiene varianzas en la diagonal?

Porque la covarianza de una variable consigo misma, Σ(xᵢ − x̄)(xᵢ − x̄)/(n − 1), es exactamente su varianza.

### ¿La covarianza puede ser negativa?

Sí. Una covarianza negativa significa que cuando una variable está arriba de su media, la otra tiende a estar abajo de la suya, como el espesor de pared y el diámetro interior de un tubo con diámetro exterior fijo.

### ¿Existe una prueba para la covarianza?

Probar una covarianza contra cero es lo mismo que probar la correlación contra cero, porque una es una versión reescalada de la otra. Usa la prueba de [correlación](learn:correlation).
