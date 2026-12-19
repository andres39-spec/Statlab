---
title: Qué significa el valor p (y qué no), con un ejemplo
description: El valor p es la probabilidad de datos al menos así de extremos si nada hubiera cambiado. Un ejemplo con un proveedor y las malas lecturas.
slug: valor-p
category: hypothesis-tests
tools:
related: hypothesis-testing-explained, confidence-intervals-explained, one-proportion-test, choosing-a-hypothesis-test, how-many-samples
updated: 2026-12-02
---

Un **valor p** es la probabilidad de obtener un resultado al menos tan extremo como el que observaste, **si la hipótesis nula fuera cierta**, es decir, si en realidad nada hubiera cambiado o fuera distinto. Un valor p pequeño quiere decir que tus datos serían raros bajo "no pasa nada", y eso es evidencia en contra de esa suposición. No es la probabilidad de que la hipótesis nula sea cierta, y no dice nada de qué tan grande o importante es un efecto. Esas dos malas lecturas causan casi todos los problemas con los valores p en los reportes de ingeniería.

## En palabras sencillas

Supón que un proveedor promete que a lo mucho 1 clip de cada 100 sale malo, y tu muestra de 200 tiene 6 malos. ¿El proveedor está mal, o tu muestra solo tuvo mala suerte? Un valor p responde esto: es la probabilidad de un resultado al menos tan sorprendente como el tuyo si nada estuviera mal, aquí si la promesa del proveedor fuera cierta. Una probabilidad pequeña significa que tu resultado sería raro si la promesa se cumpliera, lo que es una razón para dudar de ella. No es la probabilidad de que la promesa sea cierta, y no dice qué tan grande es el problema.

## Un ejemplo resuelto: ¿es creíble el 1% del proveedor?

Un proveedor afirma que a lo más el 1% de sus clips moldeados sale defectuoso. La inspección de recibo revisa una muestra aleatoria de 200 clips de un lote y encuentra 6 defectuosos. Si la tasa real fuera 1%, esperarías 200 × 0.01 = 2 defectuosos. Seis son más, pero las muestras varían. ¿Es sorprendente encontrar 6?

La hipótesis nula es H₀: la tasa de defectos es 1%. La alternativa es que es mayor (de una cola, porque un lote mejor de lo prometido no es problema). Bajo H₀, el número de defectuosos en 200 piezas sigue una distribución binomial con n = 200 y p = 0.01:

```chart
{"type": "bar", "title": "Defectuosos en una muestra de 200 si la tasa real es 1%", "categories": ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"], "values": [0.134, 0.2707, 0.272, 0.1814, 0.0902, 0.0357, 0.0117, 0.0033, 0.0008, 0.0002], "yLabel": "Probabilidad"}
```

El valor p es la altura total de las barras de 6 en adelante, los resultados al menos tan extremos como el observado:

```formula
p = P(X ≥ 6 | n = 200, p = 0.01) = 1 − P(X ≤ 5) = 0.0160
```

En la [supercalculadora](learn:super-calculator), `1 - BINOMCDF(5, 200, 0.01)` da 0.0160229069092.

**Qué significa:** si la tasa del proveedor de verdad fuera 1%, una muestra de 200 con 6 o más defectuosos saldría solo cerca del 1.6% de las veces. O el lote es peor de lo que se afirma, o la inspección sacó una muestra inusual. Con α = 0.05, rechazas H₀ y concluyes que la tasa está arriba de 1%.

**Qué no significa:** no quiere decir que haya un 1.6% de probabilidad de que el proveedor tenga razón, y no te dice la tasa real. Para eso, estímala: la tasa de la muestra es 6/200 = 3.0%, y un [intervalo de confianza](learn:confidence-intervals-explained) de Wilson de 95% va de 1.38% a 6.39%. Ese intervalo, no el valor p, es lo que pondrías en la queja al proveedor.

## Qué tan frágil es el umbral

Mira lo que cambia un solo clip:

| Defectuosos encontrados | Valor p P(X ≥ k) | Con α = 0.05 |
| --- | --- | --- |
| 4 | 0.1420 | No significativo |
| 5 | 0.0517 | No significativo |
| 6 | 0.0160 | Significativo |
| 7 | 0.0043 | Significativo |

Cinco defectuosos dan p = 0.0517 y seis dan p = 0.0160. La evidencia cambia poco a poco, pero un corte rígido en 0.05 la convierte en un interruptor de sí o no. Trata p = 0.0517 y p = 0.0490 como prácticamente la misma evidencia, y lee los valores p como una escala: alrededor de 0.05, algo de evidencia; alrededor de 0.01, bastante fuerte; abajo de 0.001, muy fuerte, siempre que se cumplan los supuestos.

## Cinco malas lecturas comunes

