---
title: Plan de recolección de datos: qué medir, cómo, cada cuándo y quién
description: Cómo escribir un plan de recolección de datos con definiciones operativas, muestreo, estratificación y responsables, para que los datos respondan la pregunta.
slug: plan-de-recoleccion-de-datos
category: improvement
tools: project.maps.data-collection
related: process-map, measurement-system-analysis-explained, dmaic-explained, pareto-chart, multi-vari-chart, control-plan
updated: 2026-12-23
---

**Un plan de recolección de datos dice, antes de que alguien junte un solo número, qué se va a medir, para qué, exactamente cómo (su definición operativa), con qué instrumento, cuántos y cada cuándo, qué otros datos se anotarán junto a cada valor, quién los junta y dónde se guardan.** Se escribe en la fase Medir de [DMAIC](learn:dmaic-explained), después del [mapa de proceso](learn:process-map) y antes de la línea base, y es la diferencia entre datos que responden la pregunta del proyecto y una hoja de cálculo que nadie puede usar.

## En palabras sencillas

Juntar datos cuesta, y los datos juntados sin cuidado no se pueden arreglar después. Un plan de recolección de datos decide todo de antemano: qué medición responde la pregunta, cómo tomarla exactamente para que dos personas obtengan el mismo número, cuántas tomar y cuándo, y qué más anotar junto a cada valor, como el turno, la máquina o el lote, para que después el equipo pueda ver si alguno de ellos hace la diferencia. Es como planear un diario del clima: si no anotas la hora de cada lectura, después no puedes saber si las tardes son más calurosas.

## Cuándo usarlo

- En Medir, antes de la línea base.
- Antes de cualquier estudio que dure más de un día o involucre a más de una persona.
- Cuando los datos que ya existían resultaron incompletos o inconsistentes.
- Para planear los datos de un piloto, de modo que se puedan comparar con la línea base.

## Cómo funciona

Para cada medida, escribe:

1. **Qué y para qué.** La medida y la pregunta que responde: "tasa de fugas por cabezal de engargolado, para ver si un cabezal causa la mayoría de las fugas".
2. **Definición operativa.** Exactamente cómo se mide, para que cualquiera obtenga el mismo resultado: el instrumento, el método, las unidades y qué cuenta como defecto.
3. **Sistema de medición.** ¿Se revisó el instrumento? Si no, planea primero un [análisis del sistema de medición](learn:measurement-system-analysis-explained).
4. **Muestreo.** Cuántos, cada cuándo y cómo se eligen (todas las piezas, cinco seguidas cada hora, una muestra al azar de la producción del día).
5. **Estratificación.** Los otros datos que se anotan con cada valor: turno, máquina, operador, lote de material, hora. Son los que permiten que los análisis posteriores encuentren la causa.
6. **Quién, dónde y hasta cuándo.** Quién junta los datos, el formato o archivo y las fechas.

## Cómo llenarlo en StatLab

Elige **Proyecto › Mapas › Plan de recolección de datos…**. Escribe la pregunta que responden los datos y cuándo empieza y termina la recolección. Luego agrega un renglón por medida con qué se mide, su definición operacional, su tipo de dato (continuo, un conteo, o un atributo como pasa o no pasa), dónde, el instrumento o método, el tamaño de muestra, cada cuánto, quién lo registra y cómo, y el estado de su sistema de medición (sin revisar, estudio planeado, aceptado, marginal o no aceptable). StatLab cuenta las medidas y las que tienen un sistema de medición aceptado, para que la revisión de Medir vea de inmediato qué datos ya son confiables. Guarda el plan en la fase Medir junto al mapa de proceso, y nombra las columnas de la hoja como lo hace el plan, para que los análisis agregados a la fase (un estudio de gage, una gráfica de línea base) se lean como dijo el plan.

## Ejemplo: la línea base del proyecto de engargolado

El equipo quiere saber si las fugas vienen de uno de los cuatro cabezales de engargolado, de un turno o de un lote de manguera. Su plan:

| Medida | Para qué | Definición | Muestra | Se anota con ella | Quién |
| --- | --- | --- | --- | --- | --- |
| Resultado de la prueba de fuga | Tasa de rechazo base | Pasa o no pasa a 25 bar durante 10 s en el probador de la línea; una caída de presión mayor a 0.2 bar es rechazo | Todas las mangueras durante 10 días | Cabezal, turno, lote de manguera, hora | Registro del probador, automático |
| Diámetro de engargolado | ¿El engargolado es la causa? | Medido entre caras con el calibrador de banco, dos lecturas a 90°, promedio en mm | 5 mangueras seguidas cada hora, ambos turnos, 10 días | Cabezal, turno, lote de manguera, operador | Operadores de engargolado |
| Desgaste del dado | ¿El desgaste explica la deriva? | Abertura del dado medida con pernos calibrados al inicio de cada turno | 2 al día | Número de juego de dados | Ajustador |

El plan del diámetro de engargolado da 5 mangueras × 16 horas × 10 días = **800 lecturas**, suficientes para una gráfica base y para comparar los cuatro cabezales. Antes de empezar, el técnico de calidad hace un estudio del calibrador de banco: el plan lo dice en su línea de "sistema de medición", porque 800 lecturas de un calibrador que no distingue lo bueno de lo malo serían un desperdicio.

## Errores comunes

- **Sin definición operativa.** El "diámetro de engargolado" medido en distintos ángulos por distintas personas da números distintos.
- **No anotar los factores.** Sin el cabezal y el turno en cada valor, los datos no pueden mostrar cuál importa.
- **Juntar lo fácil en lugar de lo que responde la pregunta.**
- **Saltarse la revisión del instrumento.** Revisa el sistema de medición antes de confiar en la línea base.
- **Sin fecha de fin.** Una recolección que nunca termina nunca se analiza.

## Comprueba lo aprendido

1. *Cinco mangueras por hora, 16 horas al día, durante 10 días. ¿Cuántas lecturas?* 800.
2. *¿Por qué anotar el cabezal con cada lectura?* Para que el análisis compare los cabezales y vea si uno causa la mayoría de las fugas.
3. *¿Qué debe pasar antes de la recolección si el instrumento nunca se ha revisado?* Un análisis del sistema de medición.

## Preguntas frecuentes

### ¿Cuántos datos son suficientes?

Los suficientes para responder la pregunta con la precisión que pide la decisión. Para una gráfica base, 20 a 30 subgrupos es un inicio común; para comparar grupos, un cálculo de potencia y tamaño de muestra da un número.

### ¿Podemos usar datos que ya existen?

Muchas veces sí, y es más rápido. Revisa primero que se hayan medido igual todo el tiempo y que se hayan anotado los factores que necesitas.

### ¿Qué es una definición operativa?

Una descripción tan precisa que dos personas que miden la misma pieza obtienen el mismo resultado: el instrumento, el método, la unidad y la regla de decisión.
