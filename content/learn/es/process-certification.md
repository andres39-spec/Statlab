---
title: Certificación del proceso: ¿está listo el proceso para producir?
description: Qué es la certificación del proceso, las siete áreas que revisa, cómo se calcula la preparación y un ejemplo de una prensa de moldeo tras una búsqueda de causa dominante.
slug: certificacion-del-proceso
category: improvement
tools: project.risk.process-certification
related: key-settings-lock-plan, dominant-cause-search-explained, pre-control, control-plan, project-handoff, measurement-system-analysis-explained
updated: 2026-12-24
---

**La certificación del proceso es una lista de verificación, recorrida antes de que la producción empiece o se reanude, que confirma que todo lo que el proceso necesita está en su lugar: el apoyo de la dirección, el equipo, los materiales, la medición, el método, el entorno y el personal.** Cada punto se marca como listo, no listo o no aplica, y la producción solo puede empezar cuando todos los puntos que aplican están listos. Cierra una búsqueda de causa dominante, después de bloquear los ajustes clave, y sirve para cualquier proceso nuevo o cambiado. Keki y Adi Bhote la describen en *World Class Quality* (2.ª ed., 2000) como el paso que elimina las muchas causas pequeñas de problemas, las "periféricas", que deja atrás la búsqueda de la causa dominante.

## En palabras sencillas

Antes de que un avión despegue, los pilotos recorren una lista: combustible, alerones, puertas, instrumentos. Cada punto está hecho o no, y el avión no sale hasta que todos están hechos. La certificación del proceso es la misma idea para una línea de producción. El equipo anota lo que debe cumplirse antes de fabricar piezas para los clientes: la máquina con su mantenimiento, los ajustes clave bloqueados, el material aprobado, los instrumentos de medir revisados, las instrucciones a la vista, el lugar en orden y las personas capacitadas. Cada punto recibe una marca: listo, no listo o no aplica aquí. La parte de los puntos que están listos muestra qué tan cerca está la línea, área por área, y la respuesta a "¿podemos empezar?" es sí solo cuando no falta nada de lo que aplica.

## Cuándo usarla

- **Al final de una búsqueda de causa dominante**, después de bloquear la causa, antes de que el proceso vuelva a la producción completa.
- **Antes de que arranque un proceso o producto nuevo**, o de que reanude una línea movida o reconstruida.
- **Después de un paro largo**, una reparación mayor o un cambio de proveedor.
- **En la última revisión de fase de un proyecto**, como prueba de que el proceso está listo para entregarse.

## Las áreas

| Área | Puntos típicos |
| --- | --- |
| Dirección | Un dueño nombrado que dio su firma; tiempo y presupuesto para mantenimiento y capacitación |
| Equipo | Mantenimiento preventivo hecho; ajustes clave bloqueados; refacciones a la mano; dispositivos a prueba de errores funcionando |
| Materiales | Material y proveedor aprobados; almacenamiento y manejo (secado, vida útil) correctos |
| Medición | Instrumentos calibrados; el sistema de medición estudiado y aceptado |
| Método | Instrucciones de trabajo y plan de control a la vista; precontrol o una gráfica en la estación |
| Entorno | Temperatura, humedad, polvo e iluminación como los necesita el proceso |
| Personal | Operadores capacitados en el método y los planes de reacción; todos los turnos cubiertos |

Un punto que no aplica a este proceso (un cuarto limpio para una prensa en un taller abierto) se marca como no aplica y queda fuera de la cuenta; un punto que nadie ha marcado todavía cuenta como no listo, porque nadie lo ha confirmado.

```formula
preparación = puntos listos / puntos que aplican × 100%
se puede empezar a producir = sí solo cuando la preparación = 100%
```

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Riesgo y control › Certificación del proceso**; en una ruta de causa dominante está en la fase Fijarlo, después del plan de bloqueo de ajustes clave. Escribe el proceso, quién lo certifica y la fecha. Una lista nueva empieza con una fila para cada una de las siete áreas; agrega filas según haga falta, escribe cada punto, elige su área, márcalo como **Listo**, **No listo** o **No aplica**, y agrega una nota (quién lo resolverá y para cuándo). StatLab calcula la **preparación** en total y por área, cuenta los **puntos no listos** y dice si **se puede empezar a producir**: sí solo cuando todos los puntos aplicables están listos. La lista se imprime en el informe de storyboard del proyecto.

## Ejemplo: una prensa de moldeo después de la corrección

Después de una búsqueda de causa dominante sobre tiros cortos y un plan de bloqueo de ajustes clave para la temperatura del barril, la presión de sostenimiento y el secador, el equipo certifica la prensa antes de que vuelva a tres turnos:

