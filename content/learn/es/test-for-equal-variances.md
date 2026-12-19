---
title: Varianzas iguales: comparaciones múltiples, Levene y Bartlett
description: Cómo probar si varios grupos tienen la misma dispersión con la prueba de comparaciones múltiples, la de Levene (Brown-Forsythe) y la de Bartlett, y leer qué grupos difieren, con un ejemplo.
slug: prueba-de-varianzas-iguales
category: anova
tools: stat.anova.equal-variances
related: one-way-anova, two-variances-test, one-variance-test, boxplot, normality-test
updated: 2026-12-14
---

Una **prueba de varianzas iguales** revisa si varios grupos tienen la misma dispersión. En calidad, la dispersión suele ser el verdadero problema: cuatro cabezales de llenado pueden tener el mismo llenado promedio mientras uno de ellos se dispersa el doble. La prueba también revisa un supuesto del [ANOVA de un factor](learn:one-way-anova), que combina las varianzas de todos los grupos. Las versiones comunes son la prueba de Bartlett, la prueba de Levene y su forma basada en la mediana, la prueba de Brown–Forsythe.

## En palabras sencillas

Cuatro cabezales de llenado pueden compartir el mismo llenado promedio mientras uno de ellos se dispersa el doble, y la dispersión es lo que produce botellas con poco llenado. Esta prueba revisa si varios grupos tienen la misma dispersión, la distancia típica de un valor al promedio de su grupo, y muestra qué grupos difieren. Comparar los promedios de varios grupos a menudo supone dispersiones iguales, así que esta prueba también es una revisión previa a esa comparación.

## Cuándo usarla

- Comparas máquinas, cabezales, cavidades, operadores o proveedores por su consistencia más que por su promedio.
- Vas a correr un ANOVA de un factor y quieres saber si es razonable combinar las varianzas.
- Quieres confirmar que un cambio (una válvula nueva, un dispositivo nuevo) redujo la variación en varias líneas.
- ¿Solo tienes dos grupos? La [prueba de 2 varianzas](learn:two-variances-test) es la misma idea para un par.

## Cómo funciona

Las tres pruebas tienen las mismas hipótesis: H₀, todos los grupos tienen la misma varianza, contra H₁, al menos una difiere.

**La prueba de Bartlett** compara la varianza combinada con las individuales en escala logarítmica. Con k grupos, nᵢ valores y varianza sᵢ² en el grupo i, N valores en total y varianza combinada sₚ²:

```formula
T = [ (N − k)·ln(sₚ²) − Σ (nᵢ − 1)·ln(sᵢ²) ] / C,    C = 1 + [ Σ 1/(nᵢ − 1) − 1/(N − k) ] / (3(k − 1))
```

T se compara con una distribución chi-cuadrada con k − 1 grados de libertad. La prueba de Bartlett es la más potente de las tres cuando los datos son normales, pero es muy sensible a la falta de normalidad: colas pesadas o un valor atípico pueden hacerla rechazar aunque las varianzas sean iguales.

**La prueba de Levene** convierte la dispersión en una media: para cada valor calcula la desviación absoluta respecto a la media de su grupo, zᵢⱼ = |yᵢⱼ − ȳᵢ|, y corre un ANOVA de un factor sobre esas desviaciones. Un grupo con más dispersión tiene desviaciones más grandes en promedio.

**La prueba de Brown–Forsythe** hace lo mismo con desviaciones respecto a la mediana del grupo, zᵢⱼ = |yᵢⱼ − ỹᵢ|. Usar la mediana la vuelve robusta ante datos sesgados y valores atípicos, y es la opción habitual cuando no sabes si los datos son normales.

**La prueba de comparaciones múltiples** (Banga y Fox, 2013) compara cada par de grupos con la prueba de Bonett de dos desviaciones estándar, que aguanta cualquier forma de los datos, y mantiene en α la probabilidad de cualquier diferencia falsa entre todos los pares. También te dice qué grupos difieren: cada grupo recibe un intervalo para su desviación estándar, y dos grupos cuyos intervalos no se traslapan difieren a α. Su valor p es el del par más pequeño, ajustado por el número de pares; con dos grupos es la prueba de Bonett misma.

