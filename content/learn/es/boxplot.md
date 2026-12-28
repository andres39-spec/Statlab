---
title: Diagrama de caja y bigotes: cómo hacer y leer una gráfica de caja
description: Cómo se construye una gráfica de caja con cuartiles, bigotes y la regla de 1.5 × RIC para atípicos, con un ejemplo de resistencia de sello en tres turnos.
slug: grafica-de-caja
category: graphs
tools: graph.boxplot
related: descriptive-statistics, histogram, individual-value-plot, outlier-test, one-way-anova, interval-plot
updated: 2026-12-02
---

Una **gráfica de caja**, o diagrama de caja y bigotes, resume un conjunto de valores con cinco números y señala los puntos inusuales. La caja va del primer cuartil al tercero, así que contiene la mitad central de los datos; una línea dentro marca la mediana; los bigotes llegan hasta los valores más extremos que no son atípicos, y los valores atípicos aparecen como símbolos aparte. Como cada caja es compacta, las gráficas de caja son la forma estándar de comparar el centro y la dispersión de varios grupos lado a lado.

## En palabras sencillas

Una gráfica de caja resume un grupo de valores en un dibujo pequeño: una caja que contiene la mitad central de los valores, una línea dentro en el valor del medio y bigotes que llegan al resto. Los valores lejos del resto se dibujan como puntos sueltos, para que llamen tu atención. Como cada caja es pequeña, puedes poner varios grupos lado a lado y ver de inmediato qué grupo va más alto, cuál está más disperso y cuál tiene valores raros.

## Cuándo usarla

- Quieres comparar una medición entre grupos: máquinas, turnos, proveedores, cavidades, operadores.
- Necesitas revisar rápido si hay valores atípicos antes de una prueba o de un [análisis de capacidad](learn:capability-analysis-normal).
- Quieres un resumen que resista los valores extremos: la mediana y los cuartiles casi no se mueven cuando un valor se dispara.
- Cada grupo tiene al menos unos 10 valores. Con menos, muestra los puntos mismos en una [gráfica de valores individuales](learn:individual-value-plot).

## Cómo funciona

Ordena los valores de cada grupo y calcula:

1. **Cuartiles.** Q1, la mediana y Q3 están en el rango (n + 1)p de los datos ordenados, con p = 0.25, 0.5 y 0.75, interpolando entre vecinos cuando el rango no es entero. Es la regla que se usa en las [estadísticas descriptivas](learn:descriptive-statistics); otros programas usan reglas un poco distintas, así que con muestras pequeñas las cajas pueden variar ligeramente.
2. **Rango intercuartílico.** RIC = Q3 − Q1, la altura de la caja.
3. **Cercas.** Los valores más allá de estos límites son atípicos:

```formula
Cerca inferior = Q1 − 1.5 × RIC
Cerca superior = Q3 + 1.5 × RIC
```

4. **Bigotes.** Cada bigote va de la caja al valor más extremo de los datos que todavía está dentro de su cerca. El bigote termina en un dato real, no en la cerca.
5. **Valores atípicos.** Cada valor más allá de una cerca se dibuja con su propio símbolo.

Con datos de una distribución normal, las cercas quedan a unas 2.7 desviaciones estándar de la media, así que solo un 0.7% de los valores cae fuera. Un valor atípico en una gráfica de caja es, por tanto, un valor que hay que revisar, no la prueba de un error. Algunas gráficas de caja marcan también la media con un símbolo, o añaden muescas que muestran un intervalo de confianza para la mediana.

## Ejemplo

Una línea de empaque sella bolsas con una mordaza caliente. El laboratorio toma 15 bolsas por turno y mide la resistencia del sello en N/15 mm; el límite inferior de especificación es 35 N/15 mm. Estos son los 15 valores del Turno 2, ordenados:

34.6, 39.7, 40.0, 40.0, 41.2, 41.4, 41.5, **41.9**, 42.1, 42.5, 42.7, 43.0, 43.1, 43.6, 44.5

Con n = 15, Q1 está en el rango 16 × 0.25 = 4, la mediana en el rango 8 y Q3 en el rango 12, así que Q1 = 40.0, mediana = 41.9 y Q3 = 43.0. RIC = 3.0, la cerca inferior es 40.0 − 4.5 = 35.5 y la superior 43.0 + 4.5 = 47.5. El valor 34.6 queda debajo de la cerca inferior, así que es atípico; el bigote inferior se detiene en 39.7, el valor más pequeño dentro de la cerca.

Los tres turnos:

| Turno | Mín. | Q1 | Mediana | Q3 | Máx. | RIC | Bigotes | Atípicos |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 39.1 | 40.3 | 41.9 | 43.3 | 44.7 | 3.0 | 39.1 a 44.7 | ninguno |
| 2 | 34.6 | 40.0 | 41.9 | 43.0 | 44.5 | 3.0 | 39.7 a 44.5 | 34.6 |
| 3 | 35.9 | 37.2 | 39.5 | 40.3 | 41.6 | 3.1 | 35.9 a 41.6 | ninguno |

