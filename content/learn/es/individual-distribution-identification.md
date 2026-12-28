---
title: Identificación de distribución individual: cuál se ajusta
description: Cómo comparar ajustes normal, lognormal, Weibull, gamma y otros con estadísticos de Anderson-Darling y gráficas de probabilidad, con un ejemplo de rugosidad.
slug: identificacion-de-distribucion-individual
category: capability
tools: stat.quality.distribution-id
related: capability-analysis-nonnormal, probability-plot, normality-test, box-cox-transformation, johnson-transformation, capability-automated
updated: 2026-12-27
---

La **identificación de distribución individual** ajusta varias distribuciones de probabilidad a una columna de datos y muestra qué tan bien ajusta cada una, para que elijas un modelo para un estudio de capacidad o un cálculo de confiabilidad. Para cada candidata da los parámetros estimados, un estadístico de bondad de ajuste de Anderson-Darling con su valor p y una gráfica de probabilidad. La mejor elección es una distribución que ajuste bien y que además tenga sentido físico.

## En palabras sencillas

No toda medición sigue la conocida curva de campana. La rugosidad, por ejemplo, nunca puede bajar de cero y tiene una cola larga hacia los valores altos. Esta herramienta prueba varias formas estándar con una columna de datos y muestra qué tan bien ajusta cada una, para que elijas un modelo razonable antes de estimar cuántas piezas caerán fuera de un límite. La mejor elección ajusta bien y además tiene sentido físico.

## Cuándo usarla

- Una [prueba de normalidad](learn:normality-test) rechazó la distribución normal y necesitas otro modelo antes de hacer un [análisis de capacidad no normal](learn:capability-analysis-nonnormal).
- Los datos tienen un límite natural (cero, 100%) y esperas sesgo: rugosidad, descentramiento, impurezas, tiempos de ciclo, resistencias.
- Quieres saber si hace falta siquiera una transformación ([Box-Cox](learn:box-cox-transformation) o [Johnson](learn:johnson-transformation)).
- Tienes al menos 30 valores de un proceso estable, de preferencia de 50 a 100. Con menos, varias distribuciones ajustarán igual de bien.

## Cómo funciona

1. **Ajusta cada candidata** por máxima verosimilitud: los parámetros que hacen más probables los datos que tienes. Las candidatas son la normal, lognormal, exponencial, Weibull, de valor extremo mínimo y máximo, gamma, logística y loglogística, además de versiones de cinco de ellas con un umbral (un límite inferior desplazado).
2. **Calcula el estadístico de Anderson-Darling** de cada ajuste. Con los datos ordenados y F la distribución acumulada ajustada:

```formula
A² = −n − (1/n) Σ (2i − 1) [ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎))]
```

A² mide la distancia entre los datos y la curva ajustada, con peso extra en las colas. Más pequeño es mejor.

