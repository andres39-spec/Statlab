---
title: Identificación de distribución individual: cuál se ajusta
description: Cómo comparar ajustes normal, lognormal, Weibull, gamma y otros con estadísticos de Anderson-Darling y gráficas de probabilidad, con un ejemplo de rugosidad.
slug: identificacion-de-distribucion-individual
category: capability
tools: stat.quality.distribution-id
related: capability-analysis-nonnormal, probability-plot, normality-test, box-cox-transformation, johnson-transformation, capability-automated
updated: 2026-12-02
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

1. **Ajusta cada candidata** por máxima verosimilitud. Las candidatas comunes son la normal, lognormal, exponencial, Weibull, gamma, de valor extremo mínimo y máximo, logística y loglogística, además de versiones de tres parámetros con un umbral (un límite inferior desplazado).
2. **Calcula el estadístico de Anderson-Darling** de cada ajuste. Con los datos ordenados y F la distribución acumulada ajustada:

```formula
A² = −n − (1/n) Σ (2i − 1) [ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎))]
```

A² mide la distancia entre los datos y la curva ajustada, con peso extra en las colas. Más pequeño es mejor.

3. **Convierte A² en un valor p.** Como los parámetros se estimaron con los mismos datos, la distribución de referencia de A² depende de la distribución candidata y del tamaño de muestra. Los programas usan aproximaciones publicadas o simulación; este artículo usa simulación (bootstrap paramétrico con 20,000 muestras). Un valor p pequeño (menor que 0.05) es evidencia de que la distribución no ajusta.
4. **Mira las gráficas de probabilidad.** Cada gráfica tiene una escala tal que un ajuste perfecto queda en línea recta. Una curvatura, una forma de S o unos cuantos puntos que se despegan en una cola muestran dónde falla el ajuste.

## Ejemplo

Una bruñidora da el acabado a los barrenos de cilindros hidráulicos. La rugosidad superficial Ra no debe pasar de 0.40 µm. Estos son 30 barrenos, en µm:

0.114, 0.092, 0.144, 0.191, 0.258, 0.168, 0.127, 0.115, 0.219, 0.318, 0.179, 0.095, 0.107, 0.313, 0.174, 0.077, 0.154, 0.098, 0.123, 0.130, 0.119, 0.202, 0.156, 0.125, 0.190, 0.227, 0.080, 0.144, 0.106, 0.149

| Distribución | Parámetros (máxima verosimilitud) | A² | P |
| --- | --- | --- | --- |
| Normal | media 0.1565, desviación estándar 0.0613 | 0.891 | 0.022 |
| Lognormal | ubicación −1.924, escala 0.365 | 0.193 | 0.91 |
| Exponencial | escala 0.1565 | 5.709 | < 0.001 |
| Weibull | forma 2.68, escala 0.1763 | 0.728 | 0.055 |
| Gamma | forma 7.42, escala 0.0211 | 0.350 | 0.49 |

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

La curva de campana y la forma exponencial claramente no ajustan estos 30 valores de rugosidad, y la forma de Weibull queda en el límite. Las formas lognormal y gamma ajustan bien las dos, y ambas sirven para una medición siempre positiva con una cola larga hacia arriba; la lognormal es la primera opción natural. Pero la elección importa muy lejos en la cola, donde está el límite de 0.40 micrómetros: la proporción esperada arriba de él va de unas 35 a 2,870 partes por millón según la forma. Treinta valores no pueden decidirlo, así que mide más barrenos antes de dar una cifra, o da la más cautelosa.

### Los detalles

- **Descarta los desajustes claros.** La exponencial (p < 0.001) y la normal (p = 0.022) no ajustan. La Weibull (p = 0.055) queda en el límite.
- **Elige entre las que sí ajustan.** La lognormal tiene el A² más pequeño y la gamma también ajusta. Ambas son plausibles para la rugosidad, que es positiva y sesgada a la derecha. La lognormal es la primera opción natural aquí.
- **Revisa qué le hace la elección a tu respuesta.** Los ajustes coinciden en el centro de los datos pero no en la cola lejana, donde está el límite de especificación. La fracción esperada por encima de 0.40 µm es de unas 35 PPM con la normal, 125 PPM con la Weibull, 845 PPM con la gamma y 2,870 PPM con la lognormal. Treinta valores no pueden resolver un factor de tres entre la lognormal y la gamma, así que junta más datos antes de comprometerte con una cifra de PPM, o reporta la más prudente.
- **No persigas decimales.** Un valor p de 0.91 no significa que la lognormal sea la correcta, solo que estos 30 valores no dan razón para rechazarla.

## Errores comunes

- **Escoger la distribución con la mejor capacidad.** Escoge por ajuste y por física, y luego acepta las PPM que resulten.
- **Ajustar un proceso inestable.** Un salto a la mitad de los datos puede hacer que un proceso normal parezca sesgado. Revisa primero una [gráfica de control](learn:i-mr-chart).
- **Comparar A² entre familias muy distintas de forma demasiado literal.** A² es una buena guía, pero las distribuciones con parámetro de umbral tienen un parámetro más para acomodarse a los datos. Prefiere el modelo más simple cuando los ajustes son parecidos.
- **Ignorar valores cero o negativos.** La lognormal, Weibull, gamma y exponencial requieren datos positivos. Un cero en la columna suele indicar un problema de redondeo o de registro que vale la pena corregir, no una razón para cambiar de distribución.

## Preguntas frecuentes

### ¿Qué valor p indica que una distribución ajusta?

Un valor p mayor que 0.05 significa que la prueba no encontró evidencia contra la distribución. No demuestra un buen ajuste. Usa los valores p para descartar distribuciones, y las gráficas de probabilidad y la física para elegir entre las demás.

### ¿Por qué algunos reportes no muestran el valor p de ciertas distribuciones?

Para algunas familias, sobre todo las que tienen parámetro de umbral, no existe una aproximación sencilla de la distribución de referencia de A². Los reportes muestran entonces solo A², o una cota como "p > 0.25". La simulación, como la que se usa aquí, funciona con cualquier familia.

### ¿Mejor uso una transformación?

Si una transformación vuelve normales los datos, puedes usar herramientas basadas en la normal, como gráficas de control, con los valores transformados. Ajustar una distribución conserva las unidades originales. Ambos caminos deberían dar una capacidad parecida cuando ajustan bien; cuando no coinciden, necesitas más datos.

### ¿Cuántos valores necesito?

Al menos 30 para descartar los malos ajustes. Para distinguir distribuciones parecidas en las colas, donde importa para las PPM, 100 valores o más son mucho mejores.
