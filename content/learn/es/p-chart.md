---
title: Gráfica P: gráfica de control para la proporción defectuosa
description: Cómo la gráfica P sigue la fracción de artículos defectuosos cuando cambia el tamaño de muestra, cómo se calculan sus límites y un ejemplo de laboratorio clínico.
slug: grafica-p
category: control-charts
tools: stat.control-charts.attributes.p
related: np-chart, laney-p-chart, u-chart, choosing-a-control-chart, special-cause-tests, capability-binomial
updated: 2026-12-02
---

Una **gráfica P** muestra la proporción de artículos defectuosos (no conformes) de cada muestra a lo largo del tiempo. Cada artículo se clasifica como bueno o malo, y la gráfica pregunta si la fracción de artículos malos es estable. Sus límites de control salen de la distribución binomial y se ensanchan con muestras pequeñas y se angostan con muestras grandes, así que la gráfica P maneja tamaños de muestra que cambian de un periodo a otro.

## En palabras sencillas

Muchas revisiones terminan en un simple pasa o no pasa: una pieza está buena o defectuosa, un formulario está completo o no. Esta gráfica traza, día a día, la proporción de artículos que fallaron, con líneas que muestran cuánto varía esa proporción por sí sola de forma ordinaria. Las líneas quedan más abiertas en días con pocos artículos y más cerradas en días ocupados, porque un conteo pequeño se mueve más por azar, como unos cuantos volados comparados con muchos.

## Cuándo usarla

- Cada artículo pasa o falla: una prueba de fugas, una inspección visual, una muestra de laboratorio rechazada, una entrega tardía.
- Cuentas los artículos defectuosos de cada muestra y conoces el tamaño de la muestra.
- El tamaño de muestra cambia, por ejemplo la cantidad de artículos producidos o recibidos cada día.

Si todas las muestras tienen el mismo tamaño, la [gráfica NP](learn:np-chart) muestra el conteo directamente y es más fácil de leer. Si cuentas defectos (varios posibles por artículo) en lugar de artículos defectuosos, usa la [gráfica U](learn:u-chart) o la [gráfica C](learn:c-chart). Si tus muestras son muy grandes (miles) y muchos puntos caen fuera de los límites, consulta la [gráfica P′ de Laney](learn:laney-p-chart).

## Cómo funciona

Para cada muestra i, con nᵢ artículos de los cuales xᵢ son defectuosos, el punto graficado es pᵢ = xᵢ / nᵢ. La línea central es la proporción global, que pondera cada muestra por su tamaño:

```formula
p̄ = Σxᵢ / Σnᵢ
```

Los límites de cada muestra usan su propio tamaño:

```formula
LCSᵢ = p̄ + 3√( p̄(1 − p̄) / nᵢ )
LCIᵢ = máx(0, p̄ − 3√( p̄(1 − p̄) / nᵢ ))
```

Los límites de ±3 errores estándar se basan en la aproximación normal a la binomial, que funciona bien cuando nᵢp̄ es de al menos 5. Con p̄ pequeña y muestras chicas, el límite inferior vale 0 y una mejora repentina no puede aparecer como un punto debajo de él.

Usa las pruebas 1 a 4 de las [pruebas de causas especiales](learn:special-cause-tests). Con tamaños de muestra distintos, aplícalas a los valores estandarizados (pᵢ − p̄)/σᵢ, para que "un lado de la línea central" y "fuera del límite" signifiquen lo mismo en cada muestra. La distribución binomial es asimétrica cuando p es pequeña, así que no se usan las pruebas de zonas.

## Ejemplo

El laboratorio central de un hospital rechaza las muestras de sangre que llegan hemolizadas, porque los glóbulos rojos rotos alteran el potasio y otros resultados. La coordinadora de calidad cuenta cada día las muestras recibidas para química (nᵢ) y las rechazadas por hemólisis (xᵢ):

| Día | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| n | 396 | 402 | 441 | 473 | 325 | 343 | 452 | 472 | 360 | 370 |
| x | 14 | 12 | 12 | 17 | 8 | 10 | 10 | 13 | 8 | 9 |

| Día | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| n | 459 | 388 | 363 | 453 | 361 | 385 | 423 | 408 | 333 | 324 |
| x | 16 | 10 | 11 | 41 | 17 | 13 | 13 | 10 | 7 | 16 |

En total, 267 de 7,931 muestras llegaron hemolizadas: p̄ = 0.0337, o 3.37%.

- Día 1 (n = 396): σ₁ = √(0.0337 × 0.9663 / 396) = 0.00906, así que LCS = 0.0337 + 3 × 0.00906 = 0.0609 y LCI = 0.0065.
- Día 14 (n = 453): LCS = 0.0591. La proporción observada es 41/453 = 0.0905.

