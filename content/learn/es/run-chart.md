---
title: Gráfica de corridas: cómo hacerla y probar las corridas
description: Cómo hacer una gráfica de corridas, contar corridas alrededor de la mediana y hacia arriba o abajo, y detectar agrupamientos, mezclas, tendencias y oscilación.
slug: grafica-de-corridas
category: quality-tools
tools: stat.quality.run-chart
related: i-mr-chart, runs-test, time-series-plot, control-charts-explained, common-vs-special-cause-variation, special-cause-tests
updated: 2026-12-03
---

Una **gráfica de corridas** muestra las mediciones en el orden en que se hicieron, con una línea central en la mediana. Es la forma más rápida de ver si un proceso se comporta igual a lo largo del tiempo. Dos conteos de corridas convierten la imagen en una prueba: te dicen si el patrón que ves (agrupamientos, mezclas, tendencias u oscilación) es más que casualidad. No necesita límites de control ni supone nada sobre la forma de la distribución.

## En palabras sencillas

Una gráfica de corridas es la imagen más simple de un proceso en el tiempo: las mediciones en el orden en que se hicieron, con una línea que pasa por el valor de en medio, el que tiene la mitad de los puntos arriba y la mitad abajo. Dos conteos rápidos de cómo se alinean los puntos te dicen si el patrón que ves, como un tramo largo de un lado o una subida constante, es más que la suerte del sorteo, así como demasiadas águilas seguidas te harían sospechar de una moneda.

## Cuándo usarla

- Tienes datos en orden de tiempo y quieres un primer vistazo antes de cualquier otra cosa.
- Todavía no tienes suficientes datos, o subgrupos razonables, para una [gráfica de control](learn:control-charts-explained).
- Cambiaste algo (un dispositivo, un proveedor, un ajuste) y quieres ver si el proceso se movió.
- Vas a hacer un estudio de capacidad o una prueba de hipótesis que supone valores independientes, y quieres comprobar antes que los valores no se desvían ni se agrupan.

## Cómo funciona

Grafica los valores en orden de tiempo y traza una línea horizontal en su mediana. Una **corrida** es una secuencia de puntos consecutivos del mismo lado de la mediana. Un punto que cae justo en la mediana cuenta con los puntos de abajo, la convención del software de calidad habitual y de StatLab; algunos libros omiten esos puntos.

**Corridas alrededor de la mediana.** Sea m el número de puntos por encima de la mediana, k el número en ella o por debajo y N = m + k. Si el orden es aleatorio, el número de corridas R tiene esta media y esta varianza:

```formula
E(R) = 1 + 2mk / N
Var(R) = 2mk(2mk − N) / (N²(N − 1))
```

Calcula z = (R − E(R)) / √Var(R) y compáralo con la distribución normal estándar.

- **Muy pocas corridas** (z negativo, p = Φ(z) pequeño): **agrupamiento**. Los puntos se quedan de un lado por tramos largos, como cuando el proceso se desplaza durante un tiempo.
- **Demasiadas corridas** (z positivo, p = 1 − Φ(z) pequeño): **mezclas**. Los puntos cruzan la mediana con demasiada frecuencia, como cuando las muestras alternan entre dos máquinas o dos cavidades.

**Corridas hacia arriba o hacia abajo.** Una corrida hacia arriba es una secuencia de aumentos de un punto al siguiente; una corrida hacia abajo, una secuencia de disminuciones. Con N puntos, el número de corridas hacia arriba o abajo V tiene esta media y esta varianza (un paso a un valor igual cuenta como paso hacia abajo):

```formula
E(V) = (2N − 1) / 3
Var(V) = (16N − 29) / 90
```

- **Muy pocas corridas hacia arriba o abajo**: **tendencias**, como la deriva por desgaste de herramienta o por calentamiento.
- **Demasiadas**: **oscilación**, el patrón de dientes de sierra de un proceso que se ajusta después de cada lectura.

El corte habitual es p < 0.05. Son aproximaciones normales, que funcionan bien con unos 20 puntos o más. Las corridas alrededor de la mediana son el mismo cálculo que la [prueba de corridas](learn:runs-test) de una muestra con la mediana como valor de referencia.

## Ejemplo

Una estación de ensamble manual registra cada día laboral su tiempo de ciclo promedio. El ingeniero grafica 24 días.

| Días 1–6 | Días 7–12 | Días 13–18 | Días 19–24 |
| --- | --- | --- | --- |
| 14.2 | 14.0 | 15.3 | 13.7 |
| 13.8 | 13.9 | 15.1 | 14.1 |
| 14.5 | 14.9 | 14.7 | 13.5 |
| 14.1 | 15.2 | 15.4 | 14.4 |
| 13.6 | 15.0 | 15.0 | 13.8 |
| 14.4 | 14.8 | 14.3 | 14.2 |

Tiempo de ciclo en segundos, leído de arriba abajo en cada columna.

