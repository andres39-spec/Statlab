---
title: Gráfica S: control de la desviación estándar de subgrupos
description: Cómo la gráfica S sigue la desviación estándar dentro de los subgrupos, cómo se calculan B₃, B₄ y c₄ para cualquier tamaño y un ejemplo que confirma una mejora.
slug: grafica-s
category: control-charts
tools: stat.control-charts.subgroups.s
related: xbar-s-chart, r-chart, generalized-variance-chart, special-cause-tests, control-charts-explained
updated: 2026-12-02
---

Una **gráfica S** muestra la desviación estándar muestral de cada subgrupo a lo largo del tiempo, con una línea central en la desviación estándar promedio s̄ y límites de control calculados con las constantes B₃ y B₄. Te dice si la dispersión a corto plazo de un proceso es estable, creció o bajó. Es la mitad inferior de la [gráfica Xbarra-S](learn:xbar-s-chart) y el equivalente de la [gráfica R](learn:r-chart) para subgrupos más grandes.

## En palabras sencillas

Mide una docena de resortes hechos en la misma hora y diferirán un poco. Esta gráfica traza, para cada grupo, la distancia típica de un resorte al promedio de su propio grupo, con líneas que marcan qué tan grande suele ser esa dispersión de forma ordinaria. Vigila la uniformidad y no el tamaño: si las piezas hechas juntas siguen tan parecidas como de costumbre, se dispersaron más o se volvieron más parejas. Sirve para grupos de unas diez piezas o más.

## Cuándo usarla

- Mides una característica continua en subgrupos racionales de unos 10 valores o más. Con tantos valores, la desviación estándar aprovecha los datos mucho mejor que el rango.
- El tamaño de los subgrupos cambia, por ejemplo porque algunas piezas se desechan antes de medirse.
- Lo principal es la consistencia: variación de peso entre tabletas, variación de espesor a lo ancho de una lámina, variación de fuerza entre resortes.
- Quieres confirmar que un cambio para reducir la variación de verdad funcionó.

Para subgrupos de 2 a 9 valores, la [gráfica R](learn:r-chart) funciona casi igual y es más fácil de calcular a mano. Para vigilar juntas la dispersión de varias características correlacionadas, consulta la [gráfica de varianza generalizada](learn:generalized-variance-chart).

## Cómo funciona

Para cada subgrupo, calcula la desviación estándar muestral sᵢ (dividiendo entre n − 1). Promédialas para obtener s̄. Los límites son

```formula
LCS = B₄s̄    LC = s̄    LCI = B₃s̄
```

Las dos constantes salen de c₄, el valor esperado de s para n valores normales con σ = 1. Puedes calcularlas para cualquier n:

```formula
c₄ = √(2/(n − 1)) · Γ(n/2) / Γ((n − 1)/2)
B₃ = máx(0, 1 − 3√(1 − c₄²)/c₄)    B₄ = 1 + 3√(1 − c₄²)/c₄
σ̂ = s̄ / c₄
```

Para n = 10, B₃ = 0.284 y B₄ = 1.716. Para n = 12, el tamaño del ejemplo, c₄ = 0.9776, B₃ = 0.354 y B₄ = 1.646. El límite inferior vale 0 hasta n = 5 y es positivo desde n = 6.

Aplica las pruebas 1 a 4 de las [pruebas de causas especiales](learn:special-cause-tests). La distribución de s es asimétrica, más aún con subgrupos pequeños, así que las pruebas de zonas 5 a 8 no tienen sus probabilidades habituales.

## Ejemplo

Una enrolladora fabrica resortes de compresión con una longitud libre nominal de 25.00 mm. Cada hora un inspector mide 12 resortes. El primer subgrupo fue:

25.02, 24.96, 24.97, 24.80, 25.14, 25.09, 24.97, 25.06, 25.02, 24.96, 25.08, 24.98 mm (s = 0.0872 mm)

Los primeros 20 subgrupos forman la base: s̄ = 0.0817 mm. Con n = 12:

- LCS = 1.646 × 0.0817 = 0.1345 mm.
- LCI = 0.354 × 0.0817 = 0.0289 mm.
- σ̂ = 0.0817 / 0.9776 = 0.0836 mm.

Después del subgrupo 20, mantenimiento cambió los rodillos enderezadores de alambre, que estaban gastados. Los límites se quedaron fijos y se graficaron 10 subgrupos más. El subgrupo 21 fue:

25.00, 24.97, 25.00, 24.98, 25.01, 25.06, 24.93, 25.05, 24.90, 24.89, 24.99, 25.00 mm (s = 0.0527 mm)

