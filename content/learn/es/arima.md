---
title: Modelo ARIMA: identificar, ajustar, revisar y pronosticar
description: Cómo construir un modelo ARIMA paso a paso: identificar el orden con la ACF y la PACF, estimar los coeficientes, revisar residuos con Ljung–Box y pronosticar.
slug: modelo-arima
category: time-series
tools: stat.time-series.arima
related: autocorrelation, partial-autocorrelation, forecast-with-best-arima, augmented-dickey-fuller-test
updated: 2026-12-27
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

Hay tres métodos de estimación comunes. La **máxima verosimilitud exacta** busca los coeficientes que hacen más verosímil la serie, incluidos sus primeros valores; es la opción por omisión de StatLab. Los **mínimos cuadrados exactos** minimizan la suma de los errores al cuadrado, con los errores anteriores al primer valor calculados hacia atrás desde la serie; los usa el software de calidad habitual y StatLab los ofrece. Los **mínimos cuadrados condicionales** parten del primer valor tal como está y lo dejan fuera de la suma, así que se pueden hacer a mano o en una hoja de cálculo. En series largas los tres dan respuestas parecidas.

Un término de promedio móvil se escribe con signo menos, como lo escriben Box y Jenkins: un modelo MA(1) es yₜ = μ + eₜ − θ·eₜ₋₁. R y statsmodels de Python lo escriben con signo más, así que su θ es la de StatLab con el signo contrario.

**3. Revisar.** Los residuos deben parecer ruido independiente. Mira su ACF y usa el estadístico de Ljung–Box Q sobre los residuos, con grados de libertad iguales al número de rezagos menos el número de coeficientes AR y MA. StatLab lo da en los rezagos 12, 24, 36 y 48, hasta donde alcanza la serie. El software de calidad habitual resta un grado de libertad más cuando el modelo tiene constante, así que sus valores p son un poco menores.

**4. Pronosticar.** Para un AR(1), el pronóstico a h pasos regresa poco a poco a la media:

```formula
ŷₙ₊ₕ = μ + φʰ·(yₙ − μ)
Var(errorₕ) = σ² · (1 + φ² + φ⁴ + … + φ²⁽ʰ⁻¹⁾)
```

El intervalo de predicción aproximado al 95% es el pronóstico ± 1.96 veces la raíz de esa varianza. Ignora la incertidumbre de los coeficientes estimados, así que es un poco estrecho en series cortas. Los límites de StatLab también se calculan así.

## Ejemplo

Se usan las lecturas horarias de abrillantador del artículo de [autocorrelación](learn:autocorrelation): 50 lecturas (g/L) de un baño de níquel, media 3.998, última lectura 3.77.

**Identificar.** La serie varía alrededor de un nivel estable y su ACF decae rápido (0.627, 0.343, 0.140), así que no hace falta diferenciar (d = 0). La PACF es 0.627 en el rezago 1 y luego pequeña (−0.083, −0.068, 0.012), dentro de ±2/√50 = ±0.283. Eso apunta a un ARIMA(1, 0, 0) con constante.

**Estimar.** La máxima verosimilitud exacta de StatLab da:

| Término | Coeficiente | EE | t | p |
| --- | --- | --- | --- | --- |
| AR(1) φ | 0.6622 | 0.1084 | 6.11 | < 0.001 |
| Constante | 1.3497 | 0.4339 | 3.11 | 0.003 |
| Media | 3.9954 | 0.0448 | | |

La media es la constante entre 1 − φ: 1.3497 / (1 − 0.6622) = 3.995 g/L. Los errores al cuadrado suman 0.6160, así que el cuadrado medio residual es 0.01283 con 48 grados de libertad y σ̂ = 0.113 g/L. La log-verosimilitud es 38.68, que da un AICc de −70.83.

Los otros dos métodos dan casi lo mismo: los mínimos cuadrados exactos dan φ = 0.677 (EE 0.114) con la misma media de 3.995, y los condicionales con 49 pares dan φ = 0.661 con una media de 3.979. Como revisión contra un modelo corto, un segundo término autorregresivo tiene un coeficiente de −0.116 con error estándar de 0.146 (t = −0.79, p = 0.432) y sube el AICc a −69.09, así que no hace falta.

**Revisar.** Las autocorrelaciones de los residuos en los rezagos 1 a 6 son 0.059, −0.006, −0.085, −0.050, −0.028 y −0.017, todas dentro de ±2/√50 = ±0.283.

```chart
{"type": "bar", "title": "Autocorrelación de los residuos del modelo AR(1)", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"], "values": [0.059, -0.006, -0.085, -0.05, -0.028, -0.017, -0.046, 0.181, 0.022, -0.103, -0.235, -0.141], "lines": [{"value": 0.283, "label": "+0.283"}, {"value": -0.283, "label": "−0.283"}], "yLabel": "Autocorrelación"}
```

| Rezagos | Q | gl | Valor p |
| --- | --- | --- | --- |
| 12 | 8.72 | 11 | 0.648 |
| 24 | 13.75 | 23 | 0.934 |
| 36 | 22.00 | 35 | 0.957 |
| 48 | 31.37 | 47 | 0.961 |

No hay evidencia de autocorrelación restante: el modelo capta la dependencia.

