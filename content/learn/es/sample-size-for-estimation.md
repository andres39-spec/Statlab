---
title: Tamaño de muestra para estimar una media, proporción o desviación
description: Cuántas muestras necesitas para estimar una media, una proporción o una desviación estándar con un margen de error elegido, con fórmulas y ejemplos.
slug: tamano-de-muestra-para-estimacion
category: power
tools: stat.power.estimation
related: confidence-intervals-explained, how-many-samples, sample-size-1-sample-t, sample-size-for-tolerance-intervals, descriptive-statistics
updated: 2026-12-02
---

El **tamaño de muestra para estimación** responde una pregunta distinta a la de una prueba: no "¿puedo detectar un cambio?", sino "¿cuántas unidades necesito para que mi estimación quede a ±E del valor real, con 95% de confianza?". Eliges el margen de error E, el nivel de confianza y un valor de planeación para la dispersión, y la fórmula da n. Esta página cubre los tres casos más comunes: una media, una proporción y una desviación estándar.

## En palabras sencillas

A veces la meta no es demostrar un cambio sino simplemente conocer bien un número: el tiempo de ciclo promedio, la tasa de retrabajo, la dispersión típica de un par de apriete. Este cálculo encuentra cuántas unidades medir para que la estimación probablemente quede a no más de una distancia elegida de la verdad, como una encuesta que quiere su respuesta a 3 puntos o menos. Necesita una estimación aproximada de cuánto se dispersan los valores; entre mejor sea, mejor el plan.

## Cuándo usarlo

- Necesitas una cifra base con precisión conocida: el tiempo de ciclo medio de una celda nueva, el rendimiento a la primera de una línea, la desviación estándar de una dimensión.
- No estás probando ninguna hipótesis; quieres un [intervalo de confianza](learn:confidence-intervals-explained) lo bastante estrecho para ser útil.
- Quieres justificar un tamaño de muestra en un protocolo de validación o de estudio.

## Cómo funciona

**Media.** Un intervalo de confianza de 95% para una media es x̄ ± t s/√n. Igualando la mitad del ancho a E con una σ de planeación:

```formula
n = ( z₁₋α/₂ σ / E )²          (σ conocida)
t₁₋α/₂, n−1 σ / √n ≤ E          (σ estimada: buscar n)
```

La versión t da una n un poco mayor. Ambas dan un intervalo cuya mitad del ancho es de unos E en promedio; como s varía de muestra a muestra, la mitad de los estudios saldrá un poco más ancha. Si necesitas asegurar que el intervalo no será más ancho que E, hace falta una n mayor (ver el ejemplo).

**Proporción.** Con la aproximación normal,

```formula
n = z²₁₋α/₂ p (1 − p) / E²
```

p(1 − p) es máxima en p = 0.5, así que usa p = 0.5 cuando no tienes idea de la tasa. Con tasas menores que 10%, o cuando n·p es pequeño, el intervalo normal es malo; usa un intervalo de Wilson o exacto (Clopper-Pearson) y revisa su ancho con la n planeada.

**Desviación estándar.** El intervalo de 95% para σ no es simétrico:

```formula
s √( (n − 1) / χ²₀.₉₇₅, n−1 )  ≤  σ  ≤  s √( (n − 1) / χ²₀.₀₂₅, n−1 )
```

Los factores solo dependen de n, así que puedes elegir n con una tabla de ellos. El factor superior es el que manda.

| n | Factor inferior | Factor superior |
| --- | --- | --- |
| 10 | 0.688 | 1.826 |
| 20 | 0.760 | 1.461 |
| 30 | 0.796 | 1.344 |
| 50 | 0.835 | 1.246 |
| 70 | 0.857 | 1.200 |
| 100 | 0.878 | 1.162 |

## Ejemplo

Una planta arranca una celda de ensamble nueva y quiere tres cifras base, cada una con 95% de confianza.

**Tiempo de ciclo medio con ±1.0 s.** Las corridas de prueba sugieren σ ≈ 4.0 s. La fórmula z da (1.960 × 4.0 / 1.0)² = 61.5, o sea 62 ciclos. Con t, 63 ciclos dan un margen de 1.007 s y **64 ciclos dan 0.999 s**, así que planea 64. Ese es el margen que puedes esperar, no garantizar: con 64 ciclos hay solo cerca de 53% de probabilidad de que el intervalo obtenido quede dentro de ±1.0 s. Para 90% de probabilidad necesitas 77 ciclos.

**Tasa de retrabajo con ±3 puntos porcentuales.** Sin una estimación previa, usa p = 0.5: 1.960² × 0.25 / 0.03² = 1,067.1, o sea 1,068 ensambles. Si celdas parecidas corren cerca de 10% de retrabajo, p = 0.10 da 384.1, o sea 385. Una estimación previa vale la pena.

