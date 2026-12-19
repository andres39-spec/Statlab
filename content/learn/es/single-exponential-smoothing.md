---
title: Suavización exponencial simple: pronóstico de nivel y alfa
description: Cómo la suavización exponencial simple pronostica una serie sin tendencia ni estacionalidad, qué hace el peso alfa y cómo elegirlo con las medidas de exactitud.
slug: suavizacion-exponencial-simple
category: time-series
tools: stat.time-series.single-exponential
related: moving-average-forecast, double-exponential-smoothing, ewma-chart, arima
updated: 2026-12-02
---

La **suavización exponencial simple** pronostica el siguiente periodo a partir de un nivel suavizado que se actualiza cada periodo: el nivel nuevo es una mezcla ponderada de la última observación y el nivel anterior. Los datos recientes pesan más, y los antiguos se desvanecen poco a poco en lugar de salir de golpe. Sirve para series que oscilan alrededor de un nivel que cambia lentamente, sin tendencia constante ni estacionalidad, como el consumo semanal de herramientas, tornillería o consumibles.

## En palabras sencillas

Para pronosticar la próxima semana a partir de una serie que se mueve despacio, este método lleva un nivel actualizado y lo empuja hacia cada valor nuevo en una proporción fija. Las semanas recientes cuentan más y las viejas se desvanecen poco a poco, como una reputación que refleja más el comportamiento reciente que la historia vieja. Sirve para series sin una subida constante ni un patrón de temporada, como el uso semanal de herramientas o insumos.

## Cuándo usarla

- La serie no tiene una tendencia constante ni un patrón estacional, pero su nivel se mueve con el tiempo.
- Necesitas un pronóstico a corto plazo que se adapte al llegar datos nuevos, con muy pocos cálculos.
- Quieres algo más suave que un [pronóstico con promedio móvil](learn:moving-average-forecast) que aun así pese más los periodos recientes.
- Pronosticas muchos artículos a la vez (uno por número de parte) y necesitas un método que funcione sin ajustar cada uno a mano.

Si la serie tiene tendencia, usa la [suavización exponencial doble](learn:double-exponential-smoothing); si tiene estaciones, usa el método de Winters.

## Cómo funciona

Con un peso de suavización α entre 0 y 1, el nivel Lₜ se actualiza cada periodo, y el pronóstico del siguiente periodo es el nivel actual:

```formula
Lₜ = α·yₜ + (1 − α)·Lₜ₋₁
F(t+1) = Lₜ
```

Al desarrollar la actualización se ve de dónde sale el nombre: la observación de hace k periodos recibe un peso α(1 − α)ᵏ, que se reduce geométricamente. Con α = 0.38, la última semana pesa 0.38, la anterior 0.236, luego 0.146, 0.091 y así sucesivamente.

- **α pequeño** (0.1 a 0.2): un pronóstico suave que reacciona lento; bueno para series ruidosas y estables.
- **α grande** (0.5 o más): un pronóstico que sigue de cerca los datos, incluido el ruido.

Dos decisiones afectan el resultado:

- **Nivel inicial.** Este artículo empieza con L₁ = y₁, la primera observación. Otras opciones comunes son la media de las primeras observaciones o un valor estimado hacia atrás desde los datos; cambian los primeros errores y un poco el mejor α.
- **Elección de α.** Puedes fijarlo por experiencia o elegir el valor que minimiza la suma de los errores cuadrados a un paso. Este artículo usa la segunda opción, buscando α en pasos de 0.01.

La exactitud se reporta como MAPE, MAD y MSD de los errores a un paso yₜ − F(t).

## Ejemplo

Una celda de maquinado registra los insertos de carburo usados por semana. Se espera que un cambio en los parámetros de corte alargue poco a poco la vida de la herramienta en los próximos meses:

| Semanas | Insertos usados |
| --- | --- |
| 1–5 | 218, 219, 213, 204, 204 |
| 6–10 | 208, 210, 194, 190, 213 |
| 11–15 | 200, 203, 210, 205, 198 |
| 16–20 | 200, 178, 204, 193, 188 |

El nivel empieza en L₁ = 218, así que el pronóstico de la semana 2 es 218. Con α = 0.38, el nivel de la semana 2 es 0.38 × 219 + 0.62 × 218 = 218.38, el pronóstico de la semana 3. El valor de α que minimiza los errores cuadrados de las semanas 2 a 20 es 0.38 (suma de cuadrados 1749.0):

| α | MAPE | MAD | MSD | Pronóstico de la semana 21 |
| --- | --- | --- | --- | --- |
| 0.38 (óptimo) | 3.75 | 7.37 | 92.05 | 192.6 |
| 0.20 | 4.10 | 8.01 | 103.85 | 196.0 |

