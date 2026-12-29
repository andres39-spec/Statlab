---
title: Gráfica Xbarra: límites de control para medias de subgrupos
description: Cómo la gráfica Xbarra vigila la media del proceso, cómo se estima σ con la desviación estándar combinada y un ejemplo donde una racha de 9 marca un corrimiento.
slug: grafica-xbarra
category: control-charts
tools: stat.control-charts.subgroups.xbar
related: xbar-r-chart, xbar-s-chart, special-cause-tests, common-vs-special-cause-variation, control-charts-explained
updated: 2026-12-02
---

Una **gráfica Xbarra** muestra la media de cada subgrupo de mediciones a lo largo del tiempo, con una línea central y límites de control a tres errores estándar de distancia. Responde una sola pregunta: ¿se movió el promedio del proceso? Es la mitad superior de las gráficas [Xbarra-R](learn:xbar-r-chart) y [Xbarra-S](learn:xbar-s-chart), y se usa sola cuando quieres vigilar el centro y atender la dispersión de otra forma.

## En palabras sencillas

En lugar de graficar cada pieza, esta gráfica grafica el promedio de un grupo pequeño de piezas medidas juntas, un punto por grupo, a lo largo del tiempo. Una línea central muestra el promedio de costumbre, y dos líneas arriba y abajo muestran el rango ordinario que esos promedios mantienen cuando nada ha cambiado. Responde una sola pregunta: ¿se movió el promedio del proceso? Es como revisar la velocidad promedio de cada vuelta en lugar de cada segundo de un viaje: las subidas y bajadas chicas se cancelan, así que un cambio real de ritmo resalta.

## Cuándo usarla

- Mides una característica continua en subgrupos racionales (2 o más valores tomados juntos) y lo que más te preocupa es la media del proceso: desgaste de herramienta, cambios de ajuste, lotes de material.
- La dispersión dentro de los subgrupos lleva mucho tiempo estable, o ya la vigilas en una [gráfica R](learn:r-chart) o una [gráfica S](learn:s-chart) aparte.
- Quieres la gráfica más sensible a corrimientos sostenidos de la media con subgrupos pequeños.

Si nunca has revisado la dispersión, empieza mejor con una [gráfica Xbarra-R](learn:xbar-r-chart): los límites de Xbarra solo son tan buenos como la σ que los sostiene. Para un valor a la vez, usa la [gráfica de individuos](learn:individuals-chart).

## Cómo funciona

Reúne m subgrupos de n valores. Calcula la media x̄ᵢ de cada subgrupo y la gran media x̄̄. Los límites son

```formula
LCS = x̄̄ + 3σ̂/√n    LC = x̄̄    LCI = x̄̄ − 3σ̂/√n
```

donde σ̂ es la desviación estándar dentro de los subgrupos. Hay tres estimaciones comunes: R̄/d₂, s̄/c₄ o la **desviación estándar combinada**, que es la que usa este artículo. Combina las varianzas de los subgrupos, ponderadas por sus grados de libertad:

```formula
sₚ = √( Σ (nᵢ − 1)sᵢ² / Σ (nᵢ − 1) )
σ̂ = sₚ / c₄(d + 1),   d = Σ (nᵢ − 1)
```

El factor c₄ elimina el pequeño sesgo de sₚ; con 20 subgrupos cambia σ̂ en menos de 1%. La desviación estándar combinada usa todos los valores y maneja con naturalidad subgrupos de tamaños distintos, por eso también es la σ dentro de los subgrupos habitual en el [análisis de capacidad](learn:capability-analysis-normal).

Como las medias de los subgrupos tienen una distribución casi normal, aplican las ocho [pruebas de causas especiales](learn:special-cause-tests). Las zonas miden 1σ̂/√n de ancho.

## Ejemplo

Una prensa engarza terminales en cables para un arnés automotriz. La altura de engarce objetivo es 1.850 mm. Cada hora, un técnico mide 4 engarces. Las primeras 20 horas forman la base; los dos primeros subgrupos fueron 1.861, 1.858, 1.856, 1.850 y 1.864, 1.874, 1.850, 1.854 mm.

Con los 20 subgrupos de la base:

- Gran media x̄̄ = 1.8508 mm.
- Desviación estándar combinada sₚ = 0.01265 mm con d = 20 × 3 = 60 grados de libertad; c₄(61) = 0.9958, así que σ̂ = 0.01271 mm.
- 3σ̂/√4 = 0.0191 mm, así que LCS = 1.8699 mm y LCI = 1.8317 mm.

Los límites se quedan fijos mientras sigue la producción. Los subgrupos 21 a 30 tuvieron estas medias (mm):

