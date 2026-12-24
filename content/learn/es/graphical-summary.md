---
title: Resumen gráfico: estadísticas, histograma e intervalos juntos
description: Qué muestra un resumen gráfico, cómo se calculan sus intervalos de confianza y su prueba de normalidad, con un ejemplo de 25 bolsas de café.
slug: resumen-grafico
category: basic-statistics
tools: stat.basic.graphical-summary
related: descriptive-statistics, normality-test, histogram, boxplot, confidence-intervals-explained, one-sample-t-test
updated: 2026-12-02
---

Un **resumen gráfico** reúne en una sola página todo lo que necesitas para juzgar una columna de datos: las estadísticas descriptivas, un histograma con una curva normal, una gráfica de caja, la prueba de normalidad de Anderson–Darling e intervalos de confianza de 95% para la media, la mediana y la desviación estándar. Responde tres preguntas a la vez: cómo se ven los datos, si podrían ser normales y con qué precisión ubican el centro y la dispersión del proceso.

## En palabras sencillas

Un resumen gráfico pone en una sola página todo lo que necesitas para juzgar una columna de números: las cifras clave, un histograma (barras que cuentan los valores en cada rango) con una curva de campana suave encima, una gráfica de caja, una revisión de si los valores podrían venir de un patrón en forma de campana donde la mayoría de los valores quedan cerca del centro, y rangos para dónde están probablemente el centro y la dispersión verdaderos. Responde tres preguntas a la vez: ¿cómo se ven los datos?, ¿siguen la forma de campana?, y ¿con qué precisión describen el proceso?

## Cuándo usarlo

- Como primera revisión de una columna nueva, antes de un estudio de capacidad, una gráfica de control o una prueba de hipótesis.
- Cuando tienes que reportar una media o una desviación estándar con su incertidumbre, no solo un número.
- Cuando debes elegir entre una prueba basada en la media (como la [prueba t de 1 muestra](learn:one-sample-t-test)) y una basada en la mediana (como la [prueba de los signos](learn:sign-test) o [Wilcoxon de 1 muestra](learn:wilcoxon-signed-rank-test)).
- Cuando quieres mostrarle a un equipo la forma de un proceso en una sola imagen.

## Cómo funciona

El resumen combina piezas que tienen su propio artículo:

- **Estadísticas descriptivas**: N, media, desviación estándar, varianza, mínimo, cuartiles, mediana y máximo, como en [estadísticas descriptivas](learn:descriptive-statistics). Los cuartiles usan la regla (n + 1)p.
- **Asimetría y curtosis**: las versiones muestrales ajustadas. La asimetría es cercana a 0 en datos simétricos y positiva con una cola larga a la derecha. La curtosis (curtosis en exceso) es cercana a 0 en datos normales, positiva con colas pesadas y negativa con datos planos de colas cortas.
- **Histograma y gráfica de caja**: el [histograma](learn:histogram) muestra la forma; la [gráfica de caja](learn:boxplot) muestra la mediana, los cuartiles y los puntos muy alejados de ellos.
- **Prueba de Anderson–Darling**: revisa si los datos podrían venir de una distribución normal. Consulta [prueba de normalidad](learn:normality-test).
- **Intervalo de confianza para la media**, basado en la distribución t con n − 1 grados de libertad:

```formula
x̄ ± t(0.975, n − 1) · s / √n
```

- **Intervalo de confianza para la desviación estándar**, basado en la distribución chi-cuadrada. Supone datos normales:

```formula
s · √((n − 1) / χ²(0.975, n − 1))  ≤  σ  ≤  s · √((n − 1) / χ²(0.025, n − 1))
```

- **Intervalo de confianza para la mediana**, a partir de los datos ordenados. Va del k-ésimo valor más pequeño al k-ésimo más grande, donde k se elige con la distribución binomial con p = 0.5. Como los rangos son números enteros, la confianza exacta suele quedar un poco arriba de 95%; este artículo reporta esa confianza alcanzada. Algunos programas interpolan entre valores vecinos para llegar a 95% exacto, lo que da límites un poco más angostos; el resumen gráfico de StatLab es uno de ellos, con la interpolación de Hettmansperger y Sheather, y da de 502.34 a 503.76 en este ejemplo.

## Ejemplo

Una línea de empaque llena bolsas de café con etiqueta de 500 g. La llenadora está ajustada para apuntar a 503 g, de modo que casi ninguna bolsa quede con bajo peso. Un técnico pesa 25 bolsas tomadas a lo largo de un turno:

| Peso (g) | | | | |
| --- | --- | --- | --- | --- |
| 503.5 | 501.2 | 504.3 | 504.6 | 499.7 |
| 500.8 | 503.2 | 502.5 | 503.0 | 501.5 |
| 504.5 | 504.3 | 503.1 | 504.9 | 503.8 |
| 501.5 | 503.6 | 501.4 | 504.5 | 502.9 |
| 502.7 | 501.8 | 505.1 | 502.7 | 502.3 |

El resumen gráfico reporta:

| Estadística | Valor |
| --- | --- |
| N | 25 |
| Media | 502.936 |
| Desv. est. | 1.4151 |
| Varianza | 2.0024 |
| Asimetría | −0.385 |
| Curtosis | −0.482 |
| Mínimo | 499.70 |
| Q1 | 501.65 |
| Mediana | 503.00 |
| Q3 | 504.30 |
| Máximo | 505.10 |
| A² de Anderson–Darling | 0.273 (p = 0.637) |
| IC de 95% para la media | 502.352 a 503.520 |
| IC de 95% para la mediana | 502.30 a 503.80 (confianza alcanzada 95.7%) |
| IC de 95% para la desv. est. | 1.105 a 1.969 |

