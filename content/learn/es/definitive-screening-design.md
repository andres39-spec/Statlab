---
title: Diseño de cribado definitivo: qué es, con ejemplo
description: Cómo un diseño de cribado definitivo prueba muchos factores en tres niveles con pocas corridas, los factores ficticios y un ejemplo de soldadura láser.
slug: diseno-de-cribado-definitivo
category: doe
tools: stat.doe.screening.definitive, stat.doe.screening.analyze
related: screening-design, factorial-design, response-surface-design, regression-analysis, optimal-design, doe-explained
updated: 2026-12-27
---

Un **diseño de cribado definitivo** (DSD, por sus siglas en inglés) es un experimento pequeño que prueba muchos factores numéricos en tres niveles cada uno, bajo, medio y alto, con unas dos corridas por factor. Ningún efecto principal se mezcla con otro ni con ninguna interacción de dos factores o cuadrado, así que encuentra los pocos factores que importan y muestra cuáles tienen su mejor ajuste dentro del rango. Bradley Jones y Christopher Nachtsheim lo propusieron en 2011.

## En palabras sencillas

Imagina a un cocinero con seis cosas que ajustar en una receta y tiempo para solo diecisiete pruebas. Cambiar una cosa a la vez nunca mostraría que dos de ellas trabajan juntas, ni que una queda mejor en un punto medio. Este diseño cambia muchos ajustes a la vez, en pares de pruebas opuestas: lo que una prueba pone alto, su pareja lo pone bajo. Las pruebas opuestas permiten leer con claridad el empuje propio de cada ajuste, y las pruebas con un ajuste a la mitad muestran si puede haber demasiado de algo bueno. Al final, el cocinero sabe de qué pocos ajustes preocuparse y más o menos dónde ponerlos.

## Cuándo usarlo

- Tienes seis o más factores, casi todos números que puedes poner en un valor intermedio.
- Sospechas que algún factor tiene un pico o un valle dentro de su rango, algo que un [diseño de cribado](learn:screening-design) de dos niveles apenas insinúa.
- Esperas que solo unos pocos factores importen. Con muchos efectos activos, las interacciones y los cuadrados se mezclan demasiado entre sí para separarlos.
- Con cuatro factores o menos, un [factorial](learn:factorial-design) con puntos centrales o un [diseño de superficie de respuesta](learn:response-surface-design) suele rendir más con un número parecido de corridas.

## Cómo funciona

El diseño parte de una **matriz de conferencia** C: una tabla cuadrada de orden m con 0 en la diagonal, −1 y +1 en lo demás, y columnas ortogonales entre sí.

```formula
C′C = (m − 1)·I
Diseño = C, luego −C, luego una fila de ceros: 2m + 1 corridas para m factores
```

Cada fila de C y su imagen en −C son un **par opuesto**: los mismos ajustes con todos los signos invertidos. En cada par, un factor está en su nivel medio. De ahí salen sus propiedades:

- **Los efectos principales son ortogonales**, así que cada uno se estima como si los demás no estuvieran.
- **Los efectos principales están libres de toda interacción de dos factores y de todo cuadrado.** Invertir todos los signos cambia la columna de un efecto principal y deja igual un producto de dos columnas, así que nunca se traslapan.
- **Los cuadrados se pueden estimar**, porque cada factor se corre en tres niveles.
- **Las interacciones y los cuadrados están parcialmente correlacionados entre sí**, nunca por completo. Es el precio de tan pocas corridas.

Con seis factores o más, las corridas sostienen un modelo cuadrático completo en cualesquiera tres de ellos.

**Factores ficticios.** Solo hay matrices de conferencia de orden par, así que un número impar de factores toma la siguiente y deja fuera una columna. Las columnas que quedan fuera, llamadas factores ficticios, cuestan corridas pero dan grados de libertad para el error que ningún efecto puede alterar. Construir el diseño para dos factores más de los que tienes, cuatro corridas más, suele valer la pena: con 2m + 1 corridas para exactamente m factores quedan pocos grados de libertad cuando el modelo tiene varios efectos.

**Factores de dos niveles.** Un proveedor no tiene punto medio. Como mostraron Jones y Nachtsheim en 2013, sus ceros se vuelven bajo y alto, opuestos en cada par, y las corridas centrales también van en pares. Los efectos principales siguen libres de interacciones y cuadrados, y quedan un poco correlacionados entre sí.

