---
title: Gráfica P′ de Laney: límites de gráfica P para muestras grandes
description: Por qué las gráficas P con muestras grandes marcan demasiados puntos, cómo la gráfica P′ de Laney ensancha los límites con σ_z y un ejemplo de centro de llamadas.
slug: grafica-p-prima-de-laney
category: control-charts
tools: stat.control-charts.attributes.laney-p
related: p-chart, laney-u-chart, individuals-chart, np-chart, common-vs-special-cause-variation
updated: 2026-12-02
---

Una **gráfica P′ de Laney** (se lee "P prima") es una gráfica P con límites ajustados por sobredispersión: la variación de un día a otro en la proporción real que el modelo binomial no incluye. Con muestras grandes, una [gráfica P](learn:p-chart) normal tiene límites muy angostos y marca muchos puntos aunque no haya pasado nada especial. La gráfica P′ mide cuánto varían de verdad las proporciones de una muestra a otra, con una gráfica de individuos de sus valores z, y ensancha los límites en esa medida. David Laney publicó el método en 2002.

## En palabras sencillas

Una gráfica de proporciones, como la proporción de llamadas abandonadas cada día, normalmente fija sus líneas solo con el azar del conteo. Con miles de llamadas al día esas líneas se vuelven muy angostas, y los cambios ordinarios de las condiciones de un día a otro parecen alarmas. La gráfica de Laney mide cuánto varían de verdad las proporciones de un día a otro y ensancha las líneas en esa medida, así que solo resaltan los días que son raros incluso con ese criterio.

## Cuándo usarla

- Graficas proporciones (artículos defectuosos, llamadas abandonadas, envíos tardíos) con muestras grandes, por lo general de cientos a miles por punto.
- En una gráfica P, muchos puntos caen fuera de los límites, pero la investigación no encuentra causa especial para la mayoría.
- Es creíble que la tasa real se mueva un poco de un día a otro por razones normales: mezcla de productos, clima, clientes, personal.

Si las muestras son pequeñas o medianas y la gráfica P se comporta bien, quédate con la gráfica P. Para defectos por unidad con muestras grandes, la misma idea se aplica en la [gráfica U′ de Laney](learn:laney-u-chart).

## Cómo funciona

Empieza como en una gráfica P: pᵢ = xᵢ/nᵢ, p̄ = Σxᵢ/Σnᵢ y la desviación estándar binomial de cada muestra, σ_pᵢ = √(p̄(1 − p̄)/nᵢ).

1. Convierte cada proporción en un valor z: zᵢ = (pᵢ − p̄) / σ_pᵢ. En una gráfica P, son las distancias a la línea central en errores estándar.
2. Trata los valores z como valores individuales y mide su dispersión con el rango móvil, como en una [gráfica de individuos](learn:individuals-chart):

```formula
σ_z = MR̄_z / 1.128,   MR̄_z = promedio de |zᵢ − zᵢ₋₁|
```

3. Ensancha los límites binomiales de cada muestra por σ_z:

```formula
LCSᵢ = p̄ + 3 σ_pᵢ σ_z    LC = p̄    LCIᵢ = máx(0, p̄ − 3 σ_pᵢ σ_z)
```

Si el modelo binomial fuera exacto, los valores z tendrían desviación estándar 1, σ_z quedaría cerca de 1 y la gráfica P′ coincidiría con la gráfica P. Una σ_z de 2 dice que las proporciones varían el doble de lo que explica el muestreo binomial. Los límites siguen cambiando con nᵢ, como en la gráfica P.

Aplica las mismas pruebas que en la gráfica P, las pruebas 1 a 4 de las [pruebas de causas especiales](learn:special-cause-tests).

## Ejemplo

Un centro de atención telefónica sigue la proporción de llamadas abandonadas antes de que conteste un agente. Veinte días hábiles:

| Día | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Llamadas | 1950 | 3088 | 3044 | 1900 | 3182 | 3093 | 2248 | 1850 | 2659 | 1922 |
| Abandonadas | 99 | 145 | 189 | 110 | 194 | 194 | 144 | 137 | 175 | 83 |

| Día | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Llamadas | 3012 | 1976 | 2010 | 2469 | 2785 | 2325 | 2832 | 1944 | 2651 | 2670 |
| Abandonadas | 203 | 99 | 144 | 171 | 302 | 181 | 128 | 88 | 176 | 184 |

En total se abandonaron 3,146 de 49,610 llamadas: p̄ = 0.0634. Para el día 1, σ_p1 = √(0.0634 × 0.9366 / 1950) = 0.00552, así que los límites de la gráfica P van de 0.0469 a 0.0800.

```chart
{"type": "control", "title": "Gráfica P de llamadas abandonadas", "y": [0.0508, 0.047, 0.0621, 0.0579, 0.061, 0.0627, 0.0641, 0.0741, 0.0658, 0.0432, 0.0674, 0.0501, 0.0716, 0.0693, 0.1084, 0.0778, 0.0452, 0.0453, 0.0664, 0.0689], "center": 0.0634, "ucl": [0.08, 0.0766, 0.0767, 0.0802, 0.0764, 0.0766, 0.0788, 0.0804, 0.0776, 0.0801, 0.0767, 0.0799, 0.0797, 0.0781, 0.0773, 0.0786, 0.0772, 0.08, 0.0776, 0.0776], "lcl": [0.0469, 0.0503, 0.0502, 0.0466, 0.0505, 0.0503, 0.048, 0.0464, 0.0492, 0.0467, 0.0501, 0.047, 0.0471, 0.0487, 0.0496, 0.0483, 0.0497, 0.0468, 0.0492, 0.0493], "xLabel": "Día", "yLabel": "Proporción abandonada"}
```

