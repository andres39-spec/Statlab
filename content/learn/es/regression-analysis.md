---
title: Análisis de regresión múltiple: cómo ajustarlo e interpretarlo
description: Cómo ajustar una regresión lineal múltiple, leer coeficientes, valores p, R² y la tabla ANOVA, revisar residuos y elegir términos con pasos, AICc o BIC.
slug: analisis-de-regresion
category: regression
tools: stat.regression.fit
related: fitted-line-plot, best-subsets, correlation, general-linear-model, response-optimizer
updated: 2026-12-02
---

El **análisis de regresión** ajusta una ecuación que predice una respuesta, como la rugosidad superficial, a partir de uno o más predictores, como el avance y la velocidad de corte. Cada coeficiente te dice cuánto cambia la respuesta cuando un predictor se mueve una unidad y los demás se quedan fijos, y su valor p te dice si ese cambio se distingue del ruido. Con más de un predictor se llama regresión múltiple.

## En palabras sencillas

La regresión ajusta una ecuación que predice un resultado, como la rugosidad de una superficie maquinada, a partir de los ajustes que podrían moverlo, como el avance y la velocidad de corte. Cada número de la ecuación dice cuánto se mueve el resultado cuando un ajuste se mueve una unidad y los demás se quedan igual, como una receta dice cuánto más dulce queda un pastel por cucharada de azúcar. También dice qué ajustes hacen una diferencia que se puede distinguir del ruido.

## Cuándo usarlo

- Quieres saber qué ajustes del proceso mueven una característica de calidad, y cuánto.
- Necesitas una ecuación de predicción, por ejemplo para elegir ajustes que den un objetivo o para estimar un valor que no puedes medir directamente.
- Tienes datos históricos con varias entradas candidatas y quieres separar sus efectos, algo que un conjunto de [gráficas de dispersión](learn:scatterplot) por separado no logra.
- Corriste un experimento diseñado y quieres un modelo para el [optimizador de respuesta](learn:response-optimizer).

Con un solo predictor, la [gráfica de línea ajustada](learn:fitted-line-plot) muestra el mismo ajuste en imagen. Para factores categóricos con datos desbalanceados, consulta el [modelo lineal general](learn:general-linear-model).

## Cómo funciona

El modelo dice que la respuesta es una constante más una suma ponderada de los predictores más un error aleatorio:

```formula
y = β₀ + β₁x₁ + β₂x₂ + … + βₖxₖ + ε
```

Los mínimos cuadrados eligen los coeficientes b₀ a bₖ que hacen lo más pequeña posible la suma de los residuos al cuadrado (observado menos ajustado). En forma de matrices, con X formada por una columna de unos y una columna por predictor:

```formula
b = (XᵀX)⁻¹ Xᵀy
```

De los residuos sale la suma de cuadrados del error SCE, con n − p grados de libertad (n filas, p coeficientes contando la constante). Todo lo demás se deriva de ahí:

- **S**, la desviación estándar de los residuos, es √(SCE / (n − p)). Es el error típico de predicción, en las unidades de la respuesta.
- **EE del coef.** es el error estándar de cada coeficiente; **T** = Coef / EE, y el **valor p** sale de la distribución t con n − p grados de libertad.
- **R²** es la proporción de la variación explicada, y **R² (ajustado)** penaliza los términos de más:

```formula
R² = 1 − SCE/SCT        R²(ajust) = 1 − (SCE/(n − p)) / (SCT/(n − 1))
```

- La **tabla ANOVA** prueba todos los predictores a la vez: F = (SCR / (p − 1)) / (SCE / (n − p)).
- El **FIV** (factor de inflación de la varianza) muestra cuánto infla cada error estándar la correlación entre predictores. Lo ideal son valores cercanos a 1; arriba de 5 a 10, los coeficientes se vuelven inestables.

Para elegir qué términos conservar, los métodos **por pasos** agregan o quitan un término a la vez, ya sea por valor p (una elección común es α = 0.15 para entrar y para salir) o por un criterio de información. Este artículo usa estas formas, que omiten una constante que se cancela al comparar modelos ajustados a los mismos datos:

```formula
AICc = n·ln(SCE/n) + 2p + 2p(p + 1)/(n − p − 1)        BIC = n·ln(SCE/n) + p·ln(n)
```

Menor es mejor. El BIC castiga más los términos extra que el AICc, así que tiende a elegir modelos más pequeños. Para comparar todos los modelos posibles a la vez, usa [mejores subconjuntos](learn:best-subsets).

