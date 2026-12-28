---
title: Diagrama SIPOC: qué es y cómo hacer uno paso a paso
description: Qué muestra un diagrama SIPOC, cómo construirlo paso a paso, un ejemplo completo de una línea de pintura en polvo y cómo define el alcance de un proyecto DMAIC.
slug: diagrama-sipoc
category: improvement
tools: project.define.sipoc
related: dmaic-explained, six-sigma-explained, control-plan, pareto-chart, fmea-explained
updated: 2026-12-23
---

**Un diagrama SIPOC es una descripción de alto nivel de un proceso, en una página y cinco columnas: Proveedores, Entradas, Proceso, Salidas y Clientes (por sus siglas en inglés: *Suppliers, Inputs, Process, Outputs, Customers*).** Muestra dónde empieza y termina el proceso, qué entra, qué sale y quién depende de él, en cuatro a siete pasos principales. En español también se le llama **PEPSC**. Los equipos lo hacen al inicio de un proyecto de mejora, normalmente en la fase Definir de [DMAIC](learn:dmaic-explained), para ponerse de acuerdo en el alcance antes de que alguien junte datos. Toma una hora y evita semanas de trabajo en la parte equivocada del proceso.

## En palabras sencillas

Antes de que un equipo mejore un proceso, todos deberían estar de acuerdo en qué es el proceso: dónde empieza, dónde termina, qué entra, qué sale y quién depende de él. Un diagrama SIPOC lo responde en una página, en cinco columnas, Proveedores, Entradas, Proceso, Salidas y Clientes, con el proceso mismo en cuatro a siete pasos grandes. Es como ponerse de acuerdo en el mapa antes de un viaje en carretera; una hora dedicada a él puede ahorrar semanas arreglando la parte equivocada del proceso.

## Qué significa cada columna

| Columna | Pregunta | Ejemplos |
| --- | --- | --- |
| **S**: Proveedores | ¿Quién aporta las entradas? | Otros departamentos, proveedores externos, mantenimiento, sistemas |
| **I**: Entradas | ¿Qué entra al proceso? | Materiales, piezas, información, parámetros, equipo, instrucciones |
| **P**: Proceso | ¿Cuáles son los pasos principales? | De cuatro a siete pasos, cada uno con un verbo y un sustantivo: "curar piezas", "inspeccionar recubrimiento" |
| **O**: Salidas | ¿Qué produce el proceso? | Productos, servicios, documentos, datos, y también desperdicio y scrap |
| **C**: Clientes | ¿Quién recibe las salidas? | El siguiente departamento, el cliente final, embarques, autoridades |

Muchos equipos agregan una sexta columna, **Requisitos**, junto a las salidas: lo que cada cliente necesita de cada salida, en términos medibles. Esos requisitos se vuelven las características críticas para la calidad (CTQ, por sus siglas en inglés) del proyecto.

El orden de las letras no es el orden en que se llenan las columnas. La mayoría de los equipos empieza en el centro, con el proceso; luego avanza hacia las salidas y los clientes, y termina con las entradas y los proveedores. Algunos llaman a este orden COPIS, para subrayar que se empieza por el cliente.

## Cómo hacer uno

1. **Nombra el proceso** con un verbo y un objeto: "pintar soportes con pintura en polvo", no "línea de pintura".
2. **Define el punto de inicio y el de fin.** "Empieza cuando los soportes estampados llegan a la estación de colgado; termina cuando las tarimas empacadas salen al almacén." Es la decisión más importante de la página, porque fija el alcance del proyecto.
3. **Enumera de cuatro a siete pasos principales** entre el inicio y el fin. Mantente en un nivel alto: el mapa de proceso detallado viene después, en la fase Medir.
4. **Enumera las salidas** del proceso, incluidas las no deseadas, como scrap, retrabajo y desperdicio.
5. **Enumera los clientes** de cada salida, internos y externos.
6. **Escribe los requisitos** de cada cliente para cada salida, en términos medibles cuando se pueda.
7. **Enumera las entradas** que necesita cada paso.
8. **Enumera los proveedores** de cada entrada.
9. **Revísalo con la gente que trabaja en el proceso.** Un SIPOC dibujado en una sala de juntas muchas veces omite una entrada con la que los operadores lidian todos los días.

