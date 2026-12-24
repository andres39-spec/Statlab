---
title: Árbol CT: de la salida del proyecto a las entradas que la impulsan
description: Cómo construir un árbol CT (crítico para) desde la salida de un proyecto, por sus impulsores de calidad, entrega y costo, hasta las entradas del proceso. Con ejemplo.
slug: arbol-ct
category: improvement
tools: project.ideas.ct-tree
related: ctq-tree, cause-and-effect-matrix, cause-and-effect-diagram, mind-map, dmaic-explained, cdov
updated: 2026-12-23
---

**Un árbol CT (crítico para, por sus siglas en inglés) desglosa la salida que le importa a un proyecto en las características que la impulsan, y cada una de ellas en los pasos y las entradas del proceso que las impulsan a su vez, marcando cada rama como crítica para la calidad (CTQ), para la entrega (CTD) o para el costo (CTC).** Pone por escrito, en forma de árbol, lo que el equipo entiende por "la salida depende de estas entradas", para ver qué entradas vale la pena estudiar. En [DMAIC](learn:dmaic-explained) va en Analizar, entre el [árbol CTQ](learn:ctq-tree), que parte de las necesidades del cliente, y la [matriz causa-efecto](learn:cause-and-effect-matrix), que prioriza las entradas. En [CDOV](learn:cdov) relaciona las funciones de un diseño con los ajustes que las fijan.

## En palabras sencillas

Un proyecto suele tener un gran resultado que mejorar, como el porcentaje de pedidos entregados a tiempo y completos. Ese resultado depende de unas pocas cosas, y cada una de ellas depende de otras más pequeñas, hasta llegar a ajustes y materiales que la planta sí puede cambiar. Un árbol CT dibuja esa cadena de arriba abajo y marca si cada rama tiene que ver con la calidad, con el tiempo o con el costo. La parte de abajo del árbol es la lista de cosas que vale la pena revisar con datos. Es como rastrear por qué un coche gasta demasiada gasolina: hasta las llantas, la forma de manejar y el motor, y luego hasta la presión de las llantas, la velocidad y el filtro.

## Cuándo usarlo

- Cuando la salida de un proyecto depende de muchas cosas y el equipo necesita una lista ordenada de entradas.
- Antes de una matriz causa-efecto, para asegurar que no falte ninguna entrada.
- En trabajo de diseño, para mostrar qué ajustes del diseño impulsan cada función.
- Para explicarle a un patrocinador por qué el proyecto estudiará unas entradas y no otras.

## Cómo funciona

1. **Pon la salida del proyecto arriba,** como está escrita en el acta.
2. **Divídela en las características que la impulsan,** y marca cada una: CTQ (calidad), CTD (entrega) o CTC (costo).
3. **Divide cada característica en los pasos del proceso que la afectan.**
4. **Debajo de cada paso, lista las entradas** (ajustes, materiales, métodos, condiciones) que lo impulsan.
5. **Detente en entradas que el equipo pueda medir o cambiar.**
6. **Marca las entradas que parecen más importantes,** y llévalas a una matriz causa-efecto o a un plan de recolección de datos.

## Cómo llenarlo en StatLab

Elige **Proyecto › Ideas y causas › Árbol CT…**. Escribe arriba la necesidad del negocio y luego agrega un renglón por requisito: para qué es crítico (calidad, entrega, costo, seguridad u otro), su impulsor, el requisito medible con su unidad, y su objetivo y límites cuando apliquen. StatLab cuenta los requisitos y los que tienen objetivo o límite, y dibuja el árbol de izquierda a derecha: la necesidad, luego cada categoría que tiene renglones, luego sus impulsores y sus requisitos. En el ejemplo de abajo, cada línea bajo una rama es un renglón, con el paso como impulsor y la entrada como requisito, por ejemplo Entrega, Recubrimiento, tiempo de espera del recubridor externo en días. Guárdalo en la fase Analizar (o Diseño en CDOV), junto a la [matriz causa-efecto](learn:cause-and-effect-matrix), donde se pueden calificar sus entradas.

## Ejemplo: pedidos embarcados a tiempo y completos

Una planta que fabrica conexiones hidráulicas embarca a tiempo y completos el 91% de los pedidos; el cliente quiere 98%. El árbol CT del equipo:

- **Pedidos embarcados a tiempo y completos** (la salida)
  - **Las piezas pasan la inspección final a la primera** (CTQ)
    - Maquinado: desgaste de herramienta, compensaciones después de cambiar herramienta, dureza de la barra
    - Recubrimiento: temperatura del baño, tiempo de recubrimiento, carga del rack
  - **Las piezas están terminadas para la fecha de embarque** (CTD)
    - Programación: reglas de liberación de órdenes, cambios de prioridad
    - Maquinado: tiempo de cambio, paros no planeados
    - Recubrimiento: tamaño de lote, tiempo de espera del recubridor externo
  - **El embarque coincide con el pedido** (CTQ)
    - Empaque: exactitud de la lista de surtido, etiquetado
  - **Los envíos urgentes siguen siendo costeables** (CTC)
    - Horas extra, flete urgente

Los registros del equipo muestran que el 70% de los pedidos tarde esperaron al recubridor externo. La rama CTD que pasa por el recubrimiento se vuelve el foco, y sus entradas (tamaño de lote y tiempo de espera) entran al plan de recolección de datos. Las ramas de calidad se quedan en el árbol como métricas de resguardo.

## Errores comunes

- **Mezclar niveles.** "Desgaste de herramienta" y "maquinado" en el mismo nivel confunden el árbol; las entradas van debajo de los pasos.
- **Detenerse demasiado arriba.** "Maquinado" no se puede medir ni cambiar como tal; "compensación después de cambiar herramienta" sí.
- **Tomar el árbol como prueba.** Registra lo que el equipo cree que impulsa la salida; los datos deben confirmarlo.
- **Solo ramas de calidad.** Los impulsores de entrega y costo muchas veces importan igual.

## Comprueba lo aprendido

1. *¿Qué significan CTQ, CTD y CTC?* Crítico para la calidad, para la entrega y para el costo.
2. *¿Dónde debe detenerse el árbol?* En entradas que el equipo pueda medir o cambiar.
3. *¿Para qué sirve la parte de abajo del árbol?* Como la lista de entradas que se priorizan en una matriz causa-efecto o se miden con un plan de recolección de datos.

## Preguntas frecuentes

### ¿En qué se diferencia un árbol CT de un árbol CTQ?

Un [árbol CTQ](learn:ctq-tree) parte de una necesidad del cliente y termina en requisitos de calidad medibles. Un árbol CT parte de la salida del proyecto y termina en entradas del proceso, y cubre la entrega y el costo además de la calidad.

### ¿En qué se diferencia de una espina de pescado?

Una [espina de pescado](learn:cause-and-effect-diagram) lista las causas posibles de un problema por categoría. Un árbol CT muestra cómo se forma una salida a partir de sus impulsores, nivel por nivel, haya o no algo mal todavía.

### ¿Cuántos niveles debe tener?

Normalmente tres o cuatro: la salida, sus características, los pasos del proceso y las entradas.
