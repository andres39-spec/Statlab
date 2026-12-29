---
title: Las 8 pruebas de causas especiales en una gráfica de control
description: Las ocho pruebas estándar de causas especiales en una gráfica de control, cada una con una gráfica de ejemplo, lo que suele indicar y el costo en falsas alarmas.
slug: pruebas-de-causas-especiales
category: spc
tools:
related: control-charts-explained, common-vs-special-cause-variation, xbar-r-chart, i-mr-chart, choosing-a-control-chart
updated: 2026-12-02
---

**Las pruebas de causas especiales son ocho patrones que indican un cambio en el proceso aunque ningún punto haya cruzado un límite de control.** La prueba 1 es el conocido punto más allá de tres sigma. Las otras siete buscan corridas, tendencias, alternancias y agrupamientos que son muy poco probables en un proceso estable: nueve puntos seguidos de un lado de la línea central, seis subidas o seis bajadas seguidas, y así sucesivamente. Cada prueba adicional hace la gráfica más sensible a los cambios reales, y cada una también agrega falsas alarmas, así que conviene elegirlas a propósito.

## En palabras sencillas

Una gráfica de un proceso dibuja líneas que marcan cuánto varía de forma ordinaria. Un punto fuera de ellas es la alarma obvia, pero un cambio también puede aparecer como un patrón dentro de ellas: nueve puntos seguidos de un lado del centro, siete puntos seguidos, cada uno más alto que el anterior, puntos que zigzaguean arriba y abajo. Cada patrón es muy improbable en un proceso estable, como una moneda que cae águila nueve veces seguidas. Estas ocho pruebas atrapan esos patrones; cada una añade sensibilidad a los cambios reales, y también unas cuantas falsas alarmas más.

## Zonas en una gráfica de control

La mayoría de las pruebas se refieren a bandas medidas en desviaciones estándar (σ) desde la línea central. Aquí σ es la misma que está detrás de los límites, así que los límites de control quedan en ±3σ:

- dentro de ±1σ de la línea central (a menudo llamada zona C),
- entre 1σ y 2σ (zona B),
- entre 2σ y 3σ (zona A),
- más allá de 3σ, fuera de los límites de control.

Todos los ejemplos usan el mismo proceso: una llenadora que pone 250 mL en botellas. Según la producción anterior, la línea central es 250.0 mL y σ̂ = 0.5 mL, así que las bandas están en 249.5 y 250.5 mL (±1σ), 249.0 y 251.0 mL (±2σ), y los límites de control son 248.5 y 251.5 mL. Cada gráfica muestra una prueba que se activa y ninguna de las demás. El punto donde la prueba se activa es el último punto del patrón.

## Prueba 1: un punto a más de 3σ de la línea central

La regla básica de Shewhart. Un punto fuera de un límite de control ocurre por azar solo alrededor del 0.27% de las veces en un proceso estable con datos normales.

```chart
{"type": "control", "title": "Prueba 1: un punto arriba del límite superior", "y": [250.2, 249.7, 250.4, 249.9, 250.1, 249.4, 250.3, 250.0, 249.8, 251.8, 250.2, 249.6, 250.1, 250.4, 249.9], "flags": [null, null, null, null, null, null, null, null, null, "1", null, null, null, null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Muestra", "yLabel": "Volumen de llenado (mL)"}
```

La botella 10, con 251.8 mL, está arriba del límite superior de 251.5 mL. Causas típicas: un evento repentino y grande, como una boquilla que se trabó, un ajuste equivocado después de un cambio de modelo, otro material o un error de medición o de captura.

## Prueba 2: nueve puntos seguidos del mismo lado de la línea central

```chart
{"type": "control", "title": "Prueba 2: nueve puntos seguidos arriba de la línea central", "y": [249.6, 250.3, 249.8, 249.4, 250.2, 249.7, 250.3, 250.1, 250.4, 250.2, 250.4, 250.6, 250.3, 250.2, 250.4], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2"], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Muestra", "yLabel": "Volumen de llenado (mL)"}
```

Los puntos 7 a 15 están todos arriba de 250.0 mL, y la prueba se activa en el punto 15. Ninguno está lejos del centro, pero en un proceso estable cada punto tiene 50% de probabilidad de caer de cualquier lado, así que nueve seguidos de un lado dado tienen una probabilidad de 0.5⁹ ≈ 0.2%, o alrededor de 0.4% contando ambos lados. Causas típicas: un desplazamiento sostenido de la media por un lote nuevo de material, un ajuste cambiado, otro operador o un instrumento nuevo.

## Prueba 3: seis puntos seguidos, cada uno subiendo o cada uno bajando

```chart
{"type": "control", "title": "Prueba 3: seis subidas seguidas", "y": [250.3, 249.7, 250.1, 249.8, 250.4, 249.9, 249.4, 249.6, 249.9, 250.2, 250.6, 250.9, 251.1, 250.4, 250.1], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, "3", null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Muestra", "yLabel": "Volumen de llenado (mL)"}
```

