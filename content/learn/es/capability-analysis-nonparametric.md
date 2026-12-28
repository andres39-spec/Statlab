---
title: Capacidad no paramétrica: Ppk sin suponer una distribución
description: Cómo estimar Pp y Ppk con los percentiles de los propios datos cuando ninguna distribución ajusta, por qué pide cientos de valores y un ejemplo con 800 piezas.
slug: analisis-de-capacidad-no-parametrica
category: capability
tools: stat.quality.capability.nonparametric
related: capability-analysis-nonnormal, individual-distribution-identification, capability-analysis-normal, tolerance-intervals, process-capability-explained
updated: 2026-12-02
---

Un **análisis de capacidad no paramétrico** estima la capacidad del proceso sin suponer ninguna distribución. En lugar de ajustar una curva normal u otra, lee el percentil 0.135, la mediana y el percentil 99.865 directamente de los datos ordenados y los usa en lugar de x̄ − 3σ, x̄ y x̄ + 3σ. Es el método de último recurso cuando ninguna distribución ajusta, y necesita una muestra grande para funcionar.

## En palabras sencillas

A veces ninguna curva sigue la forma de tus mediciones. Este tipo de análisis de capacidad, que revisa qué tan bien caben las piezas dentro de la especificación, lee entonces la respuesta directamente de los datos: ordena todos los valores, toma los del fondo, los del medio y los de hasta arriba, y compara ese tramo con el ancho que permite la especificación. Como los extremos de los datos deciden el resultado, necesita cientos de mediciones para ser confiable.

## Cuándo usarlo

- Tienes muchas mediciones (varios cientos o más) de un proceso estable, y ni una distribución normal, ni una [distribución no normal](learn:capability-analysis-nonnormal) ajustada, ni una transformación las describen bien.
- La forma tiene una causa física clara que ninguna distribución estándar captura, como una distribución de cima plana por el desgaste constante de la herramienta entre cambios.
- Quieres verificar un Ppk basado en un modelo: si la estimación por percentiles y el modelo difieren mucho, la cola del modelo es sospechosa.
- Con menos de varios cientos de valores, no lo uses. Mejor ajusta una distribución (ve la [identificación de distribución individual](learn:individual-distribution-identification)).

## Cómo funciona

Ordena los n valores. Estima cada percentil Xₚ en el rango (n + 1)p, interpolando entre valores vecinos, con la misma regla que se usa para los cuartiles. Después:

```formula
Pp = (LES − LEI) / (X₀.₉₉₈₆₅ − X₀.₀₀₁₃₅)
PPU = (LES − X₀.₅) / (X₀.₉₉₈₆₅ − X₀.₅)
PPL = (X₀.₅ − LEI) / (X₀.₅ − X₀.₀₀₁₃₅)
Ppk = mín(PPU, PPL)
```

Para un proceso normal son el Pp y el Ppk de siempre, porque los percentiles 0.135 y 99.865 de una distribución normal están en μ − 3σ y μ + 3σ.

El problema es el tamaño de muestra. El percentil 0.135 es el valor por debajo del cual caen 1.35 piezas de cada 1,000. Con la regla (n + 1)p, su rango (n + 1) × 0.00135 llega a 1 solo cuando n es 740 o más; con menos valores, el percentil queda más allá de la observación más pequeña y no se puede estimar sin un modelo. Incluso por encima de 740 valores, los percentiles extremos dependen de uno o dos valores extremos, así que son ruidosos. Algunos métodos suavizan las colas con una estimación de densidad por kernel; el principio es el mismo.

La otra medida no paramétrica es la fracción observada fuera de especificación. Cuando ninguna de n piezas está fuera, una cota superior exacta de confianza del 95% para la fracción real es 1 − 0.05^(1/n), cercana a 3/n.

## Ejemplo

