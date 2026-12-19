---
title: Prueba de equivalencia de 2 muestras (TOST): ¿lo nuevo es igual?
description: Cómo la prueba de equivalencia de 2 muestras demuestra que dos medias difieren menos que un margen fijo, con TOST de Welch, el intervalo de 90% y un ejemplo.
slug: prueba-de-equivalencia-de-2-muestras
category: hypothesis-tests
tools: stat.equivalence.two-sample
related: two-sample-t-test, equivalence-test-one-sample, equivalence-test-paired, equivalence-test-crossover, sample-size-2-sample-t, confidence-intervals-explained
updated: 2026-12-02
---

La **prueba de equivalencia de 2 muestras** demuestra que dos grupos independientes, como una máquina nueva y la actual, un material de segunda fuente y el de primera, o un horno nuevo y uno viejo, tienen medias que difieren menos que un margen fijado de antemano. Es la herramienta correcta para la afirmación "lo nuevo es tan bueno como lo viejo". Una [prueba t de 2 muestras](learn:two-sample-t-test) no puede sostener esa afirmación: un resultado no significativo solo quiere decir que los datos no mostraron una diferencia.

## En palabras sencillas

"El horno nuevo es igual de bueno que el viejo" es una afirmación que tienes que probar, no suponer. Una comparación común que no encuentra diferencia puede significar solo que probaste muy pocas piezas. La prueba de equivalencia pide a los datos evidencia de que los dos promedios difieren menos que un margen fijado de antemano. Si la evidencia no está, la respuesta honesta es "todavía no se demuestra", aunque no se haya encontrado diferencia.

## Cuándo usarla

- Para calificar una segunda máquina, línea, horno, cavidad de molde o proveedor contra el que ya está aprobado.
- Para validar un cambio de proceso cuyo objetivo es mantener igual la salida, como un material más barato o un ciclo más rápido.
- Siempre que la respuesta deseada sea "no hay diferencia", de modo que la carga de la prueba debe estar en demostrar la igualdad.

Si las dos mediciones vienen de las mismas unidades, usa la [prueba de equivalencia pareada](learn:equivalence-test-paired); si cada unidad recibe los dos tratamientos en dos periodos, usa el [diseño cruzado 2×2](learn:equivalence-test-crossover).

## Cómo funciona

Llama grupo de prueba al nuevo (media μ_T) y referencia al actual (μ_R). Elige límites de equivalencia δ_L < 0 < δ_U para la diferencia μ_T − μ_R antes de juntar los datos. TOST hace dos pruebas t unilaterales sobre la diferencia de medias muestrales, d = x̄_T − x̄_R:

```formula
EE = √(s_T²/n_T + s_R²/n_R)
t_L = (d − δ_L) / EE     t_U = (d − δ_U) / EE
```

Los grados de libertad salen de la fórmula de Welch, así que los dos grupos no necesitan la misma desviación estándar. La equivalencia queda demostrada cuando los dos valores p unilaterales son menores que α = 0.05, que es lo mismo que el **intervalo de confianza de 90%** para μ_T − μ_R quede completo dentro de (δ_L, δ_U). El valor p de la prueba es el mayor de los dos.

A veces los límites se fijan como porcentaje de la media de referencia, por ejemplo ±2%. Eso los convierte en números fijos una vez que se acuerda el valor de referencia, o en una prueba de cociente cuando el análisis se hace con logaritmos.

## Ejemplo

Un taller de tratamiento térmico agrega un segundo horno de carburizado. Antes de embarcar piezas del horno nuevo, el plan de validación exige que su dureza superficial media esté dentro de ±1.0 HRC del horno actual. Ocho engranes del mismo lote de acero pasan por cada horno y cada uno se mide una vez (HRC):

| Horno | Dureza (HRC) |
| --- | --- |
| Actual (referencia) | 45.0, 45.6, 45.4, 45.4, 46.0, 44.3, 44.6, 44.2 |
| Nuevo (prueba) | 44.7, 45.6, 44.7, 45.2, 43.0, 44.9, 43.9, 46.3 |

```chart
{"type": "boxplot", "title": "Dureza superficial de engranes por horno", "groups": [{"name": "Actual", "values": [45.0, 45.6, 45.4, 45.4, 46.0, 44.3, 44.6, 44.2]}, {"name": "Nuevo", "values": [44.7, 45.6, 44.7, 45.2, 43.0, 44.9, 43.9, 46.3]}], "yLabel": "Dureza (HRC)"}
```

Las medias son 44.79 HRC (nuevo) y 45.06 HRC (actual), así que d = −0.275 HRC. Las desviaciones estándar son 1.009 y 0.648 HRC, EE = 0.424 y los grados de libertad de Welch son 11.9.

