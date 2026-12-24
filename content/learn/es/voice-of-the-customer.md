---
title: Voz del cliente (VOC): de los comentarios a los requisitos
description: Cómo reunir la voz del cliente, agrupar los comentarios en necesidades, priorizarlas y convertir cada una en un requisito medible, con un ejemplo resuelto.
slug: voz-del-cliente
category: improvement
tools: project.define.voc
related: ctq-tree, qfd-explained, sipoc-diagram, project-charter, dmaic-explained, pareto-chart
updated: 2026-12-23
---

**La voz del cliente (VOC, por sus siglas en inglés) es lo que los clientes dicen que necesitan, reunido con sus propias palabras y luego traducido a requisitos contra los que se puede medir un proceso o un diseño.** Se obtiene de quejas, devoluciones, entrevistas, encuestas, visitas y las propias especificaciones del cliente. La VOC forma parte de la fase Definir de [DMAIC](learn:dmaic-explained) y es el punto de partida de métodos de diseño como [DMADV](learn:dmadv) y [QFD](learn:qfd-explained). Su resultado alimenta el [árbol CTQ](learn:ctq-tree), que desglosa cada necesidad en un requisito medible.

## En palabras sencillas

Los clientes casi nunca hablan en números. Dicen "los soportes cuestan trabajo para montarlos" o "el pedido volvió a llegar tarde". Escuchar la voz del cliente significa reunir esos comentarios, agruparlos en una lista corta de necesidades, averiguar cuáles importan más y luego escribir para cada una algo que la planta pueda medir, como la posición de un barreno dentro de una distancia fija o una entrega en dos días. Es como un mesero que escucha "algo ligero, no muy picante" y lo convierte en un platillo que la cocina sí puede preparar.

## Cuándo usarla

- En Definir, para asegurar que la meta del proyecto es lo que le importa al cliente.
- Al diseñar un producto o servicio nuevo, antes de elegir un concepto.
- Cuando hay muchas quejas de muchos tipos y nadie sabe cuáles importan más.
- Cuando un cliente interno (el siguiente departamento) rechaza una y otra vez lo que recibe.

## Cómo funciona

1. **Identifica a los clientes.** Usa el [SIPOC](learn:sipoc-diagram): cada salida tiene clientes, internos y externos.
2. **Reúne las voces.** Usa más de una fuente: registros de quejas, devoluciones, entrevistas, visitas al lugar donde se usa el producto, los planos y condiciones de compra del cliente. Escribe cada comentario palabra por palabra.
3. **Agrupa los comentarios en necesidades.** Junta los que dicen lo mismo (un diagrama de afinidad sirve muy bien). Ponle a cada grupo un nombre corto con las palabras del cliente: "entra a la primera", "llega el día prometido".
4. **Prioriza las necesidades.** Cuenta cuántas veces aparece cada una y pide a los clientes que califiquen su importancia, por ejemplo del 1 al 5.
5. **Traduce cada necesidad a un requisito.** Pregunta "¿cómo lo mediríamos?". La respuesta es una característica y un objetivo: posición del barreno a ±0.2 mm del nominal; embarcado en dos días hábiles.
6. **Confírmalo con el cliente,** para asegurar que el requisito captura lo que quiso decir.

## Cómo llenarla en StatLab

Elige **Proyecto › Definir y planear › Voz del cliente…**. En **Fuentes**, escribe cómo escuchó el equipo: a quién se preguntó, a cuántos y cuándo (entrevistas, encuestas, quejas, devoluciones, visitas, reclamos de garantía). Luego anota un renglón por voz: el segmento de clientes, sus palabras tal cual, la necesidad detrás de ellas, la CTQ, un requisito que se pueda medir con su objetivo, y su prioridad (alta, media o baja). StatLab cuenta las **voces de prioridad alta**. Un [árbol CTQ](learn:ctq-tree) nuevo empieza con la necesidad y la CTQ de cada voz, y en un proyecto de diseño las necesidades alimentan la [casa de la calidad](learn:qfd-explained). La herramienta pertenece a Definir en DMAIC y a Medir en DMADV.

