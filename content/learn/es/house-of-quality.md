---
title: Casa de la calidad: convertir necesidades del cliente en metas
description: Cómo la casa de la calidad liga necesidades del cliente ponderadas con características de diseño medibles, con su matriz de relaciones, su techo, sus metas y un ejemplo verificado.
slug: casa-de-la-calidad
category: improvement
tools: project.decisions.house-of-quality
related: kano-model, pugh-matrix, sipoc-diagram, fmea-explained, doe-explained
updated: 2026-12-23
---

**La casa de la calidad es la primera y más conocida matriz del despliegue de la función de calidad (QFD, por sus siglas en inglés): liga lo que quieren los clientes con lo que los ingenieros pueden medir y controlar.** Las necesidades del cliente, cada una con una importancia, forman los renglones; las características de diseño, las columnas; las celdas dicen con cuánta fuerza cada característica afecta cada necesidad, normalmente como 9 (fuerte), 3 (media) o 1 (débil). Multiplicar y sumar da a cada característica una importancia técnica, para que el equipo sepa qué números lograr primero. Un techo triangular muestra qué características se ayudan o se estorban entre sí, y la base lleva el valor meta de cada una.

## En palabras sencillas

Los clientes dicen lo que quieren con sus propias palabras, "que no gotee", "que sea fácil de apretar", mientras que los ingenieros trabajan con cosas que pueden medir, como una fuerza en newtons o un tamaño en milímetros. La casa de la calidad es una tabla grande que conecta las dos cosas. Cada deseo del cliente recibe un peso según cuánto importa, y el equipo marca con cuánta fuerza cada propiedad medible afecta cada deseo. Sumarlo todo muestra qué propiedades le importan más al cliente, para que el esfuerzo de diseño vaya ahí primero. Es como un traductor entre el idioma del cliente y el del ingeniero.

## Cuándo usarla

- **Al diseñar un producto o servicio nuevo**, o un rediseño mayor, en la fase de Diseño de DMADV o CDOV.
- **Cuando las necesidades del cliente chocan entre sí**, para ver los compromisos en un solo lugar.
- **Para fijar metas medibles** a las características que más importan, antes del diseño detallado.
- **Para mantener viva la voz del cliente** en un proyecto largo: las matrices posteriores del QFD llevan las características principales hasta las piezas y los ajustes del proceso.

## Cómo funciona

1. **Necesidades del cliente (los "qués")**, de entrevistas, quejas y encuestas, con las palabras del cliente. Agrúpalas y dale a cada una una importancia del 1 al 5. Un [análisis de Kano](learn:kano-model) ayuda aquí.
2. **Características de diseño (los "cómos")**: propiedades medibles, cada una con su unidad y su dirección (más es mejor, menos es mejor, o un valor meta).
3. **La matriz de relaciones**: para cada necesidad y característica, 9 si el efecto es fuerte, 3 medio, 1 débil, en blanco si no hay. Un renglón sin ninguna relación fuerte es una necesidad que ninguna característica cubre; una columna vacía es una característica que a ningún cliente le importa.
4. **Importancia técnica** de cada característica: la suma, sobre las necesidades, de la importancia de la necesidad por la relación. Su proporción del total da la importancia relativa.
5. **El techo**: para cada par de características, si mejorar una ayuda (positivo) o perjudica (negativo) a la otra. Los pares negativos son los compromisos de diseño por resolver.
6. **Metas y comparaciones**: un valor meta para cada característica, y cómo se comparan tu producto y los de la competencia en cada necesidad y característica.

```formula
importancia técnica de la columna j = Σ sobre los renglones i de importancia(i) × relación(i, j)
importancia relativa(j) = importancia técnica(j) / Σ importancias técnicas
```

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Decisiones › Casa de la calidad**. Nombra hasta ocho requisitos de diseño, cada uno con su dirección (más es mejor, menos es mejor o llegar al objetivo) y su objetivo y unidad, y, si quieres, dos competidores. Luego agrega una fila por necesidad del cliente con su importancia del 1 al 5, su relación con cada requisito (0 ninguna, 1 débil, 3 media o 9 fuerte), y cómo te califican los clientes a ti y a cada competidor en ella. Debajo de la tabla StatLab calcula la **importancia absoluta** de cada requisito, Σ importancia × relación sobre las necesidades (lo que la fórmula de arriba llama importancia técnica), y su **importancia relativa**, su parte del total de los requisitos en porcentaje, y dibuja las importancias relativas como barras, para que resalten los requisitos que más pesan. La herramienta no tiene techo: escribe los compromisos entre requisitos en las notas de la revisión de fase o llévalos al AMEF de diseño.

## Ejemplo: un atomizador de gatillo

Un fabricante de productos de limpieza diseña un atomizador de gatillo rellenable para clientes industriales. El equipo reunió cuatro necesidades y calificó su importancia, y luego eligió cuatro características medibles:

| Necesidad del cliente (importancia) | Fuerza de compresión del sello (N) | Fuerza para jalar el gatillo (N) | Diámetro del orificio de la boquilla (mm) | Altura de la prueba de caída (m) |
| --- | --- | --- | --- | --- |
| No gotea (5) | 9 | | 1 | 3 |
| Fácil de apretar todo el día (4) | 3 | 9 | 3 | |
| Rocío parejo (3) | | 3 | 9 | |
| Aguanta caídas (4) | 1 | 1 | | 9 |
| **Importancia técnica** | 61 | 49 | 44 | 51 |
| **Importancia relativa** | 29.8% | 23.9% | 21.5% | 24.9% |

