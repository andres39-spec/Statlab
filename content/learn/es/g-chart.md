---
title: Gráfica G: gráfica de control para eventos raros entre conteos
description: Cómo la gráfica G grafica el número de oportunidades entre eventos raros, sus límites geométricos y su línea central en la mediana, con infecciones quirúrgicas.
slug: grafica-g
category: control-charts
tools: stat.control-charts.rare-events.g
related: t-chart-rare-events, p-chart, c-chart, special-cause-tests, control-charts-explained
updated: 2026-12-02
---

Una **gráfica G** vigila eventos raros graficando cuántas oportunidades pasan entre un evento y el siguiente: el número de cirugías entre dos infecciones del sitio quirúrgico, de soldaduras entre fugas, de envíos entre reclamaciones por daño. Cada evento agrega un punto. Cuando los eventos se vuelven más frecuentes, los conteos bajan; cuando se vuelven más raros, los conteos suben. Los conteos siguen una distribución geométrica, así que los límites y la línea central salen de esa distribución y no de una normal.

## En palabras sencillas

Cuando un evento malo es raro, como una infección después de una cirugía o una fuga en una soldadura, contar eventos por semana da casi puros ceros. Una gráfica G cuenta en cambio cuántos procedimientos, soldaduras o envíos pasaron entre un evento y el siguiente, un punto por evento. Los huecos largos son buenas noticias y los cortos son malas noticias. La gráfica muestra cuándo los huecos se han vuelto más cortos de lo que la tasa anterior daría de ordinario, lo que significa que los eventos se han vuelto más frecuentes.

## Cuándo usarla

- El evento es raro, así que una [gráfica P](learn:p-chart) o una [gráfica C](learn:c-chart) por semana o por mes mostraría casi puros ceros y tendría un LCI de cero.
- Puedes contar las oportunidades entre eventos: procedimientos, unidades, lotes, o días si cada día tiene el mismo riesgo.
- Cada oportunidad tiene más o menos la misma probabilidad pequeña de un evento, independiente de las demás.

Si registras el tiempo exacto entre eventos en lugar de un conteo de oportunidades, usa la [gráfica T de tiempo entre eventos raros](learn:t-chart-rare-events). Si los eventos son lo bastante comunes como para que la mayoría de los periodos tenga varios, una [gráfica P](learn:p-chart) o una [gráfica U](learn:u-chart) es más sencilla.

## Cómo funciona

Sea g el número de oportunidades entre eventos consecutivos, sin contar el evento mismo, y ḡ el promedio de una base estable. Si cada oportunidad tiene probabilidad p de un evento, g sigue una distribución geométrica con media (1 − p)/p, así que

```formula
p̂ = 1 / (ḡ + 1)
```

La distribución es muy asimétrica: muchos intervalos cortos y unos pocos muy largos. Los límites son sus puntos de 0.135% y 99.865%, las mismas áreas de cola que los límites de 3 sigmas en una gráfica normal, y la línea central es su mediana:

```formula
LCS = ln(0.00135) / ln(1 − p̂) − 1
LC  = ln(0.5) / ln(1 − p̂) − 1
LCI = máx(0, ln(0.99865) / ln(1 − p̂) − 1)
```

El LCI vale cero a menos que ḡ supere unas 740, e incluso entonces es pequeño. Esto tiene una consecuencia práctica: un solo intervalo muy corto no puede mostrar que la tasa de eventos subió. El deterioro aparece en cambio como una racha de intervalos cortos.

Por eso la línea central es la mediana y no la media. Con la línea central en la mediana, cada punto tiene alrededor de 50% de probabilidad de caer abajo, así que la prueba 2 de las [pruebas de causas especiales](learn:special-cause-tests), 9 puntos seguidos del mismo lado de la línea central, conserva su tasa habitual de falsas alarmas. Alrededor de la media de esta distribución asimétrica, más de la mitad de los puntos caen abajo de la línea y aparecerían rachas debajo por azar.

Usa las pruebas 1 y 2:

- Un punto arriba del LCS es un intervalo mucho más largo de lo que el proceso suele dar: una señal de mejora.
- Nueve puntos seguidos abajo de la línea central indican que los eventos se volvieron más frecuentes; nueve arriba indican que se volvieron más raros.

Las pruebas de zonas (5 y 6) y las pruebas 3, 4, 7 y 8 suponen una distribución simétrica y no se usan.

## Ejemplo

Un departamento de cirugía da seguimiento a las infecciones del sitio quirúrgico después de procedimientos programados. Por cada infección, la enfermera de control de infecciones registra el número de procedimientos realizados desde la infección anterior. Los 20 intervalos de los últimos dos años forman la base:

| Infecciones 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 286, 86, 144, 128, 78 | 8, 74, 82, 35, 28 | 118, 21, 191, 208, 42 | 10, 324, 12, 14, 123 |

