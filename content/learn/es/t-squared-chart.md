---
title: Gráfica T² de Hotelling: control multivariado, fase I y II
description: Cómo la gráfica T² de Hotelling vigila variables correlacionadas con un solo estadístico, en qué difieren los límites de fase I y II y un ejemplo de moldeo.
slug: grafica-t-cuadrada
category: control-charts
tools: stat.control-charts.multivariate.t-squared
related: generalized-variance-chart, mewma-chart, individuals-chart, correlation, control-charts-explained
updated: 2026-12-02
---

Una **gráfica T²** (T² de Hotelling) vigila dos o más características de calidad correlacionadas con un solo estadístico. Para cada pieza mide qué tan lejos queda el vector de mediciones de la media del proceso, tomando en cuenta la dispersión de cada variable y cómo se mueven juntas. Una pieza puede estar dentro de los límites de cada variable por separado y aun así ser inusual como combinación; la gráfica T² la detecta. Esta gráfica no es la [gráfica T de tiempo entre eventos raros](learn:t-chart-rare-events): ahí la "T" significa tiempo.

## En palabras sencillas

Algunas mediciones van naturalmente juntas: cuando una pieza moldeada sale larga, casi siempre sale ancha también. Vigilar cada una en su propia gráfica puede dejar pasar una pieza cuya combinación es rara, larga pero angosta, aunque cada medida sola se vea bien, como una persona de estatura y peso ordinarios que aun así es inusualmente delgada para su estatura. Esta gráfica convierte varias mediciones en una sola calificación de qué tan rara es la combinación, con una línea que marca qué tan alta suele ser esa calificación de forma ordinaria.

## Cuándo usarla

- Mides varias características en cada unidad y están correlacionadas: largo y ancho de una pieza moldeada, dos diámetros torneados en el mismo montaje, temperatura y presión de un reactor.
- Quieres una sola gráfica con una sola tasa de falsas alarmas en lugar de una gráfica por variable. Con p gráficas separadas, la probabilidad total de una falsa alarma crece con p.
- Las variables son aproximadamente normales y tienes una base estable para estimar el vector de medias y la matriz de covarianzas.

Para corrimientos pequeños y sostenidos, la [gráfica MEWMA](learn:mewma-chart) reacciona antes. Para vigilar la dispersión y la estructura de correlación en lugar de la media, acompaña la gráfica T² con la [gráfica de varianza generalizada](learn:generalized-variance-chart). Si las variables son casi independientes, [gráficas de individuos](learn:individuals-chart) separadas son más sencillas y fáciles de explicar.

## Cómo funciona

Para un vector de observaciones x, con el vector de medias x̄ y la matriz de covarianzas muestral S de la base:

```formula
T² = (x − x̄)′ S⁻¹ (x − x̄)
```

Con dos variables, la fórmula se puede escribir con los valores estandarizados z₁ = (x₁ − x̄₁)/s₁, z₂ = (x₂ − x̄₂)/s₂ y su correlación r:

```formula
T² = (z₁² − 2r·z₁·z₂ + z₂²) / (1 − r²)
```

Cuando r es muy positiva, una pieza con z₁ y z₂ del mismo signo es normal, mientras que una con signos opuestos obtiene una T² grande.

La gráfica se usa en dos fases, y los límites cambian según la relación entre x̄, S y el punto graficado.

- **La fase I** revisa la base misma. Cada punto es una de las m observaciones con las que se calcularon x̄ y S, así que el límite para observaciones individuales sale de una distribución Beta. Quita los puntos con causa asignable, vuelve a calcular y repite hasta que la base quede limpia.
- **La fase II** vigila observaciones nuevas contra x̄ y S congelados. El punto nuevo es independiente de las estimaciones, así que el límite sale de una distribución F y es más ancho cuando m es pequeña.

Para p variables, m observaciones de base y α = 0.00135 (la proporción que una gráfica de 3 sigmas deja arriba de su límite superior; T² solo tiene límite superior, y StatLab toma esta tasa por omisión, como la ayuda del software de calidad habitual):

