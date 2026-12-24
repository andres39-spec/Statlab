---
title: Análisis de partes interesadas: quién impulsa o frena tu proyecto
description: Cómo listar las partes interesadas de un proyecto, calificar su influencia y su apoyo, y planear cómo sumar a cada una, con un ejemplo resuelto de una planta.
slug: analisis-de-partes-interesadas
category: improvement
tools: project.define.stakeholders
related: project-charter, raci-chart, dmaic-explained, kaizen-event
updated: 2026-12-23
---

**Un análisis de partes interesadas lista a las personas y grupos a los que un proyecto afecta o de los que depende, califica cuánta influencia tiene cada uno y cuánto apoya hoy el proyecto, y planea qué hacer para que cada uno lo apoye tanto como el proyecto necesita.** Se construye en la fase Definir, junto al [acta](learn:project-charter), y se revisa en cada revisión de fase. Muchos proyectos técnicamente sólidos fracasan porque alguien con influencia se llevó una sorpresa, no porque el análisis estuviera mal; esta herramienta es la forma de evitarlo.

## En palabras sencillas

Todo cambio tiene gente que gana, gente que pierde y gente que simplemente tiene que hacer las cosas de otra forma. Algunas de esas personas pueden detener un proyecto con una palabra. Un análisis de partes interesadas las anota a todas, registra cuánto peso tiene cada una, si hoy está a favor o en contra del cambio y dónde necesita el equipo que esté. Después planea una conversación o un paso para cada persona que todavía no está ahí. Es como planear una mudanza en familia: piensas con tiempo a quién hay que preguntarle, a quién hay que avisarle y a quién le va a preocupar, antes de empacar las cajas.

## Cuándo usarlo

- Al inicio de todo proyecto que cambie la forma en que la gente trabaja.
- Cuando un proyecto necesita tiempo, presupuesto o aprobación de otro departamento.
- Antes de un piloto o de una entrega, cuando personas fuera del equipo deben empezar a hacer algo nuevo.
- Cuando un proyecto se estancó y nadie está seguro de por qué.

## Cómo funciona

1. **Lista a las partes interesadas.** Empieza por el [SIPOC](learn:sipoc-diagram): proveedores, clientes y todos los que trabajan en el proceso. Agrega a los gerentes, las áreas de apoyo (mantenimiento, sistemas, finanzas), el sindicato y las partes externas.
2. **Califica la influencia.** ¿Cuánto puede ayudar o bloquear el proyecto esta persona o grupo? Alta, media o baja es suficiente.
3. **Califica el apoyo actual.** Una escala común va de muy en contra, pasando por en contra y neutral, hasta a favor y liderando.
4. **Fija el apoyo necesario.** No todos tienen que liderar. Algunos solo necesitan dejar de resistirse; unos pocos deben ayudar activamente.
5. **Planea cómo cerrar la brecha.** Para cada parte interesada cuyo apoyo actual esté por debajo del necesario, escribe qué le importa, su preocupación probable, la acción que la atiende, quién la hace y para cuándo.
6. **Revísalo en cada revisión de fase.** El apoyo cambia conforme el proyecto muestra resultados.

## Cómo llenarlo en StatLab

Elige **Proyecto › Definir y planear › Análisis de partes interesadas…**. Agrega un renglón por parte interesada con su nombre o grupo, su rol, el impacto del proyecto sobre ella y su influencia, cada uno del 1 al 5, dónde está ahora y dónde la necesita el proyecto (en contra, con dudas, neutral, a favor o impulsor), y cómo la va a sumar el equipo. StatLab calcula la **prioridad** de cada renglón, impacto por influencia, y los **pasos por mover** desde donde está hasta donde se necesita; los renglones con pasos por mover son los que hay que atender. Dibuja las partes interesadas en una cuadrícula de impacto contra influencia, dividida en cuatro esquinas: gestionar de cerca, mantener satisfechos, mantener informados y vigilar. En el ejemplo de abajo, la influencia "alta" es 5 y la "media" 3, "Liderando" es impulsor y "En contra" sigue siendo en contra. El análisis pertenece a la fase Definir; guárdalo en el espacio de trabajo y actualízalo antes de cada revisión de fase. Algunos equipos lo dejan fuera del reporte storyboard que ve mucha gente, porque registra juicios francos sobre personas.

