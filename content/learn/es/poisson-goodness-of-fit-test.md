---
title: Bondad de ajuste para Poisson: ¿tus conteos siguen una Poisson?
description: Cómo revisar si conteos de defectos o eventos siguen una distribución de Poisson con una prueba chi-cuadrada, con un ejemplo de fallas en tela.
slug: prueba-de-bondad-de-ajuste-para-poisson
category: basic-statistics
tools: stat.basic.poisson-fit
related: chi-square-goodness-of-fit-test, c-chart, u-chart, laney-u-chart, one-sample-poisson-rate-test, capability-poisson
updated: 2026-12-02
---

La **prueba de bondad de ajuste para Poisson** revisa si un conjunto de conteos, como fallas por rollo, defectos por tarjeta o llamadas por hora, se comporta como una distribución de Poisson. Estima el conteo medio con los datos, calcula cuántas unidades deberían tener 0, 1, 2, … eventos si los conteos fueran de Poisson, y compara esos números esperados con los observados en una prueba chi-cuadrada. Un valor p pequeño dice que los conteos no son de Poisson, por lo general porque los eventos se agrupan.

## En palabras sencillas

Los conteos de eventos raros e independientes, como fallas por rollo o llamadas por hora, siguen un patrón muy conocido cuando cada evento ocurre por su cuenta, como gotas de lluvia que caen sobre losetas. Esta prueba revisa si tus conteos se ajustan a ese patrón: calcula cuántas unidades deberían mostrar 0, 1, 2 o más eventos si así fuera, y lo compara con lo que de verdad viste. Las gráficas para conteos suponen este patrón, así que la prueba es una buena revisión antes de montar una.

## Cuándo usarla

- Antes de usar una [gráfica C](learn:c-chart) o una [gráfica U](learn:u-chart), cuyos límites suponen conteos de Poisson.
- Antes de una [prueba de tasa de Poisson](learn:one-sample-poisson-rate-test) o un [análisis de capacidad de Poisson](learn:capability-poisson).
- Cuando sospechas que los defectos vienen en cúmulos (un punto malo produce varios) o que algunas unidades son mucho más propensas a defectos que otras.
- Para revisar un modelo de confiabilidad o de llegadas antes de usarlo en la planeación.

## Cómo funciona

La distribución de Poisson describe conteos de eventos independientes que ocurren a una tasa promedio constante. Su varianza es igual a su media, y esa es la propiedad que más a menudo falla en la práctica.

- H₀: los conteos siguen una distribución de Poisson.
- H₁: no la siguen.

Pasos:

1. Estima el conteo medio: λ̂ = eventos totales / número de unidades.
2. Para cada valor de conteo k, calcula la probabilidad de Poisson y el número esperado de unidades:

```formula
Eₖ = n · e^(−λ̂) λ̂ᵏ / k!
```

3. Junta todos los conteos a partir de cierto valor en una categoría final "k o más", usando 1 menos la probabilidad acumulada.
4. Combina categorías vecinas hasta que cada conteo esperado sea de al menos 5 (una regla común; algunas fuentes aceptan unas cuantas celdas entre 1 y 5).
5. Calcula el estadístico chi-cuadrada sobre las m categorías:

```formula
χ² = Σ (Oₖ − Eₖ)² / Eₖ,   gl = m − 1 − 1
```

Se pierde un grado de libertad porque los conteos esperados deben sumar n, y otro más porque λ se estimó con los datos.

Una revisión rápida que acompaña a la prueba es el **índice de dispersión**, la varianza de los conteos dividida entre su media. Es cercano a 1 con datos de Poisson, bastante mayor que 1 cuando los eventos se agrupan (sobredispersión) y menor que 1 cuando son más regulares que el azar.

## Ejemplo

Una fábrica de tejidos inspecciona cada rollo de 50 m de una tela técnica en busca de fallas. Antes de montar una gráfica C, el ingeniero de calidad revisa si los conteos de fallas son de Poisson. En 100 rollos, los conteos fueron:

| Fallas por rollo | 0 | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- | --- |
| Número de rollos | 24 | 25 | 27 | 17 | 5 | 2 |

El total es de 160 fallas en 100 rollos, así que λ̂ = 1.60. Los números esperados de rollos con 4 y con 5 o más fallas son 5.51 y 2.37, así que se combinan en una sola categoría "4 o más" con un conteo esperado de 7.88:

| Fallas | 0 | 1 | 2 | 3 | 4 o más |
| --- | --- | --- | --- | --- | --- |
| Observado | 24 | 25 | 27 | 17 | 7 |
| Esperado | 20.19 | 32.30 | 25.84 | 13.78 | 7.88 |
| (O − E)²/E | 0.719 | 1.651 | 0.052 | 0.751 | 0.099 |

