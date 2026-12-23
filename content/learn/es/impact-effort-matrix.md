---
title: Matriz de impacto vs. esfuerzo: logros rápidos y proyectos
description: Cómo una matriz de impacto vs. esfuerzo ordena ideas de mejora en logros rápidos, proyectos mayores, tareas de relleno e ideas a descartar, con un ejemplo de ocho ideas en una celda de maquinado.
slug: matriz-impacto-esfuerzo
category: improvement
tools: project.decisions.impact-effort
related: solution-desirability-matrix, pugh-matrix, pdca-cycle, five-whys, dmaic-explained
updated: 2026-12-23
---

**Una matriz de impacto vs. esfuerzo coloca cada idea de mejora en una cuadrícula según cuánto ayudaría (impacto) y cuánto trabajo costaría (esfuerzo).** La cuadrícula tiene cuatro cuadrantes: logros rápidos (alto impacto, poco esfuerzo), proyectos mayores (alto impacto, mucho esfuerzo), tareas de relleno (bajo impacto, poco esfuerzo) e ideas a descartar (bajo impacto, mucho esfuerzo). Es una forma rápida de ordenar una lista larga de ideas salida de una lluvia de ideas, de una sesión de [5 porqués](learn:five-whys) o de un evento kaizen, y de decidir qué hacer esta semana y qué necesita un plan.

## En palabras sencillas

Una lluvia de ideas deja a un equipo con muchas ideas y poco tiempo. Esta gráfica le hace dos preguntas a cada idea: cuánto ayudaría y cuánto trabajo daría. Las ideas que ayudan mucho con poco trabajo son logros rápidos, para hacerlos ya. Las que ayudan mucho pero dan trabajo de verdad se vuelven proyectos planeados. Las que ayudan poco con poco trabajo pueden llenar ratos libres, y las que dan mucho trabajo para poca ayuda se descartan. Es como ordenar una cochera llena de cosas: primero sacas lo grande y fácil, y dejas lo chico y engorroso para después.

## Cuándo usarla

- **Después de una lluvia de ideas**, para ordenar quince o cincuenta ideas en media hora.
- **En un evento kaizen o un ciclo PDCA**, para elegir qué probar durante el evento.
- **Para armar una lista de pendientes del proyecto**: los logros rápidos ahora, los proyectos mayores al plan del proyecto.
- **No para la elección final entre unas pocas opciones fuertes**: para eso usa una [matriz de deseabilidad de soluciones](learn:solution-desirability-matrix) o una [matriz de Pugh](learn:pugh-matrix).

## Cómo funciona

1. **Acuerden qué significa impacto** en este proyecto: menos defectos, menos paros, dinero ahorrado. Una sola medida hace comparables las calificaciones.
2. **Acuerden qué significa esfuerzo**: tiempo, dinero, personas y aprobaciones juntos.
3. **Califiquen cada idea** del 1 al 10 en cada eje, rápido y en grupo. Basta con calificaciones relativas; las ideas se comparan entre sí, no contra un estándar.
4. **Coloquen cada idea** en la cuadrícula. Las líneas divisorias suelen ir a la mitad de la escala (5.5 en una escala del 1 al 10), o en la mediana de las calificaciones para que las ideas se repartan parejo.
5. **Actúen por cuadrante**: hagan los logros rápidos, planeen los proyectos mayores, guarden las de relleno para los ratos libres, descarten el resto.

| | Poco esfuerzo | Mucho esfuerzo |
| --- | --- | --- |
| **Alto impacto** | Logros rápidos: hacerlos ya | Proyectos mayores: planearlos |
| **Bajo impacto** | Relleno: cuando convenga | Descartar: no vale el trabajo |

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Decisiones › Impacto vs. esfuerzo**. Captura una fila por idea con su impacto y su esfuerzo, cada uno de 1 (poco) a 10 (mucho), y, si quieres, un responsable. StatLab pone cada idea en su cuadrante, con una calificación mayor que 5.5 contando como alta: victoria rápida, proyecto mayor, relleno o tarea ingrata (la esquina de "descartar" de arriba). Dibuja la cuadrícula con cada idea rotulada, así que el dibujo pasa directo al reporte storyboard. Escribe los logros rápidos en el [plan de acción](learn:action-plan) del proyecto, cada uno con su responsable y fecha.

## Ejemplo: paros en una celda de maquinado

Un equipo de una celda de maquinado hizo una lluvia de ideas sobre los paros no planeados y calificó ocho ideas en una escala del 1 al 10, con las líneas divisorias en 5.5:

| Idea | Impacto | Esfuerzo | Cuadrante |
| --- | --- | --- | --- |
| 1. Tablero de siluetas para las herramientas de ajuste | 7 | 2 | Logro rápido |
| 2. Insertos de repuesto junto a la máquina | 8 | 1 | Logro rápido |
| 3. Revisión diaria del refrigerante en la hoja de arranque | 6 | 2 | Logro rápido |
| 4. Transportador automático de rebaba | 9 | 8 | Proyecto mayor |
| 5. Contadores de vida de herramienta en ambos tornos | 8 | 6 | Proyecto mayor |
| 6. Volver a rotular los cajones | 3 | 2 | Relleno |
| 7. Repintar las marcas del piso | 2 | 4 | Relleno |
| 8. Mover la celda junto al almacén | 4 | 10 | Descartar |

```chart
{"type": "scatter", "title": "Ocho ideas para tener menos paros no planeados", "x": [2, 1, 2, 8, 6, 2, 4, 10], "y": [7, 8, 6, 9, 8, 3, 2, 4], "xLabel": "Esfuerzo (1 a 10)", "yLabel": "Impacto (1 a 10)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Tres ideas son logros rápidos: un tablero para las herramientas de ajuste, insertos de repuesto junto a la máquina y una revisión diaria del refrigerante. Deberían hacerse esta semana. El transportador de rebaba y los contadores de vida de herramienta ayudarían mucho pero piden dinero y tiempo, así que van al plan del proyecto con un responsable y una fecha. Volver a rotular los cajones y repintar el piso pueden esperar a un día tranquilo. Mover toda la celda costaría mucho más de lo que ahorraría, así que se descarta.

### Los detalles

- **Las calificaciones son relativas.** Salieron del juicio del equipo, no de datos. Revisa el impacto de los dos proyectos mayores con los registros de paros antes de comprometer dinero: los contadores valen la pena solo si las fallas de insertos causan una parte real de los paros.
- **Ideas cerca de las líneas.** La idea 3 (impacto 6) queda cerca de la línea; otro equipo podría llamarla de relleno. Las ideas cerca de una línea merecen una segunda mirada en lugar de una decisión automática.
- **De la cuadrícula al plan.** Los logros rápidos también necesitan responsable y fecha. Los proyectos mayores necesitan un alcance y una medida, a menudo como su propio ciclo PDCA o una [matriz de deseabilidad de soluciones](learn:solution-desirability-matrix) contra otras opciones.

## Errores comunes

- **Calificar el esfuerzo solo por dinero.** Las aprobaciones, el tiempo parado para instalar y la capacitación también son esfuerzo.
- **Todo es de alto impacto.** Si casi todas las ideas quedan arriba, no se usó la escala; califica las ideas unas contra otras.
- **Hacer solo los logros rápidos.** Son fáciles, pero los proyectos mayores suelen tener la mayor parte de la ganancia.
- **No medir nunca el impacto después.** Comprueba que los logros rápidos sí redujeron el problema.

## Pon a prueba lo que aprendiste

1. Una idea califica impacto 8 y esfuerzo 9. ¿Qué debe hacer el equipo? *Planearla como proyecto mayor, con alcance, responsable y una revisión previa de su impacto.*
2. ¿Por qué calificar las ideas unas contra otras y no en una escala absoluta? *Porque el objetivo es ordenar esta lista; las calificaciones relativas son más rápidas y más consistentes.*
3. ¿A dónde van después los logros rápidos? *Al plan de acción, cada uno con responsable y fecha.*

## Preguntas frecuentes

### ¿Es lo mismo que una gráfica PICK?

Muy parecido. Una gráfica PICK nombra los cuadrantes Posible, Implementar, Reto y Eliminar (por sus siglas en inglés), pero la idea es la misma: impacto contra esfuerzo.

### ¿Dónde deben ir las líneas divisorias?

A la mitad de la escala es lo más sencillo. Si casi todas las ideas caen de un lado, usa la mediana de las calificaciones para que las ideas se repartan.

### ¿Las calificaciones pueden salir de datos?

Sí, y es mejor cuando los datos existen: el impacto de los registros de paros o de un diagrama de Pareto, el esfuerzo de estimaciones de costo. La cuadrícula funciona igual.

### ¿En qué se diferencia de una matriz de deseabilidad de soluciones?

Esta cuadrícula ordena muchas ideas rápido con dos preguntas. Una [matriz de deseabilidad de soluciones](learn:solution-desirability-matrix) califica unas pocas soluciones en varios criterios ponderados para la elección final.
