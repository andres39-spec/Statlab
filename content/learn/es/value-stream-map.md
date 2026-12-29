---
title: Mapa de flujo de valor: takt time, tiempo de entrega y valor agregado
description: Cómo dibujar un mapa de flujo de valor, calcular el takt time, el tiempo de entrega y el tiempo de valor agregado, y hallar el cuello de botella. Ejemplo resuelto.
slug: mapa-de-flujo-de-valor
category: improvement
tools: project.maps.vsm
related: process-map, kaizen-event, oee-calculator, sipoc-diagram, dmaic-explained
updated: 2026-12-23
---

**Un mapa de flujo de valor (VSM, por sus siglas en inglés) es un dibujo de una página de cómo fluye una familia de productos por una planta, de la materia prima al cliente: cada proceso con su tiempo de ciclo, el inventario que espera entre procesos y la información que le dice a cada proceso qué hacer.** Debajo del mapa corre una línea de tiempo que suma el **tiempo de entrega** (lo que tarda una pieza en atravesar la planta, casi todo esperando en inventario) y el **tiempo de valor agregado** (el tiempo en que de verdad se trabaja en ella). Comparar cada tiempo de ciclo con el **takt time**, el ritmo que marca la demanda del cliente, muestra qué proceso no alcanza. Los equipos dibujan el estado actual y luego un estado futuro, en un [evento kaizen](learn:kaizen-event) o en la fase Medir de [DMAIC](learn:dmaic-explained).

## En palabras sencillas

Un mapa de flujo de valor sigue un producto por toda la planta y hace dos preguntas: cuánto tarda una pieza en ir del acero en bruto al camión, y cuánto de ese tiempo alguien está trabajando en ella. La respuesta casi siempre es días contra minutos, porque las piezas pasan la mayor parte de su vida esperando en pilas entre máquinas. El mapa también calcula el ritmo que marca el cliente, cuántos segundos tiene la planta para cada pieza, y muestra qué paso es más lento que ese ritmo. Es como seguir una carta por el correo: la clasifican y la transportan unos minutos, y pasa días dentro de una bolsa.

## Cuándo usarlo

- Para entender el flujo de una familia de productos antes de mejorarlo.
- Cuando el problema es el tiempo de entrega, el inventario o las entregas tarde.
- Al inicio de un evento kaizen, para elegir dónde trabajar.
- Para diseñar un estado futuro y planear los proyectos que llevan a él.

## Cómo funciona

1. **Elige una familia de productos:** productos que pasan casi por los mismos pasos.
2. **Encuentra la demanda del cliente** y el tiempo de trabajo disponible, y calcula el takt time.
3. **Recorre el flujo hacia atrás,** de embarques a recibo, y anota en cada proceso el tiempo de ciclo, el número de operadores, el tiempo de cambio y el tiempo en operación.
4. **Cuenta el inventario** entre procesos y conviértelo en días de demanda.
5. **Dibuja el flujo de información:** cómo llegan los pedidos a la planta y cómo sabe cada proceso qué hacer.
6. **Dibuja la línea de tiempo:** los días de inventario arriba, los tiempos de ciclo abajo, y suma ambos.

```formula
takt time = tiempo de trabajo disponible por día ÷ demanda del cliente por día
días de inventario = piezas en inventario ÷ demanda del cliente por día
tiempo de entrega = suma de los días de inventario (más el tiempo de los procesos)
tiempo de valor agregado = suma de los tiempos de ciclo
```

## Cómo llenarlo en StatLab

Elige **Proyecto › Mapas › Mapa de flujo de valor…**. Escribe la familia de productos, el cliente, la demanda en unidades al día y el tiempo de trabajo disponible en segundos al día; StatLab calcula el **takt time**. Elige si el inventario se cuenta en unidades o en días de demanda, y escribe el producto terminado en espera de envío. Luego agrega un renglón por proceso, en orden, con el inventario que espera antes de él, su tiempo de ciclo en segundos, cambio de modelo, tiempo en operación y operadores. StatLab convierte cada inventario en días de demanda y da cada tiempo de ciclo como porcentaje del takt. Debajo de la tabla suma los **días de inventario**, antes de cada proceso y en producto terminado, y el **tiempo de proceso**, la suma de los tiempos de ciclo; el **tiempo de entrega** son los días de inventario más el tiempo de proceso contado en días de trabajo del tiempo disponible, y la **eficiencia del ciclo del proceso** es la parte del tiempo de entrega que es tiempo de proceso, en tiempo de trabajo. Dibuja el mapa con la línea de tiempo abajo, con cada proceso por encima del takt marcado. Guarda el estado actual y el estado futuro como dos mapas en la misma fase para que el reporte storyboard muestre los dos.

## Ejemplo: una línea de soportes

Una planta fabrica una familia de soportes de acero soldados. El cliente se lleva **460 soportes al día**. La planta trabaja dos turnos de 8 horas con 30 minutos de descansos cada uno: 2 × 450 = 900 minutos, o 54,000 segundos, al día.

**Takt time:** 54,000 ÷ 460 = **117.4 segundos** por soporte.