```chart
{"type": "lines", "title": "Rollos observados y esperados por número de fallas", "x": ["0", "1", "2", "3", "4 o más"], "series": [{"name": "Observado", "y": [24, 25, 27, 17, 7]}, {"name": "Esperado (Poisson)", "y": [20.19, 32.30, 25.84, 13.78, 7.88]}], "xLabel": "Fallas por rollo", "yLabel": "Número de rollos"}
```

- χ² = 0.719 + 1.651 + 0.052 + 0.751 + 0.099 = 3.27.
- gl = 5 categorías − 1 − 1 = 3.
- Valor p = P(χ²₃ ≥ 3.27) = 0.35.
- Índice de dispersión: varianza 1.616 / media 1.60 = 1.01.

## Cómo interpretar los resultados

### En palabras sencillas

Los conteos de fallas se ajustan al patrón: el valor p, la probabilidad de una diferencia al menos así de grande si los conteos de verdad lo siguieran, es 0.35, muy por encima del umbral usual de 0.05. Los conteos también se dispersan más o menos lo que el patrón predice, 1.01 veces. La mayor diferencia, menos rollos con exactamente una falla de los esperados, es del tamaño que da el azar en 100 rollos. Así que el ingeniero puede graficar las fallas por rollo con una línea central en 1.60 y una línea superior en unas 5.4 fallas. Si los conteos se hubieran dispersado mucho más, las fallas estarían llegando en ráfagas: primero busca el telar o el hilo detrás de ellas.

### Los detalles

- **El valor p** de 0.35 no da evidencia contra el modelo de Poisson. El índice de dispersión de 1.01 coincide: los conteos varían más o menos lo que deberían variar los conteos de Poisson.
- **La mayor contribución** viene de los rollos con exactamente 1 falla (25 observados, 32.3 esperados). Es el tipo de diferencia que produce el azar en 100 rollos, no un patrón.
- **En la práctica**, el ingeniero puede usar una gráfica C con límites 1.60 ± 3√1.60, es decir, una línea central de 1.60 y un límite superior de 5.39 fallas por rollo (el límite inferior es 0).
- **Si la prueba hubiera fallado** con un índice de dispersión muy arriba de 1, los límites de la gráfica C serían demasiado estrechos y darían falsas alarmas. Busca la causa de los cúmulos (un telar que produce fallas en ráfagas, un lote de hilo malo) y considera una [gráfica U′ de Laney](learn:laney-u-chart) si la sobredispersión es una característica estable del proceso.

## Errores comunes

- **Dejar celdas con conteos esperados diminutos.** Una celda con un conteo esperado de 0.5 y una unidad observada suma 0.5 a χ², y unas cuantas celdas así pueden hacer que un buen ajuste se vea malo. Combina la cola.
- **Olvidar el grado de libertad de λ.** Con λ estimada con los datos, gl es el número de categorías menos 2, no menos 1. Usar los gl equivocados hace la prueba demasiado permisiva.
- **Probar conteos de unidades de distinto tamaño.** Los rollos de 50 m y de 100 m tienen medias distintas. Usa unidades del mismo tamaño, o trabaja con tasas y una gráfica U.
- **Tomar un resultado favorable como prueba.** Con pocas unidades, la prueba no detecta una sobredispersión moderada. El índice de dispersión y el conocimiento del proceso son parte de la respuesta.

## Preguntas frecuentes

### ¿Por qué se combinan categorías?

La aproximación chi-cuadrada a la distribución del estadístico es mala cuando los conteos esperados son pequeños. Combinar las categorías escasas de la cola la mantiene confiable. La regla práctica que se usa aquí es un conteo esperado de al menos 5 en cada categoría. StatLab agrupa más fino, como describe la página de fórmulas: cada categoría espera al menos 2, y el resultado avisa cuando más de 20% de ellas esperan menos de 5, así que sus categorías pueden diferir de un cálculo a mano con esta regla.

### ¿Qué significa sobredispersión?

Que los conteos varían más de lo que variaría una distribución de Poisson con la misma media. Por lo general indica que los eventos se agrupan, o que la tasa cambia de una unidad a otra. Los límites de control y las pruebas basadas en el modelo de Poisson quedan entonces demasiado estrechos.

### ¿Puedo probar contra una media conocida en lugar de la media de la muestra?

Sí. Si λ está dada de antemano (por ejemplo, por una especificación o un historial largo), úsala para calcular los conteos esperados y no restes el grado de libertad extra: gl = m − 1. Esa es la [prueba de bondad de ajuste de chi-cuadrada](learn:chi-square-goodness-of-fit-test) general.

### ¿Cuántas unidades necesito?

Las suficientes para que varias categorías tengan conteos esperados de 5 o más. Con una media de alrededor de 1 a 3, unas 50 a 100 unidades son un mínimo práctico.
