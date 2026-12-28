---
title: Árbol CTQ: convierte necesidades del cliente en requisitos medibles
description: Cómo construir un árbol CTQ desde una necesidad del cliente, pasando por sus impulsores, hasta requisitos medibles con objetivo y límites, con un ejemplo resuelto.
slug: arbol-ctq
category: improvement
tools: project.define.ctq-tree
related: voice-of-the-customer, qfd-explained, ct-tree, project-charter, dmaic-explained, dmadv
updated: 2026-12-23
---

**Un árbol CTQ (crítico para la calidad, por sus siglas en inglés) desglosa una necesidad general del cliente en los pocos impulsores que hay detrás de ella, y cada impulsor en un requisito medible con un objetivo y límites.** La necesidad va a la izquierda con las palabras del cliente, los impulsores en medio y las CTQ a la derecha: características contra las que se puede medir el proceso o el diseño. Es el puente entre la [voz del cliente](learn:voice-of-the-customer) y la métrica del proyecto, y normalmente se construye en la fase Definir de [DMAIC](learn:dmaic-explained) o en la fase Medir de [DMADV](learn:dmadv).

## En palabras sencillas

Un cliente dice "el soporte tiene que entrar". Es cierto, pero demasiado vago para trabajar en ello. Un árbol CTQ pregunta, paso a paso, de qué depende que "entre": los barrenos deben estar en el lugar correcto, el soporte debe estar plano y la pintura no debe ser demasiado gruesa. Luego escribe para cada uno un número que la planta pueda revisar, como qué tan lejos puede quedar un barreno del lugar donde lo pone el plano. Es como desglosar "quiero estar sano" en dormir, comer y hacer ejercicio, y luego en horas de sueño por noche: solo el último nivel te dice qué hacer el lunes.

## Cuándo usarlo

- Después de la voz del cliente, para convertir las necesidades principales en requisitos.
- Cuando la meta de un proyecto es vaga ("mejorar la calidad") y necesita una métrica.
- En un proyecto de diseño, para fijar los objetivos contra los que se juzgarán los conceptos.
- Cuando distintas personas entienden cosas distintas por la misma necesidad.

## Cómo funciona

1. **Empieza con una necesidad,** con las palabras del cliente, tomada de la VOC: "entra a la primera".
2. **Pregunta qué la impulsa.** ¿Qué debe ser cierto para que el cliente diga que la necesidad se cumple? Cada respuesta es un impulsor: posición del barreno, planicidad, espesor de pintura en los barrenos.
3. **Pregunta cómo se mide cada impulsor.** La respuesta es la CTQ: una característica, una unidad, un objetivo y límites. "Posición del barreno: posición verdadera de 0.2 mm como máximo."
4. **Detente cuando cada rama termine en algo medible.** Dos o tres niveles suelen bastar.
5. **Revisa los límites con el cliente,** o con su plano, no con lo que el proceso logra hoy.

## Cómo llenarlo en StatLab

Elige **Proyecto › Definir y planear › Árbol CTQ…**. Escribe el producto o servicio y luego agrega un renglón por requisito: su necesidad (repetida en cada uno de sus renglones), su impulsor, el requisito (CTQ) con su medida y unidad, y su objetivo y sus límites inferior y superior cuando apliquen; StatLab calcula la **tolerancia** entre los límites. Dibuja el árbol de izquierda a derecha, de la necesidad a los impulsores y a las CTQ, para que el equipo y el patrocinador lo lean de un vistazo. Cuando el proyecto ya tiene una [voz del cliente](learn:voice-of-the-customer), un árbol CTQ nuevo empieza con la necesidad y la CTQ de cada una de sus voces. La CTQ en la que trabajará el proyecto suele volverse la métrica principal del acta, y sus límites, la especificación de los análisis de capacidad en Medir.

## Ejemplo: soportes que deben entrar a la primera

La [voz del cliente](learn:voice-of-the-customer) de una planta de soportes pone "entra a la primera" como la necesidad principal. El equipo construye el árbol con un supervisor de ensamble del cliente:

| Necesidad | Impulsor | CTQ | Objetivo y límites |
| --- | --- | --- | --- |
| Entra a la primera | Barrenos donde los pone el plano | Posición verdadera del barreno | 0 mm, máximo 0.20 mm |
| | Barrenos del tamaño correcto | Diámetro del barreno | 6.50 mm, de 6.45 a 6.60 mm |
| | El soporte asienta plano | Planicidad de la cara de montaje | máximo 0.30 mm |
| | La pintura no tapa los barrenos | Espesor de película en el borde del barreno | 60 a 90 µm |

El supervisor señala que en el primer borrador del equipo faltaba el impulsor de la pintura: una capa gruesa en el borde del barreno hace que un barreno correcto quede chico para el tornillo. Ese es el tipo de impulsor que se pierde cuando el árbol se construye sin el cliente.

Los datos del equipo muestran que la posición verdadera del barreno es la más débil: el 6% de los soportes pasa de 0.20 mm. El acta toma como métrica principal el **porcentaje de soportes con posición verdadera del barreno mayor a 0.20 mm**.

## Errores comunes

- **CTQ sin límites.** "Posición del barreno" es una característica; "0.20 mm como máximo" la vuelve un requisito.
- **Límites del proceso en lugar del cliente.** Si el límite es lo que el proceso ya hace, el árbol no aporta nada.
- **Demasiados niveles.** Si una rama necesita cinco niveles, probablemente mezcla necesidades; divídela.
- **Soluciones como impulsores.** "Usar un dado nuevo" no es un impulsor de que entre; "posición del barreno" sí.
- **Construirlo sin el cliente.** Una revisión corta con quien usa el producto encuentra el impulsor que falta.

## Comprueba lo aprendido

1. *¿"El soporte está plano" es una necesidad, un impulsor o una CTQ?* Un impulsor. La CTQ es "planicidad de la cara de montaje, 0.30 mm como máximo".
2. *¿De dónde salen los límites de una CTQ?* Del cliente: su plano, su especificación o un acuerdo.
3. *¿Qué toma el proyecto del árbol, normalmente?* Su métrica principal: la CTQ que más necesita mejorar.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre un árbol CTQ y un árbol CT?

Un árbol CTQ va de la necesidad del cliente a los requisitos de calidad. Un [árbol CT](learn:ct-tree) (crítico para) va de una salida del proyecto o del negocio a todo lo que la impulsa, incluidos el costo y la entrega, y suele servir para encontrar qué entradas del proceso estudiar.

### ¿Cuántas CTQ debe tener un proyecto?

Una CTQ principal como métrica del proyecto, y quizá una o dos más como métricas de resguardo. El árbol puede tener más; el proyecto elige entre ellas.

### ¿Una CTQ puede ser de sí o no?

Sí, como "aprueba la prueba de adherencia de corte cuadriculado". Las características medidas son mejores cuando se puede, porque muestran qué tan cerca está una pieza de fallar.
