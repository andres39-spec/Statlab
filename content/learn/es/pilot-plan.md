---
title: Plan piloto: probar una solución en pequeño antes de extenderla
description: Cómo planear el piloto de una mejora: alcance, criterios de éxito fijados de antemano, datos, riesgos y la decisión de seguir o no, con un ejemplo que compara tasas de defectos antes y durante.
slug: plan-piloto
category: improvement
tools: project.improve.pilot-plan
related: two-proportions-test, pdca-cycle, dmaic-explained, solution-desirability-matrix, project-handoff, containment-actions
updated: 2026-12-23
---

**Un plan piloto establece cómo se va a probar en pequeño una solución elegida antes de extenderla: dónde y por cuánto tiempo, qué se va a medir, qué resultado cuenta como éxito, qué puede salir mal y quién decide.** Un piloto prueba la solución en condiciones reales con un riesgo limitado, confirma que da la ganancia esperada y revela los problemas que ninguna sala de juntas encuentra. Es el Hacer y el Verificar de un [ciclo PDCA](learn:pdca-cycle) dentro de la fase Mejorar de un proyecto DMAIC, y su resultado es la evidencia que pide la revisión de fase de Mejorar.

## En palabras sencillas

Una idea nueva puede verse bien en papel y aun así fallar en el piso de producción. Un piloto la prueba primero en pequeño y sin arriesgar mucho: una línea, un turno, dos semanas. Antes de empezar, el equipo escribe cómo se verá el éxito, cómo se va a medir y qué pasará si algo sale mal. Al final, los resultados se comparan con la forma anterior, y el equipo decide extenderla, ajustarla o abandonarla. Es como un restaurante que prueba un platillo nuevo como especial durante una semana antes de ponerlo en el menú.

## Cuándo usarlo

- **Antes de extender cualquier cambio** que sea caro, difícil de deshacer o que afecte a muchas personas o clientes.
- **Cuando hay que comprobar la ganancia** en una revisión de fase.
- **Cuando la solución tiene incógnitas**: cómo la usarán los operadores, si se sostiene en todos los turnos, efectos secundarios.
- **No hace falta** para un cambio trivial y fácil de revertir; basta con un PDCA rápido.

## Cómo funciona

1. **Alcance**: dónde (una línea, una celda, un cliente), por cuánto tiempo, cuántas unidades y qué se mantiene igual.
2. **Línea base**: la medida antes del cambio, tomada igual que se tomará durante el piloto.
3. **Criterios de éxito, escritos de antemano**: la medida, la meta y el tamaño de muestra necesario para distinguir una ganancia real del azar. Decide desde ahora qué resultado significa seguir, ajustar o detener.
4. **Recolección de datos**: quién mide qué, cada cuánto y en qué formato.
5. **Riesgos y salvaguardas**: qué puede salir mal (calidad, seguridad, entregas) y las revisiones extra durante el piloto, como la contención de la producción del piloto.
6. **Capacitación y comunicación**: quién necesita saberlo y a quién se capacita antes del inicio.
7. **Revisión y decisión**: compara los resultados del piloto con la línea base y los criterios, con una prueba adecuada, y registra la decisión y las lecciones.

Para una tasa de defectos, una [prueba de 2 proporciones](learn:two-proportions-test) compara el piloto con la línea base; para un valor medido, una prueba t de 2 muestras o una gráfica de control con el cambio marcado.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Mejorar y entregar › Plan piloto**. La herramienta guarda el alcance del piloto, qué cambia y sus fechas (StatLab cuenta los días); la métrica con su unidad, los criterios de éxito, la línea base, la meta y, cuando el piloto ya corrió, su resultado; una tabla de riesgos con cómo se limita cada uno y su responsable; y la decisión (adelante, ajustar y repetir el piloto, o parar), quién la tomó, cuándo y por qué. Cuando el proyecto tiene un [acta](learn:project-charter), un plan piloto nuevo empieza con su métrica, unidad, línea base y meta. Con el resultado StatLab calcula el **cambio** respecto a la línea base, el cambio como **porcentaje de la línea base** y el **camino a la meta**, la parte de la distancia entre la línea base y la meta que cerró el piloto (100% cuando llegó a la meta). Son cuentas simples, no una prueba: haz la comparación misma en el menú Estadísticas (por ejemplo **Estadísticas › Estadística básica › 2 proporciones**) y agrega el resultado a la misma fase Mejorar, para que la revisión de fase muestre juntos el plan y su evidencia.

## Ejemplo: una nueva secuencia de apriete

Las fugas en una línea de ensamble de bombas están en **2.4%**: 300 fugas en 12,500 bombas durante el último mes. El equipo rastreó la mayoría de las fugas a un apriete disparejo de la tapa y propone una nueva secuencia de apriete de tornillos con un torque en dos etapas. El plan piloto:

