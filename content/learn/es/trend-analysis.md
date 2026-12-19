---
title: Análisis de tendencia: lineal, cuadrática y exponencial
description: Cómo ajustar una tendencia lineal, cuadrática o exponencial a una serie de tiempo, comparar modelos con MAPE, MAD y MSD, y pronosticar los siguientes periodos.
slug: analisis-de-tendencia
category: time-series
tools: stat.time-series.trend
related: decomposition, double-exponential-smoothing, moving-average-forecast, time-series-plot, regression-analysis
updated: 2026-12-02
---

El **análisis de tendencia** ajusta una curva suave del tiempo a una serie, como pedidos mensuales o desperdicio semanal, y extiende esa curva para pronosticar los siguientes periodos. Es el modelo de pronóstico más sencillo: toda la historia recibe una sola ecuación, cada punto pesa lo mismo y no hay patrón estacional. Úsalo cuando la serie avanza de forma constante en una dirección y quieres una proyección clara y fácil de explicar.

## En palabras sencillas

El análisis de tendencia traza una sola curva suave a través de toda una historia, como los pedidos mensuales, y la extiende para pronosticar los próximos meses, como prolongar la línea de la tabla de crecimiento de un niño. Cada mes cuenta lo mismo y no hay patrón de temporada. Sirve para series que se mueven de forma constante en una dirección cuando quieres una proyección simple que puedas explicar.

## Cuándo usarlo

- Una [gráfica de series de tiempo](learn:time-series-plot) muestra una subida o bajada constante sin un patrón estacional que se repita.
- Necesitas un pronóstico a pocos periodos que puedas explicar con una ecuación.
- Quieres comparar una tendencia en línea recta con una curva (crecimiento que se acelera o se frena).
- Necesitas una línea de tendencia para quitarla antes de ver lo que queda, por ejemplo antes de una [descomposición](learn:decomposition).

Si la serie tiene estaciones, usa la descomposición o el [método de Winters](learn:winters-method). Si la tendencia misma cambia con el tiempo, los métodos de suavización como la [suavización exponencial doble](learn:double-exponential-smoothing) se adaptan mejor.

## Cómo funciona

Numera los periodos t = 1, 2, …, n y ajusta uno de estos modelos por mínimos cuadrados:

```formula
Lineal:       ŷₜ = b₀ + b₁·t
Cuadrático:   ŷₜ = b₀ + b₁·t + b₂·t²
Exponencial:  ŷₜ = b₀ · b₁ᵗ
```

El modelo lineal suma la misma cantidad cada periodo. El cuadrático suma una cantidad que crece o se reduce en un paso constante, así que puede curvarse hacia arriba o hacia abajo. El exponencial crece el mismo porcentaje cada periodo: b₁ = 1.03 significa 3% por periodo. Este artículo ajusta el modelo exponencial con una recta sobre ln(yₜ), que es el enfoque usual; un ajuste no lineal directo da coeficientes un poco distintos.

Tres medidas de exactitud comparan los ajustes, con los errores eₜ = yₜ − ŷₜ:

```formula
MAPE = (100/n) · Σ |eₜ / yₜ|     (error porcentual absoluto medio)
MAD  = (1/n) · Σ |eₜ|            (desviación absoluta media)
MSD  = (1/n) · Σ eₜ²             (desviación cuadrática media)
```

En las tres, menor es mejor. MAPE está en porcentaje, MAD en las unidades de los datos, y MSD castiga más los errores grandes.

## Ejemplo

Un distribuidor de tornillería industrial registra los pedidos recibidos por mes durante dos años:

| Meses | Pedidos |
| --- | --- |
| 1–6 | 475, 385, 461, 451, 465, 482 |
| 7–12 | 455, 507, 505, 611, 556, 557 |
| 13–18 | 573, 579, 585, 615, 650, 650 |
| 19–24 | 693, 684, 706, 757, 753, 749 |

Los tres modelos ajustados:

| Modelo | Ecuación | MAPE | MAD | MSD |
| --- | --- | --- | --- | --- |
| Lineal | 393.605 + 14.858·t | 3.61 | 19.47 | 742.2 |
| Cuadrático | 417.777 + 9.280·t + 0.22312·t² | 3.24 | 17.39 | 651.2 |
| Exponencial | 411.947 × 1.026245ᵗ | 3.26 | 17.49 | 655.9 |

```chart
{"type": "lines", "title": "Pedidos mensuales con tendencias lineal y exponencial", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24"], "series": [{"name": "Pedidos", "y": [475, 385, 461, 451, 465, 482, 455, 507, 505, 611, 556, 557, 573, 579, 585, 615, 650, 650, 693, 684, 706, 757, 753, 749]}, {"name": "Tendencia lineal", "y": [408.5, 423.3, 438.2, 453.0, 467.9, 482.8, 497.6, 512.5, 527.3, 542.2, 557.0, 571.9, 586.8, 601.6, 616.5, 631.3, 646.2, 661.1, 675.9, 690.8, 705.6, 720.5, 735.3, 750.2]}, {"name": "Tendencia exponencial", "y": [422.8, 433.9, 445.2, 456.9, 468.9, 481.2, 493.9, 506.8, 520.1, 533.8, 547.8, 562.2, 576.9, 592.0, 607.6, 623.5, 639.9, 656.7, 673.9, 691.6, 709.8, 728.4, 747.5, 767.1]}], "xLabel": "Mes", "yLabel": "Pedidos"}
```

