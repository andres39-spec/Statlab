---
title: Tamaño de muestra para la prueba de 1 varianza (chi-cuadrada)
description: Cuántas unidades necesita una prueba de 1 varianza para mostrar que una desviación estándar bajó de una meta: método chi-cuadrada exacto, ejemplo y curvas.
slug: tamano-de-muestra-1-varianza
category: power
tools: stat.power.one-variance
related: one-variance-test, sample-size-2-variances, sample-size-for-estimation, how-many-samples, capability-analysis-normal
updated: 2026-12-02
---

El **tamaño de muestra para una prueba de 1 varianza** te dice cuántas unidades medir para que una [prueba de 1 varianza](learn:one-variance-test) detecte un cambio dado en la desviación estándar de un proceso con la potencia elegida. Con datos normales, el estadístico de prueba sigue una distribución chi-cuadrada, así que la potencia y el tamaño de muestra se calculan de forma exacta, sin aproximaciones. Las respuestas son más grandes de lo que muchos esperan, porque una desviación estándar es mucho más difícil de precisar que una media.

## En palabras sencillas

Demostrar que un proceso se volvió más uniforme requiere más piezas que demostrar que su promedio se movió, porque la dispersión es más difícil de precisar que un promedio, como juzgar qué tan firme es un pulso a partir de unas cuantas firmas. Este cálculo encuentra cuántas piezas medir para tener una buena probabilidad de notar una baja, o una subida, dada en la distancia típica de una pieza al promedio.

## Cuándo usarlo

- Quieres mostrar que un nuevo dispositivo de sujeción, máquina o material reduce la variación por debajo de la σ actual.
- Un cliente o una norma fija una desviación estándar máxima y necesitas demostrar que cumples.
- Comparas la repetibilidad de un instrumento contra un valor requerido.

## Cómo funciona

La prueba compara la desviación estándar muestral s con un valor de referencia σ₀ mediante

```formula
χ² = (n − 1) s² / σ₀²
```

que sigue una distribución chi-cuadrada con n − 1 grados de libertad cuando σ = σ₀. Para mostrar que la desviación estándar es **menor** que σ₀, rechaza H₀ cuando χ² < χ²α,n−1 (el cuantil inferior α). Si el valor real es σ₁, entonces (n − 1)s²/σ₁² es chi-cuadrada, y la potencia es

```formula
Potencia = P( χ²ₙ₋₁ < (σ₀/σ₁)² × χ²α,n−1 )
```

Aumenta n hasta que la potencia llegue a la meta. Solo importa la razón σ₁/σ₀. Para probar que σ es **mayor** que σ₀, usa el cuantil superior y la cola superior; para una prueba bilateral, usa ambas colas con α/2 cada una.

Un punto de partida aproximado usa que ln s es casi normal con desviación estándar 1/√(2(n − 1)):

```formula
n ≈ 1 + ½ ( (z₁₋α + z₁₋β) / ln(σ₀/σ₁) )²
```

## Ejemplo

Una operación de rectificado mantiene un diámetro con σ₀ = 0.020 mm. Un nuevo dispositivo de sujeción debería bajarla a unos 0.014 mm, una razón de 0.7. El ingeniero quiere una prueba unilateral con α = 0.05 y 90% de potencia para mostrar la reducción.

- Aproximación: 1 + ½ × ((1.645 + 1.282) / ln(1/0.7))² = 34.7, o sea 35 piezas. La potencia exacta con 35 piezas es 0.887, apenas corta.
- Chi-cuadrada exacta: 36 piezas dan 0.896; **37 piezas dan 0.905**.

Con 37 piezas, χ²₀.₀₅,₃₆ = 23.27, así que la regla de decisión es: concluye que el dispositivo redujo la variación si s < 0.020 × √(23.27/36) = 0.0161 mm. Una simulación de 200,000 muestras de 37 piezas con σ = 0.014 mm (NumPy, semilla 5) cumplió esa regla 90.5% de las veces.

Si el ingeniero quisiera una prueba bilateral (cualquier cambio en σ), la misma potencia de 90% requeriría 46 piezas.

