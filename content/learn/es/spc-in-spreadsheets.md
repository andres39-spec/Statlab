---
title: Gráficas de control en hoja de cálculo: errores y cómo evitarlos
description: Los errores que hacen que las gráficas de control hechas en hoja de cálculo no detecten señales reales, desde límites con la desviación global hasta fórmulas que se mueven.
slug: graficas-de-control-en-hoja-de-calculo
category: spc
tools:
related: i-mr-chart, control-charts-explained, special-cause-tests, xbar-r-chart, spc-implementation-guide
updated: 2026-12-02
---

**Puedes hacer una gráfica de control correcta en una hoja de cálculo, pero la mayoría de las gráficas caseras tienen al menos uno de unos cuantos errores que les impiden detectar señales reales.** El más dañino es calcular los límites con la desviación estándar de todos los datos, lo que deja los límites demasiado anchos siempre que el proceso se haya desplazado. Otros son usar los límites de especificación como límites de control, fórmulas cuyos límites se mueven cada vez que se agrega un renglón, constantes equivocadas, datos ordenados y la falta de pruebas de corridas. Este artículo muestra cada error y la fórmula correcta, con un ejemplo resuelto en el que los límites equivocados esconden un desplazamiento que los correctos sí detectan.

## En palabras sencillas

Una gráfica que sigue un proceso en el tiempo, con líneas que marcan el rango donde suele quedarse de forma ordinaria, se puede construir en cualquier hoja de cálculo. Pero las gráficas hechas en casa a menudo esconden unos cuantos errores fáciles que dejan pasar cambios reales sin que nadie los note, como un detector de humo con la pila mal puesta. El peor es calcular las líneas a partir de la dispersión de todos los datos juntos, lo que las deja demasiado abiertas cada vez que el proceso se ha corrido. Este artículo muestra cada error, cómo detectarlo y cómo corregirlo.

## Error 1: límites con la desviación estándar global

La gráfica más común en hoja de cálculo pone los límites en el promedio más y menos tres veces la DESVEST de toda la columna. Parece razonable, y es incorrecto para una gráfica de control.

Los límites de control deben basarse en la variación de **corto plazo**: los rangos móviles entre valores consecutivos en una gráfica de individuos, o los rangos o desviaciones estándar dentro de los subgrupos en una gráfica Xbarra. La desviación estándar de toda la columna incluye cada desplazamiento, deriva y causa especial de los datos. Cuanto más se movió el proceso, más anchos quedan los límites, hasta que la gráfica no puede ver el movimiento que los infló.

### Ejemplo: peso de recubrimiento por bobina

Una línea de recubrimiento de bobinas toma una muestra por bobina y registra el peso del recubrimiento en g/m². A partir de la bobina 13 se usó un lote nuevo de solución de recubrimiento. Estas son 24 bobinas, en orden de tiempo:

| Bobinas | Peso de recubrimiento (g/m²) |
| --- | --- |
| 1 a 12 | 48.9, 49.7, 49.7, 49.8, 51.1, 50.1, 50.4, 50.0, 49.1, 50.2, 50.7, 50.1 |
| 13 a 24 | 53.5, 52.8, 55.6, 53.2, 53.2, 52.7, 54.3, 54.1, 53.2, 53.8, 54.2, 53.6 |

La media de los 24 valores es 51.83 g/m². Ahora compara las dos formas de fijar los límites.

**Incorrecto: desviación estándar global.** La DESVEST de la columna es 2.014 g/m². Los límites son 51.83 ± 3 × 2.014, es decir, **de 45.79 a 57.88 g/m²**. Todas las bobinas quedan holgadamente dentro.

```chart
{"type": "control", "title": "Peso de recubrimiento con límites de la desviación estándar global (incorrecto)", "y": [48.9, 49.7, 49.7, 49.8, 51.1, 50.1, 50.4, 50.0, 49.1, 50.2, 50.7, 50.1, 53.5, 52.8, 55.6, 53.2, 53.2, 52.7, 54.3, 54.1, 53.2, 53.8, 54.2, 53.6], "center": 51.83, "ucl": 57.88, "lcl": 45.79, "xLabel": "Bobina", "yLabel": "Peso de recubrimiento (g/m²)"}
```

