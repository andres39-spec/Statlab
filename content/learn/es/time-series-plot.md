---
title: Gráfica de series de tiempo: datos en el tiempo y tendencias
description: Cómo una gráfica de series de tiempo muestra los datos en orden, cómo leer tendencias, saltos y ciclos, y un ejemplo con el desecho semanal de dos líneas.
slug: grafica-de-series-de-tiempo
category: graphs
tools: graph.time-series
related: run-chart, individuals-chart, control-charts-explained, trend-analysis, decomposition, autocorrelation
updated: 2026-12-02
---

Una **gráfica de series de tiempo** dibuja los valores en el orden en que ocurrieron, con el tiempo en el eje horizontal y la medición en el vertical, y une los puntos consecutivos con líneas. Es la forma más sencilla de ver cómo se comporta un proceso en el tiempo: si está estable, si tiene una deriva, si cambia de nivel después de un ajuste o si repite un ciclo. Varias series pueden compartir una gráfica para comparar líneas, máquinas o plantas periodo por periodo.

## En palabras sencillas

Una gráfica de series de tiempo dibuja los valores en el orden en que ocurrieron, con el tiempo corriendo de izquierda a derecha y cada punto unido al siguiente, como la línea que traza un monitor cardiaco. Es la forma más simple de ver si un proceso se mantiene estable, se corre, salta después de un cambio o repite un ciclo. Varias series pueden compartir una gráfica, para comparar líneas, máquinas o plantas semana a semana.

## Cuándo usarla

- Das seguimiento a un indicador en el tiempo, como el desecho semanal, la producción diaria, la temperatura por hora o las quejas mensuales.
- Quieres ver si a un cambio (un material nuevo, un ajuste nuevo, una reparación) le sigue un cambio en los datos.
- Comparas dos o más series que cubren los mismos periodos.
- Buscas patrones estacionales o diarios antes de elegir un método de pronóstico, como la [descomposición](learn:decomposition) o el [análisis de tendencia](learn:trend-analysis).

## Cómo funciona

1. Ordena los datos por tiempo. Cada valor necesita una fecha u hora, o una posición en la secuencia.
2. Pon el tiempo en el eje horizontal con espacios iguales para intervalos iguales: una semana debe ocupar el mismo ancho en toda la gráfica.
3. Dibuja cada valor y une los puntos consecutivos con rectas. Las líneas muestran el orden; no significan que algo haya ocurrido entre los puntos.
4. Deja un hueco para un periodo faltante en lugar de unir a través de él.
5. Para varias series, usa una línea por serie con un rótulo claro, o apila paneles separados con el mismo eje de tiempo.
6. Marca los eventos conocidos, como un cambio en el proceso, con una línea vertical de referencia.

Una gráfica de series de tiempo no tiene línea central ni límites. Una [gráfica de corridas](learn:run-chart) añade la mediana y pruebas de corridas, y una gráfica de control como la [gráfica de individuos](learn:individuals-chart) añade límites que separan la variación rutinaria de las señales. Usa la gráfica de series de tiempo para ver la historia; usa esas gráficas para decidir si un cambio es real.

## Ejemplo

Una planta tiene dos líneas de maquinado que hacen la misma pieza. En la semana 9, la Línea B cambió a un fluido de corte nuevo; la Línea A siguió con el anterior. El ingeniero de calidad grafica la tasa de desecho semanal (%) de ambas líneas durante 16 semanas:

| Semana | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Línea A | 2.27 | 1.86 | 1.71 | 1.37 | 2.01 | 2.41 | 2.11 | 2.23 | 2.36 | 1.88 | 2.76 | 1.88 | 2.19 | 2.78 | 2.07 | 2.13 |
| Línea B | 1.87 | 2.08 | 1.47 | 1.84 | 2.42 | 2.05 | 1.94 | 2.09 | 2.32 | 2.48 | 2.80 | 2.47 | 3.25 | 3.15 | 3.74 | 3.75 |

```chart
{"type": "lines", "title": "Tasa de desecho semanal por línea", "x": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16], "series": [{"name": "Línea A", "y": [2.27, 1.86, 1.71, 1.37, 2.01, 2.41, 2.11, 2.23, 2.36, 1.88, 2.76, 1.88, 2.19, 2.78, 2.07, 2.13]}, {"name": "Línea B", "y": [1.87, 2.08, 1.47, 1.84, 2.42, 2.05, 1.94, 2.09, 2.32, 2.48, 2.8, 2.47, 3.25, 3.15, 3.74, 3.75]}], "xLabel": "Semana", "yLabel": "Desecho (%)"}
```

