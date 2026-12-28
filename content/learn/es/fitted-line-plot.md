---
title: Gráfica de línea ajustada: regresión lineal simple con ejemplo
description: Cómo una gráfica de línea ajustada muestra una regresión lineal o cuadrática simple, cómo leer la ecuación, S, R² y las bandas de predicción.
slug: grafica-de-linea-ajustada
category: regression
tools: stat.regression.fitted-line
related: regression-analysis, scatterplot, correlation, nonlinear-regression, orthogonal-regression
updated: 2026-12-02
---

Una **gráfica de línea ajustada** dibuja tus datos como una gráfica de dispersión con la recta de regresión por mínimos cuadrados, y muestra a un lado la ecuación, S y R². Es la regresión lineal simple en imagen: un predictor, una respuesta y una recta (o una curva, si eliges un modelo cuadrático o cúbico) que puedes revisar a simple vista contra los puntos.

## En palabras sencillas

Una gráfica de línea ajustada dibuja tus datos como puntos, un ajuste contra un resultado, y traza entre ellos la línea recta que queda más cerca de todos los puntos a la vez. La ecuación de la línea te dice cuánto cambia el resultado por cada paso del ajuste, y la dispersión de los puntos alrededor de la línea te dice qué tanto puede alejarse de ella una sola pieza. Puedes revisar a simple vista si una línea recta de verdad ajusta.

## Cuándo usarla

- Quieres saber cómo cambia una variable con otra: fuerza de sujeción con el par de apriete, dureza con la temperatura de revenido, deriva con el tiempo.
- Necesitas una ecuación de calibración o de conversión a partir de un predictor.
- Quieres ver si una recta basta o si los datos se curvan.
- Quieres bandas de predicción que muestren cuánto se dispersan los valores individuales alrededor de la recta.

Con dos o más predictores, usa el [análisis de regresión](learn:regression-analysis). Cuando las dos variables tienen error de medición, como al comparar dos instrumentos, usa la [regresión ortogonal](learn:orthogonal-regression). Para una curva con forma física conocida, como un decaimiento exponencial, consulta la [regresión no lineal](learn:nonlinear-regression).

## Cómo funciona

Los mínimos cuadrados eligen la pendiente y la ordenada al origen que hacen lo más pequeña posible la suma de las distancias verticales al cuadrado entre los puntos y la recta:

```formula
b₁ = Σ(xᵢ − x̄)(yᵢ − ȳ) / Σ(xᵢ − x̄)²        b₀ = ȳ − b₁x̄
```

La gráfica reporta:

- **La ecuación** ŷ = b₀ + b₁x.
- **S**, la desviación estándar de los puntos alrededor de la recta: √(SCE / (n − 2)).
- **R²**, la proporción de la variación de y que explica la recta, y el **R² (ajustado)**.
- Una **tabla ANOVA** cuya prueba F pregunta si la pendiente difiere de cero.

Una buena gráfica también dibuja dos pares de bandas. La **banda de confianza** muestra dónde está probablemente la recta media verdadera; la **banda de predicción** muestra dónde caerá probablemente una observación nueva. En un valor x₀, con Sxx = Σ(xᵢ − x̄)² y t el percentil 97.5 de la distribución t con n − 2 grados de libertad:

```formula
IP 95% = ŷ₀ ± t · S · √(1 + 1/n + (x₀ − x̄)²/Sxx)
```

El intervalo de confianza tiene la misma forma sin el "1 +" dentro de la raíz, así que siempre es más angosto.

Un modelo **cuadrático** agrega un término x² (ŷ = b₀ + b₁x + b₂x²). Elígelo cuando los residuos se curven y su término x² sea significativo, no solo porque sube el R²: el R² siempre sube al agregar un término.

## Ejemplo

Una línea de ensamble aprieta tornillos M10 por par de apriete, pero el diseño pide fuerza de sujeción. Un técnico aprieta 16 tornillos sobre una celda de carga, dos en cada par de 20 a 55 N·m, y registra la fuerza de sujeción (kN):

| Par (N·m) | 20 | 20 | 25 | 25 | 30 | 30 | 35 | 35 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fuerza de sujeción (kN) | 9.6 | 9.0 | 12.2 | 12.6 | 15.6 | 15.2 | 17.0 | 16.6 |
| **Par (N·m)** | **40** | **40** | **45** | **45** | **50** | **50** | **55** | **55** |
| Fuerza de sujeción (kN) | 20.9 | 21.9 | 22.3 | 21.0 | 23.5 | 26.9 | 27.4 | 25.1 |

```chart
{"type": "scatter", "title": "Fuerza de sujeción contra par de apriete, con recta ajustada", "x": [20, 20, 25, 25, 30, 30, 35, 35, 40, 40, 45, 45, 50, 50, 55, 55], "y": [9.6, 9.0, 12.2, 12.6, 15.6, 15.2, 17.0, 16.6, 20.9, 21.9, 22.3, 21.0, 23.5, 26.9, 27.4, 25.1], "fit": true, "xLabel": "Par de apriete (N·m)", "yLabel": "Fuerza de sujeción (kN)"}
```

