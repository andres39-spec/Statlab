---
title: Lecciones aprendidas: registrar lo que enseñó un proyecto y reusarlo
description: Cómo hacer una revisión de lecciones aprendidas al cerrar un proyecto, escribir lecciones que otros puedan usar y convertirlas en acciones y estándares, con un ejemplo de reducción de fugas.
slug: lecciones-aprendidas
category: improvement
tools: project.improve.lessons
related: project-handoff, pdca-cycle, 8d-problem-solving, fmea-explained, dmaic-explained, containment-actions
updated: 2026-12-23
---

**Una revisión de lecciones aprendidas registra lo que un proyecto le enseñó al equipo, qué funcionó, qué no y qué hacer distinto, en una forma que otros equipos puedan encontrar y usar.** Se hace al final de un proyecto o de una fase importante, y su resultado es una lista corta de lecciones, cada una con la situación que la enseñó, la recomendación, quién debe saberla y una acción que la incorpora a un estándar, una lista de verificación o un AMEF. Sin ese último paso, las lecciones se escriben y se olvidan.

## En palabras sencillas

Cada proyecto enseña algo: un atajo que funcionó, un retraso que nadie vio venir, una revisión que debió estar desde el principio. Si nadie lo escribe, el siguiente equipo comete los mismos errores. Una revisión de lecciones aprendidas es una junta corta al final de un proyecto en la que el equipo pregunta qué salió bien, qué salió mal y qué haría distinto, y luego se asegura de que cada lección cambie algo, como una lista de verificación, un estándar o la lista de riesgos de productos parecidos. Es como un equipo deportivo que ve la repetición después de un partido y cambia su entrenamiento para el siguiente.

## Cuándo usarlas

- **Al final de cada proyecto de mejora**, como parte de la [entrega](learn:project-handoff).
- **Después de una fase importante o una revisión de fase** en un proyecto largo, mientras los recuerdos están frescos.
- **Después de un incidente o una queja del cliente**, al final de un [8D](learn:8d-problem-solving).
- **Antes de empezar un proyecto parecido**: lee las lecciones de los anteriores.

## Cómo funciona

1. **Reúne al equipo** y, si se puede, al patrocinador y al dueño del proceso, durante una hora. Sin culpas: el tema es el proceso y las decisiones, no las personas.
2. **Repasa los hechos**: la meta, el calendario, los resultados contra el plan.
3. **Haz cuatro preguntas**: ¿Qué nos propusimos hacer? ¿Qué pasó? ¿Por qué hubo una diferencia? ¿Qué haríamos igual o distinto la próxima vez?
4. **Escribe cada lección** de modo que un desconocido pueda usarla: la situación, lo que pasó, el efecto y la recomendación. "Mide el tiempo de reposición antes de dimensionar los kanbans; nuestra estimación era la mitad del real" es útil; "la comunicación podría ser mejor" no lo es.
5. **Clasifica cada lección**: lo que funcionó (seguir haciéndolo), lo que hay que mejorar, y su tema (planeación, datos, técnico, personas).
6. **Asigna una acción** que haga que la lección se quede: actualizar una plantilla, un estándar, una lista de verificación, un AMEF o un curso de capacitación, con responsable y fecha.
7. **Compártela** donde la buscará el siguiente equipo: el archivo del proyecto, una base de lecciones, el AMEF de productos parecidos.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Mejorar y entregar › Lecciones aprendidas**. La herramienta guarda tres tablas sencillas: **Lo que salió bien**, cada lección con por qué funcionó; **Qué cambiar la próxima vez**, cada una con qué hacer en su lugar; y **Qué aprovechar en otro lado**, cada una con dónde más aplica y quién la comparte. StatLab no agrega conteos ni categorías propias: las tres tablas son las categorías. Escribe la acción de cada lección, con su responsable y fecha, en el [plan de acción](learn:action-plan) del proyecto, para darle seguimiento con las demás; el reporte storyboard incluye las lecciones con la fase en que están archivadas, por lo general la última.

## Ejemplo: el proyecto de reducción de fugas

Al final del proyecto de la línea de bombas (consulta el [plan piloto](learn:pilot-plan) y la [entrega](learn:project-handoff)), el equipo hace una revisión de una hora y registra seis lecciones. En StatLab las dos que funcionaron van en **Lo que salió bien** y las cuatro por mejorar en **Qué cambiar la próxima vez**, cada recomendación como qué hacer en su lugar; la lección del AMEF va también en **Qué aprovechar en otro lado**, para las dos familias de bombas parecidas, y las acciones van en el plan de acción:

