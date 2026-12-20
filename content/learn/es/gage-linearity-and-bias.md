---
title: Linealidad y sesgo del sistema de medición: exactitud en el rango
description: Cómo un estudio de linealidad y sesgo mide piezas de referencia, ajusta el sesgo contra la referencia y muestra si el instrumento lee bien en su rango.
slug: linealidad-y-sesgo-del-sistema-de-medicion
category: msa
tools: stat.quality.gage.linearity-bias
related: type-1-gage-study, gage-rr-crossed, measurement-system-analysis-explained, fitted-line-plot, one-sample-t-test, vda-5-study
updated: 2026-12-02
---

Un **estudio de linealidad y sesgo del sistema de medición** revisa si un instrumento lee el valor verdadero. El **sesgo** es la diferencia entre la lectura promedio y un valor de referencia. La **linealidad** es cómo cambia ese sesgo a lo largo del rango de medición. Un instrumento puede ser perfectamente repetible y aun así leer 2% alto en la parte superior de su rango; un [estudio R&R cruzado](learn:gage-rr-crossed) no lo mostrará, porque solo compara las lecturas entre sí, nunca con un valor conocido.

## En palabras sencillas

Un instrumento puede dar la misma lectura cada vez y aun así estar mal, como una báscula de baño que siempre marca dos kilos de más. Este estudio mide piezas de referencia cuyo tamaño verdadero se conoce, repartidas en todo el rango del instrumento. El sesgo es qué tan lejos está la lectura promedio del valor verdadero; la linealidad es si ese error cambia de las piezas pequeñas a las grandes. Un instrumento desviado una cantidad fija necesita que se reajuste su cero; uno cuyo error crece a lo largo del rango necesita una recalibración completa.

## Cuándo usarlo

- Cuando un instrumento se usa en un rango amplio de tamaños, como un solo medidor de recubrimiento para varios productos.
- Después de una calibración, reparación o cambio de palpador, para confirmar que el instrumento lee bien en el extremo bajo, en el medio y en el extremo alto.
- Cuando las piezas de un extremo del rango fallan más de lo esperado, o dos instrumentos coinciden en piezas chicas pero no en grandes.
- Como parte de un análisis completo del sistema de medición, junto con un estudio de precisión (repetibilidad y reproducibilidad).

## Cómo funciona

1. **Elige piezas de referencia.** Escoge al menos cinco piezas o patrones que cubran el rango en el que se usa el instrumento, y determina el valor de referencia de cada uno con un método más exacto (un laboratorio de calibración, una máquina de medición por coordenadas, patrones certificados).
2. **Mide cada una varias veces.** Un operador mide cada pieza de referencia varias veces en orden aleatorio. El ejemplo del manual de referencia de MSA automotriz usa 12 lecturas por pieza; 6 o más dan una imagen útil.
3. **Calcula el sesgo de cada lectura** y el sesgo promedio en cada valor de referencia.
4. **Ajusta una línea recta del sesgo contra el valor de referencia** con todas las lecturas, y prueba la pendiente y la ordenada al origen.

```formula
sesgo = lectura − valor de referencia
sesgo = a + b × referencia
t = b / EE(b),   gl = n − 2
```

Una pendiente b distinta de cero significa que el sesgo cambia a lo largo del rango: el instrumento tiene un problema de **linealidad**, por lo general un error de ganancia o de escala. Una ordenada a distinta de cero con pendiente plana significa una diferencia constante, por lo general un error de cero.

El sesgo promedio de cada nivel de referencia también se prueba con una [prueba t de 1 muestra](learn:one-sample-t-test): t = sesgo promedio / (s/√m), con m − 1 grados de libertad. El manual de referencia MSA automotriz toma en cambio la repetibilidad de cada nivel de su rango, R/d₂*, con los grados de libertad de Patnaik, y prueba el sesgo promedio de todas las lecturas con R̄/d₂*.

