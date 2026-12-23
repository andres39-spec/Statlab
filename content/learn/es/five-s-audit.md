---
title: Auditoría 5S: clasificar, ordenar, limpiar, estandarizar, sostener
description: Cómo una auditoría 5S califica un área de trabajo en clasificar, ordenar, limpiar, estandarizar y sostener, con preguntas originales, un ejemplo y cómo convertir la calificación en acciones.
slug: auditoria-5s
category: improvement
tools: project.lean.five-s
related: standard-work, smed-quick-changeover, pdca-cycle, kanban-sizing, control-plan
updated: 2026-12-23
---

**Una auditoría 5S califica qué tan bien mantiene un área de trabajo las cinco prácticas de organización del lugar de trabajo: Clasificar, Ordenar, Limpiar, Estandarizar y Sostener.** Un auditor recorre el área con una lista corta de preguntas para cada S, califica cada pregunta y suma las calificaciones en un total y una calificación por S. Repetida cada pocas semanas, la auditoría muestra si el área mejora o retrocede, y las preguntas con calificación baja se vuelven las siguientes acciones. La auditoría no es una meta en sí misma: un área organizada hace visibles los problemas y ahorra el tiempo que se pierde buscando.

## En palabras sencillas

Un lugar de trabajo ordenado es más seguro y más rápido: las herramientas están donde deben estar, nada innecesario estorba, y cualquier cosa que esté mal, como una fuga o una pieza que falta, se nota enseguida. Las cinco prácticas son quedarse solo con lo necesario, darle a cada cosa un lugar marcado, mantenerlo limpio, escribir cómo debe verse y seguir haciendo todo esto cada día. Una auditoría es un recorrido periódico por el área con una lista corta de preguntas, dándole a cada una un puntaje, para que el equipo vea si las cosas van mejorando o se van perdiendo. Es como revisar la cocina una vez al mes: un puntaje de vez en cuando mantiene vivos los hábitos.

## Cuándo usarla

- **Después de un evento 5S**, para que lo ganado no se pierda.
- **Con regularidad en todas las áreas**, por ejemplo cada mes, con un auditor que rota.
- **Antes de SMED o del trabajo estandarizado**, porque un cambio rápido necesita las herramientas en lugares fijos.
- **Como revisión de la fase Controlar**, para confirmar que una nueva distribución o un estándar visual se sigue cumpliendo.

## Cómo funciona

1. **Elige las preguntas.** De cuatro a seis por cada S, escritas para el área, cada una observable en un recorrido. La lista inicial de StatLab (abajo) es propia, escrita para esta herramienta; adáptala al área.
2. **Califica cada pregunta** en una sola escala, como de 0 (no se hace) a 4 (se hace y se mantiene, con evidencia).
3. **Suma las calificaciones** de cada S y de toda la auditoría, y da cada una como proporción del máximo posible.
4. **Registra los hallazgos** con fotos, y convierte cada calificación baja en una acción con responsable.
5. **Repite** con un calendario fijo, y grafica los totales a lo largo del tiempo.

Las preguntas iniciales de StatLab, calificadas de 0 a 4:

| S | Preguntas |
| --- | --- |
| Clasificar | En el área solo están los artículos que se necesitan para el trabajo de hoy. Los artículos innecesarios llevan una etiqueta roja con fecha. Nada se guarda encima de los gabinetes ni debajo de las mesas sin un lugar marcado. Los artículos etiquetados en la auditoría anterior ya se atendieron. |
| Ordenar | Cada herramienta y material tiene un lugar marcado con su nombre o su silueta. Los artículos están al alcance de donde se usan. Cualquiera puede ver de un vistazo si falta algo. Los pasillos y el equipo de emergencia están marcados y despejados. |
| Limpiar | Pisos, máquinas y mesas están limpios. Las fugas, guardas flojas y daños están etiquetados y reportados. Las tareas de limpieza tienen responsable y calendario. Los materiales de limpieza se guardan en su propio lugar. |
| Estandarizar | Una foto o un dibujo muestra cómo debe verse el área. Etiquetas, colores y marcas siguen el estándar de la planta. Las rutinas de limpieza y revisión están escritas en el lugar de trabajo. Los últimos cambios del área ya están en su estándar. |
| Sostener | Las acciones de la auditoría anterior están cerradas. La gente del área puede explicar el estándar. Las auditorías se hacen a tiempo. La calificación del área está publicada donde la gente la ve. |

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Lean › Auditoría 5S**. Captura el área, la fecha y el auditor, y luego califica cada pregunta; la herramienta empieza con la lista de arriba, y puedes editar o agregar preguntas. StatLab suma la calificación de cada S y el total, da cada uno como proporción del máximo posible y dibuja una barra por S, para que destaque la práctica más débil. Guarda cada auditoría como su propia copia de la herramienta para compararlas a lo largo del tiempo.