## Ejemplo: una línea de pintura en polvo

Una planta aplica pintura en polvo a soportes de acero que van a una línea de ensamble interna y a un fabricante de electrodomésticos. Las quejas han ido en aumento, y a un Green Belt le piden dirigir un proyecto. El SIPOC del equipo:

| Proveedores | Entradas | Proceso | Salidas | Clientes |
| --- | --- | --- | --- | --- |
| Departamento de estampado | Soportes estampados | 1. Colgar los soportes en racks | Soportes pintados | Línea de ensamble interna |
| Proveedor de pintura | Pintura en polvo de poliéster, negra | 2. Pretratar (lavar, convertir, enjuagar, secar) | Tarimas empacadas | Fabricante de electrodomésticos |
| Proveedor de químicos | Químicos de pretratamiento | 3. Aplicar el polvo en la cabina | Registros de inspección | Embarques |
| Mantenimiento | Racks, pistolas, horno | 4. Curar en el horno | Scrap y retrabajo | Departamento de calidad |
| Ingeniería | Perfil del horno, parámetros de las pistolas, instrucciones de trabajo | 5. Enfriar, descolgar e inspeccionar | Agua de enjuague | Planta de tratamiento de aguas |
| Servicios | Gas, aire comprimido, agua | 6. Empacar | | |

Los requisitos que el equipo escribe para las salidas principales:

- **Soportes pintados:** espesor de película de 60 a 90 µm, color igual a la muestra maestra, adherencia aprobada en la prueba de corte cuadriculado, sin rayones en las caras visibles.
- **Tarimas empacadas:** entregadas dentro de dos días hábiles después del estampado, empacadas de modo que las piezas no se toquen.
- **Agua de enjuague:** dentro del permiso de descarga.

El punto de inicio (los soportes llegan al colgado) y el de fin (las tarimas salen al almacén) dejan claro que los defectos de estampado y los daños de transporte después del almacén quedan fuera del alcance.

## Usa datos para elegir el enfoque

Un SIPOC lo enumera todo; un proyecto no puede arreglarlo todo a la vez. El equipo clasifica por tipo las quejas de clientes de los últimos seis meses:

```chart
{"type": "pareto", "title": "Quejas de clientes por tipo, últimos seis meses", "categories": ["Recubrimiento delgado o mala cobertura", "Rayones del empaque", "Entrega tardía", "Color distinto", "Mala adherencia"], "counts": [46, 33, 28, 21, 12], "yLabel": "Quejas"}
```

De 140 quejas, el recubrimiento delgado suma 46 (32.9%), y junto con los rayones del empaque (33, 23.6%) las dos llegan al 56.4%. En el SIPOC, el recubrimiento delgado corresponde al paso 3 (aplicar el polvo) y a su requisito de 60 a 90 µm; los rayones corresponden al paso 6 (empacar). El patrocinador decide enfocar el proyecto en el paso 3 y el espesor de película, y asignar el problema del empaque a un esfuerzo [PDCA](learn:pdca-cycle) aparte y más rápido. El acta del proyecto ahora tiene una CTQ clara (el espesor de película), un límite de proceso claro y una base que medir.

Un [diagrama de Pareto](learn:pareto-chart) como este acompaña muy seguido al SIPOC: el SIPOC muestra dónde pasan las cosas y el Pareto muestra dónde está el dolor.

## Un segundo ejemplo: un proceso administrativo

El SIPOC funciona igual fuera del piso de producción. Supón que el problema es que las órdenes de compra de refacciones tardan demasiado y las máquinas esperan piezas. Un SIPOC rápido para "emitir una orden de compra":

- **Proveedores:** planeadores de mantenimiento, el sistema de inventarios, proveedores aprobados, el departamento de finanzas.
- **Entradas:** solicitudes de compra, niveles de inventario, listas de precios de proveedores, autorizaciones de presupuesto.
- **Proceso:** 1. Recibir la solicitud. 2. Revisar inventario y especificación. 3. Pedir cotizaciones o elegir un proveedor con contrato. 4. Aprobar. 5. Enviar la orden al proveedor. 6. Confirmar la fecha de entrega al solicitante.
- **Salidas:** órdenes de compra, confirmaciones de fecha de entrega, solicitudes rechazadas o devueltas.
- **Clientes:** planeadores de mantenimiento, proveedores, cuentas por pagar.
- **Requisitos:** orden emitida en un día hábil para solicitudes urgentes; número de parte y cantidad correctos; fecha de entrega confirmada al solicitante.

