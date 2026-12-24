---
title: Plan de bloqueo de ajustes clave: que la causa dominante no se mueva
description: Qué es un plan de bloqueo de ajustes clave: quién puede cambiar cada ajuste, cómo se bloquea, dónde y cada cuánto se revisa, con un ejemplo de una prensa de moldeo.
slug: plan-de-bloqueo-de-ajustes-clave
category: improvement
tools: project.risk.key-settings-lock
related: dominant-cause-search-explained, realistic-tolerance-parallelogram, pre-control, control-plan, process-certification, standard-work
updated: 2026-12-24
---

**Un plan de bloqueo de ajustes clave lista los pocos ajustes del proceso que determinan la calidad de un producto y dice, para cada uno, su objetivo y tolerancia, quién es el único que puede cambiarlo, cómo se bloquea para que nadie más pueda, dónde está el bloqueo, con qué frecuencia alguien lo revisa y qué hacer cuando se encuentra movido.** Es el último paso de una búsqueda de causa dominante: una vez que la búsqueda encontró el ajuste que causa la mayor parte de la variación y se fijó una tolerancia realista para él, la mejora solo dura si el ajuste se queda donde se puso. La idea viene del método Positrol que Keki y Adi Bhote describen en *World Class Quality* (2.ª ed., 2000): controlar de forma positiva la causa que importa, en lugar de inspeccionar las piezas que produce.

## En palabras sencillas

Tras una larga búsqueda, un equipo descubre que una perilla de una máquina, digamos el calor, decide si las piezas salen buenas o malas. Ponerla en su sitio resuelve el problema, pero solo hasta que alguien la vuelve a girar en una noche de mucho trabajo. Un plan de bloqueo evita que pase. Para cada perilla que importa anota dónde debe estar, cuánto puede moverse, la única persona o puesto que puede tocarla, qué impide de forma física o electrónica que otro la toque (un candado, un tope fijo, una contraseña, un interruptor que no deja arrancar la máquina) y cada cuánto alguien pasa a comprobar que sigue bien. También dice qué hacer si no lo está: devolverla a su sitio y revisar las piezas hechas desde la última revisión buena. Es como el termostato de una oficina con la tapa bajo llave: la temperatura se eligió una vez, una persona tiene la llave y cualquiera ve de un vistazo que no se ha movido.

## Cuándo usarlo

- **Al final de una búsqueda de causa dominante**, una vez confirmada la causa y fijada su tolerancia a partir de la especificación de la salida.
- **Cuando un problema vuelve** después de corregirlo, porque los ajustes se mueven o se cambian por costumbre.
- **Antes de la certificación del proceso**, que pregunta si los ajustes clave están bloqueados.
- **Cuando una máquina pasa a otro turno, otra planta u otro dueño.**

## Las columnas

| Columna | Qué contiene |
| --- | --- |
| Ajuste clave | Un ajuste del proceso que determina la salida: la causa dominante y cualquier otro que importe |
| Paso del proceso | Dónde está el ajuste dentro del proceso |
| Objetivo y tolerancia | Dónde debe estar y cuánto puede moverse, de un paralelogramo de tolerancia realista si lo hiciste |
| Quién puede cambiarlo | Un puesto o una persona; nadie más lo toca |
| Cómo se bloquea | Un candado o sello físico, un dispositivo o tope fijo, un bloqueo de software o contraseña, un enclavamiento o un control visual |
| Dónde | El panel, la válvula, la pantalla donde está el bloqueo |
| Con qué frecuencia se revisa | Cada turno, cada preparación, cada lote, cada semana |
| Plan de reacción | Qué hacer, y con las piezas hechas, cuando el ajuste se encuentra movido o el bloqueo roto |

Los bloqueos más fuertes quitan la decisión: un dispositivo que solo entra de una forma, un enclavamiento que detiene la máquina cuando un ajuste sale de rango. Un bloqueo de software o un sello todavía deja que el dueño cambie el ajuste a propósito; un control visual (una franja pintada en un manómetro, una marca que cruza una perilla y su base) solo muestra que se movió. Elige el bloqueo más fuerte que permita el ajuste, y revisa más a menudo los más débiles.

## En qué se distingue de un plan de control

Un [plan de control](learn:control-plan) cubre todas las características que se revisan, del producto y del proceso, con su método de medición y tamaño de muestra. Un plan de bloqueo es más estrecho y más estricto: cubre solo los pocos ajustes que una búsqueda de causa dominante mostró que importan, y su objetivo es impedir que se muevan en lugar de detectarlos después. Los dos trabajan juntos; los ajustes del plan de bloqueo suelen aparecer también en el plan de control, y el [precontrol](learn:pre-control) sobre la salida confirma que los ajustes bloqueados siguen dando piezas buenas.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Riesgo y control › Plan de bloqueo de ajustes clave**; en una ruta de causa dominante está en la fase Fijarlo. Escribe el proceso o máquina, su dueño, la fecha y la revisión. Un plan nuevo parte del último plan de control del proyecto, cada característica un ajuste con su paso, su especificación como tolerancia, su responsable y su plan de reacción; sin plan de control, toma las entradas de mayor puntaje de la matriz causa-efecto con sus pasos. Después completa, para cada ajuste, su objetivo y tolerancia, quién puede cambiarlo, cómo se bloquea (elegido de la lista), dónde, con qué frecuencia se revisa y el plan de reacción. StatLab cuenta los **ajustes clave** anotados y calcula la parte **con responsable**, **con método de bloqueo** y **con frecuencia de revisión**, y la parte **bloqueada por completo**, con los tres. El plan se imprime en el informe de storyboard del proyecto con el resto de la fase.

