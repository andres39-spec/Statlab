---
title: Matriz de deseabilidad de soluciones: calificar y ordenar ideas
description: Cómo una matriz de deseabilidad califica soluciones candidatas en criterios ponderados como efecto, costo, tiempo y riesgo, con un ejemplo y sus totales ponderados verificados.
slug: matriz-de-deseabilidad-de-soluciones
category: improvement
tools: project.decisions.desirability
related: pugh-matrix, impact-effort-matrix, dmaic-explained, pilot-plan, fmea-explained
updated: 2026-12-23
---

**Una matriz de deseabilidad de soluciones ordena las soluciones candidatas calificando cada una en unos pocos criterios ponderados y sumando las calificaciones ponderadas.** Los criterios típicos son cuánto reduce el problema la solución, su costo, el tiempo para ponerla en marcha y su riesgo. Los equipos la usan en la fase Mejorar de [DMAIC](learn:dmaic-explained), una vez confirmadas las causas raíz y propuestas varias soluciones, para elegir cuál probar primero y mostrarle al patrocinador por qué.

## En palabras sencillas

Después de que un equipo encuentra por qué ocurre un problema, casi siempre hay varias formas de resolverlo, y no se pueden hacer todas a la vez. La matriz le da a cada idea una calificación del 1 al 5 en unas cuantas preguntas, como cuánto ayudaría, qué tan barata es, qué tan rápido se puede hacer y qué tan seguro es probarla, y algunas preguntas cuentan más que otras. Sumar las calificaciones pone las ideas en orden. Es como elegir un destino de vacaciones calificando cada lugar en precio, clima y tiempo de viaje, con el precio contando más porque el dinero está justo.

## Cuándo usarla

- **Varias soluciones para causas confirmadas**, más de las que el equipo puede hacer a la vez.
- **Cuando los criterios se pueden calificar**, aunque sea a grandes rasgos, en una escala.
- **Para explicar una elección** a un patrocinador o a una revisión de fase: la matriz muestra qué se pesó y cómo.
- **Después de una [matriz de Pugh](learn:pugh-matrix)** que redujo los conceptos burdos a unas pocas opciones reales, o en su lugar cuando las opciones ya se entienden bien.

## Cómo funciona

1. **Haz la lista de soluciones**, cada una ligada a la causa raíz que ataca.
2. **Elige los criterios.** De cuatro a seis bastan: efecto sobre el problema, costo, tiempo de implementación, riesgo o facilidad, y lo que le importe al negocio, como la seguridad o la aprobación del cliente.
3. **Pondera los criterios**, por ejemplo del 1 al 5, antes de que alguien califique una solución, para que los pesos no se ajusten a favor de una.
4. **Califica cada solución en cada criterio** en una sola escala, como del 1 (malo) al 5 (excelente). Haz que todas las escalas apunten igual: una calificación alta siempre es buena, así que una solución barata califica 5 en costo y una riesgosa califica 1 en riesgo.
5. **Multiplica y suma**: cada calificación por el peso de su criterio, sumado sobre los criterios. Divide entre el mayor total posible para tener un porcentaje si quieres.
6. **Elige y planea.** Las mejores soluciones van a un [plan piloto](learn:pilot-plan); una solución con una calificación muy baja en un criterio, como la seguridad, puede quedar fuera sin importar su total.

```formula
total = Σ peso × calificación
mayor posible = 5 × Σ pesos
```

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Decisiones › Matriz de deseabilidad de soluciones**. Captura los criterios con sus pesos y luego una fila por solución con sus calificaciones; StatLab calcula el total ponderado de cada una y su proporción del mayor posible, y dibuja las soluciones como barras en orden. La matriz pertenece a la fase Mejorar, junto a los análisis que confirmaron las causas.

## Ejemplo: escurrimientos de pintura en gabinetes de acero

Una línea de pintura tiene escurrimientos en el 4.2% de los gabinetes. El análisis confirmó dos causas: pintura demasiado delgada en las tardes calurosas, y piezas colgadas de modo que la pintura se junta en los bordes inferiores. El equipo propone cuatro soluciones y acuerda cuatro criterios con sus pesos:

| Solución | Efecto (peso 5) | Costo (peso 3) | Tiempo (peso 2) | Riesgo (peso 4) | Total | Proporción del mayor |
| --- | --- | --- | --- | --- | --- | --- |
| S1: controlar la viscosidad con un ajuste del mezclador compensado por temperatura | 4 | 5 | 5 | 4 | 61 | 87% |
| S2: comprar pistolas de aspersión nuevas | 5 | 2 | 3 | 3 | 49 | 70% |
| S3: capacitar a los pintores para aplicar capas más ligeras | 2 | 4 | 4 | 5 | 50 | 71% |
| S4: gancho que inclina los gabinetes | 4 | 3 | 3 | 4 | 51 | 73% |

