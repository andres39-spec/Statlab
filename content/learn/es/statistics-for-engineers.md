---
title: Estadística para ingenieros: las herramientas que sí vas a usar
description: Un mapa de la estadística que más usan los ingenieros: estadísticas descriptivas, gráficas de control, capacidad, MSA, pruebas, regresión y DOE, con un ejemplo.
slug: estadistica-para-ingenieros
category: basic-statistics
tools:
related: descriptive-statistics, what-is-spc, process-capability-explained, measurement-system-analysis-explained, hypothesis-testing-explained, doe-explained
updated: 2026-12-02
---

Un ingeniero no necesita toda la estadística. Casi todo el trabajo diario en una planta o un laboratorio se reduce a siete preguntas: cómo se ven mis datos, si el proceso es estable, si puede cumplir la especificación, si puedo confiar en la medición, si un cambio hizo diferencia, qué mueve la salida y cuáles son los mejores ajustes. Cada pregunta tiene una herramienta estándar: **estadísticas descriptivas, gráficas de control, análisis de capacidad, análisis del sistema de medición, pruebas de hipótesis, regresión y diseño de experimentos**. Esta guía es un mapa de esas herramientas, el orden en que suelen usarse y dónde aprender cada una.

## En palabras sencillas

Los ingenieros no necesitan toda la estadística. La mayor parte del trabajo diario en una planta o laboratorio se reduce a siete preguntas: cómo se ven mis datos, si el proceso es estable, si puede cumplir la especificación, si puedo confiar en la medición, si un cambio hizo diferencia, qué mueve el resultado y qué ajustes son los mejores. Cada pregunta tiene una herramienta estándar, como una caja de herramientas tiene una para cada tipo de tornillo. Esta guía empareja cada pregunta con su herramienta y señala el artículo que la enseña.

## El mapa

| Pregunta | Herramienta | Empieza aquí |
| --- | --- | --- |
| ¿Cómo se ven los datos? | Estadísticas descriptivas y gráficas | [Estadísticas descriptivas](learn:descriptive-statistics), [histograma](learn:histogram) |
| ¿El proceso es estable en el tiempo? | Gráficas de control | [¿Qué es el SPC?](learn:what-is-spc), [cómo elegir una gráfica de control](learn:choosing-a-control-chart) |
| ¿Puede cumplir la especificación? | Análisis de capacidad | [Capacidad de proceso](learn:process-capability-explained) |
| ¿Puedo confiar en las mediciones? | Análisis del sistema de medición | [MSA explicado](learn:measurement-system-analysis-explained) |
| ¿Un cambio hizo diferencia? | Pruebas de hipótesis e intervalos de confianza | [Pruebas de hipótesis](learn:hypothesis-testing-explained) |
| ¿Qué mueve la salida? | Correlación y regresión | [Análisis de regresión](learn:regression-analysis) |
| ¿Cuáles son los mejores ajustes? | Diseño de experimentos | [DOE explicado](learn:doe-explained) |

El orden importa más de lo que parece. Un índice de capacidad de un proceso inestable no predice nada, y una prueba con datos de un mal instrumento mide sobre todo el instrumento. Una secuencia sensata es: mirar los datos, revisar la medición, revisar la estabilidad, luego juzgar la capacidad, y solo entonces probar cambios y modelar causas.

## 1. Describir los datos

Antes de cualquier análisis, mira. Las [estadísticas descriptivas](learn:descriptive-statistics) dan el centro (media, mediana), la dispersión (desviación estándar, rango, cuartiles) y el conteo, incluidos los valores faltantes. Un [histograma](learn:histogram) o una [gráfica de caja](learn:boxplot) muestran la forma: un pico o dos, una cola larga, algunos valores lejos del resto. Una [gráfica de series de tiempo](learn:time-series-plot) o una [gráfica de corridas](learn:run-chart) muestran el orden, que el histograma oculta.

Tres cosas que conviene revisar siempre: valores capturados en otras unidades o con el punto decimal fuera de lugar, mediciones registradas con tan poca resolución que no muestran la variación (ve la [revisión de resolución de datos](learn:chunky-data-check)), y grupos mezclados que deberían ir separados, como dos máquinas o dos cavidades.

## 2. ¿El proceso es estable? Gráficas de control

Un proceso es estable, o está en control estadístico, cuando su variación viene solo de las muchas causas comunes pequeñas que siempre están presentes. Una [gráfica de control](learn:control-charts-explained) grafica los datos en orden de tiempo con límites a unas tres desviaciones estándar de esa variación rutinaria. Los puntos fuera de los límites, o patrones como nueve puntos seguidos del mismo lado de la línea central, señalan una causa especial que vale la pena buscar. El artículo de [pruebas de causas especiales](learn:special-cause-tests) presenta las ocho reglas estándar.

La gráfica depende de los datos: una [gráfica I-MR](learn:i-mr-chart) para mediciones individuales, una [gráfica Xbarra-R](learn:xbar-r-chart) para subgrupos pequeños, una [gráfica P](learn:p-chart) para la fracción defectuosa, una [gráfica C](learn:c-chart) para conteos de defectos. [Cómo elegir una gráfica de control](learn:choosing-a-control-chart) recorre la decisión.

