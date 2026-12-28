---
title: ANOVA de un factor: prueba F, Tukey, Dunnett y más
description: Cómo el ANOVA de un factor compara varias medias, cómo leer la tabla ANOVA y en qué se distinguen las comparaciones de Tukey, Fisher, Dunnett y MCB de Hsu.
slug: anova-de-un-factor
category: anova
tools: stat.anova.one-way
related: two-sample-t-test, test-for-equal-variances, analysis-of-means, kruskal-wallis, general-linear-model, sample-size-one-way-anova
updated: 2026-12-27
---

El **análisis de varianza (ANOVA) de un factor** prueba si las medias de tres o más grupos difieren, como la resistencia de piezas de cuatro proveedores o la producción de cinco máquinas. Compara la dispersión entre las medias de los grupos con la dispersión dentro de los grupos en una sola prueba F. Cuando la prueba F dice que las medias difieren, un método de comparaciones múltiples te dice cuáles, manteniendo bajo control la probabilidad total de una falsa alarma.

## En palabras sencillas

Esta prueba compara a la vez los promedios de tres o más grupos, como la resistencia de piezas de cuatro proveedores. Pregunta si los promedios están más separados de lo que la dispersión dentro de cada grupo explicaría por azar. Si lo están, comparaciones posteriores muestran qué grupos difieren de cuáles, manteniendo baja la probabilidad total de una falsa alarma, ya que comparar muchos pares la sube.

## Cuándo usarlo

- Tienes un factor categórico (proveedor, máquina, turno, receta) con tres o más niveles y una respuesta continua.
- Quieres una sola prueba en lugar de muchas [pruebas t de 2 muestras](learn:two-sample-t-test), que inflarían la probabilidad de una diferencia falsa.
- Necesitas saber qué niveles difieren, comparar opciones nuevas con la actual o elegir la mejor.

Si los datos están lejos de ser normales o tienen valores atípicos, considera [Kruskal-Wallis](learn:kruskal-wallis). Para dos o más factores, o datos desbalanceados con covariables, usa el [modelo lineal general](learn:general-linear-model). Para comparar cada grupo con la media general en una gráfica, consulta el [análisis de medias](learn:analysis-of-means).

## Cómo funciona

Con k grupos, nᵢ valores en el grupo i, medias de grupo ȳᵢ y media general ȳ, la variación total se divide en dos:

```formula
SC(Factor) = Σ nᵢ (ȳᵢ − ȳ)²        SC(Error) = Σᵢ Σⱼ (yᵢⱼ − ȳᵢ)²
```

Cada una dividida entre sus grados de libertad (k − 1 y N − k) da un cuadrado medio, y su cociente es el estadístico F:

```formula
F = CM(Factor) / CM(Error)
```

Si todas las medias verdaderas son iguales, F sigue una distribución F con (k − 1, N − k) grados de libertad; una F grande da un valor p pequeño. La desviación estándar combinada S = √CM(Error) es la dispersión dentro de los grupos, suponiendo que todos tienen la misma varianza.

La prueba F solo dice que al menos una media difiere. Luego, cuatro métodos comunes comparan las medias. Cada uno responde una pregunta distinta:

| Método | Pregunta | Valor crítico |
| --- | --- | --- |
| Tukey | ¿Qué pares difieren? (todos los pares, tasa de error de la familia α) | Rango estudentizado q |
| LSD de Fisher | ¿Qué pares difieren? (cada par a α, sin protección de familia) | t |
| Dunnett | ¿Qué niveles difieren de un control? | Valor bilateral de Dunnett |
| MCB de Hsu | ¿Qué niveles podrían ser el mejor? | Valor unilateral de Dunnett |

La tasa de error de la familia es la probabilidad de al menos una diferencia falsa entre todas las comparaciones. Tukey, Dunnett y MCB la mantienen en α; Fisher solo mantiene en α cada comparación individual. Con grupos del mismo tamaño n, la mitad del ancho de cada intervalo para una diferencia de dos medias es el valor crítico por S√(2/n), salvo el de Tukey, que es q·S/√n.

