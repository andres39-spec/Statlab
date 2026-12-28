---
title: Fórmulas estadísticas para CEP, capacidad y gráficas
description: Las fórmulas de los resultados de StatLab, desde la media y los cuartiles hasta las pruebas de medias, los límites de control, Cp y Cpk, las corridas y la gráfica de probabilidad.
slug: formulas
category: reference
tools:
related: control-chart-constants, glossary, descriptive-statistics, control-charts-explained, cp-cpk-pp-ppk, run-chart
updated: 2026-12-14
---

Esta página reúne las fórmulas que usa StatLab, una sección por grupo de herramientas, para que puedas comprobar un resultado a mano o ver exactamente qué significa un número. N es el número de valores, x̄ su media y s su desviación estándar muestral; x₍ᵢ₎ es el i-ésimo valor más pequeño; Φ es la distribución normal estándar acumulada y Φ⁻¹ su inversa. **Mostrar código**, debajo de cualquier resultado, da el mismo cálculo como Python ejecutable, con tus datos escritos.

## En palabras sencillas

Esta página es el recetario detrás de los números de StatLab. Para cada grupo de herramientas escribe cómo se calcula cada resultado, para que puedas rehacer un cálculo a mano o ver exactamente qué significa un número. No la necesitas para usar StatLab; es para cuando quieres comprobar un resultado o compararlo con otro programa. Mostrar código, debajo de cualquier resultado, da el mismo cálculo como un programa corto con tus propios datos.

## Estadísticas descriptivas

```formula
x̄ = Σx / N
s = √( Σ(x − x̄)² / (N − 1) )
EE de la media = s / √N
```

- **Cuartiles**: Q1, la mediana y Q3 están en la posición (N + 1)p de los datos ordenados, con p = 0.25, 0.5 y 0.75, interpolando entre los dos valores más cercanos. Con N = 10, Q1 está en la posición 2.75: a tres cuartos del camino entre el 2.º valor y el 3.º.
- **Asimetría y curtosis**, ajustadas por el tamaño de muestra, con zᵢ = (xᵢ − x̄)/s:

```formula
G₁ = N / ((N − 1)(N − 2)) × Σzᵢ³
G₂ = N(N + 1) / ((N − 1)(N − 2)(N − 3)) × Σzᵢ⁴ − 3(N − 1)² / ((N − 2)(N − 3))
```

- **Intervalos de confianza**: para la media, x̄ ± t × s/√N, con t de la distribución t de Student con N − 1 grados de libertad. Para la desviación estándar, s√((N − 1)/χ²) con los cuantiles de ji cuadrada de cada extremo. Para la mediana, a partir de los valores ordenados, interpolando entre los dos más cercanos (Hettmansperger y Sheather).

El artículo de [estadísticas descriptivas](learn:descriptive-statistics) desarrolla un ejemplo.

## Pruebas de normalidad

Los datos se estandarizan con su propia media y desviación estándar, zᵢ = (x₍ᵢ₎ − x̄)/s.

- **Anderson-Darling** da más peso a las colas. El valor p sale del A*² ajustado, con la fórmula de D'Agostino y Stephens:

```formula
A² = −N − (1/N) Σ (2i − 1) [ ln Φ(zᵢ) + ln(1 − Φ(z₍N+1−i₎)) ]
A*² = A² × (1 + 0.75/N + 2.25/N²)
```

- **Ryan-Joiner** es la correlación entre los datos ordenados y sus puntajes normales bᵢ = Φ⁻¹((i − 0.375)/(N + 0.25)); los valores cercanos a 1 se ajustan a una distribución normal.
- **Kolmogorov-Smirnov** es la mayor diferencia entre la proporción acumulada de los datos y Φ(z), en la versión de Lilliefors, porque la media y la desviación estándar salen de los datos.

La gráfica de probabilidad normal coloca el i-ésimo valor más pequeño en (i − 0.3)/(N + 0.4), la aproximación de Benard al rango mediano. Consulta la [prueba de normalidad](learn:normality-test).

## Pruebas de medias

Cada prueba divide la distancia de una estimación al valor hipotético μ₀ entre su error estándar, y lee el valor p en la distribución normal (Z) o en la t de Student (T). Una prueba bilateral duplica la cola más allá de |Z| o |T|; una unilateral toma la cola en la dirección de la alternativa.

```formula
Z de 1 muestra:  Z = (x̄ − μ₀) / (σ / √N)
t de 1 muestra:  T = (x̄ − μ₀) / (s / √N),  GL = N − 1
t pareada:       la misma que la t de 1 muestra, sobre las diferencias dᵢ = xᵢ − yᵢ
```

- **t de 2 muestras**, de la diferencia x̄₁ − x̄₂ contra δ₀. La prueba de Welch, la opción por omisión, no supone varianzas iguales, y sus grados de libertad no se redondean; la prueba combinada sí las supone:

```formula
Welch:      EE = √(s₁²/N₁ + s₂²/N₂),  GL = (s₁²/N₁ + s₂²/N₂)² / ( (s₁²/N₁)²/(N₁ − 1) + (s₂²/N₂)²/(N₂ − 1) )
Combinada:  sₚ = √( ((N₁ − 1)s₁² + (N₂ − 1)s₂²) / (N₁ + N₂ − 2) ),  EE = sₚ √(1/N₁ + 1/N₂),  GL = N₁ + N₂ − 2
T = (x̄₁ − x̄₂ − δ₀) / EE
```

- **Intervalo de confianza**: la estimación ± t₁₋α/₂ × EE (z en la prueba Z), con α = 1 − el nivel de confianza. Una prueba unilateral da una sola cota: estimación + t₁₋α × EE para "less", estimación − t₁₋α × EE para "greater".

Consulta la [prueba t de 1 muestra](learn:one-sample-t-test), la [prueba Z de 1 muestra](learn:one-sample-z-test), la [prueba t de 2 muestras](learn:two-sample-t-test) y la [prueba t pareada](learn:paired-t-test).

## Pruebas de proporciones, tasas y varianzas

Con x eventos en n ensayos la estimación es p̂ = x/n; con un total de s ocurrencias en N unidades de longitud t es la tasa λ̂ = s/(N·t); y la desviación estándar s viene de N valores. Cada prueba da un valor p y un intervalo o una cota de confianza; una alternativa unilateral toma una cota con nivel 1 − α, una bilateral ambos extremos con α/2.

- **1 proporción, exacta** (la opción por omisión). Una prueba unilateral suma la cola binomial, P(X ≤ x) para "less" y P(X ≥ x) para "greater", y su cota es la de Clopper y Pearson, de los cuantiles de la distribución beta. Una prueba bilateral usa la aceptabilidad de Blaker, ajustada por Klaschka y Reiczigel (2021) para que nunca baje hacia la estimación: la cola observada más los resultados de la otra cola que no son más probables que x. Su intervalo reúne cada p cuya aceptabilidad supera α, y queda dentro del de Clopper y Pearson.

```formula
Clopper-Pearson:  inferior = B(α; x, n − x + 1),  superior = B(1 − α; x + 1, n − x)   (B el cuantil beta)
```

- **1 proporción, métodos normales**: la prueba de puntuación Z = (p̂ − p₀)/√(p₀(1 − p₀)/n), con el intervalo de Wilson (los p cuya prueba de puntuación no se rechaza), el de Agresti y Coull (p̃ = (x + z²/2)/(n + z²) ± z √(p̃(1 − p̃)/(n + z²))) o el de Wald (p̂ ± z √(p̂(1 − p̂)/n)).
- **2 proporciones**, de la diferencia p̂₁ − p̂₂ contra δ₀. El intervalo y, por omisión, la prueba usan estimaciones separadas; una estimación combinada, solo para δ₀ = 0, pone p̂ = (x₁ + x₂)/(n₁ + n₂) en ambos términos. La prueba exacta de Fisher de δ₀ = 0 lee x₁ en la distribución hipergeométrica dado x₁ + x₂; su valor p bilateral suma, al otro lado de la moda, los resultados que no son más probables que x₁.

```formula
Separadas:  EE = √( p̂₁(1 − p̂₁)/n₁ + p̂₂(1 − p̂₂)/n₂ ),  Z = (p̂₁ − p̂₂ − δ₀) / EE
Combinada:  Z = (p̂₁ − p̂₂) / √( p̂(1 − p̂)(1/n₁ + 1/n₂) )
```

- **Tasa de Poisson de 1 muestra, exacta** (la opción por omisión). El total s es de Poisson con media μ₀ = N·t·λ₀. Una prueba unilateral suma su cola; una bilateral suma ambas colas más allá de los conteos tan poco probables, por la razón de verosimilitud, como s. El intervalo de Garwood viene de la distribución chi-cuadrada. El método normal usa Z = (λ̂ − λ₀)/√(λ₀/(N·t)) y λ̂ ± z √(λ̂/(N·t)).

```formula
Garwood:  inferior = χ²(α; 2s) / (2N·t),  superior = χ²(1 − α; 2s + 2) / (2N·t)
```

- **Tasa de Poisson de 2 muestras**, de λ̂₁ − λ̂₂, con EE = √(λ̂₁/(N₁t) + λ̂₂/(N₂t)), o la tasa combinada en ambos términos para δ₀ = 0. La prueba exacta de tasas iguales lee s₁ en la distribución binomial con s₁ + s₂ ensayos y p = N₁/(N₁ + N₂).
- **1 varianza**, de σ contra σ₀. El método chi-cuadrada supone datos normales; el de Bonett (2006) no, y ensancha su intervalo con la curtosis de la muestra. Su valor p es el nivel con el que el intervalo alcanza σ₀. El método de Bonett necesita los datos, pues su curtosis usa la media recortada en N/(2√(N − 4)) valores en cada extremo, m.

```formula
Chi-cuadrada:  X² = (N − 1)s² / σ₀²,  intervalo de √( (N − 1)s² / χ²(1 − α; N − 1) ) a √( (N − 1)s² / χ²(α; N − 1) )
Bonett:        γ̂ = N Σ(xᵢ − m)⁴ / ((N − 1)s²)²,  EE = √( (γ̂ − (N − 3)/N) / (N − 1) ),  c = N/(N − z)
               σ² de c·s²·exp(−c·z·EE) a c·s²·exp(c·z·EE)
```

- **2 varianzas**, de la razón σ₁/σ₂ contra ρ₀. El método de Bonett (la opción por omisión) combina la curtosis de ambas muestras; la prueba de Levene compara las desviaciones absolutas medias respecto de la mediana de cada muestra, las de la segunda multiplicadas por ρ₀, con una t combinada de 2 muestras (su cuadrado, F con 1 y N₁ + N₂ − 2 grados de libertad, si es bilateral); la prueba F supone datos normales.

```formula
Prueba F:  F = (s₁² / s₂²) / ρ₀²  con N₁ − 1 y N₂ − 1 grados de libertad
```

Consulta la [prueba de 1 proporción](learn:one-proportion-test), la [prueba de 2 proporciones](learn:two-proportions-test), la [prueba de tasa de Poisson de 1 muestra](learn:one-sample-poisson-rate-test), la [prueba de tasa de Poisson de 2 muestras](learn:two-sample-poisson-rate-test), la [prueba de 1 varianza](learn:one-variance-test) y la [prueba de 2 varianzas](learn:two-variances-test).

## Correlación, covarianza, valores atípicos y ajuste de Poisson

Cada par de columnas usa las filas donde ambas tienen un valor.

- **Correlación**: la r de Pearson de los pares, o la ρ de Spearman, la r de Pearson de sus rangos (los empates toman su rango promedio). El valor p prueba ρ = 0 con la t de Student con n − 2 grados de libertad; el intervalo viene de la z de Fisher, con el error estándar de Bonett y Wright para la ρ de Spearman. Cerca de r = ±1, 1 − r² se calcula con los residuos de la recta, así que conserva sus dígitos.

```formula
r = Σ(x − x̄)(y − ȳ) / √( Σ(x − x̄)² Σ(y − ȳ)² ),  t = r √( (n − 2) / (1 − r²) )
z = artanh r,  intervalo tanh( z ± z(1 − α/2) · EE ),  EE = 1/√(n − 3)  (Spearman: √( (1 + r²/2) / (n − 3) ))
```

- **Covarianza**: s_xy = Σ(x − x̄)(y − ȳ)/(n − 1), con la varianza de cada columna en la diagonal.
- **Prueba de valores atípicos** (de Grubbs): G es la mayor distancia del valor menor o del mayor a la media, en desviaciones estándar; su valor p es exacto para datos normales, de la distribución t, y se duplica cuando se prueba cualquiera de los dos extremos.

```formula
G = máx |xᵢ − x̄| / s,   w = N G² / (N − 1)²,   p = mín( k · N · I(1 − w; (N − 2)/2, 1/2) / 2, 1 )   (k = 2 para cualquier extremo)
```

- **Prueba de valores atípicos** (de Dixon): el hueco entre el valor probado y su vecino más cercano (r₁ⱼ) o el siguiente (r₂ⱼ), entre el rango con j valores fuera en el otro extremo; su valor p es la probabilidad exacta de una razón mayor con N valores normales, una integral doble sobre los estadísticos de orden, que se duplica cuando se prueba cualquiera de los extremos (el de la razón mayor), una cota un poco por encima de la probabilidad exacta.

```formula
r_ij = (x₍N₎ − x₍N−i₎) / (x₍N₎ − x₍j+1₎)   (el mayor; el menor es su reflejo),   p = mín( k · P(R_ij > r), 1 )
P(R_ij > r) = N! / (j! m! i!) ∫∫ Φ(u)ʲ φ(u) [Φ(v) − Φ(u)]ᵐ φ(v) Sᵢ dv du,   m = N − i − j − 2
S₁ = Q(w),   S₂ = Q(w)(2Q(v) − Q(w)),   w = u + (v − u)/(1 − r),   Q = 1 − Φ
```

- **Prueba de bondad de ajuste para Poisson**: λ es la media de los conteos, o una media histórica. La primera categoría contiene todos los conteos hasta el primer valor que espera al menos 2; la última, todos desde el mayor valor que espera más de 2; los enteros de en medio se agrupan hasta que cada grupo espera al menos 2. El estadístico chi-cuadrada tiene k − 2 grados de libertad con λ de los datos, k − 1 con una media histórica, y el resultado avisa cuando más de 20% de las categorías esperan menos de 5.

```formula
Eⱼ = N · P(categoría j),   χ² = Σ (Oⱼ − Eⱼ)² / Eⱼ
```

- **Correlograma**: todos los pares de k columnas, m = k(k − 1)/2 pruebas. El |r| crítico es el menor que n filas distinguen de 0 para un solo par; sin ninguna correlación, m·α pares pasan por azar. Los valores p de Holm, tomados con los valores p ordenados, mantienen en α la probabilidad de siquiera un hallazgo falso entre los m, sea cual sea la dependencia entre los pares. El orden agrupado es el del dendrograma, por enlace promedio sobre 1 − r.

```formula
r* = t / √(t² + n − 2),   t = t(1 − α/2; n − 2),   esperados por azar: m · α
p̃₍ᵢ₎ = máx sobre j ≤ i de mín( (m − j + 1) · p₍ⱼ₎, 1 )
```

Consulta la [correlación](learn:correlation), el [correlograma](learn:correlogram), la [covarianza](learn:covariance), la [prueba de valores atípicos](learn:outlier-test) y la [prueba de bondad de ajuste para Poisson](learn:poisson-goodness-of-fit-test).

## ANOVA de un factor

k niveles con nᵢ valores cada uno, N en total; ȳᵢ y sᵢ son la media y la desviación estándar de cada nivel, ȳ la media de todos.

```formula
SC_factor = Σ nᵢ(ȳᵢ − ȳ)²,   SC_error = Σ (y − ȳᵢ)²,   SC_total = Σ (y − ȳ)²
F = (SC_factor/(k − 1)) / (SC_error/(N − k)),   S = √( SC_error/(N − k) )
R² = SC_factor/SC_total,   R²(ajust.) = 1 − S² (N − 1)/SC_total,   R²(pred.) = 1 − Σ (nᵢ/(nᵢ − 1))² (nᵢ − 1)sᵢ² / SC_total
```

- **Intervalo de cada nivel**: ȳᵢ ± t·S/√nᵢ con N − k grados de libertad; sin varianzas iguales, ȳᵢ ± t·sᵢ/√nᵢ con nᵢ − 1.
- **Prueba de Welch**, cuando no se suponen varianzas iguales, con wᵢ = nᵢ/sᵢ², W = Σwᵢ y ȳw = Σwᵢȳᵢ/W:

```formula
Λ = Σ (1 − wᵢ/W)² / (nᵢ − 1)
F = Σ wᵢ(ȳᵢ − ȳw)² / (k − 1) / (1 + 2(k − 2)Λ/(k² − 1)),   con k − 1 y (k² − 1)/(3Λ) grados de libertad
```

- **Método de Tukey**: compara cada par con EE = S√(1/nᵢ + 1/nⱼ) y T = (ȳⱼ − ȳᵢ)/EE. Su valor p es P(Q > |T|√2) para el rango studentizado Q de k medias con N − k grados de libertad, y su intervalo simultáneo (ȳⱼ − ȳᵢ) ± q·EE/√2, con q el punto α superior del rango.
- **Método de Fisher**: da a cada par una prueba t y un intervalo comunes con N − k grados de libertad, e indica la confianza de todos sus intervalos juntos, P(Q ≤ √2·t).
- **Método de Games-Howell**, sin varianzas iguales: toma EE = √(sᵢ²/nᵢ + sⱼ²/nⱼ) y los grados de libertad de Welch de cada par, y con ellos lee el valor p y el intervalo de Tukey.
- **Método de Dunnett**: compara cada nivel solo con el control, el nivel 0, con los mismos EE y T. Los k − 1 valores de T comparten la media del control, así que sus correlaciones son λᵢλⱼ con λᵢ = √(nᵢ/(nᵢ + n₀)); el valor p es la probabilidad de que el |T| más grande de ellos (T misma cuando solo cuenta una media mayor o una menor) pase de este, y el intervalo es (ȳᵢ − ȳ₀) ± d·EE, con d el punto α superior de esa distribución.
- **Comparaciones de Hsu con el mejor**: toman Tᵢ = mínⱼ (ȳᵢ − ȳⱼ)/EEᵢⱼ y dᵢ, el valor crítico unilateral de Dunnett con el nivel i como control. El intervalo de una media menos la mejor (la más grande) de las demás se detiene en 0: su extremo superior es máx(0, mínⱼ(ȳᵢ − ȳⱼ + dᵢEEᵢⱼ)), y el inferior mín(0, mínⱼ(ȳᵢ − ȳⱼ − dⱼEEᵢⱼ)) sobre los niveles j cuyo extremo superior pasa de 0, o 0 cuando el nivel i es el único de ellos. El valor p de un nivel es la probabilidad unilateral de Dunnett de −Tᵢ o más con ese nivel como control, y el de la mejor media, el más grande de los de las demás. Cuando la mejor media es la más pequeña, los signos se invierten.
- **Agrupación**: los niveles de la media mayor a la menor; dos niveles comparten una letra exactamente cuando su diferencia no es significativa a α.

```formula
P(Q ≤ q) = ∫₀^∞ f_ν(s) · k ∫ φ(z) [Φ(z + qs) − Φ(z)]^(k−1) dz ds,   f_ν la densidad de √(χ²_ν/ν)
```

```formula
Dunnett:  P(máx Tᵢ ≤ d) = ∫₀^∞ f_ν(s) ∫ φ(z) Πᵢ Φ((ds − λᵢz)/√(1 − λᵢ²)) dz ds
          P(máx |Tᵢ| ≤ d), con Φ((ds − λᵢz)/√(1 − λᵢ²)) − Φ((−ds − λᵢz)/√(1 − λᵢ²)) para cada nivel
```

StatLab integra ambas numéricamente, las colas superiores por separado para que los valores p pequeños conserven sus dígitos. La de Dunnett es exacta con grupos de cualquier tamaño. Consulta el [ANOVA de un factor](learn:one-way-anova).

## Análisis de medias

Cada punto se compara con una línea central, y un punto más allá de sus límites de decisión difiere de ella a α para la gráfica completa. h es el valor crítico.

```formula
Normal, un factor:      ȳ ± h · S · √((N − nᵢ)/(N·nᵢ)),   S combinada con N − k grados de libertad
Normal, dos factores:   ȳ ± h · √(MSE (a − 1)/(a·b·n)) para el primer factor, igual para el segundo,
                        0 ± h · √(MSE (a − 1)(b − 1)/(a·b·n)) para los efectos ȳᵢⱼ − ȳᵢ. − ȳ.ⱼ + ȳ
Binomial:               p̄ ± h · √(p̄(1 − p̄)/n) · √((k − 1)/k),   entre 0 y 1
Poisson:                c̄ ± h · √c̄ · √((k − 1)/k),   no menor que 0
```

- **El h exacto** es el punto α superior del mayor |ȳᵢ − ȳ| sobre su error estándar, para k niveles del mismo tamaño con ν grados de libertad (ν = ∞ para datos binomiales y de Poisson, cuya dispersión se conoce por p̄ o c̄). Con Δᵢ = Zᵢ − Z̄ para k normales estándar independientes, P(maxᵢ |Δᵢ| > e) es la suma de Bonferroni menos una corrección que StatLab integra numéricamente:

```formula
P(maxᵢ |Δᵢ| > e) = 2k · Φ̄(e/w) − √(2k/π) ∫ [(G + O)ᵏ − Gᵏ − k Gᵏ⁻¹ O] dτ,   w = √((k − 1)/k)
G(τ) = e^(−τ²/2),   G(τ) + O(τ) = ∫₋ₑ^ₑ φ(u) cos(τu) du
P(M > h) = ∫₀^∞ f_ν(s) · P(maxᵢ |Δᵢ| > h·w·s) ds,   f_ν la densidad de √(χ²_ν/ν)
```

  La integral, la forma de Fourier del plano Σ Δᵢ = 0, va de 0 a 10 por cuadratura adaptativa y más allá por la serie asintótica de la razón de Mills, para que las colas pequeñas conserven sus dígitos; h se encuentra por el método de Brent. Con dos niveles h es la t de Student t(α/2).
- **La cota de Šidák**, t((1 − (1 − α)^(1/m))/2), un poco más amplia que el valor exacto, lo reemplaza con tamaños desiguales (m = k) y en la gráfica de interacción (m = b, a o ab, tantos efectos como pueden diferir; con dos niveles cada uno, m = 1, que es exacto).
- **La aproximación normal** de los datos binomiales y de Poisson necesita n·p̄ y n(1 − p̄) mayores que 5, o c̄ de al menos 5; el resultado avisa si no.

Consulta el [análisis de medias](learn:analysis-of-means).

## Prueba de varianzas iguales

La desviación estándar Sᵢ de cada nivel viene con un intervalo, y las pruebas preguntan si todas las σᵢ son iguales. Cada intervalo es al 1 − α/k, así que los k se cumplen juntos con una confianza de al menos 1 − α (Bonferroni).

```formula
Intervalo de Bonferroni, cualquier forma:   √(c·Sᵢ² · e^(∓ z·c·se)),   z = z(α/(2k)),   c = nᵢ/(nᵢ − z),
                                            se = √((γ̂ᵢ − (nᵢ − 3)/nᵢ)/(nᵢ − 1)),   γ̂ᵢ = nᵢ·Σ(y − m)⁴/((nᵢ − 1)Sᵢ²)²
Intervalo de Bonferroni, normal:            Sᵢ·√((nᵢ − 1)/χ²(α/(2k))) a Sᵢ·√((nᵢ − 1)/χ²(1 − α/(2k)))
Comparaciones múltiples:                    √(cᵢ·Sᵢ²) · e^(± z·Vᵢ/2),   z = q(α; k, ∞)/√2 (z(α/2) con dos niveles)
Levene (Brown-Forsythe):                    la F del ANOVA de un factor sobre |y − mediana de su nivel|
Bartlett:                                   [(N − k) ln S²ₚ − Σ(nᵢ − 1) ln Sᵢ²] / [1 + (Σ 1/(nᵢ − 1) − 1/(N − k))/(3(k − 1))],   χ² con k − 1
```

- **La prueba de comparaciones múltiples** (Banga y Fox, 2013) compara cada par de niveles con la prueba de Bonett de dos desviaciones estándar, con la curtosis combinada del par (γ̂ᵢⱼ de los cuartos momentos de ambas muestras alrededor de sus medias recortadas, m la media recortada en 1/(2√(nᵢ − 4))), y Vᵢ reparte entre los niveles los errores estándar bᵢⱼ de los pares, de modo que los intervalos de dos niveles no se tocan exactamente cuando la prueba de su par es significativa a α para todos los pares juntos, por el rango studentizado q de Tukey. Su valor p es el del par más pequeño, de la cola superior del rango; con dos niveles es la prueba de Bonett.
- **La prueba de Levene** mantiene su nivel con cualquier forma; **la de Bartlett** es exacta solo con datos normales, y con dos niveles la prueba F de S₁²/S₂² toma su lugar.

Consulta la [prueba de varianzas iguales](learn:test-for-equal-variances).

## Gráficas de efectos principales y de interacción

Las gráficas dibujan medias; no tienen prueba. Una fila cuenta cuando su respuesta y cada factor tienen un valor.

```formula
Media de nivel:          ȳᵢ = Σ y / nᵢ sobre las filas en el nivel i del factor
Rango:                   ȳᵢ más grande − ȳᵢ más pequeña
Media de combinación:    ȳᵢⱼ sobre las filas en el nivel i del primer factor y el nivel j del segundo
Efecto de interacción:   [(ȳ₂₂ − ȳ₁₂) − (ȳ₂₁ − ȳ₁₁)] / 2   (dos niveles cada uno)
```

- **Cada media se toma en dos pasadas**, la segunda suma la media de las desviaciones respecto a la primera, así que valores cerca de 10¹⁵ que difieren en sus últimos dígitos los conservan.
- **El efecto de interacción** es la mitad del cambio del efecto de un factor entre los dos niveles del otro; las líneas paralelas dan 0. StatLab lo da cuando los dos factores tienen dos niveles, cada combinación tiene el mismo número de filas y eso se cumple en todos los factores (un experimento balanceado), como en un factorial de dos niveles.
- **La línea punteada** es la media general de las filas usadas.