**El análisis.** Hay más términos candidatos que corridas (con seis factores, 6 efectos principales, 6 cuadrados y 15 interacciones para 17 corridas), así que los términos se eligen paso a paso, como en la [regresión](learn:regression-analysis) por pasos. A partir de la constante sola, entra el término que más explica, y entre los modelos del camino se conserva el de menor AICc. El AICc premia un buen ajuste y cobra por cada término. Con **herencia**, una interacción o un cuadrado solo puede entrar después de sus efectos principales.

## Ejemplo

Un taller suelda con láser lengüetas de cobre a celdas de batería. Seis ajustes podrían afectar la fuerza de desprendimiento de la soldadura: A, potencia del láser (320 a 400 W); B, velocidad de soldadura (80 a 120 mm/s); C, desfase del foco (−0.4 a 0.4 mm); D, flujo de gas (10 a 20 L/min); E, fuerza de sujeción (40 a 80 N); y F, ancho de oscilación (0.2 a 0.6 mm). El equipo construye el diseño para ocho factores y deja dos fuera, lo que da 17 corridas, hechas en orden aleatorio. Aquí están en el orden propio del diseño, con la fuerza en newtons.

| Corrida | A | B | C | D | E | F | Fuerza |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 360 | 120 | 0.4 | 20 | 80 | 0.6 | 39.1 |
| 2 | 360 | 80 | −0.4 | 10 | 40 | 0.2 | 43.5 |
| 3 | 320 | 100 | −0.4 | 10 | 80 | 0.2 | 33.4 |
| 4 | 400 | 100 | 0.4 | 20 | 40 | 0.6 | 48.2 |
| 5 | 320 | 120 | 0 | 10 | 40 | 0.6 | 35.7 |
| 6 | 400 | 80 | 0 | 20 | 80 | 0.2 | 52.7 |
| 7 | 320 | 120 | 0.4 | 15 | 40 | 0.2 | 32.6 |
| 8 | 400 | 80 | −0.4 | 15 | 80 | 0.6 | 45.2 |
| 9 | 320 | 80 | 0.4 | 20 | 60 | 0.2 | 43.3 |
| 10 | 400 | 120 | −0.4 | 10 | 60 | 0.6 | 44.0 |
| 11 | 320 | 120 | −0.4 | 20 | 80 | 0.4 | 28.9 |
| 12 | 400 | 80 | 0.4 | 10 | 40 | 0.4 | 48.3 |
| 13 | 320 | 80 | 0.4 | 10 | 80 | 0.6 | 43.7 |
| 14 | 400 | 120 | −0.4 | 20 | 40 | 0.2 | 42.8 |
| 15 | 320 | 80 | −0.4 | 20 | 40 | 0.6 | 39.8 |
| 16 | 400 | 120 | 0.4 | 10 | 80 | 0.2 | 46.4 |
| 17 | 360 | 100 | 0 | 15 | 60 | 0.4 | 46.1 |

Elegir por AICc entre los 27 términos, con herencia, va así:

| Paso | Entra | Valor p al entrar | AICc |
| --- | --- | --- | --- |
| Inicio | La constante sola | | 114.71 |
| 1 | A | 0.0006 | 104.04 |
| 2 | B | 0.0010 | 93.84 |
| 3 | C | 0.027 | 91.34 |
| 4 | C² | 0.028 | 89.16 |
| 5 | AB | < 0.001 | 47.91 |
| 6 | AC | 0.305 | 53.58 |

El menor AICc está en el paso 5, así que el modelo tiene A, B, C, C² y AB:

| Término | Efecto | Coeficiente | Error estándar | t |
| --- | --- | --- | --- | --- |
| Constante | | 46.34 | 0.35 | 133.6 |
| A: potencia | 10.03 | 5.01 | 0.15 | 33.2 |
| B: velocidad | −6.71 | −3.36 | 0.15 | −22.2 |
| C: foco | 3.43 | 1.71 | 0.15 | 11.3 |
| C² | | −5.30 | 0.39 | −13.7 |
| AB | 4.53 | 2.27 | 0.18 | 12.9 |

La desviación estándar del error es S = 0.565 N con 11 grados de libertad, y R² es 99.45%.

