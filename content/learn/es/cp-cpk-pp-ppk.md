---
title: Cp, Cpk, Pp y Ppk: diferencias y cómo calcularlos
description: En qué se diferencian Cp, Cpk, Pp y Ppk, qué desviación estándar usa cada uno y qué indican las diferencias entre ellos, con un ejemplo de un proceso que se desplaza.
slug: cp-cpk-pp-ppk
category: capability
tools:
related: process-capability-explained, sigma-level-ppm-dpmo, capability-analysis-normal, capability-summary, xbar-r-chart
updated: 2026-12-02
---

**Cp y Cpk miden lo que un proceso puede hacer a corto plazo, con la variación dentro de los subgrupos; Pp y Ppk miden lo que realmente entregó a lo largo del tiempo, con la variación global de todos los datos.** En cada par, la versión sin "k" (Cp, Pp) solo compara el ancho de la dispersión con la tolerancia, y la versión con "k" (Cpk, Ppk) también toma en cuenta qué tan centrado está el proceso. Cuando los cuatro son parecidos, el proceso es estable y está centrado. Cuando difieren, las diferencias te dicen si trabajar en el centrado, en la estabilidad o en la dispersión misma.

## En palabras sencillas

Estos cuatro índices preguntan qué tan bien caben las piezas de un proceso dentro de la especificación, cada uno de manera distinta. Cp y Cpk miran el corto plazo, la variación entre piezas hechas una cerca de otra; Pp y Ppk miran todo lo que el proceso entregó con el tiempo, incluido su corrimiento. Las versiones sin la letra k comparan solo el ancho de la dispersión con la tolerancia; las versiones con k cuentan además qué tan lejos del centro está el promedio. Cuando los cuatro se parecen, el proceso es estable y está centrado; las diferencias entre ellos te dicen qué corregir.

## Los cuatro índices de un vistazo

| Índice | Desviación estándar que usa | ¿Considera el centrado? | Pregunta que responde |
| --- | --- | --- | --- |
| Cp | Dentro de los subgrupos | No | ¿El proceso cabría en la tolerancia si estuviera centrado y estable? |
| Cpk | Dentro de los subgrupos | Sí | ¿Qué tan cerca está el límite más cercano, en términos de corto plazo? |
| Pp | Global | No | ¿La dispersión total observada cabe en la tolerancia? |
| Ppk | Global | Sí | ¿Qué tan cerca llegó la producción al límite más cercano en el periodo? |

```formula
Cp  = (LSE − LIE) / (6 σ_dentro)
Cpk = mín(LSE − x̄, x̄ − LIE) / (3 σ_dentro)
Pp  = (LSE − LIE) / (6 σ_global)
Ppk = mín(LSE − x̄, x̄ − LIE) / (3 σ_global)
```

Algunas fuentes llaman a Cp y Cpk "capacidad" y a Pp y Ppk "desempeño". Las fórmulas son iguales salvo por σ.

## Desviación estándar dentro y global

La **σ dentro de los subgrupos** describe la variación entre piezas hechas casi al mismo tiempo. Con subgrupos, es la **desviación estándar combinada** (*pooled*): las desviaciones al cuadrado de cada valor respecto a la media de su propio subgrupo, sumadas sobre todos los subgrupos, divididas entre los grados de libertad totales, Σ(nᵢ − 1), y con raíz cuadrada.

```formula
σ_dentro = √( ΣᵢΣⱼ (xᵢⱼ − x̄ᵢ)² / Σᵢ(nᵢ − 1) )
```

Algunos programas además la dividen entre una pequeña constante de corrección de sesgo, c₄, evaluada en los grados de libertad más uno; otros estiman σ_dentro con R̄ / d₂. Para valores individuales, σ_dentro es el rango móvil promedio dividido entre 1.128. Estas elecciones cambian el resultado unos cuantos por ciento como mucho cuando los datos se comportan bien.

La **σ global** es la desviación estándar muestral de todos los valores juntos, sin tomar en cuenta los subgrupos. Incluye la variación dentro de los subgrupos más cualquier desplazamiento o deriva entre ellos.

