---
title: Gráfica de control de aceptación: límites desde la especificación
description: Cómo la gráfica de control de aceptación fija límites con la especificación y un nivel de proceso aceptable para que un proceso capaz se desvíe sin riesgo.
slug: grafica-de-control-de-aceptacion
category: control-charts
tools: stat.control-charts.acceptance
related: xbar-chart, s-chart, pre-control, capability-analysis-normal, acceptance-sampling
updated: 2026-12-02
---

Una **gráfica de control de aceptación** muestra medias de subgrupos, como una [gráfica Xbarra](learn:xbar-chart), pero sus límites salen de la especificación y de cuánto producto no conforme estás dispuesto a aceptar, no solo de la dispersión del proceso. Sirve para procesos mucho más capaces de lo que pide la especificación y cuya media se espera que se mueva, como una herramienta que se desgasta de forma constante. La gráfica deja que la media se desplace dentro de una zona segura y da señal solo cuando se acerca tanto a un límite de especificación que la fracción fuera de especificación podría volverse inaceptable.

## En palabras sencillas

Algunos procesos son tan precisos que sus piezas caben dentro de la especificación con mucho espacio de sobra, pero su promedio se mueve a propósito, como una herramienta que se desgasta un poco cada hora. Una gráfica común pediría un ajuste cada vez que el promedio se mueve. Una gráfica de control de aceptación, que grafica los valores en el orden en que se tomaron, toma sus líneas de aviso de la especificación: deja que el promedio se pasee dentro de una zona segura y pide actuar solo cuando el promedio se acerca tanto a un límite que demasiadas piezas podrían quedar fuera. Tú eliges cuántas piezas malas puedes tolerar, y la gráfica se construye alrededor de esa decisión.

## Cuándo usarla

- El proceso es muy capaz: la dispersión dentro de los subgrupos es pequeña comparada con la tolerancia (Cp de alrededor de 1.67 o más).
- La media se desvía por razones conocidas que no vale la pena perseguir en cada subgrupo: desgaste de herramienta o de dado, acumulación lenta, diferencias de materia prima entre lotes.
- La pregunta que necesitas responder es "¿el producto sigue siendo aceptable?", no "¿cambió algo?".

Si quieres detectar cualquier cambio en el proceso, incluidas las derivas pequeñas, usa una [gráfica Xbarra](learn:xbar-chart) ordinaria: es la herramienta para mejorar el proceso. Para una revisión rápida en piso sin gráfica, el [precontrol](learn:pre-control) también fija sus zonas a partir de la especificación.

## Cómo funciona

Necesitas los límites de especificación LIE y LSE, la desviación estándar dentro de los subgrupos σ (de una [gráfica S](learn:s-chart) estable o de un estudio de capacidad), el tamaño de subgrupo n y tres decisiones:

- p₁, la fracción no conforme más allá de un límite que todavía es aceptable;
- α, el riesgo de dar señal cuando la media está en ese nivel aceptable;
- de manera opcional, p₂ y β, una fracción rechazable y el riesgo de no detectarla.

Escribe z(q) para el valor normal estándar con área de cola superior q, así que z(0.001) = 3.090. Los niveles de proceso aceptables (NPA) son lo más lejos que puede ir la media mientras la fracción más allá de cada límite se queda en p₁:

```formula
NPA superior = LSE − z(p₁) · σ
NPA inferior = LIE + z(p₁) · σ
```

Los límites de control de aceptación quedan más allá, con un margen para el error de muestreo:

```formula
LCS = NPA superior + z(α) · σ/√n
LCI = NPA inferior − z(α) · σ/√n
```

Si además defines un nivel de proceso rechazable, NPR superior = LSE − z(p₂) · σ, el tamaño de subgrupo que cumple los dos riesgos es

```formula
n = [ (z(α) + z(β)) / (z(p₁) − z(p₂)) ]²
```

redondeado hacia arriba. Como los límites dependen de σ, usa una [gráfica S](learn:s-chart) o R al mismo tiempo: si la dispersión crece, los límites de aceptación dejan de ser válidos.

Usa solo la prueba 1, una media más allá de un límite de control de aceptación. Se permite que la media se mueva, así que las rachas y tendencias dentro de los límites son de esperarse y las demás [pruebas de causas especiales](learn:special-cause-tests) no aplican.

## Ejemplo

Una máquina de cabeceado en frío forma las cabezas de remaches de acero. La especificación del diámetro de cabeza es 9.50 ± 0.20 mm, y la desviación estándar dentro de los subgrupos es 0.030 mm, así que Cp = 0.40 / 0.18 = 2.22. Conforme se desgasta el dado de cabeceado, el diámetro de la cabeza crece cerca de 0.01 mm por hora, así que después de cada cambio de dado el ajustador arranca el proceso cerca del lado bajo.

El equipo decidió que hasta 0.1% más allá de cualquiera de los límites es aceptable (p₁ = 0.001, α = 0.05) y 2% no lo es (p₂ = 0.02, β = 0.10):

- n = [(1.645 + 1.282) / (3.090 − 2.054)]² ≈ 7.97, así que 8 remaches por subgrupo cada hora.
- NPA superior = 9.70 − 3.090 × 0.030 = 9.6073 mm; NPA inferior = 9.30 + 0.0927 = 9.3927 mm.
- σ/√8 = 0.01061 mm, así que LCS = 9.6073 + 1.645 × 0.01061 = 9.6247 mm y LCI = 9.3753 mm.
- Comprobación: NPR superior = 9.70 − 2.054 × 0.030 = 9.6384 mm, y 9.6384 − 1.282 × 0.01061 = 9.6248 mm, el mismo límite.

