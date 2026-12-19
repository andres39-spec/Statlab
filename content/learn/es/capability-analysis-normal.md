---
title: Análisis de capacidad de proceso: Cp, Cpk, Pp y Ppk paso a paso
description: Cómo un análisis de capacidad normal compara la dispersión de tu proceso con la especificación, con Cp, Cpk, Pp, Ppk, Cpm y PPM esperadas para 30 piezas.
slug: analisis-de-capacidad-normal
category: capability
tools: stat.quality.capability.normal
related: capability-summary, cp-cpk-pp-ppk, process-capability-explained, normality-test, sigma-level-ppm-dpmo, capability-analysis-nonnormal
updated: 2026-12-03
---

Un **análisis de capacidad normal** te dice si un proceso estable puede mantener su producción dentro de los límites de especificación. Ajusta una distribución normal a tus mediciones, compara su dispersión con la tolerancia y reporta índices de capacidad (Cp, Cpk, Pp, Ppk, Cpm) y las partes por millón (PPM) esperadas fuera de especificación. Supone que los datos vienen de un proceso estable y que siguen razonablemente bien una distribución normal.

## En palabras sencillas

Un análisis de capacidad pregunta si un proceso estable puede mantener sus piezas dentro de la especificación. Mide la dispersión del proceso, la compara con el ancho que permite la especificación y revisa qué tan cerca de cada límite está el promedio. La respuesta viene en índices, donde 1.33 o más es la meta usual, y en el número de piezas por millón que se esperan fuera de los límites. Supone que el proceso es estable y que sus mediciones se reúnen en forma de campana, la mayoría cerca del centro y menos más lejos.

## Cuándo usarlo

- Necesitas demostrar a un cliente o en un proceso de aprobación que una característica es capaz, por lo general con Cpk o Ppk de al menos 1.33 o 1.67.
- Quieres una línea base antes de un proyecto de mejora, o la prueba de que el cambio funcionó.
- Las mediciones son continuas, el proceso está bajo control estadístico en una [gráfica de control](learn:control-charts-explained) y una [prueba de normalidad](learn:normality-test) o gráfica de probabilidad no muestra un alejamiento fuerte de la normal.
- Si los datos están claramente sesgados o acotados, usa un [análisis de capacidad no normal](learn:capability-analysis-nonnormal) o una transformación.

## Cómo funciona

Le das al análisis las mediciones, los límites inferior y superior de especificación (LIE, LSE) y, si quieres, un objetivo T. Estima dos desviaciones estándar:

- **σ dentro** mide la variación de corto plazo, dentro de los subgrupos. Con subgrupos, lo usual es la desviación estándar combinada (pooled: la raíz cuadrada del promedio de las varianzas de los subgrupos, ponderado por grados de libertad) dividida entre la constante de insesgamiento c₄, que corrige su ligera tendencia a salir baja. Con datos individuales es MR̄/1.128, el rango móvil promedio dividido entre d₂. El rango promedio entre d₂ (R̄/d₂) y la desviación estándar promedio entre c₄ (S̄/c₄) son alternativas comunes, y StatLab te deja elegir.
- **σ general** es la desviación estándar muestral de todos los valores. Incluye los cambios entre subgrupos además de la variación dentro de ellos.

Los índices potenciales (dentro) usan σ dentro:

```formula
Cp = (LSE − LIE) / (6σ_dentro)
Cpk = mín(LSE − x̄, x̄ − LIE) / (3σ_dentro)
```

Pp y Ppk son las mismas fórmulas con σ general. Cpk y Ppk solo miran el límite más cercano, así que bajan cuando la media se aleja del centro. Cpm además penaliza la distancia al objetivo:

```formula
Cpm = mín(T − LIE, LSE − T) / (3 √(Σ(x − T)² / N))
```

