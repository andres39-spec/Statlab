---
title: Cómo hacer un evento kaizen: mejora un área en una semana intensa
description: Cómo preparar, llevar a cabo y dar seguimiento a un evento kaizen, del estado actual a un estado futuro probado en piso, con una celda balanceada al takt time.
slug: evento-kaizen
category: improvement
tools:
related: value-stream-map, process-map, action-plan, pdca-cycle, oee-calculator, a3-report
updated: 2026-12-23
---

**Un evento kaizen es un esfuerzo de mejora corto e intenso, normalmente de tres a cinco días, en el que un equipo de varias áreas estudia un área de trabajo, diseña una mejor forma de trabajar, la prueba en el piso durante el evento y termina con el cambio en marcha y una lista corta de acciones abiertas.** También se le llama blitz de mejora o evento de mejora rápida; "kaizen" es la palabra japonesa para "cambio para mejorar", usada aquí como simple descripción. El evento en sí es solo la parte de en medio: la preparación en las semanas previas y el seguimiento en los 30 días posteriores deciden si las ganancias duran.

## En palabras sencillas

Un evento kaizen junta a un equipo pequeño en un área de trabajo durante unos días, sin otras tareas, para mejorar el trabajo que se hace ahí. Observan cómo se hace hoy y lo cronometran, deciden cómo debería hacerse, mueven mesas y cambian el método ahí mismo, y prueban la forma nueva antes de que termine la semana. Lo que no se alcanza a terminar va a una lista con nombres y fechas. Es como un fin de semana reorganizando la cocina con toda la familia: ven los problemas juntos, arreglan casi todos en el momento y anotan lo que todavía necesita un anaquel nuevo.

## Cuándo usarlo

- El problema es local de un área y sus causas son en su mayoría visibles: caminatas, esperas, distribución, desbalance, cambios de modelo largos.
- El equipo puede hacer cambios físicos durante el evento.
- Un mapa de flujo de valor señaló esta área como el lugar donde trabajar.
- No para problemas cuya causa es desconocida y está escondida en la variación: esos necesitan un proyecto [DMAIC](learn:dmaic-explained).

## Las cuatro fases

| Fase | Qué sucede | Herramientas habituales |
| --- | --- | --- |
| Preparar (2 a 4 semanas antes) | Elegir el área, fijar el alcance y las metas, formar el equipo, reunir datos | Acta, plan del proyecto |
| Estado actual (días 1 y 2) | Observar y cronometrar el trabajo, contar el desperdicio | [Mapa de flujo de valor](learn:value-stream-map), [mapa de proceso](learn:process-map), balanceo de línea, auditoría 5S |
| Estado futuro y prueba (días 3 y 4) | Diseñar la forma nueva, probarla, medirla | Cambio rápido, dimensionamiento de kanban, trabajo estandarizado, impacto vs. esfuerzo |
| Seguimiento (30 días después) | Cerrar las acciones abiertas, revisar que las ganancias se mantengan | [Plan de acción](learn:action-plan), lecciones aprendidas |

El día 5, el equipo suele presentar los resultados a los gerentes en el piso.

## Ejemplo: rebalancear una celda de ensamble

Una celda ensambla actuadores eléctricos. **Preparar:** el cliente necesita **360 actuadores por turno**, y el turno tiene 450 minutos de tiempo de trabajo (27,000 segundos), así que el **takt time** es 27,000 ÷ 360 = **75 segundos**. La celda tiene cinco estaciones; la meta del acta es cumplir la demanda sin tiempo extra.

**Estado actual:** el equipo cronometra cada estación diez veces y toma el tiempo típico:

| Estación | Antes (s) | Después (s) |
| --- | --- | --- |
| 1. Carcasa y engranes | 48 | 72 |
| 2. Motor | 70 | 74 |
| 3. Cableado y tarjeta | 82 | 73 |
| 4. Tapa y tornillos | 55 | 71 |
| 5. Prueba y etiqueta | 35 | (repartida en 1 a 4) |
| **Trabajo total** | **290** | **290** |

