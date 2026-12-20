---
title: Estudio por atributos del sistema de medición: sesgo y repetición
description: Cómo el método analítico usa piezas de referencia y 20 ensayos por pieza para estimar el sesgo y la repetibilidad de un calibre pasa/no pasa.
slug: estudio-del-sistema-de-medicion-por-atributos
category: msa
tools: stat.quality.gage.attribute
related: attribute-agreement-analysis, gage-linearity-and-bias, measurement-system-analysis-explained, binary-logistic-regression, probability-plot
updated: 2026-12-20
---

Un **estudio del sistema de medición por atributos** mide el sesgo y la repetibilidad de un instrumento que solo dice pasa o no pasa, como un calibre pasa/no pasa, un calibre de herradura, un probador de fugas con umbral fijo o una revisión por visión. Un instrumento así no cambia de veredicto de golpe en el límite de especificación. Cerca del límite, a veces acepta la misma pieza y otras veces la rechaza. El estudio mapea esa zona gris: dónde queda el punto de cambio al 50% del instrumento respecto al límite (sesgo) y qué tan ancha es la zona de veredictos inciertos (repetibilidad). El método que se describe aquí es el método analítico del manual de referencia de MSA automotriz.

## En palabras sencillas

Un calibre pasa/no pasa solo dice si la pieza pasa o no, así que no ves qué tan desviado está. Cerca del límite de especificación no cambia de forma limpia: la misma pieza puede pasar una vez y fallar la siguiente. Un estudio de calibre por atributos mide esa zona gris. Revisa muchas veces piezas de tamaño conocido y encuentra dos cosas: dónde cambia el calibre de rechazar casi siempre a aceptar casi siempre, comparado con el límite, y qué tan ancha es la zona de respuestas mezcladas.

## Cuándo usarlo

- Un instrumento pasa/no pasa decide sobre piezas cercanas a un límite de especificación, y necesitas saber con qué frecuencia acepta piezas malas o rechaza piezas buenas.
- Puedes medir valores de referencia de un conjunto de piezas con un instrumento por variables mucho más preciso que el instrumento por atributos.
- Puedes repetir la revisión pasa/no pasa muchas veces en cada pieza sin cambiarla.
- Para juicios hechos por personas, como la inspección visual, el estudio usual es un [análisis de concordancia de atributos](learn:attribute-agreement-analysis).

## Cómo funciona

1. **Elige piezas de referencia cerca de un límite.** Mide el valor de referencia de cada pieza con un instrumento por variables. Las piezas deben cubrir la región donde cambia el veredicto del instrumento.
2. **Revisa cada pieza m = 20 veces** y cuenta las aceptaciones a. El manual pide al menos ocho piezas, donde la pieza más pequeña se acepte 0 veces, la más grande 20 veces, y al menos seis piezas queden en medio (de 1 a 19 aceptaciones). Agrega piezas hasta que se cumpla.
3. **Ajusta la proporción de aceptación.** Las proporciones crudas de 0 o 1 no se pueden poner en una escala normal, y las proporciones cercanas a los extremos están sesgadas, así que cada una se mueve media cuenta hacia 0.5:

```formula
Pa′ = (a + 0.5) / m   si a/m < 0.5
Pa′ = (a − 0.5) / m   si a/m > 0.5
Pa′ = 0.5             si a/m = 0.5
```

4. **Ajusta la curva de desempeño del instrumento.** Para las piezas con 1 a 19 aceptaciones, junto con la pieza aceptada 0 veces y la aceptada 20 veces más cercanas a ellas, convierte Pa′ en un puntaje normal z = Φ⁻¹(Pa′) y ajusta por mínimos cuadrados una línea recta de z contra el valor de referencia. Si el veredicto del instrumento sigue una curva normal, z = (x − μ)/σ, así que la línea da el punto de cambio μ y la dispersión σ.
5. **Lee el sesgo y la repetibilidad en la curva.**

