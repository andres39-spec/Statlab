---
title: Capacidad de proceso: qué es y cómo se calcula, con ejemplo
description: Qué significa la capacidad de proceso, qué condiciones necesita, cómo se calculan Cp, Cpk, Pp, Ppk y las PPM esperadas, y cómo leerlos, con un ejemplo de flechas.
slug: capacidad-de-proceso
category: capability
tools:
related: cp-cpk-pp-ppk, sigma-level-ppm-dpmo, capability-analysis-normal, capability-summary, what-is-spc, normality-test
updated: 2026-12-02
---

**La capacidad de proceso mide qué tan bien cabe la dispersión natural de un proceso estable dentro de sus límites de especificación.** Compara la voz del proceso (su media y su desviación estándar) con la voz del cliente (la tolerancia). El resultado se expresa con índices como Cp y Cpk, donde más alto es mejor y 1.33 es un mínimo común, y como el número esperado de partes por millón fuera de especificación. La capacidad solo tiene sentido en un proceso estable, medido con un buen instrumento y descrito con la distribución correcta.

## En palabras sencillas

Todo proceso se dispersa un poco: no hay dos flechas que salgan exactamente del mismo tamaño. La pregunta aquí es si esa dispersión natural cabe dentro de los límites que permite el cliente, como un auto que tiene que pasar por la puerta de un garaje. Un auto angosto cabe con facilidad si va por el centro, pero hasta un auto angosto raspa el marco si se carga hacia un lado. Los índices de este artículo son calificaciones de ese ajuste, y las partes por millón fuera de los límites dicen lo mismo en conteos simples. Solo significan algo para un proceso estable, bien medido.

## Voz del proceso, voz del cliente

Una especificación dice cómo debe ser el producto: un diámetro de 12.00 ± 0.05 mm, un peso de llenado de al menos 495 g. Un proceso, dejado a sí mismo, produce una dispersión de valores alrededor de su media. Con datos más o menos normales, casi toda esa dispersión (99.73%) cae a tres desviaciones estándar de cada lado de la media, un ancho de 6σ que a menudo se llama la **tolerancia natural** del proceso.

La capacidad hace dos preguntas:

1. **¿La dispersión del proceso es lo bastante estrecha** para la tolerancia? Compara 6σ con el ancho de la tolerancia.
2. **¿El proceso está lo bastante centrado** para que la dispersión se quede dentro de ambos límites? Compara la distancia de la media al límite más cercano con 3σ.

## Antes de calcular nada

Los índices de capacidad son fáciles de calcular y fáciles de usar mal. Revisa primero tres cosas.

- **El proceso es estable.** Una [gráfica de control](learn:control-charts-explained) no debe mostrar causas especiales. Un proceso inestable no tiene una sola media ni una sola desviación estándar que reportar: el Cpk de hoy no dice nada del de mañana.
- **El sistema de medición es adecuado.** La variación del instrumento se suma a la dispersión observada y baja todos los índices. Haz primero un [análisis del sistema de medición](learn:measurement-system-analysis-explained).
- **La distribución es conocida.** Los índices estándar y las estimaciones de PPM suponen datos normales. Revísalo con una [prueba de normalidad](learn:normality-test) o una [gráfica de probabilidad](learn:probability-plot), y usa un [análisis de capacidad no normal](learn:capability-analysis-nonnormal) cuando los datos estén sesgados.

También necesitas suficientes datos: al menos 25 subgrupos o unos 100 valores individuales es una meta común. Con 30 valores el resultado es una primera mirada útil, pero el índice es incierto, como muestra el ejemplo.

## Los índices de capacidad

Cada índice existe en dos versiones, según la desviación estándar que use:

- **σ dentro (de corto plazo)**: de la variación dentro de los subgrupos (la desviación estándar combinada) o entre valores consecutivos (MR̄ / 1.128 para datos individuales). Refleja lo que el proceso puede hacer cuando nada cambia. Índices: **Cp** y **Cpk**.
- **σ global (de largo plazo)**: la desviación estándar muestral de todos los datos. Incluye cualquier deriva entre subgrupos. Índices: **Pp** y **Ppk**.

```formula
Cp  = (LSE − LIE) / (6 σ_dentro)
Cpk = mín( (LSE − x̄) / (3 σ_dentro), (x̄ − LIE) / (3 σ_dentro) )
Pp  = (LSE − LIE) / (6 σ_global)
Ppk = mín( (LSE − x̄) / (3 σ_global), (x̄ − LIE) / (3 σ_global) )
```

LSE y LIE son los límites de especificación superior e inferior. Cp y Pp ignoran dónde está la media; solo comparan anchos. Cpk y Ppk usan la distancia al límite más cercano, así que bajan cuando el proceso está descentrado. Con un solo límite (una resistencia mínima, una impureza máxima), solo existe el índice unilateral de ese límite: CPL o CPU, PPL o PPU. Las diferencias entre los cuatro índices se tratan a detalle en [Cp, Cpk, Pp y Ppk](learn:cp-cpk-pp-ppk).