StatLab reporta la prueba de comparaciones múltiples y la de Levene en su forma de Brown–Forsythe, ambas válidas con cualquier forma; con **Suponer datos normales** reporta en su lugar la prueba de Bartlett (la prueba F con dos grupos) y la de Levene. Junto a cada desviación estándar muestra un **intervalo de confianza de Bonferroni**: cada uno al 1 − α/k, para que los k se cumplan juntos con una confianza de al menos 1 − α; es el intervalo de Bonett, o el de chi-cuadrada con datos normales.

## Ejemplo

Una línea de embotellado tiene cuatro cabezales de llenado para un producto de 500 mL. Un técnico pesa diez botellas consecutivas de cada cabezal y las convierte a volumen (mL):

| Cabezal | Volumen de llenado (mL) | Desv. est. |
| --- | --- | --- |
| 1 | 501.3, 501.9, 498.5, 500.4, 501.3, 501.6, 501.0, 501.7, 500.7, 500.9 | 0.972 |
| 2 | 500.7, 499.5, 499.7, 500.8, 500.0, 501.6, 501.7, 502.1, 500.5, 501.7 | 0.918 |
| 3 | 498.9, 499.0, 500.6, 501.0, 497.6, 497.4, 501.1, 498.9, 502.7, 501.2 | 1.732 |
| 4 | 500.8, 500.7, 501.3, 500.4, 501.4, 500.1, 500.3, 499.9, 501.0, 500.5 | 0.495 |

```chart
{"type": "boxplot", "title": "Volumen de llenado por cabezal", "groups": [{"name": "Cabezal 1", "values": [501.3, 501.9, 498.5, 500.4, 501.3, 501.6, 501.0, 501.7, 500.7, 500.9]}, {"name": "Cabezal 2", "values": [500.7, 499.5, 499.7, 500.8, 500.0, 501.6, 501.7, 502.1, 500.5, 501.7]}, {"name": "Cabezal 3", "values": [498.9, 499.0, 500.6, 501.0, 497.6, 497.4, 501.1, 498.9, 502.7, 501.2]}, {"name": "Cabezal 4", "values": [500.8, 500.7, 501.3, 500.4, 501.4, 500.1, 500.3, 499.9, 501.0, 500.5]}], "yLabel": "Volumen de llenado (mL)"}
```

| Prueba | Estadístico | GL | P |
| --- | --- | --- | --- |
| Comparaciones múltiples | | | 0.004 |
| Levene (Brown–Forsythe, medianas) | F = 6.14 | 3, 36 | 0.002 |
| Bartlett (datos normales) | 12.51 | 3 | 0.006 |

Las tres coinciden: los cabezales no comparten una misma varianza. (La prueba original de Levene, con desviaciones respecto a las medias, da F = 6.52 y p = 0.001.)

**¿Qué cabezales difieren?** Los intervalos de comparaciones múltiples para la desviación estándar de cada cabezal, al 95% para los cuatro juntos:

| Cabezal | Desv. est. | Intervalo de comparaciones múltiples | Intervalo de Bonferroni (cualquier forma) | Intervalo de Bonferroni (normal) |
| --- | --- | --- | --- | --- |
| 1 | 0.972 | 0.48 a 2.64 | 0.29 a 4.40 | 0.61 a 2.15 |
| 2 | 0.918 | 0.78 a 1.45 | 0.61 a 1.83 | 0.57 a 2.03 |
| 3 | 1.732 | 1.50 a 2.68 | 1.09 a 3.67 | 1.08 a 3.83 |
| 4 | 0.495 | 0.30 a 1.11 | 0.30 a 1.07 | 0.31 a 1.09 |

El intervalo del cabezal 3 no toca los de los cabezales 2 y 4, así que el cabezal 3 se dispersa más que ambos. El intervalo del cabezal 1 es ancho, porque una botella baja (498.5 mL) le da colas pesadas, y se traslapa con todos los demás.