## 3. ¿Puede cumplir la especificación? Capacidad

Los límites de control describen lo que hace el proceso; los límites de especificación describen lo que necesita el cliente. El [análisis de capacidad](learn:process-capability-explained) compara los dos. [Cp y Cpk](learn:cp-cpk-pp-ppk) usan la desviación estándar de corto plazo, dentro de subgrupos; Pp y Ppk usan la desviación estándar total. Cp ignora dónde está centrado el proceso; Cpk no. La capacidad solo tiene sentido en un proceso estable, por eso va después de la gráfica de control. Para datos claramente no normales, ve [capacidad no normal](learn:capability-analysis-nonnormal).

## 4. ¿Puedes confiar en las mediciones? MSA

Toda medición es el valor real de la pieza más un error de medición. Un [estudio R&R](learn:gage-rr-crossed) separa la variación observada en la parte que viene de pieza a pieza y la parte que se debe al instrumento y a quienes lo usan (repetibilidad y reproducibilidad). Si el instrumento ocupa una parte grande de la tolerancia o de la variación del proceso, arregla la medición antes de graficar, juzgar capacidad o hacer pruebas. [MSA explicado](learn:measurement-system-analysis-explained) cubre los tipos de estudio, incluidos [linealidad y sesgo](learn:gage-linearity-and-bias) y [concordancia de atributos](learn:attribute-agreement-analysis) para inspección pasa/no pasa.

## 5. ¿Un cambio hizo diferencia? Pruebas e intervalos

Proveedor nuevo, herramienta nueva, ajuste nuevo: ¿se movió el promedio, se redujo la dispersión? Una [prueba de hipótesis](learn:hypothesis-testing-explained) dice si la diferencia que viste es mayor de lo que el azar produciría con facilidad, y un [intervalo de confianza](learn:confidence-intervals-explained) dice qué tan grande es plausiblemente la diferencia. El [valor p](learn:p-value-explained) es la probabilidad de ver una diferencia al menos así de grande si en realidad nada hubiera cambiado. Para elegir la prueba correcta, como una [t de 2 muestras](learn:two-sample-t-test), una [t pareada](learn:paired-t-test) o un [ANOVA de un factor](learn:one-way-anova), ve [qué prueba de hipótesis usar](learn:choosing-a-hypothesis-test). Para decidir cuántos datos juntar, ve [cuántas muestras](learn:how-many-samples).

## 6. ¿Qué mueve la salida? Correlación y regresión

Cuando una salida varía con una entrada que puedes medir, como la dureza con la temperatura del horno o el torque con el largo de la rosca, una [gráfica de dispersión](learn:scatterplot) muestra la relación y la [correlación](learn:correlation) le pone número a su fuerza. La [regresión](learn:regression-analysis) da una ecuación para predecir la salida y para fijar la tolerancia de la entrada. La correlación en datos históricos es una pista, no una prueba: la entrada puede moverse junto con otra cosa que es la causa real.

## 7. ¿Cuáles son los mejores ajustes? Diseño de experimentos

Cambiar un factor a la vez es lento y no ve las interacciones, cuando el mejor ajuste de un factor depende de otro. El [diseño de experimentos](learn:doe-explained) cambia varios factores juntos con un patrón planeado, así cada corrida informa sobre todos los factores. Un [diseño factorial](learn:factorial-design) es el inicio usual; un [diseño de cribado](learn:screening-design) reduce muchos factores a pocos; un [diseño de superficie de respuesta](learn:response-surface-design) encuentra un óptimo. Cuando el problema son muchos sospechosos y pocos datos, la [búsqueda de la causa dominante](learn:dominant-cause-search-explained) ofrece otro camino.

## Ejemplo resuelto: pasadores rectificados

Una celda de rectificado hace pasadores con un diámetro de 12.000 ± 0.015 mm, así que los límites son 11.985 y 12.015 mm. El nuevo ingeniero de proceso tiene 20 pasadores consecutivos, medidos en mm con un instrumento que lee hasta 0.001 mm, y quiere saber dónde está parado el proceso.

| Pasadores 1–5 | Pasadores 6–10 | Pasadores 11–15 | Pasadores 16–20 |
| --- | --- | --- | --- |
| 12.004 | 11.998 | 12.007 | 12.008 |
| 12.006 | 12.004 | 12.006 | 11.996 |
| 12.002 | 12.012 | 12.005 | 12.001 |
| 11.999 | 12.001 | 11.998 | 11.993 |
| 12.001 | 12.000 | 12.004 | 11.996 |

**Paso 1, describir.** La media es 12.00205 mm y la desviación estándar muestral es 0.00467 mm. Los cuartiles, en el rango (n + 1)p de los datos ordenados, son 11.99825, 12.00150 (la mediana) y 12.00575 mm. Los valores van de 11.993 a 12.012 mm. La media y la mediana coinciden, así que no hay señal de una cola larga.