Consulta la [gráfica de efectos principales](learn:main-effects-plot) y la [gráfica de interacción](learn:interaction-plot).

## Tablas

Un recuento cuenta cada categoría; una tabulación cruzada cuenta las filas por dos variables, cada fila pesada por su frecuencia cuando se da una. N es el conteo total, Rᵢ y Cⱼ los totales de una fila y de una columna, y Oᵢⱼ el conteo de una celda.

```formula
Porcentaje:              100 · conteo / N,   porcentaje acumulado: 100 · (conteo acumulado) / N
Conteo esperado:         Eᵢⱼ = Rᵢ · Cⱼ / N
Contribución:            (Oᵢⱼ − Eᵢⱼ)² / Eᵢⱼ
Residuo estandarizado:   (Oᵢⱼ − Eᵢⱼ) / √Eᵢⱼ
Residuo ajustado:        (Oᵢⱼ − Eᵢⱼ) / √(Eᵢⱼ (1 − Rᵢ/N)(1 − Cⱼ/N))
Chi-cuadrada de Pearson: χ² = Σ (Oᵢⱼ − Eᵢⱼ)² / Eᵢⱼ,   GL = (r − 1)(c − 1)
Razón de verosimilitud:  G² = 2 Σ Oᵢⱼ ln(Oᵢⱼ / Eᵢⱼ),   las celdas con Oᵢⱼ = 0 no suman nada
Bondad de ajuste:        Eᵢ = N · wᵢ / Σw,   χ² = Σ (Oᵢ − Eᵢ)² / Eᵢ,   GL = k − 1
```

- **Los valores p** son la cola superior de la distribución chi-cuadrada en χ² o G².
- **El Oᵢⱼ·N − Rᵢ·Cⱼ de cada celda es exacto**, en números enteros, así que un conteo cercano a su esperado conserva sus dígitos; G² se suma como 2 Σ [O ln(O/E) − (O − E)], cuyos términos nunca son negativos.
- **La prueba exacta de Fisher** (tablas de 2 × 2) suma las probabilidades hipergeométricas de las tablas con los mismos márgenes que no son más probables que la observada, empates incluidos, sumadas hacia afuera desde la tabla más probable.
- **Las proporciones de prueba wᵢ** son 1 para proporciones iguales, las proporciones dadas (que deben sumar 1) o los conteos históricos, cada una dividida entre su total.
- **La lectura avisa** cuando la aproximación de chi-cuadrada puede ser burda: en una tabulación cruzada cuando algún conteo esperado es menor que 5, y de nuevo cuando uno es menor que 1; en la prueba de bondad de ajuste cuando más del 20% de ellos son menores que 5.

- **Estadísticas tabuladas** da a cada combinación de uno a tres factores los estadísticos de sus propios valores, como Estadísticas descriptivas (n − 1 en la desviación estándar, cuartiles en el rango (n + 1)p). Un margen toma todas sus filas juntas, así que su media pesa cada celda por su cantidad, Σnᵢx̄ᵢ/Σnᵢ, y no es la media de las medias de las celdas. Los porcentajes son de los valores presentes: la N de una celda entre la de su fila, su columna o su tabla.

Consulta [recuento](learn:tally), [estadísticas tabuladas](learn:tabulated-statistics), [tabulación cruzada y chi-cuadrada](learn:cross-tabulation-chi-square) y [prueba de bondad de ajuste de chi-cuadrada](learn:chi-square-goodness-of-fit-test).

## Pruebas no paramétricas

Estas pruebas ordenan los datos en rangos en vez de suponer una distribución normal. h es la mediana hipotética, n los valores distintos de h, N todos los valores, y los empates toman su rango promedio. Cada prueba da la aproximación normal o de chi-cuadrada que imprimen los paquetes comerciales y, donde los tamaños lo permiten, también el valor p exacto, que toma su lectura.

```formula
Prueba de signos:    S = valores sobre h,   p de la binomial(n, ½), exacta para cualquier n
Wilcoxon:            W = Σ rangos de |x − h| sobre los valores mayores que h,   E(W) = n(n + 1)/4,   Var = n(n + 1)(2n + 1)/24
Estimación:          mediana de los promedios de Walsh (xᵢ + xⱼ)/2, i ≤ j
Mann-Whitney:        W = la suma de rangos de la primera muestra,   E(W) = n₁(N + 1)/2,   Var = n₁n₂(N + 1)/12
Con empates:         Var = n₁n₂/12 · [(N + 1) − Σ(t³ − t)/(N(N − 1))]
Estimación:          mediana de las diferencias xᵢ − yⱼ
Valor p normal:      z = (W − E(W) ± 0.5)/√Var,   el 0.5 hacia E(W)
Kruskal-Wallis:      H = 12/(N(N + 1)) · Σ nⱼ(R̄ⱼ − (N + 1)/2)²,   GL = k − 1
Mediana de Mood:     χ² de la tabla de 2 × k de conteos menores o iguales y mayores que la mediana general
Friedman:            S = 12/(bk(k + 1)) · Σ (Rⱼ − b(k + 1)/2)²,   GL = k − 1
Ajuste por empates:  H / (1 − Σ(t³ − t)/(N³ − N)),   S / (1 − Σ(t³ − t)/(b(k³ − k)))
Prueba de corridas:  E(R) = 2AB/N + 1,   Var = 2AB(2AB − N)/(N²(N − 1)),   z = (R − E(R))/√Var
```

- **Los intervalos de la prueba de signos** son los estadísticos de orden cuya confianza binomial queda justo por debajo y justo por encima del nivel, y la interpolación no lineal de Hettmansperger y Sheather (1986) entre ellos.
- **Los valores p exactos de Wilcoxon y Mann-Whitney** cuentan la distribución del estadístico dados los empates (hasta 400 valores distintos de h, y 100 valores en ambas muestras), y sus intervalos son los estadísticos de orden de los promedios de Walsh o de las diferencias cuya confianza lograda es la menor que alcanza el nivel; esa confianza se imprime junto a ellos.
- **Los rangos comparan los valores exactamente como están escritos**: x − h y x − δ se calculan en decimal a partir de los dígitos de cada valor, así que 0.8 − 0.1 empata con 0.7 como en papel, y valores a una unidad en el último lugar nunca empatan.
- **La prueba de la mediana de Mood** cuenta los valores menores o iguales que la mediana general contra los mayores, y da la mediana de cada nivel con su intervalo de la prueba de signos al 95%.
- **La prueba de Friedman** ordena en rangos dentro de cada bloque (un valor por tratamiento y bloque); la mediana de cada tratamiento es la estimación de Doksum, su efecto la media de sus diferencias de medianas con los otros tratamientos, sumado a la mediana de las medianas de los bloques.
- **La prueba de corridas** cuenta corridas por encima y por debajo o en K, la media salvo que se dé un valor (A valores por encima, B por debajo o iguales); su valor p exacto suma las probabilidades de los números de corridas al menos tan lejos de E(R).

Consulta [prueba de signos](learn:sign-test), [prueba de rangos con signo de Wilcoxon](learn:wilcoxon-signed-rank-test), [prueba de Mann-Whitney](learn:mann-whitney-test), [prueba de Kruskal-Wallis](learn:kruskal-wallis), [prueba de la mediana de Mood](learn:moods-median-test), [prueba de Friedman](learn:friedman-test) y [prueba de corridas](learn:runs-test).

## Pruebas de equivalencia

Una prueba de equivalencia invierte la pregunta usual: la hipótesis nula es que la diferencia D alcanza un límite fijado de antemano, δ₁ abajo o δ₂ arriba, y rechazarla muestra que la diferencia queda entre ellos. Cada límite tiene su propia prueba t unilateral (TOST, las dos pruebas unilaterales de Schuirmann), cada una a α.

```formula
Prueba inferior:  t₁ = (D − δ₁)/EE,   p₁ = P(T > t₁),   H₀: D ≤ δ₁
Prueba superior:  t₂ = (D − δ₂)/EE,   p₂ = P(T < t₂),   H₀: D ≥ δ₂
Equivalencia:     p = máx(p₁, p₂);   D > δ₁ toma p₁, D < δ₂ toma p₂
1 muestra:        D = x̄ − objetivo,   EE = s/√n,   GL = n − 1
Pareada:          D = media de las diferencias,   EE = s_d/√n,   GL = n − 1
2 muestras:       D = x̄_P − x̄_R,   EE = √(s_P²/n_P + s_R²/n_R) con los GL de Welch, o s_p·√(1/n_P + 1/n_R), GL = n_P + n_R − 2
Cociente (Fieller):en cada límite ρ, t = (x̄_P − ρ·x̄_R)/EE(ρ),   EE(ρ)² = s_P²/n_P + ρ²s_R²/n_R
Cociente por logs:la prueba de la diferencia sobre ln y, su estimación y límites devueltos con exp
Cruzado 2×2:      la media diferencia de cada sujeto (periodo 1 − periodo 2)/2, d̄₁ y d̄₂ por secuencia
                  D = d̄_PR − d̄_RP,   EE = s_pd·√(1/n₁ + 1/n₂),   GL = n₁ + n₂ − 2
Intervalo:        [mín(C, D_I), máx(C, D_S)] al 100(1 − α)%,   D_I, D_S los límites al 100(1 − 2α)%
```

- **El intervalo de equivalencia** es el de Berger y Hsu: C es 0 (1 para un cociente), o el límite más cercano cuando los límites no contienen el 0; la diferencia es equivalente exactamente cuando este intervalo queda dentro de los límites. "Entre los límites" también imprime el intervalo al 100(1 − 2α)% [D_I, D_S].
- **Los límites como múltiplos del objetivo** (1 muestra) son δ·objetivo.
- **Los límites de Fieller** son los cocientes ρ en los que una prueba unilateral apenas rechaza; con los grados de libertad de Welch cada ρ tiene los suyos.
- **El efecto del periodo del diseño cruzado** es el periodo 2 menos el periodo 1, −(d̄_RP + d̄_PR), y su prueba de arrastre compara los totales de los sujetos entre las secuencias, con el EE de la desviación estándar combinada de los totales; ambas son pruebas t bilaterales con n₁ + n₂ − 2 grados de libertad. Un sujeto al que le falta un periodo queda fuera.

Consulta [prueba de equivalencia de 1 muestra](learn:equivalence-test-one-sample), [prueba de equivalencia de 2 muestras](learn:equivalence-test-two-sample), [prueba de equivalencia pareada](learn:equivalence-test-paired) y [prueba de equivalencia de diseño cruzado 2×2](learn:equivalence-test-crossover).

## Potencia y tamaño de muestra

La potencia de una prueba es la probabilidad de que rechace la hipótesis nula cuando el efecto verdadero es e: 1 − β con tamaño n y nivel α. Dados dos de tamaños de muestra, efectos y valores de potencia, StatLab calcula el tercero. Una prueba bilateral suma la probabilidad de rechazar de cada lado, cada uno a α/2.

```formula
Z de 1 muestra:   λ = e·√n/σ,   potencia = Φ(λ − z_α)  (mayor),   Φ(−z_α − λ)  (menor)
t de 1 muestra:   λ = e·√n/σ,   GL = n − 1,   potencia = P(T′ > t_α; GL, λ),   T′ t no central
t pareada:        la t de 1 muestra sobre las diferencias, σ su desviación estándar
t de 2 muestras:  λ = e·√(n/2)/σ,   GL = 2n − 2,   n en cada grupo
1 proporción:     potencia = Φ((p − p₀ − z_α·√(p₀(1 − p₀)/n)) / √(p(1 − p)/n))  (mayor)
2 proporciones:   p̄ = (p₁ + p₂)/2,   potencia = Φ((p₁ − p₂ − z_α·√(2p̄(1 − p̄)/n)) / √((p₁(1 − p₁) + p₂(1 − p₂))/n))
1 varianza:       r = σ²/σ₀²,   potencia = P(χ²_{n−1} > χ²_{α, n−1}/r)  (mayor)
2 varianzas (F):  r = σ₁²/σ₂²,   potencia = P(F_{n−1, n−1} > F_α/r)  (mayor)
2 varianzas (Levene): ρ = σ₁/σ₂,   w = √(π/2 − 1)·√((ρ² + 1)/n),   potencia = Φ((ρ − 1)/w − t_{α, 2n−2})  (mayor)
ANOVA de un factor: k niveles,   λ = n·D²/(2σ²),   potencia = P(F′ > F_α; k − 1, k(n − 1), λ),   F′ F no central
Tamaño de muestra: el menor n entero cuya potencia alcanza el objetivo
Efecto:           el e donde la potencia es igual al objetivo, por el método de Brent
```

- **En el ANOVA de un factor**, D es la mayor diferencia entre dos medias de nivel; su potencia es la menor posible para esa D, con las demás medias a la mitad entre las dos.
- **Los cocientes** de desviaciones estándar se elevan al cuadrado para las fórmulas de la varianza; con "varianzas" se toman como están.
- **La potencia real** se muestra junto al objetivo cuando se calcula el tamaño: el menor tamaño entero alcanza el objetivo o lo pasa apenas.
- **Una prueba bilateral** de una diferencia tiene la misma potencia de cada lado, así que su efecto se da positivo; para proporciones y varianzas se dan ambos lados.
- **La t y la F no centrales** las calcula StatLab mismo: la t no central como una integral sobre la distribución de la escala, en logaritmos, para que las colas lejanas conserven sus dígitos, y la F no central como una mezcla de Poisson de funciones beta incompletas.

Consulta [tamaño de muestra para una prueba Z de 1 muestra](learn:sample-size-1-sample-z), [t de 1 muestra](learn:sample-size-1-sample-t), [t de 2 muestras](learn:sample-size-2-sample-t), [t pareada](learn:sample-size-paired-t), [1 proporción](learn:sample-size-1-proportion), [2 proporciones](learn:sample-size-2-proportions), [1 varianza](learn:sample-size-1-variance), [2 varianzas](learn:sample-size-2-variances) y [ANOVA de un factor](learn:sample-size-one-way-anova).

## Potencia y tamaño de muestra para diseños

La potencia de un diseño de 2 niveles es la probabilidad de que su prueba t de un efecto, la media de un factor en su nivel alto menos su media en su nivel bajo, rechace al nivel α cuando el efecto es Δ. Un diseño de c corridas de esquina, r réplicas y m puntos centrales (en cada bloque cuando cada réplica es un bloque, si no en todo el diseño) estima p términos además de la media: para un factorial, los efectos distintos hasta el orden del modelo una vez unidos los alias; para un diseño de Plackett-Burman, los efectos principales de los factores.

```formula
Corridas:          N = r·c + m·(r si hay bloques, si no 1)
GL del error:      ν = N − p − 1 − (r − 1 si hay bloques) − (1 si hay curvatura y m > 0)
EE del efecto:     EE(Δ̂) = 2σ/√(r·c)
No centralidad:    δ = Δ/EE(Δ̂) = (Δ/σ)·√(r·c)/2
Potencia:          P(T′ > t_{1−α/2, ν}; ν, δ) + P(T′ < −t_{1−α/2, ν}; ν, δ),   T′ t no central
Réplicas:          el menor r entero cuya potencia alcanza el objetivo
Efecto:            el Δ donde la potencia es igual al objetivo, por el método de Brent
```

- **Los puntos centrales** agregan grados de libertad al error pero no precisión: el efecto es una diferencia entre las medias de las corridas de esquina, así que solo las réplicas lo afinan.
- **Sin error:** cuando ν es 0 o menos, al diseño no le quedan corridas para juzgar los efectos, y no hay potencia.
- **El término de curvatura** toma un grado de libertad para la media propia de los puntos centrales; quítalo cuando el modelo no vaya a probar la curvatura.

Ve [el tamaño de muestra para un diseño factorial de 2 niveles](learn:sample-size-2-level-factorial-design) y [para un diseño de Plackett-Burman](learn:sample-size-plackett-burman-design).

## Remuestreo

El bootstrap toma B remuestras, cada una del tamaño de su muestra, con reemplazo, y calcula en cada una el estadístico θ̂; la prueba de aleatorización divide los valores juntos en grupos de los tamaños originales. Los sorteos son los de NumPy: `default_rng(seed)`, PCG64 iniciado con SeedSequence, su `integers` para el bootstrap y `permutation` para las mezclas.

```formula
EE bootstrap:      EE* = √(Σ(θ̂*ᵦ − θ̄*)²/(B − 1))
Percentil:         θ̂*₍ₖ₎ el k-ésimo menor de los B estadísticos remuestreados, interpolado entre vecinos
Bilateral:         [θ̂*₍B·α/2₎, θ̂*₍B(1 − α/2)₎]
Límite inferior:   θ̂*₍B·α₎;   límite superior: θ̂*₍B(1 − α)₎
2 muestras:        θ̂ = θ̂₁ − θ̂₂, cada muestra remuestreada por su lado
Aleatorización:    D = estadístico del primer grupo − estadístico del segundo
Exacta:            cada una de las C(n₁ + n₂, n₁) divisiones,   p = #{divisiones tan extremas como D}/C
Muestreada:        R mezclas,   p = #{mezclas tan extremas como D}/R,   EE(p) = √(p(1 − p)/R)
Tan extrema:       |D*| ≥ |D| (diferente),   D* ≤ D (menor),   D* ≥ D (mayor)
```

- **El intervalo** no tiene extremo cuando su posición queda debajo de 1, lo que pasa cuando B·α/2 < 1: hacen falta más remuestras.
- **Exacta o muestreada:** de forma predeterminada se prueban todas las divisiones cuando son a lo más un millón (y el trabajo no pasa de 20 millones de valores); si no, o si eliges mezclas, R mezclas al azar.
- **Los empates** en "tan extrema" se toman dentro de 2⁻⁴⁶ del valor más grande, así que una división igual a D en aritmética exacta cuenta aunque el redondeo las separe.
- **La semilla** fija los sorteos: los mismos datos, ajustes y semilla dan las mismas remuestras, en la app y en el NumPy de Mostrar código.

Consulta [bootstrap de 1 muestra](learn:bootstrap-one-sample), [bootstrap de 2 muestras](learn:bootstrap-two-sample) y [prueba de aleatorización](learn:randomization-test).

## Gráficas de control

Cada gráfica tiene una línea central y límites a 3 desviaciones estándar. Las constantes d₂, d₃ y c₄ dependen del tamaño de subgrupo n; StatLab las calcula con exactitud, y la página de [constantes de las gráficas de control](learn:control-chart-constants) las tabula.

### Gráficas de subgrupos

μ es la media de todas las observaciones y σ la desviación estándar dentro de los subgrupos. Para un subgrupo de n valores:

| Gráfica | Línea central | Límites |
| --- | --- | --- |
| Xbarra | μ | μ ± 3σ/√n |
| R | d₂σ | d₂σ ± 3d₃σ, no menos de 0 |
| S | c₄σ | c₄σ ± 3σ√(1 − c₄²), no menos de 0 |

Con subgrupos del mismo tamaño quedan las conocidas x̄̄ ± A₂R̄, de D₃R̄ a D₄R̄, etc. σ dentro sale de una de tres estimaciones; cada subgrupo i tiene nᵢ valores, rango Rᵢ y desviación estándar sᵢ, y solo cuentan los subgrupos de 2 valores o más:

```formula
Rbarra:   σ̂ = Σ fᵢRᵢ/d₂(nᵢ) / Σ fᵢ
          fᵢ = d₂(nᵢ)² / d₃(nᵢ)²
Sbarra:   σ̂ = Σ hᵢsᵢ/c₄(nᵢ) / Σ hᵢ
          hᵢ = c₄(nᵢ)² / (1 − c₄(nᵢ)²)
Agrupada: σ̂ = sₚ / c₄(d + 1)
          sₚ = √(Σ(nᵢ − 1)sᵢ² / d)
          d = Σ(nᵢ − 1)
```

Cuando todos los subgrupos tienen el mismo tamaño, los pesos se cancelan: Rbarra da σ̂ = R̄/d₂ y Sbarra da σ̂ = s̄/c₄.

### Gráficas de valores individuales

El rango móvil es la diferencia absoluta entre cada valor y el anterior, RMᵢ = |xᵢ − xᵢ₋₁|. Con μ la media de los valores:

```formula
σ̂ = RM̄ / 1.128
Gráfica I: μ ± 3σ̂
Gráfica RM: centro RM̄, límite superior 3.267RM̄
```

### Gráficas de atributos

Para un subgrupo de tamaño n:

| Gráfica | Grafica | Línea central | Límites |
| --- | --- | --- | --- |
| P | proporción de defectuosos | p̄ = total de defectuosos / total inspeccionado | p̄ ± 3√(p̄(1 − p̄)/n), entre 0 y 1 |
| NP | número de defectuosos | np̄ | np̄ ± 3√(np̄(1 − p̄)), entre 0 y n |
| C | número de defectos | c̄, el conteo medio | c̄ ± 3√c̄, no menos de 0 |
| U | defectos por unidad | ū = total de defectos / total de unidades | ū ± 3√(ū/n), no menos de 0 |

Los patrones que señalan una causa especial están en [pruebas de causas especiales](learn:special-cause-tests).

### Gráficas ponderadas en el tiempo

Cada media de subgrupo x̄ᵢ (un solo valor cuando cada subgrupo tiene uno) se compara contra un objetivo μ₀, dado o la media de todos los valores, y una desviación estándar σ, dada o estimada dentro de los subgrupos como lo hacen las gráficas de Shewhart (para valores individuales, el rango móvil promedio entre d₂(2) = 1.128):

```formula
Promedio móvil de amplitud w:  Mᵢ = (x̄ᵢ + x̄ᵢ₋₁ + … + x̄ᵢ₋ᵥ₊₁)/wᵢ,   límites μ₀ ± L·σ·√(Σ 1/nⱼ)/wᵢ
EWMA de peso λ:  zᵢ = λx̄ᵢ + (1 − λ)zᵢ₋₁ desde z₀ = μ₀,   Var(zᵢ) = λ²σ²/nᵢ + (1 − λ)²Var(zᵢ₋₁) desde 0,   límites μ₀ ± L√Var(zᵢ)
CUSUM:  Zᵢ = (x̄ᵢ − μ₀)/(σ/√nᵢ),   Sᴴᵢ = máx(0, Sᴴᵢ₋₁ + Zᵢ − k),   Sᴸᵢ = máx(0, Sᴸᵢ₋₁ − Zᵢ − k),   una señal más allá de h
```

wᵢ es el número de medias en Mᵢ, menos de w al inicio, así que los primeros límites son más anchos. Con subgrupos de un solo tamaño n la varianza de la EWMA es (σ²/n)·λ/(2 − λ)·[1 − (1 − λ)²ⁱ], y sus límites se abren hacia μ₀ ± Lσ√(λ/((2 − λ)n)). Las sumas de la CUSUM se dibujan multiplicadas por σ/√n contra ±h·σ/√n cuando cada subgrupo tiene n valores, y en desviaciones estándar contra ±h cuando difieren; donde Sᴴ pasa h por primera vez tras N periodos arriba de 0, la nueva media se estima como μ₀ + kσ/√n + Sᴴσ/(N√n), y lo mismo hacia abajo. Valores por omisión: w = 3, λ = 0.2, L = 3, k = 0.5 y h = 4. Consulta la [gráfica de promedio móvil](learn:moving-average-chart), la [gráfica EWMA](learn:ewma-chart) y la [gráfica CUSUM](learn:cusum-chart).

### Gráficas para muestras grandes, corridas cortas y variación entre/dentro

```formula
P′ de Laney:  zᵢ = (pᵢ − p̄)/√(p̄(1 − p̄)/nᵢ),   σ_z = MR̄_z/d₂(2),   límites p̄ ± 3·σ_z·√(p̄(1 − p̄)/nᵢ)
U′ de Laney:  zᵢ = (uᵢ − ū)/√(ū/nᵢ),   σ_z = MR̄_z/d₂(2),   límites ū ± 3·σ_z·√(ū/nᵢ)
Z-MR:  zᵢ = (xᵢ − x̄ₚ)/σ̂ₚ para la fila i de la parte p,   límites 0 ± 3;   rangos móviles de z dentro de las corridas, límites d₂(2) ± 3d₃(2)
I-MR-R/S:  σ̂_x̄ = MR̄(x̄)/d₂(2),   límites x̄̄ ± 3σ̂_x̄;   σ̂_entre = √max(0, σ̂²_x̄ − σ̂²_dentro·media(1/nᵢ))
Zonas:  zᵢ = (x̄ᵢ − μ)/(σ/√nᵢ),   puntaje 0, 2, 4, 8 para |z| ≤ 1, ≤ 2, ≤ 3, > 3, sumado de un lado de μ;   una señal en 8
```

MR̄_z es el rango móvil promedio de los puntajes z, y d₂(2) = 2/√π = 1.12838. σ_z = 1 da la gráfica P o U ordinaria. La σ̂ₚ de Z-MR es una sola σ para todas las partes a partir de los rangos móviles de todas las corridas (constante), lo mismo sobre los logaritmos de los datos (relativa al tamaño), la de cada parte (por parte) o la de cada corrida (por corrida), cada una MR̄/d₂(2), o dada. I-MR-R/S grafica las medias de los subgrupos en una gráfica I, sus rangos móviles en una gráfica MR y los rangos o desviaciones estándar dentro en una gráfica R o S con σ̂_dentro por Rbarra, Sbarra o la desviación estándar combinada. El puntaje de la gráfica de zonas vuelve a empezar cuando un punto cruza μ, y después de una señal salvo que se pida lo contrario. Consulta la [gráfica P′ de Laney](learn:laney-p-chart), la [gráfica U′ de Laney](learn:laney-u-chart), la [gráfica Z-MR](learn:z-mr-chart), la [gráfica I-MR-R/S](learn:i-mr-r-s-chart) y la [gráfica de zonas](learn:zone-chart).

### Gráficas para eventos poco frecuentes y para varias variables