## Ejemplo: cambiar cómo se prueban las mangueras

El proyecto de engargolado del ejemplo del [acta](learn:project-charter) va a mover la prueba de fuga del final de la línea a justo después del engargolado, y a cambiar el método de presión. El equipo anota:

| Parte interesada | Influencia | Apoyo hoy | Necesario | Preocupación | Plan |
| --- | --- | --- | --- | --- | --- |
| Gerente de planta (patrocinador) | Alta | Liderando | Liderando | Resultados para abril | Avance mensual en la revisión de fase |
| Gerente de calidad | Alta | Neutral | A favor | El cliente debe aprobar un cambio de prueba | Preparar con ella la solicitud de cambio; ella la presenta al cliente |
| Supervisor de la línea 4 | Media | En contra | A favor | Perder producción durante la prueba | Hacer la prueba en el turno más tranquilo; mostrar la producción cada día |
| Operadores de engargolado | Media | Neutral | A favor | Más trabajo en su estación | Incluir a dos operadores en el diseño de la nueva estación |
| Mantenimiento | Media | Neutral | Neutral | Otra máquina que atender | Incluir el probador en el plan de mantenimiento actual |
| Ingeniero de calidad del cliente | Alta | Neutral | A favor | Cualquier cambio a un proceso aprobado | Compartir pronto los datos y el plan de validación |

El análisis muestra el riesgo real: dos partes interesadas de alta influencia (la gerente de calidad y el ingeniero del cliente) están hoy neutrales, y el cambio necesita a las dos. El equipo pasa la solicitud de cambio al cliente al inicio del plan en lugar de al final.

## Errores comunes

- **Listar solo a los gerentes.** Los operadores que están en contra de un cambio pueden hacerlo fracasar en silencio.
- **Tomar "neutral" como suficiente.** Una parte neutral con alta influencia necesita un plan si el proyecto requiere su apoyo.
- **Hacerlo una sola vez.** El apoyo se mueve; revísalo en cada revisión de fase.
- **Ningún responsable por acción.** Un plan de "hablar con mantenimiento" sin un nombre al lado no sucede.
- **Compartirlo sin cuidado.** Escribe juicios que te sentirías bien de que la persona leyera, o deja el análisis dentro del equipo central.

## Comprueba lo aprendido

1. *¿Qué partes interesadas necesitan un plan?* Aquellas cuyo apoyo actual está por debajo del que el proyecto necesita, empezando por las de más influencia.
2. *¿Todos deben apoyar activamente el proyecto?* No. Algunos solo necesitan estar informados o dejar de resistirse.
3. *¿Por dónde puedes empezar la lista?* Por el SIPOC: proveedores, clientes y la gente del proceso.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre un análisis de partes interesadas y una matriz RACI?

El análisis de partes interesadas trata del apoyo: quién puede ayudar o bloquear y cómo sumarlo. La [matriz RACI](learn:raci-chart) trata de los roles: quién hace cada tarea, quién la aprueba y a quién se consulta o se informa.

### ¿Se comparte el análisis con el patrocinador?

Normalmente sí, porque el patrocinador muchas veces puede llegar a las partes interesadas que el equipo no alcanza. Escríbelo con hechos.

### ¿Y si una parte interesada clave sigue en contra?

Pregúntale por qué, con datos y en persona. Si la preocupación es válida, cambia el plan. Si el proyecto aún la necesita, llévalo con el patrocinador antes de la siguiente revisión de fase.