Las **PPM esperadas** (partes por millón) son el área de la distribución ajustada más allá de cada límite de especificación, por un millón. Traducen los índices a un número de piezas malas, que a menudo es más fácil de discutir.

Pruébalo: mueve la media y la dispersión del proceso contra la misma especificación, y observa cómo cambian Cp, Cpk y los defectos esperados.

```demo
{"type": "capability", "title": "Diámetro de la flecha contra su especificación", "lsl": 24.95, "usl": 25.05, "mean": 25.02, "sigma": 0.0125, "unit": "mm", "xLabel": "Diámetro (mm)"}
```

## Ejemplo: flechas torneadas

Un torno CNC produce flechas con una especificación de diámetro de 12.00 ± 0.05 mm (LIE 11.95 mm, LSE 12.05 mm). Una [gráfica I-MR](learn:i-mr-chart) de las últimas 30 flechas, una medida cada 20 minutos, muestra un proceso estable. Los valores en mm:

| Flechas | | | | | |
| --- | --- | --- | --- | --- | --- |
| 12.026 | 12.009 | 11.999 | 12.023 | 12.026 | 12.021 |
| 11.984 | 11.997 | 12.022 | 12.033 | 11.997 | 12.027 |
| 12.028 | 12.015 | 11.999 | 12.007 | 12.011 | 12.023 |
| 12.026 | 12.003 | 12.014 | 12.015 | 12.013 | 12.026 |
| 12.012 | 12.014 | 11.997 | 12.017 | 12.004 | 12.038 |

```chart
{"type": "histogram", "title": "Histograma del diámetro de flechas con límites de especificación", "values": [12.026, 12.009, 11.999, 12.023, 12.026, 12.021, 11.984, 11.997, 12.022, 12.033, 11.997, 12.027, 12.028, 12.015, 11.999, 12.007, 12.011, 12.023, 12.026, 12.003, 12.014, 12.015, 12.013, 12.026, 12.012, 12.014, 11.997, 12.017, 12.004, 12.038], "lsl": 11.95, "usl": 12.05, "target": 12.0, "xLabel": "Diámetro (mm)"}
```

Los estadísticos resumen:

- Media: x̄ = **12.0142 mm**, 0.014 mm arriba del nominal.
- σ dentro: los 29 rangos móviles promedian 0.01441 mm, así que σ_dentro = 0.01441 / 1.128 = **0.01278 mm**.
- σ global: la desviación estándar muestral es **0.01272 mm**.

Los índices:

```formula
Cp  = 0.10 / (6 × 0.01278) = 1.30
Cpk = (12.05 − 12.0142) / (3 × 0.01278) = 0.93
Pp  = 0.10 / (6 × 0.01272) = 1.31
Ppk = (12.05 − 12.0142) / (3 × 0.01272) = 0.94
```

La fracción esperada fuera de especificación, con la distribución normal y la σ global, es de unas **2,435 PPM** (0.24%), casi todas arriba del límite superior. El lado inferior aporta menos de 1 PPM.

## Cómo interpretar los resultados

### En palabras sencillas

La dispersión de las flechas por sí sola cabría en la tolerancia con algo de holgura, pero el proceso corre 0.014 mm arriba del objetivo, así que su orilla superior cruza el límite superior: se esperan unas 2,435 flechas por millón demasiado grandes, y casi ninguna demasiado chica. El arreglo es barato: mueve el ajuste de la herramienta para que el promedio quede en 12.000 mm, y el conteo esperado baja a unas 84 por millón, sin máquina nueva. Las calificaciones de corto y de largo plazo coinciden, así que el proceso es estable. Treinta flechas dejan mucha incertidumbre en estas calificaciones, así que mide más antes de una decisión cercana a la meta de un cliente.

### Los detalles

**Cp contra Cpk: el centrado.** Un Cp de 1.30 dice que la dispersión cabría en la tolerancia con algo de holgura. Un Cpk de 0.93 dice que no cabe, porque la media está 0.014 mm arriba del nominal y la cola superior cruza el LSE. La diferencia entre ambos se debe por completo al centrado.

Eso apunta a una corrección barata. Si se ajustara el offset para llevar la media a 12.000 mm, el Cpk subiría hasta igualar al Cp, 1.30, y las PPM esperadas bajarían de unas 2,435 a unas 84, repartidas entre los dos lados. Sin máquina nueva ni herramental nuevo, solo un ajuste. Muchos problemas de capacidad son así.

**Cpk contra Ppk: la estabilidad.** Aquí son casi iguales (0.93 y 0.94), porque las desviaciones estándar dentro y global son casi iguales. Así se ve un proceso estable. Cuando el Ppk es mucho menor que el Cpk, el proceso se desplaza entre subgrupos y el desempeño global es peor que el potencial de corto plazo; el artículo [Cp, Cpk, Pp y Ppk](learn:cp-cpk-pp-ppk) resuelve un caso así.

