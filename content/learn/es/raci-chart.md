---
title: Matriz RACI: quién es Responsable, Aprueba, es Consultado, Informado
description: Cómo armar una matriz RACI para un proyecto o un proceso, la única regla sobre la A, cómo revisarla en busca de huecos y sobrecargas, y un ejemplo resuelto.
slug: matriz-raci
category: improvement
tools: project.define.raci
related: stakeholder-analysis, project-charter, action-plan, project-plan-gantt, 8d-problem-solving
updated: 2026-12-23
---

**Una matriz RACI es una tabla de tareas contra personas que muestra, para cada tarea, quién es Responsable de hacerla (R), quién Aprueba y rinde cuentas por ella (A, del inglés *accountable*), a quién se debe Consultar antes de hacerla (C) y a quién se debe Informar después (I).** Quita las dos razones más comunes por las que las tareas se atoran en un proyecto: nadie pensó que era su trabajo, o todos pensaron que alguien más tenía que aprobarlo. La matriz se arma en Definir y vuelve a servir en la entrega, cuando el dueño del proceso toma el control.

## En palabras sencillas

En un proyecto de grupo, las tareas se pierden cuando cada uno supone que otro las está haciendo. Una matriz RACI lo pone por escrito: para cada tarea, quién hace el trabajo, la única persona que responde por ella y la aprueba, a quién hay que pedirle consejo antes y quién solo necesita enterarse después. La regla que más importa es que cada tarea tenga exactamente una persona que responda por ella. Es como la cocina de una cena con invitados: una persona prepara cada platillo, un anfitrión decide cuándo se sirve, al invitado con alergias se le pregunta antes y a los vecinos solo se les avisa del ruido.

## Las cuatro letras

| Letra | Significado | Cuántas por tarea |
| --- | --- | --- |
| **R** Responsable | Hace el trabajo | Al menos una |
| **A** Aprueba (rinde cuentas) | Aprueba el resultado y responde por él | Exactamente una |
| **C** Consultado | Opina antes o durante el trabajo; comunicación en dos sentidos | Las menos posibles |
| **I** Informado | Se le comunica el resultado; en un sentido | Las que hagan falta |

Una persona puede ser R y A en la misma tarea. Algunos equipos agregan una **S** de soporte (ayuda al R) o una **V** de verificar; quédate con las cuatro letras salvo que haya una razón.

## Cómo funciona

1. **Lista las tareas o decisiones** en los renglones: los entregables principales del proyecto, o los pasos de un proceso.
2. **Lista las personas o roles** en las columnas. Usa roles donde las personas puedan cambiar.
3. **Llena cada celda** con R, A, C, I o nada.
4. **Revisa cada renglón:** exactamente una A, al menos una R.
5. **Revisa cada columna:** alguien con muchas A puede ser un cuello de botella; alguien sin letras quizá no pertenece a la matriz; alguien con muchas C lo hace todo más lento.
6. **Acuérdala con las personas que aparecen en ella.** Una RACI que la gente no ha visto es solo un deseo.

## Cómo llenarla en StatLab

Elige **Proyecto › Definir y planear › Matriz RACI…**. Nombra hasta ocho personas o roles, una por columna, y luego agrega las tareas o decisiones como renglones y elige R, A, C o I en cada celda. StatLab cuenta los **problemas** de cada renglón, 0 cuando la tarea tiene exactamente una A y al menos una R, y las tareas con algún problema, para que un renglón sin A, o con dos, se vea antes de la revisión de Definir; una tarea sin A es una que nadie va a firmar. La matriz pertenece a Definir, y una segunda matriz para el proceso después del proyecto es una buena parte de la [entrega](learn:project-handoff) en Controlar.

## Ejemplo: la RACI del proyecto de engargolado

| Tarea | Líder | Ingeniero de proceso | Técnico de calidad | Supervisor de línea | Gerente de calidad | Gerente de planta |
| --- | --- | --- | --- | --- | --- | --- |
| Aprobar el acta | R | C | C | I | C | A |
| Estudio del sistema de medición del probador de fugas | A | C | R | I | C | |
| Reunir los datos base | A | R | R | C | I | |
| Probar la nueva estación | A | R | C | R | I | I |
| Pedir la aprobación del cliente | C | C | R | I | A | I |
| Actualizar el plan de control | R | R | C | C | A | I |
| Firmar la entrega | R | C | I | C | C | A |

Cada renglón tiene exactamente una A. Al leer las columnas: el líder aprueba tres tareas y es responsable de otras tres, lo esperado; el gerente de planta aprueba solo el acta y la entrega, lo que reserva el tiempo del patrocinador para las decisiones que lo necesitan. El primer borrador tenía dos A en "Pedir la aprobación del cliente" (el líder y la gerente de calidad); el equipo se quedó con la gerente de calidad, dueña de la relación con el cliente.

## Errores comunes

- **Dos A en una tarea.** Cuando dos personas responden por ella, ninguna lo hace.
- **Ninguna A.** La tarea se hace pero nunca se aprueba, o nunca se hace.
- **Todos consultados.** Cada C es una conversación; demasiadas frenan cada tarea.
- **Nombres a los que nadie preguntó.** Acuerda la matriz con quienes aparecen en ella.
- **No actualizarla nunca.** Cuando la gente cambia de rol, actualiza la matriz.

## Comprueba lo aprendido

1. *¿Cuántas A debe tener cada tarea?* Exactamente una.
2. *¿Cuál es la diferencia entre C e I?* A C se le pregunta antes o durante la tarea (dos sentidos); a I se le avisa después (un sentido).
3. *Una persona tiene A en doce de quince tareas. ¿Qué sugiere?* Un cuello de botella: considera si algunas aprobaciones se pueden delegar.

## Preguntas frecuentes

### ¿La misma persona puede ser R y A?

Sí. En tareas pequeñas, quien hace el trabajo muchas veces también responde por él. Escribe "A/R" o solo A, como prefiera tu equipo, pero con consistencia.

### ¿La RACI lleva personas o roles?

Roles para un proceso que dura más que el proyecto, personas para un proyecto con un equipo fijo. Los nombres facilitan actuar; los roles hacen que la matriz dure.

### ¿En qué se diferencia una RACI de un plan de acción?

La RACI dice quién juega qué papel en cada tipo de tarea. Un [plan de acción](learn:action-plan) lista acciones concretas con un responsable y una fecha cada una, y les da seguimiento hasta terminarlas.
