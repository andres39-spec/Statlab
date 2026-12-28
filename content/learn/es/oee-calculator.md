---
title: Cálculo del OEE: disponibilidad × rendimiento × calidad
description: Cómo calcular la eficiencia general de los equipos con datos de un turno, desglosar las pérdidas en minutos e interpretar el OEE sin fiarte de las referencias.
slug: calculadora-de-oee
category: quality-tools
tools: stat.quality.oee
related: pareto-chart, run-chart, dmaic-explained, how-spc-improves-manufacturing, pdca-cycle
updated: 2026-12-02
---

El **OEE (eficiencia general de los equipos, por sus siglas en inglés)** mide cuánto del tiempo de producción planeado de una máquina o línea se convierte en piezas buenas a la velocidad ideal. Es el producto de tres razones: **disponibilidad** (¿estaba funcionando?), **rendimiento** (¿funcionaba a toda velocidad?) y **calidad** (¿las piezas salieron buenas?). Un OEE de 75% significa que se perdió una cuarta parte del tiempo planeado, y el desglose de esa pérdida te dice dónde trabajar.

## En palabras sencillas

El OEE mide cuánto del tiempo planeado de una máquina se convierte en piezas buenas hechas a velocidad completa. Multiplica tres proporciones: cuánto del tiempo estuvo funcionando la máquina, qué tan cerca de la velocidad completa trabajó y cuántas de sus piezas salieron buenas. Un OEE de 75% significa que se perdió una cuarta parte del tiempo planeado, y repartir esa pérdida por causa te dice dónde trabajar primero.

## Cuándo usarla

- Quieres un solo número para seguir la productividad de una máquina o línea cuello de botella a lo largo del tiempo.
- Necesitas decidir si atacas primero las averías, los cambios de modelo, las pérdidas de velocidad o el desperdicio.
- Estás por comprar capacidad y quieres saber cuánto más podría dar el equipo actual.
- Llevas un programa de TPM o de manufactura esbelta y necesitas una medida común para todas las líneas.

## Cómo funciona

Parte del tiempo en que el equipo estaba programado para trabajar y resta las pérdidas en tres pasos:

```formula
Tiempo de producción planeado = tiempo del turno − paros planeados (descansos, juntas, sin pedidos)
Disponibilidad = tiempo de operación / tiempo de producción planeado
Rendimiento = (tiempo de ciclo ideal × cantidad total) / tiempo de operación
Calidad = cantidad buena / cantidad total
OEE = disponibilidad × rendimiento × calidad = (tiempo de ciclo ideal × cantidad buena) / tiempo de producción planeado
```

- El **tiempo de operación** es el tiempo de producción planeado menos los paros no planeados: averías, cambios de modelo, espera de material.
- El **tiempo de ciclo ideal** es el ciclo más rápido para el que el equipo está diseñado o comprobado con esta pieza. Usar un tiempo "estándar" que ya incluye holgura esconde las pérdidas de velocidad.
- La **cantidad total** incluye todas las piezas hechas, buenas o malas. La **cantidad buena** son las piezas que pasan a la primera, sin retrabajo.

La última línea muestra por qué el OEE es fácil de verificar: es el tiempo que tomaría hacer las piezas buenas a velocidad ideal, dividido entre el tiempo que tenías.

Convertir cada pérdida a minutos da el **desglose de pérdidas**, que muchas veces es más útil que los tres porcentajes. Las pérdidas suelen agruparse en seis tipos: averías y cambios de modelo (disponibilidad), microparos y velocidad reducida (rendimiento), y rechazos de arranque y de producción (calidad).

## Cómo hacerlo en StatLab

Pon una fila por turno, día o línea en la hoja: el tiempo de producción planificado, el tiempo de paro (o sus averías y preparaciones en dos columnas), las paradas menores si las registras, el tiempo de ciclo ideal (una columna, o un número para todas las filas), la cantidad total, la cantidad buena y, si los registras, los rechazos de arranque. Elige **Estadísticas › Herramientas de calidad › Calculadora de OEE**, escoge las columnas y di si los tiempos están en minutos, horas o segundos y el tiempo de ciclo en segundos, minutos u horas. Para un solo periodo, elige **Números de un periodo** y escríbelos. StatLab da la disponibilidad, el rendimiento, la calidad y la OEE de todas las filas juntas, calculadas de los tiempos y cantidades sumados para que un turno largo pese más que uno corto, y de cada fila; las pérdidas en unidades de tiempo y como parte del tiempo planificado, las seis grandes pérdidas cuando das sus partes; y una gráfica de barras desde el tiempo planificado hasta el tiempo plenamente productivo. Una fila más rápida que su tiempo de ciclo ideal se marca, ya que un rendimiento mayor que 100% indica que el tiempo de ciclo dado es demasiado lento. En el turno de abajo da disponibilidad de 89.6%, rendimiento de 86.8%, calidad de 96.0% y OEE de 74.7%, con 35 minutos de velocidad reducida, la mayor de las pérdidas.

## Ejemplo

Una máquina empacadora trabaja un turno de 8 horas (480 minutos) con 30 minutos de descansos planeados. Su tiempo de ciclo ideal para esta caja es de 0.5 minutos (120 cajas por hora). La bitácora del turno muestra:

| Concepto | Valor |
| --- | --- |
| Tiempo de producción planeado | 480 − 30 = 450 min |
| Avería (atasco de película) | 25 min |
| Cambio a un nuevo tamaño de caja | 22 min |
| Tiempo de operación | 450 − 47 = 403 min |
| Cajas totales | 700 |
| Cajas rechazadas | 28 |
| Cajas buenas | 672 |

Las tres razones:

- Disponibilidad = 403 / 450 = 89.6%
- Rendimiento = 0.5 × 700 / 403 = 350 / 403 = 86.8%
- Calidad = 672 / 700 = 96.0%
- OEE = 0.896 × 0.868 × 0.960 = 74.7%, lo mismo que 0.5 × 672 / 450 = 336 / 450

El desglose de pérdidas, en minutos de los 450 planeados:

| Categoría | Minutos | Parte del tiempo planeado |
| --- | --- | --- |
| Tiempo plenamente productivo (cajas buenas a velocidad ideal) | 336 | 74.7% |
| Pérdidas de velocidad (403 − 350) | 53 | 11.8% |
| Pérdidas de disponibilidad (avería + cambio) | 47 | 10.4% |
| Pérdidas de calidad (28 rechazos × 0.5 min) | 14 | 3.1% |

El contador de la máquina registró 18 minutos de paros cortos de menos de 2 minutos cada uno, así que la pérdida de velocidad se divide en 18 minutos de microparos y 35 minutos de operación por debajo de la velocidad ideal.

```chart
{"type": "pareto", "title": "Diagrama de Pareto de los minutos perdidos en un turno", "categories": ["Velocidad reducida", "Avería", "Cambio de modelo", "Microparos", "Rechazos"], "counts": [35, 25, 22, 18, 14], "yLabel": "Minutos perdidos"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La máquina llegó a 74.7%: de 450 minutos planeados, 336 se convirtieron en cajas buenas a velocidad completa y 114 se perdieron. El atasco y el cambio de formato, las pérdidas que todos notan, costaron 47 minutos, y los rechazos 14. Pero la mayor pérdida individual es más callada: trabajar debajo de la velocidad completa costó 35 minutos, y otros 18 se fueron en paros cortos que ningún reporte de tiempo muerto muestra. Averigua por qué la máquina va lenta; un ajuste de velocidad bajado después de atascos pasados es una razón común. Recuperar solo eso añadiría casi 8 puntos de OEE. Sigue el OEE turno por turno para ver si las mejoras se sostienen.

### Los detalles

- **74.7% significa 114 minutos perdidos.** De 450 minutos planeados, 336 produjeron cajas buenas a velocidad ideal. Los otros 114 minutos son la oportunidad.
- **La pérdida más grande está escondida.** La bitácora del operador menciona el atasco y el cambio de modelo, pero la pérdida individual más grande es trabajar lento: 35 minutos. Recuperarla sumaría 35 / 450 = 7.8 puntos de OEE. Averigua por qué la máquina trabaja por debajo de su velocidad ideal: una velocidad que se bajó después de atascos pasados es una razón común.
- **Las pérdidas pequeñas suman.** Dieciocho minutos de microparos no aparecen en ningún reporte de tiempo muerto y aun así cuestan más que los rechazos.
- **Síguelo en el tiempo.** Un turno es una muestra. Grafica el OEE diario y cada componente en una [gráfica de corridas](learn:run-chart) para ver si los cambios se sostienen.
- **Las referencias dan contexto, no metas.** Una cifra de 85% se cita con frecuencia como "clase mundial" en manufactura discreta, a menudo formada por cerca de 90% de disponibilidad, 95% de rendimiento y 99.9% de calidad. Es una regla práctica de la literatura de TPM, no un estándar medido. Las comparaciones solo tienen sentido entre líneas que definen igual el tiempo de ciclo ideal y los paros planeados.

## Errores comunes

- **Usar un tiempo de ciclo "estándar" lento.** Si el tiempo de ciclo ideal ya incluye un colchón, el rendimiento se ve cercano al 100% y las pérdidas de velocidad desaparecen del desglose.
- **Contar el retrabajo como bueno.** Una caja reparada tomó tiempo y material extra. Cuenta solo las piezas buenas a la primera.
- **Llamar planeados a los paros no planeados.** Pasar los cambios de modelo o el tiempo de espera a "paros planeados" sube el OEE sin cambiar nada en el piso.
- **Comparar el OEE entre máquinas distintas.** Una llenadora cuello de botella y una estación manual tienen estructuras de pérdidas diferentes. Compara una máquina con su propia historia.
- **Perseguir el número en lugar de las pérdidas.** El OEE es un resumen. La acción está en el desglose de pérdidas y en su [diagrama de Pareto](learn:pareto-chart).

## Preguntas frecuentes

### ¿Cuál es un buen OEE?

Depende de la industria, de la mezcla de productos y de qué tan estrictamente se definen las pérdidas. El 85% se cita seguido como clase mundial, pero muchas plantas bien administradas con cambios de modelo frecuentes operan por debajo. Una mejora constante contra tu propia línea base dice más que cualquier referencia.

### ¿Qué diferencia hay entre OEE y TEEP?

El OEE divide entre el tiempo de producción planeado. El TEEP (desempeño total efectivo del equipo) divide entre todo el tiempo calendario, así que también cuenta el tiempo en que el equipo no estaba programado. El TEEP muestra cuánta capacidad existe en total; el OEE muestra qué tan bien se usa el tiempo programado.

### ¿El OEE puede pasar de 100%?

No, si el tiempo de ciclo ideal es de verdad el más rápido posible. Un rendimiento mayor a 100% significa que el tiempo de ciclo ideal se fijó demasiado lento y hay que corregirlo.

### ¿El mantenimiento planeado cuenta contra la disponibilidad?

Las prácticas varían. Muchas plantas tratan el mantenimiento preventivo programado como un paro planeado, así que no reduce el OEE, y cuentan todo lo demás como pérdida. Elige una regla, escríbela y aplícala igual en todas las líneas.
