---
title: Intervalos de confianza explicados, con un ejemplo resuelto
description: Qué es un intervalo de confianza, cómo se calcula para una media, una desviación estándar y una proporción, y qué fija su ancho.
slug: intervalos-de-confianza
category: hypothesis-tests
tools:
related: hypothesis-testing-explained, p-value-explained, tolerance-intervals, sample-size-for-estimation, one-sample-t-test, one-proportion-test
updated: 2026-12-02
---

Un **intervalo de confianza** es un rango, calculado con una muestra, que probablemente contiene el valor real de un parámetro del proceso, como su media, su desviación estándar o su tasa de defectos. Un intervalo de confianza de 95% sale de un método que atrapa el valor real en el 95% de las muestras. Su ancho dice qué tan bien fijan los datos ese valor: un intervalo angosto quiere decir que lo conoces bien, uno ancho que necesitas más datos. Para decisiones de ingeniería muchas veces es más útil que un valor p, porque muestra el tamaño de un efecto, no solo si existe.

## En palabras sencillas

Cualquier número calculado con una muestra, como un promedio, se aleja un poco del valor real que obtendrías midiéndolo todo. Un intervalo de confianza es un rango alrededor de ese número, construido para que atrape el valor real en 95 de cada 100 muestras. Su ancho te dice qué tan bien conoces el valor: un rango angosto quiere decir que lo conoces bien, uno ancho que necesitas más datos. A menudo es más útil que una respuesta de sí o no, porque muestra qué tan grande podría ser una diferencia.

## La idea en una imagen

Toma una muestra de diez piezas y calcula la media. Toma otras diez y la media saldrá un poco distinta. El error estándar, s/√n, mide cuánto se mueven las medias de muestra. Un intervalo de confianza se extiende desde la media de la muestra unos cuantos errores estándar hacia cada lado, lo suficiente para atrapar la media real la mayoría de las veces:

```formula
x̄ ± t(1 − α/2, n − 1) · s / √n
```

El valor t viene de la distribución t con n − 1 grados de libertad. Es mayor que el valor z normal de 1.96 en muestras chicas, para tomar en cuenta la incertidumbre extra de estimar σ con los mismos datos.

## Ejemplo resuelto: resistencia al desprendimiento de soportes pegados

Una planta pega soportes de acero a paneles con un adhesivo estructural. El diseño pide una resistencia promedio al desprendimiento de al menos 400 N. El laboratorio jala diez soportes de una corrida de prueba:

| Soporte | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Resistencia (N) | 412 | 398 | 425 | 407 | 391 | 418 | 403 | 429 | 396 | 411 |

La media es x̄ = 409.0 N y la desviación estándar muestral es s = 12.490 N.

```formula
EE = s / √n = 12.490 / √10 = 3.9497 N
t(0.975, 9) = 2.2622
IC de 95% = 409.0 ± 2.2622 × 3.9497 = 409.0 ± 8.93 N, de 400.07 a 417.93 N
```

Lo más probable es que la resistencia media real de este proceso esté entre 400.1 y 417.9 N. Puedes revisar cada paso en la [supercalculadora](learn:super-calculator): `TINV(0.975, 9)` da 2.26215716280.

**¿Cumple el requisito de 400 N?** La pregunta es de un lado: solo una media baja es problema. La cota inferior de confianza de 95% de un lado usa t(0.95, 9) = 1.8331:

```formula
cota inferior = 409.0 − 1.8331 × 3.9497 = 401.76 N
```

Con 95% de confianza, la media es de al menos 401.8 N, así que se cumple el requisito sobre la media, aunque con poco margen. Fíjate en que dos de los diez soportes, con 398 y 391 N, quedan abajo de 400 N. El intervalo es sobre la **media**, no sobre soportes individuales; si el requisito aplica a cada soporte, necesitas un [intervalo de tolerancia](learn:tolerance-intervals) o un [análisis de capacidad](learn:process-capability-explained).

## Elegir el nivel de confianza

Más confianza quiere decir un intervalo más ancho, con los mismos datos:

| Confianza | t (9 grados de libertad) | Medio ancho (N) | Intervalo (N) |
| --- | --- | --- | --- |
| 90% | 1.8331 | 7.24 | 401.76 a 416.24 |
| 95% | 2.2622 | 8.93 | 400.07 a 417.93 |
| 99% | 3.2498 | 12.84 | 396.16 a 421.84 |

El intervalo de 99% baja de 400 N. Nada cambió en los soportes; solo pediste más certeza, y el precio es el ancho. Lo usual es 95%. Un intervalo de 90% de dos lados tiene como extremo inferior la cota de 95% de un lado, por eso los dos dan 401.76 N.

## El tamaño de muestra fija el ancho

El medio ancho se reduce con la raíz cuadrada del tamaño de muestra, así que para reducirlo a la mitad se necesitan unas cuatro veces más datos. Para un proceso con s = 12.5 N, el medio ancho de 95% para la media es:

```chart
{"type": "lines", "title": "Medio ancho de un intervalo de confianza de 95% para la media (s = 12.5 N)", "x": ["3", "5", "10", "20", "40", "80"], "series": [{"name": "Medio ancho", "y": [31.05, 15.52, 8.94, 5.85, 4.0, 2.78]}], "xLabel": "Tamaño de muestra n", "yLabel": "Medio ancho (N)"}
```

Pasar de 3 a 10 piezas reduce el medio ancho de 31.1 a 8.9 N, una gran ganancia, porque mejoran tanto √n como el valor t. Pasar de 40 a 80 piezas solo lo lleva de 4.0 a 2.8 N. Decide qué tan precisa debe ser la estimación y luego elige n; ve [tamaño de muestra para estimación](learn:sample-size-for-estimation).