Así que σ_global es más o menos igual a σ_dentro en un proceso estable, y mayor cuando el proceso se mueve entre subgrupos. Por eso Pp y Ppk nunca son mucho más altos que Cp y Cpk, y muchas veces son más bajos.

## Ejemplo: un proceso de moldeo que se desplaza

Una celda de moldeo produce clips de plástico con una especificación de longitud de 24.00 ± 0.30 mm (LIE 23.70, LSE 24.30). Cada dos horas, el técnico mide 4 clips consecutivos. Estos son 10 subgrupos:

| Subgrupo | Clip 1 | Clip 2 | Clip 3 | Clip 4 | Media |
| --- | --- | --- | --- | --- | --- |
| 1 | 24.11 | 24.05 | 24.04 | 24.02 | 24.0550 |
| 2 | 24.04 | 24.01 | 24.05 | 23.99 | 24.0225 |
| 3 | 24.03 | 23.98 | 24.07 | 24.03 | 24.0275 |
| 4 | 23.92 | 23.92 | 23.85 | 23.94 | 23.9075 |
| 5 | 24.26 | 24.08 | 24.07 | 24.08 | 24.1225 |
| 6 | 24.16 | 24.13 | 24.17 | 24.15 | 24.1525 |
| 7 | 24.04 | 24.04 | 24.02 | 24.07 | 24.0425 |
| 8 | 24.04 | 24.08 | 24.11 | 24.19 | 24.1050 |
| 9 | 24.03 | 24.01 | 24.04 | 24.12 | 24.0500 |
| 10 | 24.01 | 24.08 | 23.92 | 24.07 | 24.0200 |

```chart
{"type": "lines", "title": "Medias de subgrupo de la longitud de clips", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], "series": [{"name": "Media del subgrupo", "y": [24.055, 24.0225, 24.0275, 23.9075, 24.1225, 24.1525, 24.0425, 24.105, 24.05, 24.02]}], "xLabel": "Subgrupo", "yLabel": "Longitud (mm)"}
```

Los clips dentro de un subgrupo se parecen entre sí, pero las medias de subgrupo se mueven de 23.91 mm (subgrupo 4) a 24.15 mm (subgrupo 6). Los cálculos:

- Media global: x̄ = **24.0505 mm**.
- σ dentro: las desviaciones al cuadrado respecto a la media de cada subgrupo suman 0.07825 con 10 × 3 = 30 grados de libertad, así que σ_dentro = √(0.07825 / 30) = **0.0511 mm**.
- σ global: la desviación estándar muestral de los 40 clips es **0.0790 mm**.

El límite más cercano es el LSE: 24.30 − 24.0505 = 0.2495 mm.

```formula
Cp  = 0.60 / (6 × 0.0511) = 1.96
Cpk = 0.2495 / (3 × 0.0511) = 1.63
Pp  = 0.60 / (6 × 0.0790) = 1.27
Ppk = 0.2495 / (3 × 0.0790) = 1.05
```

Si divides la desviación estándar combinada entre c₄(31), para sus 30 grados de libertad (0.9917), σ_dentro queda en 0.0515 y Cp y Cpk en 1.94 y 1.61. StatLab lo hace de forma predeterminada (**Usar constantes de insesgamiento (c4)**), así que da 1.94 y 1.61; desactiva la opción para obtener 1.96 y 1.63. Las conclusiones no cambian.

La fracción esperada fuera de especificación cuenta la misma historia en partes por millón. Con σ_dentro, el proceso produciría unas 0.5 PPM. Con σ_global, que es lo que realmente recibió el cliente, produce unas 800 PPM, casi todas arriba del LSE.

## Cómo leer los cuatro juntos

**Cp contra Cpk (1.96 contra 1.63).** La media está 0.05 mm arriba del nominal, lo que cuesta un tercio de punto. Centrar ayudaría, pero no es el problema principal.

