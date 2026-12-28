---
title: Superficie de respuesta: diseño central compuesto y Box-Behnken
description: Cómo un diseño de superficie de respuesta encuentra el óptimo: central compuesto y Box-Behnken, el modelo cuadrático y su punto estacionario, con un ejemplo.
slug: diseno-de-superficie-de-respuesta
category: doe
tools: stat.doe.response-surface.create, stat.doe.response-surface.analyze
related: factorial-design, response-optimizer, contour-plot, 3d-surface-plot, doe-explained, optimal-design
updated: 2026-12-02
---

Un **diseño de superficie de respuesta** es un experimento hecho para ajustar un modelo curvo (cuadrático) de la respuesta, de modo que puedas encontrar los ajustes de los factores que la maximizan, la minimizan o la llevan a una meta. Cada factor se corre en tres o más niveles. Los dos diseños clásicos son el **diseño central compuesto** (CCD), un factorial más puntos axiales y centrales, y el **diseño de Box-Behnken**, que usa los puntos medios de las aristas del espacio de factores más puntos centrales.

## En palabras sencillas

Cuando un resultado sube hasta un máximo y luego baja conforme aumenta un ajuste, como el pan que mejora con el tiempo de horneado hasta que se quema, un experimento simple de dos niveles no puede encontrar el máximo. Un diseño de superficie de respuesta prueba cada ajuste en tres o más niveles, acomodados con inteligencia, para poder ajustar una superficie curva y ubicar la cima de la colina, el fondo del valle o los ajustes que dan en un objetivo.

## Cuándo usarlo

- Ya sabes cuáles son los dos a cuatro factores que importan, normalmente por un experimento de [cribado](learn:screening-design) o [factorial](learn:factorial-design).
- Los puntos centrales de ese experimento mostraron curvatura, o esperas un máximo, como el rendimiento contra la temperatura.
- Quieres una ventana de operación, no solo un orden de factores, y piensas usar una [gráfica de contorno](learn:contour-plot) o el [optimizador de respuesta](learn:response-optimizer).

## Cómo funciona

El diseño permite ajustar un modelo cuadrático completo. Para dos factores codificados x₁ y x₂:

```formula
ŷ = b₀ + b₁x₁ + b₂x₂ + b₁₁x₁² + b₂₂x₂² + b₁₂x₁x₂
```

**Diseño central compuesto.** Tres tipos de puntos: las 2ᵏ esquinas factoriales en ±1, 2k puntos axiales (o de estrella) a distancia ±α sobre cada eje, y varios puntos centrales. La elección de α importa:

- **Rotable:** α = (número de puntos factoriales)^(1/4), que es 1.414 con dos factores y 1.682 con tres. Así la varianza de predicción depende solo de la distancia al centro.
- **Centrado en las caras:** α = 1, de modo que cada factor tiene solo tres niveles y no sale del rango original. Úsalo cuando los ajustes axiales más allá de ±1 son imposibles o peligrosos.

Un CCD se puede correr por etapas: si un factorial con puntos centrales muestra curvatura, agregas los puntos axiales y algunos puntos centrales más como un segundo bloque.

**Diseño de Box-Behnken.** Cada corrida pone dos factores en ±1 y los demás en 0, más puntos centrales. Con tres factores son 12 puntos medios de aristas más, normalmente, 3 puntos centrales: 15 corridas, contra 20 de un CCD típico (8 + 6 + 6). Un Box-Behnken nunca pone todos los factores en sus extremos al mismo tiempo, lo que ayuda cuando las combinaciones de esquina son riesgosas. No se puede construir por etapas a partir de un factorial.

**Encontrar el óptimo.** Escribe la parte cuadrática como una matriz B (b₁₁ y b₂₂ en la diagonal, b₁₂/2 fuera de ella) y la parte lineal como un vector b. El punto estacionario es donde la pendiente vale cero:

```formula
xₛ = −½ B⁻¹ b
```

Si todos los valores propios de B son negativos, xₛ es un máximo; si todos son positivos, un mínimo; con signos mezclados, un punto silla.

## Ejemplo

Un reactor por lotes produce un intermedio cuyo rendimiento depende de la temperatura (80 a 100 °C) y del tiempo de reacción (30 a 60 min). El equipo corre un CCD rotable: 4 corridas factoriales, 4 axiales con α = 1.414 y 5 centrales, 13 en orden aleatorio. Las unidades codificadas son x₁ = (T − 90)/10 y x₂ = (t − 45)/15.

| Corrida | T (°C) | t (min) | Rendimiento (%) |
| --- | --- | --- | --- |
| 1 | 80.0 | 30.0 | 70.6 |
| 2 | 100.0 | 30.0 | 77.5 |
| 3 | 80.0 | 60.0 | 76.7 |
| 4 | 100.0 | 60.0 | 79.8 |
| 5 | 75.9 | 45.0 | 72.6 |
| 6 | 104.1 | 45.0 | 79.2 |
| 7 | 90.0 | 23.8 | 74.4 |
| 8 | 90.0 | 66.2 | 79.4 |
| 9–13 | 90.0 | 45.0 | 80.4, 80.8, 80.1, 79.4, 79.5 |