**Desviación estándar de un par de apriete con ±20%.** En la tabla, el factor superior baja a 1.200 con n = 70, donde el factor inferior es 0.857. Así, 70 lecturas de par dan un intervalo de 95% de 0.86s a 1.20s.

```chart
{"type": "lines", "title": "Margen de error de un intervalo de 95% para una media, en unidades de σ", "x": ["5", "10", "20", "30", "50", "75", "100"], "series": [{"name": "σ estimada (t)", "y": [1.242, 0.715, 0.468, 0.373, 0.284, 0.23, 0.198]}, {"name": "σ conocida (z)", "y": [0.877, 0.62, 0.438, 0.358, 0.277, 0.226, 0.196]}], "xLabel": "Tamaño de muestra n", "yLabel": "Margen de error (× σ)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Para precisar el tiempo de ciclo promedio a cerca de 1 segundo, planea 64 ciclos, si los ciclos suelen dispersarse 4 segundos. Para la tasa de retrabajo a 3 puntos porcentuales, se necesitan 1,068 ensambles si no sabes nada de antemano, pero solo 385 si celdas parecidas corren cerca de 10%, así que una estimación previa vale la pena. Precisar la dispersión misma sale caro: 70 lecturas de par todavía la dejan incierta por cerca de 15 a 20%. Reducir la distancia a la mitad requiere cuatro veces más unidades, y una estimación de la dispersión demasiado baja deja el plan corto, así que estima con cautela.

### Los detalles

- **Lo que imprime StatLab.** Estadísticas › Potencia y tamaño de muestra › Tamaño de muestra para estimación busca la n más chica cuyo intervalo, el que StatLab reporta para ese parámetro, queda dentro del margen: t para una media con σ estimada (64 ciclos, un margen de 0.999 s, como arriba), el intervalo exacto (Clopper-Pearson) para una proporción y el intervalo ji cuadrada para una desviación estándar (70 lecturas dan −0.143σ y +0.1999σ). El intervalo exacto es más ancho que el normal, así que para la tasa de retrabajo pide 1,098 ensambles con p = 0.5 y 492 con p = 0.10, donde la fórmula normal da 1,068 y 385; a cambio, el margen se cumple de los dos lados, incluso para eventos raros.
- **La precisión mejora con √n.** Reducir el margen de error a la mitad cuesta cuatro veces la muestra: pasar de n = 25 a 100 baja el margen de una media de unos 0.41σ a 0.20σ.
- **Las muestras chicas salen caras de otra manera.** Por debajo de unos 10 valores, el multiplicador t crece rápido; por eso las dos curvas se separan a la izquierda.
- **Las desviaciones estándar necesitan muestras grandes.** Incluso 70 valores dejan una banda de ±15 a 20% sobre σ. Tenlo presente cuando se calcula un índice de capacidad con 30 piezas.
- **El valor de planeación es lo que más pesa.** n crece con σ² (o con p(1 − p)); una σ de planeación 20% baja da una muestra cerca de 36% más chica de lo necesario.

## Errores comunes

- **Usar la fórmula de tamaño de muestra de una prueba para una estimación, o al revés.** Una prueba necesita α, potencia y una diferencia; una estimación solo necesita un nivel de confianza y un margen.
- **Olvidar que las unidades deben ser independientes y representativas.** Sesenta y cuatro ciclos consecutivos de un operador en una mañana estiman esa mañana, no la celda.
- **Reportar la estimación sin el intervalo.** El objetivo de planear para ±E es reportar ±E.
- **Aplicar la fórmula de proporción a eventos raros.** Con p = 1% y n = 400 esperas cuatro eventos, y el intervalo normal hasta puede bajar de cero.

## Preguntas frecuentes

### ¿Por qué el margen de error de una media usa t y no z?

Porque σ se estima con los mismos datos. Con muestras grandes t y z coinciden; con muestras chicas t es mayor y el intervalo más ancho.

### ¿Qué nivel de confianza uso?

95% es lo usual. 90% da una n menor para el mismo margen; 99% una mayor, unas 1.7 veces el tamaño de 95% para una media.

### ¿Puedo estimar varias cosas con una sola muestra?

Sí. Dimensiona la muestra para la cantidad más exigente, normalmente la proporción o la desviación estándar, y las demás saldrán más precisas de lo requerido.

### ¿En qué se distingue de un intervalo de tolerancia?

Un intervalo de confianza estima un parámetro como la media. Un intervalo de tolerancia acota una proporción de los valores individuales. Consulta [tamaño de muestra para intervalos de tolerancia](learn:sample-size-for-tolerance-intervals).