```chart
{"type": "control", "title": "Gráfica P de muestras hemolizadas", "y": [0.0354, 0.0299, 0.0272, 0.0359, 0.0246, 0.0292, 0.0221, 0.0275, 0.0222, 0.0243, 0.0349, 0.0258, 0.0303, 0.0905, 0.0471, 0.0338, 0.0307, 0.0245, 0.021, 0.0494], "center": 0.0337, "ucl": [0.0609, 0.0607, 0.0594, 0.0585, 0.0637, 0.0629, 0.0591, 0.0586, 0.0622, 0.0618, 0.0589, 0.0611, 0.0621, 0.0591, 0.0621, 0.0612, 0.06, 0.0605, 0.0633, 0.0637], "lcl": [0.0065, 0.0067, 0.0079, 0.0088, 0.0037, 0.0044, 0.0082, 0.0088, 0.0051, 0.0055, 0.0084, 0.0062, 0.0053, 0.0082, 0.0052, 0.0061, 0.0074, 0.0069, 0.004, 0.0036], "xLabel": "Día", "yLabel": "Proporción hemolizada"}
```

El día 14 queda muy por encima de su límite superior. La mayoría de las muestras rechazadas ese día venían de urgencias, cuya línea de tubo neumático se había dejado a mayor velocidad después de un mantenimiento. Una vez restablecida la velocidad, el día 14 sale de la base: p̄ = 226/7,478 = 0.0302, y los límites se recalculan con ese valor.

## Cómo interpretar los resultados

### En palabras sencillas

En los 20 días, 3.37% de las muestras llegaron dañadas, y casi todos los días quedan dentro de su propio rango ordinario. El día 14 no: 9.05% de sus muestras estaban dañadas, muy por encima de la línea superior de ese día, 5.91%. Se encontró la causa: la línea de tubo neumático de urgencias se había acelerado después de un mantenimiento. Con la velocidad restablecida y el día 14 apartado, la tasa usual es 3.02%. Si todavía es demasiado alta, reaccionar a días sueltos no lo arreglará: cambia el sistema mismo, como la forma de tomar y transportar las muestras.

### Los detalles

- **Un punto arriba del límite superior** indica más defectuosos de los que explica el azar para una muestra de ese tamaño. Busca qué fue distinto ese día.
- **Un punto bajo el límite inferior** indica pocos defectuosos de forma inusual. También vale la pena revisarlo: puede ser una mejora real o un cambio en cómo se inspeccionó o registró.
- **Límites que suben y bajan** son normales con tamaños de muestra distintos. Un punto cerca de la línea central en un día chico puede significar menos que el mismo punto en un día grande.
- **La línea central es la tasa de defectuosos a largo plazo.** Si 3% de hemólisis es demasiado, el proceso necesita un cambio en su sistema (técnica de toma, transporte), no reacciones a días sueltos.

## Errores comunes

- **Promediar las proporciones diarias para obtener p̄.** Eso le da a los días chicos el mismo peso que a los grandes. Usa el total de defectuosos entre el total de artículos.
- **Usar un solo juego de límites para todas las muestras** cuando los tamaños difieren más de un 25%. Calcula los límites para cada nᵢ.
- **Contar defectos en lugar de artículos defectuosos.** Si una muestra puede fallar por dos razones, estás contando defectos, y el modelo correcto es la [gráfica U](learn:u-chart).
- **Muestras muy grandes.** Con miles de artículos por muestra, pequeños cambios reales de un día a otro sacan muchos puntos de los límites. Revisa si hay sobredispersión y considera la [gráfica P′ de Laney](learn:laney-p-chart).

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica P y una gráfica NP?

La gráfica P muestra la proporción defectuosa y permite que el tamaño de muestra cambie. La [gráfica NP](learn:np-chart) muestra el número de defectuosos y requiere un tamaño de muestra constante. Con tamaños constantes, las dos muestran el mismo patrón.

### ¿Qué tan grande debe ser cada muestra?

Lo bastante para esperar unos cuantos defectuosos en la mayoría de las muestras: n × p̄ de 5 o más es una guía común. Con una tasa de 3%, eso significa al menos unos 170 artículos por muestra.

### ¿Por qué a veces el límite inferior es cero?

Cuando p̄ − 3σᵢ es negativo, lo que pasa con muestras chicas o tasas de defectos bajas, el límite inferior se fija en cero, porque una proporción no puede ser negativa.

### ¿Puedo usar una gráfica P para la capacidad?

La línea central p̄ es la tasa de defectuosos del proceso, que es su capacidad para datos de pasa/no pasa. Un [análisis de capacidad binomial](learn:capability-binomial) agrega un intervalo de confianza y convierte la tasa a partes por millón.