3. **Convierte A² en un valor p.** Como los parámetros se estimaron con los mismos datos, lo que cuenta como un A² grande depende de la distribución candidata y, un poco, del número de valores. Los valores p salen de tablas publicadas (D'Agostino y Stephens, 1986), así que más allá de los extremos de una tabla son cotas, como "> 0.25". Un valor p pequeño (menor que 0.05) es evidencia de que la distribución no ajusta.
4. **Mira las gráficas de probabilidad.** Cada gráfica tiene una escala tal que un ajuste perfecto queda en línea recta. Una curvatura, una forma de S o unos cuantos puntos que se despegan en una cola muestran dónde falla el ajuste.

5. **Pregunta si un umbral se justifica.** Un tercer parámetro siempre acerca la curva a los datos. La prueba de razón de verosimilitud dice si la acerca más de lo que haría el azar: ahí un valor p pequeño es evidencia de que el umbral hace falta.

## Cómo hacerlo en StatLab

1. Pon los valores en una columna. Los subgrupos también pueden ir a lo largo de varias columnas; todos sus valores se toman juntos.
2. Elige **Estadísticas › Herramientas de calidad › Identificación de distribución individual…** y la columna. Deja marcadas todas las distribuciones, o solo las que tengan sentido para lo que mediste.
3. Da los **percentiles** que quieras, por ejemplo 0.135; 50; 99.865, los tres que usa un [análisis de capacidad no normal](learn:capability-analysis-nonnormal).
4. StatLab da el A² de cada distribución con su valor p, la prueba del umbral, los parámetros, los percentiles con sus intervalos y las gráficas de probabilidad, cuatro por panel. Una distribución que necesita valores mayores que 0 se deja fuera, con la razón, cuando los datos tienen otros.

## Ejemplo

Una bruñidora da el acabado a los barrenos de cilindros hidráulicos. La rugosidad superficial Ra no debe pasar de 0.40 µm. Estos son 30 barrenos, en µm:

0.114, 0.092, 0.144, 0.191, 0.258, 0.168, 0.127, 0.115, 0.219, 0.318, 0.179, 0.095, 0.107, 0.313, 0.174, 0.077, 0.154, 0.098, 0.123, 0.130, 0.119, 0.202, 0.156, 0.125, 0.190, 0.227, 0.080, 0.144, 0.106, 0.149

| Distribución | Parámetros | A² | P | P del umbral | Percentil 99.865 |
| --- | --- | --- | --- | --- | --- |
| Normal | media 0.15647, desviación estándar 0.062316 | 0.889 | 0.020 |  | 0.343 |
| Lognormal | ubicación −1.9238, escala 0.37099 | 0.183 | 0.902 |  | 0.444 |
| Lognormal de 3 parámetros | ubicación −2.3998, escala 0.57417, umbral 0.050011 | 0.103 | — | 0.247 | 0.558 |
| Exponencial | media 0.15647 | 5.709 | < 0.0025 |  | 1.034 |
| Exponencial de 2 parámetros | escala 0.082207, umbral 0.074260 | 0.824 | 0.134 | < 0.001 | 0.617 |
| Weibull | forma 2.6792, escala 0.17626 | 0.728 | 0.051 |  | 0.357 |
| Weibull de 3 parámetros | forma 1.2938, escala 0.087406, umbral 0.075426 | 0.152 | > 0.5 | 0.002 | 0.452 |
| Valor extremo mínimo | ubicación 0.19000, escala 0.072867 | 1.960 | < 0.01 |  | 0.328 |
| Valor extremo máximo | ubicación 0.12943, escala 0.044003 | 0.227 | > 0.25 |  | 0.420 |
| Gamma | forma 7.4214, escala 0.021083 | 0.350 | > 0.25 |  | 0.385 |
| Gamma de 3 parámetros | forma 1.6366, escala 0.050735, umbral 0.073435 | 0.134 | — | 0.044 | 0.485 |
| Logística | ubicación 0.14891, escala 0.033353 | 0.605 | 0.076 |  | 0.369 |
| Loglogística | ubicación −1.9393, escala 0.21192 | 0.190 | > 0.25 |  | 0.583 |
| Loglogística de 3 parámetros | ubicación −2.5025, escala 0.37410, umbral 0.058524 | 0.126 | — | 0.226 | 1.028 |
| Transformación de Box-Cox | λ = −0.5 | 0.101 | 0.995 |  | 0.670 |
| Transformación de Johnson | SB, z = 0.34 | 0.094 | 0.997 |  | 0.486 |

La normal y la lognormal toman la desviación estándar usual, dividida entre n − 1; las demás son ajustes de máxima verosimilitud. No se ha publicado un valor p de A² para la lognormal, la gamma y la loglogística de 3 parámetros, así que StatLab da solo la prueba de su umbral.

Las gráficas de probabilidad muestran la diferencia entre las dos primeras filas. En la gráfica normal, los puntos se doblan hacia arriba en el extremo derecho; en la gráfica lognormal (logaritmos de los datos contra los mismos puntajes normales) siguen una línea recta.

```chart
{"type": "scatter", "title": "Gráfica de probabilidad normal de la rugosidad", "x": [-1.995, -1.59, -1.348, -1.166, -1.017, -0.887, -0.771, -0.664, -0.565, -0.47, -0.38, -0.293, -0.208, -0.124, -0.041, 0.041, 0.124, 0.208, 0.293, 0.38, 0.47, 0.565, 0.664, 0.771, 0.887, 1.017, 1.166, 1.348, 1.59, 1.995], "y": [0.077, 0.08, 0.092, 0.095, 0.098, 0.106, 0.107, 0.114, 0.115, 0.119, 0.123, 0.125, 0.127, 0.13, 0.144, 0.144, 0.149, 0.154, 0.156, 0.168, 0.174, 0.179, 0.19, 0.191, 0.202, 0.219, 0.227, 0.258, 0.313, 0.318], "fit": true, "xLabel": "Puntaje normal", "yLabel": "Ra (µm)"}
```

```chart
{"type": "scatter", "title": "Gráfica de probabilidad lognormal de la rugosidad", "x": [-1.995, -1.59, -1.348, -1.166, -1.017, -0.887, -0.771, -0.664, -0.565, -0.47, -0.38, -0.293, -0.208, -0.124, -0.041, 0.041, 0.124, 0.208, 0.293, 0.38, 0.47, 0.565, 0.664, 0.771, 0.887, 1.017, 1.166, 1.348, 1.59, 1.995], "y": [-2.564, -2.526, -2.386, -2.354, -2.323, -2.244, -2.235, -2.172, -2.163, -2.129, -2.096, -2.079, -2.064, -2.04, -1.938, -1.938, -1.904, -1.871, -1.858, -1.784, -1.749, -1.72, -1.661, -1.655, -1.599, -1.519, -1.483, -1.355, -1.162, -1.146], "fit": true, "xLabel": "Puntaje normal", "yLabel": "ln(Ra)"}
```

Los puntajes normales son Φ⁻¹((i − 0.3)/(n + 0.4)) para el i-ésimo valor más pequeño, una elección común de posición de graficación.

## Cómo interpretar los resultados

### En palabras sencillas

La curva de campana y la forma exponencial claramente no ajustan estos 30 valores de rugosidad, y la forma de Weibull queda en el límite. Las formas lognormal y gamma ajustan bien las dos, y ambas sirven para una medición siempre positiva con una cola larga hacia arriba; la lognormal es la primera opción natural. Pero la elección importa muy lejos en la cola, donde está el límite de 0.40 micrómetros: la proporción esperada arriba de él va de unas 47 a 2,870 partes por millón según la forma. Treinta valores no pueden decidirlo, así que mide más barrenos antes de dar una cifra, o da la más cautelosa.

### Los detalles

- **Descarta los desajustes claros.** La exponencial (p < 0.0025), la de valor extremo mínimo (p < 0.01) y la normal (p = 0.020) no ajustan. La Weibull (p = 0.051) y la logística (p = 0.076) quedan en el límite.
- **Elige entre las que sí ajustan.** La lognormal, la gamma, la de valor extremo máximo y la loglogística pasan con dos parámetros. Las cuatro sirven para la rugosidad, que es positiva y sesgada a la derecha. La lognormal tiene el A² más pequeño de ellas y es la primera opción natural aquí.
- **Sopesa los umbrales.** Un umbral mejora bastante la Weibull (p = 0.002) y un poco la gamma (p = 0.044), lo que dice que los valores empiezan bien por encima de cero. No mejora la lognormal más de lo que haría el azar (p = 0.247), así que a la lognormal le bastan sus dos parámetros.
- **Revisa qué le hace la elección a tu respuesta.** Los ajustes coinciden en el centro de los datos pero no en la cola lejana, donde está el límite de especificación: el percentil 99.865 va de 0.343 µm con la normal a 0.444 µm con la lognormal y 0.583 µm con la loglogística. Un análisis de capacidad con cada una espera unas 47 PPM por encima de 0.40 µm con la normal, 125 PPM con la Weibull, 845 PPM con la gamma y 2,870 PPM con la lognormal. Treinta valores no pueden resolver un factor de tres entre la lognormal y la gamma, así que junta más datos antes de comprometerte con una cifra de PPM, o reporta la más prudente.
- **No persigas decimales.** Un valor p de 0.902 no significa que la lognormal sea la correcta, solo que estos 30 valores no dan razón para rechazarla.

## Errores comunes

- **Escoger la distribución con la mejor capacidad.** Escoge por ajuste y por física, y luego acepta las PPM que resulten.
- **Ajustar un proceso inestable.** Un salto a la mitad de los datos puede hacer que un proceso normal parezca sesgado. Revisa primero una [gráfica de control](learn:i-mr-chart).
- **Comparar A² entre familias muy distintas de forma demasiado literal.** A² es una buena guía, pero las distribuciones con parámetro de umbral tienen un parámetro más para acomodarse a los datos. Prefiere el modelo más simple cuando los ajustes son parecidos.
- **Tomar una transformación porque su valor p es el más alto.** Box-Cox y Johnson están hechas para que los datos parezcan normales, así que sus valores p (0.995 y 0.997 aquí) casi siempre quedan arriba. Son una herramienta para cuando ninguna distribución sirve, no una prueba de un mejor modelo.
- **Ignorar valores cero o negativos.** La lognormal, Weibull, gamma y exponencial requieren datos positivos. Un cero en la columna suele indicar un problema de redondeo o de registro que vale la pena corregir, no una razón para cambiar de distribución.

## Preguntas frecuentes

### ¿Qué valor p indica que una distribución ajusta?

Un valor p mayor que 0.05 significa que la prueba no encontró evidencia contra la distribución. No demuestra un buen ajuste. Usa los valores p para descartar distribuciones, y las gráficas de probabilidad y la física para elegir entre las demás.

### ¿Por qué algunas distribuciones no tienen valor p, o solo una cota?

Los valores p salen de tablas calculadas para cada familia. Para la lognormal, la gamma y la loglogística de 3 parámetros no se ha publicado una tabla, así que StatLab muestra solo A² y la prueba del umbral. Para las demás la tabla tiene extremos, y más allá de ellos el valor p es una cota como "> 0.25" o "< 0.0025".

### ¿Qué tan exactos son los valores p?

Las pruebas de StatLab sacan miles de muestras de cada familia, las ajustan y cuentan con qué frecuencia cada valor p queda por debajo de 0.05: entre 4% y 6% de las veces a partir de 10 valores, cerca del 5% que debería ser. La Weibull de 3 parámetros es la excepción: con pocos valores sus valores p quedan del lado alto, así que se rechaza menos del 5% de las veces.

### ¿En qué difiere StatLab del software de calidad habitual?

StatLab sigue los mismos métodos y tablas publicadas, así que A² y los valores p deben quedar cerca. Tres decisiones son propias de StatLab. Donde la verosimilitud de un ajuste con umbral sube sin límite hacia el valor más pequeño, StatLab fija el umbral en el lugar donde la distribución ajustada esperaría el valor más pequeño, y lo dice. El umbral de la exponencial de 2 parámetros se prueba con su distribución exacta en vez de la chi-cuadrada. Y para una gamma con forma menor que 1 la tabla es propia de StatLab, calculada con la misma teoría.

### ¿Mejor uso una transformación?

Si una transformación vuelve normales los datos, puedes usar herramientas basadas en la normal, como gráficas de control, con los valores transformados. Ajustar una distribución conserva las unidades originales. Ambos caminos deberían dar una capacidad parecida cuando ajustan bien; cuando no coinciden, necesitas más datos.

### ¿Cuántos valores necesito?

Al menos 30 para descartar los malos ajustes. Para distinguir distribuciones parecidas en las colas, donde importa para las PPM, 100 valores o más son mucho mejores.
