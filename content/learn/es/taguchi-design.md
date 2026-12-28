---
title: Diseño de Taguchi: arreglos ortogonales y relación señal/ruido
description: Cómo funcionan los diseños de Taguchi: arreglos ortogonales, arreglos interno y externo, relaciones señal/ruido, un ejemplo con L9 y las principales críticas.
slug: diseno-de-taguchi
category: doe
tools: stat.doe.taguchi.create, stat.doe.taguchi.analyze
related: doe-explained, factorial-design, response-surface-design, main-effects-plot, screening-design
updated: 2026-12-02
---

Un **diseño de Taguchi** es un experimento de **diseño robusto**: elegir los ajustes de los factores de control para que el producto o el proceso funcione bien aunque varíen factores de ruido que no puedes controlar, como lotes de material, temperatura ambiente o desgaste. Usa **arreglos ortogonales** (L4, L8, L9, L12, L18 y otros) para los factores de control, repite cada corrida en varias condiciones de ruido y resume cada corrida con una **relación señal/ruido (S/N)**. El enfoque viene del trabajo de Genichi Taguchi en la industria japonesa desde la década de 1950.

## En palabras sencillas

Algunas cosas no se pueden controlar: los lotes de material, la temperatura del cuarto, el desgaste. Un diseño robusto elige los ajustes que sí puedes controlar para que el producto funcione bien sin importar lo que hagan esas cosas no controladas, como una receta que sale bien en cualquier horno. Este tipo de experimento prueba los ajustes controlables en un patrón compacto, repite cada corrida bajo varias condiciones no controladas, y califica cada corrida tanto por qué tan bueno como por qué tan parejo es el resultado.

## Cuándo usarlo

- Tu meta es reducir la sensibilidad al ruido, no solo mover la media.
- Puedes identificar factores de ruido y variarlos a propósito en el experimento, por ejemplo probando cada ajuste con material de tres lotes.
- Tu equipo o tu cliente ya trabaja con arreglos ortogonales y relaciones S/N y necesitas resultados en esa forma.
- Te parece razonable suponer que las interacciones entre factores de control son pequeñas, o ya verificaste ese supuesto.

## Cómo funciona

**Arreglos ortogonales.** Un arreglo como el L9 tiene 9 corridas y hasta cuatro columnas de tres niveles; cada par de columnas contiene cada combinación de niveles el mismo número de veces. El L9 que se usa abajo es una fracción 3⁴⁻²: los cuatro efectos principales están balanceados, pero las interacciones entre factores quedan mezcladas en las otras columnas.

**Arreglos interno y externo.** Los factores de control van en el arreglo interno. Cada corrida interna se repite en las condiciones de un arreglo externo de factores de ruido, aquí tres lotes de cable. Eso da varias respuestas por corrida, y la dispersión entre ellas mide la sensibilidad al ruido.

**Relaciones señal/ruido.** Las respuestas y₁ a yₙ de cada corrida se convierten en un número en decibeles, elegido según el tipo de meta:

```formula
Menor es mejor:   S/N = −10 log₁₀( Σ yᵢ² / n )
Mayor es mejor:   S/N = −10 log₁₀( Σ (1/yᵢ²) / n )
Nominal es mejor: S/N = 10 log₁₀( ȳ² / s² )
```

En todos los casos, una S/N mayor es mejor. El análisis promedia la S/N en cada nivel de cada factor, elige el mejor nivel y predice la S/N en los ajustes elegidos sumando las ganancias de cada nivel a la media global. En problemas de nominal es mejor se sigue un enfoque de dos pasos: maximizar la S/N y luego usar un factor que mueva la media sin afectar la S/N para llevar la media a la meta.

## Ejemplo

Una planta de arneses engarza terminales en cable, y la fuerza de extracción debe ser alta sin importar qué lote de cable llegue. Cuatro factores de control de tres niveles van en un L9: A, altura de engarce (1.30, 1.25, 1.20 mm); B, longitud de pelado (4.0, 4.5, 5.0 mm); C, velocidad de prensa (100, 150, 200 golpes/min); D, tipo de yunque (I, II, III). Cada corrida se engarza en cable de tres lotes (N1 a N3). La respuesta es la fuerza de extracción en newtons, mayor es mejor.

| Corrida | A | B | C | D | N1 | N2 | N3 | Media | S/N (dB) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | 1 | 1 | 1 | 101 | 112 | 119 | 110.7 | 40.82 |
| 2 | 1 | 2 | 2 | 2 | 110 | 113 | 118 | 113.7 | 41.10 |
| 3 | 1 | 3 | 3 | 3 | 103 | 111 | 120 | 111.3 | 40.88 |
| 4 | 2 | 1 | 2 | 3 | 112 | 122 | 131 | 121.7 | 41.65 |
| 5 | 2 | 2 | 3 | 1 | 119 | 124 | 132 | 125.0 | 41.91 |
| 6 | 2 | 3 | 1 | 2 | 119 | 128 | 134 | 127.0 | 42.04 |
| 7 | 3 | 1 | 3 | 2 | 111 | 123 | 132 | 122.0 | 41.66 |
| 8 | 3 | 2 | 1 | 3 | 124 | 128 | 134 | 128.7 | 42.18 |
| 9 | 3 | 3 | 2 | 1 | 120 | 129 | 135 | 128.0 | 42.11 |

S/N promedio por nivel (dB):