```chart
{"type": "run", "title": "Gráfica de corridas del tiempo de ciclo promedio diario", "y": [14.2, 13.8, 14.5, 14.1, 13.6, 14.4, 14.0, 13.9, 14.9, 15.2, 15.0, 14.8, 15.3, 15.1, 14.7, 15.4, 15.0, 14.3, 13.7, 14.1, 13.5, 14.4, 13.8, 14.2], "center": 14.35, "xLabel": "Día", "yLabel": "Tiempo de ciclo (s)"}
```

La mediana es 14.35 s, a la mitad entre el 12.º y el 13.er valor ordenado, así que 12 días quedan por encima y 12 por debajo. Al leer los lados en orden se cuentan 9 corridas. Los días 9 a 17 forman una sola corrida larga de 9 puntos por encima de la mediana.

| Prueba | Observado | Esperado | DE | z | p |
| --- | --- | --- | --- | --- | --- |
| Corridas alrededor de la mediana | 9 | 13.00 | 2.396 | −1.67 | agrupamiento 0.047, mezclas 0.953 |
| Corridas hacia arriba o abajo | 16 | 15.67 | 1.986 | 0.17 | tendencias 0.567, oscilación 0.433 |

## Cómo interpretar los resultados

### En palabras sencillas

Los días 9 a 17 quedan todos arriba de la línea de en medio, un tramo de nueve. Hay menos tramos en total de los que suele dar el azar, con un valor p, la probabilidad de tan pocos si nada hubiera cambiado, de 0.047, debajo del usual 0.05. La bitácora de mantenimiento lo explica: el alimentador de piezas estaba en reconstrucción esos días, y uno prestado más lento tomó su lugar. No hay señal de una deriva ni de ajustes de más. El hallazgo que importa es el alimentador, no el número: deja esos días fuera de la línea base y marca el cambio en la gráfica.

### Los detalles

- **Agrupamiento, p = 0.047.** Hay menos corridas de las que el azar suele dar. La gráfica muestra dónde: los días 9 a 17 están todos por encima de la mediana. La bitácora de mantenimiento lo explica. El alimentador de piezas de la estación estuvo en reconstrucción esos días y lo reemplazó una unidad prestada más lenta.
- **Sin mezclas.** El valor p de mezclas es 0.953, así que los puntos no cruzan la mediana más de lo esperado.
- **Sin tendencia ni oscilación.** Dieciséis corridas hacia arriba o abajo están cerca de las 15.67 esperadas. El tiempo de ciclo no se está desviando y nadie está sobreajustando la estación.
- **Actúa sobre la causa, no sobre el estadístico.** La prueba de agrupamiento solo dice que el orden no es aleatorio. El hallazgo útil es el alimentador. Deja los días 9 a 17 fuera de la línea base una vez que sabes por qué son distintos, y marca el cambio en la gráfica.
- **Compara con las reglas de las gráficas de control.** Nueve puntos seguidos de un lado de la línea central es también la prueba 2 de las [pruebas de causas especiales](learn:special-cause-tests). En la gráfica de corridas la línea es la mediana y no la media, pero la idea es la misma.

## Errores comunes

- **Graficar los datos fuera de orden.** Los datos ordenados de menor a mayor siempre parecen una tendencia perfecta, y los datos agrupados por máquina parecen agrupamientos. El orden en la gráfica debe ser el orden de producción.
- **Ver patrones en series cortas.** Con 10 puntos, casi cualquier patrón puede salir por azar. Junta al menos 20 antes de confiar en las pruebas.
- **Tratar la gráfica de corridas como gráfica de control.** No tiene límites, así que no puede señalar un punto aislado muy alejado. Para eso usa una [gráfica I-MR](learn:i-mr-chart).
- **Justificar una mezcla sin investigarla.** Demasiados cruces suelen indicar dos flujos en una sola columna, como dos cavidades muestreadas por turnos. Separa los datos por flujo y revisa cada uno.
- **Redondear de más.** Si los valores se redondean tanto que muchos caen justo en la mediana, las corridas pierden información. Registra la resolución completa del instrumento.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de corridas y una gráfica de control?

Las dos muestran los datos en orden de tiempo. La gráfica de control agrega límites calculados con la variación de corto plazo, así que puede juzgar puntos individuales además de patrones. La gráfica de corridas usa solo la mediana y el orden de los puntos, lo que la hace más sencilla y libre de supuestos sobre la distribución, pero menos sensible a valores inusuales aislados.

### ¿Cuántos puntos necesito?

Al menos 20 para que las pruebas de corridas sean confiables; de 24 a 30 es mejor. Con menos puntos puedes graficar y observar, pero toma los valores p con cautela.

### ¿Qué cuenta como una corrida?

Una corrida alrededor de la mediana es un tramo de puntos consecutivos del mismo lado de la mediana, que termina cuando un punto cae del otro lado. Una corrida hacia arriba o abajo es un tramo de aumentos o disminuciones consecutivos. Un solo punto puede ser una corrida.

### ¿Qué hago con los puntos que caen sobre la mediana?

StatLab los cuenta con los puntos de abajo de la mediana, como el software de calidad habitual; algunos libros los omiten. Con uno o dos de esos puntos, las dos convenciones dan casi el mismo resultado. Si muchos puntos caen en la mediana, probablemente los datos están redondeados de más; consulta la [revisión de resolución de datos](learn:chunky-data-check).