```formula
sesgo = límite − μ
ancho = x en Pa = 0.995 − x en Pa = 0.005 = 5.15 σ
repetibilidad = ancho / 1.08
t = 31.3 × |sesgo| / repetibilidad,   19 grados de libertad
```

Un sesgo positivo pone el punto de cambio debajo del límite. El factor de ajuste 1.08 y la constante 31.3 vienen de las simulaciones del manual para su diseño (20 ensayos, 6 piezas en medio, una en cada extremo), así que la prueba t vale solo para ese diseño; para otros diseños, la prueba de regresión de la propia línea, de z = 0 en el límite, es la revisión usual. Un ajuste de máxima verosimilitud (probit) de la misma curva, como en una [regresión logística binaria](learn:binary-logistic-regression) con enlace normal, es una alternativa común a la línea de mínimos cuadrados.

## Ejemplo

Una flecha de 10.000 ± 0.020 mm se revisa en su diámetro mínimo (LEI = 9.980 mm) con un calibre de herradura pasa/no pasa. Ocho flechas se midieron en un comparador de banco de precisión, y luego cada una se revisó 20 veces con el calibre de herradura, en orden aleatorio:

| Flecha | Referencia (mm) | Aceptada (de 20) | a/m | Pa′ | z |
| --- | --- | --- | --- | --- | --- |
| 1 | 9.9735 | 0 | 0.00 | 0.025 | −1.960 |
| 2 | 9.9750 | 1 | 0.05 | 0.075 | −1.440 |
| 3 | 9.9765 | 3 | 0.15 | 0.175 | −0.935 |
| 4 | 9.9780 | 7 | 0.35 | 0.375 | −0.319 |
| 5 | 9.9795 | 9 | 0.45 | 0.475 | −0.063 |
| 6 | 9.9810 | 17 | 0.85 | 0.825 | 0.935 |
| 7 | 9.9825 | 19 | 0.95 | 0.925 | 1.440 |
| 8 | 9.9840 | 20 | 1.00 | 0.975 | 1.960 |

```chart
{"type": "scatter", "title": "Puntaje normal de la proporción de aceptación ajustada contra el valor de referencia", "x": [9.9735, 9.975, 9.9765, 9.978, 9.9795, 9.981, 9.9825, 9.984], "y": [-1.96, -1.44, -0.935, -0.319, -0.063, 0.935, 1.44, 1.96], "fit": true, "xLabel": "Diámetro de referencia (mm)", "yLabel": "z = Φ⁻¹(Pa′)"}
```

La flecha 1 es la pieza nunca aceptada y la flecha 8 la siempre aceptada, así que las ocho van en la línea. La línea de mínimos cuadrados es z = −3777.58 + 378.558 × x (R² = 99.13%), así que:

- Punto de cambio μ = 3777.58/378.558 = 9.97888 mm; σ = 1/378.558 = 0.00264 mm.
- Sesgo = 9.980 − 9.97888 = 0.00112 mm, unos 1.1 µm, el punto de cambio debajo del límite.
- Los puntos de 0.5% y 99.5% son 9.97207 y 9.98568 mm, un ancho de 0.01361 mm, 34% de la tolerancia de 0.040 mm, y la repetibilidad es 0.01361/1.08 = 0.01260 mm.
- t = 31.3 × 0.00112/0.01260 = 2.79 con 19 grados de libertad, p = 0.012.

```chart
{"type": "lines", "title": "Curva de desempeño del instrumento: proporción de aceptación observada y ajustada", "x": ["9.9735", "9.9750", "9.9765", "9.9780", "9.9795", "9.9810", "9.9825", "9.9840"], "series": [{"name": "a/m observada", "y": [0, 0.05, 0.15, 0.35, 0.45, 0.85, 0.95, 1]}, {"name": "Curva ajustada", "y": [0.021, 0.071, 0.184, 0.37, 0.593, 0.789, 0.915, 0.974]}], "xLabel": "Diámetro de referencia (mm)", "yLabel": "Probabilidad de aceptación"}
```