| Proceso | Tiempo de ciclo (s) | Inventario antes (piezas) | Días de demanda |
| --- | --- | --- | --- |
| Acero en bruto | | | 5.0 (en rollo) |
| Corte | 40 | 1,380 | 3.0 |
| Soldadura | 105 | 920 | 2.0 |
| Pintura | 60 | 1,150 | 2.5 |
| Ensamble | 125 | 460 | 1.0 |
| Empaque | 30 | 1,840 (producto terminado) | 4.0 |

```chart
{"type": "bar", "title": "Tiempo de ciclo de cada proceso contra el takt time (117.4 s)", "categories": ["Corte", "Soldadura", "Pintura", "Ensamble", "Empaque"], "values": [40, 105, 60, 125, 30], "lines": [{"value": 117.4, "label": "Takt 117.4 s"}], "yLabel": "Tiempo de ciclo (s)"}
```

En StatLab, con el inventario contado en unidades, el acero en bruto entra como primer renglón con 2,300 piezas (5 días de demanda) y sin tiempo de ciclo, y los 1,840 soportes terminados como producto terminado.

- **Días de inventario:** 5.0 + 3.0 + 2.0 + 2.5 + 1.0 + 4.0 = 17.5 días.
- **Tiempo de valor agregado:** 40 + 105 + 60 + 125 + 30 = 360 segundos, **6 minutos**, el tiempo de proceso.
- **Tiempo de entrega:** 17.5 días más 360 ÷ 54,000 = 0.0067 días de proceso, **17.5067 días de trabajo**.
- **Proporción de valor agregado:** 360 segundos de 17.5067 × 54,000 = 945,360 segundos de trabajo es cerca de **0.0381%**, la eficiencia del ciclo del proceso de StatLab. Contada sobre tiempo natural, 6 minutos en 17.5 días de 24 horas, sería 0.024%.
- **Ensamble** tarda 125 s contra un takt time de 117.4 s: no alcanza la demanda en el tiempo disponible, así que trabaja tiempo extra o la planta embarca tarde.

## Cómo interpretar los resultados

### En palabras sencillas

Un soporte pasa unos diecisiete días y medio de trabajo en la planta, y alguien trabaja en él solo seis minutos de ese tiempo. Casi toda su vida la pasa esperando en pilas entre máquinas, y las pilas más grandes son el acero en bruto y los soportes terminados. La demanda del cliente le da a la planta poco menos de dos minutos por soporte, y ensamble necesita un poco más de dos, así que ensamble es el paso que frena toda la línea. Lo primero que hay que trabajar es el tiempo de ensamble, para que quepa en el ritmo del cliente, y el tamaño de las pilas, que sobre todo esconden problemas en lugar de resolverlos.

### Los detalles

- **Takt time** de 117.4 s; el tiempo de ciclo de ensamble, 125 s, lo rebasa por 7.6 s (6.5%), así que con un operador produce como máximo 54,000 ÷ 125 = 432 soportes al día contra una demanda de 460.
- **Tiempo de entrega** de 17.5067 días de trabajo, dominado por la materia prima (5.0 días) y el producto terminado (4.0 días); el inventario en proceso entre corte y ensamble suma otros 8.5 días.
- **Eficiencia del ciclo del proceso** de 0.0381% (sobre tiempo de trabajo), típica de un flujo por lotes y colas; el mapa del estado futuro debe buscar reducir el tiempo de entrega, no los tiempos de ciclo, que ya son pequeños.
- Un estado futuro podría rebalancear el trabajo de ensamble por debajo del takt time, como hace el ejemplo del [evento kaizen](learn:kaizen-event), cambiar las pilas entre soldadura, pintura y ensamble por un supermercado pequeño, y jalar desde embarques.

## Errores comunes

- **Mapear todos los productos.** Elige una familia; un mapa de todo no muestra nada.
- **Usar los tiempos estándar del sistema.** Toma los tiempos de los procesos en piso.
- **Olvidar el flujo de información.** Cómo sabe cada proceso qué hacer muchas veces explica las pilas.
- **Comparar el tiempo de ciclo con la demanda por día.** Compáralo con el takt time, en la misma unidad.
- **Dibujar el estado futuro sin un plan.** Cada cambio del mapa futuro necesita una acción con responsable.

## Comprueba lo aprendido

1. *La demanda es de 300 piezas al día y la planta trabaja 450 minutos al día. ¿Cuál es el takt time?* 27,000 segundos ÷ 300 = 90 segundos.
2. *Hay 1,200 piezas esperando antes de un proceso y la demanda es de 400 al día. ¿Cuántos días de demanda son?* 3 días.
3. *Un proceso tarda 95 segundos contra un takt time de 90. ¿Qué significa?* Que no alcanza la demanda en el tiempo disponible.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre el tiempo de ciclo y el takt time?

El tiempo de ciclo es lo que tarda un proceso en hacer una pieza. El takt time es cuánto tiempo tiene la planta por pieza para cumplir la demanda. Un proceso con tiempo de ciclo mayor que el takt time es un cuello de botella.

### ¿El tiempo de entrega se cuenta en días naturales o hábiles?

En cualquiera de los dos, siempre que se diga y se use igual en el estado actual y en el futuro. Los días de demanda (piezas ÷ demanda diaria) son la medida habitual del inventario.

### ¿En qué se diferencia un VSM de un mapa de proceso?

Un VSM cubre una familia de productos en toda la planta a alto nivel, con inventarios y flujo de información. Un [mapa de proceso](learn:process-map) sigue cada paso y decisión de un proceso con detalle.
