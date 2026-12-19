---
title: Prueba de equivalencia en diseño cruzado 2×2, con ejemplo
description: Cómo un diseño cruzado 2×2 prueba equivalencia con cada unidad como su propio control, cómo se manejan el periodo y el arrastre, y cómo leer el intervalo.
slug: prueba-de-equivalencia-diseno-cruzado
category: hypothesis-tests
tools: stat.equivalence.crossover
related: equivalence-test-two-sample, equivalence-test-paired, paired-t-test, two-sample-t-test, mixed-effects-model
updated: 2026-12-02
---

Un **diseño cruzado 2×2** prueba dos tratamientos, uno de prueba (T) y uno de referencia (R), sobre las mismas unidades en dos periodos. La mitad de las unidades recibe R primero y T después (secuencia RT); la otra mitad recibe T primero y R después (secuencia TR). Cada unidad funciona como su propio control, así que las grandes diferencias entre unidades desaparecen, y el orden balanceado permite que el análisis separe el efecto del tratamiento de cualquier cambio entre periodos. La **prueba de equivalencia en diseño cruzado** aplica TOST a la diferencia entre tratamientos estimada de esta forma, para demostrar que T y R dan la misma media dentro de un margen.

## En palabras sencillas

Para mostrar que un refrigerante más barato funciona igual que el actual, podrías usar cada uno en máquinas distintas, pero las máquinas difieren tanto que la comparación se ahoga en ruido. Un ensayo cruzado usa los dos refrigerantes en cada máquina, uno después del otro, con la mitad de las máquinas empezando con cada uno. Cada máquina se compara consigo misma, y el orden equilibrado separa el efecto del refrigerante de cualquier cosa que haya cambiado entre las dos semanas. La prueba pide entonces evidencia de que la diferencia es menor que un margen acordado de antemano, en lugar de solo no encontrar una.

## Cuándo usarla

- Las unidades difieren mucho entre sí, pero cada una puede recibir los dos tratamientos: máquinas, prensas, vehículos de prueba, hornos, líneas.
- Algo puede cambiar entre los dos periodos, como un lote nuevo de insertos, la temporada o el desgaste, y no puedes correr los dos tratamientos al mismo tiempo en una unidad.
- El efecto del primer tratamiento se puede eliminar antes de que empiece el segundo periodo, con un lavado, una limpieza, un reinicio o un periodo de descanso. Esto es el **periodo de lavado**.

Si cada unidad solo puede recibir un tratamiento, usa la [prueba de equivalencia de 2 muestras](learn:equivalence-test-two-sample). Si las dos mediciones se toman a la vez sin efecto de periodo, como al comparar medidores, usa la [prueba de equivalencia pareada](learn:equivalence-test-paired).

## Cómo funciona

Modela cada respuesta como unidad + periodo + tratamiento + error. Para la unidad i, toma la mitad de la diferencia entre sus dos periodos:

```formula
pdᵢ = (yᵢ,periodo 1 − yᵢ,periodo 2) / 2
```

El nivel propio de la unidad se cancela. En la secuencia RT el valor esperado de pd es (R − T)/2 más la mitad del efecto del periodo; en la secuencia TR es (T − R)/2 más el mismo término del periodo. Restar las medias de las secuencias elimina el término del periodo:

```formula
T − R = media(pd | TR) − media(pd | RT)
EE = s_pd · √(1/n_RT + 1/n_TR),   gl = n_RT + n_TR − 2
```

donde s_pd es la desviación estándar combinada de pd dentro de las secuencias. Sumar las dos medias, en cambio, estima el efecto del periodo (periodo 1 menos periodo 2). La prueba de equivalencia es entonces TOST sobre T − R: la equivalencia queda demostrada cuando el **intervalo de confianza de 90%** queda dentro de los límites (δ_L, δ_U), fijados de antemano.

El análisis supone que no hay **arrastre**, es decir, que el primer tratamiento no afecta el segundo periodo. Una prueba de arrastre compara los totales de las unidades entre secuencias, pero compara unidades con unidades y tiene poca potencia. Un buen periodo de lavado es la protección real.

## Ejemplo

Una planta de maquinado quiere cambiar sus tornos a un refrigerante más barato (T) si la vida de la herramienta se mantiene dentro de ±20 piezas por filo de inserto del refrigerante actual (R), cerca de ±5%. Los tornos difieren en edad y estado del husillo, así que doce tornos se usan como sus propios controles. Seis corren R una semana y luego T (después de vaciar y lavar el tanque), y seis corren T primero. La respuesta es el número medio de piezas por filo de inserto durante la semana:

| Torno | Secuencia | Periodo 1 | Periodo 2 | pd |
| --- | --- | --- | --- | --- |
| 1 | RT | 401 | 392 | 4.5 |
| 2 | RT | 412 | 423 | −5.5 |
| 3 | RT | 373 | 387 | −7.0 |
| 4 | RT | 342 | 352 | −5.0 |
| 5 | RT | 360 | 382 | −11.0 |
| 6 | RT | 345 | 367 | −11.0 |
| 7 | TR | 399 | 408 | −4.5 |
| 8 | TR | 418 | 455 | −18.5 |
| 9 | TR | 375 | 390 | −7.5 |
| 10 | TR | 352 | 377 | −12.5 |
| 11 | TR | 403 | 418 | −7.5 |
| 12 | TR | 422 | 413 | 4.5 |