Los puntos 7 a 13 suben sin parar de 249.4 a 251.1 mL. Cada uno de los puntos 8 a 13 es más alto que el anterior, seis subidas seguidas, así que la prueba se activa en el punto 13: la racha abarca siete puntos. Causas típicas: una tendencia por desgaste de herramienta, calentamiento, un filtro que se tapa o un baño que pierde concentración. El patrón se refiere a la dirección, no a la posición, así que puede activarse con todos los puntos cerca del centro.

## Prueba 4: catorce puntos seguidos alternando arriba y abajo

```chart
{"type": "control", "title": "Prueba 4: catorce puntos seguidos alternando", "y": [250.2, 249.6, 250.3, 249.8, 250.4, 249.4, 250.1, 249.7, 250.6, 249.9, 250.3, 249.4, 250.2, 249.8, 250.4, 250.1, 249.7], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, "4", "4", null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Muestra", "yLabel": "Volumen de llenado (mL)"}
```

Del punto 1 al 16, cada punto va en sentido contrario al anterior: baja, sube, baja, sube. La prueba se activa en el punto 15, cuyo paso es el decimocuarto alternado seguido, y sigue activa hasta el punto 16; el punto 17 rompe la alternancia. Causas típicas: dos fuentes que se alternan, como dos cabezales de llenado o dos operadores muestreados por turnos, o un operador que ajusta después de cada muestra (sobreajuste).

## Prueba 5: dos de tres puntos a más de 2σ de la línea central, del mismo lado

```chart
{"type": "control", "title": "Prueba 5: dos de tres puntos más allá de 2 sigma", "y": [250.1, 249.7, 250.3, 249.9, 249.6, 250.2, 250.0, 251.1, 250.4, 251.2, 250.3, 249.8, 250.1, 249.9, 250.2], "flags": [null, null, null, null, null, null, null, null, null, "5", null, null, null, null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Muestra", "yLabel": "Volumen de llenado (mL)"}
```

Los puntos 8 (251.1 mL) y 10 (251.2 mL) están ambos arriba de 251.0 mL, la línea de 2σ, dentro de una ventana de tres puntos. La prueba se activa en el punto 10. Ninguno de los dos está fuera de los límites de control. Causas típicas: un desplazamiento moderado de la media, detectado antes de que produzca un punto más allá de 3σ.

## Prueba 6: cuatro de cinco puntos a más de 1σ de la línea central, del mismo lado

```chart
{"type": "control", "title": "Prueba 6: cuatro de cinco puntos más allá de 1 sigma", "y": [249.8, 250.2, 249.6, 250.1, 249.9, 250.3, 250.6, 250.8, 250.3, 250.7, 250.9, 250.2, 249.9, 250.1, 249.7], "flags": [null, null, null, null, null, null, null, null, null, null, "6", null, null, null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Muestra", "yLabel": "Volumen de llenado (mL)"}
```

Los puntos 7, 8, 10 y 11 están arriba de 250.5 mL, la línea de 1σ, dentro de los cinco puntos del 7 al 11. La prueba se activa en el punto 11. Causas típicas: un desplazamiento pequeño de la media, de alrededor de una desviación estándar, que la prueba 1 tardaría muchos más puntos en detectar.

## Prueba 7: quince puntos seguidos dentro de 1σ de la línea central

```chart
{"type": "control", "title": "Prueba 7: quince puntos seguidos dentro de 1 sigma", "y": [250.6, 249.3, 250.8, 249.4, 250.3, 249.9, 250.1, 250.2, 249.8, 250.0, 250.3, 249.7, 250.1, 249.9, 250.2, 250.0, 249.8, 250.3, 250.1, 249.9], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "7", "7"], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Muestra", "yLabel": "Volumen de llenado (mL)"}
```

Del punto 5 al 19, todos los valores se quedan entre 249.5 y 250.5 mL, y la prueba se activa en el punto 19. Una variación tan pequeña parece buena noticia, pero en un proceso estable alrededor de un punto de cada tres cae fuera de ±1σ, así que quince seguidos dentro es inusual. Causas típicas: **estratificación**, cuando cada subgrupo mezcla varios flujos (cabezales, cavidades, husillos), lo que infla los rangos y deja los límites demasiado anchos; límites calculados con datos viejos, de antes de una mejora; o datos redondeados, editados o que en realidad no se midieron. Si el proceso de verdad mejoró, recalcula los límites.

## Prueba 8: ocho puntos seguidos a más de 1σ de la línea central, de cualquier lado

```chart
{"type": "control", "title": "Prueba 8: ocho puntos seguidos más allá de 1 sigma", "y": [250.1, 249.8, 250.7, 250.8, 249.2, 249.3, 250.6, 250.9, 249.4, 249.1, 250.2, 249.9, 250.3, 249.7], "flags": [null, null, null, null, null, null, null, null, null, "8", null, null, null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Muestra", "yLabel": "Volumen de llenado (mL)"}
```

