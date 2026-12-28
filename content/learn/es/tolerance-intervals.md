---
title: Intervalos de tolerancia: factor k, fórmula y un ejemplo
description: Qué es un intervalo de tolerancia, cómo calcular el factor k normal con el método de Howe, un ejemplo con 20 piezas y cómo difiere de un intervalo de confianza.
slug: intervalos-de-tolerancia
category: quality-tools
tools: stat.quality.tolerance-intervals
related: confidence-intervals-explained, sample-size-for-tolerance-intervals, normality-test, capability-analysis-normal, process-capability-explained
updated: 2026-12-02
---

Un **intervalo de tolerancia** es un rango que contiene al menos una proporción indicada de todos los valores individuales de un proceso, con una confianza indicada. Por ejemplo: "con 95% de confianza, al menos el 99% de las resistencias calefactoras miden entre 47.95 y 52.33 Ω". Responde una pregunta sobre piezas individuales, que es la pregunta que hace una especificación. Es más amplio que el conocido media ± 3s porque toma en cuenta la incertidumbre tanto de la media como de la desviación estándar de la muestra.

## En palabras sencillas

Una especificación trata de piezas individuales, no del promedio: cada resistencia calefactora debe caer dentro de ella. Un intervalo de tolerancia es un rango calculado a partir de una muestra que cubre al menos una proporción fijada de todas las piezas que hace un proceso, como 99 de cada 100, con un grado de certeza fijado. Es más ancho que el usual "promedio más o menos tres distancias típicas", porque una muestra de 20 deja algo de duda tanto sobre el promedio como sobre la dispersión, como un sastre que añade un poco más de tela cuando las medidas se tomaron con prisa.

## Cuándo usarlo

- Quieres demostrar, a partir de una muestra, que casi todas las piezas cumplirán una especificación, por ejemplo en una validación o un reporte de primera pieza.
- Necesitas fijar límites de especificación o de aceptación a partir de datos de un proceso estable y capaz.
- Tienes una muestra pequeña, así que la media y la desviación estándar son inciertas y media ± 3s exageraría lo que sabes.
- Un cliente pide una declaración "95/99": 95% de confianza de que se cubre el 99% de la población.

## Cómo funciona

Supón que los valores vienen de una distribución normal y que el proceso es estable. Con tamaño de muestra n, media x̄ y desviación estándar s, un intervalo de tolerancia bilateral es:

```formula
x̄ ± k₂ s
```

El factor k₂ depende de n, de la proporción P de la población que quieres cubrir y de la confianza γ. Los factores exactos requieren integración numérica. Este artículo usa la **aproximación de Howe**, que es sencilla y muy cercana a la exacta:

```formula
k₂ = √( (n − 1)(1 + 1/n) z² / χ²(1 − γ; n − 1) )
```