## Qué quiere decir "95% de confianza"

El 95% describe el método, no un intervalo en particular. Si repitieras la prueba muchas veces y calcularas un intervalo cada vez, cerca del 95% de esos intervalos contendría la media real. En una simulación por computadora de 10,000 pruebas así, de un proceso con media real de 410 N y σ = 12.5 N, el 94.7% de los intervalos de 95% contuvo 410 N, como se espera dentro del ruido de la simulación.

Para un solo intervalo, la media real está adentro o no; no sabes cuál de las dos. Decir "hay 95% de probabilidad de que la media real esté entre 400.1 y 417.9 N" es una forma corta común, pero en sentido estricto la confianza está en el procedimiento.

## Intervalos para otros parámetros

**Desviación estándar.** Muchas veces la variación importa más que la media. Para datos normales, el intervalo para σ usa la distribución chi-cuadrada:

```formula
s · √((n − 1) / χ²(0.975, n − 1))  a  s · √((n − 1) / χ²(0.025, n − 1))
```

Con χ²(0.975, 9) = 19.023 y χ²(0.025, 9) = 2.700, los soportes dan de 8.59 a 22.80 N. El intervalo es ancho y desigual: diez piezas estiman una desviación estándar solo a grandes rasgos, por eso los índices de capacidad de muestras chicas son tan inciertos. `CHISQINV(0.975, 9)` da el 19.023.

**Proporción.** Una prueba de grietas encuentra 2 soldaduras agrietadas en 250, así que p̂ = 0.8%. El intervalo sencillo de los libros (de Wald), p̂ ± 1.96√(p̂(1 − p̂)/n), da 0.8% ± 1.10%, de −0.30% a 1.90%. Una tasa de defectos negativa es imposible, señal de que el método falla con conteos chicos. El intervalo de Wilson se queda entre 0 y 1 y se porta bien con pocos defectos:

```formula
(p̂ + z²/2n ± z·√(p̂(1 − p̂)/n + z²/4n²)) / (1 + z²/n)
```

Con z = 1.96 y n = 250, da de 0.22% a 2.87%. Para conteos de defectos así de chicos, prefiere Wilson o un intervalo exacto; ve la [prueba de 1 proporción](learn:one-proportion-test).

## Intervalos de confianza y pruebas de hipótesis

Un intervalo de 95% de dos lados contiene exactamente los valores que una prueba de dos colas con α = 0.05 no rechazaría. El intervalo de los soportes, de 400.07 a 417.93 N, excluye 400 N pero por muy poco, así que una [prueba t de 1 muestra](learn:one-sample-t-test) de dos colas con μ = 400 N da t = 9.0 / 3.9497 = 2.279 y p = 0.049, apenas abajo de 0.05. El intervalo dice más: muestra el rango plausible de la media, algo que un valor p solo no puede. Ve [pruebas de hipótesis explicadas](learn:hypothesis-testing-explained) y [qué significa el valor p](learn:p-value-explained).

Para una diferencia entre dos grupos aplica la misma lógica: si el intervalo de la diferencia incluye el cero, los datos no muestran una diferencia; si lo excluye, sus extremos muestran qué tan grande podría ser plausiblemente la diferencia.

## Errores comunes

- **Tomar el intervalo como un rango para piezas individuales.** Es sobre la media. Los valores individuales se dispersan mucho más, aquí de 391 a 429 N.
- **Usar z = 1.96 con muestras chicas.** Con n = 10, t = 2.262, y el intervalo con z sería cerca de 13% más angosto de lo debido.
- **Ignorar cómo se juntaron los datos.** Diez soportes de un solo lote de adhesivo dan un intervalo para ese lote, no para la producción del mes que viene.
- **Usar el intervalo de Wald para defectos raros.** Puede salir negativo y cubre la tasa real menos veces de lo que dice.
- **Comparar dos grupos según si sus intervalos se traslapan.** Intervalos que se traslapan pueden esconder una diferencia significativa. Calcula el intervalo de la diferencia misma, por ejemplo con una [prueba t de 2 muestras](learn:two-sample-t-test).

## Preguntas frecuentes

### ¿Cuál es la diferencia entre un intervalo de confianza y uno de tolerancia?

Un intervalo de confianza encierra un parámetro, como la media. Un [intervalo de tolerancia](learn:tolerance-intervals) encierra una proporción dada de los valores individuales, como el 99% de todas las piezas, con una confianza dada. Para especificaciones que aplican pieza por pieza, el intervalo de tolerancia responde la pregunta correcta.

### ¿Por qué mi intervalo es tan ancho?

Muy pocos datos, demasiada variación, o las dos cosas. El medio ancho es proporcional a s/√n. Reduce el ruido de la medición o toma más muestras: cuatro veces más datos reducen el ancho a la mitad.

### ¿Puedo hacer un intervalo de un solo lado?

Sí, cuando solo importa una dirección, como una resistencia mínima o una impureza máxima. Usa t(1 − α, n − 1) en lugar de t(1 − α/2, n − 1) y reporta solo la cota que importa, como la cota inferior de 401.76 N de arriba.

### ¿El intervalo de confianza supone datos normales?

El intervalo para la media es bastante robusto, sobre todo conforme crece n, porque las medias de muestra tienden a una distribución normal. El intervalo para la desviación estándar es mucho más sensible a datos no normales. Revisa la forma con una [prueba de normalidad](learn:normality-test) o una [gráfica de probabilidad](learn:probability-plot).
