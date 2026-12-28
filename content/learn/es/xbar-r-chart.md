---
title: Gráfica Xbarra-R: cómo hacerla e interpretarla
description: Qué muestra una gráfica Xbarra-R, cómo se calculan sus límites de control con A₂, D₃ y D₄, un ejemplo resuelto con 20 subgrupos y los errores que debes evitar.
slug: grafica-xbarra-r
category: control-charts
tools: stat.control-charts.subgroups.xbar-r
related: xbar-s-chart, i-mr-chart, control-charts-explained, special-cause-tests, choosing-a-control-chart, capability-analysis-normal
updated: 2026-12-02
---

Una **gráfica Xbarra-R** es un par de gráficas de control para mediciones tomadas en subgrupos pequeños, por ejemplo 5 piezas seguidas cada hora. La gráfica de arriba muestra la media de cada subgrupo (x̄) para vigilar dónde está centrado el proceso; la de abajo muestra el rango de cada subgrupo (R) para vigilar cuánto varía a corto plazo. Los puntos fuera de los límites de control, o los patrones inusuales, señalan una causa especial que vale la pena investigar.

## En palabras sencillas

Cuando las piezas se miden en grupos pequeños, digamos 5 seguidas cada hora, este par de gráficas vigila dos cosas a la vez. La gráfica de arriba grafica el promedio de cada grupo, para ver si el proceso se mantiene centrado. La de abajo grafica el rango de cada grupo, la diferencia entre su pieza más grande y la más chica, para ver si la dispersión de corto plazo se mantiene estable. Cada gráfica tiene líneas que muestran el rango ordinario que sus puntos mantienen cuando nada ha cambiado. Es como el tablero de un coche que muestra tu velocidad y qué tan movido va el camino: cualquiera de los dos puede avisarte, por razones distintas.

## Cuándo usarla

- Mides una característica continua (un diámetro, un peso, un torque) y puedes tomarla en subgrupos racionales: unas cuantas piezas hechas juntas, en las mismas condiciones.
- El tamaño de subgrupo es pequeño y constante, normalmente de 2 a 9. Cinco es la opción más común.
- Quieres saber si el proceso es estable antes de juzgar su [capacidad](learn:capability-analysis-normal), o quieres mantenerlo estable durante la producción.

Para subgrupos de 10 o más, el rango desperdicia información; usa la [gráfica Xbarra-S](learn:xbar-s-chart). Si solo obtienes un valor a la vez (un lote, una prueba al día), usa la [gráfica I-MR](learn:i-mr-chart). Si tienes dudas, consulta [qué gráfica de control usar](learn:choosing-a-control-chart).

## Cómo funciona

Reúne m subgrupos de n valores cada uno (al menos 20 a 25 subgrupos para los primeros límites). Para cada subgrupo calcula su media x̄ᵢ y su rango Rᵢ (el mayor menos el menor). Luego promédialos: x̄̄ es la gran media y R̄ el rango promedio.

La gráfica R va primero, porque los límites de x̄ dependen de R̄:

```formula
LCS_R = D₄R̄    LC_R = R̄    LCI_R = D₃R̄
```

La gráfica Xbarra:

```formula
LCS = x̄̄ + A₂R̄    LC = x̄̄    LCI = x̄̄ − A₂R̄
```

A₂, D₃ y D₄ son constantes que dependen solo del tamaño de subgrupo. Vienen de d₂, el rango esperado de n valores de una distribución normal con σ = 1, de modo que R̄/d₂ estima la desviación estándar dentro de los subgrupos σ y A₂ = 3/(d₂√n).

| n | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A₂ | 1.880 | 1.023 | 0.729 | 0.577 | 0.483 | 0.419 | 0.373 | 0.337 | 0.308 |
| D₃ | 0 | 0 | 0 | 0 | 0 | 0.076 | 0.136 | 0.184 | 0.223 |
| D₄ | 3.267 | 2.574 | 2.282 | 2.114 | 2.004 | 1.924 | 1.864 | 1.816 | 1.777 |
| d₂ | 1.128 | 1.693 | 2.059 | 2.326 | 2.534 | 2.704 | 2.847 | 2.970 | 3.078 |

