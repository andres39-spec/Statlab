---
title: Prueba de varianzas iguales: Bartlett, Levene y Brown-Forsythe
description: Cómo probar si varios grupos tienen la misma dispersión con las pruebas de Bartlett, Levene y Brown-Forsythe y con comparaciones por pares, con un ejemplo.
slug: prueba-de-varianzas-iguales
category: anova
tools: stat.anova.equal-variances
related: one-way-anova, two-variances-test, one-variance-test, boxplot, normality-test
updated: 2026-12-02
---

Una **prueba de varianzas iguales** revisa si varios grupos tienen la misma dispersión. En calidad, la dispersión suele ser el verdadero problema: cuatro cabezales de llenado pueden tener el mismo llenado promedio mientras uno de ellos se dispersa el doble. La prueba también revisa un supuesto del [ANOVA de un factor](learn:one-way-anova), que combina las varianzas de todos los grupos. Las versiones comunes son la prueba de Bartlett, la prueba de Levene y su forma basada en la mediana, la prueba de Brown–Forsythe.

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

Cuando la prueba general rechaza, un **enfoque de comparaciones múltiples** te dice qué grupos difieren: prueba cada par de grupos y ajusta los valores p por el número de pares, para que la probabilidad de cualquier diferencia falsa se quede en α. En este artículo cada par se compara con una prueba de Brown–Forsythe (una prueba t de dos muestras sobre las desviaciones absolutas respecto a las medianas) y los valores p se multiplican por el número de pares (Bonferroni). Otras implementaciones usan estadísticos por pares distintos, como los basados en el intervalo robusto de Bonett para una desviación estándar; la lógica es la misma. Una buena presentación también muestra un intervalo de confianza para la desviación estándar de cada grupo, ajustado por el número de grupos.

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
| Bartlett | 12.51 | 3 | 0.006 |
| Levene (media) | F = 6.52 | 3, 36 | 0.001 |
| Brown–Forsythe (mediana) | F = 6.14 | 3, 36 | 0.002 |

Las tres coinciden: los cabezales no comparten una misma varianza.

**¿Qué cabezales difieren?** Los intervalos de confianza del 95% con ajuste de Bonferroni para la desviación estándar de cada cabezal (teoría normal, cada uno al 98.75%) son de 0.61 a 2.15 mL para el cabezal 1, de 0.57 a 2.03 para el 2, de 1.08 a 3.83 para el 3 y de 0.31 a 1.09 para el 4. Las pruebas de Brown–Forsythe por pares, con los valores p multiplicados por 6:

| Par | Razón de desv. est. | P ajustado |
| --- | --- | --- |
| 3 vs 4 | 3.50 | 0.003 |
| 2 vs 3 | 0.53 | 0.110 |
| 1 vs 3 | 0.56 | 0.124 |
| 2 vs 4 | 1.85 | 0.336 |
| 1 vs 4 | 1.96 | 1.000 |
| 1 vs 2 | 1.06 | 1.000 |

## Cómo interpretar los resultados

- **Empieza por la prueba robusta.** El p = 0.002 de Brown–Forsythe no depende de la normalidad, así que la diferencia de dispersión es real.
- **Bartlett coincide aquí,** lo que también sugiere que no hay una desviación grave de la normalidad. Cuando Bartlett rechaza y Brown–Forsythe no, sospecha de valores atípicos o colas pesadas antes que de las varianzas.
- **Las pruebas por pares señalan al cabezal 3 contra el 4.** El cabezal 3 se dispersa unas 3.5 veces más que el 4. Los cabezales 1 y 2 quedan en medio y no se pueden separar de ninguno con diez botellas cada uno.
- **Actúa sobre el peor cabezal.** La desviación estándar de 1.7 mL del cabezal 3 es la que provoca los bajos llenados. Un sello de válvula gastado o una boquilla que gotea son causas típicas; revísalo primero.
- **Para el ANOVA de las medias,** varianzas desiguales como estas piden el ANOVA de Welch en lugar de la prueba F clásica.

## Errores comunes

- **Usar la prueba de Bartlett con datos no normales.** Reacciona a la forma de la distribución tanto como a la dispersión. Revisa con una [prueba de normalidad](learn:normality-test) o usa Brown–Forsythe.
- **Leer un valor p grande como prueba de varianzas iguales.** Con cinco o seis valores por grupo, incluso una diferencia del triple en la desviación estándar puede pasar sin detectarse.
- **Comparar rangos a ojo en una gráfica de caja y quedarse ahí.** Una [gráfica de caja](learn:boxplot) es un buen inicio, pero un solo valor atípico puede hacer que una caja parezca ancha.
- **Correr pruebas por pares sin ajustar.** Seis pares al 5% cada uno dan una probabilidad mucho mayor de una diferencia falsa.
- **Olvidar el orden en el tiempo.** Un cabezal cuya variación viene de una deriva necesita una gráfica de control, no solo una prueba de varianzas.

## Preguntas frecuentes

### ¿Qué prueba uso: Bartlett o Levene?

Usa Brown–Forsythe (Levene con medianas) por omisión, porque aguanta cuando los datos no son normales. Usa Bartlett cuando tengas confianza en que los datos son normales; entonces tiene más potencia.

### ¿Qué diferencia hay entre la prueba de Levene y la de Brown–Forsythe?

La prueba original de Levene usa desviaciones absolutas respecto a las medias de los grupos; Brown–Forsythe usa desviaciones respecto a las medianas, lo que la hace más robusta ante sesgo y valores atípicos. Mucha gente llama a las dos "prueba de Levene".

### ¿Necesito varianzas iguales para el ANOVA de un factor?

La prueba F clásica las supone, pero tolera diferencias moderadas cuando los grupos tienen el mismo tamaño. Con varianzas claramente desiguales, y sobre todo con grupos de distinto tamaño, usa el ANOVA de Welch.

### ¿Cuántas observaciones por grupo necesito?

Más que para comparar medias. Para dos grupos normales comparados con una prueba F con α = 0.05, diez valores por grupo dan cerca de 88% de potencia para detectar una razón del triple entre desviaciones estándar, mientras que una razón de 1.5 necesita unos 50 por grupo para 80% de potencia.
