---
title: Estudio tipo 1 del sistema de medición: Cg y Cgk paso a paso
description: Cómo un estudio tipo 1 mide muchas veces una pieza de referencia y convierte repetibilidad y sesgo en Cg y Cgk, con las variantes de la fórmula y un ejemplo.
slug: estudio-tipo-1-del-sistema-de-medicion
category: msa
tools: stat.quality.gage.type-1
related: gage-linearity-and-bias, gage-rr-crossed, vda-5-study, measurement-system-analysis-explained, one-sample-t-test, run-chart
updated: 2026-12-02
---

Un **estudio tipo 1 del sistema de medición** es la primera y más sencilla revisión de un sistema de medición. Un operador mide una sola pieza de referencia, cuyo valor verdadero se conoce, muchas veces seguidas. De esas lecturas salen dos índices: **Cg** compara la repetibilidad del instrumento con la tolerancia, y **Cgk** además toma en cuenta su sesgo. Si el instrumento falla aquí, en las mejores condiciones posibles, todavía no tiene sentido hacer un [estudio R&R cruzado](learn:gage-rr-crossed) completo.

## En palabras sencillas

Antes de confiar en un medidor, revísalo en las condiciones más fáciles: una persona mide una pieza de referencia, cuyo tamaño verdadero se conoce, muchas veces seguidas. Si las lecturas se dispersan demasiado para la tolerancia, o quedan lejos del tamaño verdadero, el medidor no está listo, como una báscula de cocina que da un peso distinto cada vez que pones la misma bolsa de harina. Este estudio califica ambas cosas: qué tan juntas quedan las lecturas y qué tan cerca están del valor verdadero.

## Cuándo usarlo

- Cuando llega o se instala un instrumento nuevo, antes de liberarlo para producción.
- Después de una reparación, recalibración o cambio de palpador, dispositivo o software.
- Como primer paso de un análisis del sistema de medición, antes de los estudios con operadores y piezas de producción.
- Cuando necesitas una respuesta rápida y controlada: una pieza, un operador, de 25 a 50 lecturas.

## Cómo funciona

1. **Elige una pieza de referencia** cercana al centro de la tolerancia, con un valor de referencia x_m conocido por un método más exacto.
2. **Mídela varias veces**, por lo general 25 o 50. Retira y vuelve a colocar la pieza entre lecturas, como en el uso normal.
3. **Calcula** la media x̄, la desviación estándar s y el sesgo x̄ − x_m.

La forma más común de los índices compara una fracción K de la tolerancia T con una dispersión de L desviaciones estándar. Con K = 20% y L = 6:

```formula
Cg = (0.2 × T) / (6 × s)
Cgk = (0.1 × T − |x̄ − x_m|) / (3 × s)
```

Un criterio de aceptación común es Cg ≥ 1.33 y Cgk ≥ 1.33. Los mismos resultados a veces se expresan como porcentajes: %Var(repetibilidad) = 20/Cg y %Var(repetibilidad y sesgo) = 20/Cgk, donde 1.33 corresponde a 15%.

**Existen variantes.** Algunas normas de empresa usan L = 4 (una dispersión de 4s) en lugar de 6s, o K = 15% en lugar de 20%. Eso cambia mucho los números, así que siempre indica qué fórmula usaste. El criterio de 1.33 es una convención, no una ley estadística.

Dos revisiones más forman parte del estudio:

- **Una prueba t del sesgo**, t = (x̄ − x_m)/(s/√n) con n − 1 grados de libertad, como en una [prueba t de 1 muestra](learn:one-sample-t-test). Muestra si el sesgo es real o solo ruido.
- **Resolución.** El paso más pequeño del instrumento no debe ser mayor que 5% de la tolerancia; si no, las lecturas son demasiado burdas para estimar s.

Una gráfica de corridas de las lecturas con una línea en x_m muestra derivas, saltos o atípicos durante el estudio.

**En StatLab**, **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Estudio tipo 1 del sistema de medición…** toma la columna de lecturas en el orden en que se tomaron, el valor de referencia, la tolerancia (o ambos límites de especificación), K (20% de forma predeterminada), L (6 de forma predeterminada) y, si quieres, la resolución del instrumento. Da la media, s, el sesgo con su prueba t, Cg y Cgk, los dos %Var y la resolución como porcentaje de la tolerancia, con la gráfica de corridas de las lecturas entre las líneas x_m ± K/2 de la tolerancia. El sesgo de cada lectura se calcula tal como están escritos los valores, así que una lectura igual a x_m tiene un sesgo de exactamente 0.

## Ejemplo

Una planta de transmisiones revisa un medidor neumático nuevo para un barreno de 25.000 ± 0.020 mm (T = 0.040 mm). Un patrón de ajuste con valor de referencia x_m = 25.0020 mm, medido por el laboratorio de calibración, se coloca en el medidor 30 veces. La resolución del medidor es 0.0005 mm, 1.25% de la tolerancia.