Veamos dos de los intervalos:

- **Media**: t(0.975, 24) = 2.0639, así que la mitad del ancho es 2.0639 × 1.4151 / √25 = 0.584 g, y el intervalo es 502.936 ± 0.584.
- **Mediana**: con n = 25, la probabilidad de que 7 o menos de los 25 valores queden debajo de la mediana real es 0.0216. Así que el intervalo va del 8.º valor más pequeño (502.3) al 8.º más grande (503.8), con confianza 1 − 2 × 0.0216 = 0.957.

```chart
{"type": "histogram", "title": "Histograma del peso de las bolsas de café", "values": [503.5, 501.2, 504.3, 504.6, 499.7, 500.8, 503.2, 502.5, 503.0, 501.5, 504.5, 504.3, 503.1, 504.9, 503.8, 501.5, 503.6, 501.4, 504.5, 502.9, 502.7, 501.8, 505.1, 502.7, 502.3], "lsl": 500, "target": 503, "xLabel": "Peso (g)"}
```

```chart
{"type": "boxplot", "title": "Gráfica de caja del peso de las bolsas de café", "groups": [{"name": "Muestra del turno", "values": [503.5, 501.2, 504.3, 504.6, 499.7, 500.8, 503.2, 502.5, 503.0, 501.5, 504.5, 504.3, 503.1, 504.9, 503.8, 501.5, 503.6, 501.4, 504.5, 502.9, 502.7, 501.8, 505.1, 502.7, 502.3]}], "yLabel": "Peso (g)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Las 25 bolsas siguen bien la forma de campana: la revisión no encuentra nada raro, con una probabilidad del 64% de un alejamiento al menos así de grande en datos con forma de campana, donde la mayoría de los valores quedan cerca del centro. Las bolsas promedian 502.94 g, y el rango que atrapa el promedio verdadero 95 veces de cada 100 va de 502.35 a 503.52 g, que incluye la meta de 503 g, así que la llenadora está en su ajuste. La desviación estándar, la distancia típica de una bolsa al promedio, es de unos 1.4 g, lo que deja la etiqueta de 500 g a solo unas 2 de esas distancias debajo del promedio. Por eso una bolsa pesó 499.7 g: es de esperar que salgan algunas bolsas ligeras. Para reducirlas, sube un poco la meta o reduce la dispersión.

### Los detalles

- **Empieza por la prueba de normalidad.** Un valor p de 0.637 no da motivo para dudar de la normalidad, así que la media, el intervalo t y el intervalo chi-cuadrada para σ son confiables aquí.
- **Lee el intervalo de la media contra el objetivo.** El intervalo de 502.35 a 503.52 g contiene los 503 g, así que los datos no muestran evidencia de que la llenadora esté fuera de su ajuste.
- **Lee la dispersión contra la etiqueta.** Una bolsa pesó 499.7 g, debajo de los 500 g de la etiqueta. Con una media de unos 502.9 g y σ entre 1.1 y 2.0 g, la etiqueta queda apenas de 1.5 a 2.7 desviaciones estándar debajo de la media. Es de esperar que salgan algunas bolsas con bajo peso; un [análisis de capacidad](learn:capability-analysis-normal) diría cuántas.
- **Usa la asimetría y la curtosis como pistas, no como veredictos.** Con 25 valores, una asimetría de −0.39 está dentro de lo que los datos normales producen por azar.
- **Compara los intervalos de la media y la mediana.** Cuando se traslapan, como aquí, el centro está claro. Si los datos son asimétricos, el intervalo de la mediana describe mejor un valor típico.

## Errores comunes

- **Leer el intervalo de 95% como el rango de las bolsas individuales.** El intervalo de la media es de unos ±0.6 g; las bolsas individuales varían unos ±4 g. Usa un [intervalo de tolerancia](learn:tolerance-intervals) para el rango de las piezas.
- **Confiar en el intervalo de σ con datos no normales.** El intervalo chi-cuadrada es sensible a la forma de la distribución. Si la prueba de normalidad falla, tómalo como aproximado.
- **Tomar un valor p alto como prueba de normalidad.** Con muestras pequeñas la prueba tiene poca potencia. Mira también el histograma y la gráfica de probabilidad.
- **Resumir datos mezclados.** Bolsas de dos cabezales de llenado en una misma columna pueden verse normales y esconder dos medias distintas. Resume cada cabezal por separado.

## Preguntas frecuentes

### ¿Por qué la confianza del intervalo de la mediana no es exactamente 95%?

El intervalo de la mediana usa valores reales de los datos como límites, y la confianza de cada par de rangos sale de la distribución binomial en escalones. Se reporta el par más cercano que da al menos 95%, con su confianza exacta. Los intervalos interpolados llegan a 95% pero son una aproximación.

### ¿Qué prueba de normalidad usa el resumen gráfico?

La prueba de Anderson–Darling. Da más peso a las colas que la de Kolmogorov–Smirnov, por lo que detecta bien los problemas en las colas que importan en estudios de capacidad y tolerancias.

### ¿Qué diferencia hay entre un resumen gráfico y las estadísticas descriptivas?

Las estadísticas descriptivas dan solo los números. El resumen gráfico agrega las gráficas, una prueba de normalidad e intervalos de confianza, para que juzgues la forma y la incertidumbre además de los valores.

### ¿Cuántos valores necesito?

No hay un mínimo estricto, pero los intervalos y la prueba de normalidad son muy aproximados con menos de unos 20 valores. Con 25 o más obtienes una imagen útil de la forma; con 100 o más el histograma se vuelve confiable.