La gráfica P marca cinco días: 2, 10, 15, 17 y 18. El equipo revisó el personal, el volumen de llamadas y las bitácoras del sistema, y solo encontró causa para el día 15. Ahora el ajuste de Laney: los valores z van de −3.98 a 9.75, sus 19 rangos móviles promedian MR̄_z = 2.818, así que σ_z = 2.818 / 1.1284 = 2.497. Las proporciones varían unas dos veces y media más de lo que explica el muestreo binomial. Los límites del día 1 quedan en 0.0634 ± 3 × 0.00552 × 2.497, es decir, de 0.0221 a 0.1048.

```chart
{"type": "control", "title": "Gráfica P′ de Laney de llamadas abandonadas", "y": [0.0508, 0.047, 0.0621, 0.0579, 0.061, 0.0627, 0.0641, 0.0741, 0.0658, 0.0432, 0.0674, 0.0501, 0.0716, 0.0693, 0.1084, 0.0778, 0.0452, 0.0453, 0.0664, 0.0689], "center": 0.0634, "ucl": [0.1048, 0.0963, 0.0965, 0.1053, 0.0958, 0.0962, 0.1019, 0.1059, 0.0988, 0.1051, 0.0967, 0.1045, 0.1041, 0.1002, 0.098, 0.1013, 0.0977, 0.1048, 0.0989, 0.0987], "lcl": [0.0221, 0.0306, 0.0303, 0.0215, 0.031, 0.0306, 0.0249, 0.021, 0.028, 0.0218, 0.0301, 0.0223, 0.0227, 0.0267, 0.0288, 0.0256, 0.0291, 0.022, 0.028, 0.0281], "xLabel": "Día", "yLabel": "Proporción abandonada"}
```

Solo el día 15 sigue fuera: 302 de 2,785 llamadas (10.8%) contra un límite superior P′ de 0.0980. Fue el día en que un cambio de enrutamiento mandó las llamadas de una cola a un equipo que no había iniciado sesión. Los otros cuatro días fueron variación normal. Después de corregir el enrutamiento, el día 15 puede salir de la base; sin él, p̄ = 0.0607 y σ_z = 2.00.

## Cómo interpretar los resultados

### En palabras sencillas

La gráfica común marcó cinco días, pero al buscar se encontró causa solo para uno. Las proporciones diarias varían cerca de dos veces y media más de lo que explica solo el azar del conteo, y con las líneas ensanchadas en esa medida, solo el día 15 queda fuera: 10.8% de llamadas abandonadas, el día en que un cambio de enrutamiento mandó las llamadas de una cola a un equipo que no había iniciado sesión. Los otros cuatro días fueron variación ordinaria y no requerían búsqueda. Después de corregir el enrutamiento, deja fuera el día 15 y fija nuevas líneas con los demás días.

### Los detalles

- **σ_z cerca de 1:** el modelo binomial se ajusta, y la gráfica P′ es en esencia la gráfica P.
- **σ_z bastante mayor que 1:** hay variación real de la tasa entre muestras. Es parte del proceso; los límites P′ muestran cuánto de ella es rutinaria.
- **Un punto fuera de los límites P′** es inusual aun tomando en cuenta esa variación rutinaria, así que merece una investigación.
- **σ_z menor que 1** (subdispersión) es poco común. Puede venir de muestras que no son independientes; muchos prefieren entonces la gráfica P normal.
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas de atributos › Gráfica P′ de Laney, con las llamadas abandonadas como conteos y las llamadas como tamaños de subgrupo en una columna, da p̄ 0.06341, MR̄_z 2.818 y σ_z 2.497 (d₂(2) = 1.12838), los límites del día 1 de 0.0221 a 0.1048, y solo el día 15 fuera de su límite superior de 0.0980. Sin el día 15 da p̄ 0.0607 y σ_z 2.00.

## Errores comunes

- **Usar la gráfica P′ para desaparecer problemas.** Ensancha los límites según lo que muestran los datos, no a voluntad. Si la variación de un día a otro es demasiado grande para el negocio, es un objetivo de mejora, no algo que haya que aceptar.
- **Dejar causas especiales conocidas en la base.** Un día como el 15 infla los rangos móviles y σ_z. Cuando encuentres su causa, quítalo y recalcula.
- **Ordenar los datos antes de graficar.** σ_z sale de diferencias consecutivas, así que el orden en el tiempo importa.
- **Aplicarla a muestras pequeñas.** Con nᵢ pequeñas, la variación binomial domina y σ_z queda cerca de 1 de todos modos; el ajuste aporta poco.

## Preguntas frecuentes

### ¿Qué es la sobredispersión?

Es más variación de la que predice un modelo estadístico. Una gráfica P supone que los defectuosos de cada muestra vienen de la misma probabilidad fija p. En la práctica, p misma se mueve un poco entre muestras. Con muestras pequeñas, ese movimiento extra queda oculto por el ruido del muestreo; con muestras grandes, domina.

### ¿Por qué la gráfica P empeora cuando las muestras crecen?

Sus límites se angostan con √nᵢ. Con miles de artículos por muestra, los límites quedan tan estrechos que cambios diminutos de la tasa, reales pero sin importancia, sacan puntos de ellos.

### ¿La gráfica P′ de Laney es lo mismo que una gráfica I de las proporciones?

Se parecen, pero no son iguales. Una gráfica I de las pᵢ ignora los tamaños de muestra. La gráfica P′ conserva la parte binomial, así que las muestras chicas siguen teniendo límites más anchos, y le suma la parte entre muestras medida por σ_z.

### ¿Cuántas muestras necesito?

Igual que en una gráfica de individuos, 20 a 25 muestras dan una estimación razonable de σ_z.
