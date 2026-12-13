---
title: Fórmulas estadísticas para CEP, capacidad y gráficas
description: Las fórmulas de los resultados de StatLab, desde la media y los cuartiles hasta las pruebas de medias, los límites de control, Cp y Cpk, las corridas y la gráfica de probabilidad.
slug: formulas
category: reference
tools:
related: control-chart-constants, glossary, descriptive-statistics, control-charts-explained, cp-cpk-pp-ppk, run-chart
updated: 2026-12-13
---

Esta página reúne las fórmulas que usa StatLab, una sección por grupo de herramientas, para que puedas comprobar un resultado a mano o ver exactamente qué significa un número. N es el número de valores, x̄ su media y s su desviación estándar muestral; x₍ᵢ₎ es el i-ésimo valor más pequeño; Φ es la distribución normal estándar acumulada y Φ⁻¹ su inversa. **Mostrar código**, debajo de cualquier resultado, da el mismo cálculo como Python ejecutable, con tus datos escritos.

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
- **Histograma**: unas √N barras del mismo ancho, de 5 a 25, centradas en números redondos y nunca más angostas que la resolución de los datos.

## Preguntas frecuentes

### ¿Por qué los límites de StatLab pueden diferir de un cálculo a mano en el último dígito?

Las tablas impresas redondean d₂, d₃ y c₄ a tres o cuatro decimales. StatLab usa los valores exactos, así que sus límites e índices pueden diferir de un cálculo a mano en la cuarta o quinta cifra significativa.

### ¿Qué σ usa StatLab por defecto?

Para las gráficas Xbarra-R y R, Rbarra; para las Xbarra-S y S, Sbarra; para la gráfica Xbarra sola y para la capacidad con subgrupos, la desviación estándar agrupada; para valores individuales, el rango móvil promedio. Cada cuadro de diálogo te deja elegir otra.

### ¿Contra qué se comprueban estas fórmulas?

Cada análisis se prueba contra respuestas de referencia publicadas: los Statistical Reference Datasets del NIST, los ejemplos del e-Handbook de NIST/SEMATECH, ejemplos de libros citados por página y valores calculados de forma independiente con aritmética de alta precisión.
