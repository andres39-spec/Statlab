---
title: Mapa de proceso con carriles: cómo mapear un proceso paso a paso
description: Cómo dibujar un mapa de proceso con carriles y decisiones, medir tiempos de trabajo y de espera, y encontrar el desperdicio, con un ejemplo de devoluciones de clientes.
slug: mapa-de-proceso
category: improvement
tools: project.maps.process-map
related: sipoc-diagram, value-stream-map, data-collection-plan, dmaic-explained, kaizen-event, a3-report
updated: 2026-12-23
---

**Un mapa de proceso es un dibujo paso a paso de cómo fluye el trabajo en realidad: cada paso como una caja, cada decisión como un rombo, flechas para el orden y carriles (franjas horizontales) para las personas o departamentos que hacen cada paso.** Mientras el [SIPOC](learn:sipoc-diagram) muestra un proceso en cinco a siete pasos grandes, el mapa de proceso muestra cada paso, entrega entre áreas, espera y ciclo de la parte del proceso en la que trabaja el proyecto. Es una herramienta de la fase Medir de [DMAIC](learn:dmaic-explained) y el mapa del estado actual de un [A3](learn:a3-report) o de un [evento kaizen](learn:kaizen-event).

## En palabras sencillas

Pregúntale a cinco personas cómo funciona un proceso y tendrás cinco historias. Un mapa de proceso dibuja la real: cada paso en orden, quién lo hace, dónde una decisión manda el trabajo por un lado o por otro, y dónde el trabajo espera a alguien. Ponerle tiempos a los pasos casi siempre muestra algo sorprendente: el trabajo en sí toma poco tiempo, y la mayor parte se va en esperas entre una persona y otra. Es como rastrear un paquete: los camiones lo mueven unas horas y se queda días en los centros de distribución.

## Cuándo usarlo

- En Medir, para entender el proceso antes de medirlo.
- Cuando un proceso involucra varios departamentos y nadie lo ve completo.
- Cuando el problema es el tiempo de entrega y hay que encontrar adónde se va el tiempo.
- Antes de escribir un procedimiento nuevo o trabajo estandarizado.
- Como punto de partida de un AMEF de proceso: cada paso se vuelve un renglón.

## Cómo funciona

1. **Fija el inicio y el fin,** a partir del SIPOC: "el cliente pide una devolución" hasta "se emite la nota de crédito".
2. **Elige los carriles:** uno por rol o departamento que toca el trabajo.
3. **Recorre el proceso.** Sigue una pieza o un documento real y habla con quienes hacen cada paso. Mapea lo que pasa, no lo que dice el procedimiento.
4. **Dibuja cada paso** en su carril, cada decisión como una pregunta con sus ramas (sí o no) y las flechas entre ellos.
5. **Agrega los datos:** el tiempo de trabajo de cada paso, la espera antes de él y qué tan seguido se toma cada rama de una decisión.
6. **Clasifica cada paso** como de valor agregado (el cliente pagaría por él), necesario sin valor agregado (lo exige la ley o el negocio) o desperdicio.
7. **Busca los problemas:** idas y vueltas entre áreas, ciclos de retrabajo, esperas largas, pasos que nadie sabe explicar.

## Cómo llenarlo en StatLab

Elige **Proyecto › Mapas › Mapa de proceso…**. Escribe el proceso, dónde empieza y dónde termina, y la unidad de tiempo de todos los pasos. Nombra los carriles y agrega los pasos en orden, cada uno con su número, su carril, su tipo (inicio o fin, tarea, decisión, espera, inspección o transporte), una descripción, los pasos que siguen cuando no es simplemente el siguiente (como 3, 5 después de una decisión), una marca cuando agrega valor, y su tiempo. Una espera es un paso propio, de tipo espera, con su tiempo. StatLab dibuja el mapa con sus carriles, cada tipo con su propia forma, y debajo de la tabla cuenta los pasos y suma el **tiempo total**, el **tiempo que agrega valor** y la **porción que agrega valor**, para que el equipo tenga a la vista qué poco del tiempo agrega valor. En DMAIC el mapa pertenece a Medir; en un evento kaizen, al estado actual.

## Ejemplo: atender la devolución de un cliente

