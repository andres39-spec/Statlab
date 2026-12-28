---
title: Capacidad de proceso no normal: Ppk para datos sesgados
description: Cómo calcular Ppk y las PPM esperadas cuando los datos no son normales, ajustando una distribución como la lognormal, con un ejemplo de planitud.
slug: analisis-de-capacidad-no-normal
category: capability
tools: stat.quality.capability.nonnormal
related: individual-distribution-identification, box-cox-transformation, johnson-transformation, capability-analysis-normal, capability-automated, normality-test
updated: 2026-12-02
---

Un **análisis de capacidad no normal** mide qué tan bien cumple un proceso su especificación cuando los datos no siguen una distribución normal. En lugar de la curva normal, ajusta una distribución que corresponda a la forma de los datos (lognormal, Weibull, gamma, exponencial y otras) y usa las áreas de las colas y los percentiles de esa distribución para calcular Pp, Ppk y las partes por millón esperadas fuera de especificación.

## En palabras sencillas

Un análisis de capacidad pregunta qué tan bien caben tus piezas dentro de la especificación. La versión usual supone que las mediciones forman una campana, la mayoría de los valores cerca del centro y menos más lejos, pero algunas mediciones, como la planitud o la redondez, no pueden bajar de cero y tienen una cola larga de valores grandes. Esta versión primero busca una curva que siga la forma real de tus datos y luego usa la cola de esa curva para predecir cuántas piezas quedarán fuera del límite. Con la forma equivocada el error puede ser de mil veces.

## Cuándo usarlo

- La característica tiene un límite natural y los datos se amontonan contra él: planitud, descentramiento, redondez, conteo de partículas, tasa de fuga, tiempo para completar una tarea. Suelen estar sesgados a la derecha.
- Una [prueba de normalidad](learn:normality-test) rechaza la distribución normal, y la razón es la física del proceso, no una causa especial ni la mezcla de dos flujos.
- Necesitas PPM confiables en la cola. Una normal ajustada a datos sesgados suele subestimar la cola larga, justo donde está el límite de especificación.
- Si prefieres trabajar en una escala normal, la alternativa es una [transformación de Box-Cox](learn:box-cox-transformation) o una [transformación de Johnson](learn:johnson-transformation).

## Cómo funciona

1. **Elige una distribución.** Ajusta varias candidatas y compáralas con la [identificación de distribución individual](learn:individual-distribution-identification): el estadístico de Anderson-Darling y la gráfica de probabilidad muestran cuál sigue a los datos. Prefiere una distribución que además tenga sentido físico.
2. **Estima sus parámetros**, por lo general por máxima verosimilitud.
3. **Calcula las PPM esperadas** como el área de la distribución ajustada más allá de cada límite de especificación, por 10⁶.
4. **Calcula los índices.** Sin curva normal no hay una sola σ, así que la dispersión de "±3σ" se reemplaza por los percentiles que en una normal estarían a ±3σ: el percentil 0.135, la mediana y el percentil 99.865. Es el método de percentiles:

```formula
Pp = (LES − LEI) / (X₀.₉₉₈₆₅ − X₀.₀₀₁₃₅)
PPU = (LES − X₀.₅) / (X₀.₉₉₈₆₅ − X₀.₅)
PPL = (X₀.₅ − LEI) / (X₀.₅ − X₀.₀₀₁₃₅)
Ppk = mín(PPU, PPL)
```

Una segunda convención, el método Z, convierte la fracción esperada fuera de especificación p en el índice que necesitaría un proceso normal para producirla: Ppk = Φ⁻¹(1 − p) / 3. Con datos normales ambos métodos coinciden; con datos sesgados difieren, así que indica cuál reportas. Ambos describen el desempeño general; los índices dentro de subgrupos (Cp, Cpk) no suelen reportarse para una distribución no normal ajustada.

## Ejemplo

Una celda de maquinado rectifica la cara de sello de la carcasa de una bomba. El plano permite una planitud máxima de 40 µm (LES = 40, sin límite inferior; la planitud no puede ser menor que 0). Estas son 30 carcasas de una semana, en µm:

8.2, 10.2, 23.3, 14.8, 5.3, 11.0, 8.3, 11.8, 5.3, 12.3, 12.2, 22.4, 12.7, 13.8, 5.6, 30.3, 4.6, 18.1, 9.5, 7.4, 8.2, 8.1, 13.1, 10.5, 21.4, 4.8, 11.0, 7.4, 15.6, 4.2

```chart
{"type": "histogram", "title": "Planitud de la cara de sello", "values": [8.2, 10.2, 23.3, 14.8, 5.3, 11.0, 8.3, 11.8, 5.3, 12.3, 12.2, 22.4, 12.7, 13.8, 5.6, 30.3, 4.6, 18.1, 9.5, 7.4, 8.2, 8.1, 13.1, 10.5, 21.4, 4.8, 11.0, 7.4, 15.6, 4.2], "usl": 40, "xLabel": "Planitud (µm)"}
```

