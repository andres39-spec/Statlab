---
title: Matriz de deseabilidad de soluciones: calificar y ordenar ideas
description: Cómo una matriz de deseabilidad califica soluciones candidatas en criterios ponderados como impacto, costo, tiempo y riesgo y las ordena por una conveniencia de 0 a 100, con un ejemplo verificado.
slug: matriz-de-deseabilidad-de-soluciones
category: improvement
tools: project.decisions.desirability
related: pugh-matrix, impact-effort-matrix, dmaic-explained, pilot-plan, fmea-explained
updated: 2026-12-23
---

**Una matriz de deseabilidad de soluciones ordena las soluciones candidatas calificando cada una en unos pocos criterios ponderados y combinando las calificaciones en una sola conveniencia.** Los criterios típicos son cuánto reduce el problema la solución, su costo, el tiempo para ponerla en marcha y su riesgo. Los equipos la usan en la fase Mejorar de [DMAIC](learn:dmaic-explained), una vez confirmadas las causas raíz y propuestas varias soluciones, para elegir cuál probar primero y mostrarle al patrocinador por qué.

## En palabras sencillas

Después de que un equipo encuentra por qué ocurre un problema, casi siempre hay varias formas de resolverlo, y no se pueden hacer todas a la vez. La matriz le da a cada idea una calificación del 1 al 5 en unas cuantas preguntas, como cuánto ayudaría, cuánto costaría, cuánto tardaría y qué tan riesgoso es probarla, y algunas preguntas cuentan más que otras. Juntar las calificaciones, cada una contando tanto como importa su pregunta, pone las ideas en orden. Es como elegir un destino de vacaciones calificando cada lugar en precio, clima y tiempo de viaje, con el precio contando más porque el dinero está justo.

## Cuándo usarla

- **Varias soluciones para causas confirmadas**, más de las que el equipo puede hacer a la vez.
- **Cuando los criterios se pueden calificar**, aunque sea a grandes rasgos, en una escala.
- **Para explicar una elección** a un patrocinador o a una revisión de fase: la matriz muestra qué se pesó y cómo.
- **Después de una [matriz de Pugh](learn:pugh-matrix)** que redujo los conceptos burdos a unas pocas opciones reales, o en su lugar cuando las opciones ya se entienden bien.

## Cómo funciona

1. **Haz la lista de soluciones**, cada una ligada a la causa raíz que ataca.
2. **Elige los criterios.** De cuatro a seis bastan: impacto sobre el problema, costo, tiempo para implantarla, riesgo, el esfuerzo para sostenerla, y lo que le importe al negocio, como la seguridad o la aprobación del cliente.
3. **Pondera los criterios**, por ejemplo del 1 al 5, antes de que alguien califique una solución, para que los pesos no se ajusten a favor de una.
4. **Califica cada solución en cada criterio** del 1 al 5, y di hacia dónde apunta cada criterio. En el impacto, una calificación más alta es mejor. En el costo, el tiempo, el riesgo y el esfuerzo para sostenerla, la calificación dice cuánto de eso trae la solución (5 es la más cara, la más lenta, la más riesgosa), así que una calificación más baja es mejor.
5. **Convierte cada calificación en una conveniencia** de 0 en el peor extremo de la escala a 1 en el mejor, y promédialas con los pesos de los criterios. Por 100, eso da a cada solución una conveniencia de 0 a 100, y las soluciones se ordenan por ella.
6. **Elige y planea.** Las mejores soluciones van a un [plan piloto](learn:pilot-plan); una solución con una calificación muy mala en un criterio, como la seguridad, puede quedar fuera sin importar su conveniencia.

```formula
d = (calificación − 1) / 4    cuando más alto es mejor
d = (5 − calificación) / 4    cuando más bajo es mejor
conveniencia = 100 × Σ peso × d / Σ peso
```

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Decisiones › Matriz de deseabilidad de soluciones**. Arriba, cada criterio tiene un peso (en blanco cuenta como 1, y 0 lo deja fuera) y una dirección: el impacto empieza en **Más alto es mejor**, y el costo, el tiempo para implantar, el riesgo y el esfuerzo para sostener en **Más bajo es mejor**, así que una calificación alta ahí significa una solución cara, lenta o riesgosa. Hasta tres criterios propios cuentan en cuanto tienen nombre, con más alto es mejor salvo que lo cambies. Luego agrega una fila por solución con sus calificaciones del 1 al 5; una calificación en blanco, o fuera de 1 a 5, deja ese criterio fuera del promedio de esa solución. StatLab calcula la **conveniencia ponderada** de cada solución, de 0 a 100, con la fórmula de arriba, y su **lugar**, 1 para la más conveniente, con los empates compartiendo el mejor lugar. La matriz es una tabla, sin dibujo. Cuando el proyecto ya tiene una [matriz de Pugh](learn:pugh-matrix), una matriz de deseabilidad nueva empieza con sus conceptos como soluciones. La matriz pertenece a la fase Mejorar, junto a los análisis que confirmaron las causas.

## Ejemplo: escurrimientos de pintura en gabinetes de acero

Una línea de pintura tiene escurrimientos en el 4.2% de los gabinetes. El análisis confirmó dos causas: pintura demasiado delgada en las tardes calurosas, y piezas colgadas de modo que la pintura se junta en los bordes inferiores. El equipo propone cuatro soluciones y acuerda cuatro criterios con sus pesos, con las direcciones de StatLab: en el impacto más alto es mejor, y en el costo, el tiempo y el riesgo más bajo es mejor, cada uno calificado como cuánto de eso trae la solución. El esfuerzo para sostener queda en blanco, así que no cuenta.