```chart
{"type": "lines", "title": "Fuerza que espera el modelo según la velocidad, con dos potencias del láser y el foco en 0", "x": ["80", "90", "100", "110", "120"], "series": [{"name": "320 W", "y": [46.95, 44.14, 41.33, 38.52, 35.71]}, {"name": "400 W", "y": [52.45, 51.90, 51.36, 50.81, 50.27]}], "xLabel": "Velocidad (mm/s)", "yLabel": "Fuerza (N)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Tres de los seis ajustes mueven la resistencia de la soldadura: los watts del láser, la velocidad de soldadura y el foco. Pasar de 320 a 400 watts suma unos 10 newtons, y pasar de 80 a 120 milímetros por segundo quita unos 6.7. Pero esos dos trabajan juntos: con el láser a 320 watts, la velocidad mayor cuesta unos 11.2 newtons, y a 400 watts solo unos 2.2. El foco queda mejor dentro de su rango que en un extremo, cerca de 0.06 milímetros: su punto medio da unos 5.3 newtons más que sus dos extremos en promedio.

El flujo de gas, la fuerza de sujeción y el ancho de oscilación no hicieron una diferencia que este experimento pudiera ver, así que ponlos donde salgan más baratos. Con tan pocas pruebas, algunos efectos se parecen: que los watts y la velocidad trabajen juntos se vería casi igual que si lo hicieran el foco y la fuerza de sujeción. Como los watts y la velocidad importan por sí mismos, y la fuerza de sujeción no, la primera historia es la más probable. Lo siguiente son unas cuantas soldaduras nuevas a 400 watts, 120 milímetros por segundo y un foco cerca de 0.06 milímetros, donde el modelo espera unos 50.4 newtons. Si salen cerca de eso, el taller puede soldar rápido y con fuerza.

### Los detalles

- **Los efectos principales se sostienen solos.** Cada uno es ortogonal a los demás y está libre de todo término de segundo orden, así que A, B y C conservarían estas estimaciones con cualquier otro término en el modelo.
- **AB suaviza el costo de la velocidad.** El efecto de la velocidad es −6.71 − 4.53 = −11.25 N a 320 W y −6.71 + 4.53 = −2.18 N a 400 W.
- **C² es un máximo.** Su coeficiente es negativo, y el mejor foco es −1.714 / (2 × −5.296) = 0.162 en unidades codificadas, 0.065 mm.
- **Mira los términos parecidos.** De los que quedaron fuera, AD es el más parecido a C² (r = −0.37) y CE el más parecido a AB (r = 0.67). CE tendría que actuar con E inactivo, lo que la herencia hace poco probable, no imposible.
- **Los valores p favorecen a los términos elegidos**, porque se eligieron por verse grandes. La prueba son las corridas de confirmación.
- **Elegidos por BIC, o con un valor p generoso, se quedarían más términos.** En diseños tan pequeños el BIC cobra muy poco por término, así que aquí se usa el AICc.

## Errores comunes

- **Leer las interacciones como si fuera un factorial.** Se mezclan en parte entre sí y con los cuadrados. Se pueden separar dos o tres claras, no diez.
- **Usarlo con factores que son casi todos categorías.** Con varios factores de dos niveles, un diseño de [Plackett-Burman](learn:screening-design) o un factorial es más sencillo e igual de bueno.
- **Poner los niveles muy juntos "por seguridad".** Un efecto se nota más cuanto más separados están los niveles, y el nivel medio detecta la curvatura aunque el rango sea amplio.
- **Hacer solo 2m + 1 corridas para m factores.** Sin factores ficticios, el error se juzga con los efectos que queden fuera.
- **Detenerse en el cribado.** Vuelve a correr los mejores ajustes antes de cambiar el proceso.

## Preguntas frecuentes

### ¿Cuántas corridas necesita un diseño de cribado definitivo?

El doble del orden de su matriz de conferencia más la corrida central: 13 para 5 o 6 factores, 17 para 7 u 8, 21 para 9 o 10 y 25 para 11 o 12. Dos factores ficticios agregan cuatro corridas. No hay matriz de conferencia de orden 22, así que 21 y 22 factores toman la de orden 24.

### ¿Es mejor que un diseño de Plackett-Burman?

Con factores numéricos, casi siempre: sus efectos principales están libres de las interacciones y detecta la curvatura. Un Plackett-Burman necesita menos corridas, 12 para hasta 11 factores, y sirve para factores de dos niveles.

### ¿Puedo usarlo en lugar de un diseño de superficie de respuesta?

A veces. Si resultan activos tres factores o menos, las mismas corridas ajustan un modelo cuadrático completo en ellos, como en el ejemplo. Si hay más activos, agrega corridas, por ejemplo con un [diseño óptimo](learn:optimal-design), o corre un diseño de superficie de respuesta con ellos.

### ¿Se pueden hacer las corridas por bloques?

Sí. Cada bloque lleva pares opuestos completos y una corrida central propia, así que las diferencias entre bloques no tocan los efectos principales.