Una planta que fabrica válvulas de control tarda en promedio 6 días en emitir el crédito por una pieza devuelta, y los clientes se quejan. El equipo mapea una devolución de principio a fin, con cuatro carriles: servicio a clientes, almacén, calidad y finanzas.

| Carril | Paso | Trabajo (min) | Espera después (h) | ¿Agrega valor? |
| --- | --- | --- | --- | --- |
| Servicio a clientes | Capturar la reclamación | 12 | 4 | No |
| Servicio a clientes | Emitir un número de devolución | 5 | 72 | Sí |
| Almacén | Recibir la pieza | 8 | 20 | No |
| Calidad | Inspeccionar la pieza; ¿se confirma el defecto? | 25 | 30 | Sí |
| Calidad | Escribir el reporte | 20 | 16 | No |
| Finanzas | Aprobar el crédito | 6 | 8 | No |
| Finanzas | Emitir la nota de crédito | 4 | 0 | Sí |
| **Total** | | **80** | **150** | |

El trabajo suma 80 minutos; las esperas, 150 horas. La devolución completa toma 150 horas y 80 minutos, unas 151.3 horas o 6.3 días, y alguien está trabajando en ella **menos de 1% de ese tiempo** (80 minutos de 9,080). La espera más larga, 72 horas, es el cliente enviando la pieza de regreso, que la planta no puede acortar mucho. Pero las 30 horas entre la inspección y el reporte, y las 20 horas que una pieza recibida espera a calidad, son colas internas. El mapa también muestra una vuelta que el procedimiento no mencionaba: cuando el defecto no se confirma, la pieza regresa a servicio a clientes, que llama al cliente, y el ciclo vuelve a empezar.

En StatLab, con minutos como unidad de tiempo, los siete pasos y las seis esperas (como pasos de espera de 240, 4,320, 1,200, 1,800, 960 y 480 minutos) suman 13 pasos y un tiempo total de 9,080 minutos. Los tres pasos que agregan valor toman 34 minutos, una porción que agrega valor de 0.374%: hasta los 80 minutos de trabajo son en su mayoría pasos que el cliente no pagaría.

El equipo se enfoca en las dos colas internas y en esa vuelta, y planea medir como línea base las marcas de tiempo que ya existen en el sistema de reclamaciones (ve el [plan de recolección de datos](learn:data-collection-plan)).

## Errores comunes

- **Mapear el procedimiento en lugar del proceso.** Recórrelo; el proceso real tiene vueltas de más.
- **Mapear solo.** Quienes hacen el trabajo conocen los pasos que nadie escribió.
- **Demasiado o muy poco detalle.** Mapea la parte del proceso en la que trabaja el proyecto, al nivel en que se ven sus problemas.
- **Sin tiempos.** Un mapa sin tiempos de trabajo y de espera muestra el flujo, no adónde se va el tiempo.
- **Arreglar mientras se mapea.** Dibuja primero el estado actual, aunque el arreglo parezca obvio.

## Comprueba lo aprendido

1. *En el ejemplo, ¿cuántos minutos de trabajo y cuántas horas de espera hay?* 80 minutos de trabajo y 150 horas de espera.
2. *¿Qué muestra un carril?* Quién hace cada paso: una franja por rol o departamento.
3. *¿Por qué recorrer el proceso en lugar de leer el procedimiento?* Porque el proceso real suele tener pasos, vueltas y entregas que el procedimiento no menciona.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre un mapa de proceso y un mapa de flujo de valor?

Un mapa de proceso sigue una pieza o un documento por cada paso y decisión, muchas veces en una oficina o en un área. Un [mapa de flujo de valor](learn:value-stream-map) muestra el flujo de una familia de productos a lo largo de toda la planta, con inventarios, flujos de información y takt time, a un nivel más alto.

### ¿Cuántos pasos debe tener un mapa de proceso?

Los que necesite la parte del proceso dentro del alcance, muchas veces de quince a cuarenta. Si crece más, mapea una parte más acotada o dibuja un mapa resumen y mapas detallados de sus partes difíciles.

### ¿Qué símbolos debo usar?

Cajas para los pasos, rombos para las decisiones, flechas para el flujo y carriles para los roles. Con eso alcanza para casi cualquier proyecto de mejora.
