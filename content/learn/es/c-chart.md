---
title: Gráfica C: gráfica de control para el número de defectos
description: Cómo la gráfica C sigue el número de defectos por unidad cuando las unidades son del mismo tamaño, por qué sus límites son c̄ ± 3√c̄ y un ejemplo con 30 puertas.
slug: grafica-c
category: control-charts
tools: stat.control-charts.attributes.c
related: u-chart, np-chart, laney-u-chart, pareto-chart, special-cause-tests
updated: 2026-12-02
---

Una **gráfica C** muestra el número de defectos encontrados en cada unidad de inspección a lo largo del tiempo, cuando todas las unidades ofrecen la misma oportunidad de defectos: la misma pieza, la misma área, la misma longitud. A diferencia de un conteo de pasa/no pasa, una unidad puede tener muchos defectos. Los límites de la gráfica salen de la distribución de Poisson, cuya desviación estándar es la raíz cuadrada de su media.

## En palabras sencillas

Algunos artículos pueden tener muchos defectos a la vez: una puerta puede tener tres motas de polvo y un escurrimiento en la pintura. Una gráfica C muestra cuántos defectos tiene cada artículo, uno tras otro, cuando todos los artículos son del mismo tamaño y tipo. Sus líneas marcan el rango de cuentas que produce la variación ordinaria de todos los días, así que una cuenta fuera de ellas, o una racha larga de un lado del promedio, quiere decir que algo cambió.

## Cuándo usarla

- Cuentas defectos (fallas, manchas, errores), y una unidad puede tener cualquier cantidad.
- La unidad de inspección es del mismo tamaño cada vez: una puerta de un modelo dado, un rollo de tela de 50 m, un formato estándar.
- Los defectos ocurren de forma independiente y a una tasa constante cuando el proceso es estable, que es lo que supone el modelo de Poisson.

Si el tamaño de la unidad de inspección cambia (rollos de distintas longitudes, lotes de distintos tamaños), usa la [gráfica U](learn:u-chart). Si cada artículo simplemente es bueno o malo, usa la [gráfica NP](learn:np-chart) o la [gráfica P](learn:p-chart). Si los conteos son grandes y la gráfica marca demasiados puntos, los datos pueden tener sobredispersión; consulta la [gráfica U′ de Laney](learn:laney-u-chart).

## Cómo funciona

Con cᵢ defectos en la unidad i, para m unidades:

```formula
c̄ = Σcᵢ / m
LCS = c̄ + 3√c̄    LC = c̄    LCI = máx(0, c̄ − 3√c̄)
```

En un conteo de Poisson la varianza es igual a la media, así que √c̄ es la desviación estándar estimada. El límite inferior vale 0 siempre que c̄ sea menor que 9, así que con tasas de defectos bajas solo un cambio hacia arriba puede producir un punto fuera de los límites; una racha bajo la línea central es la única forma en que la gráfica muestra una mejora.

Usa las pruebas 1 a 4 de las [pruebas de causas especiales](learn:special-cause-tests). Con c̄ pequeña, la distribución de Poisson es asimétrica y discreta, así que no se usan las pruebas de zonas. Los conteos justo sobre la línea central son raros salvo que c̄ sea un número entero; cuando ocurren, no rompen ni alargan una racha.

## Ejemplo

Una planta de gabinetes de cocina aplica laca a puertas de MDF de un solo modelo, de 600 × 400 mm. Cada media hora, un auditor lleva una puerta a una cabina de luz y cuenta los defectos del acabado: grumos de polvo, cráteres y escurrimientos. Las primeras 20 puertas forman la base:

| Puertas 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 2, 5, 2, 4, 3 | 1, 7, 5, 1, 2 | 8, 9, 2, 6, 9 | 4, 5, 3, 4, 5 |

Las 20 puertas suman 87 defectos: c̄ = 87/20 = 4.35.

- LCS = 4.35 + 3√4.35 = 4.35 + 6.26 = 10.61.
- LCI = 4.35 − 6.26 es negativo, así que LCI = 0.

La auditoría sigue con los mismos límites. Las puertas 21 a 30 tienen 7, 6, 6, 5, 6, 6, 7, 7, 5 y 3 defectos.