La raíz cuadrada es la dispersión de los valores alrededor del objetivo y no de su media, así que crece cuando la media se aleja de T. Cuando el objetivo está a la mitad de la tolerancia, el numerador es media tolerancia y Cpm = (LSE − LIE) / (6 √(Σ(x − T)² / N)). Las definiciones varían un poco entre referencias (N o N − 1, variación dentro o general); esta es la usual. Las PPM esperadas son el área de la curva normal ajustada fuera de cada límite, por un millón: PPM sobre el LSE = (1 − Φ((LSE − x̄)/σ)) × 10⁶, donde Φ es la distribución acumulada normal estándar.

## Ejemplo

Un torno fabrica pernos para válvulas hidráulicas con una especificación de diámetro de 8.000 ± 0.030 mm, así que LIE = 7.970, LSE = 8.030 y el objetivo es 8.000. Cada hora un operador mide cinco pernos consecutivos. Aquí hay seis subgrupos (30 pernos, en mm). Un estudio real debería tener más datos (ve las preguntas al final), pero la aritmética es la misma.

| Subgrupo | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- |
| 1 | 8.011 | 8.007 | 8.012 | 7.995 | 8.017 |
| 2 | 8.010 | 8.016 | 8.010 | 8.009 | 8.014 |
| 3 | 8.016 | 8.009 | 8.010 | 8.015 | 8.005 |
| 4 | 7.996 | 8.008 | 8.001 | 7.993 | 8.000 |
| 5 | 8.003 | 7.998 | 7.996 | 8.006 | 8.012 |
| 6 | 8.004 | 8.001 | 8.008 | 8.010 | 8.003 |

La media de los 30 pernos es x̄ = 8.0065 mm. La desviación estándar combinada dentro de subgrupos es 0.005560 mm; dividida entre c₄ = 0.9896 (por sus 24 grados de libertad) da σ dentro = 0.005618 mm. La desviación estándar general es 0.006720 mm.

```chart
{"type": "histogram", "title": "Diámetro de pernos contra la especificación", "values": [8.011, 8.007, 8.012, 7.995, 8.017, 8.010, 8.016, 8.010, 8.009, 8.014, 8.016, 8.009, 8.010, 8.015, 8.005, 7.996, 8.008, 8.001, 7.993, 8.000, 8.003, 7.998, 7.996, 8.006, 8.012, 8.004, 8.001, 8.008, 8.010, 8.003], "lsl": 7.97, "usl": 8.03, "target": 8, "xLabel": "Diámetro (mm)"}
```

Los índices dentro, paso a paso:

- Cp = 0.060 / (6 × 0.005618) = 1.78
- CPU = (8.030 − 8.0065) / (3 × 0.005618) = 1.39 y CPL = (8.0065 − 7.970) / (3 × 0.005618) = 2.17, así que Cpk = 1.39

Con σ general = 0.006720, Pp = 1.49 y Ppk = 1.17. Para Cpm, la dispersión alrededor del objetivo es √(Σ(x − 8.000)² / 30) = 0.009268 mm, así que Cpm = 0.030 / (3 × 0.009268) = 1.08.

| | Índice | PPM sobre el LSE | PPM total |
| --- | --- | --- | --- |
| Dentro | Cp 1.78, Cpk 1.39 | 14.4 | 14.4 |
| General | Pp 1.49, Ppk 1.17 | 235 | 235 |

Ninguno de los 30 pernos está fuera de especificación, así que las PPM observadas son 0.

## Cómo interpretar los resultados

### En palabras sencillas

La dispersión de los pernos cabría con holgura en la especificación, un índice de 1.78, si el promedio estuviera en el objetivo, pero el promedio está 0.0065 mm arriba, hacia el límite superior, lo que baja el índice a 1.39. A lo largo del turno los promedios de cada hora además se mueven, así que el índice de largo plazo es 1.17, abajo de la meta usual de 1.33, con unos 235 pernos por millón esperados arriba del límite. Primero vuelve a centrar la herramienta y luego busca qué mueve el promedio de hora en hora, como el desgaste o el calentamiento.

### Los detalles

