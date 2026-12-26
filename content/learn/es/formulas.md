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
- **Agrupación**: los niveles de la media mayor a la menor; dos niveles comparten una letra exactamente cuando su diferencia no es significativa a α.

```formula
P(Q ≤ q) = ∫₀^∞ f_ν(s) · k ∫ φ(z) [Φ(z + qs) − Φ(z)]^(k−1) dz ds,   f_ν la densidad de √(χ²_ν/ν)
```

StatLab integra el rango studentizado numéricamente, su cola superior por separado para que los valores p pequeños conserven sus dígitos. Consulta el [ANOVA de un factor](learn:one-way-anova).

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

Cuando una columna tiene alias (una combinación de niveles de los factores que nunca se corrió, por ejemplo) las medias ajustadas no son estimables y StatLab no da ni ellas ni sus comparaciones. Ve [modelo lineal general](learn:general-linear-model).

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