```chart
{"type": "control", "title": "Gráfica C de defectos de pintura por puerta", "y": [2, 5, 2, 4, 3, 1, 7, 5, 1, 2, 8, 9, 2, 6, 9, 4, 5, 3, 4, 5, 7, 6, 6, 5, 6, 6, 7, 7, 5, 3], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2", "2", null], "center": 4.35, "ucl": 10.61, "lcl": 0, "xLabel": "Puerta", "yLabel": "Defectos"}
```

Ninguna puerta pasa de 10 defectos, así que la prueba 1 nunca se activa. Pero de la puerta 20 a la 28, nueve puertas seguidas quedan arriba de la línea central de 4.35, y la prueba 2 da una señal en la puerta 28. Las puertas 21 a 30 promedian 5.8 defectos, un tercio más que la base. La mayoría de los defectos de más eran grumos de polvo. El filtro de entrada de la cabina estaba casi tapado, así que la cabina había perdido la ligera presión positiva que mantiene fuera el polvo. Se cambió el filtro, y el auditor anotó la causa en la gráfica.

## Cómo interpretar los resultados

### En palabras sencillas

Ninguna puerta tuvo más de 10 defectos, la cuenta más alta que explica la variación ordinaria, pero de la puerta 20 a la 28 nueve puertas seguidas tuvieron más defectos que los 4.35 de siempre. Una racha así rara vez pasa por azar, y avisó que la tasa de defectos había subido: las puertas 21 a 30 promediaron 5.8 defectos, cerca de un tercio más. La mayoría de los defectos extra fueron polvo, y la causa fue un filtro de la cabina casi tapado, que se cambió.

### Los detalles

- **Un conteo arriba del LCS** indica muchos más defectos de lo normal en esa unidad: un evento de contaminación, un problema de material, un paso omitido.
- **Una racha arriba de la línea central** indica que la tasa de defectos subió, como en el ejemplo, aunque ninguna unidad sola se vea alarmante.
- **Una racha abajo de la línea central** indica que la tasa bajó. Con LCI = 0, es la única forma en que se ve una mejora.
- **La línea central es la tasa de defectos del proceso.** Si 4.35 defectos por puerta son demasiados, usa un [diagrama de Pareto](learn:pareto-chart) de los tipos de defecto para decidir qué causa atacar primero.

## Errores comunes

- **Unidades de inspección desiguales.** Si algunas puertas son más grandes, o el auditor a veces revisa dos puertas juntas, los conteos no son comparables. Usa la gráfica U con el área como tamaño de unidad.
- **Contar defectuosos en lugar de defectos.** Una puerta con 7 grumos son 7 defectos, no 1.
- **Defectos agrupados.** Si los defectos llegan en ráfagas (una sola salpicadura crea diez manchas), los conteos varían más de lo que permite el modelo de Poisson y la gráfica C marca demasiados puntos. Cuenta la ráfaga como un evento, o usa un modelo que permita sobredispersión.
- **Usar la gráfica C cuando los defectos son muy raros.** Si la mayoría de las unidades tienen cero defectos, la gráfica dice poco. Grafica el tiempo o las unidades entre defectos con una [gráfica T](learn:t-chart-rare-events) o una [gráfica G](learn:g-chart).

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica C y una gráfica U?

La gráfica C muestra el conteo de defectos por unidad y necesita unidades del mismo tamaño. La [gráfica U](learn:u-chart) muestra los defectos por unidad de tamaño (por m², por 100 m, por tarjeta) y permite que la cantidad inspeccionada cambie de una muestra a otra.

### ¿Por qué la desviación estándar es √c̄?

La gráfica C supone que el conteo de defectos sigue una distribución de Poisson. En esa distribución la varianza es igual a la media, así que la desviación estándar es la raíz cuadrada de la media.

### ¿Cómo reviso si mis datos siguen una distribución de Poisson?

Compara la varianza de los conteos con su media; en datos de Poisson deben ser parecidas. Una [prueba de bondad de ajuste para Poisson](learn:poisson-goodness-of-fit-test) da una revisión formal.

### ¿Por qué no hay límite de control inferior?

Porque c̄ − 3√c̄ es negativo siempre que c̄ sea menor que 9. Entonces el límite inferior se fija en cero, porque un conteo no puede ser negativo.