| Categoría | Tema | Lección y recomendación | Acción |
| --- | --- | --- | --- |
| Funcionó | Datos | El registro del banco de pruebas de fugas ya guardaba cada resultado por turno, así que la línea base tomó un día. Revisa los registros existentes antes de planear una recolección de datos nueva. | Agregar "revisar los registros existentes" a la plantilla del plan de recolección de datos |
| Funcionó | Técnico | Un piloto de dos semanas en una línea encontró el aumento de 2 segundos en el ciclo antes del despliegue. Prueba primero en una línea los cambios al proceso de apriete. | Ninguna: ya es la práctica |
| Mejorar | Planeación | La capacitación del turno de noche se planeó tarde y retrasó dos semanas la entrega. Planea la capacitación de todos los turnos cuando se planea el piloto. | Agregar la capacitación de todos los turnos a la plantilla del plan piloto |
| Mejorar | Técnico | El AMEF de proceso calificó el apriete disparejo con ocurrencia 3, pero causó la mayoría de las fugas. Revisa las calificaciones de ocurrencia contra los datos de defectos en cada actualización del AMEF. | Revisión del AMEF de las dos familias de bombas parecidas, en 2 meses |
| Mejorar | Personas | El dueño del proceso se unió hasta la entrega y cuestionó decisiones tomadas meses antes. Incluye al dueño del proceso desde la fase Medir. | Agregar al dueño del proceso a la lista del equipo en el acta del proyecto |
| Mejorar | Datos | La prueba de fugas no registraba qué proveedor de tapas se usó, así que el equipo no pudo descartar rápido a los proveedores. Registra el lote de material en el banco de pruebas. | Solicitud de cambio del registro del banco de pruebas, con responsable y fecha |

```formula
lecciones = 6: funcionaron 2, por mejorar 4; acciones = 5, todas abiertas
```

## Cómo interpretar los resultados

### En palabras sencillas

El equipo aprendió seis cosas, dos que vale la pena repetir y cuatro que vale la pena corregir. Las lecciones más útiles son de planeación: capacitar pronto a todos los turnos, traer al proyecto desde el principio a la persona que va a operar el proceso y revisar los registros que ya existen antes de juntar datos nuevos. Una lección va más allá de este proyecto: la lista de riesgos de dos familias de bombas parecidas también podría estar subestimando el apriete disparejo, así que esas listas se revisarán en los próximos dos meses. Cinco de las seis tienen una acción que cambia una plantilla o un documento, así que el siguiente equipo se beneficia sin tener que leer este.

### Los detalles

- **Accionables.** Cinco de seis lecciones llevan a un cambio en una plantilla, un documento o un proceso, la forma en que las lecciones sobreviven a los cambios de personal.
- **Entre productos.** La lección del AMEF es la más valiosa: lleva conocimiento de una familia de productos a otras, donde una falla parecida todavía no ha ocurrido.
- **Sin culpas.** Las lecciones describen decisiones y procesos ("el dueño del proceso se unió hasta la entrega"), no faltas de las personas, lo que mantiene honesta la siguiente revisión.
- **Seguimiento.** Las acciones abiertas pertenecen al plan de acción del proyecto; el patrocinador las revisa en la siguiente revisión del programa de mejora.

## Errores comunes

- **Solo lo negativo.** Lo que funcionó vale la pena repetirlo, y decirlo mantiene constructiva la junta.
- **Lecciones vagas.** "Mejor planeación" no se puede llevar a la acción; di qué planear, cuándo y por qué.
- **Sin acción.** Una lección que no cambia nada es una nota en un archivo que nadie abre.
- **Culpas.** Si la gente teme ser nombrada, las lecciones reales no se dicen.
- **Esperar hasta el final** de un proyecto largo, cuando los detalles ya se olvidaron. Haz revisiones cortas en cada revisión de fase.

## Pon a prueba lo que aprendiste

1. ¿Qué hace que una lección le sirva a otro equipo? *Que diga la situación, lo que pasó, el efecto y una recomendación concreta.*
2. ¿Por qué ligar una acción a cada lección? *Para que la lección cambie un estándar, una plantilla o un AMEF, en lugar de olvidarse.*
3. ¿Quién debe participar? *El equipo y, de preferencia, el patrocinador y el dueño del proceso; la revisión debe ser sin culpas.*

## Preguntas frecuentes

### ¿Cuándo hay que registrar las lecciones aprendidas?

Al final del proyecto y, en proyectos largos, en cada revisión de fase. Algunos equipos también llevan una lista durante el proyecto.

### ¿Dónde hay que guardar las lecciones?

Donde las buscará el siguiente equipo: en el archivo del proyecto, en una lista compartida de lecciones y, lo más eficaz, en las propias plantillas, estándares y AMEF.

### ¿En qué se diferencia de una retrospectiva?

Es la misma idea. Retrospectiva es el nombre que usan los equipos ágiles de software, a menudo después de cada ciclo corto.

### ¿Y si el proyecto fracasó?

Sus lecciones suelen ser las más valiosas. Registra por qué no se alcanzó la meta y qué lo habría mostrado antes.
