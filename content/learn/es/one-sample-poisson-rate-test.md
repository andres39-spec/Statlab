---
title: Prueba de tasa de Poisson de 1 muestra: defectos por unidad
description: Cómo probar una tasa de defectos por área, hora o unidad contra un objetivo con la prueba exacta de Poisson, su intervalo y un ejemplo de pintura.
slug: prueba-de-tasa-de-poisson-de-1-muestra
category: basic-statistics
tools: stat.basic.one-poisson
related: two-sample-poisson-rate-test, poisson-goodness-of-fit-test, c-chart, u-chart, one-proportion-test, confidence-intervals-explained
updated: 2026-12-02
---

La **prueba de tasa de Poisson de 1 muestra** revisa si una tasa de eventos por unidad de exposición, como defectos por metro cuadrado, paros por 1,000 horas o errores por lote, difiere de un objetivo. Trata el conteo total como una variable de Poisson y calcula el valor p de forma exacta con la distribución de Poisson. Su intervalo de confianza para la tasa sale de la distribución chi-cuadrada.

## En palabras sencillas

Algunos problemas se cuentan por cantidad de producto o de tiempo, como poros por cada 100 metros cuadrados de acero recubierto o fallas por cada 1,000 horas. Esta prueba revisa si una tasa así difiere de un objetivo. Calcula con exactitud qué tan probable sería tu cuenta total si la tasa en verdad fuera el objetivo, y da el rango de tasas que encajan con tus datos.

## Cuándo usarla

- Cuentas eventos que pueden ocurrir cualquier número de veces en un tramo de tiempo, longitud, área o volumen: poros en un recubrimiento, fallas en un rollo de tela, paros no programados en una línea.
- Quieres comparar esa tasa con un requisito o con un valor histórico.
- Necesitas un intervalo de confianza para una tasa, por ejemplo "0.74 a 1.64 poros por 100 m²".
- Si cada unidad es defectuosa o no (cuando mucho un evento por unidad), usa la [prueba de 1 proporción](learn:one-proportion-test). Para seguir una tasa en el tiempo, usa una [gráfica U](learn:u-chart) o una [gráfica C](learn:c-chart).

## Cómo funciona

Sea x el conteo total observado en una exposición total T (en la unidad que elijas: horas, m², lotes), y λ la tasa real por unidad de exposición. La tasa estimada es λ̂ = x/T.

- H₀: λ = λ₀.
- H₁: λ ≠ λ₀, o λ > λ₀, o λ < λ₀.

Bajo H₀, el conteo X es de Poisson con media μ₀ = λ₀T. La **prueba exacta** suma probabilidades de Poisson:

```formula
valor p (H₁: λ > λ₀) = P(X ≥ x) = 1 − Σ_{k=0}^{x−1} e^(−μ₀) μ₀ᵏ / k!
```

Para H₁: λ < λ₀ el valor p es P(X ≤ x). En una prueba bilateral, una opción común es el doble de la cola más pequeña, con tope en 1.

El **intervalo de confianza exacto** usa la relación entre las distribuciones de Poisson y chi-cuadrada:

```formula
λ_inferior = χ²(α/2, 2x) / (2T)      λ_superior = χ²(1 − α/2, 2x + 2) / (2T)
```

Supuestos: los eventos ocurren de forma independiente entre sí, con una tasa constante durante la exposición. Los cúmulos de eventos (un mismo punto malo que causa varios defectos) rompen el supuesto; la [prueba de bondad de ajuste para Poisson](learn:poisson-goodness-of-fit-test) puede revisarlo.

## Ejemplo

Una línea de pintura en continuo recubre lámina de acero para paneles de electrodomésticos. El requisito del cliente es de cuando mucho 0.8 poros por 100 m². Después de cambiar de primario, un inspector revisa 12 rollos, 200 m² de cada uno (2,400 m² en total, así que T = 24 unidades de 100 m²), y encuentra 27 poros:

| Rollo | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Poros en 200 m² | 4 | 1 | 3 | 4 | 2 | 2 | 3 | 2 | 1 | 2 | 1 | 2 |

```chart
{"type": "bar", "title": "Poros encontrados en 200 m² de cada rollo", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"], "values": [4, 1, 3, 4, 2, 2, 3, 2, 1, 2, 1, 2], "yLabel": "Poros"}
```

