---
title: Prueba de 1 varianza: prueba chi-cuadrada de la desviación
description: Cómo probar la desviación estándar de un proceso contra un requisito con la prueba chi-cuadrada, su intervalo, el método de Bonett y un ejemplo.
slug: prueba-de-1-varianza
category: basic-statistics
tools: stat.basic.one-variance
related: two-variances-test, sample-size-1-variance, normality-test, capability-analysis-normal, graphical-summary, test-for-equal-variances
updated: 2026-12-02
---

La **prueba de 1 varianza** revisa si la desviación estándar (o la varianza) de un proceso difiere de un valor declarado. La versión clásica es la **prueba chi-cuadrada**, que compara la varianza de la muestra con la varianza objetivo y da un valor p y un intervalo exactos cuando los datos son normales. Como es sensible a los datos no normales, una buena herramienta también ofrece el **método de Bonett**, que sigue siendo confiable cuando la distribución tiene colas más pesadas o más ligeras que la normal.

## En palabras sencillas

A veces la pregunta no es dónde está centrado un proceso sino qué tan parejo es. Esta prueba revisa si la dispersión de un proceso, su desviación estándar, la distancia típica de un valor al promedio, difiere de un valor fijado, como la mayor dispersión que puede absorber una tolerancia. También da el rango donde probablemente está la dispersión verdadera. Un método supone datos en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él); otro, el de Bonett, sigue siendo confiable cuando no lo son.

## Cuándo usarla

- Un proceso debe mantener una desviación estándar máxima, por ejemplo para alcanzar una meta de capacidad, y quieres evidencia de que lo logra.
- Estás calificando una máquina, un dispositivo o un proveedor nuevo por su consistencia, no solo por su media.
- Quieres un intervalo de confianza para σ para juzgar con qué precisión una muestra estima la dispersión del proceso.
- Para comparar la dispersión de dos grupos, usa la [prueba de 2 varianzas](learn:two-variances-test).

## Cómo funciona

Hipótesis, con σ la desviación estándar del proceso y σ₀ el valor declarado:

- H₀: σ = σ₀.
- H₁: σ ≠ σ₀, o σ < σ₀, o σ > σ₀.

Para demostrar que un proceso es lo bastante consistente, la alternativa suele ser σ < σ₀: la carga de la prueba recae en el proceso.

**Prueba chi-cuadrada.** Con s la desviación estándar de la muestra:

```formula
χ² = (n − 1) s² / σ₀²,   gl = n − 1
```

Para H₁: σ < σ₀, el valor p es la cola inferior P(χ²ₙ₋₁ ≤ χ²). Para H₁: σ > σ₀ es la cola superior, y en una prueba bilateral el doble de la cola más pequeña.

El intervalo de confianza para σ es:

```formula
s · √((n − 1) / χ²(1 − α/2, n − 1))  ≤  σ  ≤  s · √((n − 1) / χ²(α/2, n − 1))
```

El método chi-cuadrada supone datos normales y no es robusto: las colas pesadas lo hacen rechazar de más, las colas ligeras de menos, y el problema no desaparece con muestras grandes.

El **método de Bonett** ajusta el intervalo con una estimación de la curtosis de los datos, así que su cobertura se mantiene cerca del nivel declarado para una gran variedad de formas. Con datos normales da casi la misma respuesta que el método chi-cuadrada. Cuando la [prueba de normalidad](learn:normality-test) falla, o esperas colas pesadas, prefiere el de Bonett.

## Ejemplo

Una celda de rectificado termina pernos de pistón a un diámetro de 18.000 ± 0.008 mm. Para lograr un Cp de al menos 1.33 con una tolerancia de 16 µm de ancho, la desviación estándar debe ser cuando mucho 16/(6 × 1.33) = 2.0 µm. Después de reconstruir el husillo de la rectificadora, un ingeniero de calidad mide 25 pernos consecutivos y registra cada uno como desviación respecto a 18.000 mm, en µm:

| Desviación (µm) | | | | |
| --- | --- | --- | --- | --- |
| −1.1 | 0.5 | 0.0 | 0.1 | 0.4 |
| −0.6 | −2.2 | 0.0 | −1.1 | 2.7 |
| 0.0 | 2.9 | 0.8 | 2.0 | 0.1 |
| −1.1 | 1.3 | 2.2 | −0.7 | 1.2 |
| −0.6 | 0.5 | −2.5 | 2.5 | 1.2 |

```chart
{"type": "histogram", "title": "Desviación del diámetro de los pernos después de reconstruir el husillo", "values": [-1.1, 0.5, 0.0, 0.1, 0.4, -0.6, -2.2, 0.0, -1.1, 2.7, 0.0, 2.9, 0.8, 2.0, 0.1, -1.1, 1.3, 2.2, -0.7, 1.2, -0.6, 0.5, -2.5, 2.5, 1.2], "lsl": -8, "usl": 8, "target": 0, "xLabel": "Desviación respecto a 18.000 mm (µm)"}
```