La recta ajustada:

```formula
Fuerza de sujeción = 0.157 + 0.4905 · Par
```

S = 1.202 kN, R² = 96.15%, R² (ajustado) = 95.87%.

| Fuente | GL | SC | MC | F | P |
| --- | --- | --- | --- | --- | --- |
| Regresión | 1 | 505.19 | 505.19 | 349.62 | < 0.001 |
| Error | 14 | 20.23 | 1.445 | | |
| Total | 15 | 525.42 | | | |

El error estándar de la pendiente es 0.0262 (t = 18.70), y la ordenada al origen, 0.157 con un error estándar de 1.029, no se distingue de cero (p = 0.881), como espera la física: sin par no hay fuerza.

Con el par especificado de 40 N·m, la recta predice 19.78 kN. El intervalo de confianza del 95% para la fuerza media es de 19.12 a 20.44 kN, pero el intervalo de predicción del 95% para un solo tornillo es de 17.11 a 22.44 kN, con t = 2.145 para 14 grados de libertad.

Un modelo cuadrático da un coeficiente de Par² de −0.00374 con p = 0.161 y solo baja S a 1.153 kN, así que la recta basta.

## Cómo interpretar los resultados

### En palabras sencillas

Cada newton-metro adicional de par de apriete añade unos 0.49 kilonewtons de fuerza de sujeción, y sin par la línea pasa cerca de fuerza cero, como debe. La línea explica el 96% de cómo varían las fuerzas de sujeción. Con los 40 newton-metros especificados, el tornillo promedio sujeta unos 19.8 kilonewtons, pero los tornillos individuales van de unos 17.1 a 22.4, porque la fricción varía de un tornillo a otro y ningún ajuste de par la elimina. La dispersión también crece con más par, así que ahí los tornillos individuales se alejan más de lo que sugiere ese rango. Si la fuerza de sujeción importa en cada tornillo, apretar solo por par no basta.

### Los detalles

- **La pendiente responde la mayoría de las preguntas.** Cada N·m adicional agrega unos 0.49 kN de fuerza de sujeción.
- **S y la banda de predicción te dicen qué esperar de una pieza.** A 40 N·m, los tornillos individuales varían unos ±2.7 kN, cerca de ±13% de la media. Esa dispersión viene de la fricción, y ningún ajuste de par la elimina.
- **Mira los residuos, no solo la recta.** Aquí la dispersión crece con el par: los residuos tienen una raíz cuadrática media de unos 0.55 kN de 20 a 35 N·m y de unos 1.49 kN de 40 a 55 N·m. La banda de predicción supone una dispersión constante, así que es demasiado ancha con par bajo y demasiado angosta con par alto. La fricción del tornillo varía en proporción a la carga, lo que explica el embudo.
- **El R² depende del rango de x.** Probar solo de 38 a 42 N·m daría la misma dispersión pero un R² mucho menor. Juzga el ajuste por S, no por R².
- **Una pendiente significativa no es una relación fuerte.** Con muchos puntos, hasta una pendiente débil tiene un valor p diminuto. Lee el tamaño de la pendiente y S.

## Errores comunes

- **Usar la banda de confianza como si contuviera piezas individuales.** Describe la recta media. Para una pieza contra un límite, usa la banda de predicción.
- **Agregar un término cuadrático porque subió el R².** Revisa que su valor p sea pequeño y que los residuos de la recta de verdad se curven.
- **Intercambiar x y y.** Hacer la regresión del par sobre la fuerza da otra recta. Pon en x la variable que fijas o conoces y en y la que quieres predecir.
- **Extrapolar más allá de los datos.** Arriba de 55 N·m el tornillo puede fluir y la recta deja de aplicar.
- **Ajustar una recta a dos nubes.** Si los puntos forman dos grupos, la recta solo los une; mejor investiga los grupos.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de línea ajustada y una gráfica de dispersión?

Una [gráfica de dispersión](learn:scatterplot) solo muestra los puntos. La gráfica de línea ajustada agrega la recta de regresión, su ecuación, S, R² y, si quieres, las bandas de confianza y de predicción.

### ¿Cómo se relaciona R² con el coeficiente de correlación?

Para una recta con un solo predictor, R² es el cuadrado de la [correlación](learn:correlation) de Pearson r. Aquí r = 0.981 y R² = 0.9615.

### ¿Debo forzar la recta a pasar por cero?

Por lo general no, aunque la física diga que debe pasar por el origen. Ajusta la ordenada al origen y revisa si difiere de cero, como en el ejemplo. Forzarla cambia el significado de R² y puede sesgar la pendiente si la relación se curva cerca de cero.

### ¿Cuándo uso un modelo cuadrático o cúbico?

Cuando los residuos de la recta muestran una curva y el término de mayor orden es significativo. Reserva los modelos cúbicos para casos con una razón clara; se tuercen mucho fuera de los datos.
