---
title: DMADV: diseñar un producto o proceso nuevo con Six Sigma
description: Las cinco fases de DMADV (Definir, Medir, Analizar, Diseñar, Verificar), sus herramientas y revisiones, cómo difiere de DMAIC y un ejemplo de una tapa.
slug: dmadv
category: improvement
tools:
related: dmaic-explained, cdov, qfd-explained, voice-of-the-customer, ctq-tree, fmea-explained
updated: 2026-12-23
---

**DMADV es el método de cinco fases para diseñar un producto, servicio o proceso nuevo de modo que cumpla los requisitos de los clientes desde el inicio: Definir el proyecto, Medir lo que los clientes necesitan, Analizar conceptos de diseño, Diseñar los detalles y Verificar el diseño en un piloto antes de entregarlo a producción.** Es la contraparte de diseño de [DMAIC](learn:dmaic-explained): DMAIC mejora un proceso que existe; DMADV se usa cuando todavía no hay nada que mejorar, o cuando el proceso actual ya no tiene arreglo. A veces se le llama diseño para Six Sigma.

## En palabras sencillas

Cuando arreglas algo que ya existe, puedes medir qué está mal y buscar la causa. Cuando diseñas algo nuevo, todavía no hay nada que medir, así que el trabajo empieza por lo que necesitan los clientes. DMADV avanza en cinco pasos: acordar qué se diseña y por qué, averiguar qué necesitan los clientes y convertirlo en números, comparar algunas ideas y elegir una, resolver los detalles para que se cumplan los números, y probarlo en pequeño antes de fabricarlo en serio. Es como planear una casa con la familia antes de construir: primero lo que necesitan, luego bocetos, luego los planos, y al final un recorrido por los cuartos terminados antes de mudarse.

## Las cinco fases

| Fase | Propósito | Herramientas principales | Revisión de fase |
| --- | --- | --- | --- |
| Definir | Acordar la oportunidad, el alcance, el equipo y el plan | [Acta del proyecto](learn:project-charter), [análisis de partes interesadas](learn:stakeholder-analysis), [plan del proyecto](learn:project-plan-gantt) | Un acta aprobada para el diseño |
| Medir | Convertir las necesidades de los clientes en requisitos medibles | [Voz del cliente](learn:voice-of-the-customer), [árbol CTQ](learn:ctq-tree), análisis de Kano, [casa de la calidad](learn:qfd-explained) | Necesidades convertidas en requisitos con objetivos |
| Analizar | Generar conceptos y elegir uno según los requisitos | Matriz de Pugh, [AMEF](learn:fmea-explained) de diseño, FODA | Un concepto elegido según los requisitos |
| Diseñar | Fijar los detalles, ajustes y tolerancias | AMEF de diseño, simulación Monte Carlo, [mapa de proceso](learn:process-map), experimentos diseñados, el optimizador de respuesta | Un diseño detallado que se predice que cumple los requisitos |
| Verificar | Demostrarlo en un piloto y entregarlo | Plan piloto, [plan de control](learn:control-plan), análisis de capacidad, entrega, lecciones aprendidas | Un piloto que cumple los requisitos y una entrega a producción |

## Cuándo usar DMADV en lugar de DMAIC

- No existe un producto o proceso que medir.
- El proceso actual ya se mejoró todo lo posible y aún no alcanza; necesita un rediseño.
- Un requisito nuevo del cliente no se puede cumplir con el diseño actual.

Si el proceso existe y la causa de su problema es desconocida, usa DMAIC. Si la causa y la solución se conocen, usa un proyecto [solo hazlo](learn:just-do-it) o un ciclo [PDCA](learn:pdca-cycle).

## Ejemplo: una tapa térmica para un recipiente de comida

