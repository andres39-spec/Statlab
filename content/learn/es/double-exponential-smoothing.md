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
- **Valores iniciales.** Este artículo parte de una recta de mínimos cuadrados por los primeros seis periodos: L₀ es su intercepto en el periodo 0 y T₀ su pendiente. Otros arranques, como la primera diferencia o una recta con todos los datos, también son comunes.
- **Elección de los pesos.** Este artículo elige el par que minimiza la suma de los errores cuadrados a un paso, buscando ambos en pasos de 0.01.

## Ejemplo

Un distribuidor registra los pedidos mensuales de una conexión hidráulica durante dos años:

| Meses | Pedidos |
| --- | --- |
| 1–6 | 298, 312, 323, 302, 308, 315 |
| 7–12 | 332, 333, 343, 344, 346, 350 |
| 13–18 | 351, 361, 353, 361, 370, 383 |
| 19–24 | 371, 372, 380, 394, 391, 405 |

La recta por los primeros seis meses da L₀ = 304.47 y T₀ = 1.486. Los mejores pesos son α = 0.41 y γ = 0.14 (suma de errores cuadrados 1790.6). El primer paso:

- Pronóstico del mes 1: 304.47 + 1.486 = 305.95. Real: 298.
- L₁ = 0.41 × 298 + 0.59 × 305.95 = 302.69.
- T₁ = 0.14 × (302.69 − 304.47) + 0.86 × 1.486 = 1.03.
- Pronóstico del mes 2: 302.69 + 1.03 = 303.72.

```chart
{"type": "lines", "title": "Pedidos mensuales de conexiones y pronósticos de Holt a un paso", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24"], "series": [{"name": "Pedidos", "y": [298, 312, 323, 302, 308, 315, 332, 333, 343, 344, 346, 350, 351, 361, 353, 361, 370, 383, 371, 372, 380, 394, 391, 405]}, {"name": "Pronóstico, α = 0.41, γ = 0.14", "y": [306.0, 303.7, 308.6, 316.8, 312.2, 311.7, 314.5, 324.1, 330.7, 339.4, 345.2, 349.5, 353.7, 356.4, 362.4, 362.1, 365.1, 370.9, 380.3, 380.4, 380.4, 383.7, 391.9, 395.5]}], "xLabel": "Mes", "yLabel": "Pedidos"}
```

La pendiente empieza baja, porque los primeros seis meses resultan ruidosos, y sube a unos 4 pedidos por mes hacia el mes 10, conforme los datos muestran un crecimiento constante. En el mes 24 el nivel es 399.40 y la tendencia es 4.51 pedidos por mes. Exactitud y pronósticos:

| Pesos | MAPE | MAD | MSD | Meses 25–30 |
| --- | --- | --- | --- | --- |
| α = 0.41, γ = 0.14 | 2.08 | 7.14 | 74.61 | 403.9, 408.4, 412.9, 417.4, 421.9, 426.4 |
| α = 0.30, γ = 0.10 | 2.19 | 7.53 | 79.90 | 401.9, 406.1, 410.2, 414.3, 418.5, 422.6 |

Para el mes 25: 399.40 + 4.51 = 403.9. Los dos pares de pesos difieren en menos de 4 pedidos a seis meses, así que el pronóstico no es sensible a los pesos exactos. El distribuidor planea sus compras de la conexión en unos 404 a 426 por mes para el siguiente semestre.

## Cómo interpretar los resultados

### En palabras sencillas

Al final de los dos años los pedidos están en unos 399 al mes y crecen unos 4.5 pedidos por mes. Continuar esa subida da pronósticos de unos 404 pedidos el próximo mes, hasta unos 426 en seis meses. Los pronósticos a un paso sobre los datos pasados fallaron en promedio cerca del 2%. Probar otros pesos movió los pronósticos a seis meses menos de 4 pedidos, así que el resultado no depende de un ajuste fino. Planea las compras en unos 404 a 426 al mes, y espera que los pronósticos más lejanos fallen más.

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

El análisis de tendencia ajusta una sola recta a todos los datos, con el mismo peso para cada periodo. La suavización exponencial doble deja cambiar el nivel y la pendiente, y da más peso a los datos recientes. Aquí una recta con los 24 meses tiene pendiente de 4.17 pedidos por mes, mientras que la tendencia suavizada actual es 4.51.

### ¿Debo amortiguar la tendencia?

Una tendencia amortiguada reduce poco a poco la pendiente en los pronósticos a largo plazo, así que el pronóstico se estabiliza. Suele dar pronósticos más prudentes a muchos periodos, a cambio de un parámetro más.

### ¿Qué relación tiene con ARIMA?

El método de Holt da los mismos pronósticos que un modelo [ARIMA](learn:arima)(0,2,2) con coeficientes equivalentes. Ajustar ese modelo ARIMA da intervalos de predicción.

### ¿Por qué se llama "doble"?

Una versión anterior, el método de Brown, aplica dos veces la suavización exponencial simple con un solo peso. La versión de Holt usa dos pesos, uno para el nivel y otro para la tendencia, y ambos nombres se usan para el método.
