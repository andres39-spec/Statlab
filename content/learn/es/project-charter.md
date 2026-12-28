---
title: Acta del proyecto: cómo escribir una que el patrocinador firme
description: Qué lleva el acta de un proyecto, cómo plantear el problema y la meta con una línea base, un ejemplo resuelto de una línea de engargolado y los errores comunes.
slug: acta-del-proyecto
category: improvement
tools: project.define.charter
related: dmaic-explained, sipoc-diagram, financial-benefits, stakeholder-analysis, project-plan-gantt, raci-chart
updated: 2026-12-23
---

**El acta del proyecto (en inglés, *project charter*) es un acuerdo de una página entre un equipo y su patrocinador: qué problema va a resolver el proyecto, cómo se va a medir el éxito, qué entra y qué queda fuera del alcance, quién forma el equipo y cuándo debe terminar.** Es el primer entregable de la fase Definir de [DMAIC](learn:dmaic-explained), y la revisión de fase al final de Definir es, en la práctica, la firma del patrocinador en el acta. Una buena acta plantea el problema en números, fija una meta sobre la misma métrica y todavía no dice nada de causas ni de soluciones.

## En palabras sencillas

Antes de que un equipo dedique semanas a un problema, debe ponerse de acuerdo con el gerente que paga el trabajo sobre lo que va a intentar. El acta del proyecto es ese acuerdo en una página: qué está mal, qué tan grande es hoy, adónde quiere llegar el equipo, qué incluye y qué no, quién está en el equipo y cuándo debe estar listo. Funciona como la orden de trabajo de un taller mecánico: todos saben qué se pidió, y nadie se lleva una sorpresa al final.

## Cuándo usarla

- Al inicio de cualquier proyecto de mejora, antes de juntar datos.
- Cuando un proyecto se desvió y el equipo necesita volver a acordar qué está haciendo.
- Cuando dos departamentos no se ponen de acuerdo sobre quién es dueño de un problema: escribir el alcance lo aclara.
- En un 8D, un A3 o un evento kaizen el acta es más corta, pero las preguntas son las mismas.

## Qué lleva un acta

| Parte | Pregunta que responde | Buen ejemplo |
| --- | --- | --- |
| Planteamiento del problema | ¿Qué está mal, dónde, desde cuándo, cuánto? | "El rechazo en la prueba de fuga de la línea 4 subió de 2% a 4.8% de las mangueras entre marzo y agosto." |
| Justificación del negocio | ¿Por qué importa ahora? | "El desperdicio cuesta unos 36,000 dólares al año y el cliente abrió una alerta de calidad." |
| Enunciado de la meta | ¿Qué será cierto al terminar? | "Reducir el rechazo en la prueba de fuga de la línea 4 a 1.5% o menos para el 30 de abril." |
| Métrica principal | ¿Cómo medimos el problema y la meta? | Porcentaje de mangueras rechazadas en la prueba de fuga, por semana |
| Línea base y meta | ¿Dónde estamos y adónde vamos, en esa métrica? | 4.8% hoy, 1.5% al final |
| Métricas secundarias (de resguardo) | ¿Qué no debe empeorar mientras mejoramos? | Tiempo de ciclo, fuerza de arranque del engargolado |
| Alcance | ¿Qué entra y qué no? | Entra: engargolado y prueba de fuga de la línea 4. No entra: extrusión de la manguera, las otras líneas. |
| Equipo, patrocinador, líder, fechas | ¿Quién hace el trabajo, quién decide, para cuándo? | Cinco personas, el gerente de planta como patrocinador, de enero a abril |

Tres reglas mantienen honesta un acta:

1. **El planteamiento del problema no lleva causa ni solución.** "Fugas porque el dado de engargolado está gastado" supone la respuesta; "instalar un dado nuevo" se salta el proyecto.
2. **La meta va en la misma métrica que el problema.** Un problema en porcentaje de rechazo y una meta de "mejor capacitación" no se pueden comparar.
3. **El alcance tiene un adentro y un afuera.** Escribir lo que queda fuera es lo que impide que el proyecto crezca sin control.

## Cómo llenarla en StatLab

Elige **Proyecto › Definir y planear › Acta del proyecto…** dentro de un espacio de trabajo de proyecto (ve [DMAIC explicado](learn:dmaic-explained) para iniciar uno). El acta tiene cuatro partes:

- **El caso:** el planteamiento del problema, la justificación del negocio y el enunciado de la meta, con tus propias palabras.
- **La métrica:** la métrica principal y su unidad, la línea base y la meta. StatLab calcula el **cambio para llegar a la meta** (la meta menos la línea base) y el **cambio como porcentaje de la línea base**, para que veas de inmediato si la meta es un paso pequeño o un salto grande. Agrega abajo las métricas secundarias (de resguardo).
- **Alcance y fechas:** lo que está dentro y fuera del alcance, las fechas de inicio y de fin previsto, el patrocinador y el líder del proyecto.
- **Equipo:** un renglón por integrante con su nombre, rol y área. StatLab cuenta a los integrantes por ti.

