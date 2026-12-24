---
title: Suavización exponencial doble: el método de Holt para tendencias
description: Cómo la suavización exponencial doble sigue un nivel y una tendencia para pronosticar una serie que crece o baja, y cómo funcionan sus dos pesos.
slug: suavizacion-exponencial-doble
category: time-series
tools: stat.time-series.double-exponential
related: single-exponential-smoothing, winters-method, trend-analysis, arima
updated: 2026-12-02
---

La **suavización exponencial doble**, también llamada método de Holt, pronostica una serie con tendencia. Mantiene dos cantidades suavizadas, el nivel actual y la pendiente actual, y actualiza ambas cada periodo. Los pronósticos continúan la última pendiente en línea recta. A diferencia de una recta de tendencia ajustada, la pendiente puede cambiar con el tiempo, así que el pronóstico se adapta cuando el crecimiento se acelera o se frena.

## En palabras sencillas

El suavizamiento exponencial doble pronostica una serie que sigue creciendo o bajando. Sigue dos cosas conforme llega cada nuevo periodo: dónde está la serie ahora y qué tan rápido está subiendo. Los periodos recientes pesan más que los viejos, así que si el crecimiento se acelera o se frena, el pronóstico lo sigue. El pronóstico continúa la subida más reciente en línea recta, como prolongar el último tramo de una carretera.

## Cuándo usarla

- La serie crece o baja, sin patrón estacional.
- El ritmo de crecimiento puede cambiar con el tiempo, así que una sola recta para toda la historia es demasiado rígida.
- Necesitas pronósticos a corto y mediano plazo que se actualicen al llegar los datos de cada mes.
- La [suavización exponencial simple](learn:single-exponential-smoothing) deja una racha de errores del mismo signo porque no puede seguir la tendencia.

Si la serie además tiene estaciones, usa el [método de Winters](learn:winters-method). Si la tendencia es constante y quieres una sola ecuación para toda la historia, usa el [análisis de tendencia](learn:trend-analysis).

## Cómo funciona

Con un peso de nivel α y un peso de tendencia γ (algunos textos lo llaman β), ambos entre 0 y 1, cada periodo actualiza el nivel Lₜ y la tendencia Tₜ:

```formula
Lₜ = α·yₜ + (1 − α)·(Lₜ₋₁ + Tₜ₋₁)
Tₜ = γ·(Lₜ − Lₜ₋₁) + (1 − γ)·Tₜ₋₁
F(t+h) = Lₜ + h·Tₜ
```

El nivel mezcla la nueva observación con lo que el nivel y la tendencia anteriores decían que valdría. La tendencia mezcla el último cambio de nivel con la tendencia anterior. El pronóstico a h periodos extiende el nivel actual h pasos con la tendencia actual.

- **α** controla qué tan rápido reacciona el nivel; **γ** controla qué tan rápido reacciona la pendiente. Un γ pequeño mantiene estable la pendiente; uno grande la hace oscilar con cada bache.
- **Valores iniciales.** L₀ y T₀ son el intercepto en el periodo 0 y la pendiente de una recta de mínimos cuadrados. Con los pesos que tú das, StatLab ajusta la recta con todos los datos, como lo hace el software de calidad habitual. Cuando elige los pesos ajusta la recta por los primeros seis periodos: un arranque con todos los datos ya sabe dónde termina la serie, así que la búsqueda preferiría pesos cercanos a 0, una recta fija, en lugar de un pronóstico que se adapta.
- **Elección de los pesos.** StatLab elige el par entre 0 y 1 que minimiza la suma de los errores cuadrados a un paso, resuelto de forma exacta en lugar de en una cuadrícula. El software de calidad habitual los estima con un modelo ARIMA(0,2,2); los dos pueden diferir, y StatLab dice cuál usó.

