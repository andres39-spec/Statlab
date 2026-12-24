---
title: Plan del proyecto y diagrama de Gantt para un proyecto de mejora
description: Cómo planear un proyecto de mejora como tareas con responsable, fechas y avance, leerlo como diagrama de Gantt y mantenerlo honesto, con un plan DMAIC resuelto.
slug: plan-del-proyecto-gantt
category: improvement
tools: project.define.plan
related: project-charter, action-plan, raci-chart, dmaic-explained, kaizen-event
updated: 2026-12-23
---

**Un plan del proyecto lista las tareas necesarias para entregar un proyecto, cada una con su fase, su responsable, sus fechas de inicio y fin y cuánto lleva hecho; dibujado como diagrama de Gantt, cada tarea es una barra sobre un calendario, y se ven de inmediato los traslapes, los huecos y las tareas atrasadas.** En un proyecto de mejora, el plan sigue las fases de la ruta, y su última fecha coincide con el fin previsto del [acta](learn:project-charter). Se arma en Definir y se actualiza cada una o dos semanas.

## En palabras sencillas

Un plan del proyecto responde "¿quién hace qué, y cuándo?". Cada tarea tiene un responsable, una fecha de inicio, una de fin y qué tanto avanzó. Dibujado como diagrama de Gantt, cada tarea es una barra en un calendario, y con un vistazo se ve qué tareas van al mismo tiempo, cuáles esperan a otras y cuáles van atrasadas. Es como el calendario de pared de una remodelación: ves que el pintor no puede empezar antes de que termine el yesero, y que la cocina va una semana tarde.

## Cuándo usarlo

- En Definir, para mostrarle al patrocinador que la fecha de fin prevista es realista.
- Durante el proyecto, para seguir el avance y detectar a tiempo las tareas que se retrasan.
- En cada revisión de fase, para mostrar lo que tomará la fase siguiente.
- En un evento kaizen, para planear las semanas de preparación y los días del evento.

## Cómo funciona

1. **Lista los entregables de cada fase,** según las revisiones de fase de la ruta: un acta aprobada, un estudio del sistema de medición aceptado, una línea base, una causa confirmada, un piloto demostrado, un plan de control.
2. **Divide cada uno en tareas** lo bastante pequeñas para tener un responsable y durar de una a tres semanas.
3. **Dale fechas a cada tarea.** Pon las tareas que dependen de otras después de ellas; deja que se traslapen las que son independientes.
4. **Nombra un responsable por tarea.** La [matriz RACI](learn:raci-chart) ayuda a decidir quién.
5. **Actualiza el porcentaje de avance** en cada revisión, y mueve las fechas cuando la realidad las mueve, en lugar de dejar que el diagrama envejezca.

## Cómo llenarlo en StatLab

Elige **Proyecto › Definir y planear › Plan del proyecto (Gantt)…**. Agrega un renglón por tarea con la **tarea**, su **fase**, su **responsable**, sus fechas de **inicio** y **fin** y el **porcentaje hecho**; un porcentaje en blanco cuenta como 0% hecho. StatLab cuenta los días de cada tarea y da el **hecho en total**, cada tarea pesada por sus días, y los días de calendario del primer inicio al último fin. Dibuja el diagrama de Gantt a partir de los renglones: una barra por tarea a lo largo de un calendario, bajo el nombre de su fase, con la parte hecha sombreada. El plan pertenece a Definir; actualízalo antes de cada revisión de fase, y el reporte storyboard lo muestra como esté.

## Ejemplo: el plan del proyecto de engargolado

| Tarea | Fase | Responsable | Inicio | Fin | Hecho |
| --- | --- | --- | --- | --- | --- |
| Aprobar el acta | Definir | Líder | 11 ene 2027 | 15 ene 2027 | 100% |
| Estudio del probador de fugas | Medir | Técnico de calidad | 18 ene 2027 | 29 ene 2027 | 100% |
| Datos base, dos turnos | Medir | Ingeniero de proceso | 25 ene 2027 | 5 feb 2027 | 60% |
| Estudio multi-vari | Analizar | Líder | 8 feb 2027 | 26 feb 2027 | 0% |
| Prueba de la nueva estación | Mejorar | Ingeniero de proceso | 1 mar 2027 | 19 mar 2027 | 0% |
| Plan de control y entrega | Controlar | Líder | 22 mar 2027 | 2 abr 2027 | 0% |

Contando los dos extremos, las tareas duran 5, 12, 12, 19, 19 y 12 días naturales, 79 en total. Los datos base se traslapan una semana con el estudio del probador a propósito: la recolección puede empezar en cuanto el probador pasa sus primeras revisiones. Si cada tarea cuenta según su duración, el plan lleva (5 + 12 + 0.6 × 12) ÷ 79 = 24.2 ÷ 79, o cerca de **31% hecho**. La última tarea termina el 2 de abril, cuatro semanas antes del objetivo del acta, el 30 de abril, lo que deja espacio para una segunda prueba si la primera falla.

## Errores comunes

- **Tareas demasiado grandes.** "Analizar" es una fase, no una tarea; nadie puede reportar su avance con honestidad.
- **Sin responsable, o con un comité como responsable.** Un nombre por tarea.
- **Un plan hecho una sola vez.** Un diagrama de Gantt que no se actualiza se vuelve decoración.
- **Sin holgura.** Los proyectos que planean terminar justo en la fecha objetivo terminan tarde.
- **Porcentaje de avance a ojo.** Básalo en entregables: 60% de las muestras planeadas reunidas, no "ya casi".

## Comprueba lo aprendido

1. *¿Cuántos días naturales dura una tarea del lunes 18 al viernes 29 de enero, contando los dos extremos?* 12.
2. *¿Por qué pueden traslaparse los datos base y el estudio del probador?* Porque la recolección puede empezar en cuanto el probador pasa sus primeras revisiones; las tareas no dependen por completo una de otra.
3. *¿Con qué se compara la última fecha del plan?* Con la fecha de fin prevista del acta.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre un plan del proyecto y un plan de acción?

El plan del proyecto cubre todo el proyecto, fase por fase, y se dibuja como diagrama de Gantt. Un [plan de acción](learn:action-plan) es una lista de acciones concretas (muchas veces salidas de una revisión o de un análisis de causa raíz), cada una con responsable, fecha y estado, a las que se da seguimiento hasta terminarlas.

### ¿Qué tan detallado debe ser el plan?

Lo bastante para que cada tarea tenga un responsable y no dure más de unas semanas. Un proyecto típico de tres a seis meses tiene de quince a treinta tareas.

### ¿Y si el plan se retrasa?

Actualiza las fechas, averigua por qué y avísale al patrocinador en la siguiente revisión, o antes si la fecha final está en riesgo. Un plan que muestra la verdad sirve más que uno que muestra el deseo original.