Un torno mandrina cuerpos de válvula a 20.020 ± 0.025 mm (LEI = 19.995, LES = 20.045). El inserto se desgasta de manera constante, así que el diámetro crece unos 0.020 mm a lo largo de las 100 piezas entre cambios de inserto, y luego regresa. Se midió cada pieza durante ocho vidas de inserto: 800 diámetros. Un desgaste constante seguido de un reinicio da un histograma de cima plana, y la prueba de Anderson-Darling rechaza la distribución normal (A² = 4.61, p < 0.0001).

```chart
{"type": "histogram", "title": "Diámetro interior de 800 cuerpos de válvula", "values": [20.013, 20.002, 20.009, 20.007, 20.008, 20.008, 20.004, 20.009, 20.007, 20.018, 20.011, 20.009, 20.010, 20.009, 20.008, 20.010, 20.012, 20.011, 20.014, 20.011, 20.012, 20.016, 20.014, 20.011, 20.012, 20.014, 20.018, 20.013, 20.013, 20.016, 20.012, 20.014, 20.017, 20.016, 20.015, 20.017, 20.008, 20.018, 20.013, 20.012, 20.017, 20.018, 20.015, 20.014, 20.017, 20.017, 20.021, 20.019, 20.018, 20.021, 20.018, 20.016, 20.020, 20.020, 20.018, 20.017, 20.020, 20.013, 20.021, 20.021, 20.016, 20.020, 20.018, 20.023, 20.016, 20.019, 20.023, 20.024, 20.016, 20.021, 20.023, 20.021, 20.027, 20.020, 20.024, 20.021, 20.027, 20.024, 20.023, 20.020, 20.028, 20.026, 20.026, 20.028, 20.026, 20.024, 20.023, 20.024, 20.029, 20.022, 20.025, 20.026, 20.027, 20.028, 20.024, 20.023, 20.027, 20.031, 20.030, 20.029, 20.007, 20.009, 20.008, 20.011, 20.007, 20.009, 20.009, 20.011, 20.010, 20.016, 20.014, 20.014, 20.005, 20.010, 20.009, 20.012, 20.006, 20.014, 20.014, 20.009, 20.010, 20.010, 20.013, 20.014, 20.018, 20.013, 20.015, 20.014, 20.018, 20.016, 20.017, 20.012, 20.014, 20.013, 20.019, 20.017, 20.015, 20.014, 20.017, 20.014, 20.014, 20.017, 20.023, 20.016, 20.015, 20.014, 20.014, 20.019, 20.020, 20.018, 20.019, 20.019, 20.019, 20.015, 20.018, 20.019, 20.017, 20.018, 20.018, 20.019, 20.022, 20.019, 20.020, 20.023, 20.023, 20.025, 20.016, 20.024, 20.021, 20.022, 20.024, 20.025, 20.025, 20.023, 20.027, 20.022, 20.023, 20.026, 20.022, 20.029, 20.027, 20.030, 20.024, 20.024, 20.025, 20.027, 20.024, 20.027, 20.026, 20.030, 20.025, 20.029, 20.025, 20.024, 20.025, 20.024, 20.028, 20.030, 20.028, 20.030, 20.012, 20.009, 20.009, 20.008, 20.005, 20.011, 20.005, 20.011, 20.010, 20.013, 20.010, 20.008, 20.011, 20.009, 20.010, 20.011, 20.011, 20.011, 20.010, 20.011, 20.007, 20.012, 20.009, 20.015, 20.016, 20.008, 20.014, 20.013, 20.011, 20.015, 20.013, 20.010, 20.014, 20.014, 20.015, 20.012, 20.017, 20.017, 20.013, 20.014, 20.016, 20.015, 20.021, 20.017, 20.014, 20.015, 20.017, 20.023, 20.017, 20.018, 20.019, 20.018, 20.024, 20.017, 20.021, 20.020, 20.021, 20.017, 20.024, 20.020, 20.020, 20.018, 20.019, 20.022, 20.023, 20.023, 20.024, 20.023, 20.022, 20.024, 20.024, 20.022, 20.024, 20.026, 20.024, 20.022, 20.025, 20.028, 20.023, 20.024, 20.024, 20.027, 20.020, 20.026, 20.028, 20.023, 20.029, 20.027, 20.024, 20.026, 20.022, 20.025, 20.031, 20.025, 20.032, 20.027, 20.030, 20.028, 20.022, 20.027, 20.008, 20.005, 20.005, 20.010, 20.007, 20.005, 20.008, 20.012, 20.008, 20.012, 20.014, 20.010, 20.008, 20.007, 20.011, 20.013, 20.012, 20.013, 20.011, 20.013, 20.011, 20.011, 20.009, 20.009, 20.012, 20.010, 20.011, 20.015, 20.013, 20.021, 20.016, 20.013, 20.016, 20.016, 20.013, 20.018, 20.013, 20.008, 20.018, 20.014, 20.020, 20.015, 20.014, 20.021, 20.014, 20.018, 20.021, 20.018, 20.017, 20.018, 20.020, 20.016, 20.020, 20.020, 20.025, 20.018, 20.017, 20.021, 20.019, 20.021, 20.020, 20.023, 20.019, 20.020, 20.015, 20.019, 20.025, 20.020, 20.020, 20.019, 20.024, 20.023, 20.020, 20.024, 20.024, 20.025, 20.022, 20.028, 20.025, 20.024, 20.023, 20.024, 20.027, 20.024, 20.028, 20.027, 20.029, 20.028, 20.026, 20.021, 20.027, 20.028, 20.027, 20.028, 20.026, 20.026, 20.025, 20.031, 20.028, 20.027, 20.005, 20.008, 20.012, 20.010, 20.007, 20.013, 20.013, 20.012, 20.012, 20.013, 20.011, 20.012, 20.008, 20.014, 20.011, 20.016, 20.006, 20.013, 20.014, 20.011, 20.013, 20.014, 20.014, 20.011, 20.012, 20.016, 20.016, 20.014, 20.014, 20.014, 20.017, 20.012, 20.011, 20.015, 20.012, 20.014, 20.015, 20.017, 20.013, 20.018, 20.012, 20.018, 20.013, 20.013, 20.018, 20.016, 20.015, 20.016, 20.019, 20.018, 20.018, 20.021, 20.017, 20.018, 20.018, 20.022, 20.022, 20.023, 20.020, 20.020, 20.022, 20.019, 20.023, 20.023, 20.019, 20.021, 20.021, 20.026, 20.028, 20.022, 20.022, 20.017, 20.023, 20.023, 20.020, 20.025, 20.019, 20.023, 20.024, 20.021, 20.026, 20.027, 20.021, 20.021, 20.026, 20.025, 20.022, 20.025, 20.026, 20.026, 20.028, 20.027, 20.031, 20.030, 20.029, 20.030, 20.031, 20.029, 20.025, 20.030, 20.008, 20.012, 20.009, 20.010, 20.010, 20.013, 20.010, 20.009, 20.010, 20.009, 20.010, 20.010, 20.011, 20.015, 20.010, 20.011, 20.011, 20.013, 20.009, 20.010, 20.012, 20.014, 20.012, 20.011, 20.011, 20.014, 20.017, 20.014, 20.014, 20.015, 20.012, 20.013, 20.014, 20.015, 20.015, 20.012, 20.018, 20.020, 20.015, 20.017, 20.017, 20.018, 20.013, 20.021, 20.016, 20.020, 20.017, 20.017, 20.017, 20.020, 20.016, 20.017, 20.017, 20.014, 20.022, 20.021, 20.019, 20.022, 20.017, 20.020, 20.024, 20.023, 20.015, 20.012, 20.018, 20.024, 20.020, 20.021, 20.023, 20.020, 20.023, 20.024, 20.024, 20.024, 20.021, 20.024, 20.022, 20.027, 20.030, 20.022, 20.019, 20.023, 20.026, 20.027, 20.028, 20.023, 20.023, 20.029, 20.023, 20.029, 20.026, 20.028, 20.028, 20.029, 20.029, 20.025, 20.028, 20.028, 20.029, 20.031, 20.007, 20.006, 20.007, 20.008, 20.011, 20.007, 20.012, 20.010, 20.009, 20.006, 20.011, 20.012, 20.006, 20.014, 20.015, 20.012, 20.012, 20.017, 20.015, 20.010, 20.012, 20.012, 20.012, 20.007, 20.015, 20.011, 20.014, 20.013, 20.016, 20.013, 20.012, 20.016, 20.018, 20.014, 20.018, 20.016, 20.014, 20.019, 20.014, 20.018, 20.015, 20.017, 20.013, 20.015, 20.020, 20.018, 20.017, 20.016, 20.019, 20.014, 20.015, 20.018, 20.016, 20.017, 20.019, 20.019, 20.019, 20.024, 20.022, 20.023, 20.020, 20.019, 20.017, 20.020, 20.016, 20.020, 20.023, 20.026, 20.024, 20.020, 20.023, 20.020, 20.025, 20.022, 20.025, 20.030, 20.026, 20.029, 20.024, 20.023, 20.027, 20.029, 20.023, 20.025, 20.021, 20.025, 20.028, 20.025, 20.024, 20.022, 20.027, 20.028, 20.028, 20.027, 20.024, 20.032, 20.027, 20.027, 20.030, 20.023, 20.008, 20.008, 20.009, 20.012, 20.010, 20.004, 20.008, 20.010, 20.010, 20.007, 20.006, 20.012, 20.011, 20.011, 20.007, 20.015, 20.004, 20.011, 20.017, 20.011, 20.013, 20.009, 20.016, 20.009, 20.013, 20.013, 20.011, 20.016, 20.010, 20.012, 20.014, 20.013, 20.016, 20.017, 20.014, 20.014, 20.014, 20.015, 20.018, 20.015, 20.017, 20.016, 20.014, 20.019, 20.014, 20.017, 20.021, 20.015, 20.018, 20.014, 20.017, 20.015, 20.018, 20.017, 20.019, 20.023, 20.020, 20.021, 20.020, 20.019, 20.018, 20.016, 20.021, 20.025, 20.022, 20.020, 20.025, 20.020, 20.020, 20.019, 20.020, 20.022, 20.028, 20.022, 20.020, 20.022, 20.023, 20.019, 20.024, 20.026, 20.025, 20.026, 20.021, 20.021, 20.028, 20.028, 20.022, 20.026, 20.026, 20.027, 20.027, 20.025, 20.027, 20.027, 20.027, 20.023, 20.020, 20.026, 20.024, 20.029], "bins": 20, "lsl": 19.995, "usl": 20.045, "target": 20.02, "xLabel": "Diámetro (mm)"}
```