```chart
{"type": "control", "title": "Gráfica S de la longitud libre de los resortes", "y": [0.0872, 0.0451, 0.0972, 0.0779, 0.096, 0.0893, 0.0678, 0.0609, 0.0853, 0.0949, 0.0538, 0.0728, 0.0789, 0.0743, 0.078, 0.0791, 0.091, 0.0821, 0.1065, 0.1162, 0.0527, 0.0408, 0.0461, 0.0572, 0.0518, 0.0557, 0.0601, 0.0446, 0.0342, 0.0584], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2", "2"], "center": 0.0817, "ucl": 0.1345, "lcl": 0.0289, "xLabel": "Subgrupo", "yLabel": "Desviación estándar (mm)"}
```

Todos los subgrupos del 21 al 30 quedan bajo la línea central. La prueba 2 (9 seguidos de un lado) da una señal en el subgrupo 29. Ningún punto cruzó el límite inferior, pero la racha es una prueba fuerte de que la dispersión bajó: la s promedio de los subgrupos 21 a 30 es 0.0502 mm, lo que pone σ̂ en unos 0.0513 mm, casi 40% menos que antes. Cuando haya 20 subgrupos o más con los rodillos nuevos, el equipo calculará límites nuevos.

## Cómo interpretar los resultados

### En palabras sencillas

Antes de la reparación, los resortes de una misma hora quedaban típicamente a unos 0.08 mm del promedio de su grupo. Después de cambiar los rodillos gastados, cada uno de los diez grupos siguientes cayó debajo de la línea central, y la regla de nueve seguidos de un lado da la señal en el grupo 29: la dispersión bajó cerca de 40%, a unos 0.05 mm. Ningún punto suelto cruzó la línea inferior, pero la racha larga es la prueba. Como el cambio se hizo a propósito, es una buena noticia: una vez que se midan 20 grupos con los rodillos nuevos, calcula líneas nuevas a partir de ellos.

### Los detalles

- **Puntos arriba del LCS** indican que los valores de un subgrupo difirieron más de lo normal: una pieza floja, material mezclado, un problema intermitente de alimentación.
- **Rachas arriba de la línea central** indican que la dispersión creció y se quedó así.
- **Rachas abajo de la línea central, o puntos bajo el LCI,** indican que la dispersión bajó. Si nadie cambió nada a propósito, revisa primero la medición: un instrumento que se traba o que redondea demasiado también baja s.
- **σ̂ = s̄/c₄ es tu desviación estándar a corto plazo.** Úsala en una gráfica Xbarra o para Cp y Cpk en un [análisis de capacidad](learn:capability-analysis-normal).

## Errores comunes

- **Olvidar c₄.** s̄ subestima σ; con n = 12 el sesgo es de un 2%, con n = 5 de un 6%.
- **Mezclar tamaños de subgrupo sin ajustar los límites.** Con tamaños distintos, cada subgrupo lleva sus propios B₃ y B₄, y σ se estima mejor combinando las varianzas.
- **Recalcular los límites en cuanto aparece la racha.** Mantén los límites viejos hasta confirmar el cambio y tener suficientes subgrupos nuevos; mezclar periodos da límites que no describen a ninguno.
- **Subgrupos que incluyen flujos distintos.** Resortes de dos cabezales en un mismo subgrupo hacen que s mida la diferencia entre cabezales.

## Preguntas frecuentes

### ¿A partir de qué tamaño de subgrupo conviene la gráfica S en lugar de la R?

El corte habitual es alrededor de 10. Por debajo, el rango pierde poca información; por encima, ignora cada vez más datos y la desviación estándar se vuelve claramente más eficiente.

### ¿Cómo obtengo B₃ y B₄ para subgrupos de más de 10?

Calcula c₄ con la fórmula de la función gamma de arriba y luego B₃ y B₄ a partir de c₄. Una buena herramienta estadística lo hace por ti para cualquier tamaño de subgrupo.

### ¿Los datos no normales afectan la gráfica S?

Más que a la gráfica Xbarra. La desviación estándar de datos asimétricos varía más de un subgrupo a otro de lo que supone la teoría normal, así que puedes ver puntos de más arriba del LCS. Revisa la forma de los datos con un [histograma](learn:histogram) si la gráfica S da señales seguido sin una causa clara.

### ¿Debo graficar la varianza en lugar de la desviación estándar?

Puedes hacerlo, y los límites salen entonces de la distribución chi-cuadrada. La desviación estándar está en las mismas unidades que los datos, así que a la mayoría le resulta más fácil de leer.
