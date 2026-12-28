---
title: Búsqueda de componentes: intercambia piezas para hallar la causa
description: Cómo la búsqueda de componentes encuentra la pieza detrás de la diferencia entre una unidad buena y una mala, con límites de decisión y un ejemplo con bombas.
slug: busqueda-de-componentes
category: dominant-cause
tools: stat.dominant-cause.components-search
related: dominant-cause-search-explained, paired-comparisons, variables-search, b-vs-c-test, multi-vari-chart
updated: 2026-12-24
---

La **búsqueda de componentes** encuentra qué parte de un producto ensamblado causa la diferencia entre una unidad buena y una mala. Tomas una de las mejores unidades y una de las peores, confirmas que la diferencia sobrevive a desarmarlas y volverlas a armar, y luego intercambias componentes entre ellas hasta que el problema se mueve con una pieza. Solo necesita dos unidades y unas cuantas decenas de mediciones, y muchas veces lleva directo a la causa dominante. El método es una de las herramientas que describen Keki y Adi Bhote en *World Class Quality* (2.ª ed., 2000).

## En palabras sencillas

Una unidad buena y una mala se ven iguales por fuera, y sin embargo una funciona mejor. La búsqueda por componentes encuentra qué pieza de adentro hace la diferencia. Toma la mejor unidad y la peor, comprueba que la diferencia se mantiene después de desarmar y volver a armar cada una, y luego intercambia piezas entre ellas una por una hasta que el problema se pase a la otra unidad. Dos unidades y unas cuantas decenas de mediciones suelen bastar para encontrar la causa principal.

## Cuándo usarla

- El producto es un ensamble que se puede desarmar y volver a armar sin dañarse: bombas, válvulas, motores, interruptores, cajas de engranes, tarjetas electrónicas con componentes en zócalo.
- Unidades buenas y malas salen de la misma línea, con el mismo tipo de componentes, y no sabes por qué difieren.
- Una [gráfica multi-vari](learn:multi-vari-chart) muestra que la variación es de unidad a unidad, no en el tiempo ni dentro de la unidad.
- Tienes una salida medible, como flujo, ruido, par, tasa de fuga o fuerza de conmutación. Un resultado de pasa/no pasa es mucho más débil.

## Cómo funciona

**Etapa 1: comprueba que la diferencia está en las piezas.** Mide la mejor unidad y la peor. Desarma y vuelve a armar cada una y mide de nuevo; hazlo dos veces, para tener tres lecturas por unidad. Deben cumplirse dos condiciones:

- Las tres lecturas de la mejor unidad son mejores que las tres lecturas de la peor.
- La distancia entre las dos medianas, D, es grande comparada con el ruido del rearmado, d, el promedio de los dos rangos de tres lecturas. Bhote pide un D/d de al menos 1.25; una razón mucho mayor, como en el ejemplo de abajo, no deja dudas.

Si la diferencia se reduce o se invierte después de rearmar, el problema está en cómo se ensambla la unidad, no en sus piezas, y el intercambio de piezas no lo encontrará.

**Límites de decisión.** Con los datos de la etapa 1, fija una banda alrededor de la mediana de cada unidad. Con d₂* = 1.81 para el promedio de dos rangos de tres lecturas, el ruido del rearmado es σ̂ = d / 1.81, y una banda del 95% usa la t de Student con 2(3 − 1) = 4 grados de libertad (2.776):

```formula
Límites de decisión = mediana ± 2.776 × d / 1.81
```

StatLab calcula d₂* con exactitud, √(d₂² + d₃²/2) para dos rangos de m lecturas (1.8054 para tres), y t con 2(m − 1) grados de libertad, así que los límites siguen cualquier número de lecturas.

**Etapa 2: intercambia componentes.** Enlista los componentes en orden de sospecha o de facilidad para intercambiarlos. Intercambia un componente (o un grupo) entre las dos unidades, mide ambas y luego regrésalo. Lee cada intercambio contra los límites de decisión:

- **Las dos unidades se quedan dentro de sus propios límites:** el componente no es importante.
- **Las dos unidades salen de sus límites acercándose entre sí, pero no del todo:** el componente importa, junto con algo más.
- **Las unidades cambian de lugar** (la mejor queda tan mala como la peor, y al revés): encontraste la causa dominante.

**Etapa 3: corrida de confirmación.** Intercambia juntos todos los componentes importantes. Las unidades deben cambiar de lugar por completo, lo que confirma que nada más importa.

**Etapa 4: cuantifica.** Las corridas ya hechas forman un pequeño experimento factorial, con el que puedes estimar el efecto de cada componente y cualquier interacción.

## Cómo hacerlo en StatLab

1. Pon las corridas en cuatro columnas, una fila cada una: la **etapa** (1 para la mejor y la peor unidad tal como se armaron y rearmaron, 2 para un intercambio, 3 para la corrida de confirmación), la **pieza intercambiada** (vacía en la etapa 1; varias piezas separadas por comas o + para un grupo), y los dos resultados: el de la **mejor unidad** (con la pieza de la peor, en un intercambio) y el de la **peor unidad** (con la pieza de la mejor).
2. Elige **Estadísticas › Herramientas de causa dominante › Búsqueda de componentes…** y escoge las cuatro columnas.
3. Presiona **Aceptar**. StatLab lee de la etapa 1 si es mejor más alto o más bajo, revisa D/d y la separación, fija los límites de decisión de cada unidad, da su veredicto a cada intercambio y a cada pieza (sin importancia, importante, causa dominante, o descartada con un grupo que quedó dentro) y grafica cada resultado contra ambas bandas. Con hasta cuatro piezas importantes también lee cada corrida como un factorial de ellas, con el efecto de cada pieza y su interacción.

## Ejemplo

Una planta fabrica bombas de engranes pequeñas. El flujo a 1,000 rpm y presión fija varía de bomba a bomba, y algunas bombas no alcanzan el flujo mínimo. El ingeniero elige la mejor bomba (B) y la peor (M) de la producción de un día.

**Etapa 1.** Flujo en L/min, al inicio y después de desarmar y rearmar dos veces:

| Lectura | Mejor bomba | Peor bomba |
| --- | --- | --- |
| Inicio | 4.82 | 4.31 |
| Rearmado 1 | 4.79 | 4.35 |
| Rearmado 2 | 4.83 | 4.33 |
| Mediana | 4.82 | 4.33 |
| Rango | 0.04 | 0.04 |

Todas las lecturas de la mejor superan a todas las de la peor. D = 4.82 − 4.33 = 0.49, d = 0.04 y D/d = 12.25, muy por encima de 1.25. La diferencia está en los componentes. Los límites de decisión son ± 2.776 × 0.04 / 1.805 = ± 0.0615: de 4.758 a 4.882 L/min para la mejor bomba y de 4.268 a 4.392 L/min para la peor.

**Etapas 2 y 3.** Intercambios, en orden de facilidad para cambiar cada pieza:

| Componente intercambiado | Mejor bomba | Peor bomba | Veredicto |
| --- | --- | --- | --- |
| Válvula de alivio | 4.81 | 4.34 | No importante |
| Sello de flecha | 4.80 | 4.32 | No importante |
| Engrane loco | 4.63 | 4.51 | Importante, parcial |
| Tapa | 4.53 | 4.62 | Importante, parcial |
| Carcasa | 4.84 | 4.30 | No importante |
| Engrane motriz y flecha | 4.79 | 4.36 | No importante |
| Corrida de confirmación: engrane loco y tapa | 4.34 | 4.80 | Inversión completa |

```chart
{"type": "lines", "title": "Búsqueda de componentes en dos bombas de engranes", "x": ["Inicio", "Rearmado 1", "Rearmado 2", "Válvula de alivio", "Sello de flecha", "Engrane loco", "Tapa", "Carcasa", "Engrane motriz", "Confirmación"], "series": [{"name": "Mejor bomba", "y": [4.82, 4.79, 4.83, 4.81, 4.80, 4.63, 4.53, 4.84, 4.79, 4.34]}, {"name": "Peor bomba", "y": [4.31, 4.35, 4.33, 4.34, 4.32, 4.51, 4.62, 4.30, 4.36, 4.80]}], "xLabel": "Paso", "yLabel": "Flujo (L/min)"}
```

