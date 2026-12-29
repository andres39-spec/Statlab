---
title: Autocorrelación parcial (PACF): identificar el orden AR
description: Qué mide la función de autocorrelación parcial, en qué se diferencia de la ACF y cómo su corte identifica el orden de un modelo autorregresivo, con un ejemplo.
slug: autocorrelacion-parcial
category: time-series
tools: stat.time-series.partial-autocorrelation
related: autocorrelation, arima, forecast-with-best-arima
updated: 2026-12-24
---

La **autocorrelación parcial** en el rezago k es la correlación entre yₜ y yₜ₋ₖ después de quitar el efecto de las observaciones intermedias (yₜ₋₁ a yₜ₋ₖ₊₁). La **función de autocorrelación parcial (PACF)** la reporta para los rezagos 1, 2, 3 y así sucesivamente. Mientras la [función de autocorrelación](learn:autocorrelation) mezcla vínculos directos e indirectos, la PACF conserva solo el directo, así que muestra cuántos valores pasados "recuerda" en realidad un proceso. Su uso principal es elegir el orden de un modelo autorregresivo (AR).

## En palabras sencillas

Las lecturas tomadas una tras otra a menudo hacen eco de su pasado reciente: un horno caliente sigue caliente un rato. Pero un eco puede ser directo, o solo transmitido, como un rumor que te llega por un amigo y no de la fuente. Esta herramienta mide qué tan fuerte está ligada cada lectura directamente a la lectura 1, 2, 3 o más pasos atrás, una vez que se toman en cuenta los pasos intermedios. El número de pasos con un lazo directo real te dice qué tan atrás recuerda de verdad el proceso.

## Cuándo usarla

- Estás identificando un modelo [ARIMA](learn:arima) y necesitas el orden AR p.
- La ACF decae lentamente u oscila, y quieres saber si uno o dos rezagos la explican.
- Quieres revisar que los residuos de un modelo ajustado no tengan dependencia directa restante.
- Estudias un proceso con retroalimentación, como un lazo de control, donde el valor actual depende de los últimos valores.

## Cómo funciona

La autocorrelación parcial en el rezago k, que se escribe φₖₖ, es el último coeficiente cuando ajustas un modelo autorregresivo de orden k:

```formula
yₜ = c + φₖ₁·yₜ₋₁ + φₖ₂·yₜ₋₂ + … + φₖₖ·yₜ₋ₖ + eₜ
```

Ajusta un AR(1) y toma su coeficiente: eso es φ₁₁, que es igual a r₁. Ajusta un AR(2) y toma el coeficiente de yₜ₋₂: eso es φ₂₂. En la práctica los valores salen de las autocorrelaciones con la recursión de Durbin–Levinson, que resuelve las ecuaciones de Yule–Walker un orden a la vez. Para el rezago 2 se reduce a:

```formula
φ₂₂ = (r₂ − r₁²) / (1 − r₁²)
```

En una serie aleatoria, los valores de la PACF son aproximadamente normales con error estándar 1/√n, así que los límites usuales son ±2/√n. StatLab, como el software de calidad habitual, toma la t de Student con n − 1 grados de libertad en lugar del 2, así que sus límites son ±t(n − 1; 0.975)/√n, apenas más anchos en series cortas.

Las reglas de identificación:

| Proceso | ACF | PACF |
| --- | --- | --- |
| AR(p) | Decae poco a poco (quizá oscilando) | Se corta después del rezago p |
| MA(q) | Se corta después del rezago q | Decae poco a poco |
| ARMA(p, q) | Decae después del rezago q | Decae después del rezago p |

## Cómo hacerlo en StatLab

Escribe las lecturas en una columna en orden de tiempo, tomadas a intervalos regulares. Elige **Estadísticas › Series de tiempo › Autocorrelación parcial** y escoge la columna. Deja **Número de rezagos** en blanco para el de omisión, n/4 hasta 240 valores y √n + 45 por encima, o da un número de 1 a la mitad de los valores, a lo más 1000; más allá de unos n/4 rezagos los valores se apoyan en pocos pares y divagan. **Diferencias en el rezago** toma primero cada valor menos el de esos pasos antes (1 para una tendencia, 12 para una temporada mensual; 0 deja la serie como está). Las celdas vacías en los extremos de la columna se dejan fuera; un hueco dentro de la serie se rechaza. StatLab calcula las autocorrelaciones parciales a partir de las autocorrelaciones con la recursión de Durbin–Levinson y da cada una con su t, los límites, un correlograma con los límites punteados y las dos explicaciones. Con las lecturas del horno de abajo da los diez valores del artículo y límites de ±0.258.

## Ejemplo

Un horno de curado trabaja con un controlador de temperatura. La desviación respecto al punto de ajuste (°C) se registra cada 30 segundos; 60 lecturas consecutivas:

−0.3, −0.6, 0.7, 1.7, 1.6, 1.3, −0.1, −0.3, −1.6, 0.0, 0.9, 1.0, 1.0, 0.4, −0.4, 0.6, 0.9, −0.4, −0.4, −1.8, 0.2, 0.9, 0.8, 2.5, 4.0, 2.5, 0.8, 0.6, 1.8, 1.2, 0.3, 0.9, 0.9, 1.1, 1.2, −0.7, −2.0, −4.1, −3.0, 0.7, 1.0, 1.8, 2.1, 0.9, −0.2, −0.6, −1.3, −1.1, −0.4, 0.8, 1.7, 0.4, 0.3, −0.7, −0.9, −0.1, 0.3, 0.2, 0.3, −0.4