```chart
{"type": "lines", "title": "Potencia de una prueba unilateral de 1 varianza (σ menor que σ₀), α = 0.05", "x": ["1.0", "0.9", "0.8", "0.7", "0.6", "0.5"], "series": [{"name": "n = 10", "y": [0.05, 0.096, 0.183, 0.341, 0.584, 0.851]}, {"name": "n = 20", "y": [0.05, 0.136, 0.33, 0.643, 0.919, 0.997]}, {"name": "n = 37", "y": [0.05, 0.2, 0.548, 0.905, 0.998, 1.0]}, {"name": "n = 50", "y": [0.05, 0.246, 0.678, 0.97, 1.0, 1.0]}], "xLabel": "Razón real σ₁/σ₀", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Para tener 90% de probabilidad de notar que el nuevo sujetador redujo la dispersión 30%, de 0.020 a unos 0.014 mm, mide 37 piezas. Anota la regla de decisión antes de juntar datos: concluye que el sujetador ayudó si la dispersión medida sale debajo de 0.0161 mm. Una mejora más pequeña, de 20%, se notaría solo cerca de la mitad de las veces con esas 37 piezas. Si la prueba no tiene éxito, eso no prueba que el sujetador no hizo nada; reporta en su lugar el rango de valores probables de la dispersión.

### Los detalles

- **Una reducción de 30% necesita unas 37 piezas** para 90% de potencia. Una reducción de 20% (razón 0.8) se detectaría solo 55% de las veces con las mismas 37 piezas.
- **Las muestras chicas solo ven cambios grandes.** Con 10 piezas, incluso reducir σ a la mitad se detecta solo 85% de las veces.
- **La regla de decisión es concreta.** Escribir en el plan la s crítica (aquí 0.0161 mm) antes de juntar datos evita discusiones después.
- **Una prueba fallida no prueba que no haya mejora.** Si s sale en 0.017 mm, los datos son compatibles tanto con ningún cambio como con una reducción modesta. Reporta el intervalo de confianza para σ.

## Errores comunes

- **Ignorar la falta de normalidad.** La prueba chi-cuadrada de una varianza es muy sensible a las colas de la distribución. Con colas pesadas, su α puede quedar lejos del nominal. Revisa la normalidad, o usa un método más robusto y dimensiónalo con simulación.
- **Muestras de corto plazo.** Treinta y siete piezas consecutivas solo muestran la variación de corto plazo. Si la afirmación es sobre la σ de largo plazo, reparte las piezas entre turnos, cambios de herramienta y lotes de material.
- **Variación del instrumento dentro de s.** La s medida incluye el error de medición. Si la repetibilidad del instrumento es una parte importante de 0.014 mm, puede ocultar la mejora. Revisa primero el [sistema de medición](learn:measurement-system-analysis-explained).
- **Comparar con una σ₀ que también se estimó con una muestra pequeña.** En ese caso en realidad comparas dos varianzas y deberías planear una [prueba de 2 varianzas](learn:sample-size-2-variances).

## Preguntas frecuentes

### ¿Por qué las pruebas de varianza necesitan tantas unidades?

La distribución muestral de s es ancha. Con 20 valores, un intervalo de confianza de 95% para σ va de unos 0.76s a 1.46s. Los cambios pequeños en σ se esconden dentro de ese rango.

### ¿El cálculo es exacto?

Sí, con datos normales. La distribución chi-cuadrada de (n − 1)s²/σ² es exacta bajo normalidad, y solo hay que buscar el tamaño de muestra.

### ¿Puedo usar el rango en lugar de la desviación estándar?

Con subgrupos chicos el rango es casi igual de eficiente, pero las pruebas y los métodos de tamaño de muestra se basan en s. Usa s para este tipo de decisión.

### ¿Y si necesito mostrar que σ está por debajo de un límite, no solo que bajó?

El método es el mismo: fija σ₀ en el límite y planea rechazar H₀ cuando s sea lo bastante pequeña. Un proceso que está apenas por debajo del límite necesitará una muestra muy grande para demostrarlo.