El punto de inicio (la solicitud llega a compras) y el de fin (fecha de entrega confirmada) dejan fuera del alcance el tiempo de entrega del proveedor, una decisión que el equipo debe tomar a propósito. La métrica natural es el tiempo del paso 1 al paso 6, que se puede medir con las marcas de tiempo que ya guarda el sistema de compras.

## Cómo alimenta el SIPOC al resto del proyecto

- **Mapa de proceso.** Cada paso del SIPOC se expande en un mapa detallado en la fase Medir.
- **Plan de recolección de datos.** Las entradas del SIPOC sugieren los factores de estratificación que hay que registrar: lote de pintura, pistola, posición en el rack, zona del horno.
- **Diagrama de causa y efecto.** Las entradas y los proveedores se vuelven causas candidatas en el [diagrama de causa y efecto](learn:cause-and-effect-diagram).
- **AMEF.** Los pasos del proceso se vuelven los renglones de un [AMEF](learn:fmea-explained) de proceso.
- **Plan de control.** Los requisitos de las salidas y las entradas clave se vuelven las características del [plan de control](learn:control-plan).

## En el espacio de trabajo del proyecto

En StatLab, elige **Proyecto › Definir y planear › SIPOC…** dentro de un espacio de trabajo de proyecto. Escribe el nombre del proceso y dónde **empieza** y dónde **termina**, y luego llena un renglón por línea del diagrama con su proveedor, entrada, paso del proceso, salida y cliente. Las cinco columnas de la tabla son el diagrama; StatLab no dibuja una imagen aparte, y el reporte storyboard imprime la tabla tal como está. El SIPOC pertenece a la fase Definir de DMAIC, junto al [acta del proyecto](learn:project-charter) y la [voz del cliente](learn:voice-of-the-customer), y sus pasos son el punto de partida del [mapa de proceso](learn:process-map) detallado en Medir.

## Errores comunes

- **Demasiado detalle.** Veinte pasos son un mapa de proceso, no un SIPOC. Quédate entre cuatro y siete.
- **Inicio y fin vagos.** "El proceso de pintura" no le dice a nadie si incluye el pretratamiento o el empaque.
- **Olvidar las salidas no deseadas.** El scrap, el retrabajo, el desperdicio y los datos rechazados también son salidas, y muchas veces ahí está el dinero del proyecto.
- **Solo clientes externos.** El siguiente departamento es un cliente con requisitos.
- **Requisitos sin números.** "Buen recubrimiento" no se puede medir. "De 60 a 90 µm" sí.
- **Dibujarlo solo.** El valor viene de que el equipo se ponga de acuerdo en una sola imagen.

## Preguntas frecuentes

### ¿Cuándo debo hacer un SIPOC?

Al inicio de un proyecto, antes del mapeo detallado o de la recolección de datos, normalmente en la fase Definir de DMAIC. También es útil cuando una persona nueva se hace cargo de un proceso o cuando dos departamentos no se ponen de acuerdo sobre a quién le toca un problema.

### ¿Cuál es la diferencia entre un SIPOC y un mapa de proceso?

Un SIPOC es una vista general de cuatro a siete pasos con las entradas, las salidas y las personas que los rodean. Un mapa de proceso muestra cada paso, decisión y entrega en detalle. Haz primero el SIPOC para fijar el alcance y después mapea la parte del proceso en la que vas a trabajar.

### ¿Debo llenar el SIPOC de izquierda a derecha?

Normalmente no. Empieza con los pasos del proceso, luego las salidas y los clientes, después los requisitos, y termina con las entradas y los proveedores. Empezar por el cliente mantiene el enfoque en lo que le importa.

### ¿Se puede usar un SIPOC fuera de la manufactura?

Sí. Funciona para cualquier proceso con entradas y salidas: captura de pedidos, facturación, contratación, admisión de pacientes, liberación de software. Las columnas son las mismas; solo cambia el contenido.