**Contra referencias.** Un Cpk de 1.00 deja el límite más cercano a tres desviaciones estándar de la media, alrededor de 1,350 PPM más allá de él con datos normales. Un Cpk de 1.33 (cuatro desviaciones estándar) da unas 32 PPM, 1.67 (cinco) unas 0.3 PPM y 2.00 (seis) unas 0.001 PPM. Muchos clientes automotrices piden al menos 1.67 para un proceso nuevo y 1.33 para la producción continua; revisa los requisitos de tu cliente. El artículo de [nivel sigma y PPM](learn:sigma-level-ppm-dpmo) muestra cómo se relacionan estos números con los niveles sigma.

**¿Qué tan seguro estás?** Un índice con 30 valores es una estimación. Un intervalo de confianza aproximado del 95% para el Ppk aquí va de 0.67 a 1.21. Con 125 valores y el mismo resultado, se estrecharía a alrededor de 0.81 a 1.07. Reporta el tamaño de muestra con cada índice y ten cuidado con las decisiones cerca de un umbral.

## Cuando los datos no son normales

Muchas características son sesgadas por naturaleza: planitud, cabeceo, rugosidad, niveles de impurezas, todo lo que tiene un límite físico en cero. Una estimación de PPM basada en la normal puede equivocarse entonces por un factor de diez o más en la cola. Las opciones:

- Encontrar una distribución que ajuste, con la [identificación de distribución individual](learn:individual-distribution-identification), y hacer un [análisis de capacidad no normal](learn:capability-analysis-nonnormal).
- Transformar los datos a la normalidad con una [transformación de Box-Cox](learn:box-cox-transformation) o una [de Johnson](learn:johnson-transformation), transformando también los límites de especificación.
- Usar la [capacidad no paramétrica](learn:capability-analysis-nonparametric), basada en percentiles, cuando tienes muchos datos.

## Capacidad con datos pasa/no pasa y conteos

Cuando los datos son conteos y no mediciones, la capacidad se expresa como la propia tasa de defectos: la proporción defectuosa con su intervalo de confianza en un [análisis de capacidad binomial](learn:capability-binomial), o los defectos por unidad en un [análisis de capacidad de Poisson](learn:capability-poisson). Se pueden convertir a un Z o un nivel sigma equivalente para comparar.

## Errores comunes

- **Calcular la capacidad de un proceso inestable.** Los números describen un momento, no el proceso. Consigue primero la estabilidad.
- **Reportar el Cpk sin los datos detrás.** Da siempre el tamaño de muestra, el periodo y qué desviación estándar se usó.
- **Ignorar la forma de la distribución.** Un Cpk que se ve bien con datos sesgados puede esconder una cola larga más allá del límite.
- **Usar muy pocos datos.** Con 20 o 30 valores, el intervalo de confianza del Cpk es amplio, como muestra el ejemplo.
- **Perseguir un Cpk más alto con una medición más estrecha.** Si el instrumento aporta una parte grande de la variación observada, corrige el instrumento antes que el proceso.

## Preguntas frecuentes

### ¿Cuál es un buen valor de Cpk?

1.33 es el mínimo más común, lo que significa que el límite de especificación más cercano está a cuatro desviaciones estándar de la media. Algunas industrias y clientes piden 1.67 o 2.00 para características críticas. Abajo de 1.00, una fracción apreciable de la producción cae fuera de especificación.

### ¿El Cpk puede ser mayor que el Cp?

No. El Cpk es igual al Cp cuando la media está exactamente a la mitad de la tolerancia, y es menor en cualquier otro caso. Si la media está fuera de la especificación, el Cpk es negativo.

### ¿Cuál es la diferencia entre capacidad y desempeño?

La capacidad (Cp, Cpk) usa la desviación estándar dentro de los subgrupos y describe lo que el proceso puede hacer a corto plazo. El desempeño (Pp, Ppk) usa la desviación estándar global y describe lo que realmente entregó en el periodo estudiado.

### ¿Cuántos datos necesito para un estudio de capacidad?

Al menos 25 subgrupos o unos 100 valores individuales es una meta común, tomados en un tiempo suficiente para incluir las fuentes normales de variación. Con menos puntos obtienes una estimación aproximada con un intervalo de confianza amplio.

### ¿Por qué mi capacidad es mala si ninguna pieza está fuera de especificación?

Porque la capacidad estima la fracción de largo plazo con la distribución ajustada, no con las piezas que te tocó medir. Con 30 piezas y 2,435 PPM esperadas, la probabilidad de ver aunque sea una pieza mala en la muestra es pequeña, pero en una corrida de 100,000 flechas unas 240 quedarían fuera.