```formula
Gráfica G:  p̂ = 1/(ḡ + 1) con los intervalos g de la base;   q(P) = ln(1 − P)/ln(1 − p̂) − 1;   LCI = max(0, q(a)), LC = q(½), LCS = q(1 − a), a = Φ(−K)
Gráfica T:  Weibull ajustada por máxima verosimilitud (forma β, escala η);   q(P) = η·(−ln(1 − P))^(1/β) en P = a, ½ y 1 − a;   exponencial: β = 1, η = t̄
T²:  T²ᵢ = n(x̄ᵢ − x̄̄)ᵀS⁻¹(x̄ᵢ − x̄̄);   individuales en fase I: LCS = (m − 1)²/m · Beta(1 − α; p/2, (m − p − 1)/2);   fase II: p(m + 1)(m − 1)/(m² − mp) · F(1 − α; p, m − p)
Varianza generalizada:  |Sᵢ| de cada subgrupo;   LC = b₁|Σ|,   límites |Σ|(b₁ ± K√b₂), el inferior al menos 0
MEWMA:  Zᵢ = λ(xᵢ − μ) + (1 − λ)Zᵢ₋₁,   T²ᵢ = Zᵢᵀ Σ_Zᵢ⁻¹ Zᵢ,   Σ_Zᵢ = λ[1 − (1 − λ)²ⁱ]/(2 − λ) · Σ;   una señal arriba de h
```

ḡ es la media de los intervalos de la base (los de todos los puntos cuando no se da base), las oportunidades entre eventos; K = 3 da a cada cola Φ(−3) = 0.00135, como en una gráfica ordinaria. b₁ = ∏ⱼ(n − j)/(n − 1)ᵖ y b₂ = ∏ⱼ(n − j)·[∏ⱼ(n − j + 2) − ∏ⱼ(n − j)]/(n − 1)²ᵖ sobre j = 1 a p, como los da Montgomery; |Σ| se da, o es la media de las |S| de los subgrupos entre b₁. Con subgrupos, el límite de fase I de T² es p(m − 1)(n − 1)/(mn − m − p + 1) · F(1 − α; p, mn − m − p + 1); con μ y Σ conocidas exactamente es χ²(1 − α; p), y la línea central es la mediana de cada límite, en ½ en lugar de 1 − α. La h de la MEWMA para una longitud promedio de racha bajo control se halla con la cadena de Markov de Runger y Prabhu sobre la chi-cuadrada no central; cada señal nombra la variable cuya desviación estandarizada es mayor. Consulta la [gráfica G](learn:g-chart), la [gráfica T](learn:t-chart-rare-events), la [gráfica T²](learn:t-squared-chart), la [gráfica de varianza generalizada](learn:generalized-variance-chart) y la [gráfica MEWMA](learn:mewma-chart).

## Gráfica de control de aceptación

Con σ la desviación estándar dentro de los subgrupos (dada, o estimada como en la gráfica Xbarra) y n el tamaño de un subgrupo, los niveles aceptables del proceso quedan z(p₁)σ dentro de cada límite de especificación, y los límites de control de aceptación z(α)σ/√n más afuera:

```formula
NPA superior = LSE − z(p₁)σ,   NPA inferior = LIE + z(p₁)σ
LCS = NPA superior + z(α)σ/√n,   LCI = NPA inferior − z(α)σ/√n
n = ⌈((z(α) + z(β)) / (z(p₁) − z(p₂)))²⌉
```

z(q) es el punto superior q de la normal estándar. Con una fracción rechazable p₂ y un riesgo β de no detectarla, los niveles rechazables quedan z(p₂)σ dentro de los límites y n es el tamaño de subgrupo que cumple ambos riesgos. La fracción esperada de cada media fuera de la especificación es Φ((LIE − x̄)/σ) + Φ((x̄ − LSE)/σ). Con un solo límite la gráfica tiene una sola línea. Consulta [la gráfica de control de aceptación](learn:acceptance-control-chart).

## Precontrol

Con la tolerancia T = LSE − LIE, las líneas de precontrol quedan en LIE + T/4 y LSE − T/4: verde entre ellas, amarillo hasta los límites, rojo más allá. Con solo un límite superior la línea queda a medio camino del objetivo m (0 si no hay) al límite, m + (LSE − m)/2; con solo un límite inferior, a medio camino del límite al objetivo. Para un proceso normal con probabilidades de zona g, y_L, y_U, r_L y r_U y r = r_L + r_U, un par de piezas consecutivas:

```formula
P(continuar) = g² + 2g(y_L + y_U)
P(ajustar) = y_L² + y_U²
P(parar) = 2·y_L·y_U + 1 − (1 − r)²
P(calificar de inmediato) = g⁵
```

Centrado en un Cpk dado c, σ = T/(6c), o (LSE − m)/(3c) y (m − LIE)/(3c) con un límite. La probabilidad de detectar una deriva pone la media en la línea de precontrol más cercana: 1 − P(continuar) ahí. La guía busca unos seis pares entre señales. Consulta [precontrol](learn:pre-control).

## Capacidad de proceso

LIE y LSE son los límites de especificación, T el objetivo y μ la media del proceso. Los índices de capacidad (Cp, Cpk) usan σ dentro; los de desempeño (Pp, Ppk) usan la desviación estándar global s. Con K = 6, la dispersión habitual del proceso:

```formula
Cp = (LSE − LIE) / (K σ)
CPL = (μ − LIE) / (K/2 σ)
CPU = (LSE − μ) / (K/2 σ)
Cpk = mín(CPL, CPU)
Cpm = mín(T − LIE, LSE − T) / (K/2 τ)
τ = √(Σ(x − T)² / N)
```

Pp, PPL, PPU y Ppk son las mismas fórmulas con s en lugar de σ. Con un solo límite de especificación, solo se calcula el índice de ese lado.

- **PPM esperadas** fuera de especificación, de las colas de la normal: 10⁶ × Φ((LIE − μ)/σ) abajo y 10⁶ × (1 − Φ((LSE − μ)/σ)) arriba. Las **PPM observadas** cuentan los valores más allá de cada límite, por millón.
- **Z.Bench** = Φ⁻¹(1 − P), donde P es la proporción total esperada fuera de especificación (sin el desplazamiento de 1.5).
- **σ dentro para valores individuales**: el rango móvil promedio entre 1.128 (la opción por defecto), el rango móvil mediano entre 0.954, o la raíz de la media de los cuadrados de las diferencias sucesivas, √(½ Σdᵢ²/m) sobre las m diferencias, entre su propia constante de insesgamiento.
- **Intervalos de confianza**, con ν los grados de libertad de la σ usada (N − 1 para s) y α repartida entre los dos extremos. Cp y Pp usan la distribución ji cuadrada; Cpk y Ppk, la aproximación normal de Bissell, con z de la normal estándar; y Cpm, la ji cuadrada con su propia ν:

```formula
Cp inferior = Cp √(χ²(α/2, ν) / ν)
Cp superior = Cp √(χ²(1 − α/2, ν) / ν)
Cpk ± z √(1/(9N) + Cpk²/(2ν))
Cpm: ν = N(1 + a²)² / (1 + 2a²)
     a = (x̄ − T) / s
```

[Cp, Cpk, Pp y Ppk](learn:cp-cpk-pp-ppk) explica qué significan los índices y cuándo difieren.

### Capacidad más allá de la normal

**No normal.** Los percentiles X_p de la distribución ajustada ocupan el lugar de μ ± 3σ:

```formula
Pp = (LSE − LIE) / (X₀.₉₉₈₆₅ − X₀.₀₀₁₃₅)
PPL = (X₀.₅ − LIE) / (X₀.₅ − X₀.₀₀₁₃₅)
PPU = (LSE − X₀.₅) / (X₀.₉₉₈₆₅ − X₀.₅)
```

Las PPM esperadas son 10⁶ F(LIE) abajo y 10⁶ (1 − F(LSE)) arriba, de la distribución ajustada F. **No paramétrica** usa las mismas fórmulas con los percentiles de los propios datos, en el rango p(N + 1) entre los valores ordenados, y acota la parte fuera con el límite superior de Clopper-Pearson para los x valores observados fuera: la p donde P(X ≤ x) = 1 − nivel para X binomial con N ensayos.

**Entre/dentro.** Con k medias de subgrupo x̄ᵢ de nᵢ valores cada una, su rango móvil promedio MR̄ y σ_W dentro:

```formula
σ_B = √max(0, (MR̄/d₂(2))² − σ_W² · media(1/nᵢ))
σ_B/W = √(σ_B² + σ_W²)
```

y Cp, Cpk toman σ_B/W. **Por lotes** toma el análisis de varianza de efectos aleatorios de un factor, con n₀ = (N − Σnᵢ²/N)/(k − 1):

```formula
σ_W² = MSW
σ_B² = max(0, (MSB − MSW) / n₀)
σ_total = √(σ_B² + σ_W²)
```

**Binomial.** Con d defectuosos en N artículos, p̂ = d/N, el intervalo de Clopper-Pearson de la distribución beta y la Z del proceso = Φ⁻¹(1 − p̂). **Poisson.** Con c defectos en U unidades, DPU = c/U, su intervalo exacto de χ²(α/2, 2c)/(2U) a χ²(1 − α/2, 2c + 2)/(2U), el rendimiento e^(−DPU) y DPMO = 10⁶ DPU/m para m oportunidades en cada unidad.

**Box-Cox.** Para λ ≠ 0, y = (x^λ − 1)/λ, y y = ln x para λ = 0. La mejor λ maximiza la log-verosimilitud perfilada:

```formula
ℓ(λ) = −(N/2) ln(σ̂²(λ)) + (λ − 1) Σ ln x
```

donde σ̂²(λ) es la varianza (dividida entre N) de los valores transformados; el intervalo de 95% reúne las λ con ℓ(λ) ≥ ℓ(λ̂) − χ²(0.95, 1)/2. De forma predeterminada λ̂ se redondea al 0.5 más cercano, y la capacidad es la de x^λ (ln x en 0) contra los límites transformados igual. Ver [la transformación de Box-Cox](learn:box-cox-transformation).

### Identificación de distribuciones, Johnson y capacidad automatizada

**Identificación de distribución individual.** Cada distribución se ajusta por máxima verosimilitud, salvo que la normal y la lognormal toman la desviación estándar con n − 1. Un umbral ε (las formas de 3 parámetros y el segundo parámetro de la exponencial) es el máximo más alto de la verosimilitud dentro de su rango; donde la verosimilitud solo sube sin límite hacia el valor más pequeño, ε se fija donde su propio ajuste espera el menor de n valores. La bondad de ajuste es el estadístico de Anderson-Darling, con F la distribución ajustada:

```formula
A² = −n − (1/n) Σᵢ (2i − 1) [ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎))]
```

Su valor p se lee, con una recta en A², de las tablas de D'Agostino y Stephens (Goodness-of-Fit Techniques, 1986), después de su corrección por el tamaño:

```formula
Weibull y valores extremos   A²(1 + 0.2/√n)
exponencial                  A²(1 + 0.6/n)        2 parámetros  A²(1 + 5.4/n − 11/n²)
logística y loglogística     A²(1 + 0.25/n)       gamma         A², según su forma
```

La normal, la lognormal y las transformaciones toman la fórmula de la [prueba de normalidad](learn:normality-test), y la Weibull de 3 parámetros la tabla de Lockhart y Stephens (1994) según 1/forma. Más allá de los extremos de una tabla el valor p es una cota, como "> 0.25". Si un umbral se justifica se prueba con el doble de lo que sube la log-verosimilitud con él, contra χ² con 1 grado de libertad, y para la exponencial con la probabilidad exacta P = ((x̄ − x₍₁₎)/x̄)ⁿ⁻¹. Ver [la identificación de distribución individual](learn:individual-distribution-identification).

**Transformación de Johnson.** Para una z, toma los valores de los datos en −3z, −z, z y 3z de la escala normal (el valor para ζ es el de rango nΦ(ζ) + ½, interpolado), y m = x₃ − x₁, n = x₋₁ − x₋₃ y p = x₁ − x₋₁. Menor que 1, la razón mn/p² da la curva acotada SB; mayor que 1, la no acotada SU; e igual a 1, la lognormal SL:

```formula
SB:  y = γ + η ln((x − ε)/(λ + ε − x)),   A = (1 + p/m)(1 + p/n),   r = p²/(mn) − 1
     η = z / cosh⁻¹(½√A)                  γ = η sinh⁻¹((p/n − p/m) √(A − 4) / (2r))
     λ = p √((A − 2)² − 4) / r            ε = (x₋₁ + x₁)/2 − λ/2 + p(p/n − p/m)/(2r)

SU:  y = γ + η sinh⁻¹((x − ε)/λ),         s = (m + n)/p,            r = mn/p² − 1
     η = 2z / cosh⁻¹(s/2)                 γ = η sinh⁻¹((n − m)/(2p√r))
     λ = 2p√r / ((s − 2)√(s + 2))         ε = (x₋₁ + x₁)/2 + (n − m)/(2(s − 2))

SL:  y = γ + η ln(x − ε)
     η = 2z / ln(m/p)                     γ = η ln((m/p − 1)/(p√(m/p)))
     ε = (x₋₁ + x₁)/2 − (p/2)(m/p + 1)/(m/p − 1)
```

StatLab prueba z de 0.25 a 1.25 de 0.01 en 0.01, pasa por alto una z cuyos valores exteriores caen más allá de los datos o cuya curva no los cubre todos, y conserva la curva cuyos valores tienen el menor A² contra una normal, si su valor p es mayor que el criterio (0.1 de forma predeterminada). Ver [la transformación de Johnson](learn:johnson-transformation).

**Capacidad automatizada.** El método es el primero cuyo valor p de Anderson-Darling es mayor que α, en este orden: normal, Weibull, lognormal, valor extremo mínimo y máximo, gamma, logística, loglogística, exponencial, Weibull de 3 parámetros, exponencial de 2 parámetros, Box-Cox (λ redondeada a 0.5) y Johnson; si ninguno lo es, los percentiles de los propios datos. El Pp y el Ppk de una distribución salen de sus percentiles como en la [capacidad más allá de la normal](learn:capability-analysis-nonnormal), y los de una transformación de las fórmulas normales con los valores y límites transformados. La gráfica I de un método distinto de la normal se dibuja con los puntajes normales Φ⁻¹(F(x)), para que un proceso sesgado pero estable no parezca inestable. Ver [la capacidad automatizada](learn:capability-automated).

## Intervalos de tolerancia y muestreo de aceptación

**Intervalos de tolerancia.** Con N valores, media x̄ y desviación estándar s, el intervalo del método normal x̄ ± k₂s cubre por lo menos una proporción P de la población con confianza γ. k₂ es exacto, despejado de la integral de Odeh, Chou y Owen, con ν = N − 1 y r(z) la semiamplitud con Φ(z + r) − Φ(z − r) = P:

```formula
γ = √(2N/π) ∫₀^∞ Q_χ²(ν r(z)² / k₂², ν) e^(−N z²/2) dz
```

La mayoría de las tablas imprime la aproximación de Howe k₂ ≈ z₍₁₊P₎/₂ √(ν(1 + 1/N)/χ²(1 − γ, ν)), un poco más angosta para N pequeña. Un límite de un lado x̄ − k₁s (o x̄ + k₁s) toma k₁ = t′(γ; ν, z_P √N)/√N, el cuantil γ de la t no central. El intervalo no paramétrico va del r-ésimo valor más pequeño al r-ésimo más grande, con la r más grande cuya cobertura, una variable beta Beta(N + 1 − 2r, 2r), alcanza P con probabilidad de por lo menos γ:

```formula
P(cobertura ≥ P) = I₁₋P(2r, N + 1 − 2r)
```

y un límite de un lado toma el r-ésimo valor desde su extremo con Beta(N + 1 − r, r). Cuando ni r = 1 alcanza, el intervalo va del valor más pequeño al más grande, con la confianza que eso da. Consulta [intervalos de tolerancia](learn:tolerance-intervals).

**Muestreo de aceptación por atributos.** Un plan toma n artículos y acepta el lote con c o menos defectuosos. La probabilidad de aceptación con una fracción defectuosa p es binomial, hipergeométrica para un lote de N artículos con round(pN) defectuosos, o de Poisson con media np para defectos por unidad:

```formula
Pa(p) = Σ_{d ≤ c} C(n, d) pᵈ (1 − p)ⁿ⁻ᵈ
AOQ(p) = p Pa(p) (N − n) / N
ATI(p) = n + (1 − Pa(p)) (N − n)
```

El plan que crea StatLab es la c más pequeña, y para ella la n más pequeña, con Pa(NCR) ≤ β y Pa(NCA) ≥ 1 − α. El AOQL es el mayor AOQ, donde Pa(p) = n p f(p) con f la probabilidad de exactamente c defectuosos en n − 1 (Poisson: en np).

**Por variables**, contra un límite de especificación, el lote se acepta cuando (límite − x̄)/σ, o (límite − x̄)/s, es por lo menos k:

```formula
k = (z_NCA z_β + z_NCR z_α) / (z_α + z_β)
n = ((z_α + z_β) / (z_NCA − z_NCR))²
Pa(p) = Φ(√n (z_p − k))
```

con z_p el punto p superior de la normal estándar, cuando σ se conoce. Cuando σ se estima, Pa(p) = P(T′ > k√n) exactamente, T′ la t no central con n − 1 grados de libertad y no centralidad z_p√n; el plan es la menor n cuyo k con Pa(NCA) = 1 − α da Pa(NCR) ≤ β, buscada desde la aproximación de Wallis n ≈ ((z_α + z_β)/(z_NCA − z_NCR))² (1 + k²/2). Consulta [muestreo de aceptación](learn:acceptance-sampling).

## Calculadora de OEE

Con el tiempo de producción planificado P, el tiempo de paro D, el tiempo de operación R = P − D, el tiempo de ciclo ideal c, la cantidad total N y la cantidad buena G, cada cantidad de piezas convertida en tiempo al ciclo ideal:

```formula
Disponibilidad = R / P
Rendimiento = c·N / R
Calidad = c·G / (c·N)  (G / N con un solo tiempo de ciclo ideal)
OEE = disponibilidad × rendimiento × calidad = c·G / P
```

Las cifras globales suman P, R, c·N y c·G sobre las filas antes de dividir. Las pérdidas en tiempo: averías y preparaciones (D); pérdidas de velocidad R − c·N, de las cuales las paradas menores dadas y la velocidad reducida el resto; pérdidas de calidad c·(N − G), de las cuales los rechazos de arranque dados y los rechazos de producción el resto; y el tiempo plenamente productivo c·G. Consulta [la calculadora de OEE](learn:oee-calculator).

## Gráfica de corridas

La línea central es la mediana de los puntos. Con m puntos arriba de la mediana y n sobre ella o abajo, N en total, el número esperado de corridas E y su varianza V son, alrededor de la mediana:

```formula
E = 1 + 2mn/N
V = 2mn(2mn − N) / (N²(N − 1))
```

y hacia arriba o abajo:

```formula
E = (2N − 1) / 3
V = (16N − 29) / 90
```

Cada prueba convierte su conteo de corridas en z = (corridas − E)/√V y da dos valores p de un lado: pocas corridas alrededor de la mediana apuntan a agrupamiento y muchas a mezclas; pocas corridas hacia arriba o abajo apuntan a tendencias y muchas a oscilación. La aproximación normal necesita unos 10 puntos o más. Consulta la [gráfica de corridas](learn:run-chart).

## Revisión de resolución de los datos

Un valor registrado es un número entero de incrementos de medición δ, así que un rango solo puede valer 0, δ, 2δ, 3δ… La revisión cuenta cuántos de esos valores posibles caen dentro de los límites de la gráfica de rangos, desde 0 (o desde el límite inferior, para subgrupos de 7 o más) hasta el límite superior, D₄R̄ para subgrupos del mismo tamaño o 3.267RM̄ para rangos móviles. Según Wheeler, los datos tienen poca resolución cuando el conteo es 3 o menos para rangos móviles y subgrupos de 2, o 4 o menos para subgrupos de 3 o más. Consulta la [revisión de resolución de los datos](learn:chunky-data-check).

## R&R del sistema de medición (cruzado)

Un estudio cruzado tiene a piezas, b operadores y n ensayos: cada operador mide cada pieza n veces. El método ANOVA ajusta el análisis de varianza de dos factores de piezas, operadores y su interacción y convierte sus cuadrados medios en componentes de varianza; uno negativo vale 0:

```formula
Repetibilidad:   σ²(repetibilidad) = CM(error)
Interacción:     σ²(pieza × operador) = (CM(pieza × operador) − CM(error)) / n
Operador:        σ²(operador) = (CM(operador) − CM(pieza × operador)) / (a·n)
Pieza:           σ²(pieza) = (CM(pieza) − CM(pieza × operador)) / (b·n)
Sistema:         σ²(sistema) = σ²(repetibilidad) + σ²(operador) + σ²(pieza × operador)
```

Cuando el valor p de la interacción es al menos α (0.05 por defecto), se une al error y la tabla se ajusta de nuevo sin ella, así que las componentes del operador y de la pieza restan CM(error). El método Xbarra y R usa los rangos, con d₂*(g, m) la constante para g rangos de m valores:

```formula
Repetibilidad:     R̄ / d₂*(a·b, n)
Reproducibilidad:  √((R(operadores) / d₂*(1, b))² − σ²(repetibilidad)/(a·n))
Pieza:             R(piezas) / d₂*(1, a)
```

- **La variación del estudio** son k desviaciones estándar (k = 6 por defecto), **%Var. del estudio** = 100·σ(fuente)/σ(total), **%Contribución** = 100·σ²(fuente)/σ²(total) y **%Tolerancia** = 100·k·σ(fuente)/(LSE − LIE), o con un solo límite 100·(k/2)·σ(fuente) entre la distancia del límite a la media.
- **Con una σ histórica** de al menos σ(sistema), σ(total) es la σ histórica y σ(pieza) = √(σ²(total) − σ²(sistema)), así que %Var. del estudio compara el sistema con la variación propia del proceso.
- **Número de categorías distintas** = ⌊1.41·σ(pieza)/σ(sistema)⌋, al menos 1.

Consulta [R&R del sistema de medición (cruzado)](learn:gage-rr-crossed).

## R&R del sistema de medición (anidado)

Un estudio anidado tiene o operadores, cada uno de los cuales mide n veces p piezas propias; en una prueba destructiva las n lecturas de una pieza son especímenes distintos que se suponen iguales. El análisis de varianza anidado no tiene interacción y prueba los operadores sobre el cuadrado medio de las piezas:

```formula
Operador:          SC = p·n·Σ(ȳᵢ − ȳ)²,          GL = o − 1,         F = CM(operador) / CM(pieza(operador))
Pieza(operador):   SC = n·ΣΣ(ȳᵢⱼ − ȳᵢ)²,         GL = o·(p − 1),     F = CM(pieza(operador)) / CM(error)
Repetibilidad:     SC = ΣΣΣ(yᵢⱼₖ − ȳᵢⱼ)²,       GL = o·p·(n − 1)
Repetibilidad:     σ²(repetibilidad) = CM(error)
Reproducibilidad:  σ²(reproducibilidad) = (CM(operador) − CM(pieza(operador))) / (p·n)
Pieza:             σ²(pieza) = (CM(pieza(operador)) − CM(error)) / n
```

Una componente negativa vale 0. La variación del estudio, el %Var. del estudio, el %Contribución, el %Tolerancia, una σ histórica y el número de categorías distintas siguen las reglas del estudio cruzado de arriba. Consulta [R&R del sistema de medición (anidado)](learn:gage-rr-nested).

## R&R del sistema de medición ampliado

Los factores del estudio (piezas, operadores y cualquier otro, cada uno aleatorio o fijo, cruzado o anidado) y los términos elegidos forman un modelo lineal de las lecturas, ajustado por mínimos cuadrados. Cada término s tiene su suma de cuadrados ajustada, y′Hₛy, lo que el ajuste pierde sin él, con glₛ grados de libertad; con Zₜ las columnas de unos y ceros que dicen en qué nivel del término t está cada lectura, y un término aleatorio cuando contiene un factor aleatorio:

```formula
E(CMₛ) = σ² + Σ cₛₜ·σ²(t) sobre los términos aleatorios t,     cₛₜ = tr(Zₜ′HₛZₜ) / glₛ     (más sus propios efectos, si s es fijo)
CM(error) = σ²(repetibilidad);   CMₛ = E(CMₛ) para cada término aleatorio, resuelto para las σ²(t)
término fijo con a combinaciones de niveles:   φ = Σα² / a     en lugar de una varianza
F = CMₛ / M,   M = Σaᵢ·CMᵢ con la misma esperanza que CMₛ cuando s no hace nada
GL de M = M² / Σ[(aᵢ·CMᵢ)² / glᵢ]     (Satterthwaite; exactos cuando M es un solo cuadrado medio)
```

Las interacciones cuyo valor p es de al menos α salen juntas, salvo que las contenga una que se queda, y el resto se ajusta otra vez. Una varianza negativa vale 0. La variación de pieza a pieza es la suma de los términos formados solo por factores del proceso, la reproducibilidad la suma de los demás, y la evaluación sigue las reglas del estudio cruzado de arriba; un estudio balanceado de piezas y operadores da los números del estudio cruzado o del anidado. Consulta [R&R ampliado](learn:gage-rr-expanded).

## EMP cruzado

El método EMP de Wheeler juzga un estudio cruzado (b operadores que miden cada uno a piezas n veces) por qué tan bien puede la medición seguir al proceso. Los componentes de varianza son los del estudio cruzado (ANOVA con la interacción combinada cuando su valor p es al menos α, o Xbarra y R), con σₑ la desviación estándar de prueba y reprueba (repetibilidad) con ν grados de libertad (los del error, o los de Patnaik para Xbarra y R):