**Cpk contra Ppk (1.63 contra 1.05).** Esta es la diferencia grande. A corto plazo, el proceso es muy capaz. A lo largo de los diez subgrupos, la media se movió lo suficiente para desperdiciar la mayor parte de ese potencial. Lo que limita este proceso es la deriva entre subgrupos, no la dispersión dentro de ellos. Una [gráfica Xbarra-R](learn:xbar-r-chart) de estos subgrupos lo mostraría como puntos fuera de los límites. En este caso el equipo encontró que el controlador de temperatura del molde oscilaba varios grados; ajustarlo es la mejora que hay que hacer.

Algunos patrones típicos:

| Patrón | Qué significa | Dónde trabajar |
| --- | --- | --- |
| Cp ≈ Cpk ≈ Pp ≈ Ppk, todos altos | Estable, centrado, capaz | Mantenerlo así; considerar reducir la inspección |
| Cp ≈ Pp altos, Cpk ≈ Ppk más bajos | Estable pero descentrado | Ajustar la media |
| Cp y Cpk altos, Pp y Ppk mucho más bajos | Capaz a corto plazo, pero se desplaza o deriva | Encontrar y eliminar las causas especiales entre subgrupos |
| Los cuatro bajos y parecidos | Estable pero con demasiada variación por causas comunes | Reducir la variación: cambiar el proceso |
| Ppk mayor que Cpk | Suele indicar subgrupos mal formados o muy pocos datos | Revisar los subgrupos y el cálculo |

## ¿Qué índice conviene reportar?

Reporta ambos pares, con el tamaño de muestra y el periodo. El Cpk dice lo que el proceso puede hacer si lo mantienes estable; el Ppk dice lo que está recibiendo el cliente. Una diferencia grande entre ellos es en sí misma un resultado clave.

Muchas veces el cliente especifica uno. En la proveeduría automotriz, un estudio preliminar de una pieza nueva suele pedir Ppk, y la producción continua Cpk, junto con evidencia de que el proceso es estable. Sigue la definición del cliente, incluida la estimación de σ que espera.

Observa que el Cpk solo tiene sentido cuando el proceso es estable, porque solo entonces σ_dentro representa a todo el proceso. Si el proceso es inestable, el Ppk describe el pasado pero no puede predecir el futuro, y ningún índice debe usarse para prometer una tasa de defectos.

## Errores comunes

- **Llamar "Cpk" a cualquier número de capacidad.** Un Cpk calculado con la desviación estándar global en realidad es un Ppk. Di qué σ usaste.
- **Formar subgrupos con piezas fabricadas muy separadas en el tiempo.** La variación dentro del subgrupo incluye entonces la deriva, y Cp, Cpk, Pp y Ppk se parecen todos por la razón equivocada.
- **Mezclar flujos en un subgrupo.** Cuatro clips de cuatro cavidades inflan σ_dentro con las diferencias entre cavidades.
- **Reportar el Cpk de procesos inestables.** Exagera lo que recibe el cliente, a veces por mucho, como en el ejemplo.
- **Comparar índices calculados con distintas estimaciones de σ o tamaños de muestra muy distintos** y tomar las diferencias pequeñas como reales.

## Preguntas frecuentes

### ¿El Ppk puede ser mayor que el Cpk?

En teoría, solo por azar, ya que la desviación estándar global incluye la variación dentro de los subgrupos. En la práctica ocurre con muy pocos subgrupos o cuando los subgrupos se forman de modo que su dispersión interna es mayor que la variación entre ellos, por ejemplo mezclando flujos dentro de cada subgrupo.

### ¿Por qué otro programa me da un Cpk diferente?

Los programas difieren en cómo estiman σ_dentro: desviación estándar combinada con o sin la corrección c₄, R̄ / d₂ o S̄ / c₄. También pueden usar opciones predeterminadas distintas para datos individuales. Las diferencias suelen ser de unos cuantos por ciento; revisa el método antes de comparar.

### ¿El Ppk es lo mismo que el Cpk con la desviación estándar global?

Sí. Esa es exactamente su definición. La diferencia es solo qué σ entra en la misma fórmula.

### ¿Qué es la "k" de Cpk?

Viene de un factor, que suele escribirse k, que mide qué tan lejos está la media del centro de la tolerancia como fracción de la mitad de la tolerancia. Cpk = Cp × (1 − k). Cuando el proceso está centrado, k = 0 y Cpk = Cp.
