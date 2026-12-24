---
title: Prueba de rangos con signo de Wilcoxon: ejemplo y fórmula
description: Cómo la prueba de Wilcoxon revisa una mediana con rangos, con valor p exacto, la estimación de Hodges-Lehmann y su intervalo, y un ejemplo de llenado.
slug: prueba-de-wilcoxon
category: hypothesis-tests
tools: stat.nonparametrics.wilcoxon
related: sign-test, one-sample-t-test, paired-t-test, mann-whitney-test, normality-test, choosing-a-hypothesis-test
updated: 2026-12-02
---

La **prueba de rangos con signo de Wilcoxon de 1 muestra** revisa si la mediana de una distribución simétrica difiere de un valor declarado. Ordena por rango las distancias de las observaciones a ese valor y suma los rangos de los valores que quedan arriba. Usa más información que la [prueba de los signos](learn:sign-test), porque un valor muy arriba de la mediana hipotética cuenta más que uno apenas arriba; aun así, un solo atípico solo puede recibir el rango más alto, así que no puede dominar el resultado como domina una media.

## En palabras sencillas

Esta prueba pregunta si el valor del medio de un conjunto de mediciones, el que deja la mitad arriba y la mitad abajo, es un objetivo dado. Mira qué tan lejos queda cada valor arriba o abajo del objetivo y ordena esas distancias de la más chica a la más grande, y luego revisa si los valores de arriba del objetivo tienen lugares mucho más altos que los de abajo. Piensa en un juego de jalar la cuerda donde cada persona jala según su lugar: quien jala fuerte cuenta más, pero aun el más fuerte solo cuenta como el primer lugar, así que un valor loco no puede arrastrar el resultado como arrastra un promedio.

## Cuándo usarla

- Quieres probar un centro contra un objetivo, la muestra es pequeña y los datos tienen atípicos o colas más pesadas que la normal.
- Los datos son más o menos simétricos, pero no confías en el supuesto de normalidad de la [prueba t de 1 muestra](learn:one-sample-t-test).
- Tienes datos pareados (antes/después, dos métodos) y quieres una alternativa robusta a la [prueba t pareada](learn:paired-t-test): aplica la prueba a las diferencias.
- Si los datos son claramente asimétricos, el supuesto de simetría falla; usa la prueba de los signos.

## Cómo funciona

Sea η la mediana de la población y η₀ el valor declarado.

- H₀: η = η₀.
- H₁: η ≠ η₀, o η > η₀, o η < η₀.

Pasos:

1. Calcula dᵢ = xᵢ − η₀ y descarta las dᵢ iguales a cero. Sea n el número que queda.
2. Asigna rangos a los valores absolutos |dᵢ|, de 1 (el más pequeño) a n. Los valores absolutos empatados reciben el promedio de sus rangos.
3. W₊ es la suma de los rangos de las dᵢ positivas; W₋ la suma de las negativas. W₊ + W₋ = n(n + 1)/2.

Bajo H₀, cada rango tiene la misma probabilidad de llevar signo más o menos. Con n pequeña y sin empates, la distribución exacta de W₊ sale de enumerar los 2ⁿ patrones de signos, y este artículo usa ese valor p exacto. Con n grande o con empates se usa la aproximación normal:

```formula
z = (W₊ − n(n + 1)/4) / √( n(n + 1)(2n + 1)/24 )
```

con una corrección por continuidad de 0.5 hacia la media y, si hay empates, una varianza menor.

**Estimación e intervalo.** La estimación puntual que corresponde es el **estimador de Hodges–Lehmann**: la mediana de los n(n + 1)/2 promedios de Walsh (xᵢ + xⱼ)/2 con i ≤ j. El intervalo de confianza va entre dos de los promedios de Walsh ordenados, elegidos con la distribución exacta de W₊.

Supuestos: observaciones independientes de una distribución continua y simétrica alrededor de su mediana. La simetría hace que la mediana sea igual a la media, así que la prueba habla de ambas.

## Ejemplo

Una planta de detergentes instala una llenadora nueva de pistón servoaccionado para botellas de 1,000 mL, ajustada a 1,005 mL. Durante la calificación, el ingeniero pesa 12 botellas y convierte cada una a volumen, en mL:

| Volumen (mL) | | | | | |
| --- | --- | --- | --- | --- | --- |
| 1006.8 | 1004.1 | 1007.9 | 1005.6 | 1019.6 | 1006.2 |
| 1003.7 | 1008.5 | 1006.9 | 1009.3 | 1004.6 | 1007.3 |

```chart
{"type": "run", "title": "Volumen de llenado de 12 botellas contra el ajuste de 1,005 mL", "y": [1006.8, 1004.1, 1007.9, 1005.6, 1019.6, 1006.2, 1003.7, 1008.5, 1006.9, 1009.3, 1004.6, 1007.3], "center": 1005, "xLabel": "Botella", "yLabel": "Volumen (mL)"}
```

La botella 5 (1,019.6 mL) está muy lejos del resto. Prueba H₀: η = 1005 contra H₁: η ≠ 1005 con α = 0.05.

