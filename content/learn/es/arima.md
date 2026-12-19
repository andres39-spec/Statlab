---
title: Modelo ARIMA: identificar, ajustar, revisar y pronosticar
description: Cómo construir un modelo ARIMA paso a paso: identificar el orden con la ACF y la PACF, estimar los coeficientes, revisar residuos con Ljung–Box y pronosticar.
slug: modelo-arima
category: time-series
tools: stat.time-series.arima
related: autocorrelation, partial-autocorrelation, forecast-with-best-arima, augmented-dickey-fuller-test
updated: 2026-12-02
---

Un **modelo ARIMA** describe una serie de tiempo según cómo depende cada valor de sus propios valores pasados y de choques aleatorios pasados. El nombre lista sus tres partes: **AR**, términos autorregresivos (valores pasados); **I**, integración (cuántas veces se diferencia la serie para volverla estacionaria); y **MA**, términos de promedio móvil (choques pasados). Un modelo se escribe ARIMA(p, d, q) con el orden de cada parte. Los modelos ARIMA dan pronósticos con intervalos de predicción y describen procesos autocorrelacionados que los métodos de suavización solo aproximan.

## En palabras sencillas

Muchas lecturas de un proceso recuerdan su pasado: si un baño de niquelado está un poco alto esta hora, es probable que también esté un poco alto la siguiente. Un modelo ARIMA describe esa memoria, cuánto se apoya cada lectura en las anteriores y en los golpes al azar que recibe el proceso. Una vez que aprende el patrón, pronostica las siguientes lecturas con un rango alrededor de cada pronóstico, y puede quitar la memoria para que lo que queda vaya en una gráfica de control común, que grafica los valores en el orden en que se tomaron.

## Cuándo usarlo

- La serie está autocorrelacionada, como muestra su [función de autocorrelación](learn:autocorrelation), y quieres un modelo de esa dependencia.
- Necesitas pronósticos con intervalos de predicción.
- Quieres residuos casi independientes, por ejemplo para ponerlos en una gráfica de control en lugar de los datos originales autocorrelacionados.
- Los métodos de suavización dejan patrones en sus errores.

## Cómo funciona

El enfoque usual, según Box y Jenkins, tiene cuatro pasos.

**1. Identificar.** Vuelve estacionaria la serie: debe variar alrededor de una media constante con dispersión constante. Una serie que deambula o tiene tendencia se diferencia (d = 1 usa yₜ − yₜ₋₁); la [prueba de Dickey-Fuller aumentada](learn:augmented-dickey-fuller-test) ayuda a decidir. Luego lee la ACF y la [autocorrelación parcial](learn:partial-autocorrelation) (PACF) de la serie estacionaria: una PACF que se corta después del rezago p sugiere AR(p); una ACF que se corta después del rezago q sugiere MA(q).

**2. Estimar.** Ajusta los coeficientes. Para un modelo AR(1) con constante:

```formula
yₜ = c + φ·yₜ₋₁ + eₜ        media μ = c / (1 − φ)
```

Hay dos métodos de estimación comunes: mínimos cuadrados condicionales, que condiciona en la primera observación y minimiza la suma de residuos al cuadrado, y máxima verosimilitud exacta, que también usa la primera observación. En series largas dan respuestas parecidas. Este artículo usa mínimos cuadrados condicionales y muestra las estimaciones de máxima verosimilitud para comparar.

**3. Revisar.** Los residuos deben parecer ruido independiente. Mira su ACF y usa el estadístico de Ljung–Box Q sobre los residuos, con grados de libertad iguales al número de rezagos menos el número de coeficientes AR y MA.

**4. Pronosticar.** Para un AR(1), el pronóstico a h pasos regresa poco a poco a la media:

```formula
ŷₙ₊ₕ = μ + φʰ·(yₙ − μ)
Var(errorₕ) = σ² · (1 + φ² + φ⁴ + … + φ²⁽ʰ⁻¹⁾)
```

El intervalo de predicción aproximado al 95% es el pronóstico ± 1.96 veces la raíz de esa varianza. Ignora la incertidumbre de los coeficientes estimados, así que es un poco estrecho en series cortas.

## Ejemplo

Se usan las lecturas horarias de abrillantador del artículo de [autocorrelación](learn:autocorrelation): 50 lecturas (g/L) de un baño de níquel, media 3.998, última lectura 3.77.

**Identificar.** La serie varía alrededor de un nivel estable y su ACF decae rápido (0.627, 0.343, 0.140), así que no hace falta diferenciar (d = 0). La PACF es 0.627 en el rezago 1 y luego pequeña (−0.083, −0.068, 0.012), dentro de ±2/√50 = ±0.283. Eso apunta a un ARIMA(1, 0, 0) con constante.

**Estimar.** Mínimos cuadrados condicionales con 49 pares:

| Término | Coeficiente | EE | t | p |
| --- | --- | --- | --- | --- |
| Constante | 1.350 | 0.448 | 3.01 | 0.004 |
| AR(1) φ | 0.661 | 0.112 | 5.90 | < 0.001 |

La media es 1.350 / (1 − 0.661) = 3.979 g/L. El cuadrado medio residual es 0.01275 con 47 grados de libertad, así que σ̂ = 0.113 g/L. La máxima verosimilitud exacta da μ = 3.995, φ = 0.662 y σ = 0.111, casi lo mismo. Como revisión contra un modelo corto, un término AR(2) agrega un coeficiente de −0.110 con error estándar de 0.147 (t = −0.75), así que no hace falta.

