---
title: Prueba t de 1 muestra: cómo hacerla e interpretarla, con ejemplo
description: Cómo la prueba t de 1 muestra compara una media con un objetivo cuando σ es desconocida, con fórmula, supuestos, un ejemplo de lotes químicos y su intervalo.
slug: prueba-t-de-1-muestra
category: basic-statistics
tools: stat.basic.one-t
related: one-sample-z-test, wilcoxon-signed-rank-test, equivalence-test-one-sample, sample-size-1-sample-t, confidence-intervals-explained, hypothesis-testing-explained
updated: 2026-12-02
---

La **prueba t de 1 muestra** revisa si la media de un proceso difiere de un valor objetivo o de referencia, usando solo la muestra para estimar la dispersión. Divide la distancia entre la media de la muestra y el objetivo entre el error estándar estimado s/√n y lee el valor p de la distribución t con n − 1 grados de libertad. Es la prueba de todos los días para preguntar "¿este proceso está en el objetivo?".

## En palabras sencillas

Esta prueba revisa si el promedio de un proceso difiere de un objetivo, como una viscosidad de 450. Compara qué tan lejos está el promedio de tu muestra del objetivo con cuánto se movería el promedio por azar, juzgado por la dispersión de la propia muestra. Si la diferencia es mayor de lo que el azar daría de ordinario, el proceso probablemente se movió. También da el rango donde probablemente está el promedio verdadero.

## Cuándo usarla

- Un lote, ajuste o proveedor nuevo debe dar un valor nominal y quieres saber si su media se desvió.
- Necesitas un intervalo de confianza para la media de un proceso para un reporte o una validación.
- Estás revisando un método de medición contra un patrón de referencia con valor conocido (una revisión de sesgo).
- No tienes una σ confiable de largo plazo. Si la tienes, aplica la [prueba Z de 1 muestra](learn:one-sample-z-test).

## Cómo funciona

Hipótesis, con μ la media del proceso y μ₀ el objetivo:

- H₀: μ = μ₀.
- H₁: μ ≠ μ₀ (bilateral), o μ > μ₀, o μ < μ₀ (unilateral).

El estadístico de prueba, con s la desviación estándar de la muestra:

```formula
t = (x̄ − μ₀) / (s / √n),   gl = n − 1
```

En una prueba bilateral el valor p es 2 × (1 − T(|t|)), donde T es la función de distribución t con n − 1 grados de libertad. El intervalo de confianza para la media es:

```formula
x̄ ± t(1 − α/2, n − 1) · s / √n
```

Supuestos:

- Las observaciones son independientes, por ejemplo lotes o piezas que no dependen de la anterior.
- Los datos vienen de una distribución más o menos normal. La prueba es bastante robusta: con 15 a 20 valores, una asimetría moderada afecta poco, y con 30 o más la media se acerca a la normal para la mayoría de las formas. Con muestras pequeñas y asimetría clara o valores atípicos, usa la prueba de [Wilcoxon de 1 muestra](learn:wilcoxon-signed-rank-test) o la [prueba de los signos](learn:sign-test).

## Ejemplo

Una planta de resinas tiene como objetivo una viscosidad de 450 mPa·s a 25 °C, con límites de especificación de 420 a 480. Después de cambiar de proveedor de una materia prima, la planta hace 12 lotes:

| Viscosidad (mPa·s) | | | | | |
| --- | --- | --- | --- | --- | --- |
| 476 | 448 | 444 | 452 | 443 | 473 |
| 466 | 463 | 472 | 449 | 442 | 460 |

```chart
{"type": "histogram", "title": "Viscosidad de 12 lotes con la nueva materia prima", "values": [476, 448, 444, 452, 443, 473, 466, 463, 472, 449, 442, 460], "lsl": 420, "usl": 480, "target": 450, "xLabel": "Viscosidad (mPa·s)"}
```

La pregunta: ¿la nueva materia prima alejó la viscosidad media de 450? La prueba es bilateral con α = 0.05.

- x̄ = 457.33, s = 12.53, n = 12.
- Error estándar: 12.53/√12 = 3.617.
- t = (457.33 − 450)/3.617 = 2.03, con 11 grados de libertad.
- Valor p = 2 × (1 − T(2.03; 11)) = 0.068.
- t(0.975, 11) = 2.201, así que el IC de 95% es 457.33 ± 2.201 × 3.617 = 449.37 a 465.29.

