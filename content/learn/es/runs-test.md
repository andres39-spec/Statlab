---
title: Prueba de corridas: revisar si una secuencia de datos es al azar
description: Cómo la prueba de corridas cuenta corridas arriba y abajo de la media o la mediana para revisar si datos en orden de tiempo son aleatorios, con un ejemplo.
slug: prueba-de-corridas
category: hypothesis-tests
tools: stat.nonparametrics.runs
related: run-chart, autocorrelation, special-cause-tests, individuals-chart, i-mr-chart, common-vs-special-cause-variation
updated: 2026-12-02
---

La **prueba de corridas** (también llamada prueba de rachas o de Wald–Wolfowitz) revisa si una secuencia de observaciones en orden de tiempo se ve aleatoria. Marca cada valor como arriba o abajo de una línea de referencia, normalmente la media o la mediana, y cuenta las **corridas**: tramos seguidos de valores del mismo lado. Muy pocas corridas significa que los datos se agrupan, como pasa cuando un proceso tiene deriva o ciclos. Demasiadas corridas significa que los datos se alternan, como pasa cuando dos fuentes se turnan o alguien sobreajusta. La mayoría de las pruebas suponen observaciones independientes; la prueba de corridas revisa ese supuesto directamente.

## En palabras sencillas

Las lecturas tomadas en orden de tiempo deberían parecer una baraja revuelta si nada las está empujando. La prueba de rachas marca cada lectura como arriba o abajo del centro y cuenta los tramos seguidos de un mismo lado, como contarías rachas de águilas y soles. Muy pocos tramos significan que las lecturas se agrupan, como cuando un proceso deriva o tiene ciclos; demasiados significan que se turnan, como cuando dos fuentes se alternan o alguien ajusta de más.

## Cuándo usarla

- Revisar si las lecturas repetidas de un estándar de verificación en un sistema de medición tienen deriva o ciclos.
- Revisar que los residuos de un modelo, o los datos para una gráfica de control, se comporten como valores independientes.
- Buscar un patrón demasiado sutil para las reglas de causas especiales de una gráfica de control.

## Cómo funciona

Hipótesis:

- H₀: la secuencia es aleatoria; cualquier orden de los valores arriba y abajo de la línea de referencia es igual de probable.
- H₁: la secuencia no es aleatoria (muy pocas o demasiadas corridas). Las versiones de una cola prueban solo agrupamiento (muy pocas) o solo alternancia (demasiadas).

Pasos:

1. Elige la línea de referencia: la media o la mediana. Los valores que caen justo en la línea se descartan.
2. Cuenta n₁ valores arriba de la línea y n₂ abajo, con N = n₁ + n₂.
3. Cuenta las corridas, R. Por ejemplo, + + − + + + − − tiene 4 corridas.
4. Bajo H₀, R tiene esta media y esta varianza:

```formula
E(R) = 2·n₁·n₂ / N + 1
Var(R) = 2·n₁·n₂·(2·n₁·n₂ − N) / (N² · (N − 1))
```

5. Con muestras más grandes (n₁ y n₂ ambos mayores que unos 10), usa la aproximación normal:

```formula
z = (R − E(R)) / √Var(R)
```

El valor p de dos colas es 2 × P(Z > |z|). Con muestras pequeñas, la distribución exacta de R (que cuenta todos los arreglos posibles de los n₁ signos más y los n₂ signos menos) da el valor p. Algunos textos también restan 0.5 a |R − E(R)| como corrección por continuidad.