**Revisar.** Las autocorrelaciones de los residuos en los rezagos 1 a 6 son 0.096, −0.010, −0.117, −0.054, −0.056 y −0.082, todas dentro de ±2/√49 = ±0.286.

```chart
{"type": "bar", "title": "Autocorrelación de los residuos del modelo AR(1)", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"], "values": [0.096, -0.01, -0.117, -0.054, -0.056, -0.082, -0.06, 0.19, 0.039, -0.126, -0.239, -0.145], "yLabel": "Autocorrelación"}
```

| Rezagos | Q | gl | Valor p |
| --- | --- | --- | --- |
| 6 | 1.96 | 5 | 0.855 |
| 12 | 10.66 | 11 | 0.472 |
| 18 | 12.85 | 17 | 0.746 |

No hay evidencia de autocorrelación restante: el modelo capta la dependencia.

**Pronosticar.** La última lectura, 3.77, está abajo de la media, así que los pronósticos suben de regreso hacia 3.979. Para una hora adelante: 3.979 + 0.661 × (3.77 − 3.979) = 3.841.

```chart
{"type": "lines", "title": "Pronósticos AR(1) de concentración de abrillantador con límites al 95%", "x": ["51", "52", "53", "54", "55", "56"], "series": [{"name": "Pronóstico", "y": [3.841, 3.888, 3.919, 3.939, 3.953, 3.962]}, {"name": "Límite inferior 95%", "y": [3.62, 3.622, 3.636, 3.65, 3.66, 3.668]}, {"name": "Límite superior 95%", "y": [4.062, 4.153, 4.201, 4.229, 4.245, 4.255]}], "xLabel": "Hora", "yLabel": "Abrillantador (g/L)"}
```

El intervalo se ensancha de ±0.22 g/L a una hora a unos ±0.29 g/L a seis horas, acercándose a la dispersión del propio proceso. Los residuos, con σ̂ = 0.113 g/L, ya pueden ir en una gráfica de individuales: son casi independientes, así que sus límites serán válidos, mientras que los límites sobre las lecturas originales eran demasiado estrechos.

## Cómo interpretar los resultados

### En palabras sencillas

Cada hora el baño conserva cerca de dos tercios de lo lejos que estaba de su nivel usual, de unos 3.98 gramos por litro. La última lectura, 3.77, fue baja, así que los pronósticos suben de regreso hacia el nivel usual, empezando en unos 3.84 la siguiente hora. Cada pronóstico trae un rango: unos 0.22 hacia cada lado una hora adelante, que se abre a unos 0.29 seis horas adelante, porque entre más lejos miras, menos sabes. Las revisiones de lo que el modelo deja sin explicar no encontraron memoria restante, así que el modelo captó el patrón.

### Los detalles

- **Los coeficientes y sus valores p** muestran qué términos importan. Un coeficiente cuyo intervalo incluye 0 suele quitarse.
- **φ** mide la persistencia. Cerca de 0, los choques desaparecen en un periodo; cerca de 1, persisten y la serie se comporta casi como una caminata aleatoria.
- **Los valores p de Ljung–Box de los residuos** deben ser grandes. Valores pequeños indican que el modelo no capta parte de la dependencia.
- **Los intervalos de pronóstico** crecen con el horizonte. En un modelo estacionario se estabilizan en la dispersión del proceso; en uno diferenciado siguen creciendo.

## Errores comunes

- **Ajustar un ARIMA a una serie no estacionaria sin diferenciar.** El coeficiente AR queda cerca de 1 y los pronósticos e intervalos engañan.
- **Diferenciar de más.** Diferenciar una serie estacionaria crea un patrón MA artificial; revisa si de verdad hace falta d = 1.
- **Agregar términos hasta que todo sea significativo.** Prefiere el modelo más sencillo cuyos residuos pasen las revisiones, o compara candidatos con AIC o BIC, como en el [pronóstico con el mejor ARIMA](learn:forecast-with-best-arima).
- **Usar series cortas.** ARIMA necesita unas 50 observaciones o más; con menos, la ACF y la PACF son demasiado ruidosas para identificar el orden.

## Preguntas frecuentes

### ¿Qué significan p, d y q?

p es el número de términos autorregresivos (valores pasados), d el número de diferencias y q el número de términos de promedio móvil (choques pasados). ARIMA(1, 0, 0) es un AR(1) simple; ARIMA(0, 1, 1) es el modelo detrás de la suavización exponencial simple.

### ¿El modelo debe incluir constante?

Con d = 0, la constante fija la media y suele hacer falta. Con d = 1, una constante significa una deriva constante hacia arriba o hacia abajo; inclúyela solo si la serie diferenciada tiene media distinta de cero.

### ¿Mínimos cuadrados condicionales o máxima verosimilitud?

Ambos son estándar. La máxima verosimilitud usa todas las observaciones y se prefiere en series cortas o con términos MA; los mínimos cuadrados condicionales son más sencillos. Aquí difieren en menos de 0.02 g/L en la media.

### ¿ARIMA sirve para datos estacionales?

Sí, con términos estacionales en el rezago estacional (por ejemplo, el rezago 12 en datos mensuales), escritos ARIMA(p, d, q)(P, D, Q)ₛ. La identificación sigue los mismos pasos en los rezagos estacionales.
