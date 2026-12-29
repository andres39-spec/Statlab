---
title: Balanceo de línea: takt time, estaciones y eficiencia
description: Cómo balancear una línea de ensamble al takt time: el mínimo de estaciones, la asignación de tareas, la eficiencia y el retraso del balanceo, con un ejemplo que pasa de cinco estaciones a cuatro.
slug: balanceo-de-linea
category: improvement
tools: project.lean.line-balancing
related: standard-work, standard-work-combination-chart, oee-calculator, smed-quick-changeover, kanban-sizing
updated: 2026-12-23
---

**El balanceo de línea reparte el trabajo de una línea entre sus estaciones de modo que el trabajo de cada estación quepa en el takt time y todas carguen más o menos lo mismo.** El takt time es el tiempo de trabajo disponible dividido entre la demanda del cliente: el ritmo al que debe terminarse una unidad. Una línea balanceada no tiene ninguna estación mucho más lenta que las demás (el cuello de botella fija la producción de la línea) y tiene poco tiempo ocioso en las estaciones más rápidas. El balanceo se hace cada vez que cambian la demanda, la mezcla de productos o el contenido de trabajo.

## En palabras sencillas

En una línea de ensamble cada persona o máquina hace una parte del trabajo, y la línea solo puede ir tan rápido como su estación más lenta. Si una estación tiene demasiado trabajo, todos los de adelante esperan; si otra tiene muy poco, su operador se queda sin hacer nada. Balancear es repartir las tareas para que cada estación tenga más o menos la misma cantidad de trabajo, y para que la más lenta todavía alcance a cubrir lo que piden los clientes. Es como repartir las tareas de la casa entre quienes viven ahí, para que nadie retrase a los demás y nadie se quede sentado.

## Cuándo usarlo

- **Al montar una línea nueva** o un producto nuevo en una línea existente.
- **Cuando cambia la demanda**: un takt time nuevo puede pedir más estaciones o permitir menos.
- **Cuando cambia el contenido de trabajo** después de una mejora que quita o agrega tareas.
- **Cuando en una estación se acumula trabajo** o los operadores esperan en otras.

## Cómo funciona

1. **Takt time**: el tiempo disponible por día dividido entre las unidades que se piden por día. El tiempo disponible excluye descansos y juntas planeadas.
2. **Haz la lista de tareas** con sus tiempos estándar, medidos cronometrando el trabajo varias veces, y el orden en que deben hacerse (qué tarea debe ir antes de cuál).
3. **Contenido total de trabajo**: la suma de los tiempos de las tareas.
4. **Número mínimo teórico de estaciones**: el contenido de trabajo dividido entre el takt time, redondeado hacia arriba.
5. **Asigna las tareas a las estaciones** en un orden que la secuencia permita, llenando cada estación lo más cerca posible del takt time sin pasarse. Deja un margen (a menudo de 5 a 10% bajo el takt) para la variación normal.
6. **Mide el balanceo**:

```formula
takt time = tiempo disponible / demanda
estaciones mínimas = ⌈ contenido de trabajo / takt time ⌉
tiempo de ciclo = el tiempo de estación más largo (el cuello de botella)
eficiencia del balanceo = contenido de trabajo / (estaciones × tiempo de ciclo)
retraso del balanceo = 1 − eficiencia del balanceo
```

Una línea cuyo tiempo de ciclo está arriba del takt time no puede cumplir la demanda; una que queda muy por debajo tiene más estaciones o personas de las que necesita.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Lean › Balanceo de línea**. Captura la unidad de tiempo, el tiempo disponible por turno y la demanda por turno; StatLab calcula el **takt time**. Luego agrega una fila por elemento de trabajo con su estación y su tiempo, y anota las estaciones con sus operadores. StatLab suma el tiempo de cada estación a partir de sus elementos y da su parte del takt time, y calcula el **contenido de trabajo**, las **estaciones mínimas para el takt time**, las **estaciones usadas**, el **tiempo del cuello de botella** (el tiempo de ciclo de la línea) con su parte del takt time, y la **eficiencia del balanceo**; el retraso del balanceo es 100% menos la eficiencia. Dibuja una barra con el tiempo de cada estación contra una línea en el takt time (una gráfica yamazumi), para que las estaciones sobrecargadas destaquen. Para comparar el balanceo actual con uno propuesto, agrega un segundo balanceo de línea a la misma fase.

## Ejemplo: ensamble de una carcasa de bomba

Una línea de carcasas de bomba trabaja dos turnos de 7.5 horas de tiempo disponible y debe entregar 900 carcasas al día:

```formula
tiempo disponible = 2 × 7.5 × 3600 = 54,000 s
takt time = 54,000 / 900 = 60 s
```

En StatLab, por turno, son 27,000 s y 450 carcasas: los mismos 60 s. Las diez tareas, en el orden en que deben hacerse, con sus tiempos en segundos:

| Tarea | A | B | C | D | E | F | G | H | I | J |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tiempo (s) | 20 | 25 | 12 | 24 | 30 | 22 | 28 | 15 | 20 | 14 |