En la gráfica Xbarra puedes aplicar las ocho [pruebas de causas especiales](learn:special-cause-tests). En la gráfica R aplica solo las pruebas 1 a 4: los rangos tienen una distribución asimétrica, así que las zonas de 1σ y 2σ no tienen las mismas probabilidades que en las medias.

Pruébalo: cambia el tamaño del subgrupo y mira qué tan pronto detecta la gráfica el mismo cambio de 1σ.

```demo
{"type": "xbar-subgroup", "title": "Los subgrupos más grandes detectan antes un cambio de 1σ", "mean": 25, "sigma": 0.01, "shift": 1, "unit": "mm", "xLabel": "Subgrupo", "yLabel": "Diámetro medio (mm)"}
```

## Ejemplo

Un torno CNC fabrica pernos de acero con un diámetro nominal de 8.000 mm. Cada hora el operador mide 5 pernos consecutivos. Después de 20 horas hay 100 diámetros en 20 subgrupos. Los primeros:

| Subgrupo | Diámetros (mm) | x̄ | R |
| --- | --- | --- | --- |
| 1 | 7.996, 7.999, 8.010, 8.004, 7.990 | 7.9998 | 0.020 |
| 2 | 8.000, 7.996, 8.001, 7.990, 8.001 | 7.9976 | 0.011 |
| 3 | 8.001, 8.009, 8.002, 8.003, 7.991 | 8.0012 | 0.018 |
| … | … | … | … |
| 14 | 8.014, 8.006, 8.019, 8.007, 8.004 | 8.0100 | 0.015 |

Con los 20 subgrupos, x̄̄ = 8.0002 mm y R̄ = 0.0149 mm. Con n = 5, A₂ = 0.577, D₃ = 0 y D₄ = 2.114:

- Gráfica R: LCS = 2.114 × 0.0149 = 0.0315 mm, LCI = 0.
- Gráfica Xbarra: LCS = 8.0002 + 0.577 × 0.0149 = 8.0088 mm; LCI = 8.0002 − 0.0086 = 7.9916 mm.
- σ̂ dentro de los subgrupos = 0.0149 / 2.326 = 0.0064 mm.

```chart
{"type": "control", "title": "Gráfica R del diámetro de los pernos", "y": [0.02, 0.011, 0.018, 0.025, 0.013, 0.018, 0.015, 0.012, 0.01, 0.016, 0.009, 0.016, 0.006, 0.015, 0.019, 0.017, 0.021, 0.015, 0.015, 0.007], "center": 0.0149, "ucl": 0.0315, "lcl": 0, "xLabel": "Subgrupo", "yLabel": "Rango (mm)"}
```

```chart
{"type": "control", "title": "Gráfica Xbarra del diámetro de los pernos", "y": [7.9998, 7.9976, 8.0012, 8.0006, 8.0004, 7.9952, 7.9994, 8.0, 7.9992, 8.0006, 7.9986, 8.0008, 8.0032, 8.01, 8.0026, 7.9958, 8.0016, 7.9966, 7.9984, 8.0024], "center": 8.0002, "ucl": 8.0088, "lcl": 7.9916, "xLabel": "Subgrupo", "yLabel": "Diámetro medio (mm)"}
```

La gráfica R está en control: la dispersión a corto plazo es estable. En la gráfica Xbarra, el subgrupo 14 (8.0100 mm) queda arriba del límite superior. La bitácora del operador muestra que justo antes de esa hora se cambió a mano la compensación de la herramienta. Con la causa conocida y corregida, quitas el subgrupo 14 y recalculas: x̄̄ = 7.9997 mm, R̄ = 0.01489 mm, y los límites de la gráfica Xbarra quedan de 7.9911 a 8.0083 mm. Esos son los límites para la producción futura.

## Cómo interpretar los resultados

### En palabras sencillas

