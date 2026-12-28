---
title: ¿Qué gráfica de control usar? Guía para elegir
description: Elige la gráfica de control correcta con tres preguntas: medición o conteo, tamaño de subgrupo, defectos o defectuosos. Incluye una tabla de decisión y una gráfica P resuelta.
slug: que-grafica-de-control-usar
category: spc
tools:
related: control-charts-explained, xbar-r-chart, i-mr-chart, p-chart, u-chart, special-cause-tests
updated: 2026-12-02
---

**La gráfica de control correcta depende de tres cosas: si mides o cuentas, cuántos valores tomas a la vez y, en los conteos, si cuentas unidades defectuosas o defectos individuales.** Para mediciones, usa una gráfica I-MR con un valor a la vez, una gráfica Xbarra-R con subgrupos de unas 2 a 9 piezas y una gráfica Xbarra-S con 10 o más. Para conteos de unidades defectuosas, usa una gráfica P (o una NP si todos los subgrupos son del mismo tamaño). Para conteos de defectos, usa una gráfica U (o una C si la cantidad inspeccionada es siempre la misma). Algunas situaciones especiales, que verás más abajo, piden otras gráficas.

## En palabras sencillas

Una gráfica de control vigila un proceso a lo largo del tiempo y avisa cuando algo cambió. Qué gráfica usar depende de tres preguntas sencillas: ¿mides algo, como una longitud, o cuentas algo, como defectos? ¿Cuántos valores juntas a la vez? Y, si cuentas, ¿cuentas unidades malas o las fallas de cada unidad? Las respuestas apuntan a una gráfica, y la elección equivocada dibuja líneas de aviso demasiado cerradas o demasiado abiertas.

## Pregunta 1: ¿mides o cuentas?

Los **datos de medición** (también llamados variables o continuos) vienen de un instrumento, una báscula o un sensor: un diámetro en milímetros, un peso en gramos, un torque en newton-metros, un tiempo en segundos. Cada valor puede caer en cualquier punto de una escala.

Los **datos de conteo** (atributos) vienen de juzgar unidades o contar eventos: pasa o no pasa, número de rayones en un panel, número de entregas tarde. Los valores son números enteros o proporciones.

Si puedes elegir, mide. Una medición tiene mucha más información que un resultado pasa/no pasa, así que una gráfica de mediciones detecta cambios con muchas menos piezas y antes de que alguna pieza falle. Una gráfica de atributos solo puede reaccionar cuando ya existen defectos.

## Pregunta 2 para mediciones: ¿cuántos valores por subgrupo?

Un **subgrupo** es un conjunto pequeño de unidades fabricadas en condiciones casi iguales, como 5 piezas consecutivas cada hora. La variación dentro del subgrupo estima la variación de corto plazo por causas comunes, y la gráfica compara los subgrupos entre sí a lo largo del tiempo.

- **Un valor a la vez** (tamaño de subgrupo 1): usa una [gráfica I-MR](learn:i-mr-chart), que combina una [gráfica de individuos](learn:individuals-chart) con una [gráfica de rango móvil](learn:moving-range-chart). Sirve para procesos lentos, resultados por lote, pruebas destructivas y cualquier caso en que las unidades consecutivas sean prácticamente idénticas (una concentración química, un promedio diario).
- **Subgrupos de unas 2 a 9 piezas**: usa una [gráfica Xbarra-R](learn:xbar-r-chart). Los rangos son sencillos y funcionan bien con subgrupos pequeños.
- **Subgrupos de 10 o más, o de tamaño variable**: usa una [gráfica Xbarra-S](learn:xbar-s-chart). Con subgrupos grandes, la desviación estándar aprovecha los datos mejor que el rango.

El tamaño más común en la práctica es 4 o 5, que equilibra la sensibilidad con el esfuerzo de medir.

## Pregunta 3 para conteos: ¿defectuosos o defectos?

Un **defectuoso** es una unidad que falla como un todo: una botella que fuga, una tarjeta que no pasa la prueba funcional. Cada unidad es buena o mala, así que los datos siguen la distribución binomial.

Un **defecto** es una falla individual, y una unidad puede tener varias: tres rayones en un panel, dos poros en una soldadura. Cuentas fallas, que siguen la distribución de Poisson.

- Defectuosos, tamaño de subgrupo variable: [gráfica P](learn:p-chart), que grafica la proporción defectuosa.
- Defectuosos, tamaño de subgrupo constante: [gráfica NP](learn:np-chart), que grafica el número de defectuosos (una gráfica P también sirve).
- Defectos, cantidad inspeccionada variable (áreas, longitudes o cantidades distintas): [gráfica U](learn:u-chart), que grafica defectos por unidad.
- Defectos, cantidad inspeccionada constante: [gráfica C](learn:c-chart), que grafica el conteo (una gráfica U también sirve).

## La tabla de decisión