El ANOVA de un factor de StatLab da los cuatro, y las comparaciones de Games-Howell de todos los pares cuando no se suponen iguales las varianzas de los grupos. Para las de Dunnett, nombra el nivel de control y elige, antes de ver los datos, si cuenta cualquier diferencia o solo una media mayor o una menor. Para las de Hsu, di si la mejor media es la más grande o la más pequeña. StatLab calcula los valores críticos de Dunnett exactos con grupos de cualquier tamaño, mientras que las tablas impresas solo valen con tamaños iguales; con tamaños distintos, cada nivel tiene su propio valor crítico en las comparaciones de Hsu.

## Ejemplo

Una planta de empaque prueba sellos térmicos de una bolsa hecha con película de su proveedor actual, A, y de tres candidatos, B, C y D. Se jalan seis bolsas por proveedor en un tensiómetro; resistencia al pelado en N/15 mm (más es mejor):

| Proveedor | Resistencia al pelado (N/15 mm) | Media | Desv. est. |
| --- | --- | --- | --- |
| A (actual) | 50.4, 51.6, 56.0, 53.6, 48.1, 52.0 | 51.95 | 2.70 |
| B | 54.0, 55.9, 51.6, 56.1, 56.1, 59.3 | 55.50 | 2.56 |
| C | 50.8, 51.2, 46.4, 55.4, 45.4, 52.6 | 50.30 | 3.78 |
| D | 55.7, 54.4, 54.9, 54.9, 57.4, 56.2 | 55.58 | 1.10 |

```chart
{"type": "boxplot", "title": "Resistencia al pelado por proveedor de película", "groups": [{"name": "A", "values": [50.4, 51.6, 56.0, 53.6, 48.1, 52.0]}, {"name": "B", "values": [54.0, 55.9, 51.6, 56.1, 56.1, 59.3]}, {"name": "C", "values": [50.8, 51.2, 46.4, 55.4, 45.4, 52.6]}, {"name": "D", "values": [55.7, 54.4, 54.9, 54.9, 57.4, 56.2]}], "yLabel": "Resistencia al pelado (N/15 mm)"}
```

| Fuente | GL | SC | CM | F | P |
| --- | --- | --- | --- | --- | --- |
| Proveedor | 3 | 125.23 | 41.74 | 5.68 | 0.006 |
| Error | 20 | 146.86 | 7.343 | | |
| Total | 23 | 272.09 | | | |

S = 2.710, R² = 46.0%, R² (ajustado) = 37.9%. Las medias no son todas iguales (p = 0.006).

**Comparaciones con 95% de confianza de familia** (valores críticos para 4 grupos y 20 grados de libertad del error: q de Tukey = 3.958, Dunnett bilateral 2.540, unilateral 2.192; Fisher usa t = 2.086 por comparación):

| Diferencia | Estimación | IC 95% de Tukey | P ajustado de Tukey | P de Fisher |
| --- | --- | --- | --- | --- |
| B − A | 3.55 | −0.83 a 7.93 | 0.139 | 0.034 |
| C − A | −1.65 | −6.03 a 2.73 | 0.720 | 0.304 |
| D − A | 3.63 | −0.75 a 8.01 | 0.126 | 0.031 |
| C − B | −5.20 | −9.58 a −0.82 | 0.016 | 0.003 |
| D − B | 0.08 | −4.30 a 4.46 | 1.000 | 0.958 |
| D − C | 5.28 | 0.90 a 9.66 | 0.015 | 0.003 |

**Dunnett, contra A:** B − A, IC del 95% de −0.42 a 7.52 (p ajustado = 0.086); C − A, de −5.62 a 2.32 (p = 0.596); D − A, de −0.34 a 7.61 (p = 0.078). Unilateral, buscando solo películas más resistentes que A: B − A de al menos 0.12 (p = 0.043) y D − A de al menos 0.20 (p = 0.039).

**MCB de Hsu, más es mejor** (cada media menos la mejor de las otras): A, −7.06 a 0 (p = 0.039); B, −3.51 a 3.35 (p = 0.730); C, −8.71 a 0 (p = 0.004); D, −3.35 a 3.51 (p = 0.730).