| Solución | Impacto (peso 5) | Costo (peso 3) | Tiempo para implantar (peso 2) | Riesgo (peso 4) | Conveniencia ponderada | Lugar |
| --- | --- | --- | --- | --- | --- | --- |
| S1: controlar la viscosidad con un ajuste del mezclador compensado por temperatura | 4 | 1 | 1 | 2 | 83.9 | 1 |
| S2: comprar pistolas de aspersión nuevas | 5 | 4 | 3 | 3 | 62.5 | 4 |
| S3: capacitar a los pintores para aplicar capas más ligeras | 2 | 2 | 2 | 1 | 64.3 | 3 |
| S4: gancho que inclina los gabinetes | 4 | 3 | 3 | 2 | 66.1 | 2 |

```formula
S1 = 100 × (5 × 3/4 + 3 × 4/4 + 2 × 4/4 + 4 × 3/4) / 14 = 100 × 11.75 / 14 = 83.9
S2 = 100 × (5 × 4/4 + 3 × 1/4 + 2 × 2/4 + 4 × 2/4) / 14 = 100 × 8.75 / 14 = 62.5
S3 = 100 × (5 × 1/4 + 3 × 3/4 + 2 × 3/4 + 4 × 4/4) / 14 = 100 × 9 / 14 = 64.3
S4 = 100 × (5 × 3/4 + 3 × 2/4 + 2 × 2/4 + 4 × 3/4) / 14 = 100 × 9.25 / 14 = 66.1
```

```chart
{"type": "bar", "title": "Conveniencia ponderada de las cuatro soluciones, de 100", "categories": ["S1: control de viscosidad", "S4: gancho que inclina", "S3: capacitación", "S2: pistolas nuevas"], "values": [83.9, 66.1, 64.3, 62.5], "yLabel": "Conveniencia ponderada"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Controlar qué tan espesa está la pintura sale muy por delante, con cerca de 84 de 100: debería ayudar mucho, cuesta poco, se puede hacer rápido y tiene poco riesgo. Las otras tres ideas quedan cerca entre sí, entre unos 62 y 66, así que no vale la pena discutir su orden. El equipo debería probar primero el control de la pintura, y después el gancho que inclina, que ataca la segunda causa.

### Los detalles

- **Distancias entre soluciones.** Un paso de la escala en el impacto mueve una conveniencia 100 × 5 × 0.25 / 14 = 8.9, y en el tiempo, el criterio más ligero, 3.6. S1 le saca 17.9 a S4, dos pasos en el impacto. S4, S3 y S2 quedan a no más de 3.6 entre sí, no más de un paso en el criterio más ligero, así que trátalas como empatadas.
- **Causas cubiertas.** S1 ataca la pintura delgada; S4 la forma de colgar. Elegir solo por el lugar podría dejar una causa sin tocar, así que el equipo planea S1 y S4 juntas.
- **Sensibilidad.** Con pesos iguales las conveniencias son 87.5, 56.3, 68.8 y 62.5: S1 sigue adelante, así que la elección no depende de los pesos.
- **Siguiente paso.** Un [plan piloto](learn:pilot-plan) prueba S1 y S4 durante dos semanas contra la base de 4.2%.

## Errores comunes

- **Direcciones equivocadas.** Si el costo se califica como cuánto cuesta una solución pero se marca más alto es mejor, ganan las soluciones caras. Revisa la dirección de cada criterio antes de calificar.
- **Pesos elegidos después de calificar.** Eso convierte la matriz en una justificación de una elección ya hecha.
- **Falsa precisión.** Conveniencias que difieren por pocos puntos son un empate; decídelas por otras razones.
- **Soluciones sin causa.** Una solución que no ataca una causa confirmada no debería estar en la lista.
- **Ignorar un descalificador.** Una solución que falla en seguridad o en un requisito del cliente queda fuera, sin importar su conveniencia.

## Comprueba lo aprendido

1. El costo es más bajo es mejor, y una solución es la más barata de la lista. ¿Qué debe calificar en costo? *1: la calificación dice cuánto cuesta, y StatLab convierte el 1 en la mejor conveniencia.*
2. S3 y S4 difieren por 1.8. ¿Cuál va primero? *Están empatadas; elige por otras razones, como qué causa ataca cada una.*
3. Una solución califica el mejor extremo de la escala en todos los criterios. ¿Cuál es su conveniencia ponderada? *100, sin importar los pesos; una en el peor extremo en todos los criterios da 0.*

## Preguntas frecuentes

### ¿En qué se diferencia de una matriz de Pugh?

Una [matriz de Pugh](learn:pugh-matrix) compara conceptos con una referencia como mejor, igual o peor. Una matriz de deseabilidad califica cada solución en una escala numérica y combina las calificaciones con sus pesos. La de Pugh sirve para conceptos burdos; la de deseabilidad para soluciones ya bien definidas.

### ¿Qué escala debo usar?

Del 1 al 5 es fácil de acordar, y es la escala que toma la matriz de StatLab: una calificación fuera de ella queda fuera. Algunos equipos en papel usan 1, 3 y 9 para separar las opciones fuertes. Elijas la que elijas, usa la misma en todos los criterios.

### ¿Puedo combinarla con una gráfica de impacto y esfuerzo?

Sí. Una [matriz de impacto vs. esfuerzo](learn:impact-effort-matrix) es una forma visual y rápida de ordenar muchas ideas; la matriz de deseabilidad luego ordena las pocas que sobreviven.

### ¿Quién fija los pesos?

El patrocinador y el equipo juntos, antes de calificar. Regístralos con la matriz para que la revisión de fase los vea.
