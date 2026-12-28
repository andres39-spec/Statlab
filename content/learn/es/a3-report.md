---
title: Reporte A3: resolver un problema en una sola hoja de papel
description: Cómo escribir un reporte A3: contexto, estado actual, meta, causas, contramedidas y seguimiento en una página, con un ejemplo resuelto de embarques tardíos.
slug: reporte-a3
category: improvement
tools:
related: pdca-cycle, five-whys, cause-and-effect-diagram, action-plan, process-map, kaizen-event
updated: 2026-12-23
---

**Un reporte A3 cuenta toda la historia de la solución de un problema en una sola hoja de papel tamaño A3 (unos 30 × 42 cm): el contexto, el estado actual, la meta, el análisis de las causas, las contramedidas, el plan y el seguimiento.** Viene de la práctica lean, donde la hoja es a la vez una herramienta para pensar y una forma de lograr acuerdos: el autor la escribe con las personas involucradas y se la muestra a su jefe, que lo guía haciendo preguntas. Sigue la lógica del ciclo [PDCA](learn:pdca-cycle), con la mitad izquierda para Planear y la derecha para Hacer, Verificar y Actuar.

## En palabras sencillas

Un reporte A3 es toda la historia de cómo se resolvió un problema en una hoja grande de papel. El lado izquierdo dice por qué importa el problema, qué pasa hoy en números, cuál es la meta y qué está causando la diferencia. El lado derecho dice qué se hará con cada causa, quién lo hace y cuándo, y cómo sabrá el equipo que funcionó. Como debe caber en una página, el autor tiene que quedarse solo con lo que importa, y cualquiera puede leer la historia en cinco minutos. Es como una tarjeta de receta que además dice por qué el platillo salió mal la vez pasada y cómo lo corrige esta versión.

## Las partes de la hoja

| Parte | Qué contiene |
| --- | --- |
| Título | El problema, en pocas palabras |
| 1. Contexto | Por qué importa al negocio y al cliente |
| 2. Estado actual | Lo que pasa hoy, dibujado y medido: un mapa sencillo, una gráfica, los números |
| 3. Meta | El objetivo, en la misma medida, con una fecha |
| 4. Análisis de causa raíz | Las causas de la diferencia, revisadas contra hechos: una espina de pescado, 5 porqués, un diagrama de Pareto |
| 5. Contramedidas | Una o más por cada causa |
| 6. Plan | Quién hace qué y para cuándo |
| 7. Seguimiento | Cómo se revisarán los resultados y qué se aprendió |

## Cuándo usarlo

- Para problemas que toman días o semanas, no meses: un A3 es más ligero que un proyecto DMAIC.
- Para proponer un cambio y lograr acuerdo entre departamentos.
- Como herramienta de entrenamiento: las preguntas del jefe sobre cada parte son la forma en que la gente aprende a resolver problemas.
- Para reportar una mejora terminada en un formato que cualquiera puede leer.

## Ejemplo: embarques tardíos de refacciones

**Contexto.** Una planta embarca refacciones a distribuidores. Los embarques tardíos traen penalizaciones y pedidos perdidos. **Estado actual.** El trimestre pasado, el 11.5% de los pedidos de refacciones (138 de 1,200) se embarcaron después de la fecha prometida. Un [mapa de proceso](learn:process-map) del surtido de pedidos muestra tres entregas entre áreas y una liberación diaria por lote a las 2 de la tarde. Un diagrama de Pareto de los 138 pedidos tardíos por motivo:

```chart
{"type": "pareto", "title": "Pedidos de refacciones tardíos por motivo, último trimestre", "categories": ["La pieza no estaba en el anaquel", "Liberado después del lote de las 2", "Pieza equivocada", "La paquetería no recogió", "Otros"], "counts": [62, 41, 17, 11, 7], "yLabel": "Pedidos tardíos"}
```

**Meta.** 3% o menos de pedidos tardíos al final del próximo trimestre. **Análisis de causa raíz.** "La pieza no estaba en el anaquel" (62 de 138, 45%) se rastrea con [5 porqués](learn:five-whys) hasta puntos de reorden fijados hace tres años, antes de que se duplicara la demanda de dos modelos de bomba. "Liberado después del lote" (41, 30%) se rastrea hasta la única liberación diaria. **Contramedidas.** Recalcular los puntos de reorden con la demanda del año pasado para las 200 piezas principales; liberar pedidos al surtido cada dos horas. **Plan.** Responsables y fechas en un [plan de acción](learn:action-plan). **Seguimiento.** Tasa semanal de pedidos tardíos en una gráfica de corridas; después de ocho semanas es 2.6%, y los puntos de reorden entran al calendario anual de planeación.

## Cómo llevarlo en StatLab

Inicia un espacio de trabajo con **Proyecto › Nuevo espacio de trabajo…** y elige **Reporte A3**. Sus cuatro fases siguen la hoja: contexto, estado actual y meta (con el acta y un mapa de proceso); análisis de causa raíz (espina de pescado y 5 porqués); contramedidas y plan (impacto vs. esfuerzo y el plan de acción); y resultados y seguimiento (trabajo estandarizado y lecciones aprendidas). La primera fase sugiere un diagrama de Pareto y la última una gráfica de series de tiempo; los análisis que corres se pueden ligar a su fase. **Proyecto › Revisión de fase…** cierra cada parte con su lista de verificación, y **Proyecto › Reporte storyboard…** imprime la historia en orden, lista para compartir.

## Errores comunes

- **Empezar por las contramedidas.** La mitad izquierda debe justificar la derecha.
- **Un estado actual sin números.** "Los embarques llegan tarde seguido" es una opinión; 138 de 1,200 es un hecho.
- **Causas que nadie revisó.** Cada causa de la hoja debe apuntar a una evidencia.
- **Demasiado texto.** Si no cabe, todavía no está claro. Usa dibujos y gráficas.
- **Escribirlo solo en un escritorio.** El A3 se escribe con quienes hacen el trabajo, en el lugar donde sucede.

## Comprueba lo aprendido

1. *¿Qué mitad de la hoja lleva el paso Planear de PDCA?* La izquierda: contexto, estado actual, meta y causas.
2. *En el ejemplo, ¿qué parte de los pedidos tardíos fue "la pieza no estaba en el anaquel"?* 62 de 138, alrededor de 45%.
3. *¿Por qué debe caber en una página?* Para obligar al autor a quedarse con lo que importa, y para que cualquiera lo lea rápido.

## Preguntas frecuentes

### ¿Un A3 tiene que ir en papel A3?

No. El nombre viene del tamaño del papel, pero lo que importa es la disciplina: toda la historia, lo bastante corta para caber en una página grande.

### ¿Cuál es la diferencia entre un A3 y un reporte 8D?

Los dos cuentan una historia de solución de problemas. Un [8D](learn:8d-problem-solving) está hecho para quejas de clientes, con los pasos de contención y de equipo que espera un cliente. Un A3 es un formato de uso general, muy usado dentro de la planta.

### ¿Quién debe escribir el A3?

La persona dueña del problema, con el equipo que trabaja en él. Un jefe o un coach lo revisa y hace preguntas, en lugar de escribirlo por ellos.
