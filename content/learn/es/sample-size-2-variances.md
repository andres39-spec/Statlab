---
title: Tamaño de muestra para la prueba de 2 varianzas (prueba F)
description: Cuántas unidades por grupo necesitas para detectar una diferencia de variación entre dos máquinas o proveedores, con la distribución F exacta y un ejemplo.
slug: tamano-de-muestra-2-varianzas
category: power
tools: stat.power.two-variances
related: two-variances-test, sample-size-1-variance, test-for-equal-variances, sample-size-2-sample-t, how-many-samples
updated: 2026-12-02
---

El **tamaño de muestra para una prueba de 2 varianzas** es el número de unidades por grupo necesario para que una [prueba de 2 varianzas](learn:two-variances-test) detecte una razón dada entre dos desviaciones estándar con la potencia elegida. Con datos normales, la razón de las varianzas muestrales sigue una distribución F, así que la potencia de la prueba F se calcula de forma exacta. Espera muestras grandes: detectar que un proceso varía 50% más que otro toma unas 50 unidades de cada uno.

## En palabras sencillas

Demostrar que un proceso se dispersa más que otro requiere muchas unidades de cada uno, porque la dispersión es difícil de precisar con pocos valores. Este cálculo encuentra cuántas unidades por grupo dan una buena probabilidad de notar que la distancia típica de un grupo a su promedio es cierto número de veces la del otro, como una vez y media.

## Cuándo usarlo

- Sospechas que una máquina, cavidad, proveedor u operador produce más variación que otro y quieres una prueba justa.
- Estás calificando una segunda fuente y necesitas mostrar que su variación no es mayor.
- Quieres saber si una comparación de medias ya planeada también dirá algo útil sobre la variación.

## Cómo funciona

Con n₁ y n₂ unidades, el estadístico de prueba es F = s₁²/s₂². Cuando σ₁ = σ₂ sigue una distribución F con n₁ − 1 y n₂ − 1 grados de libertad. Si la razón real de las desviaciones estándar es ρ = σ₁/σ₂, entonces F/ρ² tiene esa misma distribución F, lo que da directamente la potencia bilateral:

```formula
Potencia = P( F′ > F₁₋α/₂ / ρ² ) + P( F′ < Fα/₂ / ρ² ),   F′ ~ F(n₁ − 1, n₂ − 1)
```

Busca la menor n (por grupo, con n₁ = n₂ = n) que alcance la potencia meta. Para una prueba unilateral, conserva solo la cola en la dirección de interés, con α en lugar de α/2.

Una aproximación normal en escala logarítmica da un valor inicial:

```formula
n ≈ 1 + ( (z₁₋α/₂ + z₁₋β) / ln ρ )²
```

Esto dimensiona la prueba F clásica, que supone que ambos grupos son normales. Las pruebas más robustas a la falta de normalidad, como la de Levene o la de Bonett, tienen algo menos de potencia con datos normales; si piensas usarlas, dimensiónalas con simulación.

## Ejemplo

Dos máquinas de inyección hacen la misma carcasa. El espesor de pared de la máquina 2 se ve más variable, y una desviación estándar 1.5 veces la de la máquina 1 justificaría mover la pieza. El plan: una prueba F bilateral con α = 0.05 y 80% de potencia para detectar ρ = 1.5.

- Aproximación: 1 + ((1.960 + 0.842) / ln 1.5)² = 48.7, o sea 49 piezas por máquina. La potencia exacta con 49 es 0.794.
- F exacta: **50 piezas por máquina dan potencia 0.802**, 100 piezas en total.

Con 50 por grupo, F₀.₉₇₅,₄₉,₄₉ = 1.762 y F₀.₀₂₅,₄₉,₄₉ = 0.567, así que la prueba declara una diferencia cuando s₂/s₁ es mayor que √1.762 = 1.33 o menor que √0.567 = 0.75. Una simulación de 200,000 pares de muestras de 50 con σ₂/σ₁ = 1.5 (NumPy, semilla 8) rechazó en 80.3% de los pares.

Si solo importa la dirección "la máquina 2 varía más", una prueba unilateral necesita 40 piezas por máquina para la misma potencia. Para detectar una razón menor, de 1.25, la prueba bilateral necesita 160 por máquina.

