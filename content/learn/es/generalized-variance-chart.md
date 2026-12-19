---
title: Gráfica de varianza generalizada: dispersión multivariada
description: Cómo la gráfica de varianza generalizada sigue el determinante de la matriz de covarianzas de cada subgrupo, sus límites con b₁ y b₂ y un ejemplo de torno.
slug: grafica-de-varianza-generalizada
category: control-charts
tools: stat.control-charts.multivariate.generalized-variance
related: t-squared-chart, mewma-chart, s-chart, xbar-s-chart, correlation
updated: 2026-12-02
---

Una **gráfica de varianza generalizada** vigila la dispersión de varias variables correlacionadas a la vez. Para cada subgrupo calcula la matriz de covarianzas muestral S y grafica su determinante |S|, un solo número que crece cuando las variables se dispersan más o dejan de moverse juntas. Es la compañera multivariada de la [gráfica S](learn:s-chart), y por lo general se usa junto con una [gráfica T²](learn:t-squared-chart), que vigila el vector de medias.

## En palabras sencillas

Cuando una pieza tiene dos mediciones que normalmente se mueven juntas, como dos diámetros cortados por la misma herramienta, un problema puede aparecer como un cambio en cómo se mueven juntas y no en una sola de ellas. Esta gráfica vigila la dispersión conjunta de varias mediciones a la vez: para cada grupo pequeño de piezas resume en un solo número la dispersión de todas las mediciones y la forma en que se mueven juntas. Un punto arriba de la línea superior dice que las mediciones se han dispersado más como conjunto.

## Cuándo usarla

- Mides dos o más características correlacionadas en cada unidad y las reúnes en subgrupos racionales de n unidades, con n mayor que el número de variables p.
- Quieres una sola gráfica para la variabilidad del conjunto, incluida la relación entre las variables, en lugar de una gráfica S por variable.
- Tienes una base estable para estimar la covarianza en control.

Si las variables son casi independientes, las gráficas S separadas son más fáciles de leer. Para vigilar la ubicación de las variables, usa la [gráfica T²](learn:t-squared-chart) o, para corrimientos pequeños, la [gráfica MEWMA](learn:mewma-chart).

## Cómo funciona

Para p variables medidas en un subgrupo de n unidades, S es la matriz p × p de varianzas y covarianzas muestrales. Con dos variables:

```formula
|S| = s₁² · s₂² − s₁₂² = s₁² · s₂² · (1 − r²)
```

donde s₁₂ es la covarianza y r la correlación dentro del subgrupo. |S| sube cuando sube cualquiera de las varianzas, y también cuando la correlación se debilita, porque los puntos ya no quedan cerca de una línea.

Si la matriz de covarianzas en control es Σ, la media de |S| es b₁|Σ| y su varianza es b₂|Σ|², con constantes que dependen solo de n y p:

```formula
b₁ = ∏(n − i) / (n − 1)ᵖ
b₂ = ∏(n − i) · [∏(n − j + 2) − ∏(n − j)] / (n − 1)²ᵖ
```

Cada producto va de i, j = 1 a p. La gráfica usa límites a tres desviaciones estándar de la media:

```formula
LC  = b₁ |Σ|
LCS = |Σ| (b₁ + 3√b₂)
LCI = máx(0, |Σ| (b₁ − 3√b₂))
```

Cuando Σ no se conoce, estima |Σ| como el promedio de |S| de los subgrupos de base dividido entre b₁; la línea central es entonces ese mismo promedio. Para p = 2 y n = 5, b₁ = 0.75 y b₂ = 0.84375, así que el LCS es 3.5057 |Σ|, y el LCI es 0 porque b₁ − 3√b₂ es negativo. El LCI se queda en cero para todos los tamaños de subgrupo comunes.

La distribución de |S| es muy asimétrica, así que estos límites no dan la tasa de falsas alarmas de 0.27% de una gráfica de Shewhart. Para p = 2 hay un resultado exacto: 2(n − 1)√(|S|/|Σ|) sigue una distribución chi-cuadrada con 2n − 4 grados de libertad. Con n = 5, eso deja alrededor de 2% de los subgrupos en control arriba del LCS de 3 sigmas, más o menos uno de cada 49. Si es demasiado, usa el límite de probabilidad:

```formula
LCS (p = 2) = |Σ| · [χ²(0.99865; 2n − 4) / (2(n − 1))]²
```

que para n = 5 es |Σ| × (21.739/8)² = 7.384 |Σ|.

Usa solo la prueba 1, un punto arriba del LCS. La distribución asimétrica no tiene zonas simétricas, así que las pruebas de rachas y zonas de las [pruebas de causas especiales](learn:special-cause-tests) no aplican.

## Ejemplo

Un torno CNC maquina una flecha con dos muñones de rodamiento, de 25.000 mm y 30.000 mm nominales, en un solo montaje. La misma herramienta corta los dos muñones, así que sus desviaciones respecto al nominal tienen correlación positiva. Cada hora, un operador mide cinco flechas consecutivas. Una base estable de 25 subgrupos dio un promedio de |S| de 1140.8 µm⁴, así que:

- |Σ| estimado = 1140.8 / 0.75 = 1521.0 µm⁴
- LC = 1140.8 µm⁴
- LCS = 1521.0 × 3.5057 = 5332 µm⁴, LCI = 0

Las desviaciones respecto al nominal (µm) de dos de los 20 subgrupos siguientes:

| Subgrupo | Muñón | Flecha 1 | Flecha 2 | Flecha 3 | Flecha 4 | Flecha 5 |
| --- | --- | --- | --- | --- | --- | --- |
| 6 | 25 mm | 9 | 4 | 3 | −9 | −4 |
| 6 | 30 mm | 9 | 9 | 1 | −3 | −7 |
| 15 | 25 mm | −2 | −16 | −23 | 3 | −1 |
| 15 | 30 mm | −17 | −6 | −11 | −30 | 0 |

Para el subgrupo 6, s₁² = 50.3, s₂² = 51.2 y s₁₂ = 42.4, así que |S| = 50.3 × 51.2 − 42.4² = 777.6 µm⁴. Para el subgrupo 15, s₁² = 123.7, s₂² = 131.7 y s₁₂ = −51.55, así que |S| = 123.7 × 131.7 − 51.55² = 13,634 µm⁴.

```chart
{"type": "control", "title": "Gráfica de varianza generalizada de los diámetros de los muñones", "y": [1539, 233, 670, 1470, 513, 778, 298, 44, 3555, 15, 646, 1089, 886, 1469, 13634, 597, 321, 167, 2570, 764], "center": 1141, "ucl": 5332, "lcl": 0, "xLabel": "Subgrupo", "yLabel": "|S| (µm⁴)"}
```

El subgrupo 15 queda muy arriba del LCS, y también arriba del límite de probabilidad de 7.384 × 1521.0 = 11,231 µm⁴. Las gráficas S separadas, con la misma base, no lo habrían marcado: sus desviaciones estándar, 11.1 y 11.5 µm, están abajo de los límites de las gráficas S, 11.9 y 14.9 µm. Lo que cambió fue la combinación: los dos muñones se dispersaron más y dejaron de moverse juntos (r = −0.40 en este subgrupo, contra una correlación positiva en la base). El tornillo de sujeción del portaherramientas se había aflojado, así que el inserto se movía un poco entre cortes. Se apretó el tornillo con su par y se revisó en el siguiente cambio de herramienta.

## Cómo interpretar los resultados

### En palabras sencillas

El subgrupo 15, el grupo pequeño número 15 medido junto, queda muy arriba de la línea superior, mientras que el subgrupo 6 está holgadamente debajo de la línea central. Las gráficas de cada muñón por separado no habrían detectado el subgrupo 15: la dispersión de cada muñón era solo un poco más ancha de lo usual y seguía dentro de las líneas de su propia gráfica. Lo que cambió fue la combinación: los dos muñones se dispersaron más y dejaron de moverse juntos, uno subía cuando el otro bajaba. La causa fue un tornillo de sujeción flojo en el portaherramientas. Usa esta gráfica junto con una gráfica de los promedios, y lee primero esta.

### Los detalles

- **Un punto arriba del LCS** indica que la dispersión conjunta creció. Revisa la desviación estándar de cada variable y la correlación en ese subgrupo para ver si subió una varianza, cambió la correlación o ambas cosas.
- **Puntos cerca de cero** aparecen cuando los puntos del subgrupo quedan casi sobre una línea o una variable casi no varía. Revisa si un medidor se atoró o si los valores se registraron con muy poca resolución.
- **Úsala junto con la gráfica T².** La gráfica de varianza generalizada vigila la dispersión; la T² vigila la media. Lee primero la de dispersión, como con las gráficas Xbarra y S.

## Errores comunes

- **Esperar 0.27% de falsas alarmas.** Con subgrupos pequeños, los límites de 3 sigmas marcan alrededor de un subgrupo en control de cada 50 cuando p = 2. Usa límites de probabilidad si eso importa.
- **Depender solo de ella.** Matrices de covarianzas distintas pueden tener el mismo determinante. Si una varianza sube mientras otra baja, |S| casi no se mueve, así que vigila también las desviaciones estándar de cada variable.
- **Subgrupos demasiado pequeños.** n debe ser mayor que p, o |S| vale cero por construcción. Los subgrupos más grandes dan un |S| mucho más estable.
- **Estimar |Σ| con datos con causas especiales.** Como en cualquier base de fase I, quita los subgrupos con causas asignables y vuelve a calcular.

## Preguntas frecuentes

### ¿Qué mide el determinante de la matriz de covarianzas?

Para dos variables, |S| es proporcional al cuadrado del área de la elipse que contiene a la mayoría de los puntos. Más dispersión en cualquiera de las variables, o una correlación más débil, hace más grande esa elipse.

### ¿Por qué el límite inferior de control es cero?

Porque b₁ − 3√b₂ es negativo para los tamaños de subgrupo que se usan en la práctica. La distribución de |S| es asimétrica, con una cola superior larga, así que tres desviaciones estándar abajo de la media caen por debajo de cero.

### ¿Puedo usarla con observaciones individuales?

No. |S| necesita al menos p + 1 unidades en cada subgrupo. Con observaciones individuales, vigila la media con una [gráfica T²](learn:t-squared-chart) y revisa la estabilidad de la covarianza con una ventana móvil.

### ¿En qué se diferencia de una gráfica S?

Una [gráfica S](learn:s-chart) vigila la desviación estándar de una variable. La gráfica de varianza generalizada combina las varianzas y covarianzas de varias variables en un solo número, así que también reacciona cuando cambia la relación entre ellas.