Los rangos de los tres percentiles son 801 × 0.00135 = 1.08, 801 × 0.5 = 400.5 y 801 × 0.99865 = 799.92. Los cinco valores más pequeños son 20.002, 20.004, 20.004, 20.004 y 20.005; los cinco más grandes son 20.031, 20.031, 20.031, 20.032 y 20.032. Así que:

- X₀.₀₀₁₃₅ = 20.002 + 0.08 × (20.004 − 20.002) = 20.0022
- X₀.₅ = 20.018 (los valores en los rangos 400 y 401 son ambos 20.018)
- X₀.₉₉₈₆₅ = 20.032

| Método | Pp | PPU | PPL | Ppk |
| --- | --- | --- | --- | --- |
| No paramétrico (percentiles) | 1.68 | 1.93 | 1.45 | 1.45 |
| Ajuste normal (x̄ = 20.0181, s = 0.00641) | 1.30 | 1.40 | 1.20 | 1.20 |

Ningún diámetro estuvo fuera de especificación, así que la fracción observada es 0, con una cota superior del 95% de 1 − 0.05^(1/800) = 0.0037 (3,700 PPM).

## Cómo interpretar los resultados

### En palabras sencillas

Ninguno de los 800 barrenos quedó fuera de especificación, y los extremos de los propios datos dan un índice de 1.45, mejor que el 1.20 que daría una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él): el patrón de desgaste no deja valores rezagados, así que las colas reales son cortas. El límite inferior es el que hay que vigilar, porque el barreno sale más chico justo después de cada cambio de inserto. El resultado depende de los uno o dos barrenos más chicos: si el más chico hubiera medido 20.000 mm en lugar de 20.002, el índice bajaría a 1.30.

