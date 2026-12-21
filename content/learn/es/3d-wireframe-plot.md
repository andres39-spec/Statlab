---
title: Gráfica de malla 3D: una superficie vista como red
description: Qué muestra una gráfica de malla 3D, cómo se construye con datos en cuadrícula y un ejemplo de planitud donde la malla revela una placa torcida.
slug: grafica-de-malla-3d
category: graphs
tools: graph.3d.wireframe
related: 3d-surface-plot, contour-plot, heatmap, wafer-plot, response-surface-design
updated: 2026-12-02
---

Una **gráfica de malla 3D** dibuja una superficie como una red de líneas: cada línea sigue la respuesta a lo largo de una fila o una columna de una cuadrícula sobre dos variables, y en conjunto las líneas delinean la forma. Es una [gráfica de superficie 3D](learn:3d-surface-plot) sin sombreado, así que puedes ver a través de ella las partes de atrás. Sirve para cuadrículas de valores medidos, como alturas a lo largo de una placa o temperaturas en un molde, y también para modelos ajustados.

## En palabras sencillas

Imagina que tiendes una red de pesca sobre una superficie y luego miras solo la red. Una gráfica de malla 3D hace eso con números: une con líneas las alturas medidas en una cuadrícula, así que la malla muestra la forma, un tazón, una cúpula o una torcedura, y puedes ver a través de ella hasta el fondo. Responde preguntas como qué tan plana está una placa o cómo se reparte el calor en un molde.

## Cuándo usarla

- Tienes mediciones en una cuadrícula regular, por ejemplo de una máquina de medición por coordenadas (CMM), y quieres ver la forma general: arqueo, torsión, concavidad o escalón.
- Quieres comparar la forma de una superficie con una referencia, como una pieza antes y después de un relevado de esfuerzos.
- Necesitas ver la parte de atrás de una superficie que una gráfica sombreada escondería.
- Quieres una imagen de un modelo ajustado con una cuadrícula gruesa en la que se pueda seguir cada línea.

## Cómo funciona

1. Organiza la respuesta como una tabla: filas para una variable, columnas para la otra, una altura en cada celda.
2. Coloca cada valor en su posición (x, y) y su altura z.
3. Une los puntos vecinos de cada fila con una línea, y los de cada columna con otra. El resultado es una red de cuadriláteros.
4. Proyecta la red en perspectiva desde un ángulo elegido. La eliminación de líneas ocultas, si está disponible, quita las líneas de atrás para que el frente se lea con claridad.

Una malla gruesa (de 5 × 5 a 15 × 15) permite seguir cada línea. Con cuadrículas finas las líneas se funden en una masa oscura, y funciona mejor una superficie sombreada o una [gráfica de contorno](learn:contour-plot).

## Ejemplo

Un taller termina una placa de sujeción de aluminio de 400 × 400 mm con una tolerancia de planitud de 15 µm. Una CMM palpa la cara superior en una cuadrícula de 100 mm, 25 puntos, y reporta alturas en µm relativas a la primera esquina:

| y \ x | 0 mm | 100 mm | 200 mm | 300 mm | 400 mm |
| --- | --- | --- | --- | --- | --- |
| 400 mm | −13.6 | −8.0 | −1.9 | 4.1 | 9.3 |
| 300 mm | −10.7 | −6.5 | −3.5 | 0.7 | 3.9 |
| 200 mm | −6.5 | −5.8 | −4.3 | −3.1 | −0.8 |
| 100 mm | −2.9 | −4.5 | −4.6 | −5.7 | −6.9 |
| 0 mm | 0.0 | −3.4 | −6.3 | −10.6 | −11.0 |

Como forma, la tabla es difícil de leer. En una gráfica de malla, cinco líneas corren a lo largo de x y cinco a lo largo de y. Dos esquinas, en (0, 0) y (400, 400), quedan altas, y las otras dos, en (0, 400) y (400, 0), quedan bajas: la malla forma una silla. La placa está torcida, no arqueada.

Los números detrás de la imagen:

- **El pico a valle crudo** es 9.3 − (−13.6) = 22.9 µm. Parte de eso es inclinación: la placa no quedó perfectamente nivelada en la mesa de la CMM, y la inclinación no es un error de planitud.
- **Al quitar el plano de mejor ajuste** (mínimos cuadrados) se elimina la inclinación. Las alturas restantes en las esquinas son +8.9 y +8.6 µm en (0, 0) y (400, 400), y −8.7 y −7.7 µm en las otras dos. Su pico a valle es 17.7 µm.
- **La planitud de zona mínima**, la distancia entre los dos planos paralelos más cercanos que encierran todos los puntos (la definición de las tolerancias geométricas), es un poco menor, unos 17.0 µm, todavía por encima de la tolerancia de 15 µm.

Una malla de los residuos, después de quitar el plano, muestra la torsión con más claridad todavía. Una torsión así suele venir de la sujeción durante el maquinado o de esfuerzos residuales liberados después del último corte, así que los siguientes pasos son revisar la secuencia de sujeción y considerar un relevado de esfuerzos antes del acabado.

## Cómo interpretar los resultados

### En palabras sencillas

La placa está torcida, no curvada como un tazón: dos esquinas opuestas quedan altas y las otras dos bajas, como una silla de montar. Al quitar la inclinación que tenía la placa sobre la mesa de medición, sus puntos más alto y más bajo quedan a unos 17 micrómetros, más que los 15 que permite el plano, así que la placa no pasa. Una torcedura así suele venir de cómo se sujetó la placa mientras se maquinaba, así que revisa primero la sujeción.

### Los detalles

- **Forma general.** Un tazón o una cúpula indican arqueo; esquinas opuestas arriba y abajo indican torsión; un escalón repentino en las líneas indica una ceja o un problema de medición.
- **Inclinación contra forma.** Una superficie plana pero inclinada es un tema de montaje, no de forma. Quita el plano de mejor ajuste antes de juzgar la forma.
- **Protuberancias locales.** Un solo nodo elevado puede ser una rebaba, una viruta bajo el palpador o una lectura mala. Revísalo.
- **Escala.** El eje vertical suele estar amplificado miles de veces respecto al tamaño de la placa; una silla que se ve dramática puede ser de unos cuantos micrómetros.

## Errores comunes

- **Tomar la altura amplificada como real.** Revisa siempre la escala vertical y sus unidades.
- **Juzgar la planitud con las alturas crudas.** El pico a valle crudo incluye la inclinación y exagera el error de planitud.
- **Una malla demasiado fina.** Cientos de líneas se vuelven un borrón. Aligera la cuadrícula para la gráfica, o cambia a una superficie sombreada o un mapa de contorno.
- **Confiar en la interpolación entre puntos lejanos.** Con 100 mm de separación, una abolladura angosta entre puntos de la cuadrícula es invisible. La separación limita lo que la gráfica puede mostrar.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de malla y una de superficie?

Ambas dibujan la misma cuadrícula en 3D. Una malla muestra solo las líneas, así que puedes ver a través de ella; una [gráfica de superficie](learn:3d-surface-plot) rellena y sombrea los parches, lo que se lee mejor con cuadrículas finas pero esconde lo que hay detrás.

### ¿Cómo se calcula la planitud con puntos de CMM?

En sentido estricto, como la distancia de zona mínima: la menor separación entre dos planos paralelos que contienen todos los puntos medidos. El pico a valle respecto a un plano de mínimos cuadrados es una aproximación común, un poco mayor.

### ¿Qué tamaño de cuadrícula funciona mejor en una malla?

Más o menos de 5 × 5 a 15 × 15 líneas. Menos esconden la forma; más se vuelven una red densa difícil de seguir.

### ¿Puedo graficar un modelo ajustado como malla?

Sí. Evalúa el modelo en una cuadrícula y dibújalo como datos medidos. Para leer ajustes exactos, añade una [gráfica de contorno](learn:contour-plot).

### ¿Qué dibuja StatLab con estas alturas?

Gráfica › Gráficas 3D › Gráfica de malla 3D toma las 25 alturas como filas de X, Y y Altura. Cubren cada combinación de las cinco posiciones en X y las cinco en Y, así que StatLab dibuja la red por ellas tal como se midieron, sin suavizar. Nombra el punto más alto, 9.3 µm en X 400 y Y 400 mm, y el más bajo, −13.6 µm en X 0 y Y 400 mm, los dos en el borde de la placa.