El NIST/SEMATECH e-Handbook of Statistical Methods describe la prueba en su sección sobre la [prueba de corridas para detectar falta de aleatoriedad](https://www.itl.nist.gov/div898/handbook/eda/section3/eda35d.htm) (en inglés).

Supuestos: los valores están en su verdadero orden de tiempo (o de posición), y la línea de referencia se fija antes de contar. La prueba solo usa los signos, así que no supone nada sobre la forma de la distribución.

## Ejemplo

Una planta de electrónica usa una estación de prueba automática para medir resistores de precisión de 100 Ω. Cada 3 horas, la estación mide un resistor patrón de verificación con un valor certificado, y el técnico registra la desviación respecto a ese valor en miliohms (mΩ). Estas son 28 lecturas, tres días y medio de verificaciones:

1.2, 2.5, 0.9, 1.7, −0.6, 0.1, −1.4, 1.0, 2.2, 3.1, 1.5, −0.9, −2.0, 0.2, −1.1, −0.4, 1.9, 0.8, 2.6, −0.3, −1.7, 0.4, −0.8, 1.3, 2.0, −1.2, 0.0, 1.4

```chart
{"type": "run", "title": "Desviación del resistor patrón en la estación de prueba", "y": [1.2, 2.5, 0.9, 1.7, -0.6, 0.1, -1.4, 1.0, 2.2, 3.1, 1.5, -0.9, -2.0, 0.2, -1.1, -0.4, 1.9, 0.8, 2.6, -0.3, -1.7, 0.4, -0.8, 1.3, 2.0, -1.2, 0.0, 1.4], "center": 0.51, "xLabel": "Verificación (cada 3 horas)", "yLabel": "Desviación del valor certificado (mΩ)"}
```

En una gráfica de individuos, ninguna de las ocho pruebas de causas especiales se activa: todos los puntos están bien dentro de los límites y la corrida más larga de un mismo lado es de 5. La prueba de corridas mira la secuencia completa:

- Media = 0.51 mΩ. Signos respecto a la media: + + + + − − − + + + + − − − − − + + + − − − − + + − − +
- n₁ = 14 arriba, n₂ = 14 abajo, N = 28.
- Corridas: R = 9.
- E(R) = 2 × 14 × 14/28 + 1 = 15.
- Var(R) = 2 × 14 × 14 × (392 − 28)/(28² × 27) = 6.74, así que la desviación estándar es 2.60.
- z = (9 − 15)/2.60 = −2.31, valor p de dos colas = 0.021 (aproximación normal).

La distribución exacta de R da un valor p de dos colas de 0.031. La mediana es 0.60 mΩ, y como ningún valor cae entre la media y la mediana, las corridas respecto a la mediana son las mismas y el resultado es idéntico.

## Cómo interpretar los resultados

### En palabras sencillas

Las lecturas de verificación vienen en 9 tramos donde se esperarían unos 15, así que se agrupan: el valor p, la probabilidad de tan pocos tramos si el orden fuera aleatorio, es 0.021. La mayoría de los tramos duran de 3 a 5 verificaciones, de 9 a 15 horas, lo que coincide con el vaivén de temperatura de día y de noche en el área de pruebas. Todo el vaivén, unos 5 miliohms, es pequeño junto a la tolerancia de los resistores, así que la estación sigue sirviendo. Pero las lecturas cercanas en el tiempo se parecen, así que un estudio de medición dentro de un solo turno subestimaría cuánto varía la estación. Registra la temperatura del área con cada verificación para confirmar la causa.

### Los detalles

- **El valor p** de 0.021 dice que las lecturas no son una secuencia aleatoria. Hay 6 corridas menos de las esperadas: las lecturas se agrupan.
- **La dirección cuenta la historia.** Muy pocas corridas significa agrupamiento. La mayoría de las corridas duran de 3 a 5 verificaciones, de 9 a 15 horas, lo que coincide con un ciclo de temperatura de día y noche en el área de prueba. La causa probable es el coeficiente de temperatura del resistor patrón o de la referencia de la estación.
- **En términos de ingeniería**, el rango total de unos 5 mΩ es pequeño frente a la tolerancia de ±100 mΩ (±0.1%) de los resistores que prueba la estación, así que la estación sigue siendo adecuada para su uso. Pero las lecturas consecutivas no son independientes, así que un estudio del sistema de medición hecho dentro de un solo turno subestimaría la variación de la estación. Registrar la temperatura del área con cada verificación confirmaría la causa.

## Errores comunes

- **Ordenar los datos primero.** La prueba de corridas solo tiene sentido con los datos en el orden en que se produjeron. Una columna ordenada tiene exactamente 2 corridas.
- **Mover la línea de referencia después de ver los datos.** Reporta si usaste la media o la mediana.
- **Confiar solo en ella.** El conteo dice que el orden no es aleatorio, no cuál es el patrón. Una [gráfica de corridas](learn:run-chart) o una gráfica de [autocorrelación](learn:autocorrelation) muestran si se trata de una deriva, un ciclo o un cambio de nivel.
- **Usar la aproximación normal con series muy cortas.** Con menos de unos 10 valores de algún lado, usa el valor p exacto.

## Preguntas frecuentes

### ¿Qué significa en la práctica que haya muy pocas corridas?

Que el proceso se queda de un lado del centro más tiempo del que permite el azar: deriva, ciclos, cambios entre lotes o entre operadores. Es el mismo tipo de señal que la Prueba 2 de las [pruebas de causas especiales](learn:special-cause-tests), pero repartida en toda la serie en lugar de en una sola corrida larga.

### ¿Qué significa que haya demasiadas corridas?

Que los valores cambian de lado más seguido de lo que permite el azar. Las causas comunes son dos fuentes que se alternan (dos dispositivos de sujeción, dos husillos, dos proveedores que se turnan) o un operador que ajusta el proceso después de cada lectura.

### ¿Uso la media o la mediana?

Cualquiera funciona; elige una antes de contar. La mediana divide los datos en partes iguales y no se mueve con los atípicos, así que es la elección habitual en las gráficas de corridas. Con datos asimétricos, las dos pueden dar conteos distintos; con datos más o menos simétricos coinciden, como en el ejemplo.

### ¿Qué diferencia hay entre esta prueba y las corridas hacia arriba o abajo?

Las corridas respecto a la media o la mediana cuentan tramos de un mismo lado de una línea. Las corridas hacia arriba o abajo cuentan tramos de valores que suben o bajan, lo que las hace más sensibles a tendencias y oscilaciones. Una [gráfica de corridas](learn:run-chart) suele reportar las dos.
