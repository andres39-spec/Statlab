---
title: ¿Qué prueba de hipótesis usar? Guía para ingenieros
description: Elige la prueba de hipótesis correcta con cuatro preguntas: qué comparas, cuántos grupos, si son pareados y el tipo de datos. Con ejemplo.
slug: que-prueba-de-hipotesis-usar
category: hypothesis-tests
tools:
related: hypothesis-testing-explained, paired-t-test, two-sample-t-test, one-way-anova, mann-whitney-test, cross-tabulation-chi-square
updated: 2026-12-02
---

La prueba de hipótesis correcta sale de cuatro preguntas: **qué tipo de datos** tienes (mediciones, resultados pasa/no pasa o conteos), **qué quieres comparar** (un promedio, la variación, una proporción), **cuántos grupos** hay (uno contra un objetivo, dos, o más) y **si las muestras son pareadas** (las mismas piezas medidas dos veces) o independientes. Por ejemplo, mediciones de dos grupos independientes comparadas por sus medias piden una prueba t de 2 muestras; las mismas piezas medidas de dos maneras piden una prueba t pareada. Equivocarse en la última pregunta es el error más común y más caro, como muestra el ejemplo resuelto más abajo.

## En palabras sencillas

Una prueba responde si una diferencia que ves en tus datos es real o podría ser simple suerte. Qué prueba usar sale de cuatro preguntas sencillas: qué tipo de datos tienes, mediciones, resultados de pasa o no pasa, o cuentas; qué quieres comparar, un promedio, la dispersión o una proporción; cuántos grupos hay; y si los mismos artículos se midieron dos veces. Cada combinación de respuestas apunta a una prueba, y la equivocada puede dar una respuesta equivocada.

## Las cuatro preguntas

**1. ¿Qué tipo de datos?**

- **Mediciones** en una escala continua: diámetro, peso, torque, temperatura.
- **Pasa/no pasa o categorías**: bueno o defectuoso, tipo de defecto, proveedor.
- **Conteos de eventos** en una cantidad de tiempo, de área o de producto: rayones por panel, alarmas por turno.

**2. ¿Qué quieres comparar?** Por lo general la media (¿el proceso está centrado?), pero muchas veces la variación (¿es más consistente?), una proporción (¿bajó la tasa de defectos?) o la distribución completa (¿es normal?).

**3. ¿Cuántos grupos?** Un grupo contra un objetivo o un valor declarado, dos grupos entre sí, o tres o más.

**4. ¿Pareados o independientes?** Los datos son **pareados** cuando cada valor de un grupo tiene una pareja natural en el otro: la misma pieza medida con dos instrumentos, el mismo operador antes y después de una capacitación, los lados izquierdo y derecho del mismo panel. Son **independientes** cuando los grupos son conjuntos separados de unidades, como piezas de la línea 1 y piezas de la línea 2.

## La tabla de decisión

**Mediciones (datos continuos)**

| Pregunta | Prueba usual | Si los datos están sesgados o tienen atípicos |
| --- | --- | --- |
| ¿La media está en el objetivo? | [t de 1 muestra](learn:one-sample-t-test) ([Z de 1 muestra](learn:one-sample-z-test) si se conoce σ) | [Prueba de los signos](learn:sign-test) o [Wilcoxon de 1 muestra](learn:wilcoxon-signed-rank-test) |
| ¿Dos grupos independientes difieren en la media? | [t de 2 muestras](learn:two-sample-t-test) | [Mann-Whitney](learn:mann-whitney-test) |
| ¿Las mediciones pareadas difieren? | [t pareada](learn:paired-t-test) | Wilcoxon de 1 muestra o prueba de los signos sobre las diferencias |
| ¿Tres o más grupos difieren en la media? | [ANOVA de un factor](learn:one-way-anova) | [Kruskal-Wallis](learn:kruskal-wallis) o [mediana de Mood](learn:moods-median-test) |
| ¿Varios tratamientos probados en los mismos bloques? | Arreglo de dos factores ([modelo lineal general](learn:general-linear-model)) | [Friedman](learn:friedman-test) |
| ¿La variación es distinta? | [1 varianza](learn:one-variance-test), [2 varianzas](learn:two-variances-test), [varianzas iguales](learn:test-for-equal-variances) | Métodos como el de Levene o el de Bonett, que no suponen normalidad |
| ¿Dos procesos son equivalentes dentro de un margen? | [Pruebas de equivalencia](learn:equivalence-test-two-sample) | |

**Resultados pasa/no pasa y categorías**