La revisión gráfica del manual es una banda de confianza de 95% alrededor de la línea ajustada: si la línea "sesgo = 0" queda dentro de la banda en todo el rango, el instrumento se acepta como lineal y sin sesgo. Los resúmenes comunes son linealidad = |b| × variación del proceso, %linealidad = |b| × 100 y %sesgo = |sesgo promedio| / variación del proceso × 100.

**En StatLab**, **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Linealidad y sesgo del sistema de medición…** toma una columna de valores de referencia y una de lecturas, una lectura por fila, y si quieres la variación del proceso. Da la regresión del sesgo sobre la referencia con sus pruebas, s y R², el sesgo promedio de cada referencia y el de todas las lecturas probados contra 0 y, con la variación del proceso, la linealidad, el %linealidad y cada %sesgo; la gráfica muestra cada sesgo, el promedio de cada nivel, la línea ajustada con su banda de 95% y la línea sin sesgo. Cada sesgo se calcula tal como están escritos los valores, así que 24.981 − 24.98 es exactamente 0.001. **Repetibilidad para las pruebas del sesgo** elige cómo: **Rango muestral**, la opción por defecto, como lo hace el manual MSA (el rango de cada nivel entre d₂*, y el rango promedio entre d₂* para el promedio, cuando todas las referencias tienen el mismo número de lecturas), o **Desviación estándar muestral** (la s de cada nivel, y la combinada para el promedio). El ejemplo de abajo usa la desviación estándar muestral.

## Ejemplo

Una línea de acabado revisa un medidor magnético de espesor de recubrimiento con cinco láminas de referencia certificadas (20, 40, 60, 80 y 100 µm). Un técnico coloca cada lámina seis veces sobre el bloque de referencia, en orden aleatorio:

| Referencia (µm) | Lectura 1 | Lectura 2 | Lectura 3 | Lectura 4 | Lectura 5 | Lectura 6 |
| --- | --- | --- | --- | --- | --- | --- |
| 20 | 20.8 | 18.5 | 20.0 | 19.5 | 19.6 | 19.7 |
| 40 | 39.2 | 40.1 | 39.8 | 41.9 | 40.3 | 40.0 |
| 60 | 60.5 | 60.3 | 60.1 | 60.4 | 60.8 | 60.5 |
| 80 | 81.5 | 80.9 | 81.0 | 81.8 | 81.3 | 80.7 |
| 100 | 101.3 | 101.7 | 102.4 | 101.3 | 101.3 | 101.9 |

```chart
{"type": "scatter", "title": "Sesgo contra valor de referencia, con línea ajustada", "x": [20, 20, 20, 20, 20, 20, 40, 40, 40, 40, 40, 40, 60, 60, 60, 60, 60, 60, 80, 80, 80, 80, 80, 80, 100, 100, 100, 100, 100, 100], "y": [0.8, -1.5, 0.0, -0.5, -0.4, -0.3, -0.8, 0.1, -0.2, 1.9, 0.3, 0.0, 0.5, 0.3, 0.1, 0.4, 0.8, 0.5, 1.5, 0.9, 1.0, 1.8, 1.3, 0.7, 1.3, 1.7, 2.4, 1.3, 1.3, 1.9], "fit": true, "xLabel": "Valor de referencia (µm)", "yLabel": "Sesgo (µm)"}
```

La regresión del sesgo contra la referencia, con las 30 lecturas:

| Término | Coeficiente | EE | t | P |
| --- | --- | --- | --- | --- |
| Ordenada al origen | −0.838 | 0.247 | −3.39 | 0.002 |
| Pendiente | 0.02458 | 0.00373 | 6.60 | < 0.001 |

La desviación estándar residual es s = 0.577 µm y R² = 60.9%. El sesgo en cada valor de referencia:

| Referencia (µm) | Sesgo promedio | DE | t | P |
| --- | --- | --- | --- | --- |
| 20 | −0.317 | 0.747 | −1.04 | 0.35 |
| 40 | 0.217 | 0.906 | 0.59 | 0.58 |
| 60 | 0.433 | 0.234 | 4.54 | 0.006 |
| 80 | 1.200 | 0.410 | 7.17 | < 0.001 |
| 100 | 1.650 | 0.446 | 9.06 | < 0.001 |
| Promedio | 0.637 | | | |

