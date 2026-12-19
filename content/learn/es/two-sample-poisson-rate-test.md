---
title: Prueba de tasa de Poisson de 2 muestras: comparar dos tasas
description: Cómo comparar dos tasas de eventos por hora, área o unidad-mes con la prueba exacta condicional y el intervalo de la razón de tasas, con un ejemplo.
slug: prueba-de-tasa-de-poisson-de-2-muestras
category: basic-statistics
tools: stat.basic.two-poisson
related: one-sample-poisson-rate-test, two-proportions-test, u-chart, warranty-analysis, poisson-regression, hypothesis-testing-explained
updated: 2026-12-02
---

La **prueba de tasa de Poisson de 2 muestras** revisa si dos procesos generan eventos a tasas distintas por unidad de exposición: reclamos de garantía por unidad-mes, defectos por metro cuadrado, paros por 1,000 horas. Como las exposiciones pueden ser distintas, compara tasas, no conteos brutos. La versión exacta se condiciona en el número total de eventos y usa la distribución binomial, así que funciona aun con conteos pequeños.

## En palabras sencillas

Esta prueba compara qué tan seguido ocurren eventos en dos procesos, como reclamos de garantía de dos plantas, cuando cada uno tuvo una exposición distinta, como más bombas o más meses en servicio. Comparar los conteos crudos sería injusto, así como comparar los accidentes de dos conductores dice poco sin saber cuántos kilómetros manejó cada uno. La prueba compara tasas por unidad de exposición y dice si la diferencia es más que azar.

## Cuándo usarla

- Comparar las tasas de falla en campo de dos plantas, dos diseños o dos proveedores, cuando las unidades llevan tiempos totales de servicio distintos.
- Comparar tasas de defectos por área o por longitud entre dos líneas o dos materiales.
- Comparar tasas de descomposturas de dos máquinas con horas de operación distintas.
- Si cada unidad es simplemente buena o defectuosa, usa la [prueba de 2 proporciones](learn:two-proportions-test). Para más de dos grupos o para ajustar por otros factores, la herramienta general es la [regresión de Poisson](learn:poisson-regression).

## Cómo funciona

El grupo 1 tiene x₁ eventos en una exposición T₁ y el grupo 2 tiene x₂ eventos en T₂. Las tasas estimadas son λ̂₁ = x₁/T₁ y λ̂₂ = x₂/T₂.

- H₀: λ₁ = λ₂ (o sea, la razón de tasas λ₁/λ₂ = 1).
- H₁: λ₁ ≠ λ₂, o λ₁ > λ₂, o λ₁ < λ₂.

**Prueba exacta condicional.** Si ambos conteos son de Poisson, entonces, dado el total N = x₁ + x₂, el conteo del grupo 1 es binomial con N ensayos y probabilidad

```formula
π = λ₁T₁ / (λ₁T₁ + λ₂T₂)
```

Bajo H₀ (tasas iguales), π se reduce a π₀ = T₁/(T₁ + T₂), la fracción de la exposición que corresponde al grupo 1. La prueba es entonces una prueba binomial exacta de π = π₀:

```formula
valor p (H₁: λ₁ > λ₂) = P(X₁ ≥ x₁ | N, π₀)
```

En una prueba bilateral, el método que se usa aquí duplica la cola más pequeña (con tope en 1).

**Intervalo para la razón de tasas.** Toma el intervalo exacto (Clopper–Pearson) (π_I, π_S) para π con x₁ de N, y convierte cada límite:

```formula
λ₁/λ₂ = [π / (1 − π)] · (T₂ / T₁)
```

También es común una aproximación normal para la diferencia, z = (λ̂₁ − λ̂₂)/√(x₁/T₁² + x₂/T₂²), cuando ambos conteos son grandes.

Supuestos: dentro de cada grupo, los eventos son independientes y ocurren a una tasa constante durante la exposición.

## Ejemplo

Un fabricante de bombas de agua arma el mismo modelo en dos plantas. El ingeniero de confiabilidad extrae los reclamos de garantía de las unidades vendidas en el último año y suma los meses que cada unidad lleva en servicio:

| Planta | Reclamos | Exposición (unidades-mes) | Tasa por 1,000 unidades-mes |
| --- | --- | --- | --- |
| A | 34 | 38,500 | 0.883 |
| B | 19 | 41,200 | 0.461 |

```chart
{"type": "bar", "title": "Tasa de reclamos de garantía por planta", "categories": ["Planta A", "Planta B"], "values": [0.883, 0.461], "yLabel": "Reclamos por 1,000 unidades-mes"}
```