| Concepto | Plan |
| --- | --- |
| Alcance | Solo la línea 2, ambos turnos, dos semanas, unas 3,000 bombas |
| Línea base | 2.4% de fugas (300 de 12,500), de los registros de la prueba de fugas |
| Criterio de éxito | Tasa de fugas de a lo más 1.0% en al menos 3,000 bombas, sin aumento de otros defectos |
| Datos | Resultado de la prueba de fugas de cada bomba, por turno, del registro del banco de pruebas |
| Riesgos y salvaguardas | Tapas agrietadas por exceso de torque: auditoría de torque dos veces por turno. Ciclo más lento: cronometrar 20 ciclos por turno. |
| Capacitación | Todos los operadores de la línea 2 capacitados en la nueva secuencia antes del primer turno |
| Decisión | El gerente de producción y el líder del proyecto, el día siguiente al fin del piloto |

**Resultados.** En las dos semanas la línea 2 arma 3,200 bombas, de las cuales **19 fugan (0.59%)**. Las auditorías de torque no encuentran tapas agrietadas, y el tiempo de ciclo sube 2 segundos, dentro del takt de la línea.

```formula
línea base = 300 / 12,500 = 2.40%
piloto = 19 / 3,200 = 0.59%
diferencia = 1.81 puntos porcentuales, IC del 95% de 1.43 a 2.18
```

En el plan piloto, con una línea base de 2.4, una meta de 1.0 y un resultado de 0.59, StatLab muestra un cambio de −1.81 puntos, −75.4% de la línea base, y un camino a la meta de 129%: el piloto la rebasó. El intervalo viene de **Estadísticas › Estadística básica › 2 proporciones**, agregado a la fase.

```chart
{"type": "bar", "title": "Tasa de fugas antes y durante el piloto", "categories": ["Línea base (12,500 bombas)", "Piloto (3,200 bombas)"], "values": [2.4, 0.59], "yLabel": "Fugas (%)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Antes del cambio fugaba más o menos 1 bomba de cada 40; durante el piloto, más o menos 1 de cada 170. Es una baja de tres cuartas partes, mejor que la meta de 1 de cada 100, y con más de 3,000 bombas en el piloto la baja es demasiado grande para ser suerte. Nada más empeoró: no hubo tapas agrietadas, y los 2 segundos extra por bomba todavía caben en el ritmo de la línea. El piloto pasa, y la nueva secuencia puede ir a las otras líneas, cada una con su propia revisión durante las primeras dos semanas.

### Los detalles

- **Prueba.** Una prueba de 2 proporciones de 300 de 12,500 contra 19 de 3,200 da una diferencia de 1.81 puntos porcentuales, con un intervalo de confianza del 95% de 1.43 a 2.18 (aproximación normal), y la prueba exacta de Fisher da p < 0.001.
- **Criterio.** La tasa de 0.59% queda por debajo de la meta de 1.0%; si la tasa verdadera está por debajo de 1.0% también se podría revisar con una prueba de 1 proporción de una cola contra 1%.
- **Comparación con la historia.** La línea base es el mes anterior en todas las líneas; una comparación más justa es la propia línea base de la línea 2, o una línea paralela sin el cambio en las mismas semanas, lo que descarta un cambio en las piezas o en la temporada.
- **Siguiente.** El plan de despliegue, las instrucciones de trabajo actualizadas y el [plan de control](learn:control-plan) pasan a la fase Controlar, con la [entrega](learn:project-handoff) al dueño del proceso.

## Errores comunes

- **Criterios de éxito escritos después de los resultados.** Así cualquier resultado puede llamarse éxito.
- **Un piloto demasiado chico para concluir algo.** 200 unidades no pueden mostrar una baja de 2.4% a 1%; cuenta las unidades necesarias antes de empezar.
- **Cuidados especiales durante el piloto.** Si los ingenieros vigilan cada unidad, el piloto muestra lo que logra la atención, no lo que logra el método.
- **Cambiar varias cosas a la vez.** Entonces nadie sabe qué cambio ayudó.
- **Sin decisión al final.** Los pilotos que se vuelven permanentes sin revisión nunca se estandarizan bien.

## Pon a prueba lo que aprendiste

1. ¿Por qué escribir los criterios de éxito antes de que empiece el piloto? *Para que el resultado no se pueda reinterpretar a la medida de las esperanzas del equipo.*
2. Un piloto de 200 unidades tiene 2 defectos (1%) contra una línea base de 2.4%. ¿Es una prueba? *No: con 200 unidades, 2 defectos está muy dentro de lo que el azar podría dar aun con la tasa anterior.*
3. ¿Qué prueba compara dos tasas de defectos? *Una prueba de 2 proporciones.*

## Preguntas frecuentes

### ¿Cuánto debe durar un piloto?

Lo suficiente para incluir las fuentes normales de variación (turnos, operadores, lotes de material) y juntar la muestra que pide el criterio de éxito. En el piso de producción es común de una a cuatro semanas.

### ¿Qué pasa si el piloto funciona solo en parte?

Ajusta la solución y corre otro piloto corto, como en un [ciclo PDCA](learn:pdca-cycle). Registra lo aprendido en cualquier caso.

### ¿Necesito un grupo de control?

Ayuda: una línea parecida sin el cambio, en el mismo periodo, protege contra cambios que habrían ocurrido de todos modos. Cuando no es posible, compara con una línea base reciente medida de la misma forma.

### ¿Qué va en la revisión de fase?

El plan piloto, los resultados con la comparación contra la línea base, la decisión y el plan de despliegue.
