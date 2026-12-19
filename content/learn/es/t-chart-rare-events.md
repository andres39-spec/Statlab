---
title: Gráfica T: tiempo entre eventos raros, no la T² de Hotelling
description: Cómo la gráfica T grafica el tiempo entre eventos raros con límites exponenciales y una línea central en la mediana, con un ejemplo de brocas de PCB.
slug: grafica-t-de-eventos-raros
category: control-charts
tools: stat.control-charts.rare-events.t
related: g-chart, c-chart, u-chart, t-squared-chart, special-cause-tests
updated: 2026-12-02
---

Una **gráfica T** vigila eventos raros graficando el tiempo que pasa entre un evento y el siguiente: horas entre paros de una máquina, días entre accidentes con días perdidos, horas entre alarmas de una línea. La "T" significa tiempo. No tiene relación con la [gráfica T² de Hotelling](learn:t-squared-chart), que vigila varias mediciones correlacionadas a la vez. Cada evento agrega un punto; los tiempos más cortos indican que los eventos llegan más seguido, y los más largos, que llegan menos.

## En palabras sencillas

Cuando los problemas son raros, como una falla de máquina cada pocas semanas, contarlos por día da una gráfica llena de ceros. Esta gráfica traza en cambio el tiempo entre un evento y el siguiente, con líneas que marcan qué tan corto o largo suele ser ese intervalo de forma ordinaria. Intervalos más cortos significan que los eventos llegan más seguido, más largos que llegan menos, como notar que la alarma de humo, que antes sonaba cada mes, ahora suena cada semana.

## Cuándo usarla

- Los eventos son raros, así que contarlos por día o por semana en una [gráfica C](learn:c-chart) o una [gráfica U](learn:u-chart) da casi puros ceros y un LCI de cero.
- Registras cuándo ocurre cada evento, así que el tiempo entre eventos se puede medir en una escala continua.
- La exposición es más o menos constante en el tiempo: la máquina trabaja igual, el área tiene una carga de trabajo parecida.

Si cuentas oportunidades entre eventos (procedimientos, unidades, lotes) en lugar de tiempo, usa la [gráfica G](learn:g-chart). Cuando los eventos son comunes, una gráfica C o U es más sencilla.

## Cómo funciona

Si los eventos ocurren al azar con una tasa constante, los tiempos entre ellos siguen una distribución exponencial. Estima su media θ con una base estable como el tiempo promedio entre eventos, t̄. La tasa es 1/θ.

La distribución exponencial es muy asimétrica, así que los límites son sus puntos de 0.135% y 99.865%, las mismas áreas de cola que los límites de 3 sigmas en una gráfica normal, y la línea central es su mediana:

```formula
θ̂ = t̄
LCS = −θ̂ · ln(0.00135) = 6.6077 θ̂
LC  = θ̂ · ln 2 = 0.6931 θ̂
LCI = −θ̂ · ln(0.99865) = 0.001351 θ̂
```

El LCI es diminuto: alrededor de una milésima del tiempo medio. Un intervalo corto rara vez lo cruza, así que un aumento de la tasa de eventos suele aparecer como una racha de tiempos cortos y no como un solo punto. Con la línea central en la mediana, cada punto tiene 50% de probabilidad de caer abajo, y la prueba 2 de las [pruebas de causas especiales](learn:special-cause-tests), 9 puntos seguidos del mismo lado, conserva su significado habitual. Alrededor de la media, cerca de 63% de los valores exponenciales caen abajo de la línea, así que las rachas abajo de la media son comunes por azar.

Usa las pruebas 1 y 2:

- Un punto abajo del LCI, o nueve seguidos abajo de la línea central: los eventos son más frecuentes.
- Un punto arriba del LCS, o nueve seguidos arriba de la línea central: los eventos son más raros, una señal de mejora.

Las demás pruebas suponen una distribución simétrica y no se usan.

Si los tiempos claramente no son exponenciales, por ejemplo cuando los eventos se agrupan después de un arranque, hay dos alternativas comunes: ajustar una distribución de Weibull y tomar sus puntos de 0.135% y 99.865%, o elevar cada tiempo a la potencia 1/3.6, que vuelve casi normales los datos exponenciales, y usar una [gráfica de individuos](learn:individuals-chart) con los valores transformados.

## Ejemplo

Un taller de tarjetas de circuito impreso perfora vías con brocas de carburo de 0.25 mm. Una broca rota echa a perder el panel que está en la máquina, así que el taller registra las horas de husillo entre roturas. Las 20 roturas del periodo base llegaron tras estos intervalos (horas):

| Roturas 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 37.1, 46.3, 22.0, 3.4, 37.2 | 71.4, 108.0, 52.8, 3.8, 11.9 | 56.6, 17.9, 47.9, 32.3, 100.8 | 4.1, 28.3, 87.3, 12.2, 63.7 |