```formula
S1 = 5 × 4 + 3 × 5 + 2 × 5 + 4 × 4 = 20 + 15 + 10 + 16 = 61
S2 = 5 × 5 + 3 × 2 + 2 × 3 + 4 × 3 = 25 + 6 + 6 + 12 = 49
S3 = 5 × 2 + 3 × 4 + 2 × 4 + 4 × 5 = 10 + 12 + 8 + 20 = 50
S4 = 5 × 4 + 3 × 3 + 2 × 3 + 4 × 4 = 20 + 9 + 6 + 16 = 51
mayor posible = 5 × (5 + 3 + 2 + 4) = 70
```

```chart
{"type": "bar", "title": "Totales ponderados de las cuatro soluciones, de 70", "categories": ["S1: control de viscosidad", "S4: gancho que inclina", "S3: capacitación", "S2: pistolas nuevas"], "values": [61, 51, 50, 49], "yLabel": "Total ponderado"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Controlar qué tan espesa está la pintura sale muy por delante, con 61 puntos de 70: debería ayudar mucho, cuesta poco, se puede hacer rápido y tiene poco riesgo. Las otras tres ideas quedan cerca entre sí, alrededor de 50 puntos, así que no vale la pena discutir su orden. El equipo debería probar primero el control de la pintura, y después el gancho que inclina, que ataca la segunda causa.

### Los detalles

- **Distancias entre totales.** S1 le saca 10 puntos a la siguiente solución, más de lo que movería una sola calificación (un cambio de 1 en el efecto mueve el total 5). S4, S3 y S2 quedan a menos de 2 puntos, menos de un paso en cualquier criterio, así que trátalas como empatadas.
- **Causas cubiertas.** S1 ataca la pintura delgada; S4 la forma de colgar. Elegir solo por el total podría dejar una causa sin tocar, así que el equipo planea S1 y S4 juntas.
- **Sensibilidad.** Con pesos iguales los totales son 18, 13, 15 y 14 de 20: S1 sigue adelante, así que la elección no depende de los pesos.
- **Siguiente paso.** Un [plan piloto](learn:pilot-plan) prueba S1 y S4 durante dos semanas contra la base de 4.2%.

## Errores comunes

- **Direcciones mezcladas.** Si un costo alto califica 5, ganan las soluciones caras. Haz que todos los criterios apunten igual.
- **Pesos elegidos después de calificar.** Eso convierte la matriz en una justificación de una elección ya hecha.
- **Falsa precisión.** Totales que difieren por uno o dos puntos son un empate; decídelos por otras razones.
- **Soluciones sin causa.** Una solución que no ataca una causa confirmada no debería estar en la lista.
- **Ignorar un descalificador.** Una solución que falla en seguridad o en un requisito del cliente queda fuera, sin importar su total.

## Pon a prueba lo que aprendiste

1. ¿Por qué una solución barata debe calificar alto en costo? *Para que todos los criterios apunten igual y un total más alto siempre signifique una mejor solución.*
2. S3 y S4 difieren por un punto. ¿Cuál va primero? *Están empatadas; elige por otras razones, como qué causa ataca cada una.*
3. ¿Cuál es el mayor total posible con pesos 5, 3, 2 y 4 en una escala del 1 al 5? *5 × 14 = 70.*

## Preguntas frecuentes

### ¿En qué se diferencia de una matriz de Pugh?

Una [matriz de Pugh](learn:pugh-matrix) compara conceptos con una referencia como mejor, igual o peor. Una matriz de deseabilidad califica cada solución en una escala numérica y suma calificaciones ponderadas. La de Pugh sirve para conceptos burdos; la de deseabilidad para soluciones ya bien definidas.

### ¿Qué escala debo usar?

Del 1 al 5 es fácil de acordar. Algunos equipos usan 1, 3 y 9 para separar las opciones fuertes. Elijas la que elijas, usa la misma en todos los criterios.

### ¿Puedo combinarla con una gráfica de impacto y esfuerzo?

Sí. Una [matriz de impacto vs. esfuerzo](learn:impact-effort-matrix) es una forma visual y rápida de ordenar muchas ideas; la matriz de deseabilidad luego ordena las pocas que sobreviven.

### ¿Quién fija los pesos?

El patrocinador y el equipo juntos, antes de calificar. Regístralos con la matriz para que la revisión de fase los vea.
