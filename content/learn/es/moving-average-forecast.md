---
title: Pronóstico con promedio móvil: cómo elegir la longitud
description: Cómo un promedio móvil pronostica el siguiente periodo con las últimas observaciones, cómo elegir su longitud con MAPE, MAD y MSD, y dónde se queda atrás.
slug: pronostico-con-promedio-movil
category: time-series
tools: stat.time-series.moving-average
related: single-exponential-smoothing, trend-analysis, moving-average-chart, time-series-plot
updated: 2026-12-02
---

Un **pronóstico con promedio móvil** predice el siguiente periodo como el promedio de las últimas k observaciones. Cada observación nueva entra al promedio y la más antigua sale, así que el pronóstico sigue el nivel de la serie y suaviza las subidas y bajadas aleatorias. Sirve para series que oscilan alrededor de un nivel sin tendencia ni estacionalidad claras, como la demanda semanal de una refacción, y es fácil de explicar a quien planea con él.

## En palabras sencillas

Un pronóstico de promedio móvil predice la próxima semana como el promedio de las últimas semanas. Cada nueva semana entra al promedio y la más vieja sale, así que el pronóstico sigue el nivel de la serie mientras suaviza las subidas y bajadas al azar. Sirve para series que deambulan alrededor de un nivel sin una tendencia ni una temporada claras, como el uso semanal de una refacción, y es fácil de explicar a quien planea con él.

## Cuándo usarlo

- La serie no muestra una tendencia ni un patrón estacional fuertes en una [gráfica de series de tiempo](learn:time-series-plot).
- Necesitas un pronóstico a corto plazo (el siguiente periodo o unos pocos) para inventario, personal o materiales.
- Quieres un método que cualquiera pueda revisar con una calculadora.
- Quieres una referencia para comparar métodos más elaborados.

Si la serie tiene tendencia, el promedio móvil se quedará atrás; usa el [análisis de tendencia](learn:trend-analysis) o la suavización exponencial doble. Si quieres que las semanas recientes pesen más que las antiguas, usa la [suavización exponencial simple](learn:single-exponential-smoothing).

## Cómo funciona

Con un promedio móvil de longitud k, el pronóstico para el periodo t + 1 es la media de los periodos t − k + 1 a t:

```formula
F(t+1) = (yₜ + yₜ₋₁ + … + yₜ₋ₖ₊₁) / k
```

Cada una de las últimas k observaciones recibe un peso de 1/k, y las más antiguas no reciben ninguno. El pronóstico es el mismo valor plano para todos los periodos futuros, porque el método no tiene término de tendencia.

Los valores ajustados son los pronósticos a un paso, así que los primeros k periodos no tienen. La exactitud se mide con los errores eₜ = yₜ − F(t):

```formula
MAPE = (100/m) · Σ |eₜ / yₜ|    MAD = (1/m) · Σ |eₜ|    MSD = (1/m) · Σ eₜ²
```

donde m es el número de periodos con pronóstico. Una longitud corta reacciona rápido a los cambios reales, pero también persigue el ruido; una larga es suave pero lenta. Compara longitudes en el mismo conjunto de periodos, porque un promedio más largo tiene menos pronósticos.

Un promedio de los periodos anteriores no es lo mismo que uno centrado. Un promedio móvil centrado, como el de la [descomposición](learn:decomposition), coloca el promedio a la mitad de su ventana para mostrar la tendencia; no sirve para pronosticar, porque necesita valores futuros.

Los límites de predicción de 95% del pronóstico son F ± 1.96·√MSD: √MSD estima la desviación estándar de los errores a un paso, y 1.96 de ellas a cada lado contienen cerca del 95% de los errores normales. Tienen el mismo ancho para todos los periodos por venir, una guía aproximada que supone que la serie sigue comportándose como hasta ahora.

## Cómo hacerlo en StatLab

Pon las observaciones en una columna en orden de tiempo, una por periodo, sin huecos. Elige **Estadísticas › Series de tiempo › Promedio móvil**, escoge la columna y da la longitud. Marca **Centrar los promedios móviles** para mostrar cada promedio en medio de su ventana, como imagen del nivel; los ajustes y los pronósticos son los promedios de los periodos anteriores en cualquier caso. Da el número de pronósticos, y un periodo desde el cual pronosticar si quieres ver cómo le habría ido al método desde un punto anterior (déjalo vacío para el último periodo). StatLab muestra el promedio móvil, el ajuste y el residuo (el error) de cada periodo, MAPE, MAD y MSD sobre los periodos que pudo ajustar, los pronósticos con sus límites de predicción de 95% y una gráfica de los datos, los ajustes y los pronósticos. Con los kits de sellos de abajo y longitud 4 pronostica 131 kits para la semana 21, con límites de 118.9 a 143.1 kits.

## Ejemplo

Un almacén de mantenimiento registra el uso semanal de un kit de sellos hidráulicos durante 20 semanas:

| Semanas | Kits usados |
| --- | --- |
| 1–5 | 124, 130, 124, 104, 131 |
| 6–10 | 125, 114, 127, 124, 124 |
| 11–15 | 120, 127, 126, 133, 129 |
| 16–20 | 142, 135, 131, 126, 132 |

Con k = 4, el pronóstico de la semana 5 es (124 + 130 + 124 + 104) / 4 = 120.5. En la semana 5 se usaron 131, un error de +10.5. Continuando:

```chart
{"type": "lines", "title": "Uso semanal de kits de sellos y pronóstico con promedio móvil de 4 semanas", "x": ["5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "series": [{"name": "Kits usados", "y": [131, 125, 114, 127, 124, 124, 120, 127, 126, 133, 129, 142, 135, 131, 126, 132]}, {"name": "Pronóstico, k = 4", "y": [120.5, 122.25, 121.0, 118.5, 124.25, 122.5, 122.25, 123.75, 123.75, 124.25, 126.5, 128.75, 132.5, 134.75, 134.25, 133.5]}], "xLabel": "Semana", "yLabel": "Kits"}
```

De la semana 5 a la 20, el pronóstico de 4 semanas tiene MAPE de 3.81%, MAD de 4.92 kits y MSD de 38.19. El pronóstico de la semana 21, y de todas las siguientes hasta que lleguen datos nuevos, es la media de las semanas 17 a 20: (135 + 131 + 126 + 132) / 4 = 131.0 kits.

La gráfica muestra la principal debilidad. El uso promedió 122.8 kits por semana en las semanas 1 a 12 y 131.8 en las semanas 13 a 20, después de que una segunda línea de producción empezó a usar el mismo kit. El pronóstico quedó por debajo del uso real en las semanas 13 a 16 y tardó unas cuatro semanas, una ventana completa, en alcanzarlo. Los límites de predicción de 95%, 131 ± 1.96·√38.19, van de 118.9 a 143.1 kits.

Para elegir la longitud, el almacén compara varias en las mismas semanas (7 a 20):

| Longitud k | MAPE | MAD | MSD |
| --- | --- | --- | --- |
| 2 | 4.20 | 5.32 | 42.52 |
| 3 | 3.52 | 4.52 | 33.17 |
| 4 | 3.62 | 4.68 | 35.23 |
| 6 | 4.12 | 5.30 | 41.45 |

StatLab da las medidas de cada longitud sobre todos los periodos que esa longitud puede ajustar, las semanas 5 a 20 para la longitud 4 (3.81, 4.92 y 38.19 arriba); la tabla toma los residuos de las semanas 7 a 20 de la tabla de StatLab para cada longitud, así que todas se juzgan en las mismas semanas.

Las longitudes 3 y 4 funcionan casi igual. La longitud 2 persigue el ruido, como la baja de la semana 7, y la longitud 6 tarda en seguir el escalón. El almacén conserva k = 4 porque suaviza un poco más con casi la misma exactitud, y fija el punto de reorden con el pronóstico de 131 kits más un inventario de seguridad.

## Cómo interpretar los resultados

### En palabras sencillas

Promediando las últimas cuatro semanas, el pronóstico para la próxima semana, y para todas las siguientes hasta que lleguen datos nuevos, es de 131 juegos. En las semanas pasadas los pronósticos fallaron en promedio por unos 5 juegos, menos del 4%. La gráfica muestra la debilidad del método: cuando una segunda línea empezó a usar el juego en la semana 13, el uso subió unos 9 juegos por semana, y el pronóstico tardó unas cuatro semanas, una ventana completa, en alcanzarlo. Promediar tres semanas funcionó casi igual, dos semanas persiguieron el ruido y seis se rezagaron. Fija el punto de reorden en 131 juegos más el inventario de seguridad, y vigila una racha de fallas de un mismo lado, la señal de que el nivel se movió.

### Los detalles

- **El pronóstico** es una línea plana en el último promedio móvil. Dice "más o menos esto por periodo", no "sube" ni "baja".
- **Las medidas de exactitud** describen los errores a un paso en los datos pasados. El MAD, en las unidades de los datos, suele ser el más fácil de usar para el inventario de seguridad.
- **Una racha de errores del mismo signo** indica que el nivel cambió o que la serie tiene tendencia; el pronóstico se está quedando atrás.

## Errores comunes

- **Usarlo con datos con tendencia.** Cada pronóstico va atrás de la tendencia unos (k + 1)/2 periodos, así que siempre llega tarde.
- **Comparar longitudes en periodos distintos.** Los promedios más largos omiten más periodos iniciales; compáralos en una ventana común.
- **Elegir la longitud con el MSD más bajo por muy poco.** Las diferencias pequeñas son ruido; prefiere la longitud que coincida con la rapidez de los cambios reales.
- **Confundirlo con la gráfica de control de promedio móvil.** Una [gráfica de promedio móvil](learn:moving-average-chart) agrega límites de control para detectar cambios; este método solo pronostica.

## Preguntas frecuentes

### ¿Qué longitud debe tener el promedio móvil?

Lo bastante larga para suavizar el ruido y lo bastante corta para seguir los cambios reales. Prueba varias longitudes en los mismos periodos y elige una con error bajo que además tenga sentido para el proceso, como 4 semanas para un ritmo mensual.

### ¿Por qué el pronóstico es igual para todos los periodos futuros?

El método solo estima el nivel actual. Sin tendencia ni estacionalidad, la mejor estimación para la semana 22 es la misma que para la semana 21.

### ¿Cómo se compara con la suavización exponencial simple?

Ambos pronostican un nivel plano. La suavización exponencial pondera todos los datos pasados con pesos que disminuyen con la antigüedad, así que reacciona de forma suave y nunca suelta una observación de golpe. En la práctica, su exactitud suele ser parecida.

### ¿Puedo usar un promedio móvil ponderado?

Sí. Dar más peso a los periodos recientes hace que el pronóstico reaccione más rápido. La suavización exponencial es la versión más común de esa idea.