## Ejemplo: un taller de mantenimiento

Un taller de mantenimiento se audita con las veinte preguntas de arriba, calificadas de 0 a 4, así que cada S puede llegar a 16 y el total a 80. La primera auditoría, y la auditoría tres meses después:

| S | Primera auditoría | Tres meses después |
| --- | --- | --- |
| Clasificar | 12 | 15 |
| Ordenar | 9 | 14 |
| Limpiar | 13 | 14 |
| Estandarizar | 6 | 12 |
| Sostener | 5 | 11 |
| **Total (de 80)** | **45 (56.3%)** | **66 (82.5%)** |

```formula
primera: 12 + 9 + 13 + 6 + 5 = 45, 45 / 80 = 56.3%
después: 15 + 14 + 14 + 12 + 11 = 66, 66 / 80 = 82.5%
```

```chart
{"type": "lines", "title": "Calificaciones 5S del taller, primera auditoría y tres meses después", "x": ["Clasificar", "Ordenar", "Limpiar", "Estandarizar", "Sostener"], "series": [{"name": "Primera auditoría", "y": [12, 9, 13, 6, 5]}, {"name": "Tres meses después", "y": [15, 14, 14, 12, 11]}], "yLabel": "Calificación (de 16)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

En la primera visita el taller estaba bastante limpio y ya había sacado casi todo lo innecesario, pero poco estaba escrito y los hábitos todavía no se mantenían. Tres meses después la calificación subió de 45 a 66 de 80. Las mayores ganancias están en darle a cada herramienta un lugar marcado y en escribir cómo debe verse el área. Mantenerlo sigue siendo lo más débil de las cinco, así que el siguiente paso es publicar la calificación en el pizarrón del taller y cerrar todas las acciones de esta auditoría antes de la siguiente.

### Los detalles

- **Perfil.** La primera auditoría es típica de un área después de una limpieza: Clasificar y Limpiar altas, Estandarizar y Sostener bajas. Sin las dos últimas, las tres primeras suelen perderse en pocos meses.
- **Ganancias.** Ordenar subió 5 y Estandarizar 6, las mayores ganancias; Limpiar 1, porque ya estaba bien.
- **Comparar auditorías.** Las calificaciones se mueven con el auditor además de con el área. Rota a los auditores, pero calíbralos de vez en cuando en la misma área, y guarda fotos como evidencia de cada calificación.
- **De la calificación a la acción.** Cada pregunta calificada con 0 o 1 se vuelve una acción en el plan de acción del proyecto, con responsable y fecha.

## Errores comunes

- **Auditar para culpar.** Si la auditoría se vuelve una nota para el equipo, la gente ordena para la auditoría y para nada más.
- **Preguntas vagas.** "¿El área está limpia?" invita a opinar. "¿Las fugas están etiquetadas y reportadas?" se puede comprobar.
- **Tratar las 5S como limpieza.** Limpiar es una de las S; el valor está en los estándares y los hábitos.
- **Calificación sin acciones.** Una auditoría que no cambia nada es un ritual.
- **Copiar la lista de otra planta.** Escribe preguntas para el trabajo de esta área.

## Pon a prueba lo que aprendiste

1. ¿Qué dos S suelen quedarse atrás después de un evento 5S? *Estandarizar y Sostener.*
2. Una auditoría de 20 preguntas calificadas de 0 a 4 suma 52. ¿Qué proporción es? *52 / 80 = 65%.*
3. ¿Qué debe pasar con una pregunta calificada con 0? *Se vuelve una acción con responsable y fecha.*

## Preguntas frecuentes

### ¿Qué significan las cinco S en japonés?

Seiri (clasificar), seiton (ordenar), seiso (limpiar), seiketsu (estandarizar) y shitsuke (sostener).

### ¿6S es distinto?

Muchas plantas agregan la Seguridad como sexta S. Las preguntas de seguridad también se pueden repartir entre las otras cinco, como aquí los pasillos y el equipo de emergencia.

### ¿Cada cuánto hay que auditar un área?

Cada mes es lo común, y cada semana durante las primeras semanas después de un evento. Las auditorías cortas y frecuentes funcionan mejor que las largas y raras.

### ¿Quién debe hacer la auditoría?

Alguien de fuera del área, acompañado por una persona del área, para que el auditor vea con ojos frescos y el equipo aprenda lo que se vio.