La tasa estimada es λ̂ = 27/24 = 1.125 poros por 100 m², arriba del requisito de 0.8. ¿Es evidencia de que el nuevo primario no cumple? Prueba H₀: λ = 0.8 contra H₁: λ > 0.8, α = 0.05.

- Conteo esperado bajo H₀: μ₀ = 0.8 × 24 = 19.2.
- Valor p exacto: P(X ≥ 27 | μ = 19.2) = 0.054.
- Cota inferior unilateral de 95%: χ²(0.05, 54)/(2 × 24) = 0.794 poros por 100 m².
- IC bilateral de 95%: χ²(0.025, 54)/48 = 0.741 a χ²(0.975, 56)/48 = 1.637 poros por 100 m².

Una aproximación normal, z = (27 − 19.2)/√19.2 = 1.78, daría p = 0.038 y la decisión contraria al nivel de 5%.

## Cómo interpretar los resultados

### En palabras sencillas

Los 12 rollos tuvieron 27 poros en 2,400 metros cuadrados, cerca de 1.1 por cada 100 metros cuadrados, arriba del requisito de 0.8. Si la tasa en verdad fuera 0.8, una cuenta así de alta aparecería unas 5 veces de cada 100: ese es el valor p, la probabilidad de tantos poros si el requisito se cumpliera. Queda justo arriba del umbral usual de 5 de cada 100, así que los datos sugieren, pero no demuestran, que el nuevo primario no cumple el requisito. No lo leas como "el primario está bien": la mejor estimación es cerca de 40% demasiado alta, y la tasa verdadera podría llegar a 1.6. Revisa más rollos y compara con la tasa del primario anterior.

### Los detalles

- **El valor p exacto** de 0.054 está apenas arriba de 0.05. Los datos sugieren que la tasa es mayor que 0.8, pero no lo demuestran al nivel de 5%. La cota inferior de 0.794, apenas debajo de 0.8, dice lo mismo.
- **No lo leas como "el primario está bien".** La mejor estimación es 1.125, alrededor de 40% arriba del requisito, y el intervalo llega a 1.64. El riesgo está claramente del lado alto.
- **La respuesta práctica es revisar más rollos.** Si el doble de área mostrara la misma tasa (54 poros en 4,800 m²), el valor p exacto sería de alrededor de 0.01. Mientras tanto, compara con la tasa del primario anterior usando la [prueba de tasa de Poisson de 2 muestras](learn:two-sample-poisson-rate-test).
- **Exacta contra aproximada.** Con conteos de alrededor de 20, la aproximación normal todavía puede mover un valor p en el límite de un lado al otro de 0.05. Prefiere la prueba exacta.

## Errores comunes

- **Ignorar la exposición.** 27 poros en 2,400 m² y 27 en 1,200 m² son tasas muy distintas. Reporta siempre juntos el conteo y la exposición.
- **Probar defectos en cúmulos como si fueran de Poisson.** Si un rollo tuviera 15 poros por un solo rodillo contaminado, los eventos no son independientes y la prueba exacta exagera la evidencia.
- **Elegir la unidad de exposición a posteriori.** La unidad (por m², por 100 m²) cambia los números, no la conclusión, pero mantenla igual que en el requisito para evitar confusiones.
- **Usar la aproximación normal con conteos pequeños.** Con menos de unos 10 eventos puede equivocarse mucho. La prueba exacta no cuesta nada extra.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una prueba de tasa de Poisson y una prueba de proporción?

Una prueba de proporción cuenta unidades defectuosas o no, así que cada unidad aporta 0 o 1. Una prueba de tasa de Poisson cuenta eventos, y una unidad o un metro cuadrado puede tener varios. Usa la que corresponda a cómo cuentas.

### ¿Por qué el intervalo de confianza usa la distribución chi-cuadrada?

Porque la probabilidad de que un conteo de Poisson sea cuando mucho x es igual a una probabilidad de cola de una chi-cuadrada con 2x + 2 grados de libertad. Esa identidad da límites exactos sin tanteos.

### ¿La exposición puede ser distinta en cada unidad?

Sí. Solo el conteo total y la exposición total entran en la prueba, así que rollos, bobinas o turnos de distinto tamaño están bien, siempre que la tasa sea la misma en todos.

### ¿Y si observé cero eventos?

La tasa estimada es 0, y la cota superior exacta unilateral de 95% es χ²(0.95, 2)/(2T), que es más o menos 3/T. Por ejemplo, cero paros en 1,000 horas dan una cota superior de unos 3 paros por 1,000 horas.
