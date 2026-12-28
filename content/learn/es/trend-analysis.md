---
title: Análisis de tendencia: lineal, cuadrática, exponencial y curva S
description: Cómo ajustar una tendencia lineal, cuadrática, exponencial o de curva S a una serie de tiempo, comparar modelos con MAPE, MAD y MSD, y pronosticar los siguientes periodos.
slug: analisis-de-tendencia
category: time-series
tools: stat.time-series.trend
related: decomposition, double-exponential-smoothing, moving-average-forecast, time-series-plot, regression-analysis
updated: 2026-12-24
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
Curva S:      ŷₜ = 10ᵃ / (b₀ + b₁·b₂ᵗ)
```

El modelo lineal suma la misma cantidad cada periodo. El cuadrático suma una cantidad que crece o se reduce en un paso constante, así que puede curvarse hacia arriba o hacia abajo. El exponencial crece el mismo porcentaje cada periodo: b₁ = 1.03 significa 3% por periodo. La curva S (la logística de Pearl y Reed) sube o baja y se nivela: con b₀ mayor que 0 y b₂ entre 0 y 1 tiende al techo 10ᵃ/b₀, donde a es el menor número entero con 10ᵃ igual o mayor que el valor más grande, para que los coeficientes tengan un tamaño fácil de leer.

Los modelos lineal y cuadrático son mínimos cuadrados ordinarios. Los modelos exponencial y de curva S se ajustan por mínimos cuadrados no lineales en la escala de los propios datos, los coeficientes que hacen mínima Σ(yₜ − ŷₜ)², hallados con pasos de Gauss-Newton y terminados con el método de Newton. Muchos textos ajustan el modelo exponencial con una recta sobre ln(yₜ), que pesa más los valores pequeños y da coeficientes un poco distintos (411.947 × 1.026245ᵗ en el ejemplo de abajo). Si el mejor ajuste de la curva S deja b₀ en 0 o por debajo, los datos aún no muestran techo y la curva sigue creciendo.

Tres medidas de exactitud comparan los ajustes, con los errores eₜ = yₜ − ŷₜ:

```formula
MAPE = (100/n) · Σ |eₜ / yₜ|     (error porcentual absoluto medio)
MAD  = (1/n) · Σ |eₜ|            (desviación absoluta media)
MSD  = (1/n) · Σ eₜ²             (desviación cuadrática media)
```

En las tres, menor es mejor. MAPE está en porcentaje, MAD en las unidades de los datos, y MSD castiga más los errores grandes.

## Cómo hacerlo en StatLab

1. Pon la serie en una columna, un valor por periodo en orden de tiempo. Una celda vacía se deja fuera y conserva su periodo; los modelos exponencial y de curva S necesitan todos los valores mayores que 0.
2. Elige **Estadísticas › Series de tiempo › Análisis de tendencia…**, la columna y el **tipo de modelo**: lineal, cuadrático, crecimiento exponencial o curva S.
3. Da el **número de pronósticos** y, si quieres probar el modelo con datos que no ha visto, un **origen del pronóstico**: la última fila que se ajusta, para que las filas después muestren cómo habrían salido sus pronósticos.
4. StatLab da la ecuación, MAPE, MAD y MSD, los pronósticos, el ajuste y el error de cada periodo (los datos sin tendencia) y una gráfica de los datos, los ajustes y los pronósticos.

El análisis de tendencia de StatLab no tiene parte estacional: para una serie con estaciones usa la [descomposición](learn:decomposition), que ajusta la tendencia a los datos sin las estaciones. Tampoco da intervalos alrededor de sus pronósticos.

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
| Exponencial | 412.684 × 1.02619ᵗ | 3.29 | 17.64 | 655.5 |
| Curva S | 10³ / (−0.159846 + 2.57431 × 0.97665ᵗ) | 3.27 | 17.52 | 655.0 |

```chart
{"type": "lines", "title": "Pedidos mensuales con tendencias lineal y exponencial", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24"], "series": [{"name": "Pedidos", "y": [475, 385, 461, 451, 465, 482, 455, 507, 505, 611, 556, 557, 573, 579, 585, 615, 650, 650, 693, 684, 706, 757, 753, 749]}, {"name": "Tendencia lineal", "y": [408.5, 423.3, 438.2, 453.0, 467.9, 482.8, 497.6, 512.5, 527.3, 542.2, 557.0, 571.9, 586.8, 601.6, 616.5, 631.3, 646.2, 661.1, 675.9, 690.8, 705.6, 720.5, 735.3, 750.2]}, {"name": "Tendencia exponencial", "y": [423.5, 434.6, 446.0, 457.7, 469.6, 481.9, 494.6, 507.5, 520.8, 534.5, 548.5, 562.8, 577.6, 592.7, 608.2, 624.1, 640.5, 657.3, 674.5, 692.2, 710.3, 728.9, 748.0, 767.6]}], "xLabel": "Mes", "yLabel": "Pedidos"}
```

El ajuste lineal deja un patrón: sus residuos son casi todos negativos del mes 11 al 18 y casi todos positivos en los últimos seis meses, lo que indica que el crecimiento se acelera. Los modelos cuadrático, exponencial y de curva S captan esa curva y ajustan casi igual de bien (MSD 651, 655 y 655). El modelo exponencial se lee como un crecimiento de cerca de 2.6% al mes. El b₀ de la curva S salió menor que 0: estos dos años no muestran techo, así que se curva hacia arriba como los otros dos en lugar de nivelarse.

Pronósticos para los siguientes seis meses:

| Mes | 25 | 26 | 27 | 28 | 29 | 30 |
| --- | --- | --- | --- | --- | --- | --- |
| Lineal | 765.1 | 779.9 | 794.8 | 809.6 | 824.5 | 839.4 |
| Cuadrático | 789.2 | 809.9 | 831.0 | 852.6 | 874.5 | 897.0 |
| Exponencial | 787.7 | 808.3 | 829.5 | 851.2 | 873.5 | 896.4 |
| Curva S | 789.8 | 811.1 | 833.1 | 855.7 | 879.0 | 903.1 |

Los modelos cuadrático y exponencial coinciden con diferencia de una unidad en el mes 30, y ambos quedan unos 57 pedidos arriba de la recta; la curva S, sin techo, va un poco más arriba todavía. El distribuidor planea el personal del almacén con el pronóstico exponencial, porque un crecimiento porcentual constante es más fácil de defender que una cuadrática, y comparará cada mes el pronóstico con los pedidos reales.

## Cómo interpretar los resultados

### En palabras sencillas

Los pedidos crecen cada vez más rápido: la línea recta se queda abajo en los meses de en medio y arriba en los últimos, así que una curva se ajusta mejor. Los modelos curvos se ajustan casi igual de bien; uno se lee como un crecimiento constante de cerca de 2.6% al mes, y la curva pensada para nivelarse no encuentra techo en estos dos años. Dos de ellos pronostican unos 896 pedidos para el mes 30, unos 57 arriba de la línea recta. Las pequeñas diferencias en sus calificaciones de precisión son ruido; la distancia de 57 pedidos entre modelos razonables es parte de la incertidumbre del pronóstico. Planea con el pronóstico curvo y compáralo cada mes con los pedidos reales.

### Los detalles

- **Compara las medidas de exactitud entre modelos,** pero no persigas diferencias pequeñas. Una brecha como 651 contra 655 es ruido.
- **Revisa los residuos en el tiempo.** Una racha de residuos del mismo signo indica que la forma del modelo está mal, como con el ajuste lineal aquí.
- **Lee los coeficientes en términos del negocio.** La pendiente lineal es la cantidad que se suma por periodo (14.9 pedidos al mes); el b₁ exponencial es el factor de crecimiento (1.02619, 2.6% al mes).
- **Revisa el b₀ de la curva S.** Menor que 0, como aquí (−0.159846), los datos no muestran techo y la curva S es solo otra curva que sube; StatLab lo dice y no da asíntota. Por encima de 1, b₂ hace que la curva baje, y 10ᵃ/b₀ es entonces el nivel del que parte, que StatLab rotula así.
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

Los modelos lineal, cuadrático y exponencial no tienen techo. La curva S sube y luego se estabiliza hacia un límite, 10ᵃ/b₀, lo que sirve para adopción o saturación, como la proporción de máquinas que ya usan una herramienta nueva; necesita datos que ya empezaron a doblarse hacia el límite, o su b₀ sale en 0 o por debajo y no muestra techo. A corto plazo, una cuadrática con b₂ negativo también puede describir un crecimiento que se frena, pero tarde o temprano empezará a bajar.

### ¿Por qué los coeficientes exponenciales de StatLab difieren de un ajuste de recta sobre logaritmos?

StatLab hace mínimos los errores al cuadrado en las unidades de los propios datos, así que MSD es tan pequeño como ese modelo permite y cada periodo cuenta según su tamaño. Una recta sobre ln(yₜ) hace mínimos los errores al cuadrado de los logaritmos, lo que pesa más los valores pequeños. Los dos ajustes se parecen cuando la dispersión es pequeña, como aquí (412.684 × 1.02619ᵗ contra 411.947 × 1.026245ᵗ).

### ¿Cuántos periodos necesito?

Al menos una docena para una recta, y más para una curva. Con menos puntos, una curva ajusta ruido y sus pronósticos oscilan mucho.