| Pregunta | Prueba |
| --- | --- |
| ¿La tasa de defectos es distinta de un objetivo o de lo declarado? | [1 proporción](learn:one-proportion-test) |
| ¿Dos grupos tienen tasas de defectos distintas? | [2 proporciones](learn:two-proportions-test) |
| ¿La tasa o el tipo de defecto se relaciona con la línea, el turno o el proveedor? | [Tabulación cruzada y chi-cuadrada](learn:cross-tabulation-chi-square) |
| ¿Los conteos por categoría coinciden con las proporciones esperadas? | [Bondad de ajuste de chi-cuadrada](learn:chi-square-goodness-of-fit-test) |

**Conteos de eventos**

| Pregunta | Prueba |
| --- | --- |
| ¿La tasa de eventos es distinta de un objetivo? | [Tasa de Poisson de 1 muestra](learn:one-sample-poisson-rate-test) |
| ¿Dos procesos tienen tasas de eventos distintas? | [Tasa de Poisson de 2 muestras](learn:two-sample-poisson-rate-test) |
| ¿Los conteos siguen una distribución de Poisson? | [Bondad de ajuste para Poisson](learn:poisson-goodness-of-fit-test) |

**Otras preguntas**

| Pregunta | Herramienta |
| --- | --- |
| ¿Los datos son normales? | [Prueba de normalidad](learn:normality-test) y [gráfica de probabilidad](learn:probability-plot) |
| ¿Un valor es atípico? | [Prueba de valores atípicos](learn:outlier-test) |
| ¿Dos mediciones están relacionadas? | [Correlación](learn:correlation), [regresión](learn:regression-analysis) |
| ¿La secuencia es aleatoria, o hay rachas y tendencias? | [Prueba de corridas](learn:runs-test) |

## Ejemplo resuelto: ¿pareados o independientes?

Un laboratorio quiere saber si un medidor de interiores nuevo (B) lee igual que el medidor de referencia (A). Un técnico mide las mismas ocho piezas con los dos instrumentos:

| Pieza | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Instrumento A (mm) | 10.12 | 10.31 | 9.87 | 10.05 | 10.44 | 9.96 | 10.23 | 10.18 |
| Instrumento B (mm) | 10.15 | 10.33 | 9.91 | 10.06 | 10.48 | 9.97 | 10.27 | 10.20 |
| B − A (mm) | 0.03 | 0.02 | 0.04 | 0.01 | 0.04 | 0.01 | 0.04 | 0.02 |

**La prueba equivocada: t de 2 muestras.** Tratar las columnas como dos grupos independientes compara las medias, 10.145 y 10.171 mm, contra la dispersión entre piezas, una desviación estándar de unos 0.19 mm en cada columna:

```chart
{"type": "boxplot", "title": "Las mismas ocho piezas medidas con dos instrumentos", "groups": [{"name": "Instrumento A", "values": [10.12, 10.31, 9.87, 10.05, 10.44, 9.96, 10.23, 10.18]}, {"name": "Instrumento B", "values": [10.15, 10.33, 9.91, 10.06, 10.48, 9.97, 10.27, 10.20]}], "yLabel": "Diámetro interior (mm)"}
```

Las cajas se traslapan casi por completo. La prueba t de 2 muestras de Welch da:

```formula
EE = √(0.18601²/8 + 0.19000²/8) = 0.09401 mm
t = (10.17125 − 10.145) / 0.09401 = 0.279,  gl ≈ 14.0,  p = 0.784
```

Sin evidencia de una diferencia: el intervalo de confianza de 95% para B − A va de −0.175 a +0.228 mm.

**La prueba correcta: t pareada.** Las piezas son las mismas en las dos columnas, así que la variación de pieza a pieza no es ruido en esta comparación; se cancela en las diferencias. El instrumento B lee más alto en las ocho piezas. La prueba t pareada trabaja solo con las diferencias:

```formula
d̄ = 0.02625 mm,  s_d = 0.013025 mm,  EE = 0.013025 / √8 = 0.004605 mm
t = 0.02625 / 0.004605 = 5.70,  gl = 7,  p = 0.00074
```

El intervalo de confianza de 95% para la diferencia media, con t(0.975, 7) = 2.3646, va de 0.0154 a 0.0371 mm. El instrumento B lee unos 0.026 mm de más, lo que importa si la tolerancia es de unas centésimas de milímetro.

Mismos datos, conclusiones opuestas. La prueba de 2 muestras enterró un desfase constante de 0.026 mm bajo 0.19 mm de variación entre piezas. El pareo es parte del diseño del estudio, así que la prueba tiene que seguirlo. Si mides las mismas unidades dos veces, usa una prueba pareada; ve [prueba t pareada](learn:paired-t-test) y, para comparar instrumentos en general, el [análisis del sistema de medición](learn:measurement-system-analysis-explained).