El histograma tiene una cola larga a la derecha. La media es 11.71 µm, la desviación estándar 6.25 µm y la mediana 10.75 µm.

**Si supusieras normalidad:** PPU = (40 − 11.71) / (3 × 6.25) = 1.51, y la curva normal predice unas 3 PPM por encima de 40 µm. Pero la prueba de Anderson-Darling rechaza el modelo normal (A² = 0.955, p = 0.014), y la misma curva predice que el 3% de las carcasas tendría planitud negativa, lo cual es imposible.

**Con un ajuste lognormal:** los logaritmos naturales de los datos tienen media μ = 2.334 y desviación estándar de máxima verosimilitud σ = 0.503. La prueba de Anderson-Darling sobre el ajuste lognormal da A² = 0.223, p = 0.81, y la gráfica de probabilidad es recta. Los percentiles son Xₚ = exp(μ + σ·zₚ):

| Percentil | Valor (µm) |
| --- | --- |
| X₀.₀₀₁₃₅ | 2.28 |
| X₀.₅ (mediana) | 10.32 |
| X₀.₉₉₈₆₅ | 46.66 |

PPU = (40 − 10.32) / (46.66 − 10.32) = 0.82. La fracción esperada por encima de 40 µm es 1 − Φ((ln 40 − 2.334) / 0.503) = 0.00353, unas 3,530 PPM. Con el método Z, Ppk = Φ⁻¹(1 − 0.00353) / 3 = 0.90.

## Cómo interpretar los resultados

### En palabras sencillas

Suponiendo una campana, solo unas 3 carcasas por millón pasarían del límite de planitud de 40 micrómetros, lo que parece excelente. Pero la planitud tiene una cola larga a la derecha, y una curva que la sigue predice unas 3,530 por millón, más o menos una carcasa de cada 280. Ninguna de las 30 carcasas medidas pasó del límite, y aun así el proceso no mantiene sus piezas dentro de la especificación con suficiente margen. Trabaja en lo que causa la carcasa mala ocasional, como la fuerza de sujeción o la temperatura de la pieza.

### Los detalles

- **La respuesta normal se equivocaba por un factor de mil.** Unas 3 PPM contra unas 3,530 PPM. Toda la diferencia está en la cola derecha, que la curva normal recorta.
- **El proceso no es capaz.** Ppk es 0.82 por el método de percentiles y 0.90 por el método Z, ambos muy por debajo de 1.33. Ninguna de las 30 carcasas pasó de 40 µm, pero el modelo lognormal dice que más o menos una de cada 280 lo hará.
- **Busca lo que alimenta la cola.** En planitud suele ser la fuerza de sujeción, la temperatura de la pieza o el reavivado de la muela. Bajar la mediana también ayuda, porque la dispersión lognormal crece con ella.
- **Revisa el ajuste antes que los índices.** Si varias distribuciones ajustan igual de bien, compara sus PPM. Si difieren mucho, los datos no alcanzan para distinguirlas y necesitas más mediciones.

## Errores comunes

- **Elegir la distribución que da el mejor Ppk.** Elige por ajuste y por física, y luego acepta el índice que resulte.
- **Ajustar una distribución a un proceso inestable.** La mezcla de dos máquinas o un salto a la mitad puede parecer sesgo. Revisa una [gráfica de control](learn:i-mr-chart) y separa los datos por origen primero.
- **Confiar en la cola lejana con pocos datos.** Treinta valores fijan el centro de una distribución, no su percentil 99.865. La cola sale del modelo, así que la elección del modelo importa más que los decimales.
- **Mezclar métodos entre reportes.** El Ppk por percentiles y el Ppk por el método Z difieren con los mismos datos (0.82 y 0.90 aquí). Usa siempre el mismo.

## Preguntas frecuentes

### ¿Qué distribución pruebo primero?

Para características unilaterales acotadas en cero (planitud, descentramiento, impurezas), la lognormal y la Weibull son las primeras candidatas habituales. Compáralas en gráficas de probabilidad con la [identificación de distribución individual](learn:individual-distribution-identification).

### ¿Es mejor una transformación que ajustar una distribución?

Ninguna es mejor en general. Una transformación te deja usar herramientas basadas en la normal, como las gráficas de control; ajustar una distribución conserva las unidades originales. Ambas deberían dar PPM parecidas cuando las dos ajustan bien.

### ¿Puedo reportar Cpk con datos no normales?

Cpk se define a partir de la variación dentro de subgrupos de un proceso normal. Para una distribución no normal ajustada, reporta Ppk y PPM. Si un cliente exige Cpk, acuerda con él qué método acepta.

### ¿Por qué la normal ajustada predice valores menores que cero?

Porque la curva normal es simétrica y se extiende sin límite hacia ambos lados. Cuando la media está a solo unas dos desviaciones estándar de un límite físico, la curva pone una parte visible de su área más allá de él. Es una señal clara de que el modelo normal no tiene la forma correcta.
