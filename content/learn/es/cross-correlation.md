---
title: Correlación cruzada: encontrar el retraso entre dos series
description: Cómo la correlación cruzada encuentra el retraso entre una entrada y una salida del proceso, cómo leer sus rezagos y límites, y por qué importa el preblanqueo.
slug: correlacion-cruzada
category: time-series
tools: stat.time-series.cross-correlation
related: autocorrelation, correlation, arima, scatterplot
updated: 2026-12-24
---

La **función de correlación cruzada (CCF)** mide la correlación entre dos series de tiempo con distintos desplazamientos (rezagos). Responde preguntas como "¿un cambio en la humedad de la cabina se nota en el peso del recubrimiento, y cuántas muestras después?". El rezago con la correlación más fuerte estima el retraso entre las dos series, y su signo dice si se mueven juntas o en sentidos opuestos. Una [correlación](learn:correlation) común solo mira el rezago 0 y puede pasar por alto una relación fuerte que tarda en aparecer.

## En palabras sencillas

A veces una lectura afecta a otra solo después de un retraso: la humedad en una cabina de pintura puede cambiar el peso de recubrimiento que se mide veinte minutos después. La correlación cruzada alinea dos series de lecturas tomadas en el tiempo, recorre una contra la otra paso a paso y mide en cada recorrido qué tan de cerca se mueven juntas. El recorrido donde el vínculo es más fuerte te dice el retraso, y su signo te dice si las dos suben juntas o van en direcciones opuestas.

## Cuándo usarla

- Sospechas que una entrada (temperatura, humedad, velocidad de alimentación) afecta una salida, pero con un retraso de transporte o de proceso.
- Quieres saber cuál de dos series va adelante de la otra.
- Construyes un modelo con una entrada rezagada, como una función de transferencia o una regresión con un predictor rezagado.
- Quieres alinear dos registros tomados en distintos puntos de una línea antes de compararlos.

## Cómo funciona

Para las series x y y de longitud n, con medias x̄ y ȳ y desviaciones estándar sₓ y s_y (calculadas con n en el denominador), la correlación cruzada en el rezago k es:

```formula
rₓᵧ(k) = c(k) / (sₓ · s_y)
c(k) = (1/n) · Σₜ (xₜ₊ₖ − x̄)(yₜ − ȳ)
```

StatLab, como la función ccf de R y el software de calidad habitual, empareja x en el tiempo t + k con y en el tiempo t, así que un valor grande en k = −2 significa que x va dos periodos adelante de y: lo que x hace ahora se nota en y dos periodos después. Un pico en un k positivo significa que y va adelante de x. Algunos libros usan el signo contrario, así que revisa qué serie va adelante en los rezagos negativos antes de comparar resultados.

Para dos series aleatorias sin relación, cada rₓᵧ(k) cae dentro de unos ±2/√n. Ese límite supone que al menos una de las series no está autocorrelacionada. Si ambas lo están, aparecen correlaciones cruzadas falsas y el pico se extiende a los rezagos vecinos. La solución es el **preblanqueo**: ajusta un modelo de series de tiempo a x (a menudo un modelo AR), aplica el mismo filtro a y, y calcula la CCF de las dos series filtradas.

## Cómo hacerlo en StatLab

Escribe las dos series en dos columnas, en orden de tiempo y del mismo largo. Elige **Estadísticas › Series de tiempo › Correlación cruzada**, escoge la serie que puede adelantarse como **Primera serie** y la otra como **Segunda serie**. Deja **Número de rezagos** en blanco para el de omisión, √n + 10 en cada sentido, o da un número; en ambos casos a lo más la mitad de los valores y 1000. **Diferencias en el rezago** toma primero, en ambas series, cada valor menos el de esos pasos antes: 1 quita una tendencia, 12 una temporada mensual, y cualquiera de las dos hace parecer vinculado cada rezago. Las celdas vacías en los extremos de una columna se dejan fuera; un hueco dentro de una serie se rechaza. StatLab da la correlación cruzada en cada rezago de −k a k, los límites ±2/√n, un correlograma con los límites punteados, el emparejamiento que usa en palabras y las dos explicaciones; no preblanquea, así que con dos series autocorrelacionadas fíltralas primero, como el ejemplo lo hace a mano. Con las lecturas de abajo y 6 rezagos da los trece valores del artículo y el límite ±0.316.

## Ejemplo

Una línea de pintura registra cada 10 minutos la humedad relativa de la cabina (%) y el peso del recubrimiento (g/m²) en paneles de prueba. Los paneles se pesan después del oreo y el curado, unos 20 minutos después de pasar por la cabina. Cuarenta lecturas de cada una:

| Lecturas | Humedad (%) | Peso del recubrimiento (g/m²) |
| --- | --- | --- |
| 1–10 | 56, 57, 54, 54, 53, 56, 56, 54, 52, 53 | 41.3, 41.5, 41.1, 40.6, 42.5, 42.1, 42.8, 42.1, 40.7, 42.5 |
| 11–20 | 54, 54, 58, 59, 49, 47, 51, 52, 55, 55 | 43.8, 42.5, 41.9, 42.8, 41.1, 41.1, 43.9, 43.9, 43.3, 42.8 |
| 21–30 | 62, 54, 54, 61, 59, 59, 55, 50, 54, 55 | 42.5, 42.1, 38.6, 41.6, 42.9, 40.3, 40.2, 40.6, 42.3, 44.0 |
| 31–40 | 51, 51, 53, 52, 53, 55, 55, 53, 56, 58 | 42.9, 42.2, 43.3, 43.2, 43.3, 41.7, 42.6, 42.0, 41.1, 42.9 |