```chart
{"type": "lines", "title": "Potencia de una prueba F bilateral de dos varianzas, α = 0.05", "x": ["1.0", "1.25", "1.5", "1.75", "2.0", "2.5"], "series": [{"name": "n = 10 por grupo", "y": [0.05, 0.093, 0.201, 0.346, 0.496, 0.739]}, {"name": "n = 20 por grupo", "y": [0.05, 0.154, 0.402, 0.66, 0.837, 0.972]}, {"name": "n = 50 por grupo", "y": [0.05, 0.338, 0.802, 0.972, 0.998, 1.0]}, {"name": "n = 80 por grupo", "y": [0.05, 0.504, 0.947, 0.998, 1.0, 1.0]}], "xLabel": "Razón real de desviaciones estándar σ₂/σ₁", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Cincuenta carcasas de cada máquina dan 80% de probabilidad de notar que la máquina 2 se dispersa 1.5 veces lo que la máquina 1; una simulación de 200,000 comparaciones coincide. La regla de decisión es simple: declara una diferencia si la dispersión medida de la máquina 2 es más de 1.33 veces la de la máquina 1, o menos de 0.75 veces. Si solo importa que "la máquina 2 se dispersa más", bastan 40 por máquina. Diez por máquina serían casi inútiles: hasta el doble de dispersión se notaría solo la mitad de las veces. Las mismas 50 piezas sirven también para comparar los promedios.

### Los detalles

- **Cincuenta piezas por máquina** dan 80% de probabilidad de detectar una razón de 1.5.
- **Diez piezas por grupo casi no sirven para la variación.** Incluso que σ se duplique se detecta solo la mitad de las veces.
- **La prueba F trata de la razón, no de la diferencia.** Un cambio de 0.01 mm en σ importa más en un proceso estrecho que en uno holgado, y el cálculo lo refleja.
- **Combínala con las medias.** Si también comparas medias, las mismas 50 piezas por máquina dan a una [prueba t de 2 muestras](learn:sample-size-2-sample-t) 84% de potencia para detectar un desplazamiento de media de 0.6σ.

## Errores comunes

- **Usar la prueba F con datos no normales.** Su tasa de falsas alarmas puede quedar muy lejos con datos sesgados o de colas pesadas. Revisa la distribución de cada grupo o usa una prueba robusta como la de la [prueba de varianzas iguales](learn:test-for-equal-variances).
- **Comparar grupos con lapsos distintos.** Cincuenta piezas de una hora en la máquina 1 contra cincuenta de una semana en la máquina 2 comparan variación de corto plazo con variación de largo plazo.
- **Dejar que se cuele la diferencia de medias.** Calcula la desviación estándar de cada grupo alrededor de su propia media. Juntar primero los dos grupos infla la variación.
- **Quedarse en "no significativo".** Con muestras chicas, una prueba F no significativa es evidencia débil de variación igual.

## Preguntas frecuentes

### ¿Por qué la prueba F es tan sensible a la falta de normalidad?

Su distribución bajo la hipótesis nula depende del cuarto momento (las colas) de la distribución normal. Con colas más pesadas, las varianzas muestrales varían más de lo que supone la distribución F, así que la prueba rechaza demasiado.

### ¿Los grupos pueden ser de tamaños distintos?

Sí. La distribución F tiene entonces n₁ − 1 y n₂ − 1 grados de libertad. Para un total fijo, los tamaños iguales dan la mayor potencia.

### ¿Y con más de dos grupos?

Usa una prueba de varianzas iguales entre todos los grupos, como la de Levene o la de Bartlett. Su tamaño de muestra suele encontrarse por simulación.

### ¿Cómo se relaciona con la prueba de 1 varianza?

Una [prueba de 1 varianza](learn:sample-size-1-variance) compara un grupo con una σ₀ fija conocida sin error. Aquí ambas desviaciones estándar se estiman, por eso cada grupo necesita más unidades: una prueba bilateral de 1 varianza llega a 80% de potencia para una razón de 1.5 con 24 unidades, contra 50 por grupo aquí.
