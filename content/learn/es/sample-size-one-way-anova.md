---
title: Tamaño de muestra para ANOVA de un factor: potencia con k grupos
description: Cuántas unidades por grupo necesita un ANOVA de un factor para detectar una diferencia dada entre la media mayor y la menor, con la distribución F no central.
slug: tamano-de-muestra-anova-un-factor
category: power
tools: stat.power.one-way
related: one-way-anova, sample-size-2-sample-t, analysis-of-means, how-many-samples, test-for-equal-variances
updated: 2026-12-02
---

El **tamaño de muestra para un ANOVA de un factor** es el número de unidades por grupo necesario para que un [ANOVA de un factor](learn:one-way-anova) detecte una diferencia dada entre varias medias de grupo, como cavidades, máquinas o proveedores, con la potencia elegida. La potencia sale de la **distribución F no central**. Como hay muchos patrones posibles de medias, el valor de planeación usual es la diferencia entre la media mayor y la menor, en el acomodo menos favorable.

## En palabras sencillas

Antes de comparar varios grupos a la vez, como las cavidades de un molde o varios proveedores, decide cuántas unidades medir de cada uno. Este cálculo encuentra el número por grupo que da una buena probabilidad de notar una distancia de cierto tamaño entre el promedio de grupo más alto y el más bajo. Planea para el acomodo menos favorable de los demás grupos, así que la probabilidad es por lo menos la que promete, como empacar para el peor clima que permite el pronóstico.

## Cuándo usarlo

- Planeas comparar tres o más grupos en una característica medida: cavidades de molde, husillos, operadores, lotes de material.
- Puedes decir cuál es la menor diferencia entre dos medias de grupo que importaría.
- Quieres saber si un número propuesto de piezas por grupo alcanza, o cuánto cambia la respuesta según el número de grupos.

## Cómo funciona

Con k grupos de n unidades cada uno y una desviación estándar común σ, el estadístico F del ANOVA sigue una distribución F no central con k − 1 y k(n − 1) grados de libertad y parámetro de no centralidad

```formula
λ = n Σ (μᵢ − μ̄)² / σ²
```

La potencia es P(F′ > F₁₋α, k−1, k(n−1)). Aumenta n hasta que la potencia llegue a la meta.

Rara vez conoces de antemano las k medias. La elección estándar para planear es la **diferencia máxima** Δ: dos medias difieren en Δ y todas las demás quedan a la mitad entre ellas. Ese es el acomodo con menos potencia para una Δ dada, así que un diseño dimensionado para él tiene al menos la potencia declarada para cualquier patrón con la misma dispersión. En ese caso Σ(μᵢ − μ̄)² = Δ²/2, y

```formula
λ = n Δ² / (2σ²)
```

Solo importan Δ/σ, k y n. Con k = 2, el ANOVA es la [prueba t de 2 muestras](learn:sample-size-2-sample-t) y da la misma respuesta.

## Ejemplo

Un molde de cuatro cavidades hace un clip de plástico. Dentro de cada cavidad, el ancho crítico varía con σ ≈ 0.04 mm. Una diferencia de 0.06 mm entre dos cavidades cualesquiera (Δ/σ = 1.5) obligaría a una corrección del herramental por cavidad. Plan: ANOVA de un factor con α = 0.05 y 80% de potencia.

Con n = 11 piezas por cavidad, λ = 11 × 0.06² / (2 × 0.04²) = 12.38, los grados de libertad son 3 y 40, y F₀.₉₅,₃,₄₀ = 2.839. La potencia es P(F′ > 2.839) = 0.812. Con 10 piezas por cavidad es 0.765, así que la respuesta es **11 piezas por cavidad, 44 en total**.

Una simulación de 200,000 experimentos con medias de cavidad en −0.03, +0.03, 0 y 0 mm y σ = 0.04 mm (NumPy, semilla 31) rechazó en 81.2% de ellos.

El patrón menos favorable es el caso pesimista. Si las cuatro medias estuvieran repartidas de forma pareja sobre los mismos 0.06 mm, las mismas 11 piezas darían potencia 0.855; si dos cavidades estuvieran en cada extremo, 0.987.