| Tus datos | Subgrupo o muestra | Gráfica |
| --- | --- | --- |
| Mediciones | Un valor a la vez | [I-MR](learn:i-mr-chart) |
| Mediciones | Subgrupos de 2 a 9 | [Xbarra-R](learn:xbar-r-chart) |
| Mediciones | Subgrupos de 10 o más, o tamaños variables | [Xbarra-S](learn:xbar-s-chart) |
| Mediciones, proceso por lotes con variación real entre lotes | Subgrupos | [I-MR-R/S](learn:i-mr-r-s-chart) |
| Mediciones, varios números de parte con objetivos distintos | Un valor a la vez | [Z-MR](learn:z-mr-chart) |
| Mediciones, importan los desplazamientos pequeños y sostenidos | Cualquiera | [EWMA](learn:ewma-chart) o [CUSUM](learn:cusum-chart) |
| Varias mediciones correlacionadas a la vez | Cualquiera | [T²](learn:t-squared-chart), [MEWMA](learn:mewma-chart), [varianza generalizada](learn:generalized-variance-chart) |
| Unidades defectuosas | Tamaño de muestra variable | [P](learn:p-chart) |
| Unidades defectuosas | Tamaño de muestra constante | [NP](learn:np-chart) |
| Unidades defectuosas, muestras muy grandes (miles) | Variable | [P′ de Laney](learn:laney-p-chart) |
| Defectos | Cantidad inspeccionada variable | [U](learn:u-chart) |
| Defectos | Cantidad inspeccionada constante | [C](learn:c-chart) |
| Defectos, muestras muy grandes | Variable | [U′ de Laney](learn:laney-u-chart) |
| Eventos poco frecuentes (días o unidades entre ellos) | Un evento a la vez | [G](learn:g-chart) o [T](learn:t-chart-rare-events) |

## Situaciones especiales

- **Importan los desplazamientos pequeños.** Una gráfica de Shewhart detecta rápido los desplazamientos grandes, pero tarda en notar uno de media desviación estándar. Una [gráfica EWMA](learn:ewma-chart), una [gráfica CUSUM](learn:cusum-chart) o una [gráfica de promedio móvil](learn:moving-average-chart) acumulan evidencia de varios puntos y reaccionan antes a cambios pequeños y sostenidos. Agregar las [pruebas de corridas](learn:special-cause-tests) a una gráfica de Shewhart es la alternativa más sencilla.
- **Varias características que se mueven juntas.** Dos dimensiones maquinadas en el mismo montaje, o la temperatura y la presión de un reactor, están correlacionadas. Las gráficas separadas ignoran esa relación; una [gráfica T²](learn:t-squared-chart) las vigila juntas.
- **Subgrupos muy grandes.** Con miles de unidades al día, los límites de las gráficas P y U se vuelven tan estrechos que casi todos los puntos quedan fuera, porque la variación real de un día a otro supera al modelo binomial o de Poisson. Las gráficas [P′ de Laney](learn:laney-p-chart) y [U′ de Laney](learn:laney-u-chart) ensanchan los límites para tomarla en cuenta.
- **Eventos poco frecuentes.** Cuando los defectos o incidentes ocurren unas pocas veces al mes, la mayoría de los subgrupos tienen cero y una gráfica C dice poco. Una [gráfica G](learn:g-chart) grafica en cambio el número de unidades o días entre eventos.
- **Corridas cortas.** Cuando una máquina produce muchos números de parte en lotes pequeños, ningún número de parte llega a 20 subgrupos. Una [gráfica Z-MR](learn:z-mr-chart) estandariza cada valor contra su propio número de parte para que todos compartan una gráfica.
- **Procesos por lotes.** Cuando cada lote difiere un poco de forma natural y la dispersión dentro del lote es pequeña, los límites de la Xbarra basados en la variación dentro del lote quedan demasiado estrechos. La [gráfica I-MR-R/S](learn:i-mr-r-s-chart) grafica los promedios de lote como individuos y la dispersión dentro del lote por separado.
- **Procesos muy capaces.** Cuando la dispersión ocupa una parte pequeña de la tolerancia y algo de deriva no hace daño, una [gráfica de control de aceptación](learn:acceptance-control-chart) fija los límites a partir de la especificación, en lugar de reaccionar a cada desplazamiento estadísticamente real.
- **Datos autocorrelacionados.** Cuando cada valor depende mucho del anterior, como en procesos químicos continuos muestreados cada minuto, los límites estándar dan muchas falsas alarmas. Muestrea con menos frecuencia o modela primero la dependencia (consulta [autocorrelación](learn:autocorrelation)).

## Ejemplo resuelto: gráfica P con tamaños de muestra variables

Una línea de empaque inspecciona todas las cajas de cada orden diaria en busca de esquinas aplastadas. El tamaño de las órdenes cambia de un día a otro, así que el número inspeccionado varía. Los datos cuentan cajas defectuosas (una caja está aplastada o no), así que la gráfica correcta es una gráfica P.

