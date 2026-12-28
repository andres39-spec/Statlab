---
title: Prueba de equivalencia pareada (TOST): ¿dos métodos coinciden?
description: Cómo la prueba de equivalencia pareada demuestra que dos mediciones sobre las mismas unidades coinciden dentro de un margen y por qué importa el pareo.
slug: prueba-de-equivalencia-pareada
category: hypothesis-tests
tools: stat.equivalence.paired
related: paired-t-test, equivalence-test-two-sample, equivalence-test-one-sample, gage-linearity-and-bias, measurement-system-analysis-explained
updated: 2026-12-02
---

La **prueba de equivalencia pareada** demuestra que dos tratamientos o métodos aplicados a las mismas unidades dan el mismo resultado medio dentro de un margen fijado de antemano. Los casos típicos son un medidor nuevo contra un método de referencia sobre las mismas piezas, o una pieza medida antes y después de un paso del proceso que no debería cambiarla. Trabaja con las diferencias dentro de cada par, así que la gran variación de pieza a pieza desaparece, y usa TOST, dos pruebas unilaterales, para poner la carga de la prueba en demostrar la coincidencia.

## En palabras sencillas

Para mostrar que un instrumento nuevo coincide con un método de referencia, mide las mismas piezas de las dos maneras y mira la diferencia en cada pieza. Como cada pieza se compara consigo misma, las grandes diferencias entre piezas se eliminan. La prueba de equivalencia pide entonces a los datos evidencia de que la diferencia promedio es menor que un margen fijado de antemano, en lugar de solo no encontrar una diferencia.

## Cuándo usarla

- Un método de medición más rápido o más barato debe reemplazar a un método de referencia, y necesitas demostrar que el corrimiento medio es aceptablemente pequeño.
- Un paso del proceso, como el lavado, el almacenamiento o el transporte, debería dejar igual una propiedad, y mides las mismas unidades antes y después.
- Una [prueba t pareada](learn:paired-t-test) no encontró diferencia significativa y alguien quiere concluir que los métodos coinciden. Para eso hace falta una prueba de equivalencia.

Si los dos grupos tienen unidades distintas, usa la [prueba de equivalencia de 2 muestras](learn:equivalence-test-two-sample). Para comparar una sola media contra un objetivo, usa la [prueba de equivalencia de 1 muestra](learn:equivalence-test-one-sample).

## Cómo funciona

Para cada unidad i, calcula la diferencia dᵢ = prueba − referencia. El problema se vuelve una prueba de equivalencia de 1 muestra sobre las diferencias, con media d̄, desviación estándar s_d y n − 1 grados de libertad. Con límites δ_L < 0 < δ_U fijados de antemano:

```formula
t_L = (d̄ − δ_L) / (s_d/√n)     t_U = (d̄ − δ_U) / (s_d/√n)
```

Los métodos se declaran equivalentes cuando los dos valores p unilaterales son menores que α = 0.05, que es lo mismo que el **intervalo de confianza de 90%** para la diferencia media quede dentro de (δ_L, δ_U).

El pareo es lo que hace eficiente a la prueba. El error estándar depende solo de cuánto varía la diferencia de unidad a unidad, no de cuánto varían las unidades mismas. Cuando las piezas cubren un rango amplio, como suele pasar en una comparación de métodos, esa es la diferencia entre un estudio útil y uno inútil.

## Ejemplo

Un taller de pintura quiere reemplazar una revisión destructiva por corte transversal del espesor de película seca del primario con un medidor magnético portátil. Doce paneles de producción que cubren el rango habitual de espesor se marcan en un punto. Cada uno se lee con el medidor, luego se corta en el mismo punto y se mide al microscopio, el método de referencia (µm). El plan de validación fija límites de equivalencia de ±1.5 µm para la diferencia media.

| Panel | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Corte transversal | 31.3 | 32.3 | 51.5 | 25.3 | 43.9 | 47.9 | 28.8 | 23.5 | 32.3 | 45.8 | 42.4 | 27.6 |
| Medidor | 30.9 | 33.9 | 53.6 | 24.2 | 42.4 | 47.3 | 29.9 | 24.5 | 33.3 | 46.7 | 42.8 | 28.1 |
| Diferencia | −0.4 | 1.6 | 2.1 | −1.1 | −1.5 | −0.6 | 1.1 | 1.0 | 1.0 | 0.9 | 0.4 | 0.5 |

```chart
{"type": "scatter", "title": "Medidor portátil contra corte transversal, 12 paneles", "x": [31.3, 32.3, 51.5, 25.3, 43.9, 47.9, 28.8, 23.5, 32.3, 45.8, 42.4, 27.6], "y": [30.9, 33.9, 53.6, 24.2, 42.4, 47.3, 29.9, 24.5, 33.3, 46.7, 42.8, 28.1], "fit": true, "xLabel": "Corte transversal (µm)", "yLabel": "Medidor portátil (µm)"}
```