Durante las primeras 8 semanas las dos líneas no se distinguen: la Línea A promedia 2.00% y la Línea B 1.97%, y se cruzan de una semana a otra. A partir de la semana 9, la Línea B sube casi sin parar y termina en 3.75%; su promedio de las semanas 9 a 16 es 3.00%. La Línea A se queda en la misma banda; su promedio de la segunda mitad, 2.26%, es un poco mayor que el 2.00% de la primera, pero sus puntos suben y bajan sin una dirección.

Dos rasgos de la gráfica sostienen el argumento. Primero, el aumento de la Línea B empieza en la semana del cambio y sigue avanzando, lo que parece un efecto gradual, como que el fluido nuevo pierda concentración o contamine el depósito, más que un escalón único. Segundo, la Línea A sirve de comparación: una causa de toda la planta, como un mal lote de barra, habría afectado a ambas líneas. Los siguientes pasos del ingeniero son revisar los registros de concentración del fluido y poner la tasa semanal de la Línea B en una [gráfica de control](learn:control-charts-explained) con límites de las semanas 1 a 8.

## Cómo interpretar los resultados

### En palabras sencillas

Durante las primeras 8 semanas las dos líneas se parecen, ambas cerca de 2% de desperdicio y cruzándose de un lado a otro. Desde la semana 9, cuando la Línea B cambió de fluido de corte, su desperdicio sube casi cada semana hasta 3.75%, mientras la Línea A se queda en su franja de siempre. Como la subida es gradual, el fluido nuevo podría estar perdiendo concentración o ensuciando el tanque, en vez de hacer daño de golpe. La Línea A descarta causas de toda la planta, como un mal lote de barra, que habría afectado a ambas líneas. Lo siguiente es revisar los registros de concentración del fluido y graficar la tasa semanal de la Línea B.

### Los detalles

- **Nivel.** ¿Dónde está la serie y es igual al principio que al final?
- **Tendencia.** Una subida o bajada constante durante muchos periodos, como la de la Línea B después de la semana 9.
- **Cambio de nivel.** Un escalón repentino a un nivel nuevo que luego se mantiene, a menudo justo después de un cambio.
- **Ciclos y estacionalidad.** Patrones que se repiten con un periodo fijo: por turno, día de la semana o mes.
- **Picos.** Puntos sueltos lejos de sus vecinos. Revisa el registro de ese periodo.
- **Comparaciones.** Cuando dos series se mueven juntas, busca una causa común; cuando solo una se mueve, busca qué cambió en esa.

## Errores comunes

- **Espacios de tiempo desiguales.** Graficar por número de fila cuando faltan semanas comprime el tiempo y distorsiona las tendencias. Usa fechas reales o deja huecos.
- **Leer ruido como tendencia.** Tres puntos seguidos subiendo pasan por azar todo el tiempo. Usa una [gráfica de corridas](learn:run-chart) o las reglas de una gráfica de control antes de actuar.
- **Recortar o estirar el eje vertical** para que pequeñas oscilaciones parezcan dramáticas. Mantén una escala que muestre la variación rutinaria como lo que es.
- **Demasiadas series en una gráfica.** Con más de cuatro o cinco líneas, la gráfica se vuelve una maraña; usa paneles separados con los mismos ejes.
- **Mezclar tasas con bases distintas.** Un porcentaje de desecho de una semana con la mitad de la producción habitual es menos seguro que los demás; señala los periodos de bajo volumen.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de series de tiempo y una gráfica de corridas?

Ambas muestran los datos en orden de tiempo. Una gráfica de corridas añade una línea central, por lo general la mediana, y pruebas de corridas y tendencias. Una gráfica de series de tiempo solo muestra los datos, lo que la hace más práctica para comparar varias series.

### ¿Qué diferencia hay entre una gráfica de series de tiempo y una gráfica de control?

Una gráfica de control añade una línea central y límites de control calculados con los datos, más reglas para causas especiales. Te dice cuándo actuar; una gráfica de series de tiempo muestra el patrón pero deja el juicio en tus manos.

### ¿Cómo muestro varias variables en el tiempo?

Superpón hasta cuatro o cinco series en una gráfica si comparten unidades y escala, o apila paneles con un eje de tiempo común si no.

### ¿Cuántos puntos necesito para ver una tendencia?

No hay un número fijo, pero una tendencia debe durar varios periodos y ser grande frente a la variación de periodo a periodo. Las reglas de las gráficas de corridas y de control dan criterios objetivos; por ejemplo, seis subidas seguidas (siete puntos, cada uno más alto que el anterior) es una de las pruebas estándar.