```formula
Fase I:   LCS = ((m − 1)² / m) · B(1 − α; p/2, (m − p − 1)/2)
Fase II:  LCS = p(m + 1)(m − 1) / (m(m − p)) · F(1 − α; p, m − p)
LCI = 0
```

Conforme m crece, ambos límites se acercan al cuantil chi-cuadrada χ²(1 − α; p), que vale 13.22 para p = 2. Con bases pequeñas, esa aproximación queda demasiado angosta en la fase II y da falsas alarmas. Con subgrupos, T² se calcula con las medias de los subgrupos y los límites cambian; la idea es la misma.

Usa solo la prueba 1, un punto arriba del LCS. T² nunca es negativa y su distribución es muy asimétrica, así que las pruebas de zonas y rachas de las [pruebas de causas especiales](learn:special-cause-tests) no aplican. La línea central de la gráfica de abajo es la mediana de la distribución de T², solo como referencia visual.

## Ejemplo

Una celda de moldeo fabrica una carcasa de polipropileno con un largo nominal de 120.00 mm y un ancho de 60.00 mm. Las dos dimensiones dependen de la temperatura del molde y de la presión de compactación, así que se encogen y crecen juntas. En la fase I, el equipo midió 20 piezas de una semana estable:

| Variable | Media | Desviación estándar |
| --- | --- | --- |
| Largo (mm) | 120.0135 | 0.0485 |
| Ancho (mm) | 60.0079 | 0.0372 |

La correlación entre largo y ancho es r = 0.862. Con p = 2 y m = 20, el límite de fase I es 18.05 × B(0.99865; 1, 8.5) = 18.05 × 0.5404 = 9.75. Los 20 valores de T² de la fase I quedan abajo de él, el mayor es 5.86, así que se congelaron x̄ y S. El límite de fase II es (2 × 21 × 19)/(20 × 18) × F(0.99865; 2, 18) = 2.2167 × 9.7540 = 21.62.

Las diez piezas siguientes:

| Pieza | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Largo (mm) | 119.957 | 120.040 | 120.044 | 120.013 | 119.902 | 120.011 | 120.080 | 119.993 | 120.055 | 120.016 |
| Ancho (mm) | 59.992 | 60.010 | 60.013 | 60.004 | 59.938 | 60.014 | 59.961 | 60.011 | 60.054 | 60.012 |
| T² | 2.66 | 0.96 | 1.03 | 0.03 | 5.33 | 0.17 | 25.02 | 0.96 | 1.71 | 0.02 |

Para la pieza 27, z₁ = (120.080 − 120.0135)/0.0485 = 1.37 y z₂ = (59.961 − 60.0079)/0.0372 = −1.26. Entonces T² = (1.371² + 2 × 0.862 × 1.371 × 1.259 + 1.259²)/(1 − 0.862²) = 6.44/0.257 = 25.0.

```chart
{"type": "control", "title": "Gráfica T² del largo y ancho de la carcasa", "y": [0.29, 5.86, 2.19, 0.12, 1.83, 3.64, 0.97, 4.12, 2.53, 0.96, 0.98, 0.42, 3.97, 0.79, 4.04, 0.03, 1.48, 1.69, 1.59, 0.5, 2.66, 0.96, 1.03, 0.03, 5.33, 0.17, 25.02, 0.96, 1.71, 0.02], "center": [1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6], "ucl": [9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62], "lcl": 0, "xLabel": "Pieza", "yLabel": "T²"}
```

La pieza 27 queda muy arriba del límite de fase II. Sin embargo, en gráficas de individuos construidas con los rangos móviles de la fase I, su largo (límites de 119.853 a 120.174 mm) y su ancho (de 59.896 a 60.120 mm) están en control. Compárala con la pieza 25: está más lejos de la media en cada dimensión (z de −2.30 y −1.88), pero las dos están bajas a la vez, como predice la correlación, así que su T² es apenas 5.33. La pieza 27 salió larga y angosta al mismo tiempo. Un perno expulsor se había atorado en ese disparo y estiró la pieza al salir del molde; se liberó el perno y se pusieron en cuarentena las piezas de ese disparo.