Estadísticas › Gráficas de control › Gráfica de control de aceptación las calcula sin redondear los valores z: subgrupos de 8 (de 7.97158), NPA de 9.60729 y 9.39271 mm y LCS y LCI de 9.62474 y 9.37526 mm.

Medias de los subgrupos después de un cambio de dado (mm):

| Horas 1–6 | 7–12 | 13–18 | 19–23 |
| --- | --- | --- | --- |
| 9.426, 9.430, 9.425, 9.446, 9.476, 9.476 | 9.455, 9.461, 9.495, 9.500, 9.503, 9.516 | 9.512, 9.538, 9.566, 9.560, 9.575, 9.566 | 9.583, 9.582, 9.609, 9.615, 9.632 |

```chart
{"type": "control", "title": "Gráfica de control de aceptación del diámetro de cabeza del remache", "y": [9.426, 9.43, 9.425, 9.446, 9.476, 9.476, 9.455, 9.461, 9.495, 9.5, 9.503, 9.516, 9.512, 9.538, 9.566, 9.56, 9.575, 9.566, 9.583, 9.582, 9.609, 9.615, 9.632], "center": 9.5, "ucl": 9.625, "lcl": 9.375, "xLabel": "Subgrupo (hora)", "yLabel": "Diámetro medio de cabeza (mm)"}
```

La media de la hora 23, 9.632 mm, queda arriba del LCS, así que se cambió el dado. Hasta ese momento, los 23 subgrupos tuvieron una dispersión estable (s promedio = 0.030 mm), y el producto estaba bien dentro de la especificación: incluso en la hora 23, una media de 9.632 mm deja alrededor de 1.2% de las cabezas arriba de 9.70 mm. Una gráfica Xbarra ordinaria centrada en 9.50 mm, con límites de 9.50 ± 3 × 0.01061 = 9.468 a 9.532 mm, habría marcado 16 de los 23 subgrupos. Cada una de esas señales es real, porque el dado se está desgastando, pero actuar en todas significaría ajustar la máquina casi cada hora sin ganar nada en calidad.

## Cómo interpretar los resultados

### En palabras sencillas

Las cabezas de los remaches crecieron conforme se gastó el dado, de unos 9.43 mm después del cambio de dado a 9.632 mm en la hora 23. Ese último promedio cruzó la línea superior de la gráfica, así que se cambió el dado justo cuando cerca del 1.2% de las cabezas habría salido arriba del tamaño máximo permitido. Hasta entonces las cabezas estaban muy dentro de la especificación y la gráfica no dio avisos. Una gráfica común habría pedido un ajuste en 16 de las 23 horas, cada vez por un corrimiento real pero inofensivo.

### Los detalles

- **Una media más allá de un límite de control de aceptación** indica que el proceso puede estar en el nivel aceptable o más allá: ajusta, cambia la herramienta o reinicia.
- **Los puntos dentro de los límites** dicen que el producto es aceptable, no que el proceso sea estable. Una subida constante, como la del ejemplo, es normal en esta gráfica.
- **Primero la gráfica de dispersión.** Si la gráfica S o R da señal, σ cambió y hay que recalcular los límites de aceptación antes de confiar en ellos.
- **La distancia entre la media y el límite** te dice más o menos cuánto puedes seguir antes del siguiente ajuste.

## Errores comunes

- **Usarla en un proceso que no es capaz.** Cuando Cp está cerca de 1, los NPA se juntan hacia el centro y la gráfica deja poco o ningún margen.
- **Tomarla como evidencia de estabilidad.** Es una herramienta para aceptar producto de un proceso que se mueve, no para encontrar las causas de la variación.
- **Estimar σ con todos los datos juntos.** Una media que se desvía infla la desviación estándar total. Usa la σ dentro de los subgrupos.
- **Elegir α y p₁ sin conocer la tolerancia al riesgo del cliente.** Los límites valen tanto como los niveles aceptable y rechazable que los respaldan; acuérdalos primero.

## Preguntas frecuentes

### ¿En qué se diferencia de una gráfica Xbarra?

Una [gráfica Xbarra](learn:xbar-chart) pregunta si la media cambió respecto a su propia historia, así que sus límites salen de la dispersión del proceso. Una gráfica de control de aceptación pregunta si la media sigue en una región donde el producto es aceptable, así que sus límites también salen de la especificación.

### ¿Qué son el NPA y el NPR?

El nivel de proceso aceptable es lo más lejos que puede quedar la media de un límite de especificación mientras la fracción no conforme sigue siendo aceptable. El nivel de proceso rechazable es donde esa fracción se vuelve inaceptable. La gráfica está diseñada para rara vez dar señal en el NPA y casi siempre darla en el NPR.

### ¿Puedo usarla con especificaciones de un solo lado?

Sí. Usa solo el límite del lado que tiene especificación. Muchos procesos con desgaste necesitan un solo límite, porque la media se mueve en una sola dirección.

### ¿Qué relación tiene con el precontrol?

Los dos toman sus zonas de la especificación. El [precontrol](learn:pre-control) trabaja con piezas individuales, reglas sencillas de colores y sin σ; la gráfica de control de aceptación usa medias de subgrupos, una σ conocida y riesgos declarados.