```formula
Error probable:          EP = Φ⁻¹(0.75)·σₑ = 0.6745·σₑ
Sin sesgo:               CCI = σ²(pieza) / (σ²(pieza) + σₑ²)
Con sesgo:               CCI = σ²(pieza) / (σ²(pieza) + σₑ² + σ²(operador))
Con interacción:         CCI = σ²(pieza) / (σ²(pieza) + σₑ² + σ²(operador) + σ²(pieza × operador))
Atenuación:              1 − √CCI
Clases:                  primera CCI ≥ 0.8, segunda ≥ 0.5, tercera ≥ 0.2, cuarta por debajo
Incrementos efectivos:   0.1·EP, 0.22·EP (el más pequeño), 2.2·EP (el más grande)
```

El incremento recomendado es la potencia de diez igual o mayor que 0.22·EP; sin un incremento dado, el de los datos es una unidad del último lugar decimal que usan. La gráfica de repetibilidad marca el rango de cada operador en cada pieza entre D₃R̄ y D₄R̄ (o, desde 9 ensayos, la desviación estándar entre B₃s̄ y B₄s̄); la gráfica de señal a ruido marca los promedios frente a x̄ ± 3σ̂/√n, con σ̂ = R̄/d₂ o s̄/c₄. El análisis de efectos principales pone el promedio de cada operador frente a x̄ ± h·σₑ·√((b − 1)/(b·a·n)), con h el valor crítico exacto del análisis de medias (Nelson, 1983) para b operadores con ν grados de libertad; el análisis de rangos medios pone el rango medio de cada operador frente a los puntos α/(2b) y 1 − α/(2b) de Beta(ν′/2, (b − 1)ν′/2) para R̄ⱼ²/ΣR̄ᵢ² (Wludyka y Nelson, 1997), con ν′ los grados de libertad de Patnaik de los rangos de un operador (con dos operadores, α/2 en cada lado; desde 9 ensayos, s²ⱼ con a(n − 1) grados de libertad). Consulta [EMP cruzado](learn:emp-crossed).

## Gráfica de corridas del sistema de medición

La gráfica pone cada lectura por pieza, las de cada operador en el orden en que se tomaron, alrededor de la media de las N lecturas. Con yᵢⱼₖ la k-ésima lectura de la pieza i por el operador j:

```formula
Rango:            Rᵢⱼ = máx_k yᵢⱼₖ − mín_k yᵢⱼₖ     (2 o más lecturas)
Promedio:         R̄ = media de los Rᵢⱼ
Límite superior:  D₄R̄,  D₄ = 1 + 3·d₃(m)/d₂(m)      (m lecturas de cada pieza por cada operador)
Media del ensayo: media sobre i y j de yᵢⱼₖ, para cada k
```

Un rango sobre D₄R̄ es una repetición que difiere más de lo que explica el resto del estudio. No hay prueba. Consulta la [gráfica de corridas del sistema de medición](learn:gage-run-chart).

## Linealidad y sesgo del sistema de medición

Cada una de las n lecturas yᵢ de una pieza de referencia de valor xᵢ tiene un sesgo dᵢ = yᵢ − xᵢ, calculado en decimal tal como están escritos los valores. Los sesgos se ajustan contra las referencias por mínimos cuadrados:

```formula
Línea:            d = a + b·x,   s = √(SSE / (n − 2)),   t = b / EE(b) y a / EE(a),  GL = n − 2
Banda (95%):      a + b·x ± t(0.975, n − 2)·s·√(1/n + (x − x̄)²/Sxx)
Método del rango (por defecto, para k referencias de m lecturas cada una):
Nivel j:          d̄ⱼ = media de sus m sesgos,    t = d̄ⱼ / ((Rⱼ/d₂*(1, m))/√m),   GL = ν(1, m) de Patnaik
Sesgo promedio:   d̄ = media de los n sesgos,     t = d̄ / (s_r/√n),    s_r = R̄/d₂*(k, m),   GL = ν(k, m)
Método de la desviación estándar (y el promedio cuando los conteos difieren):
Nivel j:          d̄ⱼ = media de sus mⱼ sesgos,   t = d̄ⱼ / (sⱼ/√mⱼ),   GL = mⱼ − 1
Sesgo promedio:   d̄ = media de los n sesgos,     t = d̄ / (s_r/√n),    s_r² = ΣΣ(dᵢⱼ − d̄ⱼ)² / (n − k)
Con la variación del proceso VP:  linealidad = |b|·VP,   %linealidad = 100·|b|,   %sesgo = 100·|d̄|/VP
```

Una pendiente distinta de 0 significa que el sesgo cambia a lo largo del rango. Consulta [linealidad y sesgo del sistema de medición](learn:gage-linearity-and-bias).

## Estudio tipo 1 del sistema de medición

A partir de n lecturas de una pieza de referencia de valor x_m, su media x̄ y su desviación estándar s, una tolerancia T, una parte K por ciento de ella (20 de forma predeterminada) y una dispersión de L desviaciones estándar (6 de forma predeterminada):

```formula
Sesgo:    x̄ − x_m,   t = (x̄ − x_m) / (s/√n),   GL = n − 1
Cg  = (K/100·T) / (L·s)
Cgk = (K/200·T − |x̄ − x_m|) / (L/2·s)
%Var(repetibilidad) = K / Cg,   %Var(repetibilidad y sesgo) = K / Cgk
%Resolución = 100·resolución / T
```

Una regla común pide Cg y Cgk de al menos 1.33 y una resolución de no más del 5% de T. Consulta el [estudio tipo 1 del sistema de medición](learn:type-1-gage-study).

## Estudio del sistema de medición por atributos

Cada pieza de valor verdadero xⱼ se aceptó aⱼ veces en mⱼ revisiones. Su proporción se mueve media cuenta hacia 0.5 y se convierte en una puntuación normal, y se ajusta una recta por mínimos cuadrados sobre las K piezas aceptadas algunas veces y la pieza nunca y la siempre aceptada más cercanas:

```formula
Pa′ = (a + 0.5)/m si 2a < m,   (a − 0.5)/m si 2a > m,   0.5 si 2a = m
z = Φ⁻¹(Pa′),   z = a₀ + b·x,   punto de cambio x₅₀ = −a₀/b
Sesgo = L − x₅₀   (L el límite)
Ancho = (Φ⁻¹(0.995) − Φ⁻¹(0.005)) / |b|,   Repetibilidad = Ancho / 1.08
Prueba AIAG (20 revisiones, 6 piezas en medio, una nunca y otra siempre):   t = 31.3·|Sesgo| / Repetibilidad,   GL = 19
Prueba de regresión:   t = (a₀ + b·L) / (s·√(1/K + (L − x̄)²/Sxx)),   GL = K − 2
Curva de desempeño:   P(aceptar en x) = Φ(a₀ + b·x)
```

Un sesgo positivo pone el punto de cambio debajo del límite. Consulta el [estudio del sistema de medición por atributos](learn:attribute-gage-study).

## Análisis de concordancia de atributos

Cada evaluador califica cada una de n muestras m veces en k categorías. Para un conjunto de n muestras calificadas m veces cada una, sea x_sj el número de calificaciones de la muestra s en la categoría j y S_j = Σ_s x_sj. La kappa de Fleiss de la categoría j y la global, con el error estándar cuando no hay concordancia más allá del azar:

```formula
κ_j = 1 − Σ_s x_sj(m − x_sj) / (nm(m − 1)·p_j(1 − p_j)),   p_j = S_j / (nm)
κ = 1 − Σ_s Σ_j x_sj(m − x_sj) / (nm(m − 1)·Σ_j p_j(1 − p_j))
EE(κ_j) = √(2/(nm(m − 1))),   EE(κ) = √(2/(nm(m − 1))·[(Σ p_j q_j)² − Σ p_j q_j(q_j − p_j)]) / Σ p_j q_j,   q_j = 1 − p_j
z = κ / EE(κ),   p = P(Z > z)
```

Dentro de un evaluador las m calificaciones son sus ensayos; entre evaluadores cuenta cada calificación de cada evaluador. Contra el estándar, cada ensayo se empareja con el estándar como dos calificaciones (m = 2) y se promedian las kappas de los T ensayos, Var = Σ Var / T². El porcentaje de muestras que coinciden lleva el intervalo de Clopper y Pearson, unilateral cuando coinciden todas o ninguna (entonces la cota inferior en 100% es α^(1/n)). Para categorías con orden, el coeficiente de concordancia de Kendall de los ensayos, con Rᵢ la suma de los rangos medios de una muestra en los J ensayos y T el Σ(t³ − t) de los empates:

```formula
W = (12 Σ Rᵢ² − 3J²n(n + 1)²) / (J²n(n² − 1) − J·T),   χ² = J(n − 1)·W,   GL = n − 1
```

y contra el estándar la tau-b de Kendall de cada ensayo, promediada en los J ensayos, con z = τ̄/EE después de mover τ̄ 2/(Jn(n − 1)) hacia 0 (sin pasarlo), su valor p unilateral, P(Z ≥ z), y EE = √(2(2n + 5)) / (3√(Jn(n − 1))). Consulta el [análisis de concordancia de atributos](learn:attribute-agreement-analysis).

## Estudio VDA 5

Cada componente se vuelve una incertidumbre estándar u: una desviación estándar tal cual, una incertidumbre expandida U como U/k, límites ±a como a/√3, una resolución RE como RE/√12. Las lecturas de un patrón x_ref agregan su desviación estándar s, una repetibilidad, y el sesgo |x̄ − x_ref|/√3. De los componentes de resolución y repetibilidad solo cuenta el mayor, entre los del sistema para u_MS y entre todos para u_MP:

```formula
u_MS = √(Σ u² de los componentes del sistema),   U_MS = k·u_MS,   Q_MS = 2·U_MS / TOL
u_MP = √(Σ u² de todos los componentes),   U_MP = k·u_MP,   Q_MP = 2·U_MP / TOL
%RE = RE / TOL,   zona de conformidad de LIE + U_MP a LSE − U_MP
```

TOL es LSE − LIE, o la tolerancia dada; k es 2 por omisión, una cobertura de cerca de 95%. El estudio pasa con Q_MS ≤ 15%, Q_MP ≤ 30% y %RE ≤ 5% salvo que se den otros límites. Consulta [el estudio VDA 5](learn:vda-5-study).

## Gráficas multi-vari y de variabilidad

Los valores se agrupan por los factores, del más externo al más interno, en celdas, una por cada combinación de niveles que tiene valores. Las familias de variación son, en cada factor, el rango de los centros de sus niveles (medias o medianas) dentro de cada nivel del factor de arriba, promediado sobre los grupos con dos niveles o más, y dentro de las celdas el rango promedio de sus valores. Con datos balanceados los componentes de varianza salen del análisis de varianza de efectos aleatorios, con todos los factores aleatorios: el efecto de cada término es la media de sus celdas menos los efectos de los términos dentro de él, y

```formula
SC_T = Σ sobre las filas de e_T²,   CM_T = SC_T / GL_T
E(CM_T) = σ²_e + Σ sobre los términos U que contienen a T de (N / celdas_U)·σ²_U
```

resuelto del término más interno hacia afuera; anidados, cada factor está dentro de los anteriores, y cruzados, cada factor e interacción es un término. Con un valor por celda, el término más profundo hace las veces del error. Una estimación por debajo de 0 se muestra como 0, y cada parte es del total de los componentes así conservados. Consulta la [gráfica multi-vari](learn:multi-vari-chart) y la [gráfica de variabilidad](learn:variability-chart).

## Gráfica de concordancia de mediciones

Cada par de lecturas x₁ y x₂ se gira sobre la línea de concordancia: u = (x₁ + x₂)/√2 a lo largo de ella y v = (x₂ − x₁)/√2 a lo ancho.

```formula
Banda que encierra todos los puntos:   Δp = máx u − mín u,   Δm = máx v − mín v
Banda de ±3 desviaciones estándar:   Δp = 6·s_u,   Δm = 6·s_v
σ_m = s_d / √2,   σ_p = √(s_ā² − σ_m²/2),   t = d̄ / (s_d / √n) con n − 1 grados de libertad
```

con d = x₂ − x₁ y ā los promedios de los pares; World Class Quality de Bhote pide un Δp/Δm de 6 o más. Consulta la [gráfica de concordancia de mediciones](learn:measurement-agreement-plot).

## Paralelogramo de tolerancia realista

La salida Y se ajusta sobre la causa X por mínimos cuadrados, ŷ = b₀ + b₁x con s con n − 2 grados de libertad, y se trazan dos rectas paralelas a ella a ± h: h = k·s, el residuo más grande en magnitud (que encierra todos los puntos), o la mitad del ancho del intervalo de predicción en x̄, t(1 − α/2, n − 2)·s·√(1 + 1/n). Con b₁ > 0

```formula
X_inf = x̄ + (LIE + h − ȳ) / b₁,   X_sup = x̄ + (LSE − h − ȳ) / b₁
```

y con b₁ < 0 los límites cambian de extremo. Cuando 2h es al menos el ancho de la especificación, ninguna X mantiene la banda adentro. Consulta el [paralelogramo de tolerancia realista](learn:realistic-tolerance-parallelogram).

## Gráfica de línea ajustada

Un polinomio de grado d = 1, 2 o 3 en x ajustado por mínimos cuadrados a las n filas donde las dos columnas tienen un número, con p = d + 1 coeficientes:

```formula
ŷ = b₀ + b₁x + … + b_d x^d,   b = (XᵀX)⁻¹Xᵀy
SCE = Σ(yᵢ − ŷᵢ)²,   SCT = Σ(yᵢ − ȳ)²,   SCR = SCT − SCE
S = √(SCE / (n − p)),   R² = SCR / SCT,   R²(ajust.) = 1 − (SCE / (n − p)) / (SCT / (n − 1))
F = (SCR / d) / (SCE / (n − p)),   GL = d y n − p
EE(bₖ) = S·√[(XᵀX)⁻¹]ₖₖ,   t = bₖ / EE(bₖ),   GL = n − p
```

El análisis de varianza secuencial agrega las potencias de una en una, y la F de cada término es lo que baja la SCE sobre el cuadrado medio del error del ajuste que completa. Con hᵢ la influencia de la fila i, la diagonal de X(XᵀX)⁻¹Xᵀ:

```formula
PRESS = Σ(eᵢ / (1 − hᵢ))²,   R²(pred.) = 1 − PRESS / SCT
rᵢ = eᵢ / (S·√(1 − hᵢ))
ŷ(x₀) ± t(1 − α/2, n − p)·S·√h₀   (la respuesta media)
ŷ(x₀) ± t(1 − α/2, n − p)·S·√(1 + h₀)   (una observación nueva),   h₀ = x₀ᵀ(XᵀX)⁻¹x₀
```

Una fila se marca R cuando |rᵢ| > 2 y X cuando hᵢ > 3p/n. StatLab resuelve el ajuste por QR de Householder en aritmética doble-doble, con x centrada y escalada por una potencia de dos, lo que reproduce los valores certificados de los conjuntos de regresión lineal de NIST con al menos 13 dígitos. Consulta la [gráfica de línea ajustada](learn:fitted-line-plot).

## Ajustar modelo de regresión

Un modelo lineal en k predictores ajustado por mínimos cuadrados a las n filas donde la respuesta, cada predictor y el peso tienen un valor. Un predictor categórico con niveles L₁…L_m entra como m − 1 columnas, indicadores (1, 0) de L₂…L_m contra L₁; los cuadrados y productos se toman de los predictores tal como se registraron, y un producto con un predictor categórico multiplica por cada una de sus columnas indicadoras. Con pesos wᵢ (W = diag(w)) y p los coeficientes que se conservan:

```formula
b = (XᵀWX)⁻¹XᵀWy,   SCE = Σwᵢ(yᵢ − ŷᵢ)²,   SCT = Σwᵢ(yᵢ − ȳ_w)²
S = √(SCE / (n − p)),   R² = 1 − SCE / SCT,   R²(ajust.) = 1 − (SCE / (n − p)) / (SCT / (n − 1))
EE(bⱼ) = S·√[(XᵀWX)⁻¹]ⱼⱼ,   t = bⱼ / EE(bⱼ),   FIVⱼ = [(XᵀWX)⁻¹]ⱼⱼ·Σwᵢ(xᵢⱼ − x̄ⱼ)²
SC ajust.(término) = SCE(sin las columnas del término) − SCE = b_Jᵀ[(XᵀWX)⁻¹]_JJ⁻¹ b_J,   F = MC ajust. / MCE
```

Una columna que, a menos de 1e-9 de su dispersión, es combinación de las columnas anteriores es un alias y se excluye. Cuando hay filas que repiten los valores de todos los predictores del modelo, los m valores distintos dividen la SCE en error puro y falta de ajuste:

```formula
SCEP = Σwᵢ(yᵢ − ȳ_valor)²,  GL = n − m;   SCFA = SCE − SCEP,  GL = m − p;   F = MC(FA) / MC(EP)
−2 ln L = n·ln(SCE / n) + n + n·ln 2π − Σ ln wᵢ
AICc = −2 ln L + 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2),   BIC = −2 ln L + (p + 1)·ln n
PRESS = Σwᵢ(eᵢ / (1 − hᵢ))²,   R²(pred.) = 1 − PRESS / SCT,   rᵢ = √wᵢ·eᵢ / (S·√(1 − hᵢ))
```

Una fila se marca R cuando |rᵢ| > 2 y X cuando hᵢ > 3p/n. StatLab resuelve el ajuste por QR de Householder en aritmética doble-doble, cada columna escalada por una potencia de dos. Consulta el [análisis de regresión](learn:regression-analysis).

La selección por pasos (el método de Efroymson) prueba cada término del modelo actual por su F ajustada y cada candidato por la F del modelo que lo incluye; cada paso quita el término con el mayor valor p cuando está por encima de α para salir, o si no agrega el candidato con el menor valor p cuando es a lo sumo α para entrar (0.15 y 0.15; la selección hacia adelante solo agrega, con 0.25, y la eliminación hacia atrás solo quita, desde todos los términos, con 0.1). Con el modelo jerárquico, un producto o cuadrado entra solo después de sus predictores y un predictor sale solo después de sus productos y cuadrados. La selección hacia adelante por AICc o BIC agrega el candidato que más baja el criterio, hasta el último paso, y se queda con el paso de menor valor. El modelo de cada paso reporta:

```formula
F(entrar) = (SSE(sin) − SSE(con)) / gl_término / MSE(con),   F(salir) = MC ajust.(término) / MSE
Cp = SSE / MSE(todos los candidatos) − n + 2p
```

Una fila con todos los predictores pero sin respuesta se puede predecir en su valor x₀ (con t el punto 1 − α/2 de la t de Student con n − p grados de libertad); queda fuera de los datos cuando x₀ᵀ(XᵀX)⁻¹x₀ es mayor que la influencia de cada fila. StatLab toma x₀ᵀ(XᵀWX)⁻¹x₀ como la suma de los cuadrados de R⁻ᵀx₀ del QR, en doble-doble, así que los predictores lejos de 0 no pierden dígitos.

```formula
ŷ₀ = x₀ᵀb,   EE(ŷ₀) = S·√(x₀ᵀ(XᵀWX)⁻¹x₀)
IC = ŷ₀ ± t·EE(ŷ₀),   IP = ŷ₀ ± t·S·√(1 + x₀ᵀ(XᵀWX)⁻¹x₀)
```

## Modelo lineal general

Una respuesta sobre factores, sus interacciones y covariables, ajustada por mínimos cuadrados como en Ajustar modelo de regresión, pero con cada factor de m niveles codificado como m − 1 columnas (1, 0, −1): la columna del nivel j es 1 en el nivel j, −1 en el último nivel y 0 en los demás, así que cada coeficiente es la desviación de un nivel respecto al promedio no ponderado de los niveles de su factor, y el del último nivel es menos la suma de los demás. Las columnas de una interacción son los productos de las columnas de sus factores, una por cada combinación de sus niveles salvo el último. Primero van las covariables, luego cada factor y luego las interacciones por tamaño.

```formula
SC ajust.(término) = SCE(sin las columnas del término) − SCE,   SC sec.(término) = SCE(términos de arriba) − SCE(con él)
F = (SC / GL) / MCE,   GL = las columnas del término que se conservan
```

Una media ajustada (de mínimos cuadrados) de los niveles de un término toma x₀ con las columnas de cada otro factor en 0, así que sus niveles cuentan igual, y cada covariable en su media; con t el punto 1 − α/2 de la t de Student con los n − p grados de libertad del error:

```formula
μ̂ = x₀ᵀb,   EE(μ̂) = S·√(x₀ᵀ(XᵀX)⁻¹x₀),   IC = μ̂ ± t·EE(μ̂)
```

Las comparaciones de Tukey de las k medias ajustadas de un factor toman la diferencia d de cada par con su propio EE(d) = S·√(dᵀ(XᵀX)⁻¹d) (Tukey-Kramer cuando los datos están desbalanceados) y el rango estudentizado Q de k medias con n − p grados de libertad; las letras de la agrupación siguen el algoritmo de Piepho:

```formula
T = d / EE(d),   p = P(Q > |T|·√2),   d ± q(1 − α; k, n − p)·EE(d)/√2
```

Las comparaciones de Dunnett toman solo las diferencias dⱼ de las medias ajustadas de un factor menos la del control, cada una cⱼᵀb con cⱼ = xⱼ − x₀, y el más grande de sus T (o |T|). Las correlaciones de las dⱼ son

```formula
ρᵢⱼ = cᵢᵀ(XᵀX)⁻¹cⱼ / √(cᵢᵀ(XᵀX)⁻¹cᵢ · cⱼᵀ(XᵀX)⁻¹cⱼ)
```

y cuando son productos ρᵢⱼ = λᵢλⱼ con cada |λᵢ| ≤ 1, la integral del método de Dunnett del ANOVA de un factor da exactamente los valores p y el valor crítico d, con el intervalo dⱼ ± d·EE(dⱼ). Una comparación es la t de Student; dos comparaciones siempre son productos (en un solo sentido, cuando ρ ≥ 0); tres lo son cuando √(ρ₁₂ρ₁₃/ρ₂₃) y las otras dos raíces así son a lo sumo 1; cualquier número lo son en un diseño balanceado sin covariables, donde toda ρ es ½, y con un solo factor. Donde las correlaciones no son productos dentro de 10⁻¹², StatLab no da la comparación con el control en vez de dar una aproximada.

Cuando una columna tiene alias (una combinación de niveles de los factores que nunca se corrió, por ejemplo) las medias ajustadas no son estimables y StatLab no da ni ellas ni sus comparaciones. Ve [modelo lineal general](learn:general-linear-model).

## Modelo de efectos mixtos

Una respuesta sobre términos fijos, codificados como en el modelo lineal general, y términos aleatorios, cada uno un conjunto de niveles cuyos efectos son sorteos normales con una varianza propia. Un término que contiene un factor aleatorio es aleatorio:

```formula
y = Xβ + Z₁u₁ + … + Z_r u_r + e,   uᵢ ~ N(0, σᵢ²I),   e ~ N(0, σ²I),   V = σ²I + Σ σᵢ²ZᵢZᵢᵀ
```

REML elige las varianzas que maximizan la verosimilitud de los n − p contrastes de los datos que no dependen de β, y ML las que maximizan la verosimilitud completa:

```formula
REML:  −2 ln L = (n − p)·ln 2π + ln|V| + ln|XᵀV⁻¹X| + (y − Xb)ᵀV⁻¹(y − Xb)
ML:    −2 ln L = n·ln 2π + ln|V| + (y − Xb)ᵀV⁻¹(y − Xb),   b = (XᵀV⁻¹X)⁻¹XᵀV⁻¹y
AICc = −2 ln L + 2dN/(N − d − 1),   BIC = −2 ln L + d·ln N
```

con d las varianzas mayores que 0 y N = n − p en REML, y d esas y los p coeficientes y N = n en ML. Una varianza cuya estimación sería negativa se pone en 0, y lo demás queda como si su término no estuviera. El error estándar de cada una de las otras sale de W, el doble de la inversa de las segundas derivadas de −2 ln L en su mínimo:

```formula
Z = σ̂ᵢ² / EE(σ̂ᵢ²),   p = 1 − Φ(Z),   IC: exp(ln σ̂ᵢ² ± z·EE(σ̂ᵢ²)/σ̂ᵢ²)
```

Un término fijo de ℓ coeficientes Lb se prueba con la F de Kenward y Roger, cuya covarianza Φ_A toma en cuenta que las varianzas son estimadas, o con la de Satterthwaite. Con Φ = (XᵀV⁻¹X)⁻¹ y una derivada Vᵢ = ZᵢZᵢᵀ (o I) por cada varianza:

```formula
Pᵢ = −XᵀV⁻¹VᵢV⁻¹X,   Qᵢⱼ = XᵀV⁻¹VᵢV⁻¹VⱼV⁻¹X,   Φ_A = Φ + 2Φ[ΣΣ Wᵢⱼ(Qᵢⱼ − PᵢΦPⱼ)]Φ
Kenward y Roger:  F = (λ/ℓ)·(Lb)ᵀ(LΦ_A Lᵀ)⁻¹(Lb),   λ y los GL del denominador de sus dos primeros momentos
Satterthwaite:    F = (1/ℓ)·(Lb)ᵀ(LΦLᵀ)⁻¹(Lb),   para un coeficiente GL = 2v²/(gᵀWg),   v = LΦLᵀ,   gᵢ = ∂v/∂σᵢ²
```

Cada coeficiente, media ajustada y diferencia toma sus propios grados de libertad 2v²/(gᵀWg), y las comparaciones de Tukey el rango estudentizado con los de cada par. Los efectos aleatorios son las mejores predicciones lineales insesgadas, y los ajustes que se muestran los condicionales:

```formula
ûᵢ = σ̂ᵢ²ZᵢᵀV⁻¹(y − Xb),   ajuste = Xb + Σ Zᵢûᵢ,   S = σ̂,   R² = 1 − Σ(y − ajuste)² / Σ(y − ȳ)²
```

Ve [modelo de efectos mixtos](learn:mixed-effects-model).

## Mejores subconjuntos

Cada subconjunto de los k predictores libres, 2ᵏ − 1 en total, cada uno con los predictores elegidos para todos los modelos, se ajusta por mínimos cuadrados a las n filas donde todos los valores están presentes; para cada cantidad de predictores libres se conservan los modelos de menor SSE, los empates en el orden en que se toman los subconjuntos. Con p los coeficientes del modelo (la constante entre ellos) y MSE(completo) el cuadrado medio del error del modelo con todos los predictores:

```formula
R² = 1 − SSE / SST,   R²(ajust.) = 1 − (SSE / (n − p)) / (SST / (n − 1)),   R²(pred.) = 1 − PRESS / SST
Cp = SSEₚ / MSE(completo) − n + 2p,   S = √(SSE / (n − p))
```

AICc y BIC son los de Ajustar modelo de regresión. StatLab ordena los subconjuntos por su SSE a partir de los productos cruzados centrados, factorizados como LDLᵀ en aritmética doble-doble (una columna que a menos de 1e-9 de su dispersión es combinación de las anteriores se deja fuera), y vuelve a ajustar cada modelo conservado por QR de Householder. Ver [regresión de mejores subconjuntos](learn:best-subsets).

## Regresión logística binaria y de Poisson

Ambas ajustan un modelo lineal generalizado por máxima verosimilitud: un enlace g hace de la media una combinación lineal de los predictores, codificados como en Ajustar modelo de regresión. Para eventos de mᵢ ensayos (uno por fila: mᵢ = 1) con probabilidad πᵢ, el enlace es el logit, el normit o el gompit; para conteos con media μᵢ sobre una exposición tᵢ, el logaritmo:

```formula
logit: ln(π / (1 − π)) = Xβ,   normit: Φ⁻¹(π) = Xβ,   gompit: ln(−ln(1 − π)) = Xβ
Poisson: ln μ = ln t + Xβ
```

El método de puntajes de Fisher vuelve a ajustar mínimos cuadrados ponderados hasta que ningún coeficiente se mueve más de 10⁻¹² de su error estándar, con pesos wᵢ = mᵢ(dπ/dη)² / (π(1 − π)) o μᵢ. La devianza compara el ajuste con el modelo saturado, y las pruebas y los criterios se siguen de ella y de ln L, que conserva los coeficientes binomiales (ln yᵢ! para conteos):

```formula
D = 2 Σ [yᵢ ln(yᵢ / ŷᵢ) + (mᵢ − yᵢ) ln((mᵢ − yᵢ) / (mᵢ − ŷᵢ))]   (conteos: 2 Σ [yᵢ ln(yᵢ / μ̂ᵢ) − (yᵢ − μ̂ᵢ)])
R²(devianza) = 1 − D / D₀,   χ² RV(término) = D(sin él) − D,   z = b / EE(b),   EE(b) = √[(XᵀWX)⁻¹]ⱼⱼ
AIC = −2 ln L + 2p,   AICc = AIC + 2p(p + 1) / (n − p − 1),   BIC = −2 ln L + p ln n
razón de probabilidades o de tasas = exp(b),   intervalo = exp(b ± z₁₋α/₂ EE(b))
```

Las pruebas de bondad de ajuste toman los k patrones de covariables (filas con el mismo valor de cada predictor): la devianza y la χ² de Pearson = Σ(yᵢ − ŷᵢ)²/V̂ᵢ con k − p grados de libertad, y para eventos la prueba de Hosmer y Lemeshow sobre unos diez grupos de los patrones ordenados por probabilidad ajustada, con g − 2. El área bajo la curva ROC es la parte de los pares de evento y no evento que las probabilidades ajustadas ordenan bien, contando los empates como medio. Un patrón se marca R cuando su residuo de devianza estandarizado está más allá de ±2 y X cuando su influencia es mayor que 3p/k. Una fila con todos los predictores pero sin respuesta se predice en la escala del enlace y se devuelve, así que su intervalo queda dentro del rango de la media:

```formula
η₀ = x₀ᵀb (+ ln t₀),   EE(η₀) = √(x₀ᵀ(XᵀWX)⁻¹x₀),   ajuste = g⁻¹(η₀),   EE(ajuste) = |dμ/dη|·EE(η₀)
intervalo = g⁻¹(η₀ ± z₁₋α/₂ EE(η₀))
```

StatLab resuelve cada paso por QR de Householder en aritmética doble-doble y rechaza datos cuyos predictores separan los resultados. Ve [regresión logística binaria](learn:binary-logistic-regression) y [regresión de Poisson](learn:poisson-regression).

## Regresión logística ordinal y nominal

Para una respuesta de K categorías, con nⱼₖ observaciones de la categoría k en la combinación de valores j y mⱼ en total. El modelo ordinal le da a cada probabilidad acumulada una constante propia y un solo juego de pendientes, por el enlace g logit, normit o gompit; el modelo nominal le da a cada categoría, menos el evento de referencia r, una ecuación propia:

```formula
ordinal: g(P(Y ≤ k)) = θₖ + xᵀβ,  k = 1, …, K − 1
nominal: ln(P(Y = k) / P(Y = r)) = θₖ + xᵀβₖ,  k ≠ r
```

Una β positiva hace más probables las primeras categorías, como la escribe el software de calidad habitual; los programas que escriben θₖ − xᵀβ dan −β. Los predictores se codifican como en Ajustar modelo de regresión. StatLab maximiza ln L por el método de Newton sobre su gradiente y su hessiano exactos, partiendo cada paso a la mitad mientras se pase, y toma los errores estándar de la información esperada (de Fisher) V⁻¹:

```formula
ln L = Σⱼₖ nⱼₖ ln πⱼₖ,   z = b / EE(b),   χ² de Wald(término) = b′V⁻¹b,   G(término) = 2[ln L − ln L(sin él)]
R²(McFadden) = 1 − ln L / ln L₀,   AIC = −2 ln L + 2p,   AICc = AIC + 2p(p + 1) / (n − p − 1),   BIC = −2 ln L + p ln n
razón de probabilidades = exp(b),   intervalo = exp(b ± z₁₋α/₂ EE(b))
```

En las J combinaciones de valores con observaciones y con J(K − 1) − p grados de libertad, las pruebas de bondad de ajuste son:

```formula
χ² de Pearson = Σⱼₖ (nⱼₖ − mⱼπ̂ⱼₖ)² / (mⱼπ̂ⱼₖ),   devianza = 2 Σⱼₖ nⱼₖ ln(nⱼₖ / (mⱼπ̂ⱼₖ))
```

Los momios proporcionales se prueban con la prueba de puntajes de una sola β para todos los cortes contra una para cada uno (Peterson y Harrell, 1990), χ² = U′I⁻¹U con (K − 2) veces las pendientes. De los pares de observaciones en categorías distintas, los concordantes (n_c) son los que sus predictores lineales ajustados ordenan como salieron, los discordantes (n_d) al revés, y los demás (n_t) empatan; N son todas las observaciones:

```formula
D de Somers = (n_c − n_d) / (n_c + n_d + n_t),   gamma = (n_c − n_d) / (n_c + n_d),   tau-a = (n_c − n_d) / (N(N − 1) / 2)
```

Una fila que se predice recibe la probabilidad de cada categoría con su error estándar por el método delta y un intervalo en el logit de esa probabilidad: logit(π̂) ± z₁₋α/₂ EE(π̂) / (π̂(1 − π̂)), devuelto. Antes de reportar un ajuste StatLab demuestra que existe uno finito (Albert y Anderson, 1984), y rechaza los datos cuyos predictores separan las categorías. Ve [regresión logística ordinal](learn:ordinal-logistic-regression) y [regresión logística nominal](learn:nominal-logistic-regression).

## Regresión no lineal

La respuesta es Y = f(x, θ) + error, con f una curva de la lista o tu propia fórmula, ajustada por mínimos cuadrados sobre los p parámetros que no están fijos, dentro de los límites que se den:

```formula
SCE(θ) = Σ (yᵢ − f(xᵢ, θ))²,   J = ∂f(xᵢ, θ)/∂θⱼ
Gauss–Newton: θ ← θ + λ(JᵀJ)⁻¹Jᵀe,   λ a la mitad mientras la SCE no baje
Levenberg–Marquardt: θ ← θ + (JᵀJ + λD)⁻¹Jᵀe,   D la diagonal de JᵀJ
S = √(SCE/(n − p)),   EE(θ̂ⱼ) = S·√[(JᵀJ)⁻¹]ⱼⱼ,   Wald: θ̂ⱼ ± t₁₋α/₂ EE(θ̂ⱼ) con n − p grados de libertad
intervalo de verosimilitud perfilada: todo θⱼ cuya SCE mínima, con los demás ajustados de nuevo, es a lo más SCE + t²₁₋α/₂ S²
```

Las derivadas son exactas, escritas a partir de la fórmula. En una condición x₀ con derivadas v₀ y h₀ = v₀ᵀ(JᵀJ)⁻¹v₀, el intervalo de confianza es f(x₀, θ̂) ± t·S·√h₀ y el de predicción f(x₀, θ̂) ± t·S·√(1 + h₀). Cuando se repiten condiciones, la SCE se divide en error puro, la dispersión dentro de ellas, y falta de ajuste, probada con la F de sus cuadrados medios. La búsqueda termina con el método de Newton en aritmética de doble-doble, y un ajuste se acepta solo donde el gradiente de la SCE es 0 salvo redondeo y sus segundas derivadas son definidas positivas. Consulta [regresión no lineal](learn:nonlinear-regression).

## Regresión ortogonal

Y y X se leen las dos con error, con δ = σ²(error de Y)/σ²(error de X) dada o estimada con lecturas repetidas (la varianza de cada instrumento combinada dentro de las piezas). Con s²x, s²y y sxy las varianzas y la covarianza muestrales:

```formula
pendiente b₁ = [s²y − δs²x + √((s²y − δs²x)² + 4δs²xy)] / (2sxy),   constante b₀ = ȳ − b₁x̄
error de X: σ²ᵤ = [s²y + δs²x − √((s²y − δs²x)² + 4δs²xy)] / (2δ),   error de Y: δσ²ᵤ,   X verdadera: σ²ₓ = s²x − σ²ᵤ
s²ᵥ = (n − 1)(δ + b₁²)σ²ᵤ / (n − 2)
V(b₁) = [σ²ₓs²ᵥ + σ²ᵤs²ᵥ − b₁²σ⁴ᵤ] / ((n − 1)σ⁴ₓ),   V(b₀) = s²ᵥ/n + x̄²V(b₁)
b ± t₁₋α/₂,ₙ₋₂√V(b),   t = b₁/√V(b₁),   (b₁ − 1)/√V(b₁),   (b₀ − 0)/√V(b₀)
recta en x: b₀ + b₁x ± t₁₋α/₂,ₙ₋₂√(s²ᵥ/n + (x − x̄)²V(b₁))
jackknife: EE = √((n − 1)/n · Σ (b₍ᵢ₎ − b̄₍·₎)²),   b ± t₁₋α/₂,ₙ₋₂ EE
```

b₍ᵢ₎ es la estimación sin la pieza i. Con kx y ky lecturas por pieza, la recta se ajusta a los promedios, cuyos errores tienen la razón δkx/ky. El residuo estandarizado de una pieza es (y − b₀ − b₁x)/√((δ + b₁²)σ²ᵤ). Consulta [regresión ortogonal](learn:orthogonal-regression).

## Mínimos cuadrados parciales

X contiene los predictores (uno categórico como columnas de 1 y 0) y Y las respuestas, cada columna centrada y dividida entre su desviación estándar. Para cada componente, por turno:

```formula
pesos w: la dirección, de longitud 1, con el mayor |Yᵀ(Xw)|   (una respuesta: w = Xᵀy/‖Xᵀy‖)
puntuaciones t = Xw,   cargas p = Xᵀt/tᵀt,   q = Yᵀt/tᵀt,   y siguen X − tpᵀ y Y − tqᵀ
coeficientes estandarizados B = W(PᵀW)⁻¹Qᵀ,   sin estandarizar bⱼ = Bⱼ·s(y)/s(xⱼ),   b₀ = ȳ − Σ bⱼx̄ⱼ
s = √(SCE/(n − m − 1)),   F = (SCR/m)/s²,   influencia h = 1/n + Σ t²/tᵀt
PRESS = Σ (y − ŷ sin su parte)²,   R²(pred) = 1 − PRESS/SCT,   error típico = √(PRESS/n)
VIPⱼ = √(k·Σₐ SCₐwₐⱼ² / Σₐ SCₐ),   SCₐ = qₐ²·tₐᵀtₐ
fila nueva: ŷ ± t₁₋α/₂,ₙ₋ₘ₋₁·s√h para la media,   s√(1 + h) para un valor
```

m es el número de componentes, k el de columnas predictoras, y SCₐ se suma sobre las respuestas. El número de componentes es el de la mayor R²(pred), promediada sobre las respuestas. Consulta [mínimos cuadrados parciales](learn:partial-least-squares).

## Optimizador de respuesta

Cada respuesta se ajusta por mínimos cuadrados con el modelo elegido, con cada predictor continuo codificado como u = (x − m)/h sobre su rango en los datos (m su punto medio, h la mitad de su ancho) y cada categórico con indicadores (1, 0), así que en cada combinación de niveles un modelo es una cuadrática ŷ = c + bᵀu + uᵀQu. Cada ajuste se puntúa con la deseabilidad de Derringer y Suich entre sus límites L y U y su objetivo T, con r su peso, y las puntuaciones se combinan con las importancias wᵢ:

```formula
maximizar: d = ((ŷ − L) / (T − L))ʳ  para L ≤ ŷ ≤ T  (0 bajo L, 1 sobre T)
minimizar: d = ((U − ŷ) / (U − T))ʳ  para T ≤ ŷ ≤ U  (1 bajo T, 0 sobre U)
objetivo:  el lado creciente bajo T, el decreciente sobre él
D = (Π dᵢ^wᵢ)^(1 / Σ wᵢ)
```

La búsqueda cubre el rango de los datos de cada predictor continuo y cada combinación de los niveles categóricos: D en una rejilla, el símplex de Nelder y Mead desde los mejores puntos de la rejilla, y luego el método de Newton sobre las condiciones de Karush-Kuhn-Tucker de Σ wᵢ ln dᵢ, con las respuestas que alcanzan su objetivo y los predictores en un extremo de su rango fijos ahí; cuando esas condiciones se resuelven exactamente y ningún otro arranque llega a una D tan alta, el punto es el único óptimo. Cuando ningún punto de la rejilla da a cada respuesta alguna deseabilidad, la búsqueda sube el menor margen, el mínimo sobre las respuestas de (ŷᵢ − Lᵢ)/(Tᵢ − Lᵢ) o (Uᵢ − ŷᵢ)/(Uᵢ − Tᵢ), para hallar un valor dentro de todos los límites que la rejilla saltó; cuando no halla ninguno, se maximiza en su lugar la media de las dᵢ ponderada por la importancia. En la solución x₀ cada ajuste viene con sus intervalos:

```formula
EE del ajuste = S·√h₀,   h₀ = x₀ᵀ(XᵀX)⁻¹x₀
intervalo de confianza = ajuste ± t₁₋α/₂ EE del ajuste,   intervalo de predicción = ajuste ± t₁₋α/₂ S·√(1 + h₀)
```

StatLab resuelve cada mínimo cuadrado por QR de Householder en aritmética doble-doble. Consulta [el optimizador de respuesta](learn:response-optimizer).

## Analizar diseño factorial

Cada factor se codifica −1 en su nivel bajo y +1 en el alto (0 en un punto central); con los niveles planeados dados, una corrida que no quedó en ellos se codifica como se corrió, x_codificado = (2x − bajo − alto) / (alto − bajo). El modelo, la constante, los bloques codificados (1, 0, −1), cada término hasta el orden elegido como producto de los códigos de sus factores y un indicador de los puntos centrales para la curvatura, se ajusta por mínimos cuadrados. Un término cuya columna es combinación de las anteriores tiene alias y se deja fuera, nombrado con aquello con lo que tiene alias. El efecto de cada término es el doble de su coeficiente, el cambio del nivel bajo al alto:

```formula
efecto = 2b,   EE efecto = 2·S·√cⱼⱼ,   t = b / EE coef,   cⱼⱼ la diagonal del término en (XᵀX)⁻¹
SC(término) = b̂ᵀV⁻¹b̂ sobre el bloque V de sus columnas en (XᵀX)⁻¹,   F = CM(término) / CM(error)
curvatura = media(puntos centrales) − media(corridas de esquina)
```

Cuando hay corridas que repiten un ajuste, el error se divide en error puro y falta de ajuste. Sin corridas que sobren para el error, los efectos se juzgan por el pseudo error estándar de Lenth, sobre m efectos:

```formula
s₀ = 1.5 · mediana |eᵢ|,   PSE = 1.5 · mediana { |eᵢ| : |eᵢ| < 2.5 s₀ }
ME = t₁₋α/₂, m/3 · PSE,   SME = t_γ, m/3 · PSE,   γ = (1 + (1 − α)^(1/m)) / 2
```

El diagrama de Pareto dibuja |efecto| (o |t| cuando hay error) contra el margen; las gráficas normal y seminormal dibujan cada efecto contra Φ⁻¹((i − 0.5)/m) y Φ⁻¹(0.5 + 0.5(i − 0.5)/m). La ecuación en unidades sin codificar sustituye (x − m)/h por cada factor numérico. StatLab resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble. Ve [las gráficas de efectos](learn:effects-plots) y [los diseños factoriales](learn:factorial-design).

## Analizar respuesta binaria

Un diseño factorial cuya respuesta es un evento (una pieza pasa o falla, una soldadura aguanta o se rompe), uno por fila o como eventos de los ensayos de cada corrida. El diseño se codifica como en Analizar diseño factorial (también los niveles planeados y las corridas fuera de su ajuste) y cada término, un producto de los códigos de sus factores, los bloques (1, 0, −1) y el indicador de los puntos centrales se ajustan como en la regresión logística binaria, por máxima verosimilitud con el enlace logit, normit o gompit:

```formula
g(πᵢ) = b₀ + Σ bloques + Σ bⱼ xⱼ,   efecto = 2b (en la escala del enlace),   z = b / EE(b),   EE(b) = √[(XᵀWX)⁻¹]ⱼⱼ
razón de probabilidades (logit, un factor en ninguna interacción ajustada) = e^(2b),   intervalo e^(2(b ± z₁₋α/₂·EE(b)))
desviación ajustada(término) = D(sin él) − D,   p = P(χ²_gl > desviación ajustada)
```

Las gráficas de efectos dibujan cada z contra z₁₋α/₂; las pruebas de desviación y de Pearson, la R² de desviación, AIC, AICc, BIC y el área ROC son las de la regresión logística binaria. Los términos que separan los eventos de los no eventos (un nivel con solo eventos, o con ninguno) no dejan un ajuste finito, y los datos se rechazan. Ve [la regresión logística binaria](learn:binary-logistic-regression) y [los diseños factoriales](learn:factorial-design).

## Analizar diseño de cribado

Los factores se codifican como en Analizar diseño factorial (−1, 0 y +1 en el nivel bajo, el punto medio y el alto). Los candidatos son los efectos principales y, según se pida, los cuadrados de los factores corridos en su punto medio y las interacciones de dos factores; la constante y los bloques están en todos los modelos. Los términos se eligen como en Ajustar modelo de regresión, hacia adelante por AICc si no se pide otro método, y por defecto con herencia: un cuadrado o una interacción entra solo después de sus efectos principales.

```formula
AICc = n ln(SCE/n) + n + n ln 2π + 2q + 2q(q + 1)/(n − q − 1),   q = coeficientes + 1 (por σ)
se conserva: el paso de menor AICc, o la constante y los bloques solos si ningún paso es menor
```

La eliminación hacia atrás parte de los términos que se pueden estimar juntos, dejando fuera cada uno que sea combinación de los anteriores. El modelo conservado se ajusta y se juzga como en Analizar diseño factorial, un cuadrado solo con su coeficiente, porque no tiene cambio de bajo a alto:

```formula
efecto = 2b (no para un cuadrado),   t = b / EE coef,   SC(término) = b̂ᵀV⁻¹b̂
parecido de un término = el efecto que quedó fuera con la mayor |r| entre las dos columnas, cuando |r| ≥ 0.2
```

Un diseño de cribado definitivo es una matriz de conferencia C (C′C = (m − 1)I, por la construcción de Paley), su imagen −C y corridas centrales. Ve [los diseños de cribado definitivo](learn:definitive-screening-design) y [los diseños de cribado](learn:screening-design).

## Analizar diseño de parcelas divididas

Un término no cambia dentro de ninguna parcela completa, o suma 0 dentro de cada una: los primeros son de las parcelas completas (los bloques, los factores difíciles de cambiar, sus interacciones y lo que tenga alias con ellos), los segundos de las subparcelas. Los datos desbalanceados, en los que algún término no hace ninguna de las dos cosas, se rechazan. Con w parcelas completas de m corridas, Ȳ la media de una parcela completa y los términos de cada estrato ajustados por mínimos cuadrados por separado:

```formula
SC(error de parcela completa) = m·Σ(Ȳᵢ − ajuste)²,   gl = w − 1 − los gl de sus términos
SC(error de subparcela) = SCE con todos los términos − SC(error de parcela completa),   gl = w(m − 1) − los gl de sus términos
F = CM(término) / CM(error de su propio estrato)
```

El efecto de un factor o interacción de dos niveles es el doble de su coeficiente, con el error de su propio estrato en su error estándar:

```formula
EE efecto = 2·√(CM(error propio) / n),   t = efecto / EE efecto
σ̂² = CM(error de subparcela),   σ̂²_PC = máx(0, (CM(error de parcela completa) − CM(error de subparcela)) / m)
R² = 1 − (SC de los dos errores) / SC(total),   R²(PC) = 1 − SC(error de parcela completa) / (SC entre parcelas completas − SC(bloques)),   R²(SP) = 1 − SC(error de subparcela) / SC dentro de ellas
```

Cuando a un estrato no le queda error, sus efectos se juzgan entre sí por el pseudo error estándar de Lenth, si hay tres o más. Cada estrato tiene su propia gráfica normal, seminormal y de Pareto. Las interacciones de las réplicas con las subparcelas son parte del error de subparcela. Ve [los diseños de parcelas divididas](learn:split-plot-design).

## Analizar diseño de superficie de respuesta

Cada factor se codifica (x − m)/h, m el punto medio y h la mitad de la distancia entre los niveles codificados ±1: un factor con cinco valores repartidos por igual alrededor del central (−α, −1, 0, +1, +α de un diseño central compuesto) toma su segundo y cuarto valores como ±1, cualquier otro su menor y su mayor. El modelo, la constante, los bloques codificados (1, 0, −1), los términos lineales, los cuadrados y las interacciones de dos factores según el modelo elegido, se ajusta por mínimos cuadrados; un término cuya columna es combinación de las anteriores tiene alias y se deja fuera.

```formula
y = b₀ + Σ bᵢxᵢ + Σ bᵢᵢxᵢ² + Σᵢ<ⱼ bᵢⱼxᵢxⱼ + ε
EE coef = S·√cⱼⱼ,   t = b / EE coef,   FIVⱼ = cⱼⱼ·Σ(xᵢⱼ − x̄ⱼ)²,   cⱼⱼ la diagonal de (XᵀX)⁻¹
SC(grupo o término) = b̂ᵀV⁻¹b̂ sobre el bloque V de sus columnas en (XᵀX)⁻¹,   F = CM / CM(error)
```

Cuando hay corridas que repiten un ajuste (en el mismo bloque), el error se divide en error puro y falta de ajuste. Con cada término lineal y cada cuadrado en el modelo, el punto estacionario resuelve las ecuaciones del gradiente:

```formula
x_s = −½ B⁻¹b,   ŷ_s = b₀ + ½ x_sᵀb
B = los coeficientes de los cuadrados en su diagonal, la mitad de los de las interacciones fuera de ella
```

Los valores propios de B dicen qué es el punto: todos menores que 0 un máximo, todos mayores que 0 un mínimo, signos mezclados una silla. La ecuación en unidades sin codificar sustituye (x − m)/h por cada factor. StatLab resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble y los valores propios de B por las rotaciones de Jacobi. Ve [los diseños de superficie de respuesta](learn:response-surface-design).

## Analizar diseño de mezclas

Las cantidades de cada corrida se dividen entre el total de esa corrida, así que las proporciones x₁ … x_q suman 1 (todas las corridas deben tener casi el mismo total). Con pseudocomponentes, a cada componente se le quita su proporción mínima en las corridas, Lᵢ, y el resto se reescala, de modo que siguen sumando 1. Los polinomios de Scheffé no tienen constante, pues los términos lineales la contienen:

```formula
zᵢ = (xᵢ − Lᵢ) / (1 − ΣL)   (pseudocomponentes; si no, zᵢ = xᵢ)
y = Σ bᵢzᵢ + Σᵢ<ⱼ bᵢⱼzᵢzⱼ + Σᵢ<ⱼ δᵢⱼzᵢzⱼ(zᵢ − zⱼ) + Σᵢ<ⱼ<ₖ bᵢⱼₖzᵢzⱼzₖ + ε
```

El modelo lineal se queda con la primera suma, el cuadrático con las dos primeras, el cúbico especial agrega la última y el cúbico completo las cuatro; los bloques entran codificados (1, 0, −1). Cada bᵢ es la respuesta ajustada del componente puro (o de la esquina de la región de los pseudocomponentes), y bᵢⱼ/4 es cuánto se aleja la mezcla a partes iguales de i y j de la línea recta entre ellos. Los términos lineales se prueban por si sus coeficientes son todos iguales, con el error que gana el ajuste cuando una constante toma su lugar; cada grupo y término de mezcla por su suma de cuadrados ajustada:

```formula
SC(lineal) = SCE(constante y los demás términos) − SCE,   con (q − 1) grados de libertad
SC(grupo o término) = b̂ᵀV⁻¹b̂ sobre el bloque V de sus columnas en (XᵀX)⁻¹,   F = CM / CM(error)
SC(regresión) = Σ(y − ȳ)² − SCE,   R² = 1 − SCE / Σ(y − ȳ)²
```

