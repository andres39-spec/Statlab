---
title: Seleccionar puntos en una gráfica: de los puntos raros a sus filas
description: Cómo seleccionar puntos en una gráfica de StatLab, ver sus filas en la hoja y en las demás gráficas, y llegar de dos piezas ligeras a una cavidad del molde.
slug: seleccionar-puntos-en-una-grafica
category: graphs
tools:
related: scatterplot, time-series-plot, parallel-coordinates-plot, outlier-test, fitted-line-plot, concentration-chart
updated: 2026-12-25
---

**Seleccionar puntos** en una gráfica, lo que en inglés se llama *brushing*, une la imagen con los datos que tiene detrás. Eliges los puntos que se ven raros, y StatLab marca las mismas filas en todas las demás gráficas y en la hoja de trabajo, y muestra qué más se anotó de ellas. Un punto extraño deja de ser un punto y pasa a ser una pieza: esta máquina, este turno, esta cavidad.

## En palabras sencillas

Una gráfica te muestra que algo es raro, pero no qué es. Seleccionar puntos es como señalar dos caras en la foto de una multitud y que te den sus nombres. Haces clic en los puntos que se apartan, y StatLab te dice de qué renglones de tu tabla salieron, con todo lo demás que anotaste de ellos. Si los raros tienen algo en común, como la misma máquina o la misma hora, ya sabes por dónde empezar a buscar.

## Cuándo usarla

- Unos cuantos puntos de una [gráfica de dispersión](learn:scatterplot) o de una [gráfica de línea ajustada](learn:fitted-line-plot) se salen del patrón, y quieres saber qué piezas son.
- Un punto cae fuera de los límites de una gráfica de control, y quieres ver dónde queda la misma pieza en las otras gráficas.
- Aparecen dos nubes de puntos, y sospechas que las separa una máquina, un turno o un proveedor.
- Quieres marcar las filas raras en una columna, para compararlas con las demás o apartarlas con un motivo.

## Cómo funciona

Cada punto de la gráfica es una fila de la hoja de trabajo, y StatLab lleva la cuenta de cuál. Al seleccionar un punto se selecciona su fila, y todas las demás gráficas hechas con la misma hoja rodean con un anillo el punto de esa fila.

1. Pulsa **Seleccionar puntos** encima de la gráfica.
2. Haz clic en un punto, o arrastra un recuadro alrededor de varios. Con Mayús agregas puntos o sueltas uno.
3. Mira los anillos en las otras gráficas, las filas marcadas en la hoja y la lista que aparece encima de los resultados.
4. Agrega columnas a la lista hasta encontrar qué tienen en común las filas raras.

La selección no dice por sí sola por qué los puntos son raros. Convierte «hay dos puntos extraños» en una pregunta que puedes revisar en el piso de producción.

## Ejemplo

Un taller de inyección pesa tapas de un molde de cuatro cavidades mientras prueba seis presiones de empaque, un disparo con cada una. Cada disparo llena las cuatro cavidades, así que cada presión da cuatro pesos en gramos:

| Presión de empaque (bar) | Cavidad 1 | Cavidad 2 | Cavidad 3 | Cavidad 4 |
| --- | --- | --- | --- | --- |
| 600 | 11.99 | 11.98 | 12.00 | 12.01 |
| 620 | 12.12 | 12.10 | 12.09 | 12.09 |
| 640 | 12.21 | 12.23 | 12.20 | 12.18 |
| 660 | 12.28 | 12.33 | 12.30 | 12.27 |
| 680 | 12.40 | 12.38 | 12.13 | 12.39 |
| 700 | 12.49 | 12.51 | 12.19 | 12.49 |

En la hoja de trabajo cada tapa es una fila, disparo por disparo, con su presión, su peso, su cavidad y su disparo: 24 filas. La gráfica de dispersión del peso contra la presión, con su recta de mínimos cuadrados, muestra una subida limpia y dos puntos muy por debajo:

```chart
{"type": "scatter", "title": "Gráfica de dispersión del peso contra la presión de empaque", "x": [600, 600, 600, 600, 620, 620, 620, 620, 640, 640, 640, 640, 660, 660, 660, 660, 680, 680, 680, 680, 700, 700, 700, 700], "y": [11.99, 11.98, 12.0, 12.01, 12.12, 12.1, 12.09, 12.09, 12.21, 12.23, 12.2, 12.18, 12.28, 12.33, 12.3, 12.27, 12.4, 12.38, 12.13, 12.39, 12.49, 12.51, 12.19, 12.49], "fit": true, "xLabel": "Presión de empaque (bar)", "yLabel": "Peso (g)"}
```

Las dos tapas ligeras jalan la recta hacia abajo. Con las 24 tapas, la pendiente es de 0.00413 g por bar, r es 0.882 y los puntos se dispersan alrededor de la recta con una desviación estándar de 0.0787 g.

Con **Seleccionar puntos** pulsado, un recuadro alrededor de los dos puntos bajos selecciona las filas 19 y 23. La lista dice:

| Fila | Presión | Peso | Cavidad | Disparo |
| --- | --- | --- | --- | --- |
| 19 | 680 | 12.13 | 3 | 5 |
| 23 | 700 | 12.19 | 3 | 6 |

Las dos tapas salieron de la cavidad 3, en los dos últimos disparos. Una [gráfica de serie de tiempo](learn:time-series-plot) de los pesos rodea las mismas dos tapas cerca del final. Las primeras cuatro tapas de la cavidad 3 van con las demás, así que la cavidad no empezó mal: algo cambió entre los disparos 4 y 5.

