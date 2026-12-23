---
title: Acciones de contención: proteger al cliente mientras buscas la causa
description: Qué son las acciones de contención, cómo encontrar y seleccionar cada pieza sospechosa, cómo comprobar que la selección funciona y cuándo terminar la contención, con un ejemplo de soportes agrietados.
slug: acciones-de-contencion
category: improvement
tools: project.improve.containment
related: 8d-problem-solving, five-whys, control-plan, fmea-explained, pilot-plan, lessons-learned
updated: 2026-12-23
---

**Las acciones de contención son los pasos inmediatos que evitan que un problema conocido llegue al cliente, o lo dañe, mientras se sigue buscando la causa raíz.** Detienen el embarque de producto sospechoso, encuentran todos los lugares donde podría estar (en la planta, en tránsito, en el cliente), lo seleccionan o lo reemplazan, y agregan una revisión temporal para atrapar piezas malas nuevas. La contención es el paso D3 de la [solución de problemas 8D](learn:8d-problem-solving) y un paso temprano de cualquier respuesta a una queja. Es temporal por diseño: cuesta dinero cada día y termina cuando hay una solución permanente comprobada.

## En palabras sencillas

Cuando un cliente encuentra piezas malas, el primer trabajo no es averiguar por qué; es asegurarse de que no lleguen más piezas malas a nadie mientras el equipo lo averigua. Eso significa detener los embarques, rastrear cada caja que pueda tener piezas malas, esté donde esté, revisar cada pieza y agregar una revisión extra en la línea. Es como el retiro de un alimento del mercado: la tienda primero quita el lote de los anaqueles, y la fábrica investiga después. Estos pasos cuestan tiempo y dinero, así que solo se quedan hasta que haya una solución comprobada.

## Cuándo usarlas

- **Una queja del cliente** o una falla en campo que pueden compartir más piezas.
- **Un escape interno**: un defecto encontrado tarde, cuando las piezas ya avanzaron.
- **Un proceso que se encuentra fuera de control o fuera de especificación**, con producto hecho desde la última revisión buena.
- **Antes del análisis de causa raíz**, nunca en su lugar.

## Cómo funciona

1. **Detén el flujo.** Retén los embarques de los números de parte afectados.
2. **Define la población sospechosa**: qué fechas, lotes, turnos, máquinas o lotes de material podrían estar afectados, desde el último punto bueno conocido en adelante. Si hay duda, incluye más.
3. **Encuentra todas las ubicaciones**: producto terminado, producto en proceso, retrabajo, en tránsito, en la recepción y en la línea del cliente, inventario de servicio.
4. **Pon en cuarentena** lo que se encuentre: etiquetado, separado y contado.
5. **Selecciona o reemplaza**: inspecciona el 100% con un método que encuentre el defecto, o reemplaza las piezas por otras buenas conocidas.
6. **Comprueba que la selección funciona**: que una segunda persona o un segundo método vuelva a inspeccionar una muestra de las piezas aprobadas; las piezas malas conocidas que se mezclen en el lote deben ser atrapadas.
7. **Agrega una revisión temporal** en la línea (una inspección extra, un filtro antes de embarcar) para atrapar defectos nuevos mientras se encuentra la causa.
8. **Marca el punto limpio**: el primer lote embarcado después de la contención, identificado para que el cliente distinga el inventario viejo del nuevo.
9. **Termina la contención** solo cuando la acción correctiva permanente esté comprobada, y registra lo que costó.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Mejorar y entregar › Acciones de contención**. Describe el producto sospechoso (qué piezas, lotes o fechas pueden estar afectados, y por qué esos) y marca si ya se informó al cliente. Luego agrega una fila por acción: qué se hizo, dónde (con el cliente, en tránsito, en almacén, en la línea), la cantidad revisada, la cantidad mala, el responsable, la fecha y una marca cuando la acción está verificada. StatLab calcula la **parte mala** de cada fila y, debajo de la tabla, las piezas revisadas y malas en total, la parte mala general y cuántas acciones están verificadas, para que el equipo vea dónde se concentran las piezas malas. Ponla en la primera fase de una hoja de ruta 8D, o en Definir o Medir de un proyecto DMAIC que empieza por una queja.

## Ejemplo: soportes de montaje agrietados

Un cliente encuentra grietas en 3 de 200 soportes de montaje en su inspección de recibo. El proveedor detiene los embarques ese mismo día. Las grietas se rastrean a un troquel de formado, y todo lote formado desde la última inspección del troquel, 11 días antes, es sospechoso. El equipo encuentra los soportes en cuatro lugares y los selecciona todos con una prueba de líquidos penetrantes:

| Ubicación | Piezas sospechosas | Agrietadas | Tasa de rechazo |
| --- | --- | --- | --- |
| Producto terminado en el almacén | 3,000 | 18 | 0.60% |
| Producto en proceso | 1,200 | 7 | 0.58% |
| En tránsito | 600 | 3 | 0.50% |
| En el cliente | 2,000 | 6 | 0.30% |
| **Total** | **6,800** | **34** | **0.50%** |

```formula
tasa de rechazo total = 34 / 6,800 = 0.50%
```

Para comprobar la selección, un segundo inspector vuelve a revisar 500 soportes aprobados, tomados de las cuatro ubicaciones, y no encuentra grietas. Se mezclan diez soportes con grietas conocidas en un lote, y los seleccionadores encuentran los diez. Se agrega una revisión temporal con líquidos penetrantes de cada soporte después del formado. El primer embarque después de la selección lleva un punto verde en cada caja: el punto limpio.

## Cómo interpretar los resultados

### En palabras sencillas

Más o menos uno de cada 200 soportes que podían estar afectados estaba agrietado, 34 de 6,800, y todos se encontraron y se mantuvieron lejos de la línea del cliente. Una segunda revisión de 500 soportes seleccionados no encontró grietas que se hubieran pasado, y los seleccionadores atraparon las diez piezas de prueba agrietadas, así que la selección es confiable. Hasta que se repare el troquel y se compruebe la reparación, cada soporte se revisa después del formado y cada caja embarcada lleva un punto verde, para que el cliente distinga el inventario nuevo del viejo.

### Los detalles

- **Distribución.** Las tasas de rechazo por ubicación (de 0.30% a 0.60%) son parecidas; el defecto está repartido en todo el periodo sospechoso y no concentrado en un lote, lo que concuerda con un troquel que agrieta una pieza de vez en cuando.
- **Eficacia de la selección.** Encontrar los diez defectos sembrados muestra que el método puede encontrar grietas; cero grietas en 500 piezas revisadas de nuevo muestra que los seleccionadores no las dejaban pasar con frecuencia. Se necesitan las dos revisiones: la primera prueba el método, la segunda a las personas que lo usan.
- **Costo.** Se registran la selección de 6,800 piezas, la revisión temporal y el flete de los reemplazos, porque son parte del costo del problema y del caso del proyecto.
- **Salida.** La contención termina cuando se comprueba la reparación del troquel (por ejemplo, una corrida [piloto](learn:pilot-plan) sin grietas en una muestra grande) y se actualiza el [plan de control](learn:control-plan).

## Errores comunes

- **Una población sospechosa demasiado chica.** Empieza desde el último punto bueno conocido, no desde la primera queja.
- **Olvidar ubicaciones.** Las piezas en tránsito, en un almacén, en el inventario de servicio o en un segundo cliente se pasan por alto con frecuencia.
- **Seleccionar con un método que no encuentra el defecto.** La inspección visual no encuentra una grieta fina.
- **Contención que se vuelve permanente.** Una inspección al 100% "por ahora" puede durar años si nadie es dueño de la solución permanente.
- **Sin punto limpio.** Sin una marca, el cliente no puede distinguir el inventario seleccionado de la producción nueva.

## Pon a prueba lo que aprendiste

1. ¿Cuál es la diferencia entre contención y acción correctiva? *La contención protege al cliente ahora; la acción correctiva quita la causa para que el problema no regrese.*
2. ¿Por qué sembrar defectos conocidos en un lote seleccionado? *Para comprobar que el método y las personas que seleccionan pueden encontrar el defecto.*
3. ¿Cuándo debe terminar la contención? *Cuando se compruebe que la solución permanente funciona, no cuando dejen de llegar quejas.*

## Preguntas frecuentes

### ¿Qué tan rápido debe empezar la contención?

En pocas horas después de la queja. Muchos clientes esperan que la contención esté lista en 24 horas.

### ¿La inspección al 100% es una acción de contención?

Es la más común, como paso temporal. No es una solución permanente: la inspección encuentra defectos pero no evita que se hagan.

### ¿Qué es un punto limpio?

El primer lote o embarque que se sabe libre del defecto, marcado para que todos lo distingan del inventario sospechoso.

### ¿La contención debe aparecer en el AMEF?

Las revisiones temporales no, pero el escape debe llevar a revisar el [AMEF](learn:fmea-explained): por qué este modo de falla se pasó por alto o se calificó bajo, y qué control lo evitará en el futuro.