Los rangos se quedaron dentro de su rango ordinario, así que la dispersión de corto plazo es estable y se puede confiar en las líneas de la gráfica de arriba. Arriba, el promedio de la hora 14, 8.0100 mm, queda sobre la línea superior de 8.0088 mm, y la bitácora muestra que justo antes se cambió a mano la compensación de la herramienta. Con esa causa conocida y corregida, la hora 14 sale de la base y las líneas quedan de 7.9911 a 8.0083 mm, las que hay que usar de ahora en adelante. Estas líneas describen lo que hace el proceso, no lo que permite el plano; si los pernos caben en su tolerancia es otra pregunta. Sigue graficando cada hora y actúa con el primer punto fuera de las nuevas líneas.

### Los detalles

- **Lee primero la gráfica R.** Si los rangos están fuera de control, los límites de la gráfica Xbarra no son confiables, porque se calculan con R̄.
- **Un punto fuera de los límites de Xbarra** indica que la media del proceso se movió en ese subgrupo. Busca qué cambió en ese momento: una herramienta, un ajuste, un lote de material, un operador.
- **Los patrones también cuentan.** Nueve medias seguidas del mismo lado de la línea central (prueba 2) indican un corrimiento sostenido aunque ningún punto salga de los límites.
- **Los límites de control no son límites de especificación.** Describen lo que hace el proceso, no lo que necesita el cliente. Un proceso estable puede producir piezas fuera de especificación; eso se responde con un [análisis de capacidad](learn:capability-analysis-normal).
- **Los límites de la gráfica Xbarra son para medias.** Las piezas individuales se dispersan unas √5 ≈ 2.2 veces más que las medias de los subgrupos.

## Errores comunes

- **Subgrupos que mezclan fuentes.** Tomar una pieza de cada uno de cinco husillos mete las diferencias entre husillos dentro de R̄. Los límites quedan demasiado anchos y la gráfica no ve corrimientos reales.
- **Recalcular los límites con cada punto.** Fija los límites con un periodo base estable y úsalos en adelante; recalcula solo después de un cambio deliberado en el proceso.
- **Quitar subgrupos fuera de control sin una causa.** Quita un punto solo cuando encontraste y corregiste su causa especial; si no, déjalo y sigue buscando.
- **Dibujar los límites de especificación en la gráfica Xbarra.** Las especificaciones aplican a piezas individuales, no a medias, así que compararlas con x̄ esconde piezas fuera de especificación.
- **Usar el rango con subgrupos grandes.** Con más de unos 9 valores por subgrupo, la [gráfica S](learn:s-chart) estima la dispersión con más eficiencia.

## Preguntas frecuentes

### ¿Cuántos subgrupos necesito para fijar los límites de control?

Al menos 20 a 25 subgrupos. Con menos, las estimaciones de x̄̄ y R̄ son burdas y los límites pueden moverse bastante al llegar más datos. Puedes empezar con límites preliminares calculados con menos subgrupos y revisarlos después.

### ¿Por qué el límite inferior de la gráfica R es cero?

Para subgrupos de 6 o menos, la fórmula R̄ − 3σ_R da un número negativo, y un rango no puede ser negativo, así que D₃ vale 0. Con esos tamaños, la gráfica R no puede señalar una baja en la dispersión con un punto bajo el límite; una racha larga bajo la línea central sí puede.

### ¿Qué diferencia hay entre una gráfica Xbarra-R y una Xbarra-S?

Las dos vigilan las medias de los subgrupos. La gráfica Xbarra-R mide la dispersión con el rango, que es fácil de calcular a mano y funciona bien con subgrupos pequeños. La [gráfica Xbarra-S](learn:xbar-s-chart) usa la desviación estándar, que aprovecha todos los valores y es mejor para subgrupos de 10 o más.

### ¿Puedo usar una gráfica Xbarra-R si mis datos no son normales?

Por lo general sí. Las medias de los subgrupos son casi normales aunque los valores individuales sean algo asimétricos, así que la gráfica Xbarra es robusta. La gráfica R es más sensible a una asimetría fuerte; si tus datos son muy asimétricos, revísalos con una [prueba de normalidad](learn:normality-test) y considera una transformación.