**Pronosticar.** La última lectura, 3.77, está abajo de la media, así que los pronósticos suben de regreso hacia 3.995. Para una hora adelante: 3.9954 + 0.6622 × (3.77 − 3.9954) = 3.846.

```chart
{"type": "lines", "title": "Pronósticos AR(1) de concentración de abrillantador con límites al 95%", "x": ["51", "52", "53", "54", "55", "56"], "series": [{"name": "Pronóstico", "y": [3.846, 3.897, 3.93, 3.952, 3.967, 3.976]}, {"name": "Límite inferior 95%", "y": [3.624, 3.63, 3.646, 3.661, 3.673, 3.681]}, {"name": "Límite superior 95%", "y": [4.068, 4.163, 4.214, 4.243, 4.261, 4.272]}], "xLabel": "Hora", "yLabel": "Abrillantador (g/L)"}
```

El intervalo se ensancha de ±0.22 g/L a una hora a unos ±0.30 g/L a seis horas, acercándose a la dispersión del propio proceso. Los residuos, con σ̂ = 0.113 g/L, ya pueden ir en una gráfica de individuales: son casi independientes, así que sus límites serán válidos, mientras que los límites sobre las lecturas originales eran demasiado estrechos.

## Cómo interpretar los resultados

### En palabras sencillas

Cada hora el baño conserva cerca de dos tercios de lo lejos que estaba de su nivel usual, de unos 4 gramos por litro. La última lectura, 3.77, fue baja, así que los pronósticos suben de regreso hacia el nivel usual, empezando en unos 3.85 la siguiente hora. Cada pronóstico trae un rango: unos 0.22 hacia cada lado una hora adelante, que se abre a unos 0.3 seis horas adelante, porque entre más lejos miras, menos sabes. Las revisiones de lo que el modelo deja sin explicar no encontraron memoria restante, así que el modelo captó el patrón.

### Los detalles

- **Los coeficientes y sus valores p** muestran qué términos importan. Un coeficiente cuyo intervalo incluye 0 suele quitarse.
- **φ** mide la persistencia. Cerca de 0, los choques desaparecen en un periodo; cerca de 1, persisten y la serie se comporta casi como una caminata aleatoria.
- **Los valores p de Ljung–Box de los residuos** deben ser grandes. Valores pequeños indican que el modelo no capta parte de la dependencia.
- **Los intervalos de pronóstico** crecen con el horizonte. En un modelo estacionario se estabilizan en la dispersión del proceso; en uno diferenciado siguen creciendo.

## Errores comunes

- **Ajustar un ARIMA a una serie no estacionaria sin diferenciar.** El coeficiente AR queda cerca de 1 y los pronósticos e intervalos engañan.
- **Diferenciar de más.** Diferenciar una serie estacionaria crea un patrón MA artificial, con un coeficiente MA de 1 o casi; revisa si de verdad hace falta d = 1. StatLab lo dice cuando una parte de promedio móvil termina justo en ese borde.
- **Términos que se cancelan.** Un término AR y uno MA de tamaño parecido se deshacen entre sí, y los datos no pueden fijar ninguno de los dos. StatLab avisa cuando dos de esos términos casi se cancelan; quita uno de cada uno y compara.
- **Huecos en la serie.** El modelo necesita un valor en cada periodo. StatLab deja fuera las celdas vacías antes del primer valor y después del último, y rechaza los huecos de en medio.
- **Agregar términos hasta que todo sea significativo.** Prefiere el modelo más sencillo cuyos residuos pasen las revisiones, o compara candidatos con AIC o BIC, como en el [pronóstico con el mejor ARIMA](learn:forecast-with-best-arima).
- **Usar series cortas.** ARIMA necesita unas 50 observaciones o más; con menos, la ACF y la PACF son demasiado ruidosas para identificar el orden.

## Preguntas frecuentes

### ¿Qué significan p, d y q?

p es el número de términos autorregresivos (valores pasados), d el número de diferencias y q el número de términos de promedio móvil (choques pasados). ARIMA(1, 0, 0) es un AR(1) simple; ARIMA(0, 1, 1) es el modelo detrás de la suavización exponencial simple.

### ¿El modelo debe incluir constante?

Con d = 0, la constante fija la media y suele hacer falta. Con d = 1, una constante significa una deriva constante hacia arriba o hacia abajo; inclúyela solo si la serie diferenciada tiene media distinta de cero.

### ¿Qué método de estimación conviene usar?

La máxima verosimilitud exacta, salvo que necesites comparar con un programa que usa mínimos cuadrados. Usa todas las observaciones y da la log-verosimilitud que AIC, AICc y BIC necesitan para comparar modelos. Aquí los métodos difieren en menos de 0.02 en φ y en la media.

### ¿ARIMA sirve para datos estacionales?

Sí, con términos estacionales en el rezago estacional (por ejemplo, el rezago 12 en datos mensuales), escritos ARIMA(p, d, q)(P, D, Q)ₛ. La identificación sigue los mismos pasos en los rezagos estacionales. En StatLab, escribe la longitud estacional (12 para datos mensuales) y los tres órdenes estacionales. El ARIMA(0, 1, 1)(0, 1, 1)₁₂, que Box y Jenkins ajustaron a los pasajeros de una aerolínea, sirve para muchas series mensuales con tendencia y un patrón anual.