1. **"p es la probabilidad de que H₀ sea cierta."** No. El valor p se calcula suponiendo que H₀ es cierta. La probabilidad de que H₀ sea cierta depende además de qué tan creíble era antes de los datos, algo que la prueba no usa.
2. **"p es la probabilidad de que el resultado se deba al azar."** El mismo error con otras palabras. El valor p es la probabilidad de los datos (o algo más extremo) dado el azar solo, no la probabilidad del azar dados los datos.
3. **"Un valor p pequeño significa un efecto grande."** No. Con suficientes datos, un efecto trivial da un valor p diminuto. La [guía de pruebas de hipótesis](learn:hypothesis-testing-explained) muestra una diferencia de 0.05 g en el peso de llenado con p = 0.00086.
4. **"p > 0.05 significa que no hay efecto."** Quiere decir que los datos no lo mostraron. Con muestras chicas, muchas veces no se detectan efectos reales. Revisa el intervalo de confianza: si incluye tanto el cero como diferencias que importan, el estudio no fue suficientemente grande para decidir.
5. **"1 − p es la probabilidad de que el resultado se repita."** No. Aunque el efecto sea real, un estudio repetido bien puede no llegar a la significancia si su potencia es modesta.

## De dónde sale el valor p

Toda prueba sigue el mismo patrón:

1. Supón H₀ y obtén la distribución del estadístico de prueba bajo ella: conteos binomiales en el ejemplo de arriba, la distribución t para una [prueba t de 1 muestra](learn:one-sample-t-test), chi-cuadrada para una [tabulación cruzada](learn:cross-tabulation-chi-square).
2. Calcula el estadístico con tus datos.
3. Suma la probabilidad de todos los resultados al menos así de extremos, en la dirección o direcciones que le importan a H₁.

En una prueba de dos colas, "extremo" quiere decir lejos de H₀ en cualquier dirección, así que el valor p suma las dos colas. La [prueba de 1 proporción](learn:one-proportion-test) es la prueba estándar para una tasa de defectos como la del ejemplo.

## Muchas pruebas, muchas falsas alarmas

Cada prueba con α = 0.05 tiene un 5% de probabilidad de dar una falsa alarma cuando no pasa nada. Si corres varias, las probabilidades se acumulan. Una inspección de primera pieza que compara 20 características independientes con sus nominales, todas de verdad en el nominal, da al menos un resultado "significativo" con probabilidad:

```formula
1 − 0.95²⁰ = 0.64
```

Es un 64% de probabilidad de perseguir al menos una falsa alarma. Remedios:

- Decide por adelantado qué pocas comparaciones importan y prueba solo esas.
- Usa un umbral más estricto por prueba. El más sencillo es la corrección de Bonferroni, α dividida entre el número de pruebas: 0.05 / 20 = 0.0025.
- Trata un resultado sorprendente de una búsqueda amplia como una pista que hay que confirmar con datos nuevos, no como una conclusión.

El mismo problema se esconde en "probar varias pruebas hasta que una funcione", en partir los datos por turno, línea y mes hasta que aparezca una diferencia, y en dejar de juntar datos en cuanto p baja de 0.05.

## Cómo reportar un valor p

- Da el valor exacto (p = 0.016), no solo "p < 0.05", y di qué prueba y qué dirección usaste.
- Da el efecto y su intervalo de confianza: "la tasa de defectos fue 3.0% (IC de 95% de 1.4% a 6.4%), arriba del 1% declarado (prueba binomial de una cola, p = 0.016)".
- Menciona el tamaño de muestra y cómo se tomó la muestra.
- Di qué supuestos revisaste, como la independencia y una muestra aleatoria.

## Preguntas frecuentes

### ¿Un p = 0.06 es un resultado fallido?

No. Es evidencia moderada, un poco más débil que p = 0.04. Si conviene actuar depende del costo de actuar por una falsa alarma frente al costo de no detectar un cambio real. Muchas veces la decisión correcta es juntar más datos; ve [cuántas muestras](learn:how-many-samples).

### ¿Por qué cambió mi valor p cuando agregué más datos?

El valor p depende del tamaño de muestra. Con más datos, el mismo efecto da un valor p más chico, y un efecto debido al azar tiende a desvanecerse. Por eso el tamaño de muestra debe fijarse por adelantado y no ajustarse mientras miras el valor p.

### ¿Uso un valor p de una cola o de dos?

De dos colas, a menos que una diferencia en una dirección sea imposible o de verdad no importe para la decisión, y lo decidas antes de ver los datos. En el ejemplo del proveedor, solo importa un lote peor, así que una cola está justificada. Ve [qué prueba de hipótesis usar](learn:choosing-a-hypothesis-test).

### ¿Un valor p puede ser exactamente cero?

En realidad no. Los valores muy chicos se muestran redondeados, muchas veces como 0.000 o como un límite del tipo p < 0.001. Repórtalos como p < 0.001, no como p = 0.