**Correcto: rango móvil promedio.** Los 23 rangos móviles (las diferencias absolutas entre bobinas consecutivas) suman 21.1, así que MR̄ = 0.917 g/m² y σ̂ = MR̄ / 1.128 = 0.813 g/m². Los límites son 51.83 ± 3 × 0.813, es decir, **de 49.39 a 54.27 g/m²**.

```chart
{"type": "control", "title": "Peso de recubrimiento con límites del rango móvil promedio (correcto)", "y": [48.9, 49.7, 49.7, 49.8, 51.1, 50.1, 50.4, 50.0, 49.1, 50.2, 50.7, 50.1, 53.5, 52.8, 55.6, 53.2, 53.2, 52.7, 54.3, 54.1, 53.2, 53.8, 54.2, 53.6], "center": 51.83, "ucl": 54.27, "lcl": 49.39, "xLabel": "Bobina", "yLabel": "Peso de recubrimiento (g/m²)"}
```

Ahora las bobinas 1 y 9 están abajo del límite inferior, y las bobinas 15 y 19 arriba del superior. La gráfica dice con claridad que el proceso trabajó en dos niveles distintos. Dentro de cada mitad el proceso es bastante consistente: las primeras 12 bobinas promedian 49.98 g/m² con una desviación estándar de 0.61, las últimas 12 promedian 53.68 con 0.80. La desviación estándar global de 2.01 es grande sobre todo por el salto entre las mitades, que es justo lo que la gráfica debería revelar.

La prueba de corridas de nueve puntos seguidos de un lado de la línea central (prueba 2 de las [pruebas de causas especiales](learn:special-cause-tests)) también detectaría este desplazamiento, en la bobina 9. Pero la mayoría de las gráficas en hoja de cálculo solo revisan los puntos fuera de los límites, así que con los límites equivocados no queda nada que ver.

### Las fórmulas correctas

Para una [gráfica I-MR](learn:i-mr-chart) con los datos en B2:B25 (el renglón 1 tiene el encabezado):

| Celda | Fórmula | Qué es |
| --- | --- | --- |
| C3, copiada hacia abajo hasta C25 | =ABS(B3-B2) | Rango móvil |
| F1 | =PROMEDIO($B$2:$B$25) | Línea central |
| F2 | =PROMEDIO($C$3:$C$25) | MR̄ |
| F3 | =F1+3*F2/1.128 | Límite de control superior |
| F4 | =F1-3*F2/1.128 | Límite de control inferior |
| F5 | =3.267*F2 | Límite superior de la gráfica de rango móvil |

Para una [gráfica Xbarra-R](learn:xbar-r-chart), calcula la media y el rango de cada subgrupo en su renglón y después usa x̄̄ ± A₂R̄ para la gráfica Xbarra y de D₃R̄ a D₄R̄ para la gráfica de rangos, con las constantes de tu tamaño de subgrupo (A₂ = 0.577, D₃ = 0, D₄ = 2.114 para subgrupos de 5).

## Error 2: límites de especificación en la gráfica

Dibujar la tolerancia como "límites" convierte una gráfica de control en un registro de inspección. Solo puede decirte que una pieza falló, no que el proceso cambió cuando las piezas todavía eran buenas. Los límites de especificación van en un [análisis de capacidad](learn:process-capability-explained); los límites de control salen de los datos. Si quieres que la tolerancia se vea, muéstrala en un histograma junto a la gráfica, nunca en una gráfica de promedios de subgrupo.

## Error 3: límites que se mueven con cada renglón nuevo

Una fórmula como =PROMEDIO(B:B), o un rango que crece solo, recalcula los límites cada vez que se agrega un valor. Una deriva gradual arrastra entonces la línea central y ensancha los límites conforme ocurre, y nunca da señal. Calcula los límites con un rango base fijo (con referencias absolutas como $B$2:$B$25) y grafica los datos nuevos contra esos límites **congelados**. Recalcula solo después de un cambio deliberado del proceso, como se describe en la [guía de implementación](learn:spc-implementation-guide).

## Error 4: constantes equivocadas y descuidos en la fórmula

Errores pequeños en la fórmula cambian mucho los límites:

- Olvidar dividir MR̄ entre 1.128, lo que deja los límites 13% demasiado anchos.
- Usar 2.66 (es decir, 3 / 1.128) y además dividir entre 1.128.
- Usar las constantes de otro tamaño de subgrupo. A₂ es 0.729 para subgrupos de 4 y 0.577 para subgrupos de 5.
- Usar una sola constante para subgrupos de tamaños distintos. Si algunos subgrupos están incompletos, cada uno necesita sus propios límites, o usa una [gráfica Xbarra-S](learn:xbar-s-chart).
- Usar la desviación estándar muestral dentro de los subgrupos sin la corrección c₄ cuando el método la pide.

Una protección sencilla: antes de confiar en una plantilla, pasa por ella un ejemplo publicado y revisa que obtengas los mismos límites. Los datos de peso de recubrimiento de arriba son una buena prueba para una plantilla I-MR.

## Error 5: datos que perdieron su orden de tiempo

Una gráfica de control solo funciona con los datos en el orden en que se produjeron. Ordenar la columna (por ejemplo, para encontrar el valor más grande) destruye los rangos móviles y las corridas. Filtrar renglones, pegar datos de dos máquinas en una columna, o capturar los resultados en el orden en que se midieron y no en el que se produjeron tiene el mismo efecto. Conserva una marca de tiempo o un número de secuencia en cada renglón, y mantén los flujos separados (máquinas, cavidades, turnos si difieren) en columnas o gráficas distintas.

## Error 6: celdas vacías, texto y ceros

Las hojas de cálculo tratan los datos faltantes de forma distinta según la función. PROMEDIO puede ignorar una celda vacía, pero en una resta cuenta como cero, lo que crea un rango móvil enorme. Un valor capturado con coma como separador decimal puede guardarse como texto y quedar fuera sin aviso. Compara el conteo de valores numéricos con el número de renglones y maneja los faltantes de forma explícita: deja vacío el rango móvil a ambos lados de un valor faltante.

## Error 7: sin pruebas de corridas

Un formato condicional que colorea los puntos fuera de los límites solo implementa la prueba 1. Los desplazamientos de una o dos desviaciones estándar, como el del ejemplo, se detectan mucho antes con las pruebas 2, 5 y 6. Escribir esas reglas con fórmulas de hoja de cálculo es posible pero propenso a errores; si lo haces, pruébalo con datos cuya respuesta conozcas, como los ejemplos pequeños de las [pruebas de causas especiales](learn:special-cause-tests).

## Cuándo basta una hoja de cálculo

Una hoja de cálculo sirve para unas cuantas gráficas que mantiene una sola persona, con una plantilla revisada contra un ejemplo conocido y límites congelados. Se vuelve frágil cuando muchas personas la editan, cuando las gráficas se multiplican o cuando necesitas pruebas de corridas, tamaños de subgrupo variables o gráficas de atributos. Una buena herramienta estadística debe calcular los límites de la forma estándar, conservar el orden de tiempo de los datos, aplicar las pruebas que elijas y mostrar qué prueba se activó en qué punto.

## Preguntas frecuentes

### ¿Debo usar DESVEST.M o DESVEST.P para los límites de control?

Ninguna, para los límites en sí. Los límites de control de una gráfica de individuos usan el rango móvil promedio dividido entre 1.128; las gráficas Xbarra usan el rango promedio o la desviación estándar promedio de los subgrupos. DESVEST.M, la desviación estándar muestral, es la correcta para la desviación estándar global en un análisis de capacidad (Pp y Ppk).

### ¿Puedo usar la desviación estándar global si mi proceso es estable?

Si el proceso realmente es estable, las dos estimaciones se parecen, así que los límites serían similares. Pero no sabes que el proceso es estable hasta que te lo dice la gráfica construida con la variación de corto plazo. Usar la desviación estándar global da la respuesta por supuesta.

### ¿Por qué mi gráfica en hoja de cálculo nunca muestra puntos fuera de control?

Las razones más probables son límites basados en la desviación estándar global, límites que se recalculan con cada renglón nuevo o subgrupos que mezclan varios flujos e inflan los rangos. Revisa las tres en ese orden.

### ¿Es correcta la constante 2.66 para gráficas de individuos?

Sí. Los límites son x̄ ± 3 × MR̄ / 1.128, y 3 / 1.128 = 2.66, así que x̄ ± 2.66 × MR̄ da el mismo resultado. Solo no vuelvas a dividir entre 1.128.