La tasa de la planta A es 1.91 veces la de la planta B. Prueba H₀: λ_A = λ_B, bilateral, α = 0.05, midiendo la exposición en miles de unidades-mes:

- Reclamos totales: N = 34 + 19 = 53.
- Fracción de la exposición de la planta A: π₀ = 38.5/(38.5 + 41.2) = 0.4831, así que bajo H₀ la planta A debería tener unos 53 × 0.4831 = 25.6 de los reclamos.
- Cola superior: P(X ≥ 34 | N = 53, π₀) = 0.0147.
- Valor p exacto bilateral: 2 × 0.0147 = 0.029.
- Intervalo exacto de 95% para π: 0.498 a 0.769, que se convierte en un intervalo para la razón de tasas de 1.06 a 3.55.

La aproximación normal para la diferencia da z = 2.28 y p = 0.022, cerca del resultado exacto porque ambos conteos son razonablemente grandes.

## Cómo interpretar los resultados

### En palabras sencillas

Las bombas de la Planta A generan reclamos de garantía a 1.9 veces la tasa de la Planta B por mes en servicio. El valor p, la probabilidad de una diferencia así de grande si ambas plantas tuvieran en realidad la misma tasa, es 0.029, así que los datos dan buenas razones para concluir que las bombas de la Planta A fallan más seguido en campo. El tamaño es incierto: la tasa de la Planta A probablemente está entre 1.06 y 3.55 veces la de la Planta B. A las tasas observadas, 10,000 bombas en servicio por un año traerían unos 50 reclamos extra de la fabricación de la Planta A. Desglosa los reclamos por tipo de falla y mes de fabricación para encontrar la causa.

### Los detalles

- **El valor p** de 0.029 está debajo de 0.05: las bombas de la planta A fallan en campo a una tasa mayor que las de la planta B.
- **El intervalo de la razón** dice que la tasa de la planta A está entre unas 1.06 y 3.55 veces la de la planta B. El extremo inferior está cerca de 1, así que el tamaño de la brecha es incierto, pero la dirección es clara.
- **Convierte la tasa en costo.** Con 0.42 reclamos extra por 1,000 unidades-mes, 10,000 bombas en servicio durante 12 meses significan unos 50 reclamos extra al año por lo armado en la planta A. Ese es el argumento de negocio para buscar la causa.
- **Busca la razón.** Separa los reclamos por modo de falla (con un [diagrama de Pareto](learn:pareto-chart) o un [recuento](learn:tally)) y por mes de fabricación. Un solo modo de falla concentrado en pocos meses apunta a un lote o un cambio de proceso específico.

## Errores comunes

- **Comparar conteos brutos.** 34 contra 19 parece una gran diferencia, pero solo importa después de dividir entre la exposición. Aquí las exposiciones son parecidas; muchas veces no lo son.
- **Ignorar la edad de las unidades.** Muchos productos fallan más al principio o al final de su vida. Si las unidades de una planta son mucho más nuevas, sus tasas no son comparables sin un modelo de confiabilidad, como un [análisis de garantía](learn:warranty-analysis).
- **Tratar reclamos repetidos como independientes.** Una unidad que regresa tres veces por la misma falla no son tres eventos independientes. Cuenta las primeras fallas, o usa un análisis de [sistemas reparables](learn:repairable-systems).
- **Combinar modelos distintos.** Una mezcla de modelos con tasas distintas en una planta no es un solo proceso de Poisson.

## Preguntas frecuentes

### ¿Por qué condicionar en el número total de eventos?

Porque el total no dice nada sobre cuál grupo tiene la tasa más alta, solo sobre el nivel general. Condicionar elimina la tasa general desconocida y deja un problema binomial exacto con una probabilidad conocida π₀.

### ¿Reporto la diferencia de tasas o la razón de tasas?

Las dos sirven. La razón es más fácil de comparar entre productos y es lo que el intervalo exacto da directamente. La diferencia se traduce más directo en fallas y costo extra.

### ¿Y si un grupo tiene cero eventos?

La prueba exacta sigue funcionando. La estimación puntual de la razón es 0 o infinita, pero uno de los límites del intervalo queda finito y da una cota útil.

### ¿Puedo usarla para defectos por unidad en lugar de por hora?

Sí. La exposición puede ser unidades inspeccionadas, metros cuadrados, metros de cable o cualquier otra medida de oportunidad, siempre que los eventos puedan ocurrir varias veces por unidad de exposición.