```chart
{"type": "lines", "title": "Uso semanal de insertos y pronóstico con suavización exponencial simple", "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "series": [{"name": "Insertos usados", "y": [219, 213, 204, 204, 208, 210, 194, 190, 213, 200, 203, 210, 205, 198, 200, 178, 204, 193, 188]}, {"name": "Pronóstico, α = 0.38", "y": [218.0, 218.38, 216.34, 211.65, 208.74, 208.46, 209.05, 203.33, 198.26, 203.86, 202.4, 202.63, 205.43, 205.27, 202.5, 201.55, 192.6, 196.93, 195.44]}], "xLabel": "Semana", "yLabel": "Insertos"}
```

El nivel baja poco a poco, de un promedio de 207.3 insertos por semana en las semanas 1 a 10 a 197.9 en las semanas 11 a 20, y por eso el mejor α es más bien grande: un pronóstico lento (α = 0.2) se queda alto y termina en 196.0, mientras que α = 0.38 termina en 192.6. La celda pide insertos con un pronóstico de unos 193 por semana para las próximas semanas y revisará α después de otro trimestre de datos. El MAD de 7.4 insertos da la escala para el inventario de seguridad.

## Cómo interpretar los resultados

### En palabras sencillas

El uso de insertos ha venido bajando, de unos 207 por semana en las primeras diez semanas a unos 198 en las últimas diez, así que la mejor ponderación sigue los datos nuevos con bastante rapidez, moviendo el nivel cerca de 38% del camino hacia cada semana nueva. El pronóstico es de unos 193 insertos para la semana 21 y para cada semana después, hasta que datos nuevos muevan el nivel. Los pronósticos pasados fallaron por unos 7 insertos en promedio, una buena guía para el inventario de seguridad, aunque los pronósticos más lejanos fallarán por más. Revisa la ponderación después de otro trimestre de datos.

### Los detalles

- **El pronóstico** es plano: unos 193 insertos para la semana 21, la 22 y todas las siguientes, hasta que datos nuevos actualicen el nivel.
- **α** dice cuánto confía el método en la última observación. Un α óptimo cercano a 1 indica que la serie se comporta como una caminata aleatoria; cercano a 0, como ruido alrededor de una media fija.
- **MAPE, MAD y MSD** son medidas de ajuste sobre los pronósticos pasados a un paso. Los errores a varios periodos serán mayores.
- **Los residuos** (real menos pronóstico) deben verse aleatorios. Una racha larga de un solo signo sugiere una tendencia que el método no puede seguir.

## Errores comunes

- **Usarla con datos con tendencia.** El pronóstico siempre va atrás de una tendencia; usa la suavización exponencial doble.
- **Confiar en un α óptimo de una serie corta.** Con 20 puntos, la curva de error es plana cerca del mínimo: aquí α = 0.3 da un MSD de 93.6 y α = 0.45 da 92.9, contra 92.05 en el óptimo.
- **Ignorar el nivel inicial.** Con pocos datos y un α pequeño, un mal valor inicial distorsiona muchos de los primeros pronósticos.
- **Confundirla con una gráfica EWMA.** La [gráfica EWMA](learn:ewma-chart) usa la misma suavización pero agrega límites de control para detectar cambios pequeños; vigila un proceso en lugar de pronosticar demanda.

## Preguntas frecuentes

### ¿Qué valor de α debo usar?

Si tienes suficientes datos, deja que la optimización lo elija y revisa que la respuesta tenga sentido. Sin datos para ajustar, son comunes valores de 0.1 a 0.3 para series estables.

### ¿Qué relación tiene con ARIMA?

La suavización exponencial simple da los mismos pronósticos que un modelo [ARIMA](learn:arima)(0,1,1) cuyo coeficiente de promedio móvil es α − 1 (con el término escrito con signo más). Por eso un ajuste ARIMA puede estimar α con un error estándar y dar intervalos de predicción.

### ¿Por qué el pronóstico no continúa la bajada?

El método no tiene término de tendencia. Supone que el nivel actual es la mejor estimación para todos los periodos futuros. Si la bajada es constante y quieres proyectarla, agrega una tendencia con la suavización exponencial doble.

### ¿Cómo se compara con un promedio móvil?

Un promedio móvil pesa por igual los últimos k periodos e ignora los anteriores; la suavización exponencial pesa todos los periodos con pesos que se reducen geométricamente. Un α de alrededor de 2/(k + 1) da más o menos la misma antigüedad promedio de los datos que un promedio móvil de k periodos.