- ḡ = 2012 / 20 = 100.6 procedimientos, así que p̂ = 1/101.6 = 0.00984, alrededor de 9.8 infecciones por cada 1,000 procedimientos.
- LC = ln(0.5) / ln(1 − 0.00984) − 1 = 69.1 procedimientos.
- LCS = ln(0.00135) / ln(1 − 0.00984) − 1 = 667.0 procedimientos.
- LCI = 0.

Las nueve infecciones siguientes llegaron tras intervalos de 25, 43, 38, 33, 11, 21, 51, 4 y 30 procedimientos.

```chart
{"type": "control", "title": "Gráfica G de procedimientos entre infecciones del sitio quirúrgico", "y": [286, 86, 144, 128, 78, 8, 74, 82, 35, 28, 118, 21, 191, 208, 42, 10, 324, 12, 14, 123, 25, 43, 38, 33, 11, 21, 51, 4, 30], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2"], "center": 69.1, "ucl": 667.0, "lcl": 0, "xLabel": "Infección", "yLabel": "Procedimientos desde la infección anterior"}
```

Ningún punto queda fuera de los límites, pero las infecciones 21 a 29 son nueve seguidas abajo de la línea central, lo que activa la prueba 2 en la infección 29. Con la tasa de la base, nueve intervalos seguidos abajo de la mediana ocurrirían por azar con una probabilidad de alrededor de 0.002. Los nueve intervalos recientes promedian 28.4 procedimientos, unas 34 infecciones por cada 1,000 procedimientos. Una auditoría encontró que, después de un cambio en el flujo preoperatorio, el antibiótico profiláctico se aplicaba a menudo más de una hora antes de la incisión. El paso se regresó a la lista de verificación del quirófano.

## Cómo interpretar los resultados

### En palabras sencillas

En los dos años de referencia pasaron unos 100 procedimientos entre infecciones, cerca de 10 infecciones por cada 1,000 procedimientos. Las nueve infecciones más recientes llegaron cada una tras un hueco más corto que el típico, nueve seguidas, algo que la tasa anterior daría solo unas 2 veces de cada 1,000. Esos huecos promedian 28 procedimientos, unas 34 infecciones por cada 1,000, más del triple de la tasa anterior. La auditoría lo rastreó a un cambio en el flujo de trabajo que daba el antibiótico preventivo demasiado pronto. Recuerda que en esta gráfica los puntos bajos son la alarma, al revés de casi todas las gráficas.

### Los detalles

- **Los intervalos cortos significan más eventos.** Los puntos bajos en una gráfica G son malas noticias; los altos son buenas noticias. Es lo contrario de una gráfica P o C.
- **Una racha abajo de la línea central** es la señal principal de deterioro. Cuenta desde el primer intervalo corto para estimar cuándo empezó el cambio.
- **Un punto arriba del LCS** sugiere una mejora real. Confírmala con los siguientes intervalos antes de recalcular los límites.
- **La tasa detrás de la gráfica** es más fácil de comunicar que el intervalo: p̂ = 1/(ḡ + 1), o alrededor de 1,000/(ḡ + 1) eventos por cada 1,000 oportunidades.

## Errores comunes

- **Usar la media como línea central.** En una distribución asimétrica, la mayoría de los puntos cae abajo de la media, así que las rachas abajo de ella no son evidencia de nada.
- **Esperar un punto abajo del LCI.** El LCI suele ser cero, así que el deterioro solo aparece como una racha de intervalos cortos.
- **Mezclar tipos de oportunidad.** Si se cuentan juntos procedimientos de alto y bajo riesgo y la mezcla cambia, los intervalos cambian aunque la atención no haya cambiado. Grafícalos por separado o ajusta por riesgo.
- **Contar el evento como oportunidad sin un criterio fijo.** Decide si g incluye el procedimiento con el evento y mantén esa regla; las fórmulas de arriba usan el conteo de procedimientos sin evento.

## Preguntas frecuentes

### ¿Qué significa la G?

Se refiere a la distribución geométrica, que describe el número de ensayos antes del primer evento cuando cada ensayo tiene la misma probabilidad pequeña de un evento.

### ¿Uso límites de probabilidad o límites de 3 sigmas?

Algunos usan ḡ + 3√(ḡ(ḡ + 1)) como LCS. Como la distribución geométrica es asimétrica, ese límite queda muy por debajo del punto de 99.865%; con ḡ = 100.6 es 403.9 en lugar de 667.0, y alrededor de 1.8% de los intervalos en control lo superan. Los límites de probabilidad mantienen raras las falsas señales de mejora.

### ¿Cuántos eventos necesito para la base?

Cada punto es un evento, así que la base crece despacio. Veinte intervalos o más dan una estimación útil de ḡ; con menos, toma los límites como provisionales y actualízalos conforme se acumulen eventos.

### ¿Puedo usar días en lugar de procedimientos?

Sí, si cada día tiene más o menos el mismo riesgo. Si la carga de trabajo cambia de un día a otro, es mejor contar oportunidades, o usar la [gráfica T](learn:t-chart-rare-events) con tiempo continuo.