El ajuste lineal deja un patrón: sus residuos son casi todos negativos del mes 11 al 18 y casi todos positivos en los últimos seis meses, lo que indica que el crecimiento se acelera. Los modelos cuadrático y exponencial captan esa curva y ajustan casi igual de bien (MSD 651 contra 656). El modelo exponencial se lee como un crecimiento de cerca de 2.6% al mes.

Pronósticos para los siguientes seis meses:

| Mes | 25 | 26 | 27 | 28 | 29 | 30 |
| --- | --- | --- | --- | --- | --- | --- |
| Lineal | 765.1 | 779.9 | 794.8 | 809.6 | 824.5 | 839.4 |
| Cuadrático | 789.2 | 809.9 | 831.0 | 852.6 | 874.5 | 897.0 |
| Exponencial | 787.3 | 807.9 | 829.1 | 850.9 | 873.2 | 896.1 |

Los modelos curvos coinciden con diferencia de una unidad en el mes 30, y ambos quedan unos 57 pedidos arriba de la recta. El distribuidor planea el personal del almacén con el pronóstico exponencial, porque un crecimiento porcentual constante es más fácil de defender que una cuadrática, y comparará cada mes el pronóstico con los pedidos reales.

## Cómo interpretar los resultados

### En palabras sencillas

Los pedidos crecen cada vez más rápido: la línea recta se queda abajo en los meses de en medio y arriba en los últimos, así que una curva se ajusta mejor. Los dos modelos curvos se ajustan casi igual de bien; uno se lee como un crecimiento constante de cerca de 2.6% al mes. Ambos pronostican unos 896 pedidos para el mes 30, unos 57 arriba de la línea recta. Las pequeñas diferencias en sus calificaciones de precisión son ruido; la distancia de 57 pedidos entre modelos razonables es parte de la incertidumbre del pronóstico. Planea con el pronóstico curvo y compáralo cada mes con los pedidos reales.

### Los detalles

- **Compara las medidas de exactitud entre modelos,** pero no persigas diferencias pequeñas. Una brecha como 651 contra 656 es ruido.
- **Revisa los residuos en el tiempo.** Una racha de residuos del mismo signo indica que la forma del modelo está mal, como con el ajuste lineal aquí.
- **Lee los coeficientes en términos del negocio.** La pendiente lineal es la cantidad que se suma por periodo (14.9 pedidos al mes); el b₁ exponencial es el factor de crecimiento (2.6% al mes).
- **Trata las diferencias entre pronósticos como riesgo del modelo.** Cuando modelos razonables difieren en 57 pedidos a seis meses, esa dispersión es parte de la respuesta.

## Errores comunes

- **Extrapolar demasiado lejos.** Una tendencia ajustada a 24 meses dice poco sobre el mes 48; una cuadrática puede dar vuelta bruscamente al salir de los datos.
- **Ajustar una tendencia a datos estacionales.** Una oscilación estacional infla los errores y puede sesgar la pendiente si la serie empieza y termina en estaciones distintas.
- **Ignorar un cambio de nivel.** Un cliente nuevo o un cambio de precio puede crear un escalón que una curva suave convierte en una pendiente falsa.
- **Tomar las medidas de exactitud como error de pronóstico.** MAPE, MAD y MSD describen el ajuste a los datos pasados; los errores reales de pronóstico suelen ser mayores.

## Preguntas frecuentes

### ¿Qué medida de exactitud uso para elegir un modelo?

Usa MSD si los errores grandes son costosos, MAD si quieres un error en las unidades de los datos y MAPE para comparar series de escalas distintas. Suelen coincidir; cuando no coinciden, los modelos están cerca y la decisión debe tomarse por otras razones.

### ¿En qué se diferencia el análisis de tendencia de la regresión lineal?

Es una regresión con el tiempo como único predictor. La diferencia está en el uso: la meta es un pronóstico, y las observaciones están ordenadas en el tiempo, así que los errores suelen estar correlacionados. Eso hace que los valores p usuales de la regresión sean demasiado optimistas.

### ¿Qué pasa si el crecimiento se estabiliza?

Ninguno de los tres modelos tiene techo. Un modelo de curva S (logístico) sube y luego se estabiliza hacia un límite, lo que sirve para adopción o saturación, como la proporción de máquinas que ya usan una herramienta nueva. A corto plazo, una cuadrática con b₂ negativo también puede describir un crecimiento que se frena, pero tarde o temprano empezará a bajar.

### ¿Cuántos periodos necesito?

Al menos una docena para una recta, y más para una curva. Con menos puntos, una curva ajusta ruido y sus pronósticos oscilan mucho.