El pronóstico a h periodos tiene límites de predicción de 95% de F ± 1.96·dₕ·MAD, donde dₕ = 1.25·cₕ/c₁ y cₕ² = 1 + β/(1 + δ)³·[(1 + 4δ + 5δ²) + 2β(1 + 3δ)h + 2β²h²], con β el mayor de α y γ y δ = 1 − β. Se ensanchan con h, porque un error en la pendiente crece con cada paso.

## Cómo hacerlo en StatLab

Pon las observaciones en una columna en orden de tiempo, una por periodo, sin huecos. Elige **Estadísticas › Series de tiempo › Suavización exponencial doble** y escoge la columna. Deja **Ponderaciones** en **Óptimas** para que StatLab elija α y γ, o elige **Dadas** y escribe ambos. Da el número de pronósticos, y un periodo desde el cual pronosticar si quieres ver cómo le habría ido al método desde un punto anterior (déjalo vacío para el último periodo). StatLab muestra α y γ, el nivel y la tendencia iniciales, MAPE, MAD y MSD, el nivel, la tendencia, el ajuste y el residuo (el error) de cada periodo, los pronósticos con sus límites de predicción de 95% y una gráfica de los datos, los ajustes y los pronósticos. Con las conexiones de abajo elige α = 0.406 y γ = 0.144 y pronostica 403.9 pedidos para el mes 25, con límites de 386.4 a 421.4.

## Ejemplo

Un distribuidor registra los pedidos mensuales de una conexión hidráulica durante dos años:

| Meses | Pedidos |
| --- | --- |
| 1–6 | 298, 312, 323, 302, 308, 315 |
| 7–12 | 332, 333, 343, 344, 346, 350 |
| 13–18 | 351, 361, 353, 361, 370, 383 |
| 19–24 | 371, 372, 380, 394, 391, 405 |

La recta por los primeros seis meses da L₀ = 304.47 y T₀ = 1.486. Los mejores pesos son α = 0.406 y γ = 0.144 (suma de errores cuadrados 1790.5). El primer paso:

- Pronóstico del mes 1: 304.47 + 1.486 = 305.95. Real: 298.
- L₁ = 0.406 × 298 + 0.594 × 305.95 = 302.73.
- T₁ = 0.144 × (302.73 − 304.47) + 0.856 × 1.486 = 1.02.
- Pronóstico del mes 2: 302.73 + 1.02 = 303.75.

```chart
{"type": "lines", "title": "Pedidos mensuales de conexiones y pronósticos de Holt a un paso", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24"], "series": [{"name": "Pedidos", "y": [298, 312, 323, 302, 308, 315, 332, 333, 343, 344, 346, 350, 351, 361, 353, 361, 370, 383, 371, 372, 380, 394, 391, 405]}, {"name": "Pronóstico, α = 0.406, γ = 0.144", "y": [306.0, 303.7, 308.6, 316.8, 312.3, 311.8, 314.5, 324.0, 330.6, 339.3, 345.2, 349.5, 353.8, 356.5, 362.5, 362.2, 365.2, 371.0, 380.3, 380.5, 380.5, 383.7, 391.9, 395.5]}], "xLabel": "Mes", "yLabel": "Pedidos"}
```

La pendiente empieza baja, porque los primeros seis meses resultan ruidosos, y sube a unos 4 pedidos por mes hacia el mes 10, conforme los datos muestran un crecimiento constante. En el mes 24 el nivel es 399.36 y la tendencia es 4.52 pedidos por mes. Exactitud y pronósticos:

| Pesos | MAPE | MAD | MSD | Meses 25–30 |
| --- | --- | --- | --- | --- |
| α = 0.406, γ = 0.144 (óptimos) | 2.08 | 7.14 | 74.61 | 403.9, 408.4, 412.9, 417.5, 422.0, 426.5 |
| α = 0.30, γ = 0.10 (dados) | 1.90 | 6.50 | 60.27 | 402.8, 407.1, 411.4, 415.6, 419.9, 424.2 |