## Cómo interpretar los resultados

### En palabras sencillas

Los proveedores no dan todos la misma resistencia al desprendimiento: el valor p, la probabilidad de promedios así de separados si las cuatro películas fueran iguales, es 0.006. Las comparaciones por pares cuidadosas encuentran solo dos diferencias claras: la película C es más débil que las películas B y D. Las películas B y D parecen mejores que la película actual A, por unos 3.6 N por cada 15 mm, pero seis bolsas de cada una no bastan para probarlo una vez que todos los pares se protegen contra falsas alarmas. B y D siguen siendo las mejores candidatas y no se pueden distinguir. Haz una prueba de confirmación con más bolsas de B o D contra A; la menor dispersión de D es un punto a favor para un sello.

### Los detalles

- **Tukey:** solo C contra B y D contra C son claramente distintos. B y D quizá sean mejores que A, pero seis bolsas por proveedor no alcanzan a demostrarlo con los seis pares protegidos.
- **Fisher:** declara cuatro diferencias, incluidas B y D sobre A. Con seis comparaciones, cada una al 5%, la probabilidad de al menos una diferencia falsa es de cerca de 19% (confianza de familia de 80.8%), así que toma sus hallazgos extra como pistas.
- **Dunnett:** el método correcto si la única pregunta es "¿algún candidato es mejor que nuestra película actual?". Es más fino que Tukey porque hace tres comparaciones, no seis: p = 0.086 para B y 0.078 para D. Sugerente, no demostrado. Si la planta hubiera decidido antes de la prueba que solo importa una película más resistente, las comparaciones unilaterales mostrarían a B y a D más resistentes que A; elegir ese lado después de ver los números duplicaría el riesgo de una falsa alarma.
- **MCB de Hsu:** un intervalo cuyo límite superior es 0 descarta ese nivel como el mejor. A y C quedan descartados; B y D siguen como candidatos, y los datos no pueden separarlos.
- **La decisión:** elige B o D para una corrida de confirmación con más bolsas contra A. D además tiene la menor dispersión, lo que importa en un sello.

## Errores comunes

- **Correr muchas pruebas t.** Con cuatro grupos, seis pruebas separadas al 5% tienen cerca de 19% de probabilidad de al menos una diferencia falsa.
- **Elegir el método de comparación después de ver los resultados.** Decide entre Tukey, Dunnett o MCB a partir de la pregunta, antes de tener los datos.
- **Ignorar varianzas desiguales.** La desviación estándar del proveedor C es 3.4 veces la de D. Revísalo con una [prueba de varianzas iguales](learn:test-for-equal-variances); si difieren mucho, usa el ANOVA de Welch y las comparaciones de Games–Howell.
- **Leer "no significativo" como "igual".** Tukey no separa A de B aquí, pero el intervalo llega hasta 7.9 N/15 mm. La respuesta es una muestra más grande; consulta [tamaño de muestra para ANOVA de un factor](learn:sample-size-one-way-anova).
- **Saltarse los residuos.** Revisa una gráfica de probabilidad normal y una gráfica de residuos en orden de corrida.

## Preguntas frecuentes

### ¿Qué significa el valor F?

Es el cociente entre la variación de las medias de los grupos y la variación dentro de los grupos, cada una por grado de libertad. Cerca de 1 significa que las medias de los grupos no difieren más de lo que produciría el azar.

### ¿Uso Tukey o Fisher?

Tukey cuando comparas todos los pares y quieres controlar las falsas alarmas en todo el conjunto. Fisher solo para unas pocas comparaciones planeadas, o como filtro después de una prueba F significativa, sabiendo que encuentra más diferencias, incluidas algunas falsas.

### ¿Cuándo uso Dunnett en lugar de Tukey?

Cuando un nivel es un control o el estándar actual y solo te importa cada otro nivel contra él. Menos comparaciones dan intervalos más angostos.

### ¿Qué me dice el MCB de Hsu que los otros no?

Qué niveles se pueden descartar como el mejor (o el peor) y cuáles siguen siendo candidatos. Está hecho para elegir un ganador.
