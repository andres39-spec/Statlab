---
title: Gráfica de superficie 3D: una respuesta sobre dos factores
description: Qué muestra una gráfica de superficie 3D, cómo se construye, un ejemplo de termosellado con una cresta larga y por qué la perspectiva puede engañar.
slug: grafica-de-superficie-3d
category: graphs
tools: graph.3d.surface
related: contour-plot, 3d-wireframe-plot, response-surface-design, response-optimizer, doe-explained
updated: 2026-12-02
---

Una **gráfica de superficie 3D** dibuja una respuesta como un paisaje sobre dos variables: los dos factores forman el piso, la respuesta es la altura y una superficie sombreada une las alturas sobre una cuadrícula. Da una idea inmediata de la forma de una relación: una colina, un valle, una cresta o una silla. Se usa sobre todo para visualizar un modelo ajustado de un [diseño de superficie de respuesta](learn:response-surface-design), junto con una [gráfica de contorno](learn:contour-plot) que muestra la misma superficie desde arriba.

## En palabras sencillas

Imagina un mapa de cerros y valles. Una gráfica de superficie 3D dibuja uno para tu proceso: dos ajustes que puedes cambiar, como la temperatura y el tiempo, van en el piso, y la altura del paisaje es el resultado que obtienes, como la resistencia de un sello. De un vistazo ves dónde el resultado es más alto, dónde el terreno es plano y seguro, y dónde un cambio pequeño en un ajuste mueve mucho el resultado. El paisaje sale de una fórmula ajustada a un experimento, así que muestra lo que la fórmula predice, no cada pieza que mediste.

## Cuándo usarla

- Quieres una primera mirada intuitiva a cómo depende una respuesta de dos factores a la vez.
- Necesitas mostrar a personas no especialistas por qué el mejor ajuste es una región, una cresta o una esquina, y no un solo punto.
- Quieres ver juntas la curvatura y la interacción: una superficie torcida o inclinada indica que los factores interactúan.
- Tienes valores medidos en una cuadrícula regular, como alturas a lo largo de una pieza, y quieres ver su forma general.

## Cómo funciona

1. Pon una cuadrícula sobre los dos factores, por ejemplo 30 × 30 puntos en el rango probado.
2. Calcula la respuesta en cada punto, con la ecuación ajustada o interpolando datos medidos.
3. Une los puntos vecinos en pequeños parches y sombréalos, por lo general con una escala de color ligada a la altura, para que el ojo juzgue la altura por el color además de la posición.
4. Proyecta el resultado en perspectiva desde un ángulo de vista elegido. Una buena herramienta te deja girar la vista.

Una [gráfica de malla 3D](learn:3d-wireframe-plot) es la misma construcción dibujada como una red de líneas sin sombreado. Con más de dos factores, la gráfica fija los demás en valores constantes.

## Ejemplo

Un ingeniero de empaque estudia la resistencia del sello de una bolsa (N/15 mm) contra la temperatura de la mordaza (130 a 170 °C) y el tiempo de sellado (0.4 a 1.2 s). Con unidades codificadas x₁ = (temperatura − 150) / 20 y x₂ = (tiempo − 0.8) / 0.4, el modelo ajustado a un diseño central compuesto es:

```formula
Resistencia = 18 + 3.0x₁ + 2.0x₂ − 2.5x₁² − 0.8x₂² − 1.6x₁x₂
```

Las alturas por las que pasa la superficie, en una cuadrícula gruesa (N/15 mm):

| Tiempo \ Temperatura | 130 °C | 140 °C | 150 °C | 160 °C | 170 °C |
| --- | --- | --- | --- | --- | --- |
| 1.2 s | 15.3 | 17.9 | 19.2 | 19.3 | 18.1 |
| 1.0 s | 14.1 | 17.1 | 18.8 | 19.3 | 18.5 |
| 0.8 s | 12.5 | 15.9 | 18.0 | 18.9 | 18.5 |
| 0.6 s | 10.5 | 14.3 | 16.8 | 18.1 | 18.1 |
| 0.4 s | 8.1 | 12.3 | 15.2 | 16.9 | 17.3 |

En 3D, la superficie sube con fuerza desde la esquina fría y corta (130 °C y 0.4 s, 8.1 N/15 mm) y se aplana en una cresta larga, casi plana, a lo largo del fondo. El punto más alto del modelo es 19.4 N/15 mm en 155.9 °C y 1.18 s, pero la cresta importa más que el pico:

- A lo largo de la cresta, la resistencia casi no cambia: 19.2 con 150 °C y 1.2 s, 19.3 con 160 °C y 1.0 s, 19.0 con 165 °C y 0.95 s.
- A través de la cresta, cae rápido. A 160 °C, bajar el tiempo de 1.0 a 0.4 s pierde 2.4 N/15 mm; a 130 °C, el mismo recorte pierde 6.0.

Las curvaturas confirman la imagen: en la dirección de la cresta la superficie se curva apenas una sexta parte de lo que se curva a través de ella. La resistencia predicha es de al menos 19 N/15 mm en cerca del 14% de la región probada, una franja que va de unos 148 °C con 1.2 s a 165 °C con 0.85 s.

El mensaje práctico es un compromiso: la línea puede operar más caliente con un tiempo de sellado más corto, y ganar velocidad, casi sin perder resistencia, siempre que se mantenga sobre la cresta. El pico está cerca del borde de 1.2 s de la región, así que el ingeniero no debe suponer que la resistencia sigue subiendo con tiempos más largos que los probados.

## Cómo interpretar los resultados

### En palabras sencillas

El sello es más débil en la esquina fría y corta, con unos 8.1, y sube hasta una cresta larga y casi plana cerca de 19. A lo largo de esa cresta puedes cambiar calor por tiempo: con más temperatura y menos tiempo de contacto el sello queda casi igual de fuerte y la línea va más rápido. Al cruzar la cresta la resistencia cae rápido, así que conviene quedarse en ella. El punto más alto está en el borde de lo que se probó, así que no supongas que más tiempo seguiría ayudando.

### Los detalles

- **Primero la forma general.** ¿Es una cúpula, un tazón, una cresta, una silla o un plano inclinado?
- **Dónde la superficie es plana.** Las zonas planas cerca de la cima son ajustes robustos: pequeñas derivas de los factores casi no mueven la respuesta.
- **Dónde es empinada.** Las zonas empinadas son sensibles; evita operar ahí.
- **Torsión.** Si la pendiente de un factor cambia con el otro, los factores interactúan.
- **Números exactos.** Léelos en una gráfica de contorno o en el modelo, no en la vista 3D.

## Errores comunes

- **Confiar en un solo ángulo de vista.** Un pico puede esconder un valle detrás. Gira la gráfica o revisa la gráfica de contorno.
- **Leer alturas en la imagen.** La perspectiva hace que el frente parezca más alto que el fondo. Una vista 3D sirve para la forma, no para los valores.
- **Añadir 3D a datos que no lo necesitan.** Las gráficas de barras y circulares en 3D distorsionan los valores y no aportan nada. Usa 3D solo cuando dos factores continuos realmente definen una superficie.
- **Extrapolar la superficie.** El modelo es una aproximación local; fuera de la región probada, la superficie es una suposición.
- **Olvidar los otros factores.** Con más factores, la gráfica es una rebanada con ajustes fijos; indica cuáles.

## Preguntas frecuentes

### ¿Cuándo uso una gráfica de superficie 3D en lugar de una de contorno?

Usa la superficie para ver y explicar la forma general; usa la [gráfica de contorno](learn:contour-plot) para leer ajustes y valores. Funcionan mejor juntas.

### ¿Qué diferencia hay entre una gráfica de superficie y una de malla?

Una gráfica de superficie sombrea los parches entre las líneas de la cuadrícula; una [gráfica de malla](learn:3d-wireframe-plot) muestra solo las líneas. Las mallas dejan ver a través de la superficie, pero una malla fina se satura.

### ¿Qué significa una cresta en una superficie de respuesta?

Que muchas combinaciones de los dos factores dan casi la misma respuesta. Puedes elegir entre ellas por otros motivos, como costo o velocidad, lo que vuelve útil una cresta en la práctica.

### ¿Puedo hacer una gráfica de superficie 3D con datos experimentales sin un modelo?

Sí, interpolando los puntos medidos sobre una cuadrícula, pero la superficie entre puntos la inventa la interpolación. Un modelo ajustado, revisado por falta de ajuste, es una base más sólida.

### ¿Qué dibuja StatLab con esta tabla?

Gráfica › Gráficas 3D › Gráfica de superficie 3D toma las 25 resistencias como filas de Temperatura, Tiempo de sellado y Resistencia. Cubren cada combinación de las cinco temperaturas y los cinco tiempos, así que StatLab las dibuja tal como son, sin modelo, vistas desde arriba y en ángulo y sombreadas por bandas redondas de resistencia. Nombra la resistencia más alta de la tabla, 19.3 N/15 mm, alcanzada primero con 160 °C y 1.0 s, y la más baja, 8.1 N/15 mm con 130 °C y 0.4 s.