## Cómo interpretar los resultados

### En palabras sencillas

La pieza 27 califica 25, muy por encima de la línea en 21.6, aunque su largo y su ancho quedan cada uno dentro de su propio rango ordinario. Salió larga y angosta a la vez, una combinación que este proceso no produce, porque el largo y el ancho normalmente crecen y se encogen juntos. La pieza 25 está más lejos del promedio en ambas medidas, pero las dos chicas juntas, como de costumbre, así que su calificación es solo 5.3. La gráfica dice que la pieza es rara, no qué medida lo causó; las direcciones opuestas de sus dos medidas apuntan a la causa, aquí un perno expulsor que se atoró y estiró la pieza.

### Los detalles

- **Un punto arriba del LCS** indica que la observación es inusual en conjunto. No dice qué variable lo causó; revisa los valores estandarizados, el patrón de signos y una gráfica de dispersión de las variables contra la base.
- **Desviaciones del mismo signo en variables con correlación positiva** suelen dar una T² moderada. Los signos opuestos rompen la correlación y dan una grande.
- **Un nivel creciente de T²** sin cruzar el límite puede indicar un corrimiento pequeño; una [gráfica MEWMA](learn:mewma-chart) lo confirma antes.
- **Las señales de fase I** se investigan y se quitan solo si tienen causa asignable; luego se recalculan los límites.
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas multivariadas › Gráfica T², con las columnas de largo y ancho, las medias y la covarianza de la fase I (0.0485², 0.862 × 0.0485 × 0.0372 y 0.0372²) como parámetros dados y 20 como las observaciones con que se estimaron, da el límite de fase II 21.62 y solo la pieza 27 por encima. Calculada con el resumen tal como se imprime, redondeado a cuatro cifras, la T² de la pieza 27 es 25.10 en vez de 25.02, la de la pieza 21 2.65 en vez de 2.66 y la de la pieza 22 0.97 en vez de 0.96; el redondeo del resumen las mueve en el segundo decimal, y cada veredicto es el mismo.

## Errores comunes

- **Usar los límites de fase II en la fase I, o el límite chi-cuadrada en ambas.** En la fase I el punto ayudó a estimar x̄ y S, así que aplica el límite Beta. Usar el límite chi-cuadrada con 20 o 30 puntos de base da demasiadas falsas alarmas en la fase II.
- **Estimar S con datos que tienen un corrimiento.** Un corrimiento infla S y oculta las señales posteriores. Algunos estiman S con diferencias sucesivas, que resisten un corrimiento en la base.
- **Graficar variables que no están correlacionadas.** T² sigue funcionando, pero las gráficas separadas son más fáciles de leer y de usar para actuar.
- **Quedarse en la señal.** La gráfica te dice que algo anda mal con la combinación; todavía tienes que encontrar qué variable se movió y por qué.

## Preguntas frecuentes

### ¿La gráfica T² es lo mismo que la gráfica T?

No. La gráfica T² es la gráfica multivariada de Hotelling para mediciones correlacionadas. La [gráfica T](learn:t-chart-rare-events) grafica el tiempo entre eventos raros, y su "T" significa tiempo.

### ¿Cuántas observaciones de base necesito?

Mientras más, mejor. El límite de fase II depende de m, y con p = 2 baja de 21.62 con m = 20 hacia 13.22 conforme m crece. Una guía común es al menos 20 a 25 observaciones, y más cuando p es mayor, porque m debe superar a p con buen margen para estimar bien S.

### ¿Cómo encuentro qué variable causó una señal?

Revisa la desviación estandarizada de cada variable y las correlaciones por pares. Otra opción es descomponer T² en la contribución de cada variable dadas las demás, o hacer una gráfica de dispersión de las dos variables con los puntos de la base.

### ¿T² detecta un cambio en la correlación?

En parte: los puntos que rompen la relación habitual obtienen valores grandes de T², como la pieza 27. Para un cambio sostenido en la dispersión o la correlación, usa la [gráfica de varianza generalizada](learn:generalized-variance-chart).
