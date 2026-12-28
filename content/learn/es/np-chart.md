---
title: Gráfica NP: gráfica de control para número de defectuosos
description: Cómo la gráfica NP sigue el conteo de artículos defectuosos en muestras de tamaño constante, las fórmulas de sus límites y un ejemplo de moldeo con 25 turnos.
slug: grafica-np
category: control-charts
tools: stat.control-charts.attributes.np
related: p-chart, c-chart, laney-p-chart, pareto-chart, special-cause-tests
updated: 2026-12-02
---

Una **gráfica NP** muestra el número de artículos defectuosos encontrados en cada muestra, cuando todas las muestras tienen el mismo tamaño. Cada artículo se juzga bueno o malo, y la gráfica muestra si el conteo de artículos malos se mantiene dentro del rango que produciría el puro azar. Es la [gráfica P](learn:p-chart) en conteos en lugar de proporciones, lo que suele ser más fácil para la gente en planta: "26 tapas malas" les dice más que "0.052".

## En palabras sencillas

Una gráfica NP muestra cuántas piezas malas aparecen en cada muestra, cuando todas las muestras son del mismo tamaño, como 500 tapas por turno. Cada pieza es buena o mala, y la gráfica muestra si la cuenta de las malas se mantiene en el rango que el azar por sí solo daría de ordinario. Una cuenta fuera de ese rango dice que algo cambió en ese periodo y vale la pena investigarlo.

## Cuándo usarla

- Los artículos se clasifican como defectuosos o no (pasa/no pasa).
- Todas las muestras tienen el mismo tamaño: 500 tapas por turno, 50 tarjetas por lote, 100 formatos por auditoría.
- Quieres una gráfica que los operadores puedan actualizar a mano con un conteo sencillo.

Si el tamaño de muestra cambia más de un 25%, usa la [gráfica P](learn:p-chart). Si cuentas defectos, y un artículo puede tener varios, usa la [gráfica C](learn:c-chart) o la [gráfica U](learn:u-chart).

## Cómo funciona

Con m muestras de n artículos cada una, y xᵢ defectuosos en la muestra i:

```formula
p̄ = Σxᵢ / (m · n)
LC = n·p̄
LCS = n·p̄ + 3√( n·p̄(1 − p̄) )
LCI = máx(0, n·p̄ − 3√( n·p̄(1 − p̄) ))
```

Los límites salen de la distribución binomial: un conteo de defectuosos en n artículos tiene media np y desviación estándar √(np(1 − p)). Los límites de ±3σ usan la aproximación normal, que es adecuada cuando np̄ es de al menos 5.

Como los conteos son números enteros, un punto queda fuera de un límite solo si está estrictamente arriba del LCS o estrictamente abajo del LCI. Usa las pruebas 1 a 4 de las [pruebas de causas especiales](learn:special-cause-tests); la distribución binomial es asimétrica y discreta, así que las pruebas de zonas no conservan sus tasas habituales de falsas alarmas.

## Ejemplo

Una planta de moldeo fabrica tapas de polipropileno para botellas de agua. En cada turno, un inspector toma 500 tapas de la banda y cuenta las que tienen algún defecto: inyección incompleta, rebaba o una rosca deformada. Una tapa con dos defectos cuenta una sola vez. Los conteos de 25 turnos:

| Turnos 1–5 | 6–10 | 11–15 | 16–20 | 21–25 |
| --- | --- | --- | --- | --- |
| 8, 14, 8, 7, 13 | 7, 8, 7, 10, 15 | 10, 8, 15, 9, 8 | 26, 15, 14, 9, 7 | 10, 3, 11, 6, 7 |

El total es de 255 defectuosas en 25 × 500 = 12,500 tapas, así que p̄ = 0.0204.

- LC = 500 × 0.0204 = 10.2 tapas.
- σ = √(10.2 × 0.9796) = 3.161 tapas.
- LCS = 10.2 + 3 × 3.161 = 19.68; LCI = 10.2 − 9.48 = 0.72.