```chart
{"type": "boxplot", "title": "Gráfica de caja de la resistencia del sello por turno", "groups": [{"name": "Turno 1", "values": [42.6, 44.4, 39.1, 44.7, 41.9, 40.7, 40.7, 40.3, 41.6, 43.3, 42.9, 43.0, 39.3, 39.5, 44.5]}, {"name": "Turno 2", "values": [42.7, 44.5, 43.0, 39.7, 43.1, 42.1, 41.5, 40.0, 41.2, 34.6, 42.5, 41.4, 43.6, 40.0, 41.9]}, {"name": "Turno 3", "values": [40.3, 36.8, 35.9, 41.6, 40.3, 38.6, 40.0, 37.2, 39.6, 37.4, 39.5, 41.6, 38.1, 41.2, 36.3]}], "yLabel": "Resistencia del sello (N/15 mm)"}
```

La gráfica cuenta dos historias distintas. Toda la caja del Turno 3 está más abajo: su mediana de 39.5 queda 2.4 N/15 mm por debajo de los otros turnos, mientras que su RIC es casi el mismo. Es un cambio de nivel, que apunta a un ajuste (temperatura de la mordaza, tiempo de sellado o presión) distinto en ese turno. El Turno 2 se parece al Turno 1 salvo por una bolsa de 34.6, debajo del límite de especificación. Es un evento aislado; el laboratorio debe buscar el registro de esa bolsa antes de decidir algo.

## Cómo interpretar los resultados

### En palabras sencillas

Toda la caja del Turno 3 está más abajo: su mediana, la resistencia del sello del medio, es 39.5, unos 2.4 menos que los otros dos turnos, mientras que su dispersión es más o menos la misma. Una caja entera que baja apunta a un ajuste distinto en ese turno, como la temperatura de la mordaza, el tiempo de contacto o la presión. El Turno 2 se parece al Turno 1 salvo por una bolsa con 34.6, dibujada como un punto suelto: un valor atípico, lejos del resto y abajo de la especificación. Busca el registro de esa bolsa antes de decidir nada.

### Los detalles

- **Medianas.** Compara las líneas dentro de las cajas. Una diferencia grande frente a la altura de las cajas probablemente es real; confírmala con una prueba como el [ANOVA de un factor](learn:one-way-anova) o [Kruskal-Wallis](learn:kruskal-wallis).
- **Altura de las cajas.** Una caja más alta indica más dispersión en la mitad central de los datos.
- **Simetría.** Una mediana pegada a un extremo de la caja, o un bigote mucho más largo que el otro, indican una distribución sesgada.
- **Valores atípicos.** Revisa cada uno contra su registro: un error de captura, un problema de medición o una causa especial real.
- **Posición de las cajas frente a la especificación.** Dibuja los límites en la gráfica cuando los tengas. Un bigote cerca de un límite es una advertencia aunque todavía no haya valores fuera.

## Errores comunes

- **Gráficas de caja de grupos diminutos.** Con 5 valores, la caja es casi pura interpolación. Muestra los puntos.
- **Esconder un segundo pico.** Una gráfica de caja no puede mostrar dos grupos; un conjunto con dos modas puede parecer una caja ancha común. Mira también un [histograma](learn:histogram) o una [gráfica de puntos](learn:dotplot).
- **Borrar todos los atípicos.** La regla de 1.5 × RIC señala valores para investigar, no para eliminar. Para una decisión formal, usa una [prueba de valores atípicos](learn:outlier-test).
- **Leer los bigotes como el rango o como ±3σ.** Se detienen en el último valor dentro de las cercas, que puede quedar bastante dentro del rango completo.
- **Comparar cajas con reglas de cuartiles distintas.** Los programas difieren un poco; usa una sola herramienta para una comparación.

## Preguntas frecuentes

### ¿Qué representa la caja en una gráfica de caja?

La caja va del primer cuartil (Q1) al tercero (Q3), así que contiene el 50% central de los valores. La línea dentro de la caja es la mediana.

### ¿Cómo se definen los valores atípicos en una gráfica de caja?

Un valor se dibuja como atípico cuando está más de 1.5 × RIC por debajo de Q1 o por encima de Q3, donde RIC = Q3 − Q1.

### ¿Qué tan largos son los bigotes?

Cada bigote llega hasta el valor más extremo de los datos que todavía está a menos de 1.5 × RIC de la caja. Si no hay atípicos, los bigotes llegan al mínimo y al máximo.

### ¿Cuándo uso una gráfica de caja en lugar de un histograma?

Usa gráficas de caja para comparar varios grupos lado a lado. Usa un histograma para estudiar con detalle la forma de un grupo, sobre todo si sospechas dos picos.