**Etapa 4.** Cada combinación de engrane loco (de B o de M) y tapa (de B o de M) aparece en las corridas. Las corridas con ambos de B (las lecturas mejores de la etapa 1, la mejor bomba en los intercambios de las piezas descartadas y la peor bomba en la corrida de confirmación) promedian 4.81, ambos de M 4.331, el engrane M con la tapa B 4.625 y el engrane B con la tapa M 4.52. El efecto de la tapa es 0.292 L/min, el del engrane loco 0.187 L/min y la interacción es casi cero (−0.002, p = 0.887).

## Cómo interpretar los resultados

### En palabras sencillas

Intercambiar cuatro de las seis piezas no cambió nada, así que se pueden descartar. El engrane loco y la tapa cada uno movió las bombas una parte del camino, e intercambiar los dos juntos convirtió la mejor bomba en la peor y la peor en la mejor. Sus efectos simplemente se suman: la tapa explica cerca de 0.29 L/min y el engrane cerca de 0.19, casi toda la diferencia de 0.49 L/min. Juntos fijan el juego en las caras de los engranes, por donde el aceite se regresa, así que el siguiente paso es medir ese juego en más bombas buenas y malas.

### Los detalles

- **Cuatro de seis componentes quedan descartados.** Sus intercambios se quedaron dentro de los límites de decisión, así que se pueden ignorar para este problema.
- **Dos componentes comparten la diferencia.** Ni el engrane loco ni la tapa invierten las bombas por sí solos, pero juntos sí. Sus efectos se suman (0.292 + 0.187 = 0.479, casi toda la diferencia de 0.49), sin interacción.
- **Agrega la física.** En una bomba de engranes, la profundidad del alojamiento de la tapa y el ancho del engrane fijan juntos el juego axial en las caras de los engranes, que controla la fuga interna. Un alojamiento más profundo o un engrane más delgado deja que más aceite se regrese. El sospechoso ahora es una sola dimensión: el juego axial.
- **Baja un nivel.** Mide el ancho del engrane y la profundidad de la tapa en más bombas buenas y malas con [comparaciones pareadas](learn:paired-comparisons), y luego fija una tolerancia para el juego con un [paralelogramo de tolerancia realista](learn:realistic-tolerance-parallelogram).

## Errores comunes

- **Saltarse la etapa 1.** Sin la revisión de rearmado, una diferencia causada por cómo se ensambló la unidad parece un efecto de componente.
- **No regresar las piezas.** Cada componente debe volver a su unidad antes del siguiente intercambio; si no, los resultados se mezclan.
- **Detenerse en el primer componente importante.** Un cambio parcial significa que algo más también importa. Continúa hasta que una corrida de confirmación dé una inversión completa.
- **Usarla con piezas que cambian al manipularlas.** Los ajustes a presión, los adhesivos y los empaques que se aplastan no sobreviven igual al desarmado. Reemplázalos con piezas nuevas de dimensión conocida, o usa otra herramienta.

## Preguntas frecuentes

### ¿Y si la diferencia desaparece después de rearmar?

Entonces la causa está en el proceso de ensamble (par de apriete, alineación, asentamiento, contaminación) y no en un componente. Estudia los pasos del ensamble, por ejemplo comparando cómo se armaron las unidades buenas y malas con una [búsqueda de producto/proceso](learn:product-process-search).

### ¿Y si ningún intercambio cambia nada?

La causa puede ser una interacción entre dos componentes que solo aparece cuando ambos se intercambian. Intercambia componentes en grupos (la mitad de la lista a la vez), como en la [búsqueda de variables](learn:variables-search), y divide el grupo que mueve el resultado.

### ¿Una inversión completa es una prueba?

Es una evidencia fuerte para esas dos unidades. Confírmala en más unidades, y confirma la solución con una [prueba B vs C](learn:b-vs-c-test) antes de cambiar el diseño o el proceso.