```chart
{"type": "control", "title": "Gráfica NP de tapas defectuosas", "y": [8, 14, 8, 7, 13, 7, 8, 7, 10, 15, 10, 8, 15, 9, 8, 26, 15, 14, 9, 7, 10, 3, 11, 6, 7], "center": 10.2, "ucl": 19.68, "lcl": 0.72, "xLabel": "Turno", "yLabel": "Tapas defectuosas por cada 500"}
```

El turno 16, con 26 tapas defectuosas, queda arriba del límite superior; todos los demás turnos están dentro de los límites. El turno 16 fue el primero después de un paro de fin de semana, y el molde se arrancó antes de llegar a su temperatura de trabajo, lo que provocó inyecciones incompletas. La instrucción de arranque ahora exige revisar la temperatura del molde. Sin el turno 16, p̄ = 229/12,000 = 0.0191, la línea central queda en 9.54 y los límites van de 0.36 a 18.72.

Fíjate en el límite inferior. Como está por encima de cero, un turno sin ninguna tapa defectuosa caería debajo de él. Valdría la pena revisarlo: una mejora real o un descuido en la inspección.

## Cómo interpretar los resultados

### En palabras sencillas

El turno 16, con 26 tapas malas, queda arriba de la línea superior; todos los demás turnos quedan en el rango ordinario de cerca de 1 a 20. El turno 16 fue el primero después de un paro de fin de semana, y el molde arrancó antes de estar caliente, lo que causó tiros cortos; la instrucción de arranque ahora exige revisar la temperatura. Sin el turno 16, el proceso hace cerca de 2% de tapas malas, unas 10 de cada 500, y esa tasa está metida en la forma en que corre el proceso: solo un cambio al proceso la bajará. Una gráfica de tipos de defecto ordenados por cuenta es un buen siguiente paso.

### Los detalles

- **Un conteo arriba del LCS** son más defectuosos de los que el proceso produce normalmente. Busca qué fue distinto en el periodo de esa muestra.
- **Un conteo bajo el LCI** es inusualmente bueno. Confirma que la inspección se hizo como siempre antes de celebrar.
- **Puntos dispersos dentro de los límites** significan que la tasa de defectuosos es estable. Cerca del 2% de las tapas salen defectuosas por cómo está diseñado y operado el proceso, y solo un cambio en el proceso bajará esa tasa. Un [diagrama de Pareto](learn:pareto-chart) de los tipos de defecto es un buen siguiente paso.
- **Una racha de 9 de un lado** indica que la tasa misma cambió, aunque ningún punto salga de los límites.

## Errores comunes

- **Usar la gráfica NP con tamaños de muestra distintos.** La línea central y los límites suponen n constante. Usa la gráfica P.
- **Contar defectos en lugar de artículos defectuosos.** Si una tapa con dos defectos se cuenta dos veces, los datos son defectos, que siguen otra distribución.
- **Muestras demasiado chicas para ver algo.** Con n·p̄ menor que 1, la mayoría de las muestras dan cero defectuosos y la gráfica casi no puede dar señales. Aumenta n, o grafica el tiempo o el conteo entre defectuosos con una [gráfica G](learn:g-chart).
- **Reaccionar a cada punto alto dentro de los límites.** Perseguir la variación por causas comunes empeora el proceso en lugar de mejorarlo.

## Preguntas frecuentes

### ¿Cuándo uso una gráfica NP en lugar de una gráfica P?

Usa la gráfica NP cuando el tamaño de muestra es constante y quieres que la gente lea conteos directamente. Usa la gráfica P cuando el tamaño de muestra cambia. Con un tamaño constante, las dos muestran exactamente el mismo patrón.

### ¿Qué es un defectuoso y qué es un defecto?

Un defectuoso es un artículo que falla, sin importar cuántos problemas tenga. Un defecto es un solo problema, así que un artículo puede tener varios defectos. Las gráficas NP y P cuentan defectuosos; las gráficas C y U cuentan defectos.

### ¿Por qué mis límites tienen decimales si los conteos son enteros?

Los límites son valores calculados, no conteos. Un conteo está fuera de control solo si queda estrictamente más allá del límite, así que con LCS = 19.68, un conteo de 20 o más da una señal.

### ¿Cuántas muestras necesito para fijar los límites?

Veinte a veinticinco muestras es el punto de partida habitual. Mientras más defectuosos contengan en total, más estables serán la estimación de p̄ y los límites.