## Cómo interpretar los resultados

### En palabras sencillas

Los cabezales no se dispersan igual: el valor p, la probabilidad de dispersiones así de distintas si los cuatro cabezales se dispersaran lo mismo, es 0.004 con el método que funciona para cualquier forma de datos, y los otros métodos coinciden. El cabezal 3 es el problema: se dispersa unas 3.5 veces lo que el cabezal 4 y el doble que el cabezal 2. Diez botellas no alcanzan para distinguir el cabezal 1 de los demás, en parte por una botella baja. Inspecciona primero el cabezal 3, donde un sello de válvula gastado o una boquilla que gotea son causas típicas, y cuando compares los promedios de los cabezales, usa el método que permite dispersiones distintas.

### Los detalles

- **Empieza por las pruebas que valen con cualquier forma.** El p = 0.004 de la prueba de comparaciones múltiples y el p = 0.002 de Levene no dependen de la normalidad, así que la diferencia de dispersión es real.
- **Bartlett coincide aquí.** Cuando Bartlett rechaza y las otras dos no, sospecha de valores atípicos o colas pesadas antes que de las varianzas.
- **Los intervalos señalan al cabezal 3.** Se dispersa unas 3.5 veces más que el 4 y cerca del doble que el 2. El cabezal 1 no se puede separar de ninguno con diez botellas.
- **Actúa sobre el peor cabezal.** La desviación estándar de 1.7 mL del cabezal 3 es la que provoca los bajos llenados. Un sello de válvula gastado o una boquilla que gotea son causas típicas; revísalo primero.
- **Para el ANOVA de las medias,** varianzas desiguales como estas piden el ANOVA de Welch en lugar de la prueba F clásica.

## Errores comunes

- **Usar la prueba de Bartlett con datos no normales.** Reacciona a la forma de la distribución tanto como a la dispersión. Revisa con una [prueba de normalidad](learn:normality-test) o usa la prueba de comparaciones múltiples o la de Levene.
- **Leer un valor p grande como prueba de varianzas iguales.** Con cinco o seis valores por grupo, incluso una diferencia del triple en la desviación estándar puede pasar sin detectarse.
- **Comparar rangos a ojo en una gráfica de caja y quedarse ahí.** Una [gráfica de caja](learn:boxplot) es un buen inicio, pero un solo valor atípico puede hacer que una caja parezca ancha.
- **Correr pruebas por pares sin ajustar.** Seis pares al 5% cada uno dan una probabilidad mucho mayor de una diferencia falsa.
- **Olvidar el orden en el tiempo.** Un cabezal cuya variación viene de una deriva necesita una gráfica de control, no solo una prueba de varianzas.

## Preguntas frecuentes

### ¿Qué prueba uso: Bartlett o Levene?

Usa la prueba de comparaciones múltiples o la de Levene (con medianas) por omisión, porque aguantan cuando los datos no son normales; la de comparaciones múltiples también dice qué grupos difieren, y suele ser la más potente de las dos. Usa Bartlett cuando tengas confianza en que los datos son normales; entonces tiene más potencia.

### ¿Qué diferencia hay entre la prueba de Levene y la de Brown–Forsythe?

La prueba original de Levene usa desviaciones absolutas respecto a las medias de los grupos; Brown–Forsythe usa desviaciones respecto a las medianas, lo que la hace más robusta ante sesgo y valores atípicos. Mucha gente llama a las dos "prueba de Levene".

### ¿Necesito varianzas iguales para el ANOVA de un factor?

La prueba F clásica las supone, pero tolera diferencias moderadas cuando los grupos tienen el mismo tamaño. Con varianzas claramente desiguales, y sobre todo con grupos de distinto tamaño, usa el ANOVA de Welch.

### ¿Cuántas observaciones por grupo necesito?

Más que para comparar medias. Para dos grupos normales comparados con una prueba F con α = 0.05, diez valores por grupo dan cerca de 88% de potencia para detectar una razón del triple entre desviaciones estándar, mientras que una razón de 1.5 necesita unos 50 por grupo para 80% de potencia.