La banda de confianza de 95% de la línea ajustada contiene el cero en 20 µm (−0.72 a 0.03) y en 40 µm (−0.12 a 0.41), pero no de 60 µm en adelante (0.42 a 0.85 en 60 µm, 1.25 a 1.99 en 100 µm).

## Cómo interpretar los resultados

### En palabras sencillas

El instrumento lee bien en recubrimientos delgados y alto en los gruesos: su error crece unos 0.25 micrómetros por cada 10 micrómetros de espesor. Cerca de 20 a 40 micrómetros el error se pierde en la dispersión ordinaria de las lecturas, pero a 100 micrómetros el instrumento lee en promedio 1.65 micrómetros de más. El error promedio, 0.64 micrómetros, esconde este patrón, y reajustar el cero en esa cantidad haría que los recubrimientos delgados leyeran bajo. Recalibra el instrumento en dos puntos, como 20 y 100 micrómetros, y repite el estudio.

### Los detalles

- **El instrumento tiene un problema de linealidad.** La pendiente claramente no es cero (p < 0.001): el sesgo crece unos 0.25 µm por cada 10 µm de espesor. En el rango de 20 a 100 µm, eso es un cambio de unos 2.0 µm.
- **Lee bien en recubrimientos delgados y alto en los gruesos.** Cerca de 20 a 40 µm el sesgo está dentro del ruido. En 100 µm el instrumento lee en promedio 1.65 µm de más.
- **El sesgo promedio esconde el patrón.** Un promedio de 0.64 µm parece una pequeña diferencia constante. Ajustar el cero en esa cantidad haría que los recubrimientos delgados leyeran bajo y dejaría altos los gruesos.
- **La corrección es un ajuste de escala.** Una pendiente con una diferencia en el extremo bajo pide una calibración de dos puntos (por ejemplo, en 20 y 100 µm), no un solo ajuste de cero. Después repite el estudio.
- **Pon el tamaño en contexto.** Para un producto cuya variación del proceso (6σ) es de 24 µm, linealidad = 0.0246 × 24 = 0.59 µm, %linealidad = 2.5% y %sesgo = 0.64/24 = 2.7%. Si eso importa depende de qué tan cerca de sus límites trabaje el producto.

## Errores comunes

- **Usar valores de referencia que no son más exactos que el instrumento.** Una referencia debe tener una incertidumbre varias veces menor que el sesgo que esperas detectar.
- **Revisar un solo tamaño.** Una sola pieza de referencia muestra el sesgo en un punto y no dice nada de la linealidad.
- **Leer R² como calificación de calidad.** Un R² bajo con una pendiente plana es buena noticia: poco cambio sistemático, sobre todo dispersión de repetibilidad.
- **Ignorar un patrón curvo.** Si los promedios se doblan, una línea recta subestima el problema. Grafica los promedios y obsérvalos.

## Preguntas frecuentes

### ¿Qué diferencia hay entre sesgo y linealidad?

El sesgo es la diferencia en un valor de referencia. La linealidad es el cambio del sesgo a lo largo del rango. Un instrumento puede tener sesgo promedio cero y aun así mala linealidad, si lee bajo en un extremo y alto en el otro.

### ¿Cuántas piezas de referencia y lecturas necesito?

Al menos cinco valores de referencia repartidos en el rango de operación, cada uno medido por lo menos seis veces; el ejemplo del manual de referencia de MSA automotriz usa 12 lecturas por pieza.

### ¿Debo usar varios operadores?

El estudio estándar usa un operador, para que las diferencias entre operadores no empañen la estimación del sesgo. Los efectos de los operadores corresponden a un estudio R&R.

### ¿Qué relación tiene con un estudio tipo 1?

Un [estudio tipo 1 del sistema de medición](learn:type-1-gage-study) mide una pieza de referencia muchas veces y combina sesgo y repetibilidad en Cg y Cgk. Un estudio de linealidad repite esa idea en varios tamaños.
