---
title: Método de Winters: pronóstico de datos estacionales con tendencia
description: Cómo el método de Winters (Holt-Winters) suaviza nivel, tendencia y factores estacionales para pronosticar series estacionales, con un ejemplo trimestral.
slug: metodo-de-winters
category: time-series
tools: stat.time-series.winters
related: decomposition, double-exponential-smoothing, forecast-with-best-arima, time-series-plot
updated: 2026-12-02
---

El **método de Winters**, también llamado suavización exponencial de Holt-Winters, pronostica series que tienen tendencia y un patrón estacional. Extiende la [suavización exponencial doble](learn:double-exponential-smoothing) con una tercera cantidad suavizada: un factor estacional para cada estación del ciclo. Cada periodo actualiza el nivel, la tendencia y el factor de la estación actual, así que el pronóstico sigue los cambios en el crecimiento y en la forma de la temporada.

## En palabras sencillas

Algunos números crecen con los años y además siguen el mismo patrón cada año, como la venta de helados o de aires acondicionados: alta en verano, baja en invierno, un poco más alta cada año. El método de Winters pronostica una serie así llevando tres estimaciones que se actualizan con cada periodo nuevo: el tamaño actual del negocio, qué tan rápido crece, y cuánto suele quedar cada temporada arriba o abajo de ese tamaño. Cada actualización se apoya más en los periodos recientes y menos en los viejos, como confías más en el clima del mes pasado que en el de hace diez años cuando haces la maleta para un viaje.

## Cuándo usarlo

- Una [gráfica de series de tiempo](learn:time-series-plot) muestra un patrón estacional que se repite y una tendencia.
- La tendencia o el patrón estacional pueden cambiar lentamente con los años, así que los índices fijos de una [descomposición](learn:decomposition) se volverían obsoletos.
- Necesitas pronósticos para el siguiente ciclo (los próximos cuatro trimestres o doce meses) que se actualicen con cada periodo nuevo.
- Tienes al menos dos o tres ciclos completos de datos.

## Cómo funciona

Primero elige la forma. En la forma **multiplicativa** los factores estacionales son razones (1.30 significa 30% arriba del nivel), adecuadas cuando las oscilaciones crecen con el nivel. En la forma **aditiva** son cantidades que se suman al nivel, adecuadas cuando las oscilaciones mantienen su tamaño.

Para la forma multiplicativa con longitud de estación p y pesos α (nivel), γ (tendencia) y δ (estación), cada periodo t actualiza:

```formula
Lₜ = α·(yₜ / Sₜ₋ₚ) + (1 − α)·(Lₜ₋₁ + Tₜ₋₁)
Tₜ = γ·(Lₜ − Lₜ₋₁) + (1 − γ)·Tₜ₋₁
Sₜ = δ·(yₜ / Lₜ) + (1 − δ)·Sₜ₋ₚ
F(t+h) = (Lₜ + h·Tₜ) · Sₜ₊ₕ₋ₚ        para h = 1, …, p
```

La actualización del nivel desestacionaliza la nueva observación con el factor del año anterior para esa estación. La de la tendencia es la misma que en el método de Holt. La del factor estacional mezcla la razón de este periodo respecto al nivel con el factor del año anterior.

**Valores iniciales.** Este artículo usa un arranque sencillo con el primer año: el nivel es la media del año 1, la tendencia es el cambio de la media del año 1 a la del año 2 dividido entre 4, y los factores estacionales son los valores del año 1 divididos entre su media. La actualización empieza con el primer trimestre del año 2. Otros arranques, como una descomposición de los primeros años, también son comunes y cambian los primeros pronósticos.

**Pesos.** Usar 0.2 para los tres es un punto de partida común; también puedes buscar los pesos que minimizan los errores cuadrados a un paso.

## Ejemplo

Un fabricante de compresores para aire acondicionado envía la mayoría de sus unidades en primavera y verano. Envíos trimestrales durante cinco años:

| Año | T1 | T2 | T3 | T4 |
| --- | --- | --- | --- | --- |
| 1 | 438 | 592 | 687 | 351 |
| 2 | 506 | 684 | 751 | 428 |
| 3 | 522 | 699 | 850 | 446 |
| 4 | 551 | 747 | 898 | 483 |
| 5 | 610 | 806 | 951 | 502 |

Las oscilaciones crecen con el nivel, así que conviene la forma multiplicativa. Valores iniciales: L = 517.0 (la media del año 1), T = (592.25 − 517.0) / 4 = 18.81 por trimestre, y factores estacionales 0.8472, 1.1451, 1.3288 y 0.6789.

Con α = γ = δ = 0.2, la primera actualización (año 2, T1):

- Pronóstico: (517.0 + 18.81) × 0.8472 = 453.9. Real: 506.
- Nivel: 0.2 × (506 / 0.8472) + 0.8 × 535.81 = 548.10.
- Tendencia: 0.2 × (548.10 − 517.0) + 0.8 × 18.81 = 21.27.
- Factor del T1: 0.2 × (506 / 548.10) + 0.8 × 0.8472 = 0.8624.