## ¿Paramétrica o no paramétrica?

Las pruebas t y el ANOVA comparan medias y suponen datos más o menos normales dentro de cada grupo. Son bastante robustos, sobre todo con grupos de tamaño parecido y más de 15 a 20 valores por grupo. Las pruebas no paramétricas como [Mann-Whitney](learn:mann-whitney-test) y [Kruskal-Wallis](learn:kruskal-wallis) trabajan con rangos, así que unos cuantos valores extremos o una forma sesgada les afectan menos, a cambio de algo de potencia cuando los datos de verdad son normales. Úsalas con muestras chicas y claramente sesgadas, con calificaciones ordinales como puntajes del 1 al 5, o con datos con atípicos que no puedes explicar. Una [prueba de normalidad](learn:normality-test) y una mirada a una [gráfica de caja](learn:boxplot) ayudan a decidir.

## Tres o más grupos: una prueba, no muchas

Con cuatro proveedores hay seis pares que comparar. Correr seis pruebas t separadas con α = 0.05 sube la probabilidad de al menos una falsa alarma a cerca de 1 − 0.95⁶ = 26% (la cifra exacta depende de cómo se traslapan las comparaciones). Un [ANOVA de un factor](learn:one-way-anova) pregunta primero, en una sola prueba, si alguna de las medias difiere. Si encuentra una diferencia, los métodos de comparaciones múltiples muestran después qué pares difieren, manteniendo la tasa total de falsas alarmas en α.

## Comparar la variación

A los ingenieros muchas veces les importa más la consistencia que el promedio: un dispositivo de sujeción nuevo que mantiene la media pero reduce la dispersión a la mitad es una mejora real. Las pruebas de medias no lo ven. Usa la [prueba de 2 varianzas](learn:two-variances-test) para dos grupos o la [prueba de varianzas iguales](learn:test-for-equal-variances) para más. Las pruebas de varianza que suponen normalidad, como la prueba F, son muy sensibles a datos no normales, así que prefiere métodos que no la suponen, como el de Levene o el de Bonett.

## Mostrar que dos cosas son iguales

Una prueba no significativa no muestra que un proveedor nuevo o una máquina nueva sea equivalente a la anterior; puede querer decir solo que hubo pocos datos. Para afirmar que son iguales, define qué tan grande tendría que ser una diferencia para importar y usa una [prueba de equivalencia](learn:equivalence-test-two-sample), que prueba si la diferencia está dentro de ese margen.

## Antes de elegir cualquier prueba

- **Escribe la pregunta y la decisión** que apoya, antes de juntar datos.
- **Decide la diferencia más chica que importa** y elige el tamaño de muestra para ella; ve [cuántas muestras](learn:how-many-samples).
- **Planea la recolección de datos** para que coincida con la prueba: parea cuando puedas, aleatoriza el orden, registra lo que podría confundir la comparación.
- **Mira los datos** antes de probar, con una [gráfica de caja](learn:boxplot) o una [gráfica de valores individuales](learn:individual-value-plot).
- **Reporta el tamaño del efecto** con un [intervalo de confianza](learn:confidence-intervals-explained), no solo el [valor p](learn:p-value-explained).

## Preguntas frecuentes

### ¿Cuándo uso una prueba Z en lugar de una prueba t?

Solo cuando la desviación estándar del proceso se conoce por una historia larga y estable, en lugar de estimarse con la muestra. En la práctica σ casi siempre se estima, así que la prueba t es la opción usual. Con muestras grandes las dos dan casi la misma respuesta.

### ¿Uso la prueba t de 2 muestras combinada o la de Welch?

La de Welch, que no supone varianzas iguales, es la opción predeterminada más segura. Cuando las varianzas de verdad son iguales pierde muy poco; cuando no lo son, la versión combinada puede dar valores p engañosos, sobre todo con grupos de tamaños distintos.

### ¿Y si mis datos son mediciones de antes y después en piezas distintas?

Entonces son independientes, no pareados, aunque los tiempos coincidan. El pareo exige la misma unidad, o una pareja hecha a propósito, en las dos condiciones. Usa una prueba de 2 muestras, o mejor, rediseña el estudio para medir las mismas piezas antes y después si el cambio lo permite.

### ¿Qué prueba uso para datos pasa/no pasa de tres turnos?

Una [tabulación cruzada con prueba de chi-cuadrada](learn:cross-tabulation-chi-square), con el turno en un sentido y pasa/no pasa en el otro. Si algunas celdas tienen conteos esperados muy chicos, usa en su lugar la prueba exacta de Fisher.