| Día | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Inspeccionadas | 480 | 520 | 455 | 610 | 500 | 390 | 545 | 470 | 600 | 510 | 430 | 565 |
| Aplastadas | 13 | 17 | 11 | 19 | 14 | 10 | 31 | 12 | 16 | 15 | 13 | 14 |

La línea central es la proporción defectuosa total: p̄ = 185 / 6,075 = **0.03045** (3.05%). Cada día tiene sus propios límites, porque el error estándar depende de su tamaño de muestra:

```formula
LCSᵢ = p̄ + 3 √( p̄ (1 − p̄) / nᵢ )
LCIᵢ = p̄ − 3 √( p̄ (1 − p̄) / nᵢ )
```

Para el día 7, con 545 cajas, 3 √(0.03045 × 0.96955 / 545) = 0.0221, así que los límites son 0.0084 y 0.0525. La proporción del día es 31 / 545 = 0.0569, arriba del límite superior.

```chart
{"type": "control", "title": "Gráfica P de cajas aplastadas", "y": [0.0271, 0.0327, 0.0242, 0.0311, 0.028, 0.0256, 0.0569, 0.0255, 0.0267, 0.0294, 0.0302, 0.0248], "center": 0.03045, "ucl": [0.054, 0.0531, 0.0546, 0.0513, 0.0535, 0.0566, 0.0525, 0.0542, 0.0515, 0.0533, 0.0553, 0.0521], "lcl": [0.0069, 0.0078, 0.0063, 0.0096, 0.0074, 0.0043, 0.0084, 0.0067, 0.0094, 0.0076, 0.0056, 0.0088], "xLabel": "Día", "yLabel": "Proporción aplastada"}
```

Observa que los límites son más anchos los días pequeños (día 6, 390 cajas) y más estrechos los grandes (día 4, 610 cajas). Una hoja de cálculo que graficara los conteos en lugar de las proporciones, con un solo límite fijo, haría que los días grandes se vieran peor solo porque se revisaron más cajas. El día 7 es la única señal; el equipo encontró que ese día se probó un nuevo acomodo de tarima, con las cajas apiladas una cama más alta.

Otras dos elecciones rápidas, para practicar:

- Un laboratorio mide la viscosidad de una muestra por lote de pintura. Un valor por lote: **gráfica I-MR**.
- Un inspector cuenta escurrimientos de pintura en cada carrocería. Una carrocería es una unidad, el área es la misma cada vez y una carrocería puede tener varios escurrimientos: **gráfica C** (o una gráfica U si se mezclan carrocerías de distintos tamaños).

## Errores comunes

- **Usar una gráfica de atributos cuando hay una medición disponible.** Registrar "pasa/no pasa" de un instrumento que da un número tira la mayor parte de la información.
- **Confundir defectos con defectuosos.** Contar rayones y graficarlos en una gráfica P, o contar unidades malas en una gráfica C, usa el modelo equivocado y los límites equivocados.
- **Ignorar los tamaños de muestra variables.** Una gráfica C o NP supone que siempre se inspecciona la misma cantidad. Cuando varía, usa una gráfica U o P.
- **Formar subgrupos mezclando flujos.** Una pieza de cada una de cuatro cavidades en un subgrupo mete las diferencias entre cavidades en el rango, lo que ensancha tanto los límites de la Xbarra que nunca hay señales.
- **Elegir una gráfica por su nombre.** La mejor gráfica es aquella cuyos supuestos coinciden con la forma en que se tomaron los datos. Si tienes dudas, empieza con una gráfica I-MR de los datos en orden de tiempo; rara vez engaña mucho.

## Preguntas frecuentes

### ¿Cuándo usar una gráfica Xbarra-R en lugar de una I-MR?

Cuando puedes medir varias unidades fabricadas en condiciones casi iguales en cada muestreo. Los subgrupos hacen que la gráfica Xbarra sea más sensible a desplazamientos de la media, porque los promedios varían menos que los valores individuales. Si las unidades consecutivas son prácticamente idénticas, o solo existe un valor por periodo, usa I-MR.

### ¿Hay un límite estricto entre Xbarra-R y Xbarra-S?

No. Ambas son válidas con cualquier tamaño de subgrupo. El rango pierde eficiencia conforme crecen los subgrupos, así que se prefiere Xbarra-S a partir de unas 10 unidades por subgrupo y siempre que los tamaños de subgrupo sean distintos.

### ¿Puedo usar una gráfica I-MR para proporciones o conteos?

Muchas veces sí, sobre todo cuando los conteos son grandes y no se cumplen los supuestos binomial o de Poisson. La gráfica I-MR calcula sus límites con la variación propia de los datos. Es una alternativa práctica cuando una gráfica P o U muestra casi todos los puntos fuera de control.

### ¿Y si mis datos no son normales?

Las gráficas Xbarra son bastante robustas porque los promedios tienden a la normalidad. Las gráficas de individuos son más sensibles al sesgo; con datos muy sesgados considera una transformación o una gráfica hecha para esa distribución, como una [gráfica G](learn:g-chart) para tiempos entre eventos raros.
