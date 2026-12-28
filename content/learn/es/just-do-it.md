---
title: Solo hazlo: corregir problemas cuya causa y solución ya se conocen
description: Cuando la causa y la solución de un problema ya están claras, planea el arreglo, hazlo y comprueba que funcionó. Cuándo conviene, con un ejemplo de etiquetas.
slug: solo-hazlo
category: improvement
tools:
related: action-plan, pdca-cycle, dmaic-explained, a3-report, five-whys
updated: 2026-12-23
---

**Un proyecto solo hazlo es la ruta de mejora más ligera: cuando la causa de un problema y su solución ya están claras para todos, el equipo planea el arreglo, lo hace y comprueba que funcionó, sin las fases de análisis de un método más grande.** Muchos problemas son así: una guarda que falta, un ajuste equivocado en un programa, un formato con un campo confuso. Mandarlos por un proyecto [DMAIC](learn:dmaic-explained) desperdicia semanas; arreglarlos sin revisar el resultado arriesga arreglar lo que no era. La ruta solo hazlo conserva los dos pasos que importan: un plan con responsable y fecha, y una comprobación después.

## En palabras sencillas

Algunos problemas no necesitan un estudio. Si la luz del pasillo no prende porque el foco se fundió, cambias el foco y aprietas el apagador para ver que funciona. Un proyecto solo hazlo es eso, por escrito: cuál es el arreglo, quién lo hace y para cuándo, y una comprobación después de que el problema desapareció. El único peligro es engañarte creyendo que la causa se conoce cuando es solo una suposición. Si la gente no está de acuerdo sobre la causa, o el arreglo ya se intentó antes y el problema regresó, no es un solo hazlo.

## Cuándo conviene y cuándo no

| Un solo hazlo conviene cuando… | Usa un método más grande cuando… |
| --- | --- |
| La causa se conoce y todos están de acuerdo | La gente no está de acuerdo sobre la causa |
| El arreglo es sencillo, barato y reversible | El arreglo es caro o difícil de deshacer |
| Se puede hacer en días | Tomará semanas de trabajo |
| El resultado se puede revisar directamente | El problema va y viene, y solo los datos mostrarán si se fue |

Si aplican las condiciones de la derecha, usa mejor un ciclo [PDCA](learn:pdca-cycle), un [A3](learn:a3-report) o DMAIC.

## Las dos fases

1. **Planear.** Escribe el problema, la causa conocida, el arreglo, su responsable y su fecha en un [plan de acción](learn:action-plan). Revisión de fase: el arreglo, su responsable y su fecha, con la causa y el arreglo claros para todos.
2. **Hacer y comprobar.** Haz el arreglo y luego revisa el resultado contra el problema tal como se describió. Anota lo aprendido. Revisión de fase: el arreglo hecho y demostrado.

## Ejemplo: etiquetas impresas descentradas

Desde una actualización de software la semana pasada, la impresora de etiquetas de una línea de empaque imprime el número de lote 4 mm descentrado en más o menos una de cada diez cajas. El técnico de mantenimiento encuentra que la actualización regresó el ajuste de desplazamiento de etiqueta a su valor de fábrica; el registro de ajustes de antes de la actualización muestra el valor correcto. Todos están de acuerdo con la causa.

**Planear:** restaurar el desplazamiento desde el registro de ajustes (responsable: técnico de mantenimiento, hoy); agregar el desplazamiento al respaldo de ajustes de la impresora para que la siguiente actualización no lo pierda (responsable: sistemas, esta semana). **Hacer y comprobar:** el desplazamiento se restaura a las 10:00; en empaque se revisan a simple vista las siguientes 200 cajas, y ninguna sale descentrada. Sistemas confirma que el respaldo ya guarda el ajuste. La lección va a las notas de la línea: después de cualquier actualización de la impresora, comparar los ajustes con el respaldo.

## Cómo llevarlo en StatLab

Inicia un espacio de trabajo con **Proyecto › Nuevo espacio de trabajo…** y elige **Solo hazlo**. Tiene dos fases: Planear, con el plan de acción, y Hacer y comprobar, con las lecciones aprendidas. Escribe las acciones con sus responsables y fechas, y cierra cada fase con **Proyecto › Revisión de fase…**, que registra la lista de verificación ("la causa y el arreglo están claros para todos"; "el resultado se revisó después del arreglo") con quién la aprobó y cuándo. Así, hasta un arreglo pequeño deja un registro en el reporte storyboard.

## Errores comunes

- **Llamar causa conocida a una suposición.** Si el arreglo ya se intentó antes, la causa no se conocía.
- **Sin comprobación.** Sin ella, un arreglo que no funcionó parece uno que sí.
- **Hacerlo sin avisar a nadie.** Otros pueden depender del ajuste o del formato que cambiaste.
- **Convertir todo problema en un solo hazlo.** Los problemas con causa desconocida necesitan análisis.

## Comprueba lo aprendido

1. *El equipo no se pone de acuerdo sobre por qué se atasca una máquina. ¿Es un solo hazlo?* No. La causa no se conoce; usa PDCA, un A3 o DMAIC.
2. *¿Cuáles son las dos fases de la ruta solo hazlo?* Planear, y hacer y comprobar.
3. *¿Por qué registrar la comprobación?* Para que el registro muestre que el arreglo funcionó, no solo que se hizo.

## Preguntas frecuentes

### ¿Un solo hazlo es lo mismo que una ganancia rápida?

Casi. Una ganancia rápida suele ser un solo hazlo encontrado durante un proyecto más grande y arreglado de inmediato, mientras el proyecto sigue con las causas más difíciles.

### ¿Un solo hazlo necesita patrocinador?

Normalmente basta con que esté de acuerdo el supervisor del área. Si el arreglo afecta a otros departamentos, avísales antes de hacerlo.

### ¿Y si la comprobación muestra que el problema sigue ahí?

Entonces la causa no era la que todos creían. Deshaz el cambio si perjudica y pasa el problema a un método con una fase de análisis, como un ciclo PDCA.
