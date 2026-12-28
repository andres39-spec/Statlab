---
title: Prueba de 2 varianzas: prueba F, Levene y Bonett comparadas
description: Cómo comparar la dispersión de dos grupos con la prueba F, la de Levene (Brown-Forsythe) y el método de Bonett, con un ejemplo de inyección.
slug: prueba-de-2-varianzas
category: basic-statistics
tools: stat.basic.two-variances
related: one-variance-test, test-for-equal-variances, two-sample-t-test, sample-size-2-variances, normality-test, boxplot
updated: 2026-12-02
---

La **prueba de 2 varianzas** revisa si dos grupos tienen desviaciones estándar distintas: dos máquinas, dos proveedores, dos ajustes. La consistencia suele importar tanto como el promedio, y un cambio que no mueve la media puede duplicar la dispersión. La **prueba F** clásica compara la razón de las dos varianzas muestrales; la **prueba de Levene** (en su forma de Brown–Forsythe) y el **método de Bonett** hacen lo mismo sin depender de datos normales.

## En palabras sencillas

Dos máquinas pueden hacer piezas con el mismo promedio mientras una se dispersa mucho más, y la dispersión es a menudo lo que causa defectos. Esta prueba compara la dispersión de dos grupos, la distancia típica de una pieza al promedio de su grupo, y dice si uno de verdad se dispersa más que el otro o si la diferencia es solo azar, como comparar a dos arqueros por qué tan juntas quedan sus flechas y no por dónde queda el grupo.

## Cuándo usarla

- Comparar la consistencia de dos máquinas, líneas, operadores o lotes de material.
- Revisar si un cambio de proceso redujo la variación, algo que una prueba t sobre las medias no puede mostrar.
- Decidir si dos grupos se pueden combinar o si un estudio de capacidad debe tratarlos por separado.
- Para tres o más grupos, usa la [prueba de varianzas iguales](learn:test-for-equal-variances).

## Cómo funciona

Hipótesis, con σ₁ y σ₂ las desviaciones estándar de los dos procesos:

- H₀: σ₁ = σ₂ (la razón σ₁/σ₂ = 1).
- H₁: σ₁ ≠ σ₂, o σ₁ > σ₂, o σ₁ < σ₂.

**Prueba F.** Con las desviaciones estándar de las muestras s₁ y s₂:

```formula
F = s₁² / s₂²,   gl = (n₁ − 1, n₂ − 1)
```

El valor p bilateral es el doble de la cola más pequeña de la distribución F. El intervalo de confianza para la razón de desviaciones estándar es:

```formula
√( F / F(1 − α/2; n₁ − 1, n₂ − 1) )  ≤  σ₁/σ₂  ≤  √( F / F(α/2; n₁ − 1, n₂ − 1) )
```

La prueba F es exacta con datos normales y la más potente cuando eso se cumple. También es muy sensible a la falta de normalidad: las colas pesadas o la asimetría pueden dar un valor p pequeño aunque las dispersiones sean iguales.

**Prueba de Levene, versión de Brown–Forsythe.** Cambia cada valor por su distancia absoluta a la mediana de su grupo, zᵢⱼ = |xᵢⱼ − mediana_j|, y haz una prueba F de ANOVA de un factor con los valores z. Un grupo con más dispersión tiene distancias mayores. Usar la mediana en lugar de la media hace la prueba robusta a datos asimétricos y de colas pesadas. Los grados de libertad son (1, n₁ + n₂ − 2).

El **método de Bonett** construye un intervalo de confianza para σ₁/σ₂ que se ajusta por la curtosis de los datos combinados. Tiene casi la precisión de la prueba F con datos normales y sigue siendo confiable cuando no lo son, y trae un intervalo de confianza congruente para la razón, que la prueba de Levene no ofrece.

Supuestos de las tres: observaciones independientes dentro de cada grupo y entre grupos.

## Ejemplo

Un taller de inyección usa el mismo molde de 4 cavidades en dos máquinas: la inyectora A, una máquina hidráulica más antigua, y la inyectora B, una eléctrica más nueva. El peso de la pieza es un buen indicador de la consistencia del llenado. El ingeniero de procesos pesa 15 piezas de cada máquina, todas de la misma cavidad, en gramos:

| Inyectora A (g) | Inyectora B (g) |
| --- | --- |
| 24.66, 24.44, 24.53, 24.58, 24.77, 24.54, 24.58, 24.60, 24.67, 24.54, 24.46, 24.48, 24.62, 24.73, 24.74 | 24.56, 24.56, 24.65, 24.51, 24.63, 24.56, 24.66, 24.69, 24.61, 24.66, 24.59, 24.58, 24.61, 24.65, 24.58 |

```chart
{"type": "boxplot", "title": "Peso de la pieza por inyectora", "groups": [{"name": "Inyectora A", "values": [24.66, 24.44, 24.53, 24.58, 24.77, 24.54, 24.58, 24.60, 24.67, 24.54, 24.46, 24.48, 24.62, 24.73, 24.74]}, {"name": "Inyectora B", "values": [24.56, 24.56, 24.65, 24.51, 24.63, 24.56, 24.66, 24.69, 24.61, 24.66, 24.59, 24.58, 24.61, 24.65, 24.58]}], "yLabel": "Peso de la pieza (g)"}
```