### Los detalles

- **El ajuste normal subestima este proceso.** Una distribución de cima plana tiene colas cortas; la curva normal, ajustada con la misma media y desviación estándar, las tiene más largas. Predice unas 170 PPM fuera de especificación y un Ppk de 1.20, mientras que los percentiles de los propios datos dan un Ppk de 1.45.
- **El límite inferior es el que hay que vigilar.** PPL es el índice menor porque el diámetro queda más cerca del LEI justo después de cada cambio de inserto. Empezar cada inserto un poco más grande subiría PPL.
- **La respuesta depende de una o dos piezas.** X₀.₀₀₁₃₅ se interpola entre el valor más pequeño y el segundo más pequeño de 800. Si el diámetro más pequeño hubiera medido 20.000 en lugar de 20.002, PPL bajaría de 1.45 a 1.30. Reporta el resultado con esa precaución.
- **La cota observada es débil.** Incluso 800 piezas buenas solo muestran que la fracción fuera es menor que alrededor de 0.37%. Los índices por percentiles van más lejos, pero solo porque suponen que las siguientes 800 piezas serán como estas.

## Errores comunes

- **Usarlo con muestras pequeñas.** Con menos de 740 valores, los percentiles extremos quedan fuera de los datos, y cualquier número que se reporte es una extrapolación con alguna regla no declarada.
- **Usarlo en un proceso inestable.** Los percentiles describen los datos que tienes. Si el proceso cambia, no describen nada en particular. Revisa primero una [gráfica de control](learn:control-charts-explained).
- **Creer que es más exacto porque supone menos.** Tiene menos sesgo por un modelo equivocado, pero mucho más error aleatorio. Cuando una distribución ajusta bien, la estimación basada en el modelo suele ser más precisa.
- **Redondear mucho los datos.** Con pocos valores distintos, los percentiles extremos saltan en pasos del incremento de medición. Revísalo con la [revisión de resolución de datos](learn:chunky-data-check).

## Preguntas frecuentes

### ¿Cuántos valores necesito?

Al menos 740 para que los percentiles 0.135 y 99.865 caigan dentro de los datos con la regla (n + 1)p, y en la práctica 1,000 o más para una respuesta estable.

### ¿Por qué no solo contar las piezas fuera de especificación?

Cuéntalas también. Pero un proceso capaz produce tan pocos defectos que rara vez ves alguno, y cero de n solo acota la tasa de defectos en unos 3/n. Los índices por percentiles usan toda la distribución, no solo las fallas.

### ¿Se puede comparar un Ppk no paramétrico con un Ppk normal?

Con datos normales ambos coinciden, salvo por el ruido de muestreo. Con datos no normales miden la misma idea, la distancia de la mediana al límite comparada con la mitad de la dispersión del 99.73% de la producción, así que se pueden comparar, con la precaución de que el valor no paramétrico es menos preciso.

### ¿Qué debo probar antes de este método?

Busca una distribución o transformación que ajuste: lognormal, Weibull, gamma, [Box-Cox](learn:box-cox-transformation) o [Johnson](learn:johnson-transformation). Un modelo que ajusta bien da una respuesta más precisa con menos datos.