| Prueba | Hipótesis nula | t | P |
| --- | --- | --- | --- |
| Inferior | μ_T − μ_R ≤ −1.0 | 1.71 | 0.057 |
| Superior | μ_T − μ_R ≥ +1.0 | −3.01 | 0.005 |

El intervalo de confianza de 90% para la diferencia es −0.275 ± 1.783 × 0.424, de **−1.03 a 0.48 HRC**. Su extremo inferior queda apenas fuera de −1.0, así que la equivalencia **no** queda demostrada (p = 0.057).

## Cómo interpretar los resultados

### En palabras sencillas

Los engranes del horno nuevo promedian 0.275 HRC más blandos. El rango que atrapa la diferencia verdadera 90 veces de cada 100 va de 1.03 más blandos a 0.48 más duros, y su extremo blando se asoma apenas más allá del margen de 1.0, así que la equivalencia no se demuestra: el valor p, la probabilidad de datos así si el horno nuevo en realidad diera 1.0 o más de blandura, es 0.057, arriba del umbral usual de 0.05. Una comparación común no encuentra diferencia, pero eso solo significa que los datos son muy pocos para saberlo. Con 8 engranes cada uno, un estudio así demuestra la equivalencia solo unas 37 veces de cada 100; unos 20 engranes por horno la subirían a cerca de 84. Prueba más engranes y deja el margen donde está.

### Los detalles

- **No se encontró diferencia, y tampoco se demostró equivalencia.** Una prueba t de 2 muestras con los mismos datos da p = 0.53. Leída como calificación, aprobaría el horno nuevo. La prueba de equivalencia dice que los datos todavía permiten que el horno nuevo sea hasta 1.03 HRC más suave, lo que queda fuera del margen.
- **El problema es el tamaño de muestra, no necesariamente el horno.** El intervalo es ancho porque solo hay ocho engranes por horno y las piezas del horno nuevo se dispersan más. Una simulación con las desviaciones estándar observadas le da a este diseño solo cerca de 37% de probabilidad de demostrar equivalencia aunque la diferencia real sea −0.275 HRC; unos 20 engranes por horno la subirían a cerca de 84%.
- **Mira también la dispersión.** La desviación estándar del horno nuevo es 1.0 HRC contra 0.65. Con ocho piezas cada uno, ese cociente no es significativo (prueba F, p = 0.27), pero vale la pena vigilarlo: medias iguales no garantizan capacidad igual.
- **Siguiente paso:** corre más engranes, de preferencia en varias cargas, y vuelve a probar con todos los datos. El margen sigue siendo ±1.0 HRC; no debe ampliarse para que el resultado pase.

## Errores comunes

- **Calificar con una prueba t de 2 muestras.** Un valor p no significativo es el resultado esperado de un estudio pequeño, sean o no equivalentes los grupos.
- **Fijar los límites después de ver los datos.** Los límites salen de la especificación, del cliente o del plan de validación, fijados de antemano.
- **Comparar dentro de una sola carga.** Ocho engranes de una carga miden esa carga. Reparte la muestra entre cargas y días si la afirmación es sobre el horno.
- **Olvidar la varianza.** La equivalencia de medias es solo una parte de la equivalencia de procesos. Compara también la dispersión y la capacidad.
- **Intercambiar prueba y referencia.** Con límites simétricos no importa; con límites asimétricos o porcentuales sí. Define en el plan cuál es la referencia.

## Preguntas frecuentes

### ¿En qué se diferencia la prueba de equivalencia de 2 muestras de la prueba t de 2 muestras?

La prueba t supone que las medias son iguales y busca evidencia de una diferencia. La prueba de equivalencia supone que difieren al menos en el margen y busca evidencia de que no. Solo la segunda puede sostener una afirmación de igualdad.

### ¿Uso la versión de Welch o la agrupada?

La de Welch, salvo que tengas buenas razones para creer que las desviaciones estándar son iguales. Aquí la versión agrupada da casi el mismo intervalo, de −1.02 a 0.47 HRC, porque los grupos son del mismo tamaño.

### ¿Cuántas muestras necesito para una prueba de equivalencia?

Más que para una prueba de diferencia con el mismo margen, porque todo el intervalo de 90% tiene que caber dentro de los límites. Planea con una desviación estándar realista y una diferencia real que no sea cero; consulta [tamaño de muestra para la t de 2 muestras](learn:sample-size-2-sample-t) y [cuántas muestras necesito](learn:how-many-samples).

### ¿Un resultado puede ser a la vez significativamente distinto y equivalente?

Sí, cuando la diferencia es real pero pequeña: el intervalo excluye el cero y aun así queda dentro de los límites. Con muestras grandes es común, y por lo general significa que el cambio es aceptable.
