---
title: Diseño de parcelas divididas: factores difíciles de cambiar
description: Cuando un factor es difícil de cambiar, las corridas comparten su ajuste. Cómo planear un diseño de parcelas divididas, sus dos errores y un ejemplo.
slug: diseno-de-parcelas-divididas
category: doe
tools: stat.doe.factorial.split-plot, stat.doe.factorial.analyze-split-plot
related: factorial-design, doe-explained, effects-plots, general-linear-model, definitive-screening-design, sample-size-2-level-factorial-design
updated: 2026-12-27
---

Un **diseño de parcelas divididas** (split-plot) es un experimento en el que algunos factores se fijan una sola vez para un grupo de corridas, porque cambiarlos es lento o caro, mientras los demás cambian de una corrida a otra. Cada grupo es una **parcela completa** y las corridas dentro de él son sus **subparcelas**. Los dos tipos de factores se juzgan contra dos errores distintos, y tratar las corridas como si cada una se hubiera preparado de nuevo lleva a conclusiones equivocadas sobre ambos.

## En palabras sencillas

Digamos que quieres comparar dos temperaturas de horno y dos recetas de galletas. Nadie calienta el horno de nuevo para cada galleta: lo calientas una vez y horneas una charola con las dos recetas. Las recetas se comparan lado a lado en la misma charola, así que se notan diferencias pequeñas. Las temperaturas se comparan entre charolas, y puede haber pocas charolas aunque cada una lleve muchas galletas. Un diseño de parcelas divididas planea ese experimento a propósito, y su análisis hace dos preguntas por separado: ¿importó el horno, considerando cuánto difiere una charola de la siguiente?, y ¿importó la receta, considerando cuánto difieren dos galletas de la misma charola?

## Cuándo usarlo

- De uno a tres factores son difíciles de cambiar: la temperatura de un horno, un molde, un lote de material, la posición de una máquina.
- Los demás factores son fáciles de cambiar dentro de cada ajuste de esos.
- Volver a ajustar todo en cada corrida haría el experimento demasiado largo, o la gente se saltaría los ajustes sin decirlo.
- Cuando todos los factores se pueden volver a ajustar en cada corrida, haz un [factorial](learn:factorial-design) completamente aleatorizado, que los juzga a todos igual de bien.

Los nombres vienen de los experimentos agrícolas: un campo completo recibe un riego, y sus parcelas pequeñas reciben semillas distintas.

## Cómo funciona

Aleatoriza dos veces: el orden de las parcelas completas y luego el orden de las corridas dentro de cada una. Fija de nuevo los factores difíciles en cada parcela completa, aunque la siguiente tenga el mismo ajuste; sin eso, dos parcelas completas son en realidad una.

El resultado de una corrida tiene entonces dos fuentes de dispersión:

```formula
y = efectos + (error propio de la parcela completa) + (error propio de la corrida)
Varianza entre parcelas completas: σ²_PC     Varianza dentro de ellas: σ²
```

Un factor difícil de cambiar se compara entre parcelas completas, así que su prueba usa el error de las parcelas completas. Un factor fácil, y su interacción con uno difícil, se compara dentro de las parcelas completas, donde el error propio de la parcela se cancela. En un diseño balanceado con m corridas en cada parcela completa:

```formula
Factores difíciles y sus interacciones:  F = CM(efecto) / CM(error de parcela completa)
Todo lo que lleva un factor fácil:       F = CM(efecto) / CM(error de subparcela)
E[CM(error de parcela completa)] = σ² + m·σ²_PC     E[CM(error de subparcela)] = σ²
σ̂²_PC = (CM(error de parcela completa) − CM(error de subparcela)) / m
```

Más corridas en cada parcela completa afinan los factores fáciles. Solo más parcelas completas afinan los difíciles.

Si cada repetición de las parcelas completas se hace en su propio día o con su propio lote, hazla un bloque, y sus diferencias salen del error de las parcelas completas.

## Ejemplo

Un taller aplica pintura en polvo a paneles de acero. La temperatura del horno de curado (170 o 190 °C) tarda una hora en estabilizarse, así que es difícil de cambiar. El voltaje de la pistola (60 o 90 kV) y el espesor de la película (50 u 80 µm) cambian de un panel a otro. El equipo hace ocho cargas de horno, cuatro a cada temperatura y con el horno ajustado de nuevo cada vez, y en cada carga cura cuatro paneles, uno por cada combinación de voltaje y película. La respuesta es la adherencia del recubrimiento en megapascales.

| Carga | Horno (°C) | 60 kV, 50 µm | 90 kV, 50 µm | 60 kV, 80 µm | 90 kV, 80 µm |
| --- | --- | --- | --- | --- | --- |
| 1 | 170 | 9.43 | 10.01 | 9.14 | 9.17 |
| 2 | 190 | 10.71 | 11.59 | 9.82 | 11.12 |
| 3 | 170 | 8.30 | 8.61 | 7.60 | 8.34 |
| 4 | 190 | 10.31 | 11.58 | 9.75 | 10.68 |
| 5 | 170 | 9.15 | 9.60 | 8.77 | 8.68 |
| 6 | 190 | 9.30 | 10.17 | 8.65 | 9.50 |
| 7 | 170 | 10.40 | 11.46 | 9.56 | 10.76 |
| 8 | 190 | 9.82 | 10.96 | 9.24 | 10.58 |

El análisis tiene dos partes, cada una con su propio error:

| Fuente | GL | SC | CM | F | p |
| --- | --- | --- | --- | --- | --- |
| **Entre cargas** | | | | | |
| Horno | 1 | 6.8450 | 6.8450 | 2.59 | 0.158 |
| Error de parcela completa | 6 | 15.8374 | 2.6396 | | |
| **Dentro de las cargas** | | | | | |
| Voltaje | 1 | 5.1681 | 5.1681 | 101.41 | < 0.001 |
| Película | 1 | 3.1501 | 3.1501 | 61.81 | < 0.001 |
| Horno × voltaje | 1 | 0.5778 | 0.5778 | 11.34 | 0.003 |
| Horno × película | 1 | 0.0008 | 0.0008 | 0.02 | 0.902 |
| Voltaje × película | 1 | 0.0021 | 0.0021 | 0.04 | 0.841 |
| Error de subparcela | 19 | 0.9683 | 0.0510 | | |

Los efectos son 0.93 MPa del horno, 0.80 del voltaje, −0.63 de la película y 0.27 del horno y el voltaje juntos. Los componentes de varianza son σ̂² = 0.0510 dentro de una carga y σ̂²_PC = (2.6396 − 0.0510)/4 = 0.6472 entre cargas: desviaciones estándar de 0.23 y 0.80 MPa.

```chart
{"type": "scatter", "title": "Adherencia de los 32 paneles por carga de horno", "x": [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 7, 8, 8, 8, 8], "y": [9.43, 10.01, 9.14, 9.17, 10.71, 11.59, 9.82, 11.12, 8.3, 8.61, 7.6, 8.34, 10.31, 11.58, 9.75, 10.68, 9.15, 9.6, 8.77, 8.68, 9.3, 10.17, 8.65, 9.5, 10.4, 11.46, 9.56, 10.76, 9.82, 10.96, 9.24, 10.58], "xLabel": "Carga de horno (impar: 170 °C, par: 190 °C)", "yLabel": "Adherencia (MPa)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

El voltaje de la pistola y el espesor de la película claramente importan. Pasar de 60 a 90 kilovoltios suma unos 0.80 megapascales de adherencia, y una película de 80 micrómetros en lugar de 50 quita unos 0.63. El voltaje ayuda más en el horno más caliente: unos 1.07 a 190 grados y 0.54 a 170.

El efecto propio del horno parece el mayor de todos, 0.93 megapascales, y aun así los datos no pueden distinguirlo del azar. Las cargas a la misma temperatura difieren entre sí casi lo mismo, y solo hubo cuatro cargas en cada una. Si la temperatura no hiciera ninguna diferencia, una brecha así de grande entre las cargas aparecería de todos modos unas 16 veces de cada 100. Así que pinta a 90 kilovoltios con la película más delgada y no pagues todavía por un horno más caliente. Para resolver lo del horno, haz más cargas: más paneles en cada carga no ayudarían. Y averigua por qué difieren tanto las cargas con el mismo ajuste, porque de ahí viene la mayor parte de la dispersión.

### Los detalles

- **El horno se juzga con 6 grados de libertad, no con 25.** Su F de 2.59 compara las temperaturas con la dispersión entre cargas: 32 paneles son solo 8 cargas.
- **El voltaje y la película se juzgan dentro de las cargas**, donde la dispersión es de 0.23 MPa y no de 0.80, así que efectos de 0.63 y 0.80 sobresalen mucho.
- **Horno × voltaje pertenece a las subparcelas** aunque el horno no: el efecto del voltaje se ve dentro de cada carga, y las cargas muestran si cambia con el horno.
- **Analizado como si cada panel tuviera su propio ajuste de horno, las dos respuestas cambian.** Un solo error combinado de 0.6722 le da al horno p = 0.004, una falsa alarma, y esconde la interacción con p = 0.36.
- **El siguiente experimento necesita cargas.** El error de parcela completa es σ² + 4σ²_PC, y el 98% viene de las cargas.

## Errores comunes

- **No notar que el diseño es de parcelas divididas.** Si el horno, el molde o el lote no se volvió a ajustar entre corridas, lo es, diga lo que diga el plan.
- **Analizar sin la columna de parcelas completas** cuando algunas se prepararon dos veces igual. Sus corridas cuentan entonces como una sola parcela, y todas las pruebas usan el error equivocado. El diseño que escribe StatLab trae esa columna, **Parcela completa**: elígela.
- **Saltarse el ajuste** cuando dos parcelas completas seguidas tienen el mismo valor.
- **Una sola parcela completa por cada ajuste de los factores difíciles.** Entonces nada mide la dispersión entre parcelas completas y los efectos de los factores difíciles no se pueden probar.
- **Agregar corridas dentro de las parcelas completas para aprender de los factores difíciles.** Agrega parcelas completas.
- **Aleatorizar una sola vez.** Revuelve las parcelas completas y luego las corridas dentro de cada una.

## Preguntas frecuentes

### ¿Es lo mismo que usar bloques?

No. Un bloque es una molestia que no estudias, como el día. Una parcela completa lleva un factor que sí quieres estudiar. Los dos se combinan: cada repetición de las parcelas completas puede ser un bloque.

### ¿Qué pasa si se pierde una corrida?

Las pruebas exactas necesitan que todas las parcelas completas tengan las mismas corridas. StatLab te pide dejar fuera esa parcela completa; un modelo de efectos mixtos, ajustado por máxima verosimilitud restringida, puede usar todas las corridas.

### ¿Se puede analizar un diseño sin réplicas?

Sí, con cuidado. Con una parcela completa por ajuste no hay error de parcela completa, así que los efectos de los factores difíciles solo se pueden comparar entre sí en una [gráfica normal propia](learn:effects-plots). StatLab dibuja una gráfica para cada parte, porque las dos tienen distinta dispersión.

### ¿Qué factores conviene que sean fáciles de cambiar?

Los que más te importan, si puedes elegir. Se comparan dentro de las parcelas completas, donde la dispersión suele ser menor.