| 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1.8575 | 1.8545 | 1.8558 | 1.8600 | 1.8565 | 1.8553 | 1.8590 | 1.8548 | 1.8610 | 1.8460 |

```chart
{"type": "control", "title": "Gráfica Xbarra de la altura de engarce", "y": [1.8563, 1.8605, 1.847, 1.8508, 1.8522, 1.8465, 1.8438, 1.8543, 1.8465, 1.848, 1.8498, 1.8568, 1.855, 1.851, 1.8565, 1.8407, 1.846, 1.857, 1.8585, 1.839, 1.8575, 1.8545, 1.8558, 1.86, 1.8565, 1.8553, 1.859, 1.8548, 1.861, 1.846], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2", null], "center": 1.8508, "ucl": 1.8699, "lcl": 1.8317, "xLabel": "Subgrupo", "yLabel": "Altura media de engarce (mm)"}
```

Ningún punto sale de los límites, pero los subgrupos 21 a 29 están todos arriba de la línea central. Son nueve seguidos del mismo lado, así que la prueba 2 da una señal en el subgrupo 29. El promedio de esos nueve subgrupos es 1.8572 mm, unos 0.006 mm arriba de x̄̄. El registro de materiales muestra que antes del subgrupo 21 se cargó un carrete nuevo de terminales, de otro lote del proveedor. Un corrimiento así en la altura de engarce cambia la fuerza de extracción, así que se aparta el carrete y se reajusta la prensa.

## Cómo interpretar los resultados

### En palabras sencillas

En las primeras 20 horas las alturas de engarzado promediaron 1.8508 mm, y los promedios de cuatro engarzados se quedaron entre 1.8317 y 1.8699 mm, el rango ordinario que marcan esas líneas. De la hora 21 a la 30 ningún punto salió de ese rango, pero de la hora 21 a la 29 todos quedaron arriba de la línea central, nueve seguidos del mismo lado, algo que un proceso estable rara vez haría por casualidad. Esos nueve promediaron unos 0.006 mm más, y la bitácora mostró que justo antes se cargó un carrete nuevo de terminales de otro lote del proveedor. Aparta el carrete, reajusta la prensa y conserva las mismas líneas para las horas que siguen.

### Los detalles

- **Puntos fuera de los límites** (prueba 1) indican un cambio grande y repentino en la media.
- **Rachas y tendencias** (pruebas 2, 3, 5 y 6) detectan corrimientos más pequeños y sostenidos que los puntos sueltos no muestran, como en este ejemplo.
- **Puntos pegados a la línea central** (prueba 7, 15 puntos dentro de 1σ) suelen indicar que los subgrupos mezclan dos fuentes, así que σ̂ es demasiado grande, o que los límites quedaron viejos después de una mejora.
- **Los límites describen medias de subgrupos**, no engarces sueltos. Los engarces individuales varían √4 = 2 veces más que las medias.

## Errores comunes

- **Ignorar la dispersión.** Si la variación dentro de los subgrupos crece, las medias pueden seguir viéndose tranquilas. Revisa la dispersión en una gráfica R o S al menos de vez en cuando.
- **Estimar σ con todos los valores juntos.** La desviación estándar total incluye los corrimientos entre subgrupos; ensancha los límites y esconde justo los corrimientos que la gráfica debe detectar.
- **Recalcular los límites con los datos nuevos.** Si los subgrupos 21 a 30 se hubieran sumado a la base, la línea central habría subido y la racha habría sido más difícil de ver.
- **Comparar las medias con la especificación.** Las especificaciones aplican a piezas sueltas; una media dentro de especificación puede esconder engarces fuera de ella.

## Preguntas frecuentes

### ¿Basta una gráfica Xbarra sin gráfica R o S?

Solo si tienes buenas razones para creer que la dispersión es estable. Casi siempre conviene graficar también la dispersión, porque un cambio en ella suele ser la primera señal de problemas y además vuelve incorrectos los límites de Xbarra.

### ¿Qué estimación de σ uso en la gráfica Xbarra?

Con subgrupos iguales de 2 a 9 valores, R̄/d₂, s̄/c₄ y la desviación estándar combinada dan resultados parecidos. La combinada es la más eficiente y maneja tamaños distintos; R̄/d₂ es la más fácil de revisar a mano.

### ¿Por qué la gráfica usa 3 errores estándar y no 3 desviaciones estándar?

Porque grafica medias. La media de n valores varía σ/√n, así que los límites quedan a 3σ/√n del centro. Usar 3σ haría los límites demasiado anchos.

### ¿Qué tamaño de muestra uso?

Cuatro o cinco valores por subgrupo es lo común. Los subgrupos más grandes hacen la gráfica más sensible a corrimientos pequeños, pero cuestan más mediciones; consulta [cuántas muestras necesitas](learn:how-many-samples).