| Área | Punto | Estado |
| --- | --- | --- |
| Dirección | Dueño del proceso nombrado y con su firma | Listo |
| Dirección | Tiempo reservado para el mantenimiento semanal | Listo |
| Equipo | Mantenimiento preventivo hecho | Listo |
| Equipo | Ajustes clave bloqueados como dice el plan de bloqueo | Listo |
| Equipo | Prensa de respaldo calificada | No aplica |
| Materiales | Lote de resina aprobado | Listo |
| Materiales | Secador revisado y su alarma probada | Listo |
| Medición | Báscula del peso de las tapas calibrada | Listo |
| Medición | Estudio del medidor de espesor de pared | No listo |
| Método | Instrucción de trabajo a la vista en la prensa | Listo |
| Método | Hoja de precontrol en la prensa | Listo |
| Entorno | Temperatura del agua de enfriamiento registrada | Listo |
| Entorno | Cuarto limpio | No aplica |
| Personal | Turno de día capacitado en precontrol | Listo |
| Personal | Turno de noche capacitado en precontrol | No listo |

## Cómo interpretar los resultados

### En palabras sencillas

De los 15 puntos, dos no aplican a esta prensa, lo que deja 13 que importan. Once de ellos están listos, así que la prensa lleva un 84.6% del camino. Cinco de las siete áreas están completas. Dos cosas lo impiden: nadie ha comprobado todavía si el medidor de espesor de pared da la misma lectura dos veces en la misma tapa, y el turno de noche no ha aprendido las reglas verde, amarilla y roja con las que llevará la prensa. La respuesta a "¿podemos empezar?" es todavía no. El equipo debería hacer el estudio del medidor y capacitar al turno de noche, después marcar ambos puntos y volver a mirar; si el turno de noche tiene que trabajar antes, una persona capacitada del turno de día debería quedarse con él.

### Los detalles

- **Puntos:** 15; **no aplican:** 2; **aplicables:** 13; **listos:** 11; **no listos:** 2.
- **Preparación:** 11 / 13 = 84.6%.
- **Por área:** dirección, equipo, materiales, método y entorno 100%; medición 50% (1 de 2); personal 50% (1 de 2).
- **Se puede empezar a producir:** todavía no; todos los puntos aplicables deben estar listos.
- **Qué significan los huecos.** Sin un estudio del medidor, una señal del precontrol en el espesor de pared podría venir del medidor y no de la prensa; sin capacitación, el turno de noche no puede aplicar los planes de reacción en los que se apoyan el plan de bloqueo y el precontrol.

## Errores comunes

- **Marcar puntos como listos sin pruebas.** Cada "listo" debería apuntar a un registro: un certificado de calibración, una firma de capacitación, una orden de mantenimiento.
- **Marcar como no aplica los puntos difíciles.** No aplica significa que el punto no existe para este proceso, no que sea incómodo.
- **Certificar una vez y nunca más.** Vuelve a certificar después de un paro largo, una mudanza, un proveedor nuevo o una reparación mayor.
- **Empezar con "casi listo".** La regla es todos los puntos aplicables listos; un hueco conocido es un riesgo conocido para el cliente.
- **Una lista copiada de otro lado.** Parte de las áreas, pero escribe los puntos para este proceso.

## Comprueba lo aprendido

1. Una lista tiene 20 puntos: 16 listos, 2 no listos y 2 que no aplican. ¿Cuál es la preparación? *16 / 18 = 88.9%.*
2. ¿Se puede empezar a producir con una preparación del 95%? *No: la producción empieza solo cuando todos los puntos aplicables están listos, el 100%.*
3. Un punto que nadie ha marcado todavía, ¿cuenta? *Sí, como no listo, porque nadie lo ha confirmado.*

## Preguntas frecuentes

### ¿En qué se distingue la certificación del proceso de un plan de bloqueo de ajustes clave?

El [plan de bloqueo de ajustes clave](learn:key-settings-lock-plan) mantiene los pocos ajustes que determinan la salida. La certificación revisa todo el proceso, incluido que esos ajustes estén bloqueados, antes de empezar a producir.

### ¿Quién certifica el proceso?

El equipo del proyecto con el dueño del proceso, que da su firma; un ingeniero de calidad suele guiar el recorrido por la línea.

### ¿En qué se distingue de la entrega del proyecto?

Una [entrega](learn:project-handoff) pasa las acciones abiertas y los documentos del proyecto al dueño del proceso. La certificación trata de que el proceso mismo esté listo para hacer piezas buenas.

### ¿Reemplaza la aprobación de piezas de producción?

No. Los procesos de aprobación del cliente tienen sus propios requisitos; la certificación es la revisión del propio equipo de que no falta nada de lo que el proceso necesita.