La desviación media es 0.315 °C. La ACF pasa de positiva a negativa y de regreso: 0.656, 0.191, −0.150, −0.336, −0.294, −0.145, 0.040, 0.178, 0.143, 0.099. Esa onda amortiguada dice que la temperatura oscila alrededor del punto de ajuste, pero no cuántos rezagos la provocan. La PACF sí lo dice:

```chart
{"type": "bar", "title": "Autocorrelación parcial de la desviación de temperatura del horno", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], "values": [0.656, -0.421, -0.112, -0.15, 0.085, -0.033, 0.091, 0.027, -0.124, 0.15], "lines": [{"value": 0.258, "label": "+0.258"}, {"value": -0.258, "label": "−0.258"}], "yLabel": "Autocorrelación parcial"}
```

Los límites son ±2/√60 = ±0.258 (el 2.0010/√60 de StatLab da los mismos tres decimales). El rezago 1 (0.656) y el rezago 2 (−0.421) los rebasan; todos los rezagos del 3 al 10 quedan dentro. Para el rezago 2, (0.191 − 0.656²) / (1 − 0.656²) = −0.42.

La PACF se corta después del rezago 2, así que un modelo AR(2) es el candidato natural. Un ajuste por mínimos cuadrados da:

```formula
ŷₜ = 0.164 + 0.940·yₜ₋₁ − 0.428·yₜ₋₂
```

El primer coeficiente, positivo, arrastra la temperatura hacia adelante; el segundo, negativo, la jala de regreso, y eso produce la oscilación. Con estos coeficientes el modelo implica un ciclo de unas 8 lecturas, es decir, 4 minutos, que coincide con las ondas de la ACF. Los residuos de este modelo no muestran ningún patrón restante: el estadístico de Ljung–Box con 10 rezagos es 6.63 con 8 grados de libertad, p = 0.58. Un modelo AR(1) no bastaría: sus residuos todavía tienen una autocorrelación de 0.278 en el rezago 1 y de −0.336 en el rezago 4.

Para el ingeniero de proceso, el resultado apunta a un lazo de control subamortiguado. Reducir la ganancia del controlador o agregar acción derivativa sería el siguiente experimento, comprobado al repetir la PACF con datos nuevos.

## Cómo interpretar los resultados

### En palabras sencillas

La temperatura del horno tiene un lazo directo con la lectura justo anterior y, en sentido contrario, con la anterior a esa; de tres pasos atrás en adelante, cada lazo es lo bastante pequeño para ser azar. Así que el proceso recuerda dos lecturas: la primera lleva la temperatura hacia adelante y la segunda la jala de regreso, lo que la hace oscilar alrededor del punto de ajuste en ciclos de unos 4 minutos. Un modelo construido con esos dos pasos no deja atrás más que ruido. Para el ingeniero esto apunta a un lazo de control que se pasa: prueba una ganancia menor en el controlador y luego repite la revisión con datos nuevos.

### Los detalles

- **Cuenta los rezagos significativos antes del corte.** Ese número es el orden AR candidato.
- **Mira el signo.** Un φ₂₂ negativo después de un φ₁₁ positivo indica sobrepaso y corrección, típico de los lazos de retroalimentación.
- **Lee juntas la ACF y la PACF.** Si ninguna se corta, considera un modelo ARMA y compara candidatos con AIC o BIC, como en el [pronóstico con el mejor ARIMA](learn:forecast-with-best-arima).
- **Espera alguna barra suelta.** Con diez rezagos y límites al 95%, un valor fuera por azar no es raro.

## Errores comunes

- **Calcular la PACF de una serie no estacionaria.** Una tendencia o una caminata aleatoria da una PACF cercana a 1 en el rezago 1 y casi nada más; diferencia la serie primero.
- **Elegir el orden por un solo rezago en el límite.** Un valor que apenas rebasa el límite en el rezago 7 rara vez justifica un modelo AR(7).
- **Olvidar revisar los residuos.** La PACF solo sugiere un modelo; la ACF de los residuos y la prueba de Ljung–Box lo confirman.
- **Usar una serie demasiado corta.** Con menos de unos 50 puntos, los límites son anchos y el corte es difícil de ver.

## Preguntas frecuentes

### ¿Por qué la PACF en el rezago 1 es igual a la ACF en el rezago 1?

No hay observaciones entre yₜ y yₜ₋₁ que quitar, así que la correlación parcial y la ordinaria son la misma.

### ¿Las autocorrelaciones parciales pueden ser mayores que 1?

No cuando se calculan a partir de las autocorrelaciones de una serie estacionaria. Valores cercanos a ±1 en el rezago 1 suelen indicar que la serie no es estacionaria.

### ¿Necesito la PACF si uso selección automática del modelo?

La selección automática compara candidatos con un criterio de información, lo que es más rápido. La PACF sigue ayudando a entender por qué se eligió un modelo y a detectar problemas como un rezago estacional faltante.

### ¿En qué se diferencia la PACF de la correlación cruzada?

La PACF relaciona una serie con su propio pasado. La correlación cruzada relaciona una serie con el pasado o el futuro de otra, como una entrada del proceso y su salida.