## Ejemplo: un proveedor de soportes escucha a sus clientes

Una planta estampa y pinta con pintura en polvo soportes de acero para tres fabricantes de electrodomésticos. Su gerente de calidad reúne 64 comentarios en un trimestre: 31 de los registros de quejas, 18 de entrevistas con los supervisores de ensamble de los clientes y 15 de una encuesta corta. El equipo los agrupa:

| Necesidad (palabras del cliente) | Comentarios | Porcentaje |
| --- | --- | --- |
| "Entra a la primera" | 22 | 34.4% |
| "La pintura no se descarapela" | 17 | 26.6% |
| "Llega el día prometido" | 12 | 18.8% |
| "Empacado para que no se rayen" | 8 | 12.5% |
| "Los papeles coinciden con la entrega" | 5 | 7.8% |
| Total | 64 | 100% |

```chart
{"type": "pareto", "title": "Comentarios de clientes por necesidad, un trimestre", "categories": ["Entra a la primera", "La pintura no se descarapela", "Llega el día prometido", "Empacado para que no se rayen", "Los papeles coinciden"], "counts": [22, 17, 12, 8, 5], "yLabel": "Comentarios"}
```

Las dos necesidades más grandes reúnen 39 de los 64 comentarios (60.9%). Al pedirles que califiquen la importancia del 1 al 5, los clientes le dan un 5 a "entra a la primera" y un 4 a "la pintura no se descarapela". El equipo traduce las dos a requisitos:

- **Entra a la primera** → posición del barreno a ±0.2 mm del nominal; planicidad de 0.3 mm como máximo.
- **La pintura no se descarapela** → espesor de película de 60 a 90 µm; adherencia aprobada en la prueba de corte cuadriculado.

Estos requisitos van al [árbol CTQ](learn:ctq-tree), y el acta del proyecto toma la posición del barreno como su métrica principal.

## Errores comunes

- **Una sola fuente.** Las quejas muestran lo que salió mal, no lo que el cliente valora; las entrevistas y visitas muestran más.
- **Parafrasear demasiado pronto.** Escribe primero las palabras del cliente; tradúcelas después y confirma la traducción.
- **Contar solo a los clientes externos.** La línea de ensamble de al lado es un cliente con necesidades.
- **Quedarse en la necesidad.** "Buena calidad" no se puede medir. Cada necesidad debe terminar en una característica y un objetivo.
- **Hacer preguntas que sugieren la respuesta.** "¿Le gustaría una entrega más rápida?" siempre recibe un sí. Pregunta mejor qué problemas tienen.

## Comprueba lo aprendido

1. *¿Qué va primero: las palabras del cliente o el requisito?* Las palabras. El requisito es la traducción del equipo, confirmada con el cliente.
2. *En el ejemplo, ¿qué porcentaje de los comentarios reúnen las dos necesidades más grandes?* 39 de 64, alrededor de 61%.
3. *¿En qué tipo de requisito se convierte "llega el día prometido"?* En una medida de entrega, como el porcentaje de pedidos embarcados para la fecha confirmada.

## Preguntas frecuentes

### ¿Con cuántos clientes debemos hablar?

Con los suficientes para que las entrevistas nuevas dejen de aportar necesidades nuevas. Con un cliente industrial suelen ser de cinco a diez personas de compras, calidad y la línea que usa el producto.

### ¿Cuál es la diferencia entre la VOC y una CTQ?

La VOC es lo que dice el cliente, con sus palabras. Una CTQ (crítica para la calidad) es la característica medible y el objetivo que el equipo deriva de ella. El [árbol CTQ](learn:ctq-tree) une las dos.

### ¿Necesitamos una encuesta?

No siempre. Los registros de quejas, las devoluciones y unas pocas entrevistas muchas veces bastan. Las encuestas ayudan cuando los clientes son muchos y hay que priorizar las necesidades entre todos ellos.
