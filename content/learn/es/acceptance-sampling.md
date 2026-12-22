---
title: Muestreo de aceptación: planes y curva OC, con un ejemplo
description: Cómo funciona un plan de muestreo simple por atributos, cómo calcular su curva OC con la distribución binomial y cómo elegir n y c para un NCA y un NCR dados.
slug: muestreo-de-aceptacion
category: quality-tools
tools: stat.quality.acceptance-sampling
related: probability-distributions, p-chart, one-proportion-test, control-plan, acceptance-control-chart
updated: 2026-12-02
---

El **muestreo de aceptación** decide si se acepta o se rechaza un lote inspeccionando una muestra. El diseño más simple y más común es un **plan de muestreo simple por atributos**: toma n artículos al azar, cuenta los defectuosos y acepta el lote si hay c o menos. La **curva característica de operación (curva OC)** del plan muestra qué tan probable es aceptar un lote para cada fracción defectuosa posible, y es la única forma honesta de juzgar lo que hace un plan.

## En palabras sencillas

Cuando llega una entrega de miles de piezas, revisarlas todas cuesta demasiado, así que revisas unas cuantas y decides sobre todo el lote a partir de ellas. Un plan de muestreo dice cuántas revisar y cuántas malas puedes encontrar antes de rechazar el lote: por ejemplo, revisa 50 y acepta el lote si a lo más 1 está mala. Ningún plan es perfecto, porque una muestra pequeña puede tener buena o mala suerte. La curva del plan muestra, para cada porcentaje de piezas malas que podría tener un lote, qué tan seguido lo acepta el plan, así ves qué protección estás comprando de verdad.

## Cuándo usarlo

- Recibes lotes de un proveedor y no tienes datos de su proceso, así que necesitas una regla de decisión en la inspección de recibo.
- La inspección es destructiva, lenta o cara, así que revisar cada artículo no es práctico.
- Quieres saber contra qué protege realmente un plan heredado ("toma 50, acepta con 1").

El muestreo clasifica lotes; no los mejora. Donde puedas, controla el proceso que hace las piezas, por ejemplo con una [gráfica P](learn:p-chart), y usa el muestreo como verificación.

## Cómo funciona

Si un lote tiene una fracción defectuosa p y la muestra es una parte pequeña del lote (como regla práctica, menos del 10%), el número de defectuosos D en una muestra de n sigue una distribución binomial. La probabilidad de aceptar el lote es la probabilidad de encontrar c o menos:

```formula
Pa(p) = Σ (d = 0 a c) C(n, d) pᵈ (1 − p)ⁿ⁻ᵈ
```

Graficar Pa contra p da la curva OC. Dos puntos de la curva describen el plan:

- **NCA (nivel de calidad aceptable, AQL en inglés):** una fracción defectuosa que el productor considera buena. El plan debe aceptar esos lotes casi siempre. El **riesgo del productor** α = 1 − Pa(NCA) es la probabilidad de rechazar un lote bueno; 5% es un objetivo común.
- **NCR (nivel de calidad rechazable, también llamado LTPD):** una fracción defectuosa que el cliente considera mala. El plan debe rechazar esos lotes casi siempre. El **riesgo del consumidor** β = Pa(NCR) es la probabilidad de aceptar un lote malo; 10% es un objetivo común.

Para diseñar un plan, elige NCA, NCR, α y β; luego busca, para cada c, la n más pequeña que mantiene Pa(NCR) ≤ β, y quédate con el primer plan que además cumpla Pa(NCA) ≥ 1 − α.

Cuando los lotes rechazados se inspeccionan al 100% y los defectuosos se reemplazan, la **calidad promedio de salida** es aproximadamente p × Pa(p) × (N − n)/N para un tamaño de lote N. Su máximo sobre p, el **límite de calidad promedio de salida (AOQL)**, es la peor calidad promedio de largo plazo que sale de la inspección.

Normas publicadas como la ISO 2859-1 clasifican los planes por NCA y tamaño de lote. Sin importar de dónde venga un plan, calcula su curva OC para ver lo que realmente hace.

## Ejemplo

Una planta recibe conectores moldeados en lotes de 2,000. El procedimiento de recibo, heredado de un producto anterior, dice: inspecciona 50 conectores y acepta el lote si hay a lo más 1 defectuoso (n = 50, c = 1). El ingeniero de calidad quiere que los lotes con 1% de defectuosos se acepten al menos el 95% de las veces y que los lotes con 5% se acepten no más del 10% de las veces.

Para p = 1%, el plan acepta con probabilidad

```formula
Pa(0.01) = 0.99⁵⁰ + 50 × 0.01 × 0.99⁴⁹ = 0.6050 + 0.3056 = 0.9106
```

El mismo cálculo para varios valores de p da la curva OC. Al buscar el plan más pequeño que cumple ambos objetivos se obtiene n = 132, c = 3. (Con c = 0, 1 o 2, cualquier muestra lo bastante grande para proteger contra lotes con 5% rechaza demasiados lotes con 1%).