```chart
{"type": "lines", "title": "Potencia del ANOVA de un factor con 4 grupos, σ = 0.04 mm, α = 0.05", "x": ["4", "6", "8", "10", "12", "14", "16", "18", "20", "24"], "series": [{"name": "Δ = 0.04 mm", "y": [0.151, 0.231, 0.316, 0.399, 0.479, 0.554, 0.623, 0.683, 0.737, 0.823]}, {"name": "Δ = 0.06 mm", "y": [0.299, 0.485, 0.644, 0.765, 0.851, 0.909, 0.946, 0.969, 0.982, 0.995]}, {"name": "Δ = 0.08 mm", "y": [0.504, 0.755, 0.894, 0.958, 0.985, 0.995, 0.998, 0.999, 1.0, 1.0]}], "xLabel": "Piezas por grupo", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Once clips de cada una de las cuatro cavidades, 44 en total, dan por lo menos 81% de probabilidad de notar una distancia de 0.06 mm entre la cavidad más ancha y la más angosta, si los clips se dispersan unos 0.04 mm dentro de una cavidad; una simulación de 200,000 experimentos coincide. Si las otras cavidades se reparten de forma pareja o quedan en los extremos, la probabilidad es mayor. Las distancias más pequeñas cuestan mucho más: una distancia de 0.04 mm requeriría 23 clips por cavidad. Un resultado positivo solo dice que algunas cavidades difieren, así que planea desde ahora qué comparaciones posteriores mostrarán cuáles.

### Los detalles

- **Once piezas por cavidad** dan al menos 81% de probabilidad de detectar una dispersión de 0.06 mm entre cavidades, hagan lo que hagan las otras dos.
- **Más grupos necesitan más por grupo.** Con el mismo Δ/σ = 1.5, dos grupos necesitan 9 por grupo, cuatro necesitan 11 y seis necesitan 13. Los grupos extra agregan poca señal pero consumen grados de libertad y suben la F crítica.
- **Las diferencias menores cuestan mucho más.** Con Δ = 0.04 mm (Δ/σ = 1), 11 piezas por cavidad dan solo 44% de potencia; llegar a 80% toma 23 por cavidad.
- **Un ANOVA significativo solo dice que algunas medias difieren.** Planea al mismo tiempo las comparaciones de seguimiento (Tukey, o un [análisis de medias](learn:analysis-of-means) contra la media global).

## Errores comunes

- **Usar la desviación estándar de todas las piezas juntas.** Esa σ incluye las diferencias entre cavidades que tratas de detectar. Usa la σ dentro de grupos.
- **Planear con el patrón repartido parejo sin decirlo.** Da una n menor, pero menos protección si la diferencia viene de una sola cavidad rara.
- **Grupos desiguales por accidente.** Perder piezas de una cavidad baja la potencia y hace la prueba más sensible a varianzas desiguales. Planea algunas de repuesto.
- **Ignorar varianzas desiguales.** Si una cavidad es mucho más variable, revísalo con una [prueba de varianzas iguales](learn:test-for-equal-variances) y considera el ANOVA de Welch.

## Preguntas frecuentes

### ¿Qué significa "diferencia máxima" en un cálculo de tamaño de muestra?

Es la diferencia entre la media de grupo mayor y la menor que quieres detectar. El cálculo supone el peor acomodo de las otras medias para esa dispersión, así que la potencia declarada es un mínimo.

### ¿Por qué la respuesta depende del número de grupos?

La prueba reparte su atención entre las k − 1 comparaciones. Con más grupos, una sola diferencia grande se diluye, y el valor crítico de F cambia con los grados de libertad.

### ¿Puedo usar el tamaño de efecto f en lugar de Δ?

Sí. La f de Cohen es √(Σ(μᵢ − μ̄)²/k)/σ, así que λ = k n f². Para el patrón de diferencia máxima, f = Δ/(σ√(2k)). Ambas describen lo mismo; Δ es más fácil de relacionar con una especificación.

### ¿Cómo dimensiono una prueba de cavidades si las piezas salen por disparos?

Cada disparo da una pieza por cavidad, así que 11 disparos dan 11 piezas por cavidad. Reparte los disparos en el tiempo para que la σ dentro de cavidad incluya la variación normal de disparo a disparo.