Aquí z es el cuantil normal estándar en (1 + P)/2, y χ²(1 − γ; n − 1) es el cuantil inferior 1 − γ de la distribución chi-cuadrada con n − 1 grados de libertad. Para n = 20 la aproximación queda a menos de 0.3% del factor exacto; el [e-Handbook de NIST/SEMATECH](https://www.itl.nist.gov/div898/handbook/prc/section2/prc263.htm) describe este y otros métodos.

k₂ bilateral con la aproximación de Howe:

| n | 95% de confianza, 95% de cobertura | 95% de confianza, 99% de cobertura |
| --- | --- | --- |
| 10 | 3.382 | 4.445 |
| 15 | 2.955 | 3.883 |
| 20 | 2.752 | 3.617 |
| 30 | 2.550 | 3.351 |
| 50 | 2.379 | 3.126 |
| 100 | 2.233 | 2.934 |

Al crecer n, k₂ se acerca al cuantil normal (1.960 para 95% de cobertura, 2.576 para 99%), porque la media y la desviación estándar de la muestra se vuelven exactas.

Un límite **unilateral** (x̄ − k₁s o x̄ + k₁s) usa otro factor, k₁, que viene de la distribución t no central. Úsalo cuando solo existe un límite de especificación, como una resistencia mínima.

## Ejemplo

Un proveedor de resistencias calefactoras debe demostrar que al menos el 99% de sus resistencias caen dentro de la especificación de 47.5 a 52.5 Ω, con 95% de confianza. Un técnico mide 20 resistencias de una corrida de producción estable:

| Resistencia (Ω) | | | | |
| --- | --- | --- | --- | --- |
| 50.3 | 49.6 | 50.8 | 50.1 | 49.2 |
| 50.5 | 51.0 | 49.9 | 50.2 | 49.4 |
| 50.7 | 50.0 | 49.8 | 51.3 | 50.4 |
| 49.7 | 50.6 | 50.1 | 48.9 | 50.3 |

La muestra da x̄ = 50.140 Ω y s = 0.6047 Ω. Una gráfica de probabilidad normal se acerca a una línea recta, y una prueba de Anderson-Darling no muestra evidencia en contra de la normalidad.

Para n = 20, P = 0.99 y γ = 0.95: z = 2.5758 y χ²(0.05; 19) = 10.117, así que

```formula
k₂ = √( 19 × 1.05 × 2.5758² / 10.117 ) = 3.617
```

El intervalo de tolerancia es 50.140 ± 3.617 × 0.6047 = 50.140 ± 2.187, es decir, **de 47.95 a 52.33 Ω**.

Estadísticas › Herramientas de calidad › Intervalos de tolerancia despeja k₂ de forma exacta, con la integral de Odeh, Chou y Owen, en lugar de la aproximación de Howe: imprime k₂ = 3.62099 y el intervalo de 47.9503 a 52.3297 Ω, igual con los dos decimales de arriba.

```chart
{"type": "histogram", "title": "Histograma de la resistencia de las resistencias calefactoras con límites de especificación", "values": [50.3, 49.6, 50.8, 50.1, 49.2, 50.5, 51.0, 49.9, 50.2, 49.4, 50.7, 50.0, 49.8, 51.3, 50.4, 49.7, 50.6, 50.1, 48.9, 50.3], "lsl": 47.5, "usl": 52.5, "xLabel": "Resistencia (Ω)"}
```

Para comparar, con los mismos datos:

| Intervalo | Rango (Ω) | Qué cubre |
| --- | --- | --- |
| Intervalo de confianza del 95% para la media | 49.86 a 50.42 | La media del proceso |
| x̄ ± 3s | 48.33 a 51.95 | Cerca del 99.7% de los valores, si x̄ y s fueran exactos |
| Intervalo de tolerancia 95/95 (k₂ = 2.752) | 48.48 a 51.80 | Al menos el 95% de los valores, con 95% de confianza |
| Intervalo de tolerancia 95/99 (k₂ = 3.617) | 47.95 a 52.33 | Al menos el 99% de los valores, con 95% de confianza |

## Cómo interpretar los resultados

### En palabras sencillas

El rango de 47.95 a 52.33 ohms cubre al menos 99 de cada 100 resistencias, un rango que, construido así, contiene esa proporción en 95 de cada 100 muestras de 20. Queda dentro de la especificación de 47.5 a 52.5 ohms, así que el proveedor puede hacer la afirmación. Lee los dos porcentajes por separado: 99% es la proporción de resistencias cubiertas, 95% es qué tan seguro es el método. El extremo superior queda apenas 0.17 ohms dentro del límite, un margen delgado; con 50 resistencias en vez de 20, el rango se angostaría si la dispersión se mantiene igual.

### Los detalles

- **La declaración se cumple.** El intervalo 95/99, de 47.95 a 52.33 Ω, queda dentro de la especificación de 47.5 a 52.5 Ω. El proveedor puede afirmar con 95% de confianza que al menos el 99% de las resistencias están dentro de especificación.
- **Lee los dos porcentajes por separado.** El 99% es cuánto de la población cubre el intervalo. El 95% es qué tan seguro estás de que de verdad cubre eso. Con otra muestra de 20, el intervalo se movería; cerca de 95 muestras de cada 100 darían intervalos que cubren al menos el 99% del proceso.
- **No lo confundas con el intervalo de confianza de la media.** Ese intervalo (49.86 a 50.42 Ω) es estrecho porque solo ubica el promedio. Las resistencias individuales se dispersan mucho más.
- **Un margen pequeño pide más datos.** El extremo superior queda solo 0.17 Ω dentro del límite. Con 50 resistencias en vez de 20, k₂ baja a 3.126 y el intervalo se estrecharía si s se mantiene.

## Errores comunes

- **Usar media ± 3s con una muestra pequeña.** Con n = 20, subestima el rango necesario para cubrir el 99% de las piezas con confianza. El factor k existe para tomar eso en cuenta.
- **Ignorar la normalidad.** Los factores k normales pueden equivocarse mucho con datos sesgados. Revisa primero con una [prueba de normalidad](learn:normality-test) o una gráfica de probabilidad.
- **Usar datos de un proceso inestable.** Un intervalo de tolerancia predice piezas futuras solo si el proceso sigue igual. Revisa la estabilidad con una gráfica de control.
- **Confundir factores unilaterales y bilaterales.** Un límite unilateral usa k₁, que es menor que k₂ para la misma cobertura y confianza. Usar k₂ para un requisito unilateral es conservador; usar k₁ para uno bilateral es un error.

## Preguntas frecuentes

### ¿Qué diferencia hay entre un intervalo de tolerancia y un intervalo de confianza?

Un [intervalo de confianza](learn:confidence-intervals-explained) estima un parámetro, como la media del proceso. Un intervalo de tolerancia abarca una proporción de los valores individuales. El intervalo de confianza se reduce hacia un punto al crecer la muestra; el intervalo de tolerancia se reduce hacia el rango real que contiene esa proporción de la población.

### ¿Qué significa 95/99?

95% de confianza de que al menos el 99% de la población cae dentro del intervalo. Algunas industrias lo escriben al revés, así que indica siempre cuál número es la confianza y cuál la cobertura.

### ¿Puedo calcular un intervalo de tolerancia sin suponer normalidad?

Sí. Un intervalo de tolerancia no paramétrico usa el valor más pequeño y el más grande de la muestra. Necesita más datos: para afirmar con 95% de confianza que al menos el 95% de los valores están entre el mínimo y el máximo de la muestra se necesitan 93 valores. Una versión unilateral que usa solo el máximo necesita 59 valores.

### ¿Cuántas muestras necesito para un intervalo de tolerancia?

Depende de cuánto margen haya entre el proceso y la especificación. Consulta [tamaño de muestra para intervalos de tolerancia](learn:sample-size-for-tolerance-intervals) para planearlo.
