---
title: Gráfica U: gráfica de control de defectos por unidad
description: Cómo la gráfica U sigue los defectos por unidad cuando cambia la cantidad inspeccionada, cómo varían sus límites con cada muestra y un ejemplo con rollos de tela.
slug: grafica-u
category: control-charts
tools: stat.control-charts.attributes.u
related: c-chart, p-chart, laney-u-chart, poisson-goodness-of-fit-test, special-cause-tests
updated: 2026-12-02
---

Una **gráfica U** muestra el número de defectos por unidad de inspección, como fallas por cada 100 m de tela o errores por cada 100 pedidos, cuando la cantidad inspeccionada cambia de una muestra a otra. Divide el conteo de defectos de cada muestra entre su tamaño para que las muestras sean comparables, y da a cada muestra sus propios límites de control: más angostos para muestras grandes, más anchos para las chicas.

## En palabras sencillas

Cuando la cantidad inspeccionada cambia de una muestra a otra, como rollos de tela de distintos largos, los conteos crudos de defectos no se pueden comparar: un rollo largo naturalmente tiene más fallas. Esta gráfica divide cada conteo entre la cantidad inspeccionada, por ejemplo fallas por cada 100 metros, y le da a cada muestra sus propias líneas que marcan qué tan alta suele ser esa tasa de forma ordinaria: más abiertas para muestras pequeñas y más cerradas para grandes, porque la tasa de un rollo corto se mueve más por azar.

## Cuándo usarla

- Cuentas defectos, y un artículo o un área inspeccionada puede tener cualquier cantidad.
- La cantidad inspeccionada cambia: rollos de distintas longitudes, lotes de distintos tamaños, días con distinto número de pedidos.
- Quieres una comparación justa entre muestras, para no culpar a un rollo grande con muchas fallas solo por ser grande.

Si todas las muestras son del mismo tamaño, la [gráfica C](learn:c-chart) muestra los conteos directos y es más sencilla. Si los artículos solo son buenos o malos, usa la [gráfica P](learn:p-chart). Con muestras muy grandes, donde hasta cambios reales pequeños en la tasa sacan puntos de los límites, consulta la [gráfica U′ de Laney](learn:laney-u-chart).

## Cómo funciona

Para la muestra i, con cᵢ defectos encontrados en nᵢ unidades de tamaño (aquí, unidades de 100 m):

```formula
uᵢ = cᵢ / nᵢ
ū = Σcᵢ / Σnᵢ
LCSᵢ = ū + 3√(ū / nᵢ)    LCIᵢ = máx(0, ū − 3√(ū / nᵢ))
```

El modelo es de Poisson: el conteo en nᵢ unidades tiene media y varianza ūnᵢ, así que la tasa uᵢ tiene desviación estándar √(ū/nᵢ). Fíjate en que ū es el total de defectos entre el tamaño total, no el promedio de las uᵢ.

La unidad que elijas (por metro, por 100 m, por km) cambia los números del eje pero no qué puntos dan señal.

Usa las pruebas 1 a 4 de las [pruebas de causas especiales](learn:special-cause-tests), calculadas sobre los valores estandarizados (uᵢ − ū)/√(ū/nᵢ) cuando los límites cambian.

## Ejemplo

Una tejeduría revisa cada rollo de sarga de algodón en una mesa de inspección y registra las fallas: hilos rotos, motas e hilos flotantes. Los rollos se cortan a distintas longitudes según los pedidos. Veinte rollos consecutivos:

| Rollo | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Longitud (m) | 250 | 270 | 370 | 180 | 290 | 260 | 310 | 360 | 230 | 180 |
| Fallas | 5 | 8 | 6 | 7 | 6 | 12 | 10 | 7 | 4 | 3 |

| Rollo | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Longitud (m) | 400 | 150 | 390 | 190 | 230 | 160 | 160 | 210 | 400 | 250 |
| Fallas | 14 | 10 | 8 | 2 | 6 | 3 | 3 | 7 | 5 | 5 |

En total hay 131 fallas en 5,240 m, o 52.4 unidades de 100 m: ū = 131 / 52.4 = 2.50 fallas por cada 100 m.

- Rollo 11 (n = 4.0): u = 14 / 4.0 = 3.50. LCS = 2.50 + 3√(2.50/4.0) = 4.87.
- Rollo 12 (n = 1.5): u = 10 / 1.5 = 6.67. LCS = 2.50 + 3√(2.50/1.5) = 6.37.