El contenido de trabajo es de 210 s, así que el mínimo es ⌈210 / 60⌉ = ⌈3.5⌉ = **4 estaciones**. La línea ha crecido a cinco:

| Estación | Tareas | Carga (s) |
| --- | --- | --- |
| 1 | A, B | 45 |
| 2 | C, D | 36 |
| 3 | E | 30 |
| 4 | F, G | 50 |
| 5 | H, I, J | 49 |

```formula
tiempo de ciclo = 50 s, eficiencia = 210 / (5 × 50) = 84.0%, retraso = 16.0%
```

El equipo reagrupa las mismas tareas en cuatro estaciones, conservando su orden:

| Estación | Tareas | Carga (s) |
| --- | --- | --- |
| 1 | A, B, C | 57 |
| 2 | D, E | 54 |
| 3 | F, G | 50 |
| 4 | H, I, J | 49 |

```formula
tiempo de ciclo = 57 s, eficiencia = 210 / (4 × 57) = 92.1%, retraso = 7.9%
```

```chart
{"type": "bar", "title": "Carga de las estaciones después del rebalanceo, takt time de 60 s", "categories": ["Estación 1", "Estación 2", "Estación 3", "Estación 4"], "values": [57, 54, 50, 49], "lines": [{"value": 60, "label": "Takt 60 s"}], "yLabel": "Segundos por carcasa"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Los clientes necesitan una carcasa cada 60 segundos. Hoy cinco personas se reparten el trabajo, y la más ocupada necesita 50 segundos, así que las demás pasan buena parte de cada minuto esperando. Las mismas tareas caben entre cuatro personas, y la más ocupada necesita 57 segundos, todavía por debajo de los 60 que piden los clientes. Eso libera a una persona para otro trabajo, y las cuatro estaciones quedan mucho más parejas. La estación más ocupada solo tiene 3 segundos de holgura, así que el equipo debe vigilarla de cerca y pasar una tarea pequeña a otra estación si empieza a atrasarse.

### Los detalles

- **Takt y producción.** Con un ciclo de 57 s la línea puede hacer 54,000 / 57 = 947 carcasas al día, arriba de las 900 que se piden; con 50 s podría hacer 1,080, más de lo necesario y con una persona más.
- **Eficiencia.** La eficiencia del balanceo sube de 84.0% a 92.1%; el tiempo ocioso por ciclo baja de 5 × 50 − 210 = 40 s a 4 × 57 − 210 = 18 s.
- **Margen.** La estación 1 trabaja al 95% del takt. La variación normal de los tiempos podría hacerla fallar el takt de vez en cuando; confírmalo con ciclos cronometrados y, si hace falta, pasa la tarea C (12 s) a la estación 2 cuando se encuentre la forma de hacerla ahí.
- **Secuencia.** El reagrupamiento conservó el orden de las tareas; con un diagrama de precedencias que permita otros órdenes, pueden existir mejores balanceos.

## Errores comunes

- **Balancear con tiempos promedio sin margen.** Una estación cargada al 100% del takt lo falla la mitad de las veces.
- **Usar el tiempo de ciclo de la máquina como takt.** El takt sale de la demanda, no de lo que puede hacer el equipo.
- **Ignorar el orden de las tareas.** Un balanceo que pone una tarea antes de aquella de la que depende no se puede correr.
- **No actualizar los tiempos.** Después de una mejora, los tiempos viejos exageran el trabajo.
- **Olvidar a las personas.** Una línea rebalanceada necesita un nuevo [trabajo estandarizado](learn:standard-work) y capacitación en cada estación.

## Comprueba lo aprendido

1. El tiempo disponible es de 27,000 s y la demanda de 450 unidades. ¿Cuál es el takt time? *60 s.*
2. El contenido de trabajo es de 210 s y el takt time de 60 s. ¿Cuál es el menor número de estaciones? *Cuatro, ya que 210 / 60 = 3.5 se redondea hacia arriba a 4.*
3. Cuatro estaciones con un cuello de botella de 57 s cargan 210 s de trabajo. ¿Cuál es la eficiencia del balanceo? *210 / 228 = 92.1%.*

## Preguntas frecuentes

### ¿Cuál es la diferencia entre takt time y tiempo de ciclo?

El takt time es el ritmo que exige la demanda. El tiempo de ciclo es el ritmo que la línea logra de verdad, fijado por su estación más lenta. En una línea sana el tiempo de ciclo queda un poco por debajo del takt.

### ¿Qué es una gráfica yamazumi?

Una gráfica de barras apiladas con la carga de cada estación, a menudo apilada por tarea y separada en trabajo que agrega valor y el resto, con una línea en el takt time. Muestra el balanceo de un vistazo.

### ¿Qué pasa si una tarea dura más que el takt time?

Divídela si se puede, córrela en dos estaciones en paralelo o acórtala. Una sola tarea arriba del takt deja el tiempo de ciclo arriba del takt sin importar el balanceo.

### ¿Cada estación debe cargarse exactamente al takt?

No. Deja un margen pequeño para la variación normal, y recuerda que una línea que va exactamente al takt no tiene tiempo para recuperarse de un problema.