| Inyectora | N | Media | Desv. est. |
| --- | --- | --- | --- |
| A | 15 | 24.596 | 0.1023 |
| B | 15 | 24.607 | 0.0497 |

Prueba de H₀: σ_A = σ_B, bilateral, α = 0.05:

- **Prueba F**: F = 0.1023² / 0.0497² = 4.24 con (14, 14) gl. La cola superior es 0.0053, así que el valor p bilateral es 0.011.
- **IC de 95% para σ_A/σ_B**: la razón de desviaciones estándar es 2.06. Con F(0.975; 14, 14) = 2.979 y F(0.025; 14, 14) = 0.336, el intervalo va de √(4.24/2.979) = 1.19 a √(4.24/0.336) = 3.56.
- **Levene (Brown–Forsythe)**: la distancia absoluta media a la mediana es 0.081 g en la inyectora A y 0.041 g en la B. El ANOVA de esas distancias da F = 5.69 con (1, 28) gl y p = 0.024.

Las pruebas de Anderson–Darling de cada inyectora dan p = 0.82 y p = 0.57, así que el supuesto de normalidad de la prueba F es razonable aquí, y se puede confiar en su valor p más pequeño.

## Cómo interpretar los resultados

### En palabras sencillas

Los pesos de las piezas de la Prensa A se dispersan cerca del doble que los de la Prensa B, mientras sus promedios son casi iguales, así que una comparación de promedios no habría encontrado nada. El valor p, la probabilidad de dispersiones así de distintas si ambas prensas se dispersaran igual, es 0.011, y un segundo método que funciona con cualquier forma de datos coincide. La dispersión de la Prensa A probablemente está entre 1.2 y 3.6 veces la de la Prensa B, una diferencia real aun en el extremo bajo. En moldeo eso suele significar más piezas incompletas y rebaba: revisa el anillo de retención, el control de velocidad de inyección y el colchón de la prensa hidráulica antes de culpar al molde.

### Los detalles

- **Ambas pruebas rechazan H₀**: el peso de las piezas de la inyectora A varía más que el de la B. Las medias son casi iguales (24.596 contra 24.607 g), así que una prueba t no habría encontrado nada.
- **El intervalo** dice que la desviación estándar de la inyectora A está entre unas 1.2 y 3.6 veces la de la B. Aun en el extremo bajo, es una diferencia real en la consistencia del llenado.
- **En términos de inyección**, una dispersión del peso dos veces mayor suele verse como más piezas incompletas, rebaba o variación dimensional. Revisa el anillo de retención, el control de velocidad de inyección y la consistencia del colchón de la máquina hidráulica antes de culpar al molde.
- **Si las pruebas no coinciden**, confía en la prueba F solo si ambos grupos se ven normales; si no, quédate con Levene o Bonett.

## Errores comunes

- **Usar la prueba F con datos no normales.** Con datos asimétricos o de colas pesadas da falsas alarmas. El valor p no mejora con muestras más grandes.
- **Leer "no hay diferencia significativa" como "misma dispersión".** Las pruebas de varianzas tienen poca potencia: con 15 por grupo, una razón de 1.5 a 1 entre desviaciones estándar suele pasar desapercibida.
- **Mezclar cavidades.** Las piezas de cavidades distintas tienen pesos medios distintos. Mezclarlas infla la dispersión de una máquina y esconde la comparación real.
- **Probar varianzas solo para elegir la prueba t.** Si usas la [prueba t de 2 muestras](learn:two-sample-t-test) de Welch, no necesitas una prueba de varianzas antes.

## Preguntas frecuentes

### ¿Qué prueba de dos varianzas debo usar?

Si los datos de ambos grupos son cercanos a la normal, la prueba F es la más potente. Si no, o si no estás seguro, usa la prueba de Levene (Brown–Forsythe) o el método de Bonett. El de Bonett tiene la ventaja de un intervalo de confianza congruente para la razón.

### ¿Por qué la prueba de Levene usa la mediana?

La prueba de Levene original usaba distancias a la media del grupo. Brown y Forsythe mostraron que las distancias a la mediana mantienen la prueba precisa con datos asimétricos y de colas pesadas, con poca pérdida de potencia con datos normales.

### ¿Puedo comparar desviaciones estándar en lugar de varianzas?

Sí. Las hipótesis σ₁ = σ₂ y σ₁² = σ₂² son la misma. Reporta la razón de desviaciones estándar, porque está en las unidades de los datos.

### ¿Cuántas muestras necesito?

Más de las que la mayoría espera. Para detectar una razón de 1.5 a 1 entre desviaciones estándar con 80% de potencia, la prueba F necesita unas 50 por grupo (con 15 por grupo su potencia es de apenas 30%), y las pruebas robustas necesitan más. Consulta [tamaño de muestra para 2 varianzas](learn:sample-size-2-variances).