**En StatLab**, **Estadísticas › Regresión › Ajustar modelo de regresión…** toma la respuesta, los predictores continuos, los categóricos si los hay (cada uno comparado con su primer nivel) y el modelo: el efecto propio de cada predictor, también la interacción de cada par, o esas y los cuadrados de los predictores continuos. Da la ecuación (una por cada grupo), los coeficientes con sus pruebas y FIV, S, R², R²(ajust.), R²(pred.), AICc y BIC, el análisis de varianza con la suma de cuadrados ajustada de cada término, una prueba de falta de ajuste cuando se repiten valores, y las filas poco comunes. Su AICc y su BIC conservan la verosimilitud completa y cuentan la desviación estándar del error como parámetro (−2 ln L = n·ln(SCE/n) + n + n·ln 2π, con p + 1 parámetros), así que para el ejemplo de abajo imprime AICc −38.22 y BIC −38.77 para el modelo completo y −41.97 y −41.49 sin refrigerante: otros números que las formas de arriba, la misma elección.

## Ejemplo

Una celda de torneado quiere predecir la rugosidad Ra (µm) de una flecha. Una ingeniera corre 18 piezas con distintos avances (mm/rev), velocidades de corte (m/min) y concentraciones de refrigerante (%):

| Corrida | Avance | Velocidad | Refrigerante | Ra | Corrida | Avance | Velocidad | Refrigerante | Ra |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 0.10 | 150 | 4 | 0.93 | 10 | 0.30 | 250 | 6 | 2.32 |
| 2 | 0.15 | 200 | 6 | 1.28 | 11 | 0.10 | 150 | 8 | 0.99 |
| 3 | 0.20 | 250 | 8 | 1.56 | 12 | 0.15 | 200 | 4 | 1.28 |
| 4 | 0.25 | 150 | 6 | 2.05 | 13 | 0.20 | 250 | 6 | 1.58 |
| 5 | 0.30 | 200 | 8 | 2.42 | 14 | 0.25 | 150 | 8 | 2.06 |
| 6 | 0.10 | 250 | 4 | 0.68 | 15 | 0.30 | 200 | 4 | 2.44 |
| 7 | 0.15 | 200 | 8 | 1.27 | 16 | 0.15 | 150 | 6 | 1.40 |
| 8 | 0.20 | 250 | 4 | 1.69 | 17 | 0.20 | 200 | 4 | 1.53 |
| 9 | 0.25 | 150 | 6 | 2.09 | 18 | 0.25 | 250 | 8 | 1.94 |

El modelo con los tres predictores:

| Término | Coef | EE del coef. | T | P | FIV |
| --- | --- | --- | --- | --- | --- |
| Constante | 0.3833 | 0.0976 | 3.93 | 0.002 | |
| Avance | 7.666 | 0.229 | 33.41 | < 0.001 | 1.08 |
| Velocidad | −0.001488 | 0.000368 | −4.04 | 0.001 | 1.04 |
| Refrigerante | 0.0034 | 0.0093 | 0.37 | 0.717 | 1.06 |

S = 0.0626 µm, R² = 98.83%, R² (ajustado) = 98.58%.

| Fuente | GL | SC | MC | F | P |
| --- | --- | --- | --- | --- | --- |
| Regresión | 3 | 4.6195 | 1.5398 | 393.46 | < 0.001 |
| Error | 14 | 0.0548 | 0.00391 | | |
| Total | 17 | 4.6743 | | | |

El refrigerante tiene un valor p de 0.717: dentro de este rango no aporta nada que puedas detectar. Al quitarlo queda:

```formula
Ra = 0.4034 + 7.685·Avance − 0.001505·Velocidad
```

con S = 0.0607 µm, R² = 98.82% y R² (ajustado) = 98.66%. Los dos criterios prefieren el modelo más pequeño: el AICc baja de −93.23 a −96.41 y el BIC de −92.74 a −95.46. Para una pieza cortada a 0.20 mm/rev y 200 m/min, el modelo predice Ra = 1.639 µm, con un intervalo de predicción del 95% de 1.506 a 1.772 µm para una sola pieza.

