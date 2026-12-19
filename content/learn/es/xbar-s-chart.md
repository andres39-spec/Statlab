---
title: Gráfica Xbarra-S: fórmulas, constantes y un ejemplo resuelto
description: Cómo la gráfica Xbarra-S sigue las medias y desviaciones estándar de los subgrupos, cómo A₃, B₃, B₄ y c₄ fijan sus límites y un ejemplo con pesos de tabletas.
slug: grafica-xbarra-s
category: control-charts
tools: stat.control-charts.subgroups.xbar-s
related: xbar-r-chart, s-chart, xbar-chart, special-cause-tests, control-charts-explained, capability-analysis-normal
updated: 2026-12-02
---

Una **gráfica Xbarra-S** es un par de gráficas de control para mediciones tomadas en subgrupos. La de arriba muestra la media de cada subgrupo (x̄) para ver dónde está centrado el proceso; la de abajo muestra la desviación estándar de cada subgrupo (s) para ver cuánto varía dentro del subgrupo. Hace lo mismo que la [gráfica Xbarra-R](learn:xbar-r-chart), pero mide la dispersión con todos los valores del subgrupo y no solo con el mayor y el menor, así que funciona mejor con subgrupos grandes.

## En palabras sencillas

Cuando las piezas se miden en grupos, este par de gráficas vigila tanto el centro como la dispersión. La gráfica de arriba grafica el promedio de cada grupo. La de abajo grafica la desviación estándar de cada grupo, la distancia típica de las piezas del grupo a su propio promedio, que usa todas las piezas y no solo la más grande y la más chica, así que conviene para grupos más grandes. Cada gráfica tiene líneas que muestran el rango ordinario que sus puntos mantienen cuando nada ha cambiado. Un grupo puede tener un promedio perfectamente normal mientras sus piezas no se parecen nada entre sí, como un salón cuyo promedio de calificaciones se ve bien porque la mitad sacó diez y la otra mitad reprobó; la gráfica de abajo lo atrapa.

## Cuándo usarla

- Mides una característica continua en subgrupos racionales de 10 o más valores, como 10 tabletas cada media hora.
- El tamaño de tus subgrupos cambia de una muestra a otra. La gráfica S maneja tamaños distintos con más limpieza que el rango.
- Tomas los datos de forma automática, así que calcular una desviación estándar no cuesta nada.

Para subgrupos pequeños (2 a 9), la [gráfica Xbarra-R](learn:xbar-r-chart) es igual de buena y más fácil de explicar. Para un valor a la vez, usa la [gráfica I-MR](learn:i-mr-chart).

## Cómo funciona

Reúne m subgrupos de n valores (20 a 25 subgrupos para los primeros límites). Para cada subgrupo calcula la media x̄ᵢ y la desviación estándar muestral sᵢ. Promédialas para obtener x̄̄ y s̄.

La gráfica S:

```formula
LCS_S = B₄s̄    LC_S = s̄    LCI_S = B₃s̄
```

La gráfica Xbarra:

```formula
LCS = x̄̄ + A₃s̄    LC = x̄̄    LCI = x̄̄ − A₃s̄
```

Las constantes salen de c₄, el valor esperado de s para n valores de una distribución normal con σ = 1:

```formula
c₄ = √(2/(n − 1)) · Γ(n/2) / Γ((n − 1)/2)
σ̂ = s̄ / c₄    A₃ = 3 / (c₄√n)    B₃, B₄ = 1 ∓ 3√(1 − c₄²) / c₄
```

B₃ vale 0 cuando la fórmula da un número negativo (n ≤ 5).

| n | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| c₄ | 0.7979 | 0.8862 | 0.9213 | 0.9400 | 0.9515 | 0.9594 | 0.9650 | 0.9693 | 0.9727 |
| A₃ | 2.659 | 1.954 | 1.628 | 1.427 | 1.287 | 1.182 | 1.099 | 1.032 | 0.975 |
| B₃ | 0 | 0 | 0 | 0 | 0.030 | 0.118 | 0.185 | 0.239 | 0.284 |
| B₄ | 3.267 | 2.568 | 2.266 | 2.089 | 1.970 | 1.882 | 1.815 | 1.761 | 1.716 |

Aplica las ocho [pruebas de causas especiales](learn:special-cause-tests) a la gráfica Xbarra. En la gráfica S usa solo las pruebas 1 a 4, porque la distribución de s es asimétrica.

## Ejemplo

Una tableteadora rotativa produce tabletas con un peso objetivo de 250 mg. Cada 30 minutos un técnico pesa 10 tabletas. Después de 10 horas hay 20 subgrupos. Tres de ellos:

| Subgrupo | Pesos de las tabletas (mg) | x̄ | s |
| --- | --- | --- | --- |
| 1 | 251.0, 252.5, 251.0, 246.1, 252.7, 251.3, 248.4, 251.7, 251.1, 250.9 | 250.67 | 1.984 |
| 2 | 250.1, 251.6, 247.8, 249.5, 248.6, 251.8, 250.1, 249.1, 247.7, 249.2 | 249.55 | 1.398 |
| 9 | 262.8, 264.1, 242.5, 252.6, 245.3, 249.8, 241.1, 263.1, 243.2, 247.9 | 251.24 | 9.030 |

Con los 20 subgrupos, x̄̄ = 249.843 mg y s̄ = 3.065 mg. Con n = 10, A₃ = 0.975, B₃ = 0.284 y B₄ = 1.716:

- Gráfica S: LCS = 1.716 × 3.065 = 5.259 mg; LCI = 0.284 × 3.065 = 0.870 mg.
- Gráfica Xbarra: LCS = 249.843 + 0.975 × 3.065 = 252.831 mg; LCI = 246.855 mg.

```chart
{"type": "control", "title": "Gráfica S del peso de las tabletas", "y": [1.984, 1.398, 3.636, 3.657, 1.983, 2.403, 2.302, 2.485, 9.03, 3.016, 3.03, 1.87, 4.581, 1.595, 2.338, 3.233, 2.366, 2.713, 3.805, 3.867], "center": 3.065, "ucl": 5.259, "lcl": 0.87, "xLabel": "Subgrupo", "yLabel": "Desviación estándar (mg)"}
```

```chart
{"type": "control", "title": "Gráfica Xbarra del peso de las tabletas", "y": [250.67, 249.55, 249.18, 250.64, 249.44, 249.66, 249.29, 249.92, 251.24, 249.51, 250.49, 249.86, 249.31, 248.99, 249.88, 248.91, 250.92, 249.87, 250.08, 249.45], "center": 249.843, "ucl": 252.831, "lcl": 246.855, "xLabel": "Subgrupo", "yLabel": "Peso medio (mg)"}
```

La gráfica Xbarra no muestra nada raro, pero el subgrupo 9 de la gráfica S tiene s = 9.030 mg, muy por encima del límite superior. Su media (251.24 mg) parece normal: tabletas de 241 mg y de 264 mg se compensan. El registro del lote muestra que la tolva se quedó baja durante esa media hora, así que las matrices se llenaron de forma desigual. Una vez corregida la causa, el subgrupo 9 sale de la base: s̄ = 2.751 mg, x̄̄ = 249.769 mg, los límites de Xbarra quedan de 247.088 a 252.451 mg, los de S de 0.781 a 4.720 mg, y σ̂ = 2.751 / 0.9727 = 2.828 mg.

## Cómo interpretar los resultados

### En palabras sencillas

Los promedios no mostraron nada raro, pero la gráfica de abajo marcó la media hora del grupo 9: la distancia típica de sus tabletas a su propio promedio fue de 9.03 mg, muy por arriba de la línea superior de 5.26 mg. Su promedio, 251.24 mg, se veía bien solo porque tabletas de 241 mg y de 264 mg se compensaron. El registro del lote mostró que la tolva se quedó baja en ese momento, así que las matrices se llenaron disparejo. Con eso arreglado y el grupo 9 fuera de la base, las líneas quedan de 247.088 a 252.451 mg para los promedios y de 0.781 a 4.720 mg para la dispersión. Usa estas líneas de ahora en adelante, y agrega el nivel de la tolva a las revisiones del operador.

### Los detalles

- **Empieza por la gráfica S.** Los límites de Xbarra se calculan con s̄, así que una gráfica S fuera de control los vuelve poco confiables.
- **Un punto alto en la gráfica S** significa que las piezas de ese subgrupo se parecieron entre sí menos de lo normal: alimentación desigual, un sujetador flojo, material mezclado.
- **Un punto bajo en la gráfica S** (posible aquí, porque B₃ > 0 con n = 10) significa una dispersión inusualmente pequeña. Revisa primero si los datos se registraron bien o si el instrumento se trabó.
- **Un punto fuera de los límites de Xbarra** indica que el centro se movió. Patrones como 9 seguidos de un lado (prueba 2) o 6 seguidos en aumento (prueba 3) señalan derivas.
- **Usa σ̂ = s̄/c₄ para la capacidad.** Es la desviación estándar dentro de los subgrupos que alimenta Cp y Cpk en un [análisis de capacidad](learn:capability-analysis-normal).

## Errores comunes

- **Usar s̄ como σ sin c₄.** La desviación estándar promedio subestima σ, sobre todo con subgrupos pequeños (un 6% con n = 5).
- **Juzgar solo las medias.** Como muestra el subgrupo 9, una media puede verse bien mientras las tabletas individuales están lejos del objetivo.
- **Subgrupos tomados a lo largo de mucho tiempo.** Si las 10 tabletas vienen de horas distintas, s incluye la deriva y los límites de Xbarra quedan demasiado anchos.
- **Calcular los límites con un solo subgrupo enorme.** Necesitas muchos subgrupos para ver cómo se mueve la media entre ellos.

## Preguntas frecuentes

### ¿Cuándo uso una gráfica Xbarra-S en lugar de una Xbarra-R?

Usa la Xbarra-S cuando los subgrupos tengan 10 o más valores, o cuando sus tamaños cambien. Para subgrupos de 2 a 9 valores, las dos gráficas funcionan y dan límites casi iguales; la Xbarra-R es más sencilla.

### ¿Qué pasa si mis subgrupos no son todos del mismo tamaño?

Los límites cambian entonces con el tamaño de cada subgrupo: calcula A₃, B₃ y B₄ para cada nᵢ y estima σ con todos los subgrupos juntos (por ejemplo, con la desviación estándar combinada). Los subgrupos con más valores tienen límites de Xbarra más angostos.

### ¿Por qué la gráfica S tiene límite inferior con n = 10 pero no con n = 5?

Con n ≤ 5 la fórmula de B₃ da un número negativo, así que el límite inferior se fija en 0. A partir de n = 6, la dispersión de s es lo bastante pequeña en relación con su media para tener un límite inferior positivo.

### ¿Puedo usar la gráfica S sola?

Sí. Si solo te interesa la consistencia dentro de los subgrupos, consulta la [gráfica S](learn:s-chart). Pero la media casi siempre importa, así que la mayoría grafica las dos.