El acta pertenece a la fase Definir. Cuando el patrocinador la aprueba en la revisión de fase de Definir (**Proyecto › Revisión de fase…**), la fase queda aprobada con su nombre y la fecha, y el acta entra al reporte storyboard con el resto del proyecto.

## Ejemplo: rechazos en la prueba de fuga de una línea de engargolado

Una planta fabrica mangueras de freno: una manguera de hule con conexiones de acero engargoladas en cada extremo. Cada manguera se prueba a presión. Durante el verano subieron los rechazos en la prueba de fuga de la línea 4, y el cliente abrió una alerta de calidad. El gerente de planta le pide a un Green Belt que dirija un proyecto. El equipo escribe:

- **Planteamiento del problema:** "Desde marzo, el rechazo en la prueba de fuga de la línea 4 promedia 4.8% de las mangueras, contra 2.0% en los doce meses anteriores. Se desechan unas 880 mangueras al mes."
- **Justificación del negocio:** "El desperdicio de la línea 4 cuesta unos 36,000 dólares al año con los volúmenes actuales, y la alerta de calidad del cliente pone en riesgo el siguiente contrato de la línea."
- **Enunciado de la meta:** "Reducir el rechazo en la prueba de fuga de la línea 4 a 1.5% o menos, sostenido durante cuatro semanas, para el 30 de abril."
- **Métrica principal:** porcentaje de mangueras rechazadas en la prueba de fuga, por semana. **Unidad:** por ciento.
- **Línea base:** 4.8. **Meta:** 1.5.
- **Métricas secundarias:** tiempo de ciclo del engargolado (no más de 14 s) y fuerza de arranque del engargolado (no menor que hoy).
- **Dentro del alcance:** engargolado y prueba de fuga de la línea 4, en los dos turnos. **Fuera del alcance:** extrusión de la manguera, suministro de conexiones, líneas 1 a 3.
- **Equipo:** el líder, un ingeniero de proceso, un operador de engargolado de cada turno y un técnico de calidad (cinco integrantes).

StatLab muestra el cambio para llegar a la meta como **−3.3** (1.5 menos 4.8, en puntos porcentuales) y el cambio como porcentaje de la línea base como **−68.75%**: el equipo promete quitar más de dos tercios de los rechazos. Es ambicioso, pero coincide con el 2.0% que la línea logró el año pasado, lo que muestra que el proceso puede dar más.

La hoja de [beneficios financieros](learn:financial-benefits) pone una cifra a la justificación del negocio, y el [plan del proyecto](learn:project-plan-gantt) convierte la fecha de fin prevista en tareas.

## Errores comunes

- **Una causa en el planteamiento del problema.** Predispone al equipo antes de juntar datos.
- **Una meta sin línea base.** "Reducir el rechazo 50%" no significa nada si nadie midió la tasa de hoy de la misma forma.
- **Una métrica que todavía nadie puede medir.** Si los datos no existen, la primera tarea de Medir es juntarlos; dilo en el acta.
- **Un alcance demasiado grande.** "Todas las fugas de todas las líneas" es un programa, no un proyecto. Acótalo hasta que un equipo pueda terminar en tres a seis meses.
- **Ninguna métrica de resguardo.** El rechazo puede bajar porque alguien bajó la presión de prueba. Las métricas de resguardo lo detectan.
- **Un acta que nadie firmó.** Sin la aprobación del patrocinador, el equipo no tiene mandato cuando necesita tiempo, dinero o ayuda de otros departamentos.

## Comprueba lo aprendido

1. *"Reducir el desperdicio instalando un dado nuevo." ¿Qué está mal en esta meta?* Nombra una solución, no un objetivo en la métrica. Escribe el objetivo ("rechazo de 1.5% o menos") y deja que el proyecto encuentre la solución.
2. *La línea base es 4.8% y la meta 1.5%. ¿Qué muestra StatLab como cambio?* −3.3, que es −68.75% de la línea base.
3. *¿Para qué escribir lo que queda fuera del alcance?* Para que el proyecto no crezca y para que otros equipos sepan qué no va a resolver.

## Preguntas frecuentes

### ¿Qué tan larga debe ser el acta?

Una página. Si necesita más, probablemente el problema aún no está claro o el alcance es demasiado amplio.

### ¿Puede cambiar el acta durante el proyecto?

Sí, pero a propósito. Si la fase Medir muestra que la línea base estaba mal, o el patrocinador acota el alcance, actualiza el acta y pide que el patrocinador apruebe el cambio en la siguiente revisión de fase.

### ¿Cuál es la diferencia entre el planteamiento del problema y el enunciado de la meta?

El planteamiento describe el presente: qué está mal y qué tan grande es. El enunciado de la meta describe el futuro: el valor de la misma métrica cuando termine el proyecto, y para cuándo.

### ¿Quién firma el acta?

El patrocinador, el gerente dueño del proceso y de su presupuesto, la aprueba. El dueño del proceso que mantendrá la ganancia después del proyecto también debe estar de acuerdo.