```chart
{"type": "lines", "title": "Envíos trimestrales de compresores y pronósticos de Winters a un paso", "x": ["A2 T1", "A2 T2", "A2 T3", "A2 T4", "A3 T1", "A3 T2", "A3 T3", "A3 T4", "A4 T1", "A4 T2", "A4 T3", "A4 T4", "A5 T1", "A5 T2", "A5 T3", "A5 T4"], "series": [{"name": "Envíos", "y": [506, 684, 751, 428, 522, 699, 850, 446, 551, 747, 898, 483, 610, 806, 951, 502]}, {"name": "Pronóstico, α = γ = δ = 0.2", "y": [453.9, 652.0, 793.8, 415.5, 549.8, 752.0, 870.9, 461.2, 589.2, 793.2, 919.8, 482.3, 612.9, 832.3, 972.4, 510.4]}], "xLabel": "Trimestre", "yLabel": "Compresores enviados"}
```

De los años 2 a 5, los pronósticos a un paso tienen MAPE de 4.11%, MAD de 26.4 y MSD de 953.8. Al final del año 5 el nivel es 749.60, la tendencia 10.94 por trimestre y los factores estacionales 0.8457, 1.1243, 1.3025 y 0.6769. La tendencia bajó desde el 18.81 inicial porque el crecimiento se frenó después del año 2: las medias anuales fueron 517.0, 592.25, 629.25, 669.75 y 717.25.

Pronósticos para el año 6:

| Trimestre | T1 | T2 | T3 | T4 |
| --- | --- | --- | --- | --- |
| α = γ = δ = 0.2 | 643.2 | 867.4 | 1019.1 | 537.0 |
| α = 0.5, γ = 0.1, δ = 0.3 | 638.5 | 864.0 | 1021.3 | 540.0 |

Para el T1: (749.60 + 10.94) × 0.8457 = 643.2. La segunda fila usa los pesos que minimizan los errores cuadrados en una cuadrícula con pasos de 0.05 (MSD de 763.9). Los dos juegos de pronósticos difieren en 5 unidades como máximo, así que el plan no depende de los pesos exactos. La planta programa unos 1,020 compresores para el tercer trimestre.

## Cómo interpretar los resultados

### En palabras sencillas

Los envíos van ahora en unos 750 compresores por trimestre, creciendo unos 11 por trimestre, y el tercer trimestre queda cerca de 30% arriba de ese nivel mientras el cuarto queda cerca de un tercio abajo. Un paso adelante, los pronósticos fallaron en promedio por cerca de 4%. Para el año 6 el método pronostica unos 643, 867, 1,019 y 537 compresores, y un segundo juego de pesos da números a no más de 5 de estos, así que el plan no depende de esa elección. El crecimiento se ha frenado desde el año 2, y el método lo siguió. Planea unas 1,020 unidades para el tercer trimestre, y actualiza el pronóstico cada trimestre conforme lleguen los envíos reales, porque los pronósticos más lejanos llevan más error.

### Los detalles

- **Los factores estacionales** se leen como los índices de una descomposición: 1.3025 significa que el T3 va cerca de 30% arriba del nivel.
- **El nivel y la tendencia** dan el tamaño desestacionalizado del negocio y su crecimiento actual por periodo.
- **Los pesos** muestran qué se adapta rápido. Un δ grande indica que la forma estacional cambia de un año a otro; uno pequeño, que es estable.
- **Las medidas de exactitud** describen los errores a un paso. Los pronósticos a un ciclo completo tienen más error.

## Errores comunes

- **Muy poca historia.** Con menos de dos o tres ciclos, cada factor estacional se apoya en uno o dos valores.
- **Usar la forma aditiva cuando las oscilaciones crecen.** Los pronósticos se quedan cortos en los picos y se pasan en los valles conforme sube el nivel.
- **Sobreajustar los pesos.** Con 16 errores de pronóstico, una búsqueda en tres pesos puede ajustar ruido; revisa que los pesos elegidos den pronósticos sensatos.
- **Olvidar los valores iniciales.** Arranques distintos cambian los primeros ajustes y, en series cortas, los pesos que parecen mejores.

## Preguntas frecuentes

### ¿Multiplicativo o aditivo?

Observa cómo cambian las oscilaciones estacionales cuando sube el nivel. Aquí la diferencia entre el T3 y el T4 creció de 336 unidades en el año 1 a 449 en el año 5, así que conviene el multiplicativo. Si la diferencia se mantiene más o menos igual, usa el aditivo.

### ¿En qué se diferencia el método de Winters de la descomposición?

La descomposición estima una sola recta de tendencia y un juego fijo de índices estacionales con toda la historia. El método de Winters actualiza las tres partes cada periodo, así que los años recientes pesan más. Con un patrón estable dan pronósticos parecidos.

### ¿Qué tan lejos puedo pronosticar?

En términos mecánicos, tan lejos como quieras: la recta de tendencia continúa y los factores estacionales se repiten. En la práctica, uno o dos ciclos es razonable; más allá, domina el supuesto de que la tendencia sigue igual.

### ¿El método de Winters da intervalos de predicción?

Las ecuaciones de suavización solo dan pronósticos puntuales. Los intervalos requieren un modelo estadístico detrás, como una forma de espacio de estados de la suavización exponencial o un modelo [ARIMA](learn:arima) estacional. Comparar los pronósticos con los de un modelo ARIMA también es una revisión útil.