```chart
{"type": "scatter", "title": "Residuos contra valores ajustados, modelo con avance y velocidad", "x": [0.946, 1.255, 1.564, 2.099, 2.408, 0.796, 1.255, 1.564, 2.099, 2.333, 0.946, 1.255, 1.564, 2.099, 2.408, 1.33, 1.639, 1.948], "y": [-0.016, 0.025, -0.004, -0.049, 0.012, -0.116, 0.015, 0.126, -0.009, -0.013, 0.044, 0.025, 0.016, -0.039, 0.032, 0.07, -0.109, -0.008], "xLabel": "Ra ajustada (µm)", "yLabel": "Residuo (µm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

El avance mueve la rugosidad: cada 0.01 mm por vuelta extra añade unos 0.077 micrómetros. Cortar más rápido alisa un poco la superficie: 100 m/min más rápido la baja unos 0.15. La concentración de refrigerante no hace una diferencia que se pueda detectar en este rango, así que la ecuación más simple, sin ella, predice igual de bien. Una predicción suele fallar por unos 0.06 micrómetros; con 0.20 mm por vuelta y 200 m/min, se espera una pieza individual entre 1.51 y 1.77. Los errores que sobran parecen ruido simple. Usa ese rango para una sola pieza, no el más angosto para el promedio, cuando compares contra una especificación.

### Los detalles

- **Los coeficientes son tasas.** El 7.685 del avance significa que cada 0.01 mm/rev adicional agrega unos 0.077 µm de Ra. El −0.001505 de la velocidad significa que 100 m/min más rápido baja la Ra unos 0.15 µm. Compara los predictores por su efecto en el rango que usas, no por el tamaño del coeficiente, que depende de las unidades.
- **El valor p prueba un término, dados los demás.** Un valor p grande significa que los datos no distinguen de cero el efecto de ese término una vez que los otros están en el modelo, no que esa entrada nunca importe.
- **S sirve más que R² en la práctica.** Un R² cercano a 99% suena impresionante; S = 0.06 µm te dice cuánto puede fallar una predicción.
- **Revisa los residuos.** La gráfica de residuos contra ajustados debe mostrar una banda sin forma alrededor de cero. Aquí dos de 18 residuos estandarizados pasan apenas de ±2 (corridas 6 y 8, con −2.28 y 2.23), más o menos lo que produce el azar. Una curva indicaría un término faltante (como Avance²); un embudo, que la dispersión cambia con el nivel. Mira también una [gráfica de probabilidad normal](learn:probability-plot) de los residuos y su orden en el tiempo.
- **Intervalo de predicción contra intervalo de confianza.** El intervalo de confianza de la Ra media con estos ajustes (1.609 a 1.670 µm) es mucho más angosto que el intervalo de predicción para una pieza. Usa el intervalo de predicción cuando compares contra una especificación.

## Errores comunes

- **Extrapolar.** La ecuación vale solo dentro de la región que probaste. A 0.40 mm/rev puede estar muy equivocada.
- **Leer causalidad en datos históricos.** Los datos históricos pueden ligar un predictor con la respuesta porque ambos siguen a una tercera variable. Un experimento diseñado resuelve la causa.
- **Ignorar predictores correlacionados.** Con FIV altos, los coeficientes pueden cambiar de signo de una muestra a otra. Quita uno de los predictores relacionados o usa [mínimos cuadrados parciales](learn:partial-least-squares).
- **Quitar términos solo por el valor p.** Conserva un término que la física o la jerarquía (un término cuadrático necesita su término lineal) dicen que pertenece.
- **Saltarte las gráficas de residuos.** Un R² alto no demuestra que la forma del modelo sea la correcta.

## Preguntas frecuentes

### ¿Qué valor de R² es bueno?

Depende del ruido del proceso y de la medición. Mejor compara S con la tolerancia o con la repetibilidad del sistema de medición: un modelo no puede predecir mejor de lo que mide el instrumento.

### ¿Qué diferencia hay entre R², R² ajustado y R² predicho?

El R² nunca baja al agregar un término. El R² ajustado baja cuando un término aporta menos que lo que cuesta en grados de libertad. El R² predicho reajusta el modelo dejando fuera cada fila y revisa qué tan bien la predice (98.22% aquí), así que es el que mejor delata el sobreajuste.

### ¿Uso regresión por pasos, AICc o BIC?

Los tres son ayudas, no respuestas. Por pasos con valor p es simple, pero puede pasar por alto buenas combinaciones. El AICc favorece la predicción; el BIC favorece un modelo más pequeño. Cuando no coinciden, prefiere el modelo que tenga sentido de ingeniería y valídalo con datos nuevos.

### ¿Cuántos datos necesito?

Una regla aproximada es al menos 10 a 15 filas por cada término que estimes, más si el ruido es grande. Reparte los valores de los predictores en todo el rango que te interesa.