- **Cp contra Cpk.** Cp es 1.78 pero Cpk solo 1.39. La dispersión cabría con holgura en la tolerancia si el proceso estuviera centrado; la media está 0.0065 mm por encima del objetivo, hacia el LSE. Recentrar el ajuste de la herramienta es la ganancia más barata.
- **Cpk contra Ppk.** Cpk (1.39) está claramente por encima de Ppk (1.17). La diferencia viene de que las medias de los subgrupos se mueven: el subgrupo 4 promedia 7.9996 y el subgrupo 2 promedia 8.0118. Dentro de una hora el proceso es capaz; a lo largo del turno no llega a 1.33. Busca la causa de los cambios de hora a hora (desgaste de herramienta, calentamiento, ajustes) en la [gráfica Xbarra-R](learn:xbar-r-chart), que el [resumen de capacidad](learn:capability-summary) dibuja junto a los índices.
- **Cpm.** Con 1.08 es el índice más bajo, porque cuenta la dispersión y también la distancia al objetivo.
- **PPM esperadas.** Unas 14 PPM a corto plazo y unas 235 PPM a largo plazo, todas en el límite superior. Consulta [nivel sigma, PPM y DPMO](learn:sigma-level-ppm-dpmo) para pasarlas a otras escalas.
- **PPM observadas.** Cero de 30 dice poco; necesitarías miles de piezas para observar tasas de unos cientos de PPM.

## Errores comunes

- **Calcular la capacidad de un proceso inestable.** Si la gráfica de control muestra causas especiales, los índices no predicen nada. Primero estabiliza el proceso.
- **Ignorar la forma.** Las PPM salen de las colas de la curva normal. Un proceso sesgado puede tener un buen Cpk y aun así producir muchos defectos en su cola larga. Revisa la normalidad primero.
- **Confundir Cpk y Ppk.** Los clientes suelen pedir uno en particular. Cpk describe el potencial de corto plazo; Ppk describe lo que realmente se embarcó durante el periodo del estudio.
- **Confiar en una muestra pequeña.** Con 30 valores, el intervalo de confianza del 95% para Ppk va aquí de 0.84 a 1.49 aproximadamente (aproximación de Bissell). Reporta el intervalo o junta más datos.
- **Usar límites del plano que no son los reales.** Una característica unilateral (como un descentramiento máximo) solo tiene LSE; captura solo ese límite y el análisis reporta solo CPU, PPU y las PPM superiores.

## Preguntas frecuentes

### ¿Qué es un buen Cpk?

Un mínimo común es 1.33, que pone el límite más cercano a cuatro desviaciones estándar de la media. Muchos clientes automotrices y médicos piden 1.67 para procesos nuevos o características críticas. El número correcto es el que piden los requisitos de tu cliente.

### ¿Por qué Ppk es menor que Cpk?

Porque σ general incluye la variación entre subgrupos, como derivas y saltos en el tiempo, y σ dentro no. Una diferencia grande significa que el proceso cambia de un subgrupo al siguiente; una diferencia pequeña significa que la dispersión de corto y largo plazo es casi la misma.

### ¿Cuántas mediciones necesito?

Una guía común es al menos 100, de al menos 20 a 25 subgrupos repartidos en la producción normal. Con menos valores los intervalos de confianza son muy anchos: en este ejemplo, 100 valores reducirían el intervalo de Ppk a aproximadamente 0.99 a 1.34.

### ¿Puede ser negativo el Cpk?

Sí. Si la media está fuera de los límites de especificación, la distancia al límite más cercano es negativa, y Cpk también. Ese proceso produce sobre todo piezas malas.

### ¿Por qué dos programas dan un Cpk un poco distinto con los mismos datos?

Pueden estimar σ dentro de forma distinta: desviación estándar combinada con o sin la constante c₄, rango promedio entre d₂ o rango móvil promedio. En este ejemplo, Cpk es 1.39 con la desviación estándar combinada entre c₄, 1.41 sin c₄ y 1.37 con el rango promedio entre d₂ (R̄ = 0.01333, d₂ = 2.326). Usa el mismo método cuando compares estudios.