```chart
{"type": "control", "title": "Gráfica U de fallas de tejido por cada 100 m", "y": [2.0, 2.96, 1.62, 3.89, 2.07, 4.62, 3.23, 1.94, 1.74, 1.67, 3.5, 6.67, 2.05, 1.05, 2.61, 1.88, 1.88, 3.33, 1.25, 2.0], "center": 2.5, "ucl": [5.5, 5.39, 4.97, 6.04, 5.29, 5.44, 5.19, 5.0, 5.63, 6.04, 4.87, 6.37, 4.9, 5.94, 5.63, 6.25, 6.25, 5.77, 4.87, 5.5], "lcl": [0.0, 0.0, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.13, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.13, 0.0], "xLabel": "Rollo", "yLabel": "Fallas por cada 100 m"}
```

El rollo 11 tuvo más fallas (14), pero también fue de los más largos, y su tasa queda dentro de sus límites. El rollo 12 tuvo menos fallas (10) en solo 150 m, y su tasa supera su límite. La bitácora del telar muestra que el rollo 12 se tejió mientras fallaba un paraurdimbre, así que los hilos rotos siguieron varios metros antes de que el telar se detuviera. Después de la reparación, el rollo 12 sale de la base: ū = 121 / 50.9 = 2.38 fallas por cada 100 m.

## Cómo interpretar los resultados

### En palabras sencillas

La fábrica promedia 2.5 fallas por cada 100 metros. El rollo 11 tuvo más fallas, 14, pero también fue de los más largos, y su tasa queda dentro de su propio rango. El rollo 12 tuvo solo 10 fallas, pero en apenas 150 metros, y su tasa queda arriba de su línea superior. La bitácora del telar lo explica: un paro de urdimbre defectuoso dejó que los hilos rotos siguieran corriendo. Con el rollo 12 apartado después de la reparación, la tasa usual es 2.38. Si esa tasa es demasiado alta para el cliente, reaccionar a rollos sueltos no lo arreglará; tiene que cambiar el sistema de tejido mismo.

### Los detalles

- **Una tasa arriba de su propio LCS** indica que esa muestra tuvo más defectos de los que explica su tamaño. Compárala con su propio límite, no con los de sus vecinas.
- **Los escalones en los límites** vienen de los tamaños de muestra. Los rollos cortos tienen límites anchos porque unas pocas fallas cambian mucho su tasa.
- **Rachas de un lado de la línea central** muestran un cambio en la tasa de defectos de fondo.
- **ū es la tasa de defectos del proceso.** Para el cliente, 2.5 fallas por cada 100 m puede ser el verdadero problema; bajarla es un cambio de sistema, no una reacción a rollos sueltos.

## Errores comunes

- **Comparar conteos directos entre muestras de distinto tamaño.** El rollo 11 parecía el peor por conteo y no lo era; el rollo 12 parecía normal y no lo era.
- **Promediar las uᵢ para obtener ū.** Eso le da a los rollos cortos el mismo peso que a los largos. Usa el total de defectos entre el tamaño total.
- **Usar un solo juego de límites para todas las muestras.** Con tamaños de 150 m a 400 m, los límites cambian mucho.
- **Ignorar la sobredispersión.** Si muchos puntos quedan fuera de los límites y el proceso parece normal, los defectos pueden venir agrupados o la tasa puede moverse un poco de un día a otro. Revisa los conteos contra el modelo de Poisson con una [prueba de bondad de ajuste](learn:poisson-goodness-of-fit-test) y considera la [gráfica U′ de Laney](learn:laney-u-chart).

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica U y una gráfica C?

La [gráfica C](learn:c-chart) muestra el conteo de defectos y necesita una unidad de inspección constante. La gráfica U muestra los defectos por unidad y permite que la cantidad inspeccionada cambie. Con tamaños iguales, muestran el mismo patrón.

### ¿Qué tamaño de unidad elijo?

Cualquiera que sea cómodo: por metro, por 100 m, por tarjeta, por cada 1,000 pedidos. Elige un tamaño que dé números fáciles de leer, a menudo de uno a unos cuantos defectos por unidad. Las señales no cambian.

### ¿Una gráfica U puede tener límite de control inferior?

Sí, cuando ū × nᵢ es mayor que 9, el límite inferior queda arriba de cero. En el ejemplo, los rollos más largos tienen límites inferiores positivos pequeños (0.13 para 400 m).

### ¿Qué diferencia hay entre una gráfica U y una gráfica P?

Una gráfica P cuenta artículos defectuosos, cada uno bueno o malo, de un número conocido de artículos. Una gráfica U cuenta defectos, sin límite superior por artículo. Usa la que corresponda a cómo cuentas.