| Lecturas | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1–10 | 25.0035 | 25.0030 | 25.0030 | 25.0010 | 25.0045 | 25.0040 | 25.0030 | 25.0040 | 25.0035 | 25.0030 |
| 11–20 | 25.0040 | 25.0030 | 25.0030 | 25.0025 | 25.0035 | 25.0030 | 25.0035 | 25.0025 | 25.0035 | 25.0025 |
| 21–30 | 25.0040 | 25.0035 | 25.0035 | 25.0035 | 25.0025 | 25.0040 | 25.0050 | 25.0020 | 25.0020 | 25.0020 |

```chart
{"type": "run", "title": "Lecturas del patrón de ajuste, con el valor de referencia como línea central", "y": [25.0035, 25.003, 25.003, 25.001, 25.0045, 25.004, 25.003, 25.004, 25.0035, 25.003, 25.004, 25.003, 25.003, 25.0025, 25.0035, 25.003, 25.0035, 25.0025, 25.0035, 25.0025, 25.004, 25.0035, 25.0035, 25.0035, 25.0025, 25.004, 25.005, 25.002, 25.002, 25.002], "center": 25.002, "xLabel": "Lectura", "yLabel": "Diámetro (mm)"}
```

Los resultados:

- x̄ = 25.00318 mm, s = 0.000835 mm, sesgo = +0.00118 mm (1.18 µm).
- Cg = (0.2 × 0.040)/(6 × 0.000835) = 0.008/0.00501 = **1.60**.
- Cgk = (0.004 − 0.00118)/(3 × 0.000835) = 0.00282/0.00251 = **1.12**.
- Prueba del sesgo: t = 0.00118/(0.000835/√30) = 7.76, p < 0.001.
- %Var(repetibilidad) = 12.5%; %Var(repetibilidad y sesgo) = 17.8%.

## Cómo interpretar los resultados

### En palabras sencillas

El medidor repite bien: su dispersión usa solo una pequeña parte de la tolerancia, y la primera calificación, 1.60, pasa el mínimo usual de 1.33. Pero lee cerca de 1.2 micrómetros alto: 26 de las 30 lecturas quedan arriba del valor verdadero, demasiadas para ser azar, y ese desfase baja la segunda calificación a 1.12, que no pasa. El arreglo es reajustar el medidor contra su patrón, no comprar uno nuevo; sin el desfase, la segunda calificación subiría a 1.60. Pónganse de acuerdo con el cliente en la fórmula de calificación antes del estudio, porque otras fórmulas aprueban o reprueban los mismos datos.

### Los detalles

- **La repetibilidad pasa, la exactitud no.** Cg = 1.60 supera 1.33, así que la dispersión del instrumento es suficientemente pequeña para esta tolerancia. Cgk = 1.12 falla por el sesgo.
- **El sesgo es real.** Veintiséis de las 30 lecturas quedan por encima del valor de referencia, y la prueba t da p < 0.001. El instrumento lee unos 1.2 µm de más.
- **La corrección es el ajuste con el patrón, no un instrumento nuevo.** Una diferencia constante suele venir del procedimiento de ajuste o del valor del patrón capturado en el medidor. Si se eliminara el sesgo, Cgk subiría al valor de Cg, 1.60.
- **La fórmula elegida importa.** Con L = 4, los mismos datos dan Cg = 2.39 y Cgk = 1.69, y ambos pasan. Con K = 15%, dan 1.20 y 0.72, y ambos fallan. Acuerda la fórmula con tu cliente antes del estudio.
- **La gráfica de corridas es estable.** No hay tendencia ni saltos; las tres últimas lecturas en 25.0020 están dentro de la dispersión normal.

## Errores comunes

- **Usar una pieza de producción como referencia sin un valor calibrado.** Sin un x_m conocido, no hay sesgo ni Cgk.
- **No volver a colocar la pieza.** Las lecturas tomadas sin retirar la pieza solo muestran el ruido de la electrónica, y Cg se verá mejor que en el uso real.
- **Tomar un estudio tipo 1 aprobado como la respuesta completa.** Muestra el mejor caso del instrumento. Los operadores, los dispositivos y la variación de las piezas todavía necesitan un estudio R&R.
- **Comparar valores de Cg calculados con fórmulas distintas.** Un Cg con L = 4 y otro con L = 6 no están en la misma escala.

## Preguntas frecuentes

### ¿Por qué solo 20% de la tolerancia?

La convención es que la dispersión propia del instrumento, 6s, no use más de una quinta parte de la tolerancia, para que la mayor parte de la tolerancia quede para el proceso. Con Cg = 1.33, 6s es 15% de la tolerancia.

### ¿Cuántas lecturas necesito?

Al menos 25; 50 es lo común. Con menos lecturas, s es incierta y Cg puede variar 20% o más entre estudios repetidos.

### ¿Y si la resolución del instrumento es demasiado burda?

Si el paso más pequeño es mayor que 5% de la tolerancia, muchas lecturas saldrán idénticas y s quedará mal estimada. Usa un instrumento con resolución más fina.

### ¿Qué relación tiene un estudio tipo 1 con la linealidad?

Un estudio tipo 1 revisa el sesgo en un tamaño. Un [estudio de linealidad y sesgo](learn:gage-linearity-and-bias) repite la revisión en varios tamaños a lo largo del rango. El [estudio VDA 5](learn:vda-5-study) también usa lecturas repetidas de una pieza de referencia, como una entrada de su presupuesto de incertidumbre.