| N | Media | Desv. est. | EE de la media | t | gl | Valor p | IC de 95% |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 12 | 457.33 | 12.53 | 3.617 | 2.03 | 11 | 0.068 | (449.37, 465.29) |

Una [prueba de normalidad](learn:normality-test) de Anderson–Darling con los 12 valores da p = 0.26, así que el supuesto de normalidad es razonable.

## Cómo interpretar los resultados

### En palabras sencillas

Los 12 lotes promedian 457.3 contra el objetivo de 450. El valor p, la probabilidad de un promedio así de alejado si el promedio verdadero siguiera en 450, es 0.068, arriba del umbral usual de 0.05, así que los datos no muestran que la nueva materia prima haya movido la viscosidad. Eso no prueba que no la movió: el rango que atrapa el promedio verdadero 95 veces de cada 100 va de cerca de 449 a 465. Con 465, los lotes quedarían cerca del límite superior de 480 y algunos fallarían. La conclusión honesta es "no se demostró que sea distinto, ni que esté bien". Unos 40 lotes en total reducirían a la mitad el ancho de ese rango.

### Los detalles

- **El valor p** de 0.068 está arriba de 0.05. Los datos no dan evidencia suficiente de que la media se haya alejado de 450.
- **Eso no prueba que la media sea 450.** El intervalo dice que la media real podría estar entre unos 449 y 465. Una media de 465 dejaría solo 15 mPa·s hasta el límite superior, unas 1.2 desviaciones estándar, lo que produciría lotes fuera de especificación con frecuencia.
- **El intervalo es la respuesta más útil.** Muestra lo que los datos descartan (medias menores que 449) y lo que todavía permiten. Aquí la conclusión honesta es "no se demostró que sea distinta, pero tampoco que esté bien".
- **Decide el siguiente paso con el intervalo.** Más lotes lo harán más angosto; con la misma dispersión, unos 40 lotes en total reducirían la mitad del ancho más o menos a la mitad. Si la meta es mostrar que el material nuevo es equivalente dentro de un margen declarado, haz una [prueba de equivalencia](learn:equivalence-test-one-sample), que pone la carga de la prueba donde corresponde.

## Errores comunes

- **Leer "no se rechaza H₀" como "la media está en el objetivo".** Una muestra pequeña puede no detectar un corrimiento real e importante. Reporta siempre el intervalo.
- **Ignorar el orden de los datos.** Si los lotes suben con el tiempo, la media de los 12 no describe a ninguno. Grafica primero los datos en orden de tiempo, por ejemplo con una [gráfica de corridas](learn:run-chart).
- **Hacer varias pruebas unilaterales hasta que una salga significativa.** Elige la alternativa antes de ver los datos.
- **Usarla con datos con fuerte dependencia en el tiempo.** Los datos autocorrelacionados hacen que s subestime la variación de la media, lo que infla t.

## Preguntas frecuentes

### ¿Cuántos grados de libertad tiene una prueba t de 1 muestra?

n − 1. Se gasta un grado de libertad al estimar la media, desde la cual se mide la desviación estándar. Con 12 lotes hay 11 grados de libertad.

### ¿Qué tan grande debe ser la muestra?

La prueba funciona con cualquier n de 2 o más, pero las muestras pequeñas dan intervalos anchos y poca potencia. Elige n según el corrimiento que necesitas detectar con [tamaño de muestra para t de 1 muestra](learn:sample-size-1-sample-t).

### ¿La prueba t es válida si mis datos no son normales?

Con desviaciones moderadas y muestras de unos 20 o más, sí, porque la media muestral se acerca a la normal. Con muestras pequeñas y claramente asimétricas, o con valores atípicos, usa una prueba no paramétrica sobre la mediana.

### ¿Qué diferencia hay entre la prueba t y un intervalo de confianza?

Usan los mismos números. Una prueba bilateral con α = 0.05 rechaza H₀ exactamente cuando el intervalo de 95% no contiene μ₀. El intervalo además muestra qué tan grande podría ser la diferencia.