| Factor | Nivel 1 | Nivel 2 | Nivel 3 | Rango |
| --- | --- | --- | --- | --- |
| A: Altura de engarce | 40.93 | 41.87 | 41.98 | 1.05 |
| B: Longitud de pelado | 41.38 | 41.73 | 41.68 | 0.35 |
| C: Velocidad de prensa | 41.68 | 41.62 | 41.49 | 0.19 |
| D: Tipo de yunque | 41.62 | 41.60 | 41.57 | 0.05 |

```chart
{"type": "lines", "title": "S/N media por nivel de factor, fuerza de extracción", "x": ["Nivel 1", "Nivel 2", "Nivel 3"], "series": [{"name": "A: Altura de engarce", "y": [40.93, 41.87, 41.98]}, {"name": "B: Longitud de pelado", "y": [41.38, 41.73, 41.68]}, {"name": "C: Velocidad de prensa", "y": [41.68, 41.62, 41.49]}, {"name": "D: Tipo de yunque", "y": [41.62, 41.6, 41.57]}], "xLabel": "Nivel", "yLabel": "Relación S/N (dB)"}
```

La S/N media global es 41.60 dB. Elegir A en el nivel 3 y B en el nivel 2 predice 41.60 + (41.98 − 41.60) + (41.73 − 41.60) = 42.12 dB. La corrida 8, que tiene A3 y B2, dio 42.18 dB, consistente con la predicción. C y D tienen poco efecto, así que puedes fijarlos por velocidad o por costo de herramental.

**Estadísticas › DOE › Diseño de Taguchi › Analizar diseño de Taguchi** de StatLab imprime estas tablas para la razón, las medias y las desviaciones estándar, con el delta y el rango de cada factor. Su predicción suma la ganancia de cada factor en su mejor nivel, también la de C y D: 42.22 dB y una media de 129.3 N. Con cuatro factores en las cuatro columnas del L9 no queda error, así que no da valores p; deja una columna vacía para probar los factores.

## Cómo interpretar los resultados

### En palabras sencillas

La altura de engarce es la que más importa: bajarla de 1.30 a 1.25 mm sube la calificación casi un punto completo, y seguir hasta 1.20 añade poco. El largo de pelado importa menos para la calificación pero más para la uniformidad: con 4.5 mm la fuerza de extracción varía menos de un lote de cable a otro, unos 5 N contra 8 a 10 N con los otros largos. La velocidad de la prensa y el tipo de yunque casi no importan, así que fíjalos por velocidad o costo de herramienta. La mejor combinación predice una calificación de unos 42.1; confírmala con engarces reales, porque una gran diferencia significaría que los ajustes se afectan entre sí.

### Los detalles

- **La altura de engarce domina.** Pasar de 1.30 a 1.25 mm sube la S/N casi 1 dB; seguir hasta 1.20 mm agrega poco.
- **Mira también la media y la dispersión por separado.** En estas nueve corridas, la S/N y la fuerza media tienen una correlación de r = 0.999: aquí la relación de mayor es mejor mide sobre todo la media. La información de robustez se ve más clara en la desviación estándar entre lotes de cable. Promediada por nivel de B, es de 9.7 N con 4.0 mm, 5.2 N con 4.5 mm y 7.9 N con 5.0 mm. La longitud de pelado de 4.5 mm hace el engarce menos sensible al lote de cable, un resultado que la tabla de S/N subestima.
- **Haz una prueba de confirmación.** La predicción supone que no hay interacciones entre factores de control. Si la confirmación se aleja de 42.1 dB mucho más que la variación normal entre corridas, probablemente hay interacciones y hace falta un diseño que pueda estimarlas.

## Errores comunes

- **Tratar la S/N como única respuesta.** Analiza también la media y la desviación estándar (o su logaritmo); pueden señalar factores distintos.
- **Llenar un arreglo saturado e ignorar las interacciones.** En un L9 con cuatro factores, cualquier interacción de dos factores queda mezclada en las columnas restantes y puede sesgar la predicción.
- **Condiciones de ruido que en realidad no varían.** Si el arreglo externo no cubre el ruido que se ve en producción, el diseño no puede encontrar ajustes robustos.
- **Saltarse la corrida de confirmación.** Es la única verificación del supuesto de aditividad.

## Preguntas frecuentes

### ¿Cuáles son las principales críticas al método de Taguchi?

Los estadísticos aceptan en general las metas de Taguchi (robustez, factores de ruido en los experimentos, la idea de la pérdida de calidad), pero cuestionan partes del análisis. Las relaciones S/N combinan ubicación y dispersión en un solo número, y la de nominal es mejor solo es una buena medida de dispersión cuando la desviación estándar crece en proporción a la media. Los arreglos saturados suponen que las interacciones son despreciables. Los arreglos interno y externo cruzados pueden requerir muchas corridas. G. E. P. Box (1988) y una mesa de discusión editada por V. N. Nair (1992), ambos en Technometrics, resumen el debate.

### ¿Qué sugieren los estadísticos en su lugar?

Modelar la media y el logaritmo de la desviación estándar como respuestas separadas, o usar un arreglo combinado que pone factores de control y de ruido en un solo diseño y estima directamente las interacciones control por ruido. Un factor que interactúa con un factor de ruido es el que puede hacer robusto al proceso.

### ¿Un L8 es lo mismo que un factorial fraccionado 2⁷⁻⁴?

Sí. El arreglo L8 es una fracción de resolución III de un diseño 2⁷ con las columnas en otro orden. Del mismo modo, el L4 es una fracción 2³⁻¹ y el L12 es el diseño de Plackett-Burman de 12 corridas.

### ¿Puedo usar los resultados sin el arreglo externo?

Sin corridas repetidas bajo ruido todavía puedes comparar medias por nivel, pero pierdes la información de robustez, que es la razón de ser del método.