Para el mes 25: 399.36 + 4.52 = 403.9, con límites de predicción de 95% de 386.4 a 421.4; para el mes 30 se ensanchan a 400.0 a 453.0. Los pesos dados parten de la recta con los 24 meses (L₀ = 297.78, T₀ = 4.171), que ya sabe dónde termina la serie, así que sus errores menores no son una comparación justa con el par óptimo; compara los pesos dados entre sí. Los pronósticos de los dos pares difieren en menos de 3 pedidos a seis meses, así que el pronóstico no es sensible a los pesos exactos. El distribuidor planea sus compras de la conexión en unos 404 a 427 por mes para el siguiente semestre.

## Cómo interpretar los resultados

### En palabras sencillas

Al final de los dos años los pedidos están en unos 399 al mes y crecen unos 4.5 pedidos por mes. Continuar esa subida da pronósticos de unos 404 pedidos el próximo mes, hasta unos 427 en seis meses. Los pronósticos a un paso sobre los datos pasados fallaron en promedio cerca del 2%. Probar otros pesos movió los pronósticos a seis meses menos de 3 pedidos, así que el resultado no depende de un ajuste fino. Planea las compras en unos 404 a 427 al mes, y espera que los pronósticos más lejanos fallen más.

### Los detalles

- **El nivel final** es el valor actual suavizado de la serie; **la tendencia final** es el crecimiento actual por periodo (4.5 pedidos por mes aquí).
- **El pronóstico** es una recta que parte del nivel final con la pendiente final. No se curva.
- **Los pesos** dicen qué tan rápido se adapta cada parte. Un γ cercano a 0 significa que la pendiente casi no cambia; el método se comporta entonces como una recta de tendencia que sigue al nivel.
- **MAPE, MAD y MSD** describen los errores a un paso en los datos pasados. Los errores a varios meses serán mayores y crecen con h.

## Errores comunes

- **Extrapolar una tendencia demasiado lejos.** Un pronóstico en línea recta a doce o más periodos supone que el crecimiento sigue igual; entre más lejos, más riesgo.
- **Usarla con datos estacionales.** La oscilación estacional se leería como cambios de tendencia; usa el método de Winters.
- **Un γ grande con datos ruidosos.** La pendiente persigue el ruido y los pronósticos a largo plazo cambian de un periodo a otro.
- **Ignorar los valores iniciales.** En series cortas, una mala pendiente inicial puede distorsionar el primer año de pronósticos, como hace aquí el T₀ bajo en los primeros meses.

## Preguntas frecuentes

### ¿Qué diferencia hay entre la suavización exponencial doble y el análisis de tendencia?

El análisis de tendencia ajusta una sola recta a todos los datos, con el mismo peso para cada periodo. La suavización exponencial doble deja cambiar el nivel y la pendiente, y da más peso a los datos recientes. Aquí una recta con los 24 meses tiene pendiente de 4.17 pedidos por mes, mientras que la tendencia suavizada actual es 4.52.

### ¿Debo amortiguar la tendencia?

Una tendencia amortiguada reduce poco a poco la pendiente en los pronósticos a largo plazo, así que el pronóstico se estabiliza. Suele dar pronósticos más prudentes a muchos periodos, a cambio de un parámetro más.

### ¿Qué relación tiene con ARIMA?

El método de Holt da los mismos pronósticos que un modelo [ARIMA](learn:arima)(0,2,2) con coeficientes equivalentes. Ajustar ese modelo ARIMA da intervalos de predicción; el software de calidad habitual elige los pesos de esa manera, mientras que StatLab minimiza directamente los errores cuadrados a un paso.

### ¿Por qué se llama "doble"?

Una versión anterior, el método de Brown, aplica dos veces la suavización exponencial simple con un solo peso. La versión de Holt usa dos pesos, uno para el nivel y otro para la tendencia, y ambos nombres se usan para el método.