El ajuste por mínimos cuadrados en unidades codificadas es:

```formula
ŷ = 80.04 + 2.42x₁ + 1.93x₂ − 2.13x₁² − 1.63x₂² − 0.95x₁x₂
```

El R² es 0.986 y la desviación estándar residual es 0.51%. Todos los términos son significativos: el menor |t| es 3.73 (la interacción), contra t₀.₉₇₅,₇ = 2.365. Los cinco puntos centrales dan una estimación del error puro, y la prueba de falta de ajuste está lejos de ser significativa (F = 0.38 con 3 y 4 grados de libertad, p = 0.77), así que el modelo cuadrático es adecuado.

El punto estacionario es x₁ = 0.465, x₂ = 0.457, es decir 94.6 °C y 51.9 min, con un rendimiento predicho de 81.0%. Los dos valores propios de B (−2.42 y −1.35) son negativos, así que es un máximo.

```chart
{"type": "lines", "title": "Rendimiento predicho contra temperatura en tres tiempos de reacción", "x": ["76", "80", "84", "88", "92", "96", "100", "104"], "series": [{"name": "30 min", "y": [67.58, 70.97, 73.69, 75.71, 77.06, 77.73, 77.71, 77.01]}, {"name": "45 min", "y": [72.48, 75.49, 77.82, 79.47, 80.44, 80.72, 80.32, 79.24]}, {"name": "60 min", "y": [74.11, 76.74, 78.69, 79.96, 80.55, 80.45, 79.68, 78.22]}], "xLabel": "Temperatura (°C)", "yLabel": "Rendimiento predicho (%)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

El modelo curvo se ajusta de cerca a los 13 lotes, y las corridas repetidas en el centro no muestran nada que se le escape, así que se puede confiar en él dentro de la región probada. Su máximo está en unos 94.6 grados y 52 minutos, con un rendimiento previsto de cerca de 81%. La cima de la colina es plana: de 90 a 98 grados y de 45 a 60 minutos, el rendimiento se queda a menos de un punto del mejor, una ventana de operación cómoda. La mejor temperatura baja un poco conforme se alarga el tiempo. Corre tres o cuatro lotes en el máximo para confirmar el rendimiento antes de cambiar el proceso.

### Los detalles

- **Revisa el modelo antes que el óptimo.** Primero un buen R², una falta de ajuste no significativa y residuos limpios; un óptimo de un modelo pobre es una adivinanza.
- **La superficie es plana cerca de la cima.** Entre 90 y 98 °C y de 45 a 60 min, el rendimiento predicho queda a cerca de un punto porcentual del máximo. Esa zona plana suele ser mejor ventana de operación que el punto estacionario exacto, porque tolera la deriva normal.
- **La interacción inclina la cresta.** Con b₁₂ = −0.95, la mejor temperatura baja un poco al aumentar el tiempo, como muestran las curvas.
- **Confirma.** Corre tres o cuatro lotes a 94.6 °C y 52 min. El promedio debe caer dentro del intervalo de predicción alrededor de 81%.

## Errores comunes

- **Empezar con un diseño de superficie de respuesta.** Con más de cuatro o cinco factores cuesta demasiadas corridas; criba primero.
- **Confiar en un punto estacionario fuera de la región del diseño.** Si xₛ cae muy lejos de ±α, el modelo está extrapolando. Mueve la región (por ejemplo, por ascenso más pronunciado) y corre un diseño nuevo.
- **Elegir un α rotable que el proceso no puede correr.** Verifica que los ajustes axiales sean factibles antes de comprometerte; si no, usa un CCD centrado en las caras o un Box-Behnken.
- **Pocos puntos centrales.** Llevan la estimación del error puro y la prueba de falta de ajuste. Lo típico es de tres a seis.

## Preguntas frecuentes

### ¿Central compuesto o Box-Behnken?

Usa un CCD si ya corriste un factorial (puedes agregarle los puntos axiales) o quieres cinco niveles por factor. Usa un Box-Behnken si las combinaciones de esquina son peligrosas o solo quieres tres niveles. Con tres factores, el Box-Behnken suele necesitar menos corridas.

### ¿Qué significa rotable?

Que la precisión de una predicción depende solo de qué tan lejos está el punto del centro, no de su dirección. Es una comodidad, no un requisito; un diseño centrado en las caras no es rotable, pero muchas veces es más práctico.

### ¿Y si el punto estacionario es un punto silla?

Entonces no hay un único mejor punto dentro de la región: la respuesta sube en una dirección y baja en otra. Sigue la dirección en que sube con corridas nuevas, u optimiza a lo largo de una cresta que también cumpla tus otras restricciones.

### ¿Y si la región tiene restricciones?

Si algunas combinaciones no se pueden correr, un diseño estándar no cabe en la región. Usa un [diseño óptimo](learn:optimal-design) que elija corridas solo dentro de la región factible.
