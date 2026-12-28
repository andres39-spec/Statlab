---
title: Pronóstico con el mejor ARIMA: elegir modelo con AIC, AICc o BIC
description: Cómo la selección automática de ARIMA compara modelos candidatos con AIC, AICc y BIC, cómo revisar el modelo elegido y cómo leer sus pronósticos e intervalos.
slug: pronostico-con-el-mejor-arima
category: time-series
tools: stat.time-series.best-arima
related: arima, augmented-dickey-fuller-test, winters-method, partial-autocorrelation
updated: 2026-12-27
---

El **pronóstico con el mejor ARIMA** ajusta un conjunto de modelos [ARIMA](learn:arima) candidatos a una serie, elige el que tiene el mejor criterio de información y pronostica con él. Sustituye la mayor parte del trabajo manual de leer la ACF y la PACF por una comparación sistemática, y conserva las mismas revisiones finales. Sirve cuando pronosticas muchas series o cuando la ACF y la PACF no apuntan con claridad a un solo modelo.

## En palabras sencillas

Hay muchas maneras de modelar una serie que deambula en el tiempo, y elegir una a mano requiere práctica. Esta herramienta prueba un conjunto de modelos candidatos con tus datos, califica cada uno por qué tan bien ajusta con una penalización por ser complicado, se queda con el mejor y pronostica con él. Es como probarse varias chamarras y quedarse con la que mejor queda sin bulto de más. Aun así revisas al ganador antes de confiar en él.

## Cuándo usarlo

- La ACF y la [PACF](learn:partial-autocorrelation) sugieren más de un modelo posible.
- Necesitas pronósticos con intervalos de predicción para muchas series y no puedes identificar cada una a mano.
- Quieres una forma documentada y repetible de elegir el modelo.
- Quieres comparar un pronóstico ARIMA con un método de suavización como el [método de Winters](learn:winters-method).

## Cómo funciona

**1. Elige la diferenciación.** Decide d primero, porque los criterios calculados sobre datos diferenciados de distinta forma no son comparables. Una prueba de raíz unitaria como la [prueba de Dickey-Fuller aumentada](learn:augmented-dickey-fuller-test), junto con una gráfica, guía la decisión.

**2. Ajusta los candidatos.** Ajusta cada ARIMA(p, d, q) en un rango, por ejemplo p y q de 0 a 2, por máxima verosimilitud, con y sin constante cuando tenga sentido. StatLab prueba todos los modelos hasta los límites que pongas a p y q, a los órdenes estacionales P y Q si hay estaciones, y a todos juntos, con constante en todos los modelos, en ninguno o de las dos formas.

**3. Compara con criterios de información.** Cada criterio premia una log-verosimilitud (LL) alta y penaliza el número de parámetros estimados k (coeficientes más la varianza del ruido), con n observaciones después de diferenciar:

```formula
AIC  = −2·LL + 2k
AICc = AIC + 2k(k + 1) / (n − k − 1)
BIC  = −2·LL + k·ln(n)
```

Menor es mejor. AICc corrige AIC para muestras pequeñas; BIC penaliza más los términos extra y tiende a elegir modelos más chicos. Diferencias menores a unos 2 son pequeñas: esos modelos tienen un respaldo parecido.

**4. Revisa el ganador.** Sus coeficientes deben ser claramente distintos de cero, sus residuos deben pasar la prueba de Ljung–Box y no debe tener términos AR y MA que se cancelen entre sí.

**5. Pronostica** con intervalos de predicción.

StatLab usa máxima verosimilitud gaussiana exacta y escribe los términos MA con signo menos, como Box y Jenkins (wₜ = … + eₜ − θ·eₜ₋₁).

## Ejemplo

Un taller de tratamiento térmico registra la temperatura promedio diaria de un tanque de temple con agua (°C) durante 60 días:

| Días | Temperatura (°C) |
| --- | --- |
| 1–12 | 30.8, 30.5, 30.5, 30.7, 30.7, 31.1, 31.2, 31.6, 32.5, 32.6, 32.7, 32.5 |
| 13–24 | 32.5, 31.9, 31.3, 31.0, 31.3, 32.0, 31.6, 31.1, 31.2, 30.2, 29.5, 29.2 |
| 25–36 | 29.7, 30.2, 30.3, 30.2, 30.0, 30.6, 30.7, 30.6, 30.7, 30.7, 30.6, 30.0 |
| 37–48 | 29.8, 29.4, 29.8, 30.4, 30.6, 31.0, 31.0, 31.6, 31.8, 32.2, 31.8, 31.7 |
| 49–60 | 30.9, 29.5, 28.7, 27.9, 27.6, 28.6, 28.6, 28.3, 28.3, 28.5, 28.5, 28.4 |

El nivel deambula sin regresar a una media fija, y la ACF del nivel decae lentamente (0.910, 0.767, 0.605, …). La prueba de Dickey-Fuller no rechaza una raíz unitaria, así que d = 1. Las diferencias tienen ACF 0.423, 0.131, −0.017 y PACF 0.423, −0.059, −0.062 (límites ±0.260 con 59 diferencias): ambas sugieren un término AR(1) o MA(1).

Nueve candidatos sin constante, n = 59:

| Modelo | LL | AIC | AICc | BIC |
| --- | --- | --- | --- | --- |
| (0,1,0) | −38.639 | 79.28 | 79.35 | 81.35 |
| (0,1,1) | −33.228 | 70.46 | 70.67 | 74.61 |
| (0,1,2) | −32.753 | 71.51 | 71.94 | 77.74 |
| **(1,1,0)** | **−32.762** | **69.52** | **69.74** | **73.68** |
| (1,1,1) | −32.686 | 71.37 | 71.81 | 77.60 |
| (1,1,2) | −32.666 | 73.33 | 74.07 | 81.64 |
| (2,1,0) | −32.668 | 71.34 | 71.77 | 77.57 |
| (2,1,1) | −31.286 | 70.57 | 71.31 | 78.88 |
| (2,1,2) | −31.183 | 72.37 | 73.50 | 82.75 |

```chart
{"type": "bar", "title": "AICc de los modelos ARIMA(p,1,q) candidatos para la temperatura del tanque", "categories": ["(0,1,0)", "(0,1,1)", "(0,1,2)", "(1,1,0)", "(1,1,1)", "(1,1,2)", "(2,1,0)", "(2,1,1)", "(2,1,2)"], "values": [79.35, 70.67, 71.94, 69.74, 71.81, 74.07, 71.77, 71.31, 73.5], "yLabel": "AICc"}
```

El ARIMA(1,1,0) tiene el valor más bajo en los tres criterios. Para él, LL = −32.762 y k = 2 (φ y σ²), así que AIC = 65.52 + 4 = 69.52, AICc = 69.52 + 12/56 = 69.74 y BIC = 65.52 + 2·ln 59 = 73.68. El ARIMA(0,1,1) queda cerca (AICc 70.67), así que los datos no separan con fuerza a los dos. El ARIMA(2,1,1) tiene una log-verosimilitud mayor (φ₁ = 1.341, φ₂ = −0.468, θ = 0.926), pero sus dos términos de más no se ganan su lugar: su AICc es 1.57 más alto. Agregar una constante (deriva) da −0.044 °C por día con error estándar de 0.093 y un AICc peor (71.73), así que el modelo no lleva deriva.

**Revisión.** El modelo elegido es

```formula
wₜ = 0.423·wₜ₋₁ + eₜ,   wₜ = yₜ − yₜ₋₁,   σ̂² = 0.1772
```

con φ = 0.423 (EE 0.117, t = 3.62, p < 0.001). Pruebas de Ljung–Box de los residuos: Q(12) = 13.65 (gl 11, p = 0.253), Q(24) = 20.42 (gl 23, p = 0.616), Q(36) = 39.33 (gl 35, p = 0.282), Q(48) = 51.29 (gl 47, p = 0.309). No queda autocorrelación.

**Pronóstico.** La última lectura es 28.4 y el último cambio −0.1, así que el día 61 es 28.4 + 0.423 × (−0.1) = 28.36 °C:

```chart
{"type": "lines", "title": "Pronóstico ARIMA(1,1,0) de la temperatura del tanque con límites al 95%", "x": ["61", "62", "63", "64", "65", "66", "67"], "series": [{"name": "Pronóstico", "y": [28.36, 28.34, 28.33, 28.33, 28.33, 28.33, 28.33]}, {"name": "Límite inferior 95%", "y": [27.53, 26.89, 26.37, 25.92, 25.53, 25.18, 24.87]}, {"name": "Límite superior 95%", "y": [29.19, 29.79, 30.3, 30.74, 31.13, 31.47, 31.79]}], "xLabel": "Día", "yLabel": "Temperatura (°C)"}
```

Los límites usan el cuadrado medio residual, 0.1802 con 58 grados de libertad, un poco mayor que σ̂². El pronóstico se estabiliza en 28.33 °C, pero el intervalo sigue abriéndose, de ±0.8 °C mañana a unos ±3.5 °C a una semana. Ese es el mensaje honesto de una serie que deambula: el siguiente día o dos son predecibles, una semana no. El taller usa el modelo para planear el enfriador del día siguiente y vigila la temperatura real en lugar de confiar en pronósticos a una semana.

## Cómo interpretar los resultados

### En palabras sencillas

El mejor modelo dice que el cambio de cada día en la temperatura del tanque arrastra un poco del cambio del día anterior. Un modelo un poco distinto califica casi igual de bien, así que los datos no pueden distinguir con fuerza a los dos, pero pronostican casi lo mismo. El ganador no deja ningún patrón en sus errores. La temperatura de mañana se pronostica en 28.36 °C, con un margen de unos 0.8 °C; a una semana el pronóstico se estabiliza cerca de 28.3 °C, pero el rango se abre a unos 3.5 °C hacia cada lado. Usa el modelo para planear el enfriamiento de mañana, y vigila la temperatura real en lugar de confiar en pronósticos a una semana.

### Los detalles

- **La tabla de criterios** ordena los modelos; mira las diferencias, no solo al ganador.
- **Los coeficientes y las revisiones de residuos del modelo elegido** confirman que el ganador es adecuado, no solo el mejor de un grupo débil.
- **Los intervalos de predicción** muestran qué tan rápido crece la incertidumbre. En modelos diferenciados crecen sin límite.

## Errores comunes

- **Comparar con AIC modelos con distinto d.** Las verosimilitudes son de datos distintos; elige d primero.
- **Confiar ciegamente en el ganador.** Un modelo con términos AR y MA que casi se cancelan, o que falla la revisión de residuos, debe descartarse aunque su AIC sea el más bajo. StatLab lo dice cuando el ganador tiene alguno de esos problemas.
- **Buscar en un rango demasiado amplio.** Valores grandes de p y q en series cortas sobreajustan; un rango de 0 a 2 o 3 suele bastar.
- **Leer un pronóstico plano como certeza.** El pronóstico puntual puede ser plano mientras el intervalo crece rápido.

## Preguntas frecuentes

### ¿AIC, AICc o BIC?

AICc es una buena opción por omisión en series cortas. BIC favorece modelos más chicos y sirve cuando quieres el modelo adecuado más sencillo. Cuando coinciden, como aquí, la decisión es fácil.

### ¿Por qué se estabiliza el pronóstico?

En el ARIMA(1,1,0) los cambios pronosticados se reducen geométricamente (por 0.423 en cada paso), así que el nivel se asienta en pocos días. La incertidumbre no se asienta, porque cada cambio futuro agrega su propio error.

### ¿La búsqueda puede incluir modelos estacionales?

Sí. Da la longitud estacional (12 para datos mensuales) y cuántos términos AR y MA estacionales permitir; la comparación funciona igual. Decide primero la diferencia estacional, como decides d: una serie cuyo patrón anual se repite suele necesitar una.

### ¿Qué significan las notas de la tabla de modelos?

Algunos modelos no tienen un mejor ajuste para una serie: el ajuste sigue mejorando mientras una parte AR y una MA se parecen y se cancelan. StatLab da ese modelo en su mejor punto interior y lo marca "aún mejor en el borde", o dice que no se pudo ajustar. "Una raíz en el círculo unitario" marca una parte de promedio móvil en su borde, a menudo señal de una diferencia de más. Ningún modelo se omite sin decirlo.

### ¿El mejor modelo es el modelo verdadero?

No. Es el mejor de los candidatos según un criterio en esta muestra. Los modelos con criterios cercanos dan pronósticos parecidos y son igual de defendibles.