La estación 3 tarda 82 s, por encima del takt time: la celda puede hacer como máximo 27,000 ÷ 82 = 329 actuadores por turno, 31 menos que la demanda, así que trabaja tiempo extra todos los días. Las otras estaciones la esperan. El contenido de trabajo es de 290 s, así que la celda necesita al menos 290 ÷ 75 = 3.87, es decir, **4 operadores**, no 5.

**Estado futuro y prueba:** el equipo pasa la prueba de la tarjeta de la estación 5 al dispositivo de la estación 3, reparte el cableado entre las estaciones 2 y 3, y distribuye el etiquetado y la prueba a lo largo de la línea. Con cuatro estaciones de 71 a 74 s, todas por debajo del takt time, la celda puede hacer 27,000 ÷ 74 = 364 por turno. La eficiencia de balanceo sube de 290 ÷ (5 × 75) = 77% a 290 ÷ (4 × 75) = 97%. El quinto operador pasa a un puesto de surtido de kits que alimenta la celda. La prueba del día 4 produce 362 actuadores en el turno.

**Seguimiento:** seis acciones abiertas (un dispositivo nuevo, las hojas de trabajo estandarizado, un anaquel para kits) entran al plan de acción con responsables; todas se cierran en 26 días, y la producción se mantiene en la demanda sin tiempo extra.

## Cómo llevarlo en StatLab

Inicia un espacio de trabajo con **Proyecto › Nuevo espacio de trabajo…** y elige la ruta **evento kaizen**. Aparecen las cuatro fases con sus revisiones: alcance, equipo y datos listos antes del evento; el estado actual visto y medido en el lugar de trabajo; el estado futuro probado y sus resultados medidos; y las acciones abiertas cerradas en 30 días. Cada una sugiere sus herramientas: el acta y el plan; el mapa de flujo de valor, el mapa de proceso, el balanceo de línea y la auditoría 5S; el cambio rápido, el dimensionamiento de kanban, el trabajo estandarizado y el impacto vs. esfuerzo; y el plan de acción y las lecciones aprendidas. **Proyecto › Revisión de fase…** cierra cada fase, y **Proyecto › Reporte storyboard…** da la presentación del día 5 y el registro para el seguimiento.

## Errores comunes

- **Sin preparación.** Un equipo que pasa el día 1 juntando datos básicos pierde una quinta parte del evento.
- **Un alcance demasiado grande.** Una celda o un proceso, no un departamento entero.
- **Cambios solo en papel.** El sentido del evento es probar la forma nueva en el piso.
- **Sin seguimiento.** Sin la revisión a 30 días, las acciones abiertas siguen abiertas y el área regresa a como estaba.
- **Operadores como espectadores.** Quienes trabajan en el área deben estar en el equipo.

## Comprueba lo aprendido

1. *450 minutos de tiempo de trabajo y una demanda de 360 por turno: ¿cuál es el takt time?* 75 segundos.
2. *290 segundos de trabajo con un takt time de 75 segundos: ¿cuántos operadores como mínimo?* 3.87, o sea 4.
3. *¿Por qué importa la fase de seguimiento?* Cierra las acciones abiertas y revisa que las ganancias se mantengan.

## Preguntas frecuentes

### ¿Cuánto dura un evento kaizen?

Normalmente de tres a cinco días en el piso, con dos a cuatro semanas de preparación y 30 días de seguimiento.

### ¿Quién debe estar en el equipo?

De seis a diez personas: operadores del área, un supervisor, alguien de mantenimiento y de ingeniería, y una o dos personas de fuera del área que hagan preguntas frescas.

### ¿Cuál es la diferencia entre un evento kaizen y la mejora continua?

Un evento kaizen es una ráfaga de esfuerzo concentrado en un área. La mejora continua es el hábito diario de hacer cambios pequeños. Los eventos funcionan mejor en una planta que también mejora todos los días, para que las ganancias se conserven.