Diferencia media d̄ = 0.417 µm, s_d = 1.099 µm, error estándar 0.317 µm, 11 grados de libertad.

| Prueba | Hipótesis nula | t | P |
| --- | --- | --- | --- |
| Inferior | diferencia media ≤ −1.5 | 6.04 | < 0.001 |
| Superior | diferencia media ≥ +1.5 | −3.41 | 0.003 |

El intervalo de confianza de 90% para la diferencia media es 0.417 ± 1.796 × 0.317, de **−0.15 a 0.99 µm**, dentro de ±1.5 µm. El medidor es equivalente en promedio al método de corte transversal (p = 0.003).

## Cómo interpretar los resultados

### En palabras sencillas

En promedio el medidor magnético lee 0.42 micrómetros más grueso que el corte transversal. El rango que atrapa la diferencia promedio verdadera 90 veces de cada 100 va de 0.15 más delgado a 0.99 más grueso, dentro del margen de 1.5 micrómetros hacia cada lado, así que el medidor coincide con la referencia en promedio. El valor p, la probabilidad de datos así si el medidor en realidad estuviera desviado 1.5 o más, es 0.003. La desviación no cambia con el espesor del recubrimiento. Las lecturas individuales todavía se dispersan: la mayoría cae entre 1.7 micrómetros abajo y 2.6 arriba del valor del corte, así que revisa que eso sea suficiente antes de liberar piezas con una sola lectura.

### Los detalles

- **El corrimiento medio es pequeño y está bien acotado.** El medidor lee en promedio unos 0.4 µm de más, y los datos descartan un corrimiento mayor que alrededor de 1 µm en cualquier dirección.
- **El pareo hizo posible la conclusión.** Los paneles van de 23.5 a 51.5 µm, una desviación estándar de unos 9.7 µm. Analizados como dos grupos independientes, los mismos datos dan un intervalo de 90% de −6.4 a 7.2 µm y ninguna equivalencia. La diferencia dentro de cada panel se dispersa solo 1.1 µm.
- **Revisa que el corrimiento sea constante.** Una regresión de la diferencia sobre el valor de referencia tiene pendiente de 0.004 µm por µm (p = 0.91): no hay señal de que el medidor se desvíe en recubrimientos gruesos o delgados. La recta ajustada de la gráfica de dispersión tiene pendiente de 1.004. Si el corrimiento cambiara con el espesor, la diferencia media sola lo escondería; consulta [linealidad y sesgo del sistema de medición](learn:gage-linearity-and-bias).
- **Coincidir en promedio no es coincidir en cada lectura.** Con s_d = 1.1 µm, 95% de las lecturas individuales del medidor deberían caer entre unos −1.7 y +2.6 µm del valor del corte transversal (los límites de concordancia descritos por Bland y Altman). Si eso alcanza para liberar piezas es una pregunta de [análisis del sistema de medición](learn:measurement-system-analysis-explained).

## Errores comunes

- **Analizar datos pareados como dos muestras independientes.** La variación de pieza a pieza ahoga la comparación, como muestra el intervalo sin parear.
- **Concluir que coinciden por una prueba t pareada no significativa.** Aquí la prueba t pareada da p = 0.22, lo que no dice nada sobre si el corrimiento es lo bastante pequeño.
- **Usar piezas de un rango angosto.** Una comparación de métodos debe cubrir el rango en que se usará el método; si no, un sesgo que depende del espesor pasa inadvertido.
- **Ignorar la dispersión de las diferencias.** Dos métodos pueden coincidir en promedio y aun así discrepar mucho en lecturas individuales.
- **Fijar el margen a partir de los datos.** Básalo en la tolerancia y en el propósito de la medición, decidido antes del estudio.

## Preguntas frecuentes

### ¿Cuándo uso una prueba de equivalencia pareada en lugar de una de 2 muestras?

Cuando cada unidad se mide o se trata de las dos formas, así que los dos valores vienen en pares naturales. El pareo quita la variación entre unidades y por lo general necesita muchas menos unidades.

### ¿La prueba de equivalencia pareada es lo mismo que una prueba de 1 muestra sobre las diferencias?

Sí. Calcula las diferencias y luego haz una prueba de equivalencia de 1 muestra con objetivo cero.

### ¿Y si la diferencia depende del tamaño de la pieza?

Entonces una sola diferencia media no es un buen resumen. Ajusta la diferencia contra el valor de referencia, o usa un cociente, y fija límites para esa relación.

### ¿Qué límites de equivalencia uso para comparar medidores?

Es común ligarlos a la tolerancia, por ejemplo una fracción del ancho de tolerancia. Deben reflejar el mayor corrimiento que no cambiaría una decisión de aceptar o rechazar.