En StatLab, **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Estudio del sistema de medición por atributos** toma el valor de referencia de cada pieza con sus aceptaciones, o la respuesta de cada revisión en una fila por revisión, y el límite; imprime la tabla de arriba, la línea, el sesgo, la repetibilidad, la prueba (la del manual para su diseño, o la de regresión) y las dos gráficas.

## Cómo interpretar los resultados

### En palabras sencillas

El calibre de herradura cambia cerca de 1.1 micrómetros abajo del tamaño mínimo permitido, así que deja pasar ejes un poco chicos: un eje justo en el límite pasa unas 66 veces de cada 100 en lugar de la mitad. Esa diferencia es más de lo que el azar en 20 revisiones de cada eje explicaría. La zona de respuestas mezcladas cubre cerca de un tercio de la tolerancia, y un eje 5 micrómetros más chico de lo permitido todavía pasa unas 7 veces de cada 100. Si los ejes chicos importan, mueve el punto de cambio del calibre arriba del límite o mide las piezas cercanas al límite con un instrumento que dé un número.

### Los detalles

- **El instrumento acepta flechas un poco abajo de medida.** Su punto de 50% está 1.1 µm abajo del límite, un sesgo de 0.00112 mm. Una flecha exactamente en el LEI se acepta con probabilidad Φ(0.43) = 0.66, no el 0.5 que daría un instrumento centrado.
- **El sesgo es real.** La t del manual, 2.79 con 19 grados de libertad, da p = 0.012, menor que 0.05. Un ajuste probit de máxima verosimilitud da un panorama parecido: μ = 9.9790 mm, σ = 0.0022 mm.
- **La zona gris es ancha.** Alrededor de un tercio de la tolerancia queda en la zona donde el veredicto es incierto. La repetibilidad es 0.0126 mm, y una flecha 0.005 mm abajo del límite todavía se acepta 7.1% de las veces.
- **Qué hacer.** Si aceptar flechas abajo de medida importa, reajusta el calibre para que su punto de cambio quede arriba del límite (una banda de protección), o revisa las piezas cercanas al límite con un instrumento por variables.

## Errores comunes

- **Elegir piezas de referencia demasiado separadas.** Si cada pieza se acepta 0 o 20 veces, no hay nada que ajustar. Agrega piezas en la región de transición.
- **Usar valores de referencia de un instrumento no mejor que el de atributos.** La referencia debe ser mucho más precisa que el ancho que intentas medir.
- **Estudiar solo un límite cuando importan los dos.** Un calibre de dos lados necesita un estudio en cada límite; las curvas pueden diferir.
- **Leer una curva con pocos ensayos como si fuera precisa.** Con 20 ensayos por pieza, cada proporción tiene un error estándar de hasta 0.11.

## Preguntas frecuentes

### ¿Por qué 20 ensayos por pieza?

Equilibra esfuerzo y precisión. El factor de ajuste 1.08 y la constante 31.3 de la prueba t del manual están ligados a 20 ensayos, así que con otra m la prueba que hay que leer es la de regresión.

### ¿Por qué mover las proporciones media cuenta hacia 0.5?

Una proporción cruda de 0 o 1 tiene un puntaje normal infinito, y los conteos pequeños están sesgados hacia los extremos. La corrección de media cuenta mantiene finitos todos los puntos y reduce ese sesgo.

### ¿En qué se diferencia del análisis de concordancia de atributos?

Este estudio usa una referencia por variables y un instrumento mecánico, y reporta el sesgo y la repetibilidad en unidades de medición. El [análisis de concordancia de atributos](learn:attribute-agreement-analysis) compara los juicios de las personas entre sí y con un estándar, y reporta tasas de concordancia y kappa.

### ¿Puedo usar más de ocho piezas?

Sí. Más piezas en la región de transición hacen más estable la línea ajustada. El requisito es al menos seis con entre 1 y 19 aceptaciones.
