---
title: Gráfica U′ de Laney: límites de defectos por unidad sin falsas alarmas
description: Cómo la gráfica U′ de Laney corrige los límites demasiado angostos de la gráfica U con muestras grandes, usando σ_z, con un ejemplo de una línea embotelladora.
slug: grafica-u-prima-de-laney
category: control-charts
tools: stat.control-charts.attributes.laney-u
related: u-chart, laney-p-chart, c-chart, individuals-chart, poisson-goodness-of-fit-test
updated: 2026-12-02
---

Una **gráfica U′ de Laney** (se lee "U prima") es una gráfica U de defectos por unidad cuyos límites toman en cuenta la sobredispersión, la variación extra de la tasa real de defectos de una muestra a otra. Cuando cada muestra abarca muchísimo producto, los límites basados en Poisson de una [gráfica U](learn:u-chart) normal quedan tan angostos que los cambios normales de un día a otro parecen causas especiales. La gráfica U′ mide esa variación extra con una gráfica de individuos de los valores z y ensancha los límites en esa medida. Es la contraparte para defectos por unidad de la [gráfica P′ de Laney](learn:laney-p-chart).

## En palabras sencillas

Una gráfica de defectos por unidad, como los defectos de etiqueta por cada mil botellas, normalmente fija sus líneas solo con el azar del conteo. Cuando cada día abarca decenas de miles de botellas esas líneas se vuelven muy angostas, y los cambios ordinarios de las condiciones de un día a otro parecen alarmas. La gráfica de Laney mide cuánto varían de verdad las tasas diarias y ensancha las líneas en esa medida, así que solo resaltan los días que son raros incluso con ese criterio.

## Cuándo usarla

- Graficas defectos por unidad (por cada 1,000 botellas, por km de cable, por cada 100 facturas) con muestras grandes, así que los conteos esperados por muestra son de decenas o cientos.
- Tu gráfica U muestra muchos puntos fuera de los límites, arriba y abajo, y la mayoría no tiene una causa identificable.
- Una [prueba de bondad de ajuste para Poisson](learn:poisson-goodness-of-fit-test) o una simple comparación de varianza y media sugiere que los conteos varían más de lo que permite el modelo de Poisson.

Con muestras pequeñas (unos cuantos defectos por punto), la gráfica U suele funcionar tal cual, y la gráfica U′ da casi los mismos límites.

## Cómo funciona

Parte de la gráfica U: uᵢ = cᵢ/nᵢ, ū = Σcᵢ/Σnᵢ y la desviación estándar de Poisson σ_uᵢ = √(ū/nᵢ).

1. Estandariza cada tasa: zᵢ = (uᵢ − ū) / σ_uᵢ.
2. Calcula los rangos móviles de los valores z y su promedio, y luego:

```formula
σ_z = MR̄_z / 1.128
```

3. Ensancha los límites de cada muestra por σ_z:

```formula
LCSᵢ = ū + 3 σ_uᵢ σ_z    LC = ū    LCIᵢ = máx(0, ū − 3 σ_uᵢ σ_z)
```

σ_z es la razón entre la variación real de una muestra a otra y la que predice el modelo de Poisson. Con σ_z = 1, la gráfica U′ es la gráfica U. Una σ_z mayor significa más variación entre muestras, que ahora los límites incluyen.

Usa las mismas pruebas que en la gráfica U, las pruebas 1 a 4 de las [pruebas de causas especiales](learn:special-cause-tests).

## Ejemplo

Una línea embotelladora de jugo usa una cámara para rechazar botellas con defectos de etiqueta: etiquetas chuecas o arrugadas, manchas de pegamento, etiquetas faltantes. La producción va de unas 39,000 a 62,000 botellas al día, así que el ingeniero de calidad grafica defectos por cada 1,000 botellas. Veinte días (n en miles de botellas, c en defectos):

| Día | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| n | 61 | 55 | 55 | 58 | 44 | 46 | 43 | 39 | 49 | 52 |
| c | 144 | 211 | 173 | 127 | 135 | 160 | 140 | 139 | 161 | 212 |

| Día | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| n | 62 | 41 | 62 | 55 | 49 | 46 | 55 | 49 | 44 | 62 |
| c | 222 | 239 | 142 | 118 | 129 | 126 | 188 | 125 | 125 | 162 |

ū = 3,178 / 1,027 = 3.094 defectos por cada 1,000 botellas. Para el día 1, σ_u1 = √(3.094/61) = 0.225, así que los límites de la gráfica U son 3.094 ± 0.676, de 2.42 a 3.77.

```chart
{"type": "control", "title": "Gráfica U de defectos de etiqueta por cada 1,000 botellas", "y": [2.36, 3.84, 3.15, 2.19, 3.07, 3.48, 3.26, 3.56, 3.29, 4.08, 3.58, 5.83, 2.29, 2.15, 2.63, 2.74, 3.42, 2.55, 2.84, 2.61], "center": 3.094, "ucl": [3.77, 3.81, 3.81, 3.79, 3.89, 3.87, 3.9, 3.94, 3.85, 3.83, 3.76, 3.92, 3.76, 3.81, 3.85, 3.87, 3.81, 3.85, 3.89, 3.76], "lcl": [2.42, 2.38, 2.38, 2.4, 2.3, 2.32, 2.29, 2.25, 2.34, 2.36, 2.42, 2.27, 2.42, 2.38, 2.34, 2.32, 2.38, 2.34, 2.3, 2.42], "xLabel": "Día", "yLabel": "Defectos por cada 1,000 botellas"}
```