La desviación estándar de la muestra es s = 1.439 µm. El ingeniero prueba H₀: σ = 2.0 contra H₁: σ < 2.0 con α = 0.05:

- χ² = 24 × 1.439² / 2.0² = 24 × 2.0717 / 4 = 12.43, con 24 grados de libertad.
- Valor p = P(χ²₂₄ ≤ 12.43) = 0.025.
- Cota superior unilateral de 95%: σ ≤ 1.439 × √(24/13.848) = 1.895 µm, donde 13.848 es el percentil 5 de χ²₂₄.
- IC bilateral de 95% para σ: 1.124 a 2.002 µm.

Una prueba de Anderson–Darling da p = 0.71, así que el supuesto de normalidad del método chi-cuadrada es razonable con estos datos.

## Cómo interpretar los resultados

### En palabras sencillas

Los 25 pernos tienen una desviación estándar, la distancia típica de un perno al promedio, de cerca de 1.44 micrómetros, debajo de los 2.0 que puede absorber la tolerancia. El valor p, la probabilidad de una dispersión así de pequeña si la dispersión verdadera fuera en realidad 2.0, es 0.025, debajo del umbral usual de 0.05, así que la rectificadora reconstruida cumple el requisito de uniformidad. El número a reportar es el límite superior: la dispersión verdadera muy probablemente es de 1.9 micrómetros o menos, lo que todavía deja al proceso holgadamente dentro de la tolerancia. Una muestra más grande acercaría ese límite a los 1.44 observados.

### Los detalles

- **El valor p** de 0.025 está debajo de 0.05, así que los datos respaldan que σ es menor que 2.0 µm. La rectificadora reconstruida cumple el requisito de consistencia.
- **La cota superior es el número que hay que reportar.** Con 95% de confianza, σ es cuando mucho 1.895 µm. En términos de capacidad, un proceso centrado con esa σ tiene un Cp de al menos 16/(6 × 1.895) = 1.41.
- **El intervalo bilateral llega a 2.002.** No es una contradicción: pone 2.5% en cada cola, mientras que la prueba unilateral pone todo el 5% del lado que importa. Decide cuál necesitas antes de tomar los datos.
- **La estimación puntual es mejor que la cota.** s = 1.44 µm corresponde a un Cp ≈ 1.85. La brecha entre 1.85 y 1.41 es el precio de una muestra de 25; una muestra más grande la reduce.

## Errores comunes

- **Usar la prueba chi-cuadrada con datos asimétricos o de colas pesadas.** Puede equivocarse mucho aun con muestras grandes. Revisa la normalidad y usa el método de Bonett si tienes dudas.
- **Probar en la dirección equivocada.** Si quieres demostrar que σ es lo bastante pequeña, H₁ debe ser σ < σ₀. Probar H₁: σ ≠ σ₀ y no rechazar no demuestra nada.
- **Medir con un instrumento demasiado burdo.** Si la resolución o la repetibilidad del instrumento se acercan a la σ del proceso, la prueba mide el instrumento. Revisa primero el [sistema de medición](learn:measurement-system-analysis-explained).
- **Creer que unas piezas consecutivas cuentan toda la historia.** 25 pernos seguidos muestran la dispersión de corto plazo. El desgaste de la herramienta y los cambios de un día a otro agregan variación que una corrida corta no ve.

## Preguntas frecuentes

### ¿Pruebo la varianza o la desviación estándar?

Es la misma prueba, porque σ < σ₀ exactamente cuando σ² < σ₀². Reporta la desviación estándar, porque está en las unidades de la medición y es más fácil de comparar con una tolerancia.

### ¿Por qué el intervalo de confianza para σ no es simétrico?

La distribución chi-cuadrada está sesgada a la derecha, así que el intervalo se extiende más arriba de s que abajo. El sesgo es mayor con muestras pequeñas.

### ¿Cuándo uso el método de Bonett en lugar de la prueba chi-cuadrada?

Siempre que los datos puedan no ser normales: una prueba de normalidad fallida, un proceso que se sabe asimétrico o valores atípicos visibles. Con datos normales los dos dan casi la misma respuesta, así que el de Bonett es una opción segura.

### ¿Cuántas piezas necesito para mostrar que σ está debajo de un límite?

Depende de qué tan abajo del límite esté la σ real. Si σ está apenas debajo de σ₀, necesitas muchas piezas. Consulta [tamaño de muestra para 1 varianza](learn:sample-size-1-variance).