La traza de respuesta de Cox parte de s, el promedio de las mezclas distintas corridas, y mueve un componente mientras los demás conservan sus razones: xᵢ = sᵢ + Δ y xⱼ = sⱼ − Δ·sⱼ/(1 − sᵢ), sobre los Δ que mantienen cada componente dentro de las proporciones corridas. StatLab resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble. Ve [los diseños de mezclas](learn:mixture-design).

## Analizar diseño de Taguchi

Cada corrida tiene un valor yᵢ por cada una de sus n condiciones de ruido (las columnas de respuesta). Su razón señal/ruido, en decibeles, sigue la meta; una razón más alta siempre es mejor:

```formula
Más grande es mejor:   S/R = −10 log₁₀( Σ (1/yᵢ²) / n )
Más pequeño es mejor:  S/R = −10 log₁₀( Σ yᵢ² / n )
Nominal es mejor:      S/R = 10 log₁₀( ȳ² / s² )
Nominal por dispersión: S/R = −10 log₁₀( s² )
```

Una corrida no tiene razón donde no se puede calcular (un valor de 0 para más grande es mejor, sin dispersión, o una media de 0 para nominal es mejor). Cada tabla de respuesta promedia las razones, las medias o las desviaciones estándar de las corridas en cada nivel de cada factor; el delta de un factor es su mayor promedio de nivel menos el menor, y su rango ordena los deltas. El modelo lineal de las razones (y de las medias) codifica cada factor contra su último nivel, 1 en un nivel, −1 en el último y 0 en los demás, y se ajusta por mínimos cuadrados; la suma de cuadrados secuencial de cada factor es lo que sus columnas agregan después de las anteriores, y la ajustada lo que agregan después de todas las demás:

```formula
F = (SC / gl) / CM(error),   S = √CM(error),   R² = 1 − SCE / Σ(S/R − media S/R)²
mejor nivel = el nivel con la razón promedio más alta
predicción = T̄ + Σ (Ā_mejor − T̄),   T̄ el promedio general de las corridas
```

Con tantos coeficientes como corridas no queda error y el modelo no da pruebas. La predicción suma las ganancias de los factores, así que solo vale cuando no interactúan. StatLab calcula las sumas de cada corrida redondeadas correctamente, con los valores escalados por el menor o el mayor de ellos para que ninguno se desborde, y resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble. Consulta [diseños de Taguchi](learn:taguchi-design).

## MANOVA

p respuestas Y (n × p) sobre factores codificados (1, 0, −1), sus interacciones y covariables, ajustadas como en el modelo lineal general con el mismo diseño X de rango r. E contiene las sumas de cuadrados y productos cruzados del error, con ν = n − r grados de libertad, y la H de un término, con q grados de libertad, lo que gana E cuando se quitan las columnas del término (ajustada, tipo III):

```formula
E = (Y − XB)ᵀ(Y − XB),   H = E(sin el término) − E,   E⁻¹H·a = λ·a,   λ₁ ≥ λ₂ ≥ … ≥ λₛ
s = mín(p, q),   m = (|p − q| − 1)/2,   n = (ν − p − 1)/2
```

Los cuatro criterios y sus estadísticos F:

```formula
Wilks:             Λ = Π 1/(1 + λᵢ),   F = (1 − Λ^(1/t))/Λ^(1/t) · (rt − 2u)/(pq)   con pq y rt − 2u
                   r = ν − (p − q + 1)/2,   u = (pq − 2)/4,   t = √((p²q² − 4)/(p² + q² − 5)), 1 cuando p² + q² ≤ 5
Lawley-Hotelling:  U = Σλᵢ,   F = 2(sn + 1)U/(s²(2m + s + 1))   con s(2m + s + 1) y 2(sn + 1)
Pillai:            V = Σλᵢ/(1 + λᵢ),   F = (2n + s + 1)V/((2m + s + 1)(s − V))   con s(2m + s + 1) y s(2n + s + 1)
Roy:               λ₁,   F = λ₁(ν − d + q)/d   con d = máx(p, q) y ν − d + q, una cota superior
```

La F de Rao para la Λ de Wilks es exacta cuando s ≤ 2; las otras tres, solo cuando s = 1. Cada vector propio se escala para que aᵀ(E/ν)a = 1, y sus coeficientes estandarizados son aⱼ·√(eⱼⱼ/ν). Las correlaciones parciales del error son eᵢⱼ/√(eᵢᵢ·eⱼⱼ). Dos niveles de un factor, con d la diferencia de sus medias ajustadas y h = cᵀ(XᵀX)⁻¹c la del diseño:

```formula
T² = dᵀ(E/ν)⁻¹d / h,   F = T²·(ν − p + 1)/(pν)   con p y ν − p + 1
```

con los valores p multiplicados por el número de pares del factor (Bonferroni). Consulta [MANOVA](learn:manova).

## Análisis factorial

El modelo Σ = ΛΛᵀ + Ψ para la matriz de correlación R (o la de covarianza S) de p variables, con m factores comunes, Λ las cargas p × m y Ψ la diagonal de varianzas específicas. La comunalidad de la variable i es hᵢ² = Σⱼ λᵢⱼ².

Por componentes principales, con λⱼ y eⱼ los valores propios y los vectores propios unitarios de la matriz:

```formula
Λ = [√λ₁·e₁  √λ₂·e₂  …  √λₘ·eₘ],   ψᵢ = 1 − hᵢ²
```

Por máxima verosimilitud, Λ y Ψ minimizan

```formula
F = ln|Σ| + tr(Σ⁻¹R) − ln|R| − p
```

Para una Ψ dada las mejores cargas son Ψ^½Ωₘ(Θₘ − I)^½, con θ₁ ≥ … ≥ θₚ y ω los valores y vectores propios de Ψ^(−½)RΨ^(−½), lo que deja F = Σ(θⱼ − ln θⱼ − 1) sobre j > m, que se minimiza sobre ln ψ con el método de Newton. Una ψ que llega a 0 se deja ahí (un caso Heywood). Con la matriz de covarianza, cada carga es la de la matriz de correlación por la desviación estándar de su variable. La prueba de Bartlett de que m factores bastan:

```formula
χ² = (n − 1 − (2p + 4m + 5)/6)·F,   GL = ((p − m)² − p − m)/2
```

Una rotación ortogonal B = ΛT maximiza el criterio orthomax, con γ = 1 para varimax, 0 para quartimax y m/2 para equimax:

```formula
Q = Σⱼ [ Σᵢ bᵢⱼ⁴ − (γ/p)·(Σᵢ bᵢⱼ²)² ]
```

sobre las filas divididas entre hᵢ cuando se pide la normalización de Kaiser (la T hallada se aplica después a Λ misma). La varianza que explica el factor j es Σᵢ bᵢⱼ², y su parte es eso entre p (o entre la traza de S). Los coeficientes de las puntuaciones son C = R⁻¹B, que para componentes principales equivalen a Λ(ΛᵀΛ)⁻¹T, y las puntuaciones de una fila son sus valores estandarizados (desviaciones de las medias con S) por C. Consulta [análisis factorial](learn:factor-analysis).

## Árbol de decisión

Un nodo t con filas de pesos wᵢ, en total w. Para clases, una fila de la clase k pesa πₖ·N/Nₖ (1 cuando las probabilidades son las partes de las propias filas), y pₖ es la parte de la clase en el peso del nodo; para números, cada fila pesa 1. La impureza, y la pregunta que más la baja, entre cada umbral y cada conjunto de niveles:

```formula
clases:  i(t) = w·Σₖ pₖ(1 − pₖ)        números:  i(t) = Σᵢ (yᵢ − ȳₜ)²
ganancia = i(t) − i(izquierda) − i(derecha)
```

Un umbral es el punto medio entre dos valores vecinos. Con dos clases, o con números, los niveles de una categoría se cortan en el orden de sus partes o medias, que incluye el mejor conjunto de todos; con tres clases o más, se prueba cada conjunto de hasta 10 niveles. Un valor faltante va al lado que más gana.

La poda quita la rama que menos ahorra por cada hoja que agrega, un precio α tras otro, con R(t) la parte ponderada de las filas que la predicción del propio nodo falla (clases) o su suma de cuadrados sobre el total (números):

```formula
g(t) = [R(t) − R(hojas bajo t)] / (hojas bajo t − 1),   α = mín g(t)
```

El árbol de tamaño k es óptimo para α desde αₖ hasta αₖ₊₁. Su error se juzga en cada parte con un árbol crecido sin ella y podado en √(αₖ·αₖ₊₁), con Lᵢ la pérdida de cada fila (su peso si falla, o su error al cuadrado sobre el de adivinar la media):

```formula
error = Σ Lᵢ / Σ wᵢ,   EE según la dispersión de las pérdidas de las filas
regla de un error estándar: el árbol más pequeño con error ≤ menor error + su EE
```

El EE se toma entre grupos completos cuando las partes son de grupos. Lo que juzga el árbol se calcula sin las filas que eligieron su tamaño: con la parte f fuera, el tamaño se elige por la misma regla con las demás, apartando cada una por turno, y ese árbol predice la parte f (validación cruzada anidada; con filas apartadas, las partes de las demás eligen el tamaño y las apartadas juzgan). Con Lᵢ⁰ la pérdida de la respuesta de la raíz en la misma fila:

```formula
ganancia = (1/n)·Σᵢ (Lᵢ⁰ − Lᵢ),   EE según la dispersión de las diferencias de las filas (o de los grupos)
más que azar: ganancia > 2·EE
```

La importancia de un predictor es la ganancia de todas sus preguntas sobre la de todas las preguntas. Consulta [árbol de decisión](learn:decision-tree).

## Bosque aleatorio

B árboles, cada uno crecido con n filas sacadas con reemplazo de las n que hay (grupos completos cuando las filas van juntas). En cada nodo se sortean m predictores entre los que aún varían en él y se hace la mejor pregunta sobre cualquiera de ellos, por la misma impureza del [árbol de decisión](learn:decision-tree); los árboles no se podan. La respuesta del bosque para una fila x es la media de las de sus árboles, la media de un número o la parte p_bk de cada clase en la hoja a la que llega x:

```formula
ŷ(x) = (1/B)·Σ_b t_b(x)        p_k(x) = (1/B)·Σ_b p_bk(x),  la clase con la mayor
m = ⌊p/3⌋ para un número, ⌊√p⌋ para clases, al menos 1;   hoja mínima 5 y 1
```

Fuera de la muestra, una fila la predicen los árboles cuya muestra la dejó fuera, cerca de una parte (1 − 1/n)ⁿ ≈ 0.368 de ellos, y el error es el de esas predicciones:

```formula
R² = 1 − Σ (yᵢ − ŷᵢ)² / Σ (yᵢ − ȳ)²       RMSE = √(Σ (yᵢ − ŷᵢ)²/n)       MAE = Σ |yᵢ − ŷᵢ|/n
pérdida logarítmica = −(1/n)·Σ ln p_propia(xᵢ),  una probabilidad de 0 se toma como 1/(2n)
```

Importancia: en cada árbol, los valores del predictor j se barajan entre las filas fuera de su muestra, y la respuesta fuera de la muestra de cada fila se promedia de nuevo, con ellos y sin ellos. Con Lᵢ el error al cuadrado de la fila sobre el cuadrado medio respecto a ȳ (un número), o menos su margen, la parte de su propia clase menos la mayor de las demás (clases):

```formula
importancia_j = (1/n)·Σᵢ (Lᵢ barajado − Lᵢ),   EE a partir de la dispersión de las diferencias de las filas (o los grupos)
```

El valor p de importancia/EE es de una cola, de la t de Student con n − 1 (o los grupos − 1) grados de libertad, y un predictor sobresale cuando su valor ajustado por Holm entre todos los predictores queda por debajo de 0.025; el que solo pasa de 2·EE se marca con "quizá". Con cada clase contada igual, una fila de la clase k pesa N/(K·Nₖ), y las partes pₖ son puntuaciones para ordenar filas, no probabilidades. La caída de la impureza que la acompaña suma la ganancia de las preguntas del predictor en todos los árboles. La dependencia parcial es la media de las respuestas del bosque sobre las filas con el predictor j puesto en v en todas:

```formula
f_j(v) = (1/n)·Σᵢ ŷ(xᵢ con x_ij = v)
```

Consulta [bosque aleatorio](learn:random-forest).

## Análisis discriminante

Con g grupos de nₖ filas y medias x̄ₖ en p predictores, Sₖ la matriz de covarianza de cada grupo y S la combinada, con n − g grados de libertad, y pₖ las probabilidades previas. Una fila x va al grupo con la mayor puntuación:

```formula
lineal:      sₖ(x) = x̄ₖᵀS⁻¹x − ½·x̄ₖᵀS⁻¹x̄ₖ + ln pₖ
cuadrática:  sₖ(x) = −½·ln|Sₖ| − ½·D²ₖ(x) + ln pₖ
D²ₖ(x) = (x − x̄ₖ)ᵀSₖ⁻¹(x − x̄ₖ), con S en lugar de Sₖ en la regla lineal
```

Las puntuaciones de la regla lineal difieren de −½·D²ₖ(x) + ln pₖ en lo mismo para todos los grupos. Las probabilidades posteriores:

```formula
P(k | x) = exp(sₖ(x)) / Σₕ exp(sₕ(x))
```

La validación cruzada deja cada fila fuera de su propio grupo (con n filas, y ν los grados de libertad de su matriz de covarianza) sin volver a ajustar. Con d = x − x̄, q = dᵀS⁻¹d, c = n/((n − 1)·ν) y a = x − x̄ₕ su vector de distancia a otro grupo:

```formula
su grupo:    D² → (n/(n − 1))²·((ν − 1)/ν)·q/(1 − c·q)
otro grupo:  D²ₕ → ((ν − 1)/ν)·[aᵀS⁻¹a + c·(aᵀS⁻¹d)²/(1 − c·q)]
```

y con la regla cuadrática solo cambia la distancia a su propio grupo, con ln|S| movido en p·ln(ν/(ν − 1)) + ln(1 − c·q). Los ejes discriminantes son los vectores propios a de W⁻¹B, las matrices de sumas de cuadrados y productos dentro y entre los grupos, escalados para que aᵀSa = 1. Ver [análisis discriminante](learn:discriminant-analysis).

## Potenciación del gradiente

El modelo es F₀ más ν veces las hojas de M árboles pequeños, con ν la tasa de aprendizaje. Para un número, F es la predicción; para dos clases, el logaritmo de los momios del evento; para K clases, una puntuación por clase, con p las probabilidades que dan:

```formula
número:    F₀ = ȳ                 gᵢ = yᵢ − Fᵢ
2 clases:  F₀ = ln(n₁/n₀)         gᵢ = yᵢ − pᵢ       p = 1/(1 + e⁻ᶠ)
K clases:  F₀ₖ = ln(nₖ/n)         gᵢₖ = yᵢₖ − pᵢₖ     pₖ = eᶠᵏ/Σₕ eᶠʰ
```

Cada ronda sortea una parte de las filas sin reemplazo y ajusta un árbol por mínimos cuadrados a sus gradientes g (K clases: un árbol cada una, todos desde el inicio de la misma ronda), dividiendo donde S²(izq)/W(izq) + S²(der)/W(der) − S²/W es mayor, con S = Σ w·g y W = Σ w. Cada hoja suma entonces ν veces su paso:

```formula
número:    Σ g / n
2 clases:  Σ w·g / Σ w·p·(1 − p)
K clases:  ((K − 1)/K)·Σ w·gₖ / Σ w·pₖ·(1 − pₖ),   dentro de ±4 para clases
```

Los pesos w son 1, o n/(K·nₖ) cuando todas las clases cuentan igual. La pérdida es la media de (y − F)², mostrada como su raíz, o de −ln p de la clase propia de cada fila. Con validación cruzada, el número de árboles que se conserva tiene la menor pérdida en las partes, L(m); las filas de la parte k se juzgan con el modelo sin la parte k y el número de árboles de menor pérdida en las demás partes j, cada una con un modelo sin las partes j y k.

Al juzgar, una probabilidad menor que 1/(2n) cuenta como 1/(2n), con n las filas reservadas. El modelo supera a la respuesta simple (solo F₀) cuando las caídas d = pérdida de la respuesta simple − pérdida del modelo en las n filas reservadas pasan una prueba t unilateral a 0.025 y, para clases, su pérdida sigue por debajo de la simple sin ese límite. Con filas en grupos g, las desviaciones se suman antes dentro de cada uno de los G grupos:

```formula
filas:   t = d̄/√(Σ(d − d̄)²/(n(n − 1)))                       n − 1 grados de libertad
grupos:  t = d̄/√(G/(G − 1)·Σ_g[Σ_{i en g}(dᵢ − d̄)]²/n²)      G − 1 grados de libertad
```

La importancia relativa de un predictor es la suma de las caídas del error cuadrático de sus divisiones, como porcentaje de la mayor; además sus valores se barajan s = 1, …, 10 veces en las filas reservadas, y su subida media de la pérdida es más que ruido cuando el valor p de la misma prueba, ajustado por el método de Holm entre los predictores, queda por debajo de 0.025 (quizá, cuando solo lo hace sin ajustar). La dependencia parcial de los predictores S, y cuánto actúa junto un par más allá de sumarse, en la escala de F y centradas:

```formula
f_S(x) = media en las filas i de F(x_S = x, lo demás como en la fila i)
H²ⱼₖ = Σᵢ [fⱼₖ − fⱼ − fₖ]² / Σᵢ fⱼₖ²
```

Los árboles dejan algo de H² incluso donde los efectos solo se suman. Por eso se dice que un par con H² de 5% o más actúa junto solo cuando la misma validación con árboles de una división, que solo pueden sumar efectos, sale peor en las filas reservadas con la misma prueba unilateral a 0.025.

Consulta [potenciación del gradiente](learn:gradient-boosting).

## Comparación automática de modelos

Las filas se reparten en K partes. El modelo c, ajustado sin la parte k, predice las filas de la parte k, y su pérdida ℓ se promedia sobre las n filas, cada una juzgada por un modelo que nunca la vio:

```formula
número:                       ℓ = (y − ŷ)²              mostrada como RMSE = √(media de ℓ)
clases, pérdida logarítmica:  ℓ = −ln máx(p̂, 1/(2n))    p̂ la probabilidad dada a la clase de la fila
clases, error:                ℓ = 1 si la clase de mayor probabilidad es equivocada, 0 si acierta
R² CV = 1 − Σ(y − ŷ)²/Σ(y − ȳ)²
```

Con el error de clase, suponer nombra la clase más común de las n filas. Con d la diferencia de pérdida entre dos modelos en cada fila, d̄ su media y V la estimación de la varianza de esta, con las filas o, cuando las filas vienen en G grupos, con las sumas de los grupos:

```formula
filas:             V = Σ(d − d̄)²/(n(n − 1))                      n − 1 grados de libertad
grupos:            V = G/(G − 1)·Σ_g[Σ_{i en g}(dᵢ − d̄)]²/n²     G − 1 grados de libertad
contra el mejor:   t = d̄/√(V·(1 + K/(K − 1)))                    bilateral
contra suponer:    t = d̄/√V                                      unilateral
```

El factor 1 + K/(K − 1) es la corrección de Nadeau y Bengio (2003) para modelos que aprendieron de casi las mismas filas. Un valor p nunca baja de lo que darían m diferencias todas del mismo lado, ½ᵐ unilateral y 2·½ᵐ bilateral, con m las filas (o grupos) cuyas pérdidas difieren. Cada familia de valores p se ajusta por el método de Holm. Un modelo ordenado por la pérdida logarítmica supera a suponer solo si su pérdida sin el límite de p̂ también queda por debajo de la de suponer. El modelo sugerido es el más sencillo que supera a suponer y no se distingue del mejor al nivel α. La cifra de la propia elección juzga la parte k con el modelo que esta misma regla sugiere en las demás, o con suponer cuando no sugiere ninguno.

Consulta [comparación automática de modelos](learn:automated-model-comparison).

## Análisis de correspondencia

Una tabla de conteos nᵢⱼ con total n: las partes de las celdas pᵢⱼ = nᵢⱼ/n, las masas de las filas rᵢ = Σⱼ pᵢⱼ y de las columnas cⱼ = Σᵢ pᵢⱼ. Los residuos estandarizados y la inercia total:

```formula
sᵢⱼ = (pᵢⱼ − rᵢ·cⱼ)/√(rᵢ·cⱼ),   inercia = Σᵢⱼ sᵢⱼ² = χ²/n
```

La descomposición en valores singulares S = UΔVᵀ da los ejes; la inercia del eje k es λₖ = δₖ². Las coordenadas estándar de la fila i y la columna j, y las principales:

```formula
estándar:     uᵢₖ/√rᵢ,       vⱼₖ/√cⱼ
principales:  fᵢₖ = √λₖ·uᵢₖ/√rᵢ,   gⱼₖ = √λₖ·vⱼₖ/√cⱼ
```

Para una fila (e igual para una columna), con su distancia chi-cuadrada al centro, al cuadrado, dᵢ² = Σₖ fᵢₖ² en todos los ejes:

```formula
parte de la inercia = rᵢ·dᵢ²/(χ²/n)
contribución al eje k = uᵢₖ²
correlación al cuadrado con el eje k = fᵢₖ²/dᵢ²,   calidad = su suma en los ejes elegidos
```

Una fila suplementaria con perfil hⱼ (sus conteos entre su total) se coloca en fₖ = Σⱼ hⱼ·vⱼₖ/√cⱼ.

El análisis de correspondencia múltiple es el mismo análisis de la matriz indicadora de Q variables con J categorías en total, cuya inercia total es J/Q − 1. Con λₖ sus inercias, las ajustadas con el método de Greenacre, para λₖ > 1/Q, son partes de la inercia media entre variables distintas:

```formula
λₖ(ajustada) = [Q/(Q − 1)·(λₖ − 1/Q)]²
total(ajustado) = Q/(Q − 1)·(Σₖ λₖ² − (J − Q)/Q²)
```

Ver [análisis de correspondencia](learn:correspondence-analysis).

## Componentes principales

Con n filas completas de p columnas, S es la matriz de covarianza con divisor n − 1 y R = D⁻¹SD⁻¹ la matriz de correlación, con D las desviaciones estándar. El análisis resuelve

```formula
A·vₖ = λₖ·vₖ,  λ₁ ≥ λ₂ ≥ … ≥ λₚ,  ‖vₖ‖ = 1
```

con A = R o S, por las rotaciones de Jacobi en aritmética doble-doble. El componente k lleva λₖ / Σλ de la variación (Σλ = p con R), y cada vₖ lleva el signo que hace positivo su coeficiente más grande. La puntuación de la fila i en el componente k es

```formula
puntuaciónᵢₖ = Σⱼ vₖⱼ·zᵢⱼ
```

con zᵢⱼ = (xᵢⱼ − x̄ⱼ)/sⱼ con R y xᵢⱼ − x̄ⱼ con S, así que las puntuaciones de cada componente promedian 0 y tienen varianza λₖ. La carga de la columna j en el componente k es vₖⱼ·√λₖ. Los valores propios a menos de 10⁻⁹·λ₁ uno de otro están empatados, y no se dan sus vectores propios ni sus puntuaciones. Consulta los [componentes principales](learn:principal-components).

## Análisis de ítems

Con k ítems, su matriz de covarianza S (divisor n − 1) y el total T, la suma de los ítems de cada fila, cuya varianza es la suma de todas las entradas de S:

```formula
α = k/(k − 1) · (1 − Σ sᵢᵢ / s²_T)
α_est = k·r̄ / (1 + (k − 1)·r̄)
```

donde r̄ es la media de las k(k − 1)/2 correlaciones entre ítems. Para cada ítem i, el total de los demás T − xᵢ da la media y la desviación estándar ajustadas, la correlación de xᵢ con T − xᵢ y el alfa de los otros k − 1 ítems; la correlación múltiple al cuadrado es el R² de xᵢ con los demás ítems y una constante. Estandarizar los ítems cambia S por la matriz de correlación, así que α = α_est. Consulta el [alfa de Cronbach](learn:item-analysis-cronbachs-alpha).

## Búsqueda de componentes y búsqueda de variables

La etapa 1 da m lecturas de cada lado, la mejor unidad o todos los ajustes mejores y la peor unidad o todos los ajustes marginales. Con sus medianas y rangos:

```formula
D = | mediana(mejor) − mediana(peor) |,   d = (R_mejor + R_peor) / 2
la etapa 1 pasa cuando cada lectura mejor supera a cada lectura peor y D / d ≥ 1.25
σ̂ = d / d₂*,   d₂* = √(d₂² + d₃²/2),   ν = 2(m − 1)
límites de decisión = mediana ± t(0.975, ν) · σ̂
```

d₂ y d₃ son las constantes del rango para m valores, así que d₂* es la constante de Duncan para el promedio de dos rangos (1.81 para tres lecturas, con t = 2.776 con 4 grados de libertad). Un intercambio no tiene importancia cuando los dos resultados se quedan dentro de los límites de su propio lado, es importante cuando uno o los dos salen de ellos, y es una causa dominante cuando las unidades cambian de lugar: el resultado del lado mejor en la banda del lado peor o más allá, y el del lado peor en la banda del mejor o más allá. Un grupo de miembros que se queda dentro descarta a todos sus miembros; un miembro toma el veredicto de su propio intercambio. Con k = 1 a 4 miembros importantes, cada resultado es una corrida de un factorial 2ᵏ en ellos (+ del lado mejor, − del peor); cuando cada celda tiene un resultado:

```formula
efecto = Σ ± ȳ_celda / 2ᵏ⁻¹,   EE = σ̂ · √(Σ 1/n_celda) / 2ᵏ⁻¹,   t = efecto / EE con ν grados de libertad
```

Consulta [búsqueda de componentes](learn:components-search) y [búsqueda de variables](learn:variables-search).

## Gráfica de concentración

Con k zonas (o celdas de una cuadrícula), pᵢ la parte del área de cada una (partes iguales cuando no se dan áreas), Oᵢ su conteo y N todos los defectos:

```formula
Eᵢ = N · pᵢ,   densidad = Oᵢ / Eᵢ,   desviación estandarizada = (Oᵢ − Eᵢ) / √Eᵢ
χ² = Σ (Oᵢ − Eᵢ)² / Eᵢ   con k − 1 grados de libertad
```