La gráfica U marca 7 de 20 días: 2, 10 y 12 arriba, y 1, 4, 13 y 14 abajo. Los rangos móviles de los valores z promedian MR̄_z = 3.149, así que σ_z = 3.149 / 1.1284 = 2.79: las tasas diarias varían casi tres veces más de lo que explica el puro conteo de Poisson. Con el ajuste U′, los límites del día 1 quedan en 3.094 ± 3 × 0.225 × 2.79, de 1.21 a 4.98.

```chart
{"type": "control", "title": "Gráfica U′ de Laney de defectos de etiqueta por cada 1,000 botellas", "y": [2.36, 3.84, 3.15, 2.19, 3.07, 3.48, 3.26, 3.56, 3.29, 4.08, 3.58, 5.83, 2.29, 2.15, 2.63, 2.74, 3.42, 2.55, 2.84, 2.61], "center": 3.094, "ucl": [4.98, 5.08, 5.08, 5.03, 5.31, 5.27, 5.34, 5.45, 5.2, 5.14, 4.96, 5.39, 4.96, 5.08, 5.2, 5.27, 5.08, 5.2, 5.31, 4.96], "lcl": [1.21, 1.11, 1.11, 1.16, 0.87, 0.92, 0.85, 0.74, 0.99, 1.05, 1.22, 0.79, 1.22, 1.11, 0.99, 0.92, 1.11, 0.99, 0.87, 1.22], "xLabel": "Día", "yLabel": "Defectos por cada 1,000 botellas"}
```

Solo el día 12 sigue fuera: 239 defectos en 41,000 botellas, una tasa de 5.83 contra un límite superior U′ de 5.39. Ese día falló el controlador del calentador de pegamento de la etiquetadora y el pegamento salió frío, manchando las etiquetas. Los otros seis días eran parte de la variación rutinaria, que viene de cambios de lote de botellas y etiquetas, velocidades de línea y mezcla de productos. Después de la reparación, el día 12 sale de la base: ū = 2.981 y σ_z = 2.21.

## Cómo interpretar los resultados

### En palabras sencillas

La gráfica común marcó 7 de los 20 días, pero las tasas diarias varían casi tres veces más de lo que explica solo el azar del conteo. Con las líneas ensanchadas en esa medida, solo el día 12 queda fuera, con 5.8 defectos por cada mil botellas: el día en que falló el calentador del pegamento y el pegamento salió frío. Los otros seis días fueron parte de la variación de rutina que viene de cambios de lotes de botellas y etiquetas, de velocidad de la línea y de producto. Después de la reparación, fija nuevas líneas sin el día 12. La gran variación de un día a otro merece por sí misma un proyecto: encontrar qué condiciones suben la tasa de defectos la bajaría todos los días.

### Los detalles

- **Revisa primero σ_z.** Cerca de 1, el modelo de Poisson se ajusta y la gráfica U está bien. Muy por encima de 1, la gráfica U′ da los límites honestos.
- **Los puntos fuera de los límites U′** son inusuales aun después de tomar en cuenta la variación rutinaria de un día a otro, así que investígalos.
- **Una σ_z grande es información en sí misma.** Dice que la tasa de defectos depende de condiciones que cambian de un día a otro. Encontrar esas condiciones es un proyecto de mejora, no apagar incendios.
- **Los límites siguen cambiando con nᵢ**, porque la parte de Poisson de la variación sigue dependiendo de la cantidad inspeccionada.
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas de atributos › Gráfica U′ de Laney, con los defectos como conteos y los miles de botellas como tamaños de subgrupo en una columna, da ū 3.0945, MR̄_z 3.149 y σ_z 2.79, los límites del día 1 de 1.21 a 4.98, y solo el día 12 fuera de su límite superior de 5.39. Sin el día 12 da ū 2.981 y σ_z 2.21.

## Errores comunes

- **Restarle importancia a una σ_z grande.** Los límites anchos son honestos, no buenos. Una tasa que cambia al doble entre días cuesta dinero.
- **Dejar causas especiales en la base.** Inflan MR̄_z. Quita los días con causa conocida y recalcula, como en el ejemplo.
- **Graficar en un orden distinto al del tiempo.** El rango móvil supone muestras consecutivas.
- **Mezclar productos muy distintos en una gráfica.** Si dos productos tienen tasas de defectos distintas, alternarlos infla σ_z. Grafícalos por separado o usa una estandarización al estilo de la [gráfica Z-MR](learn:z-mr-chart).

## Preguntas frecuentes

### ¿Cuándo es mejor una gráfica U′ de Laney que una gráfica U?

Cuando las muestras son grandes y los conteos varían más de lo que predice el modelo de Poisson. Una revisión rápida es la propia gráfica U: si un tercio de los puntos queda fuera de los límites, de ambos lados, y no se encuentran causas, es probable que haya sobredispersión.

### ¿Qué significa σ_z = 2.79?

Que las tasas estandarizadas varían 2.79 veces más de lo que variarían si los defectos de cada día fueran solo ruido de Poisson alrededor de una tasa fija. Los límites U′ quedan 2.79 veces más lejos de la línea central que los de la gráfica U.

### ¿La gráfica U′ de Laney es lo mismo que una gráfica de individuos de las tasas?

No del todo. Una [gráfica de individuos](learn:individuals-chart) de las uᵢ ignora los tamaños de muestra. La gráfica U′ conserva la parte de Poisson, así que las muestras chicas siguen teniendo límites más anchos, y la multiplica por σ_z para la parte entre muestras.