Una planta de artículos para el hogar diseña una tapa para su termo de comida. **Definir:** el acta fija como meta una tapa que mantenga la comida caliente y nunca gotee, lista para el catálogo de otoño. **Medir:** entrevistas con 24 usuarios y los datos de devoluciones del minorista dan tres necesidades principales: mantiene la comida caliente, no gotea dentro de una bolsa, se abre fácilmente. El [árbol CTQ](learn:ctq-tree) las convierte en requisitos: comida a 60 °C o más seis horas después de llenarla a 90 °C; ninguna fuga tras una prueba de volteo de 30 segundos; par de apertura de 1.0 a 2.0 N·m. Una [casa de la calidad](learn:qfd-explained) ordena las características de diseño: la compresión del sello y el par de la rosca son las que más importan.

**Analizar:** el equipo compara cuatro conceptos (tapa de rosca, tapa de broche, tapa de rosca con botón de vacío y tapa a presión) contra los requisitos; gana la tapa de rosca con sello doble. Un AMEF de diseño señala la deformación permanente del sello como el riesgo principal. **Diseñar:** un experimento diseñado sobre la dureza del sello y la profundidad de su ranura fija las dos, y una simulación Monte Carlo del apilamiento de tolerancias predice que el 99.6% de las tapas cerrarán con la compresión dentro de su rango objetivo. **Verificar:** una corrida piloto de 500 tapas cumple los tres requisitos, y el plan de control, la entrega a producción y las lecciones aprendidas cierran el proyecto.

## Cómo llevarlo en StatLab

Inicia un espacio de trabajo con **Proyecto › Nuevo espacio de trabajo…** y elige **DMADV**. El espacio de trabajo muestra las cinco fases con sus revisiones y listas de verificación. Cada fase sugiere sus herramientas habituales (el acta, las partes interesadas y el plan en Definir; la voz del cliente, el árbol CTQ, el análisis de Kano y la casa de la calidad en Medir; y así sucesivamente), que agregas desde el menú Proyecto; cada herramienta queda en la fase donde la agregas. Las fases Diseñar y Verificar también listan sus análisis habituales, como **Estadísticas › DOE › Diseño factorial** y el análisis de capacidad; los análisis que corres van al panel Resultados y se pueden ligar a la fase. Al final de cada fase, **Proyecto › Revisión de fase…** recorre su lista de verificación y registra quién la aprobó y cuándo, y **Proyecto › Reporte storyboard…** exporta todo el proyecto, fase por fase, con cada herramienta y cada análisis ligado.

## Errores comunes

- **Elegir el concepto antes de medir las necesidades.** Los requisitos son contra lo que se juzgan los conceptos.
- **Necesidades sin objetivos.** "Mantiene la comida caliente" debe volverse una temperatura después de un tiempo.
- **Saltarse el piloto.** Un diseño que se predice que funciona no es un diseño que demostró funcionar.
- **Nadie de producción en el equipo.** La entrega sale bien solo si producción ayudó a diseñar lo que va a operar.

## Comprueba lo aprendido

1. *¿Cuándo es DMADV la ruta correcta en lugar de DMAIC?* Cuando no hay un proceso que mejorar, o hay que rediseñarlo.
2. *¿Qué fase convierte las necesidades en requisitos medibles?* Medir.
3. *¿Qué debe mostrar la fase Verificar?* Un piloto que cumple los requisitos y una entrega a producción.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre DMADV y CDOV?

Las dos diseñan cosas nuevas. DMADV se usa mucho para procesos y servicios, además de productos. [CDOV](learn:cdov) (Concepto, Diseño, Optimizar, Verificar) está orientada al desarrollo de productos y tecnología, y pone más peso en hacer el diseño robusto frente al ruido.

### ¿Cuánto dura un proyecto DMADV?

Más que un proyecto DMAIC: muchas veces de seis a dieciocho meses, según la complejidad del producto y el tiempo que necesite el piloto.

### ¿Un proyecto DMAIC puede convertirse en un proyecto DMADV?

Sí. Si Analizar muestra que el proceso no puede cumplir el requisito por más que se opere bien, el patrocinador puede decidir en la revisión de fase rediseñarlo con DMADV.