Las celdas de una cuadrícula dividen por igual la extensión de la pieza (dada, o el rango de los datos); un punto en el borde lejano cae en la última celda, y los puntos fuera se cuentan aparte. Cuando un conteo esperado es menor que 5, el valor p también se calcula con exactitud, como la probabilidad multinomial de una tabla cuya χ² es al menos la observada, sumada sobre cada forma de repartir N defectos en k zonas cuando son pocas; si no, por simulación, p = (1 + tablas al menos tan extremas) / (1 + simulaciones), cada tabla N defectos repartidos al azar según las partes a partir de la semilla dada. Los lugares más densos, por su densidad, se nombran hasta que tienen al menos la mitad de los defectos. Consulta [gráficas de concentración](learn:concentration-chart).

## Gráficas de contorno, de superficie y de malla

Se dibujan las filas que tienen X, Y y Z. Cuando cubren cada combinación de los valores de X y de Y (hasta 101 de cada uno), cada nodo es la media de sus filas. Si no, Z se reparte sobre una malla regular de m × m nodos por la ponderación del inverso de la distancia de Shepard, con X y Y escaladas a [0, 1] por su rango:

```formula
uᵢ = (xᵢ − x_mín)/(x_máx − x_mín),   vᵢ = (yᵢ − y_mín)/(y_máx − y_mín)
dᵢ² = (uᵢ − u)² + (vᵢ − v)²,   wᵢ = 1/dᵢ²
ẑ(u, v) = Σ wᵢzᵢ / Σ wᵢ,   o la media de las filas en el nodo cuando algún dᵢ = 0
```

Cada ẑ queda entre la Z más chica y la más grande, y la superficie pasa por cada fila. Los niveles de contorno son los múltiplos del paso más chico 1, 2, 2.5 o 5 × 10ᵏ que deja a lo sumo 6 niveles estrictamente entre el nodo más bajo y el más alto, o los que se pidan repartidos por igual entre ellos. StatLab toma cada suma con una suma redondeada correctamente y cada peso como el d² de la fila más cercana entre el de esta fila, para que ninguno se desborde. Consulta la [gráfica de contorno](learn:contour-plot).

## Gráfica de coordenadas paralelas

Cada eje recorre el rango de su propia columna, el rango común de todas, o desviaciones estándar desde la media de la columna, y un eje al revés toma 1 menos su lugar:

```formula
lugar = (x − x_mín)/(x_máx − x_mín)          por el rango de cada columna
z = (x − x̄)/s                               por puntuaciones z, todos los ejes en una escala
```

Cada par de ejes vecinos se compara por la r de Pearson en las filas con ambos valores, con su prueba t con N − 2 grados de libertad; un patrón se nombra solo cuando p < 0.05/(ejes − 1). Para un grupo de k filas contra las otras n − k, cada eje da la proporción de pares en que la fila del grupo es la mayor, con los empates contando la mitad (la U de Mann-Whitney entre k(n − k)), y si los dos rangos quedan separados. El puro azar los separa en un eje sin relación con los grupos con probabilidad

```formula
P = 2 / C(n, k)
```

y la suma sobre los ejes acota la probabilidad de que al menos uno lo haga. Consulta la [gráfica de coordenadas paralelas](learn:parallel-coordinates-plot).

## Gráfica de dispersión agrupada

Las celdas automáticas toman en cada eje el ancho de Scott para dos variables, redondeado hacia abajo a 1, 2, 2.5 o 5 × 10ᵏ, con los bordes en sus múltiplos enteros:

```formula
h = 3.5·s / n^(1/4)
celda de x = ⌊(x − inicio)/h⌋
hexágono más cercano: menor (Δx/w)² + ¾(Δy/h)²
```

Un valor en un borde, o a menos de una milmillonésima de ancho de él, pertenece a la celda de arriba. Los centros de los hexágonos van en filas separadas h, una sí y otra no corrida medio ancho w. La correlación, la recta de mínimos cuadrados y la media de cada franja con su error estándar s/√n salen de los puntos mismos, no de las celdas. Consulta la [gráfica de dispersión agrupada](learn:binned-scatterplot).

## Gráfica de oblea

Con los valores v de los sitios en (x, y) mm desde el centro de la oblea, r su distancia a él y R el radio de la oblea:

```formula
No uniformidad por rango = (v_máx − v_mín)/(2·v̄) × 100%,   por σ = s/v̄ × 100%
v = b₀ + b₁(x/R) + b₂(y/R) + b₃(r/R)²
borde menos centro = b₃,   de lado a lado = 2√(b₁² + b₂²) hacia atan2(b₂, b₁)
```

El tazón y la inclinación se ajustan juntos por mínimos cuadrados, cada uno se prueba con la prueba F de lo que el ajuste pierde sin él, y se nombra solo cuando p < 0.05 entre los patrones que se miran (dos por mapa). Los anillos tienen el mismo ancho, y un sitio en un límite pertenece al de afuera. Para dados, el rendimiento son los dados que pasan entre todos; el anillo y el cuadrante más bajos se comparan cada uno con el resto de la oblea por la prueba exacta de Fisher, con su valor p multiplicado por cuántos anillos o cuadrantes se compararon. El sombreado es la media de los sitios ponderada por la inversa de la distancia de Shepard, como en la gráfica de contorno. Consulta la [gráfica de oblea](learn:wafer-plot).

## Pruebas de conteo de extremos y B vs C

El conteo de extremos de Tukey compara dos grupos de n₁ y n₂ valores. El grupo que tiene solo él el valor más alto (su máximo arriba del del otro) es el grupo alto, siempre que el otro tenga solo él el valor más bajo; si no, el conteo es 0. Con los valores xᵢ del grupo alto y los yⱼ del otro:

```formula
T = #{xᵢ > máx y} + ½·#{xᵢ = máx y} + #{yⱼ < mín x} + ½·#{yⱼ = mín x}
```

StatLab da la probabilidad bilateral exacta P(T ≥ t) cuando los grupos no difieren: cada forma de elegir cuáles n₁ de los N = n₁ + n₂ valores combinados pertenecen al primer grupo es igual de probable, y las reparticiones cuyo conteo llega a t, con cualquier grupo arriba, se cuentan sobre los bloques de valores empatados y se dividen entre C(N, n₁). Pasados 500 valores toma la forma de Tukey (1959) para grupos grandes, con p = n₁/N y q = 1 − p:

```formula
P(T ≥ t) ≈ 2pq · Σ(s ≥ t) Σ(a = 1 a s − 1) pᵃ q^(s − a)      (t/2ᵗ cuando p = q)
```

Los conteos críticos de Tukey son 7, 10 y 13 para niveles bilaterales cercanos a 0.05, 0.01 y 0.001. Con n₁ el tamaño menor, cuando 3 + 4n₁/3 < n₂ < 2n₁ su corrección resta uno al conteo antes de compararlo, y desde n₂ = 2n₁ resta ⌊(n₂ − n₁ + 1)/n₁⌋ (como la da Sachs); el veredicto de StatLab usa la P exacta. La confianza de Bhote lee el mismo conteo (después de la corrección de Tukey): 6 como 90%, 7 como 95%, 10 como 99% y 13 como 99.9%. Las comparaciones pareadas y la búsqueda de producto/proceso calculan T de cada columna entre las unidades buenas y las malas y ordenan las columnas por T y luego por P.

La prueba B vs C ordena juntas las n_B unidades mejores y las n_C actuales. Si cada B le gana a cada C, la probabilidad de eso cuando B y C son iguales es

```formula
P = 1 / C(n_B + n_C, n_B)      (1/20 para 3 y 3)
```

Si no, StatLab da la prueba exacta unilateral de Mann-Whitney de la suma de rangos W de B (rangos promedio para empates), P(W ≥ w) donde lo más alto es mejor y P(W ≤ w) donde lo es lo más bajo, de la distribución exacta de las sumas de rangos dados los empates. Consulta la [prueba de conteo de extremos de Tukey](learn:tukey-end-count-test) y la [prueba B vs C](learn:b-vs-c-test).

## Análisis de tendencia

Con los periodos numerados t = 1, 2, …, n, los modelos son

```formula
Lineal:       ŷₜ = b₀ + b₁·t
Cuadrático:   ŷₜ = b₀ + b₁·t + b₂·t²
Exponencial:  ŷₜ = b₀ · b₁ᵗ
Curva S:      ŷₜ = 10ᵃ / (b₀ + b₁·b₂ᵗ)
```

cada uno ajustado por mínimos cuadrados en la escala de los propios datos, Σ(yₜ − ŷₜ)² tan pequeña como se pueda: el lineal y el cuadrático directamente, el exponencial y la curva S con pasos de Gauss-Newton terminados con el método de Newton. En la curva S, a es el menor número entero con 10ᵃ igual o mayor que el valor más grande; con b₀ > 0 la curva tiende a 10ᵃ/b₀. Las medidas de exactitud, sobre los n periodos ajustados, con eₜ = yₜ − ŷₜ:

```formula
MAPE = (100/n) · Σ |eₜ / yₜ|   (sobre los yₜ ≠ 0)
MAD  = (1/n) · Σ |eₜ|
MSD  = (1/n) · Σ eₜ²
```

Un pronóstico es la curva ajustada en t = n + 1, n + 2, … (o después del origen). Consulta el [análisis de tendencia](learn:trend-analysis).

## Descomposición

Para una estación de L periodos, el promedio móvil centrado es la media de L valores alrededor de cada periodo y, con L par, la media de dos de esas medias:

```formula
PMCₜ = (½yₜ₋L/2 + yₜ₋L/2+1 + … + yₜ+L/2−1 + ½yₜ+L/2) / L
```

Las razones yₜ/PMCₜ (multiplicativo) o diferencias yₜ − PMCₜ (aditivo) se agrupan por estación; la mediana de cada estación, reescalada para promediar 1 (o desplazada para sumar 0), es su índice Sⱼ. La tendencia Tₜ = b₀ + b₁·t es la recta de mínimos cuadrados por los datos ajustados yₜ/Sⱼ (o yₜ − Sⱼ), y

```formula
Multiplicativo:  ŷₜ = Tₜ · Sⱼ     Aditivo:  ŷₜ = Tₜ + Sⱼ
```

Con solo estacional, Tₜ se sustituye por la media de los datos ajustados. MAPE, MAD y MSD son como en el análisis de tendencia. Consulta la [descomposición](learn:decomposition).
## Conglomerado de observaciones y conglomerado de variables

Entre dos observaciones x e y de p variables (cada una estandarizada a z = (x − x̄)/s con s sobre n − 1 si se pide):

```formula
Euclidiana:   d = √Σ (xⱼ − yⱼ)²,   euclidiana al cuadrado:   d = Σ (xⱼ − yⱼ)²
Manhattan:   d = Σ |xⱼ − yⱼ|
Pearson:   d = √Σ (xⱼ − yⱼ)² / sⱼ²,   Pearson al cuadrado:   d = Σ (xⱼ − yⱼ)² / sⱼ²
```

y entre dos variables, a partir de la r de Pearson, d = 1 − r o d = 1 − |r|. Los dos conglomerados más cercanos k y l se unen en m, y la distancia de cada otro conglomerado j a m sigue la recursión de Lance y Williams d(m, j) = α_k d(k, j) + α_l d(l, j) + β d(k, l) + γ |d(k, j) − d(l, j)|:

```formula
simple:   α = ½, ½,   β = 0,   γ = −½
completo:   α = ½, ½,   β = 0,   γ = ½
promedio:   α = N_k/N_m, N_l/N_m,   β = γ = 0
McQuitty:   α = ½, ½,   β = γ = 0
centroide:   α = N_k/N_m, N_l/N_m,   β = −N_k N_l / N_m²,   γ = 0
mediana:   α = ½, ½,   β = −¼,   γ = 0
Ward:   α = (N_j + N_k)/(N_j + N_m), (N_j + N_l)/(N_j + N_m),   β = −N_j/(N_j + N_m),   γ = 0
```

El nivel de similitud de cada unión es s = 100(1 − d/d_máx), con d_máx la mayor distancia entre dos elementos (2 para 1 − r y 1 para 1 − |r|); los enlaces de Ward, centroide y mediana pueden unir más allá de d_máx, por debajo de 0. Las distancias a no más de 10⁻¹² · d_máx de la menor están empatadas, y se une primero el par con los números más bajos. Para la partición final, el centroide c de cada conglomerado es la media de sus miembros, su suma de cuadrados dentro del conglomerado Σ ‖x − c‖², y las distancias de los miembros a los centroides y entre centroides van con la distancia elegida. Consulta [conglomerado de observaciones](learn:cluster-observations) y [conglomerado de variables](learn:cluster-variables).
## Autocorrelación y correlación cruzada

Para una serie x₁, …, xₙ en orden de tiempo con media x̄ (después de las diferencias en el rezago d, xₜ − xₜ₋d, si se piden), la autocorrelación en el rezago k, su error estándar por la fórmula de Bartlett y los límites son:

```formula
rₖ = Σₜ₌₁ⁿ⁻ᵏ (xₜ − x̄)(xₜ₊ₖ − x̄) / Σₜ₌₁ⁿ (xₜ − x̄)²
EEₖ = √((1 + 2·Σₘ₌₁ᵏ⁻¹ rₘ²) / n),   t = rₖ / EEₖ,   límites ± t(n − 1; 0.975)·EEₖ
```

La Q de Ljung y Box en el rezago k se compara con una ji cuadrada con k grados de libertad:

```formula
Q = n(n + 2) · Σⱼ₌₁ᵏ rⱼ² / (n − j)
```

Las autocorrelaciones parciales φₖₖ salen de las rₖ por la recursión de Durbin–Levinson, con error estándar 1/√n y límites ± t(n − 1; 0.975)/√n:

```formula
φₖₖ = (rₖ − Σⱼ₌₁ᵏ⁻¹ φₖ₋₁,ⱼ rₖ₋ⱼ) / (1 − Σⱼ₌₁ᵏ⁻¹ φₖ₋₁,ⱼ rⱼ),   φₖⱼ = φₖ₋₁,ⱼ − φₖₖ·φₖ₋₁,ₖ₋ⱼ
```

La correlación cruzada de dos series del mismo largo empareja la primera en el tiempo t + k con la segunda en el tiempo t, así que un pico en un rezago negativo indica que la primera serie se adelanta; los límites son ±2/√n:

```formula
rₓᵧ(k) = Σₜ (xₜ₊ₖ − x̄)(yₜ − ȳ) / √(Σₜ (xₜ − x̄)² · Σₜ (yₜ − ȳ)²)
```

Los rezagos de omisión son n/4 hasta 240 valores y √n + 45 por encima, y √n + 10 en cada sentido para la correlación cruzada, todos a lo más n/2 y 1000. Cada serie se centra en su primer valor más la media de las desviaciones respecto a él, y cada suma se redondea correctamente o se compensa, así que los valores lejos de 0 conservan sus dígitos. Ver [autocorrelación](learn:autocorrelation), [autocorrelación parcial](learn:partial-autocorrelation) y [correlación cruzada](learn:cross-correlation).
## Promedio móvil y suavización exponencial

La serie y₁ … yₙ tiene un valor en cada periodo. Cada método da un ajuste para el periodo t, su pronóstico hecho un periodo antes, y el error eₜ = yₜ − ŷₜ. Sobre los m periodos con ajuste:

```formula
MAPE = (100/m′) · Σ |eₜ/yₜ|  (sobre los m′ periodos con yₜ ≠ 0)    MAD = Σ |eₜ| / m    MSD = Σ eₜ² / m
```

**Promedio móvil** de longitud k: Mₜ = (yₜ + … + yₜ₋ₖ₊₁)/k desde t = k. El ajuste de t es Mₜ₋₁, así que el primer ajuste es el periodo k + 1; los pronósticos desde el origen o son todos Mₒ, con límites de 95% Mₒ ± 1.96·√MSD. Los promedios centrados, que se muestran si se piden, colocan cada promedio a la mitad de su ventana, y una longitud par promedia dos promedios vecinos; los ajustes y los pronósticos siguen siendo los de los periodos anteriores.

**Suavización exponencial simple** con ponderación α: L₀ es la media de los primeros seis valores (de todos cuando hay menos), Lₜ = α·yₜ + (1 − α)·Lₜ₋₁, y el ajuste de t es Lₜ₋₁, así que cada periodo tiene uno. Los pronósticos desde el origen o son todos Lₒ, con límites de 95% Lₒ ± 1.96·1.25·MAD.

**Suavización exponencial doble** (método de Holt) con ponderaciones α y γ:

```formula
Lₜ = α·yₜ + (1 − α)·(Lₜ₋₁ + Tₜ₋₁)    Tₜ = γ·(Lₜ − Lₜ₋₁) + (1 − γ)·Tₜ₋₁    ŷₜ = Lₜ₋₁ + Tₜ₋₁
F(o + h) = Lₒ + h·Tₒ,   límites F ± 1.96·dₕ·MAD,   dₕ = 1.25·cₕ/c₁
cₕ² = 1 + β/(1 + δ)³ · [(1 + 4δ + 5δ²) + 2β(1 + 3δ)h + 2β²h²],   β = máx(α, γ),  δ = 1 − β
```

L₀ y T₀ son el intercepto en el periodo 0 y la pendiente de la recta de mínimos cuadrados por todos los periodos cuando las ponderaciones son dadas, y por los primeros seis periodos cuando StatLab las elige.

**Las ponderaciones óptimas** minimizan la suma de los errores cuadrados a un paso Σ eₜ² sobre 0 ≤ α ≤ 1 (y 0 ≤ γ ≤ 1): para la suavización simple, la raíz de la derivada de la suma, acotada con un barrido y resuelta por el método de Brent; para la doble, el método de Newton en el cuadrado desde los cuatro mejores puntos de un barrido de 21 × 21, con el gradiente y las segundas derivadas exactos llevados por la recursión. El software de calidad habitual estima las ponderaciones con un ajuste ARIMA(0,1,1) o ARIMA(0,2,2), así que sus ponderaciones pueden diferir; las ponderaciones dadas deben ser mayores que 0 y como máximo 1. A los valores se les resta el primero antes de suavizar, así que una serie desplazada mil millones conserva sus dígitos. Consulta el [pronóstico con promedio móvil](learn:moving-average-forecast), la [suavización exponencial simple](learn:single-exponential-smoothing) y la [suavización exponencial doble](learn:double-exponential-smoothing).
## Método de Winters

Con longitud estacional p, pesos α, γ y δ de 0 a 1 y la serie y₁, …, yₙ, el modelo multiplicativo parte de L₀ y T₀, la ordenada y la pendiente de la recta de mínimos cuadrados de y₁, …, yₚ sobre 1, …, p, y de los índices estacionales S₁₋ₚ, …, S₀, cada uno la media en su estación de yₜ / (a + b·t), con a + b·t la recta de mínimos cuadrados de toda la serie sobre 1, …, n (el modelo aditivo toma yₜ − (a + b·t)). Luego, para t = 1, …, n:

```formula
ajusteₜ = (Lₜ₋₁ + Tₜ₋₁) · Sₜ₋ₚ                   aditivo: Lₜ₋₁ + Tₜ₋₁ + Sₜ₋ₚ
Lₜ = α·yₜ/Sₜ₋ₚ + (1 − α)(Lₜ₋₁ + Tₜ₋₁)            aditivo: α(yₜ − Sₜ₋ₚ) + (1 − α)(Lₜ₋₁ + Tₜ₋₁)
Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁
Sₜ = δ·yₜ/Lₜ + (1 − δ)Sₜ₋ₚ                       aditivo: δ(yₜ − Lₜ) + (1 − δ)Sₜ₋ₚ
eₜ = yₜ − ajusteₜ,   MAPE = 100·media |eₜ/yₜ| (yₜ ≠ 0),   MAD = media |eₜ|,   MSD = media eₜ²
```

El valor suavizado es Lₜ·Sₜ (Lₜ + Sₜ). Desde el origen o, el pronóstico m periodos adelante es (Lₒ + m·Tₒ)·S, con S el índice más reciente de su estación, dentro de los límites de Brown (1963) como los da la ayuda del software de calidad habitual:

```formula
F ± z·dₘ·ΔW,   ΔW = media en t = 1, …, o de |eₜ|   (multiplicativo: |yₜ/Sₜ₋ₚ − (Lₜ₋₁ + Tₜ₋₁)|)
dₘ = 1.25·√((1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²)))
θ = máx(α, γ, δ),   ν = 1 − θ
```

Los pesos óptimos, una opción de StatLab, minimizan Σ eₜ² en [0, 1]³: los tres mejores puntos de una rejilla de paso 0.1 inician el símplex de Nelder y Mead, mantenido dentro del cubo. StatLab trabaja en unidades de (y − c)/2ᵏ, con c el primer valor en el modelo aditivo y 0 en el multiplicativo, así que valores a mil millones o cerca de 1e±200 conservan sus dígitos. Ver [método de Winters](learn:winters-method).

## Modelos ARIMA

Con B el paso atrás (Byₜ = yₜ₋₁), un modelo ARIMA(p, d, q)(P, D, Q)ₛ de la serie y₁, …, yₙ es un modelo de sus m = n − d − D·s diferencias w, con choques aₜ independientes y normales de desviación estándar σ:

```formula
wₜ = (1 − B)ᵈ (1 − Bˢ)ᴰ yₜ
φ(B) Φ(Bˢ) (wₜ − μ) = θ(B) Θ(Bˢ) aₜ
φ(B) = 1 − φ₁B − … − φₚBᵖ,   Φ(Bˢ) = 1 − Φ₁Bˢ − … − Φ_P Bᴾˢ
θ(B) = 1 − θ₁B − … − θ_q B^q,   Θ(Bˢ) = 1 − Θ₁Bˢ − … − Θ_Q B^Qs
constante = μ·φ(1)·Φ(1)
```

Los términos de promedio móvil se restan, como los escriben Box y Jenkins y el software de calidad habitual; R y statsmodels los muestran con el signo opuesto. Con eₜ el error de la mejor predicción a un paso a partir de los valores anteriores y σ²·Vₜ su varianza, ambos de un filtro de Kalman que parte de la distribución de largo plazo de la propia serie:

```formula
S = Σ eₜ²/Vₜ,   −2 ln L = m·ln(2πσ²) + Σ ln Vₜ + S/σ²
CM = S/(m − k),   t = coeficiente/EE con m − k grados de libertad
AIC = −2 ln L + 2c,   AICc = AIC + 2c(c + 1)/(m − c − 1),   BIC = −2 ln L + c·ln m,   c = k + 1
Q = m(m + 2) · Σⱼ₌₁ʰ rⱼ²/(m − j),   con h − (p + q + P + Q) grados de libertad
```

k cuenta los términos y la constante, y c cuenta también σ². La **máxima verosimilitud** hace mínimo −2 ln L entre los modelos estacionarios e invertibles, con σ² = S/m; los **mínimos cuadrados** hacen mínimo S. Ambos se encuentran por el método de Newton con derivadas exactas desde varios puntos de inicio, y los errores estándar salen de las segundas derivadas en el mejor. Una raíz de promedio móvil que la verosimilitud pone en el círculo unitario se mantiene ahí, sin error estándar. Los residuos son eₜ/√Vₜ.

El pronóstico h periodos después del origen es la mejor predicción a partir de los valores hasta él, sumada de vuelta a través de las diferencias, y sus límites son

```formula
ŷ ± z·√(CM·vₕ),   vₕ ≈ 1 + ψ₁² + … + ψₕ₋₁²
```

con vₕ la varianza exacta del error a h pasos entre σ² para una serie de este largo, a la que se acerca la suma de los pesos ψ del modelo. Los límites toman el modelo como conocido.

**El mejor ARIMA** ajusta todos los modelos con p, q, P y Q hasta los límites dados, y no más términos en total que los pedidos, sobre las mismas diferencias por máxima verosimilitud, y conserva el de menor AICc (o AIC o BIC). Con dos diferencias o más ningún modelo lleva constante. Consulta [ARIMA](learn:arima) y [pronóstico con el mejor ARIMA](learn:forecast-with-best-arima).

## Prueba de Dickey-Fuller aumentada

El cambio de la serie de un periodo al siguiente se ajusta por mínimos cuadrados sobre el valor anterior, k cambios rezagados y los términos elegidos (ninguno, α, α + δt o α + δt + ζt²):

```formula
Δyₜ = α + δt + ζt² + γ·yₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ
τ = γ̂/EE(γ̂),   H₀: γ = 0 (una raíz unitaria),   H₁: γ < 0
valor crítico = b₀ + b₁/T + b₂/T² + b₃/T³   para T filas (MacKinnon, 2010)
p ≈ Φ(c₀ + c₁τ + c₂τ² + c₃τ³)   (MacKinnon, 1994)
```

k es el de menor AIC (o BIC) de 0 al máximo probado, cada uno sobre las filas que deja el mayor; o el mayor cuyo último cambio rezagado es significativo al 5% por su prueba t; o uno dado. El máximo probado es el menor entre ⌊12·(n/100)^¼⌋ (la regla de Schwert) y ⌊n/2⌋ − 3, salvo que se dé otro. Con α = 0.01, 0.05 y 0.10 el veredicto toma el valor crítico para T filas, y con cualquier otro nivel el valor p aproximado. Consulta la [prueba de Dickey-Fuller aumentada](learn:augmented-dickey-fuller-test).

## Regresión de Cox

El riesgo de una unidad, la tasa a la que fallan a la edad t las que siguen funcionando, es un riesgo base libre de tomar cualquier forma por un factor de sus predictores, codificados como en Ajustar modelo de regresión:

```formula
h(t | x) = h₀(t)·exp(x₁b₁ + x₂b₂ + …) = h₀(t)·exp(xᵀb),   riesgo relativo de x₁ contra x₂ = exp((x₁ − x₂)ᵀb)
```

Con R(t) las unidades en riesgo justo antes de t (las que empezaron antes de t y no habían fallado ni salido), D las d unidades que fallaron en t y rᵢ = exp(xᵢᵀb), b maximiza la verosimilitud parcial, en la que h₀ se cancela. Los empates van por el método de Efron salvo que se elija otro:

```formula
ln L = Σₜ [Σ_D xᵢᵀb − Σₗ₌₀..d₋₁ ln(Σ_R rᵢ − (l/d)·Σ_D rᵢ)]      (Efron)
ln L = Σₜ [Σ_D xᵢᵀb − d·ln Σ_R rᵢ]                                (Breslow)
ln L = Σₜ [Σ_D xᵢᵀb − ln Σ_S exp(Σ_S xᵢᵀb)],   S cada conjunto de d unidades de R(t)   (exacta)
```

Con estratos, cada uno tiene sus propios conjuntos en riesgo y su propio riesgo base, y las ln L se suman. Del puntaje U = ∂ln L/∂b y la información I = −∂²ln L/∂b∂bᵀ, con U₀, I₀ y L₀ en b = 0, e fallas y k coeficientes:

```formula
EE(b) = √[I⁻¹]ⱼⱼ,   z = b/EE(b),   intervalo = exp(b ± z₁₋α/₂ EE(b))
χ² RV = 2(ln L − ln L₀),   χ² de Wald = bᵀI b,   χ² de puntaje = U₀ᵀI₀⁻¹U₀   con k grados de libertad
R² = [1 − (L₀/L)^(2/n)] / [1 − L₀^(2/n)],   AIC = −2 ln L + 2k,   AICc = AIC + 2k(k + 1)/(e − k − 1),   BIC = −2 ln L + k ln e
con conglomerados: V = I⁻¹(Σ_c U_c U_cᵀ)I⁻¹,   U_c la suma de los residuos de puntaje del conglomerado
```

El riesgo acumulado base da un escalón en cada tiempo de falla, en los valores de referencia (predictores continuos en sus medias, categóricos en su primer nivel), y de él sale la supervivencia en otros valores:

```formula
H(t) = Σₛ≤ₜ Σₗ₌₀..d₋₁ 1/(Σ_R rᵢ − (l/d)·Σ_D rᵢ)   (Breslow y exacta: d/Σ_R rᵢ),   S(t | x) = exp(−H(t)·exp(xᵀb))
```

La prueba de riesgos proporcionales es la de Grambsch y Therneau: la prueba de puntaje de θ en b(t) = b + θ·(g(t) − ḡ), con g(t) 1 menos la supervivencia de Kaplan-Meier, t, ln t o el rango de t. Los residuos son Cox-Snell rᵢ = Ĥ(tᵢ | xᵢ), de martingala Mᵢ = δᵢ − rᵢ (δᵢ = 1 para una falla), de devianza signo(Mᵢ)·√(−2[Mᵢ + δᵢ ln(δᵢ − Mᵢ)]) y de Schoenfeld escalados b + e·I⁻¹(x_falla − x̄(t)), con x̄(t) el promedio de las unidades en riesgo ponderado por rᵢ.

StatLab halla el máximo por el método de Newton con pasos que se reducen a la mitad, con las sumas sobre los conjuntos en riesgo en aritmética de doble-doble, y rechaza los predictores que ponen las fallas en perfecto orden, porque entonces b crece sin fin. Consulta [regresión de Cox](learn:cox-regression).

## Sistemas reparables

El sistema i de m se observa en (0, Tᵢ] y se repara a las edades tᵢ₁ ≤ tᵢ₂ ≤ …; N cuenta las reparaciones de todos. La función media acumulada suma, en cada edad de reparación t, el número (o costo) medio de reparaciones d̄(t) sobre los n(t) sistemas aún observados, con la varianza robusta de Lawless y Nadeau:

```formula
M̂(t) = Σₛ≤ₜ d̄(s),   d̄(s) = Σᵢ dᵢ(s)/n(s),   EE² = Σᵢ [Σₛ≤ₜ (dᵢ(s) − d̄(s))/n(s)]²
intervalo = M̂(t)·exp(±z₁₋α/₂·EE/M̂(t)),   un solo sistema: sin EE
```

Con dos grupos, la diferencia M̂₁ − M̂₂ tiene EE² = EE₁² + EE₂², y que ambos tengan una sola función se prueba con el pseudopuntaje de Cook y Lawless, U = Σ w(d̄₁ − d̄₂) con w = n₁n₂/(n₁ + n₂): χ² = U²/V con 1 grado de libertad, V la suma sobre los sistemas de los cuadrados de su propia parte de U.

El proceso de ley de potencia tiene la intensidad u(t), la tasa de reparación a la edad t, y Λ(t) reparaciones esperadas hasta entonces:

```formula
u(t) = (β/θ)(t/θ)^(β − 1),   Λ(t) = (t/θ)^β,   tiempo entre reparaciones en t = 1/u(t)
máxima verosimilitud:  1/β = Σᵢⱼ ln(L/tᵢⱼ)/N − Σᵢ Tᵢ^β ln(L/Tᵢ)/Σᵢ Tᵢ^β,   L = máx Tᵢ,   Σᵢ Λ(Tᵢ) = N
condicional:  β = M/S,   S = Σᵢⱼ ln(Tᵢ/tᵢⱼ),   M las reparaciones que no terminaron una observación
mínimos cuadrados:  la recta de ln(Nᵢ(t)/t) sobre ln t, con pendiente β − 1
```

Los errores estándar salen de la matriz de información por el método delta, con límites estimación·exp(±z·EE/estimación). Dadas las reparaciones, 2βS sigue una chi-cuadrada con 2M grados de libertad, que da los límites exactos de β. Con un solo sistema también son exactos los límites de u(T) al final de su observación (Crow): con ψ = T·u(T), n reparaciones tienen una probabilidad proporcional a (ψS)ⁿ/(n!(n − 1)!) cuando la observación terminó a una edad fija, y 4ψS es un producto de chi-cuadradas con 2n y 2(n − 1) grados de libertad cuando terminó en una reparación. Las reparaciones esperadas en los próximos h son Σᵢ [Λ(Tᵢ + h) − Λ(Tᵢ)].

A tasa constante, la tasa es N/ΣTᵢ, con límites χ²(α/2; 2N)/(2ΣTᵢ) y χ²(1 − α/2; 2N + 2)/(2ΣTᵢ), o 2N en ambos cuando toda observación terminó en una reparación. Las pruebas de tendencia toman esa tasa como constante:

```formula
MIL-HDBK-189:  χ² = 2 Σ ln(Tᵢ/tᵢⱼ) con 2M grados de libertad,   Laplace:  z = Σ (tᵢⱼ − Tᵢ/2)/√(Σ Tᵢ²/12)
tiempo total en prueba:  lo mismo sobre T(t) = Σᵢ mín(t, Tᵢ), con A² = −M − (1/M) Σₖ (2k − 1)[ln uₖ + ln(1 − u₍M₊₁₋ₖ₎)],   u = T(t)/ΣTᵢ
```

Las formas de los sistemas se comparan por la razón de verosimilitudes modificada de Bartlett sobre sus estimaciones condicionales Mᵢ/Sᵢ, y sus tasas constantes por la razón de verosimilitudes 2Σ nᵢ ln(nᵢ/eᵢ), eᵢ = N·Tᵢ/ΣT. Consulta [sistemas reparables](learn:repairable-systems).

## Datos de vida y sus distribuciones

Cada unidad en prueba falló a un tiempo t, seguía funcionando a t (censurada por la derecha), ya había fallado a t (censurada por la izquierda) o falló entre dos revisiones a y b. Con F la probabilidad de haber fallado, R = 1 − F la de seguir funcionando, f la densidad y w las unidades que representa una fila, la **máxima verosimilitud** elige los parámetros con el mayor

```formula
ln L = Σ w · ln f(t)  +  Σ w · ln R(t)  +  Σ w · ln F(t)  +  Σ w · ln (F(b) − F(a))
       falló             seguía funcionando  falló antes de t    falló entre revisiones
z = (ln t − μ)/σ      (t − μ)/σ para la normal, la logística y las de valor extremo;  ln(t − λ) con un umbral λ
Weibull R = exp(−eᶻ), escala η = e^μ, forma β = 1/σ;   lognormal R = 1 − Φ(z);   loglogística R = 1/(1 + eᶻ);   exponencial: Weibull con β = 1
```

ln L es cóncava en μ/σ y 1/σ, así que el método de Newton encuentra su único máximo; los errores estándar salen de la matriz de segundas derivadas en ese punto, y los de lo que se deduce de los parámetros, por el método delta. Los **mínimos cuadrados**, en cambio, ajustan ln t sobre z(F̂ᵢ) por los puntos de la gráfica de probabilidad, F̂ᵢ = (rᵢ − 0.3)/(n + 0.4) en el rango mediano por omisión, con rᵢ el orden de la falla i ajustado por las unidades retiradas antes de ella.

```formula
percentil     t(p) = exp(μ + σ·z(p)),   B10 = t(0.10) = η·(−ln 0.9)^(1/β)
vida media    Weibull η·Γ(1 + 1/β);   lognormal exp(μ + σ²/2);   loglogística e^μ·Γ(1 + σ)·Γ(1 − σ)
tasa          h(t) = f(t)/R(t);       Weibull (β/η)·(t/η)^(β − 1)
intervalos    θ̂·exp(± z·se/θ̂) para vidas, escalas, formas y tasas;  R en z(R̂) ± z·se;  θ̂ ± z·se para μ, λ y vidas que pueden bajar de 0
AIC           2k − 2·ln L,  k los parámetros estimados
```

Un umbral es el λ de mayor verosimilitud dentro de los datos; donde la verosimilitud solo sube hacia la primera falla, StatLab toma el λ cuyo propio ajuste espera que la primera de las n unidades falle cuando falló, y lo deja fijo. La distancia **Anderson-Darling** ajustada se mide desde los puntos de la gráfica, y la correlación es la de ln t con z(F̂ᵢ).

**Sin suponer una distribución.** La estimación de Kaplan y Meier baja un escalón en cada tiempo de falla tⱼ, con dⱼ fallas entre las nⱼ unidades en riesgo, con el error estándar de Greenwood; la tabla actuarial cuenta las unidades retiradas dentro de un intervalo como en riesgo durante la mitad de él; y las revisiones de vez en cuando toman la estimación de Turnbull (1976), las probabilidades de los intervalos más internos con la mayor verosimilitud:

```formula
R̂(t) = Π (1 − dⱼ/nⱼ) para tⱼ ≤ t,    se² = R̂² · Σ dⱼ/(nⱼ(nⱼ − dⱼ)),    límites R̂ ± z·se entre 0 y 1
actuarial  q̂ = d/(n − w/2),  R̂ el producto de 1 − q̂;   media = área bajo R̂ hasta la última falla
```

Las pruebas log-rank y de Wilcoxon comparan las fallas de cada muestra con las esperadas si todas compartieran una misma curva, E = Σ dⱼ·nᵢⱼ/nⱼ, con cada tiempo ponderado por 1 o por nⱼ, como una χ² con tantos grados de libertad como muestras menos 1.

**Varias muestras.** Que m muestras comparten un parámetro se prueba con la χ² de Wald = Σ (θ̂ᵢ − θ̄)ᵀVᵢ⁻¹(θ̂ᵢ − θ̄) de sus ajustes por separado, con m − 1 grados de libertad para un parámetro y 2(m − 1) para ambos; los intervalos de todos sus pares valen juntos por el método de Bonferroni, z(1 − α/(2c)) para c pares.

**Varias formas de fallar.** Cada forma k se ajusta con las fallas de las demás contadas como todavía funcionando en ese momento. Una unidad dura hasta que ocurre la primera, R(t) = Π Rₖ(t), y sin una forma se quita su factor; se supone que las formas actúan de manera independiente.

**La forma supuesta** (Weibayes). Con β conocida y r fallas, η̂ = (Σ tᵢ^β/r)^(1/β) sobre todas las unidades, hayan fallado o no. Con la confianza C, e incluso sin ninguna falla, η es al menos

```formula
η ≥ (2·Σ tᵢ^β / χ²(C; 2r + 2))^(1/β)        sin fallas:  (Σ tᵢ^β / −ln(1 − C))^(1/β)
```

Consulta el [análisis de distribución de datos de vida](learn:reliability-distribution-analysis).

## Pruebas de vida acelerada

El logaritmo de la vida (la vida misma en las distribuciones normal, logística y de valor extremo) se mueve en línea recta con cada esfuerzo x, transformado por su relación, y una sola escala σ vale en todos los esfuerzos:

```formula
ln T = β₀ + β₁·x + σε,     x = 1/(k(°C + 273.15))  (Arrhenius),   1/(°C + 273.15)  (temperatura inversa),
                              ln(esfuerzo)  (potencia),   esfuerzo  (lineal)
k = 8.617333262 × 10⁻⁵ eV/K,   Weibull: ε de valor extremo mínimo, forma = 1/σ, escala = exp(β₀ + β₁x)
FA = exp(β₁·(x_uso − x_prueba)),   t_p = exp(β₀ + β₁x + σ·ε_p),   S(t) = 1 − F((ln t − β₀ − β₁x)/σ)
```

β₀, β₁ y ln σ maximizan ln L = Σ ln f de las fallas + Σ ln S de las unidades que siguen funcionando + Σ ln(F(b) − F(a)) de las que se hallaron falladas entre dos revisiones. Con Arrhenius, β₁ es la energía de activación. Los intervalos salen de la matriz de información, sobre ln t, ln σ y ln FA. Con ln L de una escala para cada esfuerzo, o de una localización para cada esfuerzo, contra una para todos:

```formula
formas iguales: χ² = 2·(Σ ln Lᵢ − ln L_común) con k − 1 grados de libertad
relación:       χ² = 2·(ln L_localizaciones libres − ln L_modelo) con k − (coeficientes) grados de libertad
```

Cada comprobación se da cuando sus k esfuerzos tienen alrededor de cinco fallas cada uno. Consulta [pruebas de vida acelerada](learn:accelerated-life-testing).

## Regresión con datos de vida

El mismo modelo con predictores en lugar de esfuerzos, cada uno categórico codificado (1, 0) contra su primer nivel:

```formula
ln T = β₀ + β₁x₁ + β₂x₂ + … + σε,     z = b/EE(b),     razón de tiempo = exp(b ± z₁₋α/₂·EE(b))
término: χ² de Wald = bᵀV⁻¹b,   χ² de razón de verosimilitudes = 2·(ln L − ln L sin el término)
residuo estandarizado = (ln t − xᵀb)/σ,     residuo de Cox-Snell = −ln S(t)
```

Los residuos de Cox-Snell siguen la distribución exponencial de media 1 cuando el modelo se cumple. Consulta [regresión con datos de vida](learn:regression-with-life-data).

## Análisis probit

Con r de n unidades que ceden al esfuerzo x (su logaritmo en la lognormal, la loglogística y la Weibull), F la distribución de las resistencias, C la proporción que cede sin esfuerzo y una sola pendiente para todos los grupos i:

```formula
P(x) = C + (1 − C)·F(β₀ᵢ + β₁x),     ln L = Σ ln C(n, r) + r ln P + (n − r) ln(1 − P)
x_p = (F⁻¹(p) − β₀)/β₁,   σ = 1/β₁,   μ = −β₀/β₁
χ² de Pearson = Σ (r − nP)²/(nP(1 − P)),     devianza = 2Σ [r ln(r/nP) + (n − r) ln((n − r)/(n(1 − P)))]
```

El intervalo fiducial de x_p son todos los x donde (β₀ + β₁x − F⁻¹(p))² ≤ z²·Var(β₀ + β₁x), finito mientras g = z²·Var(β₁)/β₁² < 1. Las varianzas son la inversa de la información esperada. Consulta [análisis probit](learn:probit-analysis).


## Planes de prueba de confiabilidad

Una vida T con localización μ y escala σ: y = ln T para la Weibull, la exponencial, la lognormal y la loglogística (Weibull: μ = ln η, σ = 1/β), y = T para la normal, la logística y las de valor extremo; F y f la distribución estándar de z = (y − μ)/σ.

```formula
demostración            μ₀ del requisito;  q = F((y(t) − μ₀)/σ)
                        la n (o t) más pequeña con Σᵢ₌₀..ₘ C(n, i) qⁱ (1 − q)ⁿ⁻ⁱ ≤ 1 − C
sin fallas permitidas   n = ln(1 − C) / ln(1 − q)
probabilidad de pasar   la misma suma en q(r) = F((y(t) − μ₀ − ln r)/σ), vidas r veces las requeridas
tiempo total            T = θ·χ²(C; 2(m + 1))/2 (exponencial, reponiendo las unidades que fallan)
estimación              n = ⌈ V·(z/d)² ⌉,  V = c′ I(μ, σ)⁻¹ c
                        I la información de Fisher que da una unidad si la prueba termina como se planeó
acelerado               μ(x) = β₀ + β₁·x;  V = c′ (Σ wⱼ Iⱼ)⁻¹ c con las partes wⱼ de los niveles
                        mejores partes: u′ Iⱼ u = V en cada nivel en uso y ≤ V en los demás, u = M⁻¹c
Arrhenius               x = 1/(k·(°C + 273.15)),  k = 8.617333262 × 10⁻⁵ eV/K
```

m son las fallas permitidas, C la confianza, z el cuantil normal del límite pedido, d la distancia de la estimación a su límite en ln T, T o z, y c el gradiente de lo que se estima. Ver [planes de prueba de confiabilidad](learn:reliability-test-plans).

## Análisis de garantía

El lote i envió Nᵢ unidades; las que volvieron en su periodo k fallaron en (k − 1, k], y las demás siguen en uso a su edad aᵢ, o al término L de la garantía si llega antes.

```formula
ln L         = Σ rᵢₖ ln[F(k) − F(k − 1)] + Σ nᵢ ln[1 − F(aᵢ)]
hasta ahora  = Σ Nᵢ F(aᵢ)
por venir    s(D) = Σ nᵢ [1 − R(aᵢ + D)/R(aᵢ)] + Σⱼ dⱼ [1 − R(D + 1 − j)],   R = 1 − F
Poisson      ½χ²(α/2; 2s)  a  ½χ²(1 − α/2; 2(s + 1))
más anchos   c·½χ²(α/2; 2s/c)  a  c·½χ²(1 − α/2; 2(s/c + 1)),   c = 1 + Var(ŝ)/s
```

dⱼ unidades se envían en el periodo j por venir, y Var(ŝ) sale de la inversa de la información observada por el método delta. Los intervalos de los parámetros se calculan en ln para los que son mayores que 0, y el de F(t) en z = (ln t − μ)/σ. Ver [análisis de garantía](learn:warranty-analysis).

## Estudio de estabilidad

Lotes fijos, i = 1…b, por mínimos cuadrados; primero se prueban las pendientes, luego los niveles, y se detiene en la primera p menor que α (0.25):

```formula
rectas separadas   yᵢⱼ = aᵢ + bᵢ xᵢⱼ + ε      SSE₁ con N − 2b grados de libertad, MSE = SSE₁/(N − 2b)
una pendiente      yᵢⱼ = aᵢ + b xᵢⱼ + ε       F = (SSE₂ − SSE₁)/(b − 1)/MSE
una recta          yᵢⱼ = a + b xᵢⱼ + ε        F = (SSE₃ − SSE₂)/(b − 1)/MSE
límite de una media         ŷᵢ(x) ∓ t(C; ν)·S·√hᵢ(x)
límite de un percentil      ŷᵢ(x) ∓ t′(C; ν, z_P/√hᵢ(x))·S·√hᵢ(x)
```

hᵢ(x) es la varianza de la recta en x entre σ², t′ el cuantil de la t no central, z_P el cuantil normal de la proporción P de las unidades, y C la confianza unilateral (la mitad del error de cada lado cuando hay dos límites y el cambio podría ir en cualquier sentido). La vida útil es la primera x en que el límite de confianza llega a la especificación; la del estudio es la del lote más corto.

Lotes aleatorios, por máxima verosimilitud restringida:

```formula
y = β₀ + β₁ x + bᵢ + dᵢ x + ε,   bᵢ ~ N(0, σ²_b), dᵢ ~ N(0, σ²_d), ε ~ N(0, σ²)
p = ½ P(χ²(1) > d),  d la diferencia de −2 ln L sin el componente
v(x) = σ̂²_b + x² σ̂²_d + σ̂²,   ν(x) = 2v²/(g′ A g)
límite  ŷ(x) ∓ t′(C; ν(x), z_P √v(x)/ee(ŷ(x)))·ee(ŷ(x))
```

A es la matriz de covarianzas de las varianzas estimadas y g el gradiente de v. Ver [estudio de estabilidad](learn:stability-study).

## Gráficas de probabilidad

Cada valor se grafica en su rango mediano (i − 0.3)/(N + 0.4), sobre ejes estirados para que una muestra de la distribución elegida caiga en línea recta. La línea ajustada es:

- **Normal**: μ = x̄ y σ = s; el percentil p es μ + σΦ⁻¹(p).
- **Lognormal**: la media y la desviación estándar de ln x.
- **Exponencial**: la media de máxima verosimilitud, θ̂ = x̄; el percentil p es −θ̂ ln(1 − p).
- **Weibull**: forma β y escala η por máxima verosimilitud; el percentil p es η(−ln(1 − p))^(1/β).

Los intervalos de confianza de los percentiles usan la aproximación normal de cada estimación, en escala logarítmica para la Weibull. Consulta la [gráfica de probabilidad](learn:probability-plot).

## Gráficas

- **Gráfica de intervalos**: x̄ ± t × s/√n, o la media ± 1 error estándar, s/√n. La desviación estándar agrupada de los grupos es √(Σ(nᵢ − 1)sᵢ² / Σ(nᵢ − 1)), con Σ(nᵢ − 1) grados de libertad.
- **Gráfica de dispersión**: la recta de mínimos cuadrados ŷ = b₀ + b₁x, con

```formula
b₁ = Σ(x − x̄)(y − ȳ) / Σ(x − x̄)²
b₀ = ȳ − b₁x̄
r = Σ(x − x̄)(y − ȳ) / √(Σ(x − x̄)² Σ(y − ȳ)²)
S = √(SCE / (n − 2))
R-cuad. = 1 − SCE / Σ(y − ȳ)² = r²
```

- **Gráfica de barras**: un porcentaje de todas las barras es el valor de la barra entre el total de todas; un porcentaje dentro de cada categoría divide entre el total de esa categoría, así que sus barras suman 100%.
- **Gráfica circular**: el ángulo de cada rebanada es 360° × su valor / el total del pastel.
- **Generador de gráficas**: sus gráficas usan las fórmulas de las de arriba. Para distinguir del azar lo que sobresale, prueba las medias de un factor a la vez con la prueba de Welch (ver [ANOVA de un factor](learn:one-way-anova)), los conteos con la chi-cuadrada de Pearson donde cada conteo esperado es de al menos 5, y una X numérica con una sola pendiente para todos los grupos, b = Σ(x − x̄ᵢ)(y − ȳᵢ) / Σ(x − x̄ᵢ)² con x̄ᵢ y ȳᵢ las medias de cada grupo, con la t de Student con N − g − 1 grados de libertad para g grupos. Con m pruebas en una gráfica, cada una se lee contra 0.05/m.
- **Mapa de calor**: cada celda es el estadístico elegido de sus filas; la media de una fila, de una columna o del mapa es la media de sus celdas, todas por igual. Las bandas de color se separan en múltiplos del menor paso redondo (1, 2, 2.5 o 5 × una potencia de 10) que pone a lo más 6 cortes estrictamente entre la celda más baja y la más alta o, con un centro, en pasos parejos a cada lado. Las líneas agrupadas siguen el enlace promedio sobre las distancias entre sus celdas.
- **Histograma**: unas √N barras del mismo ancho, de 5 a 25, centradas en números redondos y nunca más angostas que la resolución de los datos.

## Las boletas de revisión del Asistente

Cada revisión ejecuta el comando que nombra con los datos; estos son los números que agrega una boleta. Una revisión de k pruebas de hipótesis pide cuidado cuando k·(menor p) < 0.01. De N puntos se permiten hasta 1 + ⌊N/50⌋ fuera de los límites; 3 o más que sean más de la décima parte dicen Alto.

```formula
margen de una desviación estándar (95%)  1.96/√(2(n − 1))
residuo más alejado                      tᵢ = rᵢ√((ν − 1)/(ν − rᵢ²)),   p = 2·m·P(t(ν − 1) > |tᵢ|)
distancia de Cook                        Dᵢ = rᵢ²/p · hᵢ/(1 − hᵢ)
puntos que se siguen                     r₁ > 2.576/√n
entre subgrupos                          σ̂(medias)/(σ̂(dentro)/√n̄) por encima de máx(1.5, 1 + 2.6·0.91/√k)
                                         o por debajo de mín(0.6, 1 − 2.6·0.91/√k)
dos muestras como un tamaño              n = ⌊2/(1/n₁ + 1/n₂)⌋
```

rᵢ es el residuo estandarizado de m filas, ν los grados de libertad del error, p el número de coeficientes, hᵢ el apalancamiento y n̄ el tamaño medio de k subgrupos. Los demás umbrales están en [el Asistente y sus boletas de revisión](learn:assistant-report-cards).

## Preguntas frecuentes

### ¿Por qué los límites de StatLab pueden diferir de un cálculo a mano en el último dígito?

Las tablas impresas redondean d₂, d₃ y c₄ a tres o cuatro decimales. StatLab usa los valores exactos, así que sus límites e índices pueden diferir de un cálculo a mano en la cuarta o quinta cifra significativa.

### ¿Qué σ usa StatLab por defecto?

Para las gráficas Xbarra-R y R, Rbarra; para las Xbarra-S y S, Sbarra; para la gráfica Xbarra sola y para la capacidad con subgrupos, la desviación estándar agrupada; para valores individuales, el rango móvil promedio. Cada cuadro de diálogo te deja elegir otra.

### ¿Contra qué se comprueban estas fórmulas?

Cada análisis se prueba contra respuestas de referencia publicadas: los Statistical Reference Datasets del NIST, los ejemplos del e-Handbook de NIST/SEMATECH, ejemplos de libros citados por página y valores calculados de forma independiente con aritmética de alta precisión.