**Paso 2, revisar la estabilidad.** Para mediciones individuales, una gráfica de individuos estima la σ de corto plazo con el rango móvil promedio, la diferencia absoluta media entre pasadores consecutivos:

```formula
σ̂ = MR̄ / d₂ = 0.0049474 / 1.128 = 0.0043860 mm
LCS = x̄ + 3σ̂ = 12.00205 + 3 × 0.0043860 = 12.01521 mm
LCI = x̄ − 3σ̂ = 12.00205 − 3 × 0.0043860 = 11.98889 mm
```

```chart
{"type": "control", "title": "Gráfica de individuos del diámetro de pasadores", "y": [12.004, 12.006, 12.002, 11.999, 12.001, 11.998, 12.004, 12.012, 12.001, 12.000, 12.007, 12.006, 12.005, 11.998, 12.004, 12.008, 11.996, 12.001, 11.993, 11.996], "center": 12.00205, "ucl": 12.01521, "lcl": 11.98889, "xLabel": "Pasador", "yLabel": "Diámetro (mm)"}
```

Los 20 puntos están dentro de los límites y ninguna de las ocho pruebas de causas especiales se activa. El rango móvil más grande, 0.012 mm, queda abajo de su límite superior de 3.267 × 0.0049474 = 0.0162 mm. Veinte puntos son poca historia, pero no hay evidencia de inestabilidad.

**Paso 3, juzgar la capacidad.** Con la σ̂ dentro de 0.0043860 mm:

```formula
Cp = (LSE − LIE) / 6σ̂ = 0.030 / 0.026316 = 1.14
Cpk = mín(LSE − x̄, x̄ − LIE) / 3σ̂ = mín(0.01295, 0.01705) / 0.013158 = 0.98
```

Con la desviación estándar total, 0.00467 mm, Pp = 1.07 y Ppk = 0.92. Cpk es menor que Cp porque la media está 0.002 mm arriba del nominal, más cerca del límite superior. Centrar el proceso subiría Cpk hacia 1.14 sin ningún otro cambio.

**Paso 4, cuestionar el instrumento.** Si la repetibilidad propia del instrumento fuera σ = 0.002 mm, explicaría (0.002 / 0.0043860)² = 21% de la varianza observada, y los pasadores mismos variarían con σ ≈ 0.0039 mm. Un [estudio R&R](learn:gage-rr-crossed) le diría al ingeniero si una mejor medición, por sí sola, subiría los índices.

**Paso 5, probar la corrección.** Después de corregir el offset, una muestra nueva mostraría si la media se movió hacia 12.000 mm, con una [prueba t de 1 muestra](learn:one-sample-t-test) contra el nominal y un [intervalo de confianza](learn:confidence-intervals-explained) para la media nueva.

Cinco herramientas, un conjunto de datos corto y un plan claro: centrar el proceso, revisar el instrumento y confirmar con datos.

## Herramientas de apoyo que vale la pena conocer

- [Diagrama de Pareto](learn:pareto-chart): ordena tipos de defecto o causas de paro, para atacar primero lo más grande.
- [Diagrama de causa y efecto](learn:cause-and-effect-diagram): organiza las causas posibles antes de juntar datos.
- [Prueba de normalidad](learn:normality-test) y [gráfica de probabilidad](learn:probability-plot): revisan la forma que suponen la capacidad y muchas pruebas.
- [Intervalos de tolerancia](learn:tolerance-intervals): un rango que cubre una proporción dada de las piezas individuales, no solo la media.
- La [distribución normal](learn:normal-distribution-explained): el modelo detrás de los límites de control, la capacidad y las partes por millón.
- Herramientas de datos como [apilar columnas](learn:stack-columns) y la [calculadora](learn:calculator): ponen los datos en el formato que necesita un análisis.

## Preguntas frecuentes

### ¿Qué estadística debe aprender primero un ingeniero?

Estadísticas descriptivas, gráficas de control y capacidad, en ese orden. Responden las preguntas más comunes en producción y enseñan las ideas sobre las que se construye todo lo demás: centro, dispersión y la diferencia entre variación rutinaria y variación inusual.

### ¿Necesito muchos datos?

Menos de lo que muchos creen, pero suficientes para la pregunta. De veinte a veinticinco subgrupos o valores individuales dan límites de control utilizables. Comparar dos ajustes puede requerir solo diez piezas de cada uno si la diferencia es grande frente al ruido. Ve [cuántas muestras](learn:how-many-samples) para el cálculo.

### ¿Por qué la desviación estándar de mi gráfica de control es distinta de la de mi resumen?

La gráfica de control usa la variación de corto plazo, dentro (aquí MR̄/1.128 = 0.00439 mm), mientras que el resumen usa todos los datos a la vez (0.00467 mm). Si el proceso se desplaza, el valor total es mayor. Esa diferencia es también la brecha entre Cpk y Ppk.

### ¿Un valor p pequeño prueba que mi cambio funcionó?

No. Dice que es poco probable que la diferencia sea solo azar. Si el cambio la causó depende de cómo se juntaron los datos, y si importa depende de su tamaño. Lee la [guía del valor p](learn:p-value-explained) y reporta un intervalo de confianza junto con la prueba.