Los puntos 3 a 10 evitan por completo la banda central: cada uno está arriba de 250.5 mL o abajo de 249.5 mL. La prueba se activa en el punto 10. Causas típicas: una **mezcla** de dos distribuciones, como dos cabezales de llenado con medias distintas muestreados por turnos, dos instrumentos, o un proceso que se mueve de un lado a otro por sobreajuste.

## El costo de más pruebas: las falsas alarmas

Cada prueba es una oportunidad de falsa alarma, así que usar las ocho hace que un proceso estable dé señales con más frecuencia. La tabla muestra la **longitud promedio de corrida (ARL)**: el número promedio de puntos hasta la primera señal. Sale de una simulación de 20,000 secuencias de datos normales con los límites conocidos exactamente. Sin desplazamiento, cada señal es una falsa alarma, y quieres un número alto. Con un desplazamiento de una desviación estándar en la media, lo quieres bajo.

| Pruebas usadas | ARL, proceso estable | ARL, media desplazada 1σ |
| --- | --- | --- |
| Solo la prueba 1 | unos 370 | unos 44 |
| Pruebas 1 y 2 | unos 220 | unos 17 |
| Pruebas 1, 2, 5 y 6 | unos 110 | unos 10 |
| Las ocho pruebas | unos 75 | unos 10 |

El primer renglón coincide con la teoría: la probabilidad de un punto más allá de ±3σ es 0.0027, y 1 / 0.0027 ≈ 370. Agregar las pruebas 2, 5 y 6 reduce el tiempo para detectar un desplazamiento de una sigma de unos 44 puntos a unos 10, a costa de alrededor del triple de falsas alarmas. Agregar las pruebas 3, 4, 7 y 8 no da ninguna ganancia adicional para un desplazamiento de la media, y las falsas alarmas vuelven a subir; esas pruebas están para detectar patrones específicos (tendencias, alternancias, estratificación, mezclas) cuando hay razones para esperarlos.

Las gráficas reales, con límites estimados, dan algo más de falsas alarmas que la tabla, porque los propios límites tienen cierto error.

## ¿Qué pruebas conviene usar?

- **Usa siempre la prueba 1.**
- **Agrega las pruebas 2, 5 y 6** cuando quieras un aviso más temprano de desplazamientos de la media y puedas investigar una falsa alarma más o menos cada cien puntos. Es una elección común en las gráficas [Xbarra](learn:xbar-r-chart) y de [individuos](learn:i-mr-chart).
- **Agrega la prueba 3** cuando la deriva por desgaste o calentamiento sea un riesgo conocido.
- **Usa las pruebas 4, 7 y 8** como diagnóstico, sobre todo al armar una gráfica, porque revelan problemas en la forma de los subgrupos.
- **Gráficas de dispersión y de atributos.** Las pruebas de zonas (5 a 8) suponen una distribución más o menos simétrica alrededor de la línea central, y los rangos, las desviaciones estándar y los conteos no la tienen. En las gráficas R, S, MR, [P](learn:p-chart) y [C](learn:c-chart) suele aplicarse la prueba 1, a veces con las pruebas 2 a 4.

Decide el conjunto de pruebas antes de ver los datos, escríbelo en el [plan de control](learn:control-plan) y mantenlo. Cambiar de pruebas hasta que algo dé señal, o hasta que nada la dé, anula el propósito.

## Preguntas frecuentes

### ¿Por qué la prueba 2 es de nueve puntos seguidos y no de siete u ocho?

Distintos conjuntos de reglas usan distintas longitudes de corrida. Algunas reglas antiguas usan 7 u 8 puntos seguidos; el conjunto que se usa aquí usa 9, que da menos falsas alarmas (0.5⁹ ≈ 0.2% por lado para cualquier corrida de nueve, contra 0.8% para una de siete). Elijas lo que elijas, úsalo de forma consistente.

### ¿Estas pruebas requieren datos con distribución normal?

Las tasas de falsas alarmas de la tabla suponen datos normales. Las gráficas de promedios de subgrupo se acercan a la normal en la mayoría de los procesos. Con valores individuales sesgados, las pruebas de zonas pueden activarse más de un lado; considera una transformación u otra gráfica.

### Una prueba se activó pero no encuentro la causa. ¿Ahora qué?

Registra la señal y lo que revisaste. Una falsa alarma es posible, sobre todo con muchas pruebas activas. Si la misma prueba se sigue activando sin causa aparente, revisa cómo se toman los datos y cómo se forman los subgrupos, y verifica el [sistema de medición](learn:measurement-system-analysis-explained).

### ¿Estas pruebas son las mismas que las reglas de Western Electric?

Vienen de la misma tradición. El manual de Western Electric de los años cincuenta introdujo reglas basadas en zonas para detectar patrones no aleatorios, y autores posteriores las ampliaron. Los conjuntos de reglas difieren en detalles como la longitud de corrida de la prueba 2, así que revisa qué conjunto usó un reporte antes de comparar resultados.