La correlación común en el rezago 0 es 0.015: ninguna relación visible. La CCF cuenta otra historia:

```chart
{"type": "bar", "title": "Correlación cruzada de la humedad con el peso del recubrimiento", "categories": ["-6", "-5", "-4", "-3", "-2", "-1", "0", "1", "2", "3", "4", "5", "6"], "values": [0.107, 0.111, 0.078, -0.394, -0.875, -0.287, 0.015, -0.134, 0.01, 0.01, 0.024, 0.106, 0.245], "lines": [{"value": 0.316, "label": "+0.316"}, {"value": -0.316, "label": "−0.316"}], "yLabel": "Correlación cruzada"}
```

El límite es ±2/√40 = ±0.316. El pico está en el rezago −2, r = −0.875: la humedad va dos lecturas (20 minutos) adelante del peso del recubrimiento, lo que coincide con el tiempo de curado, y más humedad va con menos peso de recubrimiento. El rezago −3 (−0.394) también rebasa el límite y el rezago −1 (−0.287) queda cerca.

Esos rezagos laterales vienen en parte de la autocorrelación de la serie de humedad, cuya autocorrelación en el rezago 1 es 0.39. El preblanqueo lo comprueba: un modelo AR(1) para la humedad, xₜ = 32.51 + 0.403·xₜ₋₁, filtra ambas series, y la CCF de las series filtradas es −0.841 en el rezago −2, pero solo 0.027 en el rezago −1 y −0.148 en el rezago −3 (límite ±0.320 con 39 puntos). La relación es un solo retraso de dos lecturas.

La regresión del peso del recubrimiento sobre la humedad de dos lecturas antes da una pendiente de −0.345 g/m² por punto porcentual (r = −0.901). El equipo agrega la lectura de humedad a la pantalla de la cabina con una nota de que el peso del recubrimiento responde 20 minutos después, y planea una prueba con un punto de ajuste de humedad para confirmar el efecto.

## Cómo interpretar los resultados

### En palabras sencillas

Lado a lado, la humedad y el peso de recubrimiento parecen no tener relación. Pero recorridas dos lecturas, 20 minutos, el vínculo es fuerte: más humedad va con un recubrimiento más ligero 20 minutos después, el tiempo que tardan los paneles en orearse y curarse. Una revisión que quita la memoria propia de cada serie confirma un solo retraso de dos lecturas. Cada punto porcentual adicional de humedad baja el peso de recubrimiento cerca de 0.345 gramos por metro cuadrado, así que el equipo ahora muestra la humedad en la pantalla de la cabina y probará un ajuste fijo de humedad.

### Los detalles

- **El rezago del pico** estima el retraso. Revisa que tenga sentido físico, como un tiempo de transporte o de curado.
- **El signo del pico** dice si las series se mueven juntas (positivo) o en sentido opuesto (negativo).
- **Valores en rezagos positivos** indicarían que la salida va adelante de la entrada, lo que suele apuntar a retroalimentación, como un operador que ajusta la entrada después de ver la salida.
- **Un pico ancho** repartido en varios rezagos suele significar que una o ambas series están autocorrelacionadas; preblanquea antes de concluir que el efecto está repartido.

## Errores comunes

- **Usar solo la correlación en el rezago 0.** Como muestra el ejemplo, un efecto retrasado fuerte puede tener una correlación casi nula en el rezago 0.
- **Correlacionar dos series con tendencia.** Dos series que suben con el tiempo muestran correlación cruzada alta en todos los rezagos; quita la tendencia o diferéncialas primero.
- **Omitir el preblanqueo con series autocorrelacionadas.** Aparecen picos falsos y el retraso puede parecer más largo de lo que es.
- **Leer causa y efecto en una correlación.** Un pico de la CCF muestra tiempos, no pruebas. Confírmalo con un experimento que cambie la entrada.

## Preguntas frecuentes

### ¿Qué serie debe ser x y cuál y?

Pon la entrada sospechosa como x, la primera serie, y la salida como y. Así, un pico en un rezago negativo significa que la entrada va adelante, como se espera.

### ¿Por qué la CCF no es simétrica como la ACF?

La ACF de una serie en el rezago k es igual a su valor en el rezago −k. Con dos series distintas, que x vaya adelante de y no es lo mismo que y vaya adelante de x, así que los dos lados difieren.

### ¿Cuántos rezagos debo ver?

Los suficientes para cubrir el retraso más largo posible, y por lo general no más de unos n/4. Con 40 lecturas, los rezagos −6 a +6 cubren una hora hacia cada lado.

### ¿Qué hago con el retraso una vez que lo conozco?

Usa la entrada rezagada en una regresión o en un modelo de función de transferencia, alinea los datos antes de una [gráfica de dispersión](learn:scatterplot), o mueve el punto de control aguas arriba para que las correcciones actúen antes.