| Fracción defectuosa del lote | Pa, n = 50, c = 1 | Pa, n = 132, c = 3 |
| --- | --- | --- |
| 0.5% | 0.974 | 0.996 |
| 1% | 0.911 | 0.956 |
| 2% | 0.736 | 0.728 |
| 3% | 0.555 | 0.438 |
| 5% | 0.279 | 0.099 |
| 8% | 0.083 | 0.005 |
| 10% | 0.034 | 0.001 |

```chart
{"type": "lines", "title": "Curvas OC de dos planes de muestreo simple", "x": ["0%", "1%", "2%", "3%", "4%", "5%", "6%", "7%", "8%", "9%", "10%"], "series": [{"name": "n = 50, c = 1", "y": [1, 0.911, 0.736, 0.555, 0.4, 0.279, 0.19, 0.126, 0.083, 0.053, 0.034]}, {"name": "n = 132, c = 3", "y": [1, 0.956, 0.728, 0.438, 0.222, 0.099, 0.04, 0.015, 0.005, 0.002, 0.001]}], "xLabel": "Fracción defectuosa del lote", "yLabel": "Probabilidad de aceptación"}
```

## Cómo interpretar los resultados

### En palabras sencillas

El plan anterior, revisar 50 y permitir 1 pieza mala, no cumple ninguna de las dos metas: rechaza unos 9 de cada 100 lotes que solo tienen 1% de malas y deja pasar unos 28 de cada 100 lotes con 5% de malas. El plan nuevo revisa 132 piezas y permite 3 malas. Acepta unos 96 de cada 100 lotes con 1% de malas y solo unos 10 de cada 100 con 5%, así que cumple las dos metas. El precio es revisar más del doble de conectores en cada lote.

### Los detalles

- **El plan anterior no cumple ningún objetivo.** Rechaza el 8.9% de los lotes que solo tienen 1% de defectuosos, lo que molesta al proveedor, y acepta el 27.9% de los lotes con 5%, lo que deja pasar lotes malos.
- **El plan nuevo cumple ambos.** n = 132, c = 3 acepta el 95.6% de los lotes con 1% (α = 4.4%) y el 9.9% de los lotes con 5% (β = 9.9%).
- **Una curva más inclinada discrimina mejor.** Los dos planes aceptan los lotes con 2% cerca del 73% de las veces, pero la curva nueva cae mucho más rápido a partir de ahí. El punto donde Pa = 0.5 pasa de 3.3% a 2.8% de defectuosos.
- **Calidad promedio de salida.** Si los lotes rechazados se seleccionan, el AOQL es de unos 1.63% para el plan anterior (con unos 3.2% de entrada) y de unos 1.37% para el nuevo (con unos 2.2% de entrada). En promedio, no sale de la inspección más que esa fracción de defectuosos.
- **El costo es la inspección.** El plan nuevo inspecciona 132 conectores por lote en lugar de 50. Si vale la pena depende de cuánto cuesta un lote malo más adelante.

## Errores comunes

- **Elegir un plan solo por su tamaño de muestra.** "Revisamos 50" no dice nada sobre la protección. Mira siempre la curva OC.
- **Creer que el NCA es una meta de calidad.** Un NCA de 1% significa que el plan suele aceptar lotes con 1% de defectuosos. No es un permiso para embarcar 1% de defectuosos, y no dice nada sobre lotes mejores o peores.
- **Muestrear sin aleatoriedad.** Tomar la capa de arriba de una caja, o las primeras piezas fabricadas, rompe el modelo binomial. Toma la muestra de todo el lote.
- **Usar la binomial cuando la muestra es una parte grande del lote.** Cuando n es más de un 10% de N, usa la distribución hipergeométrica, que da una curva un poco más inclinada.
- **Tomar la aceptación como prueba de calidad.** Un lote que pasa puede contener defectuosos. Incluso el plan nuevo acepta cerca del 44% de los lotes con 3% de defectuosos.

## Preguntas frecuentes

### ¿Qué es una curva OC?

La curva característica de operación de un plan de muestreo: la probabilidad de aceptar un lote graficada contra la fracción defectuosa del lote. Muestra qué tan bien separa el plan los lotes buenos de los malos.

### ¿Qué diferencia hay entre el NCA y el NCR (LTPD)?

El NCA es el nivel de calidad que el plan debe aceptar casi siempre; el riesgo de rechazarlo es el riesgo del productor. El NCR, o LTPD, es el nivel de calidad que el plan debe rechazar casi siempre; el riesgo de aceptarlo es el riesgo del consumidor.

### ¿Cómo calculo la probabilidad de aceptación?

Suma las probabilidades binomiales de encontrar 0, 1, …, c defectuosos en una muestra de n cuando la fracción defectuosa del lote es p. Una calculadora con la función de distribución acumulada binomial, como la herramienta de [distribuciones de probabilidad](learn:probability-distributions), la da directamente: Pa = binomial acumulada en c con n ensayos y probabilidad p.

### ¿Un plan con c = 0 siempre es mejor?

No. Un plan de aceptación cero rechaza el lote al primer defectuoso, lo que suena estricto, pero su curva OC cae de forma gradual. En el ejemplo, el plan con c = 0 que protege contra lotes con 5% (n = 45) acepta solo el 64% de los lotes con 1% de defectuosos.
