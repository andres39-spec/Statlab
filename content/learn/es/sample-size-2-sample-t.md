---
title: Tamaño de muestra para la prueba t de 2 muestras, por grupo
description: Cuántas unidades por grupo necesita una prueba t de 2 muestras para detectar una diferencia de medias: t no central, una regla rápida, ejemplo y curvas.
slug: tamano-de-muestra-t-2-muestras
category: power
tools: stat.power.two-t
related: two-sample-t-test, sample-size-paired-t, sample-size-one-way-anova, how-many-samples, hypothesis-testing-explained
updated: 2026-12-02
---

El **tamaño de muestra para una prueba t de 2 muestras** es el número de unidades que debes tomar de cada uno de dos grupos para que una [prueba t de 2 muestras](learn:two-sample-t-test) detecte una diferencia dada entre sus medias con la potencia elegida. Depende del nivel de significancia, la potencia, la diferencia que importa y la desviación estándar dentro de cada grupo. La respuesta exacta usa la distribución t no central; una aproximación normal te deja a una o dos unidades.

## En palabras sencillas

Antes de comparar dos proveedores, dos máquinas o dos métodos, decide cuántas unidades tomar de cada uno. Este cálculo encuentra el número por grupo que da una buena probabilidad de notar una diferencia de promedios que te importa, dada una idea aproximada de cuánto se dispersan las unidades sueltas dentro de un grupo. Con muy pocas unidades, una diferencia real se pierde fácilmente en la dispersión, como tratar de distinguir a dos corredores por una sola carrera.

## Cuándo usarlo

- Planeas comparar dos proveedores, máquinas, materiales o métodos en una característica medida.
- Las unidades de los dos grupos son distintas (independientes). Si las mismas unidades se miden dos veces, planea una [prueba t pareada](learn:sample-size-paired-t), que suele necesitar muchas menos.
- Quieres saber si un tamaño de muestra propuesto puede detectar una diferencia que importa antes de gastar las piezas.

## Cómo funciona

Con n unidades por grupo, una desviación estándar común σ y una diferencia real δ, el estadístico t combinado sigue una distribución t no central con 2n − 2 grados de libertad y parámetro de no centralidad

```formula
λ = δ / (σ √(2/n))
```

La potencia bilateral es P(T′ > t₁₋α/₂, 2n−2) + P(T′ < −t₁₋α/₂, 2n−2). Aumenta n hasta que la potencia llegue a la meta.

Una aproximación normal da un punto de partida:

```formula
n por grupo ≈ 2 ( (z₁₋α/₂ + z₁₋β) σ / δ )²
```

Sumar z²₁₋α/₂ / 4 (la corrección de Guenther) suele dar la respuesta exacta. Con α = 0.05 y 80% de potencia, la aproximación se reduce a una regla práctica: n por grupo ≈ 16 / (δ/σ)². Para 90% de potencia, usa 21 en lugar de 16.

Los grupos del mismo tamaño dan la mayor potencia para un total fijo. Si un grupo es más barato de muestrear, los tamaños desiguales están bien; la potencia depende de 1/n₁ + 1/n₂.

## Ejemplo

Una forja compra barra de dos acerías y quiere saber si sus resistencias a la tensión difieren. Por certificados anteriores, σ ≈ 4 MPa dentro de cada acería. Una diferencia de 3 MPa o más cambiaría el grado que pide la forja. El plan: una prueba bilateral con α = 0.05 y 90% de potencia (δ/σ = 0.75).

- Aproximación normal: 2 × ((1.960 + 1.282) × 4 / 3)² = 37.36, o sea 38 barras por acería. La potencia exacta con 38 es 0.897, apenas corta.
- Con la corrección de Guenther: 37.36 + 1.960²/4 = 38.32, o sea 39.
- t no central exacta: **39 barras por acería dan potencia 0.905**. Son 78 ensayos de tensión en total.

Verificación por simulación: 200,000 pares de muestras de 39 barras, con medias separadas 3 MPa y σ = 4 MPa (NumPy, semilla 7), probados con la prueba t combinada, rechazaron en 90.5% de los pares.

```chart
{"type": "lines", "title": "Potencia de una prueba t bilateral de 2 muestras, σ = 4 MPa, α = 0.05", "x": ["0", "1", "2", "3", "4", "5"], "series": [{"name": "n = 10 por grupo", "y": [0.05, 0.083, 0.185, 0.355, 0.562, 0.753]}, {"name": "n = 20 por grupo", "y": [0.05, 0.12, 0.338, 0.637, 0.869, 0.971]}, {"name": "n = 39 por grupo", "y": [0.05, 0.193, 0.587, 0.905, 0.992, 1.0]}], "xLabel": "Diferencia real de medias (MPa)", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Treinta y nueve barras de cada acería dan 90% de probabilidad de notar una diferencia de 3 MPa en la resistencia promedio, si las barras suelen dispersarse unos 4 MPa dentro de una acería; una simulación de 200,000 comparaciones coincide. Son 78 pruebas en total. Con solo 10 barras por acería la probabilidad baja a cerca de 36%, así que lo más probable es que veas "sin diferencia" aunque sí la haya. Si 78 pruebas cuestan demasiado, confórmate con 80% de probabilidad con 29 barras por acería, y anota esa decisión en el plan.

### Los detalles

- **Cada curva es un tamaño de muestra.** Busca en el eje horizontal la diferencia que importa y lee la probabilidad de detectarla.
- **Las muestras chicas solo encuentran diferencias grandes.** Con 10 barras por acería, una diferencia de 3 MPa se detecta solo 36% de las veces; lo más probable es que concluyas "no hay diferencia" aunque sí la haya.
- **La regla rápida se acerca.** 21 / 0.75² = 37.3, cerca de la aproximación normal; la respuesta exacta agrega más o menos una unidad.
- **El costo total es 2n.** Si 78 ensayos son demasiados, puedes aceptar 80% de potencia (29 por grupo con el mismo método, potencia 0.801) o una δ mayor, pero deja por escrito esa decisión.

## Errores comunes

- **Planear con la desviación estándar de la diferencia de dos medias.** Aquí σ es la dispersión de unidades individuales dentro de un grupo.
- **Ignorar la variación entre lotes.** Si las barras de cada acería vienen de varias coladas, muestrea entre coladas y planea con una σ que incluya la variación de colada a colada.
- **Probar lo que haya en el almacén.** Diez barras de una sola colada por acería comparan dos coladas, no dos acerías.
- **Suponer varianzas iguales cuando un grupo es mucho más variable.** Usa la versión de Welch de la prueba y planea con la σ mayor o con simulación.

## Preguntas frecuentes

### ¿n es el total o por grupo?

Por grupo. Un estudio de 2 muestras con n = 39 necesita 78 unidades.

### ¿Y si solo conozco la diferencia como porcentaje?

Convierte la diferencia y σ a las mismas unidades, o trabaja directamente con la razón δ/σ. Solo esa razón entra en el cálculo.

### ¿La prueba de Welch necesita otro tamaño de muestra?

Con grupos del mismo tamaño y varianzas iguales, las pruebas de Welch y combinada tienen casi la misma potencia. Con varianzas desiguales, pon más unidades en el grupo más variable.

### ¿Por qué un diseño pareado sale tanto más barato?

El pareo quita de la comparación la variación de unidad a unidad. Consulta [tamaño de muestra para la prueba t pareada](learn:sample-size-paired-t) para ver una comparación con números.