- θ̂ = 845.0 / 20 = 42.25 horas, alrededor de 24 roturas por cada 1,000 horas de husillo.
- LCS = 6.6077 × 42.25 = 279.2 horas.
- LC = 0.6931 × 42.25 = 29.3 horas.
- LCI = 0.001351 × 42.25 = 0.06 horas, unos 3.4 minutos.

Después de la rotura 22, mantenimiento cambió la boquilla del husillo, que dejaba girar la broca descentrada. Los intervalos siguientes fueron de 214.4, 168.4 y 588.8 horas.

```chart
{"type": "control", "title": "Gráfica T de horas de husillo entre roturas de broca", "y": [37.1, 46.3, 22.0, 3.4, 37.2, 71.4, 108.0, 52.8, 3.8, 11.9, 56.6, 17.9, 47.9, 32.3, 100.8, 4.1, 28.3, 87.3, 12.2, 63.7, 38.8, 45.0, 214.4, 168.4, 588.8], "center": 29.3, "ucl": 279.2, "lcl": 0.06, "xLabel": "Rotura", "yLabel": "Horas desde la rotura anterior"}
```

La rotura 25 llegó 588.8 horas después de la anterior, arriba del LCS de 279.2 horas: la prueba 1 señala una mejora. El taller no tuvo que esperar esa rotura para saberlo: en cuanto el intervalo abierto pasó de 279.2 horas sin rotura, el intervalo ya estaba más allá del límite. Los tres intervalos desde el cambio de boquilla promedian 323.9 horas, contra 42.25 antes. El equipo agregó la revisión de la boquilla al mantenimiento semanal y planeó recalcular los límites cuando se acumularan suficientes roturas nuevas.

## Cómo interpretar los resultados

### En palabras sencillas

Antes de la reparación, una broca se rompía cada 42 horas de operación más o menos. Después de cambiar la boquilla del husillo, los intervalos crecieron a 214, 168 y luego 589 horas, arriba de la línea superior de 279 horas: un intervalo así de largo rara vez saldría por pura suerte, así que lo más probable es que la reparación ayudó. El taller no tuvo que esperar esa rotura: en cuanto el tiempo desde la última pasó de 279 horas, la señal ya estaba ahí. En esta gráfica los intervalos cortos son malas noticias y los largos buenas. Haz que la revisión de la boquilla sea parte del mantenimiento rutinario, y calcula líneas nuevas cuando se junten suficientes roturas en las nuevas condiciones.

### Los detalles

- **Los puntos bajos significan más eventos.** En una gráfica T, los tiempos cortos son malas noticias y los largos son buenas noticias, al revés que en una gráfica C.
- **Vigila el intervalo abierto.** El tiempo desde el último evento sigue creciendo hasta el siguiente; si pasa el LCS, ya tienes una señal de mejora.
- **Una racha abajo de la línea central** es la señal habitual de deterioro, porque el LCI está muy cerca de cero.
- **Recalcula después de un cambio confirmado**, usando solo los datos del periodo nuevo.

## Errores comunes

- **Confundirla con la gráfica T².** La [gráfica T²](learn:t-squared-chart) es para mediciones correlacionadas; la gráfica T es para tiempos entre eventos.
- **Usar la media como línea central.** La mayoría de los valores exponenciales cae abajo de la media, así que las rachas abajo de ella no significan nada.
- **Medir tiempo de calendario cuando la exposición varía.** Si la máquina se queda parada los fines de semana, cuenta horas de operación, no horas transcurridas, o los tiempos mezclan la exposición con el desempeño.
- **Ignorar los agrupamientos.** Si los eventos tienden a llegar en ráfagas, el modelo exponencial está mal y la gráfica da señales falsas. Revisa el ajuste, o usa el enfoque de Weibull o de datos transformados.

## Preguntas frecuentes

### ¿Qué significa la T de la gráfica T?

Tiempo: la gráfica muestra el tiempo entre eventos. No tiene nada que ver con la T² de Hotelling, que es un estadístico multivariado.

### ¿La gráfica T es lo mismo que la gráfica G?

Son parientes cercanas. La [gráfica G](learn:g-chart) cuenta oportunidades discretas entre eventos y usa la distribución geométrica; la gráfica T mide tiempo continuo y usa la distribución exponencial. Elige según lo que puedas registrar.

### ¿Cómo convierto la gráfica en una tasa de eventos?

La tasa es 1/θ̂. En el ejemplo, 1/42.25 horas es 0.0237 roturas por hora, o unas 24 por cada 1,000 horas de husillo.

### ¿Por qué no usar simplemente una gráfica C de roturas por semana?

Cuando la mayoría de las semanas tiene varios eventos, una gráfica C funciona. Cuando los eventos llegan uno cada varias semanas, muestra casi puros ceros y no puede señalar un aumento hasta que pasan muchas semanas. La gráfica T agrega un punto en cada evento, así que reacciona en cuanto cambian los tiempos.