## Ejemplo: una prensa de moldeo

Una búsqueda de causa dominante sobre tiros cortos en una prensa de moldeo encontró que la temperatura del barril y la presión de sostenimiento deciden si una tapa se llena, con la resina húmeda en un cercano tercer lugar; un paralelogramo de tolerancia realista fijó la temperatura del barril en 210 ± 3 °C. El equipo anota cuatro ajustes clave:

| Ajuste clave | Objetivo y tolerancia | Quién puede cambiarlo | Cómo se bloquea | Dónde | Frecuencia de revisión |
| --- | --- | --- | --- | --- | --- |
| Temperatura del barril | 210 ± 3 °C | Técnico de proceso | Bloqueo de software o contraseña | Controlador de la prensa | Cada turno |
| Presión de sostenimiento | 80 ± 4 bar | Técnico de proceso | Bloqueo de software o contraseña | Controlador de la prensa | Cada turno |
| Punto de rocío del secador | −40 °C o más seco | Técnico de materiales | Enclavamiento | Secador y prensa | Cada lote |
| Agua de enfriamiento | 18 ± 2 °C | Mantenimiento | | Válvula de agua del molde | Cada semana |

Cada fila tiene también su plan de reacción: devolver el ajuste a su sitio, avisar al responsable y revisar con el calibre pasa/no pasa cada tapa desde la última revisión buena.

## Cómo interpretar los resultados

### En palabras sencillas

Los cuatro ajustes tienen una persona nombrada, y los cuatro tienen un calendario de revisión, así que ningún ajuste queda en manos de quien esté en la máquina. Tres de los cuatro están bloqueados de verdad: el calor y la presión tras una contraseña, y el secador con un interruptor que no deja arrancar la prensa con resina húmeda. El agua de enfriamiento todavía no está bloqueada: cualquiera puede girar su válvula, y la revisión semanal puede llegar días después de que se movió. El equipo debería pintar una marca que cruce la válvula y su cuerpo, para que una válvula movida se vea de un vistazo, o poner un tope fijo, y revisarla cada turno mientras tanto.

### Los detalles

- **Ajustes clave:** 4.
- **Con responsable:** 4 de 4, 100%. **Con frecuencia de revisión:** 4 de 4, 100%.
- **Con método de bloqueo:** 3 de 4, 75%. **Bloqueados por completo** (responsable, bloqueo y revisión): 3 de 4, 75%.
- **Fuerza de los bloqueos.** El enclavamiento del secador quita la decisión; la contraseña del controlador deja la decisión al técnico, lo que es correcto para ajustes que se cambian en cada preparación. Un control visual en la válvula de enfriamiento solo mostraría un cambio, así que debería revisarse cada turno y no cada semana.
- **Prueba.** El precontrol del peso de las tapas, con su calificación después de cada ajuste, confirma que los ajustes dentro de sus tolerancias siguen dando tapas buenas.

## Errores comunes

- **Bloquearlo todo.** Un plan de bloqueo cubre los pocos ajustes que la búsqueda mostró que importan; bloquear cada perilla los esconde y frena la línea.
- **Un bloqueo sin responsable.** Si nadie puede cambiar un ajuste, no se puede corregir cuando hace falta; si cualquiera puede, no está bloqueado.
- **Revisiones que nunca se anotan.** Una frecuencia de revisión sin registro no puede demostrar que la revisión se hizo.
- **Un control visual tratado como bloqueo.** Una marca pintada muestra un cambio; no lo impide.
- **Ningún plan de reacción para las piezas.** Devolver el ajuste a su sitio es la mitad del trabajo; también hay que revisar las piezas hechas desde la última revisión buena.

## Comprueba lo aprendido

1. ¿Qué agrega un plan de bloqueo de ajustes clave a un plan de control? *Cubre solo los ajustes que determinan la salida y busca impedir que se muevan, con un responsable, un bloqueo y una revisión para cada uno.*
2. Un ajuste tiene responsable y revisión semanal pero ningún método de bloqueo. ¿Está bloqueado por completo? *No: bloqueado por completo pide los tres, un responsable, un método de bloqueo y una frecuencia de revisión.*
3. ¿Qué bloquea con más fuerza: una marca pintada, una contraseña o un enclavamiento? *El enclavamiento, porque detiene la máquina; la contraseña deja la decisión al responsable, y la marca solo muestra un cambio.*

## Preguntas frecuentes

### ¿De dónde salen los ajustes clave?

De la búsqueda de causa dominante: la causa que confirmó, cualquier otro ajuste que la búsqueda o un experimento diseñado mostró que importa, y sus tolerancias realistas. StatLab empieza un plan nuevo a partir del plan de control o la matriz causa-efecto del proyecto para ahorrar escritura.

### ¿Quién debe ser el responsable de un ajuste?

El puesto que lo cambia a propósito, por lo general un técnico de proceso o un ajustador, nombrado para que todos en cada turno sepan a quién llamar.

### ¿Cada cuánto hay que revisar un bloqueo?

Lo bastante seguido para encontrar un ajuste movido antes de que se hagan muchas piezas malas: cada turno para una contraseña o un control visual, cada lote para un material, con menos frecuencia para un dispositivo o un enclavamiento que no se puede saltar sin herramientas.

### ¿Es lo mismo que la certificación del proceso?

No. El plan de bloqueo mantiene los ajustes clave; la [certificación del proceso](learn:process-certification) revisa todo el proceso, los ajustes bloqueados entre muchos otros puntos, antes de empezar a producir.