```formula
fuerza del sello = 5 × 9 + 4 × 3 + 3 × 0 + 4 × 1 = 45 + 12 + 0 + 4 = 61
fuerza del gatillo = 5 × 0 + 4 × 9 + 3 × 3 + 4 × 1 = 0 + 36 + 9 + 4 = 49
orificio = 5 × 1 + 4 × 3 + 3 × 9 + 4 × 0 = 5 + 12 + 27 + 0 = 44
altura de caída = 5 × 3 + 4 × 0 + 3 × 0 + 4 × 9 = 15 + 0 + 0 + 36 = 51
total = 61 + 49 + 44 + 51 = 205
```

Las importancias relativas suman 100.1% porque cada una se redondea a un decimal.

**El techo.** Un sello más apretado hace que el gatillo cueste más (fuerza del sello contra fuerza del gatillo: negativo). Un orificio más chico da un rocío más fino pero pide más fuerza (orificio contra fuerza del gatillo: negativo). Un cuerpo más resistente para la prueba de caída ayuda a que el sello siga apretado (altura de caída con fuerza del sello: positivo).

**Metas.** Fuerza del sello de al menos 40 N; fuerza del gatillo de a lo más 25 N; orificio de 0.6 mm; aguanta una caída de 1.5 m sobre concreto estando lleno.

```chart
{"type": "bar", "title": "Importancia técnica de las cuatro características de diseño", "categories": ["Fuerza del sello", "Altura de caída", "Fuerza del gatillo", "Orificio"], "values": [61, 51, 49, 44], "yLabel": "Importancia técnica"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La fuerza que aprieta el sello es lo que más importa, unos 30 de cada 100 puntos, porque es lo que evita que la botella gotee, el primer deseo de los clientes. Las otras tres propiedades importan más o menos igual, cada una con poco más de 20 puntos. La tabla también muestra la parte difícil del diseño: un sello más apretado hace que el gatillo cueste más, y los clientes quieren las dos cosas. El equipo debería atacar primero ese conflicto, por ejemplo con un sello que apriete fuerte pero deslice fácil, y luego probar botellas contra cada meta.

### Los detalles

- **Orden.** La fuerza del sello encabeza con 61 de 205 (29.8%); la altura de caída, la fuerza del gatillo y el orificio quedan entre 44 y 51. Con tan pocas necesidades el orden depende de las importancias; revisa cómo cambia si "fácil de apretar" se califica 5 en vez de 4 (la fuerza del gatillo sube a 58, todavía segunda detrás de la fuerza del sello con 64).
- **Cobertura.** Cada necesidad tiene al menos una relación fuerte (9), y cada característica también, así que la matriz no tiene huecos.
- **Compromisos.** Los dos pares negativos del techo involucran la fuerza del gatillo. Resolverlos con diseño (un sello de baja fricción, un gatillo con más palanca) es mejor que un término medio en el que no se cumple ninguna de las dos metas.
- **Siguientes pasos.** Las metas de fuerza del sello y del gatillo pasan a un AMEF de diseño y a un [experimento diseñado](learn:doe-explained) sobre la geometría y el material del sello.

## Errores comunes

- **Necesidades escritas como soluciones.** "Usar un sello de silicón" es un cómo, no un qué. Escribe la necesidad: "no gotea".
- **Demasiados renglones y columnas.** Una casa con treinta necesidades y cuarenta características nunca se termina. Empieza con las diez necesidades más importantes.
- **Todas las celdas llenas.** Si casi todas las celdas tienen relación, los 9 dejan de destacar. Marca solo los efectos reales.
- **Características que no se pueden medir.** "Buena calidad" no tiene meta; "fuerza del gatillo de a lo más 25 N" sí.
- **Construir la casa a solas.** Necesita a mercadotecnia, diseño, manufactura y calidad en la sala.

## Pon a prueba lo que aprendiste

1. ¿Por qué "usar un resorte de acero inoxidable" no es una necesidad del cliente? *Porque es una solución; la necesidad detrás podría ser "no se oxida" o "el gatillo regresa siempre".*
2. Una columna no tiene relación con ninguna necesidad. ¿Qué te dice eso? *Que la característica no le importa a ninguna necesidad de la lista, o que falta una necesidad.*
3. ¿Qué significa una marca negativa en el techo? *Que mejorar una característica empeora la otra, un compromiso que el diseño debe resolver.*

## Preguntas frecuentes

### ¿Por qué 9, 3 y 1 en lugar de 3, 2 y 1?

Las distancias más grandes dejan que las relaciones fuertes dominen los totales, así que las características principales destacan. Algunos equipos usan 5, 3 y 1; usa una sola escala en toda la casa.

### ¿Qué sigue después de la casa de la calidad?

En el QFD completo, las características principales se vuelven los renglones de una segunda matriz que las liga con características de las piezas, luego con ajustes del proceso y después con controles de producción. Muchos equipos se quedan en la primera casa.

### ¿Cómo fijo la importancia de cada necesidad?

Con los clientes: encuestas, entrevistas o un [análisis de Kano](learn:kano-model). Evita que el equipo califique la importancia desde su propio punto de vista.

### ¿Es lo mismo que el QFD?

La casa de la calidad es la primera matriz del QFD y la parte que más equipos usan. El QFD es el método completo para llevar las necesidades del cliente a través del diseño y la producción.