| Botella | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| d = x − 1005 | 1.8 | −0.9 | 2.9 | 0.6 | 14.6 | 1.2 | −1.3 | 3.5 | 1.9 | 4.3 | −0.4 | 2.3 |
| Rango de abs(d) | 6 | 3 | 9 | 2 | 12 | 4 | 5 | 10 | 7 | 11 | 1 | 8 |

- W₋ = 3 + 5 + 1 = 9, así que W₊ = 78 − 9 = 69, con n = 12.
- Valor p exacto: P(W₊ ≥ 69) = 0.0081, así que el valor p bilateral es 0.016. (La aproximación normal da z = 2.31 y p = 0.021.)
- Estimación de Hodges–Lehmann de la mediana: 1006.78 mL.
- Intervalo de confianza exacto: del 14.º más pequeño al 14.º más grande de los 78 promedios de Walsh, 1005.40 a 1008.90 mL, con confianza alcanzada de 95.8%. StatLab elige el intervalo más angosto cuya confianza exacta es al menos el nivel pedido; el software de calidad habitual toma el nivel más cercano con una aproximación normal, que puede quedar un poco abajo, así que los dos pueden diferir en un promedio de Walsh.

Como comparación, la prueba t de 1 muestra da t = 2.11 con p = 0.058. La botella 5 sube la desviación estándar de 1.8 mL (sin ella) a 4.2 mL, lo que ensancha el intervalo t a 1004.9 a 1010.2 mL. La prueba de los signos (9 arriba, 3 abajo) da p = 0.146, porque ignora qué tan lejos de 1,005 está cada botella.

## Cómo interpretar los resultados

### En palabras sencillas

El volumen del medio de la llenadora es de unos 1,006.8 mL, casi 2 mL más que su ajuste. El valor p de 0.016 es la probabilidad de ver botellas así de cargadas arriba de 1,005 mL si la llenadora de verdad estuviera centrada ahí: cerca de 2 de cada 100, así que los datos dan buenas razones para concluir que la llenadora sobrellena. El rango de 1,005.4 a 1,008.9 mL atrapa el verdadero volumen del medio en cerca de 96 de cada 100 estudios como este, así que el sobrellenado está entre menos de medio mililitro y casi 4 mL por botella. La botella 5, con 1,019.6 mL, está lejos del resto; la prueba evitó que jalara la respuesta hacia arriba, pero aun así necesita su propia revisión, como un doble golpe o una falla del sensor. Baja el ajuste unos 1.8 mL y revisa la causa de la botella 5.

### Los detalles

- **El valor p** de 0.016 dice que el volumen mediano de la llenadora no es 1,005 mL. La mejor estimación es de unos 1,006.8 mL, así que llena casi 2 mL más que su ajuste.
- **El intervalo** de 1,005.4 a 1,008.9 mL dice que el sobrellenado está entre unos 0.4 y 3.9 mL por botella. Con volúmenes altos, incluso 2 mL por botella son un costo real en producto regalado; un ajuste de unos −1.8 mL es el siguiente paso obvio.
- **La botella 5 necesita su propia investigación.** Un sobrellenado de 14.6 mL en una botella parece una doble carrera del pistón o una falla de sensor, no variación ordinaria. La prueba de Wilcoxon evitó que distorsionara la estimación del llenado típico, pero eso no la hace desaparecer.
- **Revisa la simetría.** Fuera de la botella 5, las desviaciones están razonablemente balanceadas alrededor de su centro. Si fueran claramente asimétricas, la prueba de los signos sería la opción más segura.

## Errores comunes

- **Usarla con datos asimétricos.** La prueba supone simetría; con una cola larga de un lado puede rechazar H₀ aunque la mediana sea exactamente η₀.
- **Olvidar descartar las diferencias cero.** Los valores iguales a η₀ no tienen signo y hay que quitarlos antes de asignar rangos.
- **Tomarla como prueba de la media con datos asimétricos.** Solo con simetría coinciden la media y la mediana.
- **Ignorar el atípico porque la prueba lo manejó.** Una prueba robusta protege la conclusión sobre el valor típico; el atípico sigue siendo una señal del proceso.

## Preguntas frecuentes

### ¿Cuándo uso la prueba de Wilcoxon en lugar de la prueba t?

Cuando la muestra es pequeña (menos de unos 20) y los datos tienen atípicos o colas pesadas pero son más o menos simétricos. Con datos normales, la prueba de Wilcoxon es casi tan potente como la prueba t (alrededor de 95% de eficiencia), así que se pierde poco al usarla.

### ¿Qué es la estimación de Hodges–Lehmann?

La mediana de todos los promedios por pares (promedios de Walsh) de los datos, incluido cada valor consigo mismo. Es la estimación puntual que corresponde a la prueba de Wilcoxon y es mucho menos sensible a los atípicos que la media.

### ¿Cómo se manejan los empates?

Las diferencias absolutas empatadas reciben el promedio de los rangos que abarcan, y la varianza de la aproximación normal se reduce para tomarlos en cuenta. Con muchos empates ya no se puede usar el valor p exacto de las tablas estándar, así que se usa la aproximación normal.

### ¿Hay una versión de 2 muestras?

Sí: la [prueba de Mann–Whitney](learn:mann-whitney-test), también llamada prueba de la suma de rangos de Wilcoxon, compara dos grupos independientes.