```chart
{"type": "lines", "title": "Vida media de la herramienta por periodo y secuencia", "x": ["Periodo 1", "Periodo 2"], "series": [{"name": "Secuencia RT (R, luego T)", "y": [372.17, 383.83]}, {"name": "Secuencia TR (T, luego R)", "y": [394.83, 410.17]}], "xLabel": "Periodo", "yLabel": "Piezas por filo de inserto"}
```

La media de pd es −5.833 en la secuencia RT y −7.667 en la secuencia TR, y la s_pd combinada es 6.791 con 10 grados de libertad.

| Cantidad | Estimación | EE | t | P |
| --- | --- | --- | --- | --- |
| T − R | −1.83 | 3.92 | | |
| Prueba inferior, T − R ≤ −20 | | | 4.63 | < 0.001 |
| Prueba superior, T − R ≥ +20 | | | −5.57 | < 0.001 |
| Periodo 2 − periodo 1 | 13.5 | 3.92 | 3.44 | 0.006 |
| Arrastre (totales por secuencia) | | | −1.64 | 0.13 |

El intervalo de confianza de 90% para T − R es −1.83 ± 1.812 × 3.92, de **−8.9 a 5.3 piezas**, bien dentro de ±20. El refrigerante más barato es equivalente en vida de la herramienta (p < 0.001).

## Cómo interpretar los resultados

### En palabras sencillas

El refrigerante más barato da unas 1.8 piezas menos por filo de inserto, y el rango que atrapa la diferencia verdadera 90 veces de cada 100 va de 8.9 piezas menos a 5.3 más. Los dos extremos quedan muy dentro del margen de 20 piezas hacia cada lado, así que los refrigerantes son equivalentes, con una probabilidad menor a 1 en 1,000 de datos así si la diferencia en realidad fuera de 20 o más. La vida de la herramienta subió unas 13.5 piezas en la segunda semana con los dos refrigerantes, quizá por un nuevo lote de insertos; el orden equilibrado lo cancela. Cambia de refrigerante, y sigue drenando y enjuagando los depósitos entre cambios.

### Los detalles

- **Los refrigerantes son equivalentes.** El refrigerante más barato puede costar a lo más unas 9 piezas por filo, un poco más de 2%, y hasta podría ser ligeramente mejor.
- **Algo mejoró en la segunda semana.** Descontando el refrigerante, la vida de la herramienta fue unas 13.5 piezas mayor en el periodo 2, quizá por un lote nuevo de insertos. Las dos líneas de la gráfica suben. Como cada refrigerante aparece igual en cada periodo, este corrimiento se cancela en la estimación del tratamiento.
- **El diseño se pagó solo.** Las vidas medias de herramienta de los tornos tienen una desviación estándar de unas 28 piezas. Tratar los 24 resultados como dos grupos independientes da un intervalo de 90% de −22.5 a 18.8 piezas, que no cumple el margen de ±20. Un análisis pareado simple que ignora el efecto del periodo da de −11.8 a 8.1 piezas, más ancho que el resultado del diseño cruzado porque el corrimiento del periodo infla las diferencias.
- **No hay señal de arrastre,** pero con p = 0.13 en una prueba de poca potencia, esa afirmación se apoya tanto en el vaciado y lavado del tanque como en los datos.

## Errores comunes

- **Saltarse el periodo de lavado.** Si los residuos del primer refrigerante afectan la segunda semana, la estimación del tratamiento queda sesgada y el análisis no puede corregirla.
- **Secuencias desbalanceadas o no aleatorias.** Asigna las unidades a RT y TR al azar, en números iguales, para que el efecto del periodo se cancele.
- **Analizar como una prueba t pareada.** Ignora el efecto del periodo, lo que infla el error o, con secuencias desiguales, sesga la estimación.
- **Usar un intervalo de 95%.** TOST al 5% corresponde a un intervalo de 90%.
- **Ignorar las bajas.** Una unidad con un solo periodo no aporta nada a pd. Planea una o dos unidades de reserva.

## Preguntas frecuentes

### ¿Qué es un diseño cruzado 2×2?

Dos tratamientos, dos periodos y dos secuencias (RT y TR). Cada unidad recibe los dos tratamientos, en un orden elegido al azar, así que sirve como su propio control.

### ¿Qué es el arrastre y cómo lo evito?

El arrastre es un efecto del tratamiento del primer periodo que dura hasta el segundo. Evítalo con un periodo de lavado lo bastante largo o completo para que cada unidad vuelva a su estado normal antes del periodo 2.

### ¿Los límites de equivalencia pueden ser un cociente, como de 90% a 111%?

Sí. Analiza los logaritmos de las respuestas, prueba la diferencia de logaritmos contra ln(0.90) y ln(1.11) y convierte el intervalo de vuelta a un cociente. Esto conviene cuando los efectos crecen con el nivel de la respuesta.

### ¿Por qué no correr los dos refrigerantes en tornos distintos al mismo tiempo?

Porque entonces las diferencias entre tornos serían parte de la comparación. Aquí son varias veces más grandes que el efecto de interés, así que un estudio en paralelo necesitaría muchos más tornos.