El técnico abrió el molde y encontró una astilla de plástico atorada en la entrada de la cavidad 3, la pequeña abertura por la que pasa el plástico. Sin las dos tapas, la pendiente es de 0.00496 g por bar, r es 0.996 y la dispersión baja a 0.0164 g, la quinta parte de lo que era. Esa es la recta con la que hay que fijar la presión, una vez limpia la entrada y confirmada con disparos nuevos.

## Cómo interpretar los resultados

### En palabras sencillas

El peso sube con la presión, salvo en dos tapas que salieron más o menos un cuarto y un tercio de gramo ligeras. Al seleccionarlas se ve que las dos se hicieron en el mismo lugar, la cavidad 3 del molde, una justo después de la otra. Dos tapas raras entre 24 podían haber salido de cualquiera de las cuatro cavidades, así que encontrar las dos en una sola es una buena pista de dónde buscar. Sigue siendo solo una pista: abre el molde y revisa, y luego haz tapas nuevas para ver que el problema se fue.

### Los detalles

- **Lo que comparten las filas raras es una pista.** Aquí son la cavidad y el orden. Si se eligieran dos de las 24 tapas al azar, la probabilidad de que las dos fueran de la misma cavidad es 4 × (6 × 5) / (24 × 23) = 0.217, así que la cavidad sola podría ser suerte; que además sean las dos últimas de la cavidad 3, y las dos por debajo, es lo que hace buena la pista.
- **Mira también lo que no comparten.** Vienen de dos disparos a dos presiones, y las otras tres cavidades salieron normales en ambos, lo que descarta un disparo incompleto o la presión misma.
- **Los puntos elegidos por verse raros vuelven demasiado optimista cualquier prueba posterior.** Confirma con datos nuevos, no con estos.
- **Deja filas fuera solo por una causa que hayas encontrado**, y dilo. Marcarlas en una columna conserva el registro: los valores siguen en la hoja y cualquiera puede ver qué se apartó.

## Cómo hacerlo en StatLab

Dibuja la gráfica desde el menú **Gráfica** o **Estadísticas** y pulsa **Seleccionar puntos** encima de ella. El botón aparece en todas las gráficas cuyos puntos son filas de la hoja: las de dispersión, matriz y burbujas, las series de tiempo, los valores individuales, las gráficas de puntos, los valores atípicos de las cajas, las de probabilidad, las de residuos, las de control, las de coordenadas paralelas y las de obleas, entre otras.

- **Con el ratón:** haz clic en un punto, arrastra un recuadro, y mantén Mayús o Ctrl para agregar o soltar.
- **Con el teclado:** llega a la gráfica con Tab, recorre los puntos con las flechas y pulsa la barra espaciadora para seleccionar uno. La fila y sus valores se leen en voz alta y se muestran debajo de la gráfica.
- **En una pantalla táctil:** toca los puntos para agregarlos o soltarlos, o arrastra un recuadro con el dedo.

El panel que aparece debajo de los resultados cuenta las filas, las muestra con las columnas que elijas, y permite **Marcar** las filas con un 1 en una columna nueva o en una que ya marca filas, **Conservar solo estas filas**, como hace [Subconjunto](learn:subset-worksheet), o quitar la selección. Marcar y conservar son un solo paso cada uno, y Deshacer los revierte. Con las marcas en una columna, elígela en **Grupos** en una gráfica, o deja fuera esas filas con Datos › Subconjunto de la hoja.

La selección dura mientras la página está abierta y no se guarda. Cuando cambian los datos con los que se dibujó una gráfica, sus puntos quizá ya no correspondan a las filas, así que StatLab quita la selección y lo dice.

## Errores comunes

- **Borrar los puntos raros porque estropean la recta.** Muchas veces son los más útiles de la gráfica. Primero averigua qué son.
- **Seleccionar hasta que aparezca un patrón.** Con muchas columnas, algo coincidirá por casualidad. Decide qué te convencería y luego compruébalo en piezas nuevas.
- **Quedarse en la etiqueta.** «Cavidad 3» dice dónde, no por qué. La causa estaba en la entrada.
- **Seleccionar en un resultado viejo.** Si los datos cambiaron después de dibujar la gráfica, actualiza primero el resultado.

## Preguntas frecuentes

### ¿Qué es el brushing en estadística?

Es seleccionar puntos en una gráfica y ver las mismas filas resaltadas en las demás. Sirve para explorar datos con muchas columnas, preguntando de cualquier grupo de puntos en qué otra parte se distingue.

### ¿Seleccionar puntos cambia mis resultados?

No. No se vuelve a calcular nada ni se guarda nada. Solo marcar las filas en una columna o conservarlas cambia la hoja de trabajo, y las dos cosas se pueden deshacer.

### ¿Puedo seleccionar puntos en una gráfica de barras o en un histograma?

No. Sus barras representan muchas filas a la vez y algunos de sus números son sumas, así que StatLab ofrece la selección solo donde un punto es una fila. Dibuja en su lugar una gráfica de puntos o de valores individuales de la misma columna.

### ¿Por qué un punto selecciona más de una fila?

Porque la gráfica dibuja ahí varias filas: las tapas con la misma presión y el mismo peso comparten el lugar, y un punto de una gráfica Xbarra es el promedio de todo un subgrupo. La lectura debajo de la gráfica dice a cuántas filas corresponde.
