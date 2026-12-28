---
title: Gráficas de control: qué son, tipos y cómo interpretarlas
description: Qué es una gráfica de control, cómo se calculan sus límites, los tipos principales para mediciones y conteos y cómo leerla, con un ejemplo de gráfica Xbarra-R.
slug: graficas-de-control
category: spc
tools:
related: choosing-a-control-chart, special-cause-tests, xbar-r-chart, i-mr-chart, p-chart, what-is-spc
updated: 2026-12-02
---

Una **gráfica de control** es una gráfica de datos del proceso en orden de tiempo con una línea central y dos límites de control calculados a partir del propio proceso. Mientras los puntos se queden entre los límites sin patrones inusuales, el proceso es estable y su variación viene de causas comunes. Un punto fuera de un límite, o un patrón como una corrida larga de un lado de la línea central, señala una causa especial que vale la pena investigar. Hay gráficas para mediciones, para conteos de defectos y de defectuosos, para desplazamientos pequeños y para varias características a la vez, pero todas funcionan de la misma manera.

## En palabras sencillas

Una gráfica de control muestra las mediciones en el orden en que se hicieron, con una línea central en el promedio y dos líneas arriba y abajo que marcan hasta dónde llega la variación ordinaria de todos los días. Esas líneas salen de los datos del propio proceso, no de la especificación. Mientras los puntos se quedan entre las líneas sin patrones raros, el proceso es estable y predecible. Un punto fuera de las líneas, o un patrón extraño como una racha larga de un lado, quiere decir que algo específico cambió y vale la pena encontrarlo.

## Lo que tiene toda gráfica de control

- **El estadístico graficado**: una medición individual, el promedio de un subgrupo, el rango de un subgrupo, una proporción de defectuosos, un conteo de defectos o un promedio ponderado de los valores recientes.
- **Una línea central**: el promedio de ese estadístico, ya sea de los datos o de un estándar conocido.
- **Un límite de control superior y uno inferior (LCS y LCI)**: por lo general, a tres errores estándar del estadístico graficado arriba y abajo de la línea central.

Las gráficas para mediciones suelen ir en pares: una sigue la **ubicación** (los promedios o los valores individuales) y la otra sigue la **dispersión** (rangos, desviaciones estándar o rangos móviles). Ambas deben ser estables para poder decir que el proceso es estable.

Las gráficas de control se usan en dos fases. En la **fase I** reúnes datos históricos, calculas límites de prueba, buscas causas especiales y eliminas los puntos que ellas explican. En la **fase II** congelas esos límites y graficas los datos nuevos contra ellos conforme sigue la producción. La [guía de implementación](learn:spc-implementation-guide) cubre ambas.

## Cómo se calculan los límites

Todas las gráficas de Shewhart siguen un mismo patrón:

```formula
límites = línea central ± 3 × (error estándar del estadístico graficado)
```

El error estándar se estima con la variación de **corto plazo**: los rangos o las desviaciones estándar dentro de los subgrupos, o los rangos móviles entre valores individuales consecutivos. Es a propósito. La variación dentro de un subgrupo refleja solo las causas comunes que actúan en un lapso corto; si usaras la desviación estándar de todos los datos, cualquier desplazamiento durante la toma de datos ensancharía los límites y se escondería a sí mismo.

En las gráficas de conteos, el error estándar sale de un modelo de probabilidad: la distribución binomial para los defectuosos (gráficas P y NP) y la de Poisson para los defectos (gráficas C y U).

El artículo de cada gráfica da sus fórmulas y constantes exactas. Las constantes (A₂, D₃, D₄, d₂ y otras) dependen solo del tamaño de subgrupo y convierten un rango o una desviación estándar promedio en límites a tres sigma.

## Ejemplo: gráfica Xbarra-R del espesor de pared

Una celda de moldeo produce carcasas con un espesor de pared nominal de 2.50 mm. Cada hora, un técnico mide 5 carcasas consecutivas. Después de 20 horas hay 20 subgrupos de 5. El primer subgrupo fue 2.499, 2.475, 2.551, 2.510 y 2.513 mm, con una media de 2.5096 mm y un rango de 2.551 − 2.475 = 0.076 mm. Lo mismo se hace con cada hora.

Para los 20 subgrupos, el gran promedio de las medias es x̄̄ = **2.5000 mm** y el rango promedio es R̄ = **0.04315 mm**. Con subgrupos de 5, las constantes son A₂ = 0.577, D₃ = 0 y D₄ = 2.114.

```formula
Gráfica Xbarra:  LCS = x̄̄ + A₂R̄ = 2.5000 + 0.577 × 0.04315 = 2.5249
                 LCI = x̄̄ − A₂R̄ = 2.5000 − 0.577 × 0.04315 = 2.4751
Gráfica R:       LCS = D₄R̄ = 2.114 × 0.04315 = 0.0912
                 LCI = D₃R̄ = 0
```

```chart
{"type": "control", "title": "Gráfica R del espesor de pared (subgrupos de 5)", "y": [0.076, 0.019, 0.03, 0.037, 0.032, 0.032, 0.032, 0.048, 0.031, 0.05, 0.03, 0.063, 0.05, 0.076, 0.045, 0.041, 0.039, 0.051, 0.056, 0.025], "center": 0.04315, "ucl": 0.0912, "lcl": 0, "xLabel": "Subgrupo (hora)", "yLabel": "Rango (mm)"}
```

```chart
{"type": "control", "title": "Gráfica Xbarra del espesor de pared (subgrupos de 5)", "y": [2.5096, 2.4992, 2.4976, 2.4956, 2.5058, 2.5084, 2.501, 2.486, 2.4974, 2.5114, 2.4956, 2.4958, 2.4986, 2.528, 2.4926, 2.4906, 2.496, 2.5088, 2.495, 2.487], "center": 2.5, "ucl": 2.5249, "lcl": 2.4751, "xLabel": "Subgrupo (hora)", "yLabel": "Espesor medio (mm)"}
```

Lee primero la gráfica R. Los 20 rangos están abajo de 0.0912 mm, así que la dispersión dentro de cada hora es estable y R̄ es una base sólida para los límites de la Xbarra. La desviación estándar de corto plazo que implica es σ̂ = R̄ / d₂ = 0.04315 / 2.326 = 0.0186 mm.

Después lee la gráfica Xbarra. El subgrupo 14 tiene una media de 2.5280 mm, arriba del límite superior de 2.5249 mm. Las carcasas de esa hora salieron más gruesas de lo que el proceso produce normalmente. El equipo lo rastreó hasta un problema de secado de la resina en esa hora, corrigió la alarma del secador y quitó el subgrupo 14 antes de congelar los límites para el uso diario. Los otros 19 puntos no muestran ningún patrón; las [pruebas de causas especiales](learn:special-cause-tests) no encuentran nada más.

El método paso a paso, con todas las constantes, está en el artículo de la [gráfica Xbarra-R](learn:xbar-r-chart).

## Los tipos de gráficas de control

Las gráficas se agrupan según el tipo de datos que grafican. La tabla incluye todos los tipos que cubren estos artículos.

| Familia | Gráfica | Grafica | Úsala cuando |
| --- | --- | --- | --- |
| Mediciones en subgrupos | [Xbarra-R](learn:xbar-r-chart) | Medias y rangos de subgrupo | Subgrupos de unas 2 a 9 piezas |
| | [Xbarra-S](learn:xbar-s-chart) | Medias y desviaciones estándar de subgrupo | Subgrupos de 10 o más, o de tamaño variable |
| | [Xbarra](learn:xbar-chart), [R](learn:r-chart), [S](learn:s-chart) | Una sola del par | Necesitas solo la ubicación o solo la dispersión |
| | [I-MR-R/S](learn:i-mr-r-s-chart) | Medias de subgrupo como individuos, más la dispersión dentro | Variación natural entre subgrupos, como lotes |
| | [Gráfica de zonas](learn:zone-chart) | Puntajes acumulados por zona | Quieres las pruebas de corridas en una sola regla sencilla |
| Mediciones individuales | [I-MR](learn:i-mr-chart) | Valores individuales y rangos móviles | Un valor por periodo |
| | [Individuos](learn:individuals-chart), [rango móvil](learn:moving-range-chart) | Una sola del par | |
| | [Z-MR](learn:z-mr-chart) | Valores estandarizados | Corridas cortas de varios números de parte en una gráfica |
| Defectuosos (unidades pasa/no pasa) | [P](learn:p-chart) | Proporción defectuosa | Tamaños de subgrupo variables |
| | [NP](learn:np-chart) | Número de defectuosos | Tamaño de subgrupo constante |
| | [P′ de Laney](learn:laney-p-chart) | Proporción, con límites ajustados por variación adicional | Subgrupos muy grandes donde los límites de la P quedan demasiado estrechos |
| Defectos (conteos) | [C](learn:c-chart) | Defectos por unidad | Área o cantidad inspeccionada constante |
| | [U](learn:u-chart) | Defectos por unidad de oportunidad | Cantidad inspeccionada variable |
| | [U′ de Laney](learn:laney-u-chart) | Tasa, con límites ajustados por variación adicional | Subgrupos muy grandes |
| Ponderadas en el tiempo | [Promedio móvil](learn:moving-average-chart) | Promedio de los últimos w puntos | Desplazamientos pequeños, un valor a la vez |
| | [EWMA](learn:ewma-chart) | Promedio ponderado exponencialmente | Desplazamientos pequeños y sostenidos |
| | [CUSUM](learn:cusum-chart) | Sumas acumuladas de desviaciones respecto al objetivo | Desplazamientos pequeños y el momento en que empezaron |
| Multivariadas | [T²](learn:t-squared-chart) | Distancia del vector de medias al centro | Varias características correlacionadas |
| | [Varianza generalizada](learn:generalized-variance-chart) | Determinante de la matriz de covarianza | Dispersión de varias características |
| | [MEWMA](learn:mewma-chart) | EWMA multivariada | Desplazamientos pequeños en varias características |
| Eventos poco frecuentes | [G](learn:g-chart) | Unidades o días entre eventos | Eventos raros, como accidentes o defectos poco comunes |
| | [T](learn:t-chart-rare-events) | Tiempo entre eventos | Lo mismo, con una escala de tiempo continua |
| Basada en la especificación | [Gráfica de control de aceptación](learn:acceptance-control-chart) | Medias de subgrupo con límites a partir de la especificación | Procesos muy capaces donde se acepta algo de deriva |

Dos herramientas relacionadas no son gráficas de control en sentido estricto. Una [gráfica de corridas](learn:run-chart) grafica los datos en orden de tiempo alrededor de la mediana, sin límites de control; sirve antes de tener datos suficientes para calcular límites. El [precontrol](learn:pre-control) usa zonas basadas en la especificación y no en la variación del proceso. La [guía para elegir](learn:choosing-a-control-chart) te ayuda a escoger entre todas ellas.

## Cómo leer una gráfica de control

1. **Revisa primero la gráfica de dispersión.** Si los rangos, las desviaciones estándar o los rangos móviles están fuera de control, los límites de la gráfica de ubicación no son confiables.
2. **Busca puntos fuera de los límites.** Cada uno es una señal. Averigua qué fue diferente en ese momento.
3. **Busca patrones.** Las corridas de un lado, las tendencias, los ciclos y los puntos pegados a la línea central también señalan causas especiales; las ocho [pruebas de causas especiales](learn:special-cause-tests) estándar los definen.
4. **Descarta los datos y el instrumento.** Un error de captura, una muestra revuelta o un problema del [sistema de medición](learn:measurement-system-analysis-explained) pueden verse exactamente como una señal del proceso.
5. **Actúa según lo que encuentres,** regístralo junto a la gráfica y solo entonces decide si hay que recalcular los límites.

Pruébalo: mueve los controles para desplazar la media del proceso, ampliar su dispersión o agregar una deriva lenta, y observa qué puntos marca la gráfica.

```demo
{"type": "control-shift", "title": "Un cambio de 1.5σ en una gráfica de individuales", "mean": 500, "sigma": 1.2, "shift": 1.5, "unit": "g", "xLabel": "Botella", "yLabel": "Peso de llenado (g)"}
```

## Errores comunes

- **Usar los límites de especificación como límites de control.** Los límites de especificación vienen del plano, no del proceso. Una gráfica con límites de especificación no puede decirte si el proceso cambió.
- **Calcular los límites con la desviación estándar global.** Incluye cualquier deriva y hace los límites demasiado anchos. Usa rangos, desviaciones estándar dentro de los subgrupos o rangos móviles, según indique cada gráfica.
- **Recalcular los límites con cada punto nuevo.** Unos límites que se mueven con los datos absorben justo los cambios que deberían detectar. Congélalos después de la fase I y recalcúlalos solo después de un cambio deliberado en el proceso.
- **Mezclar flujos en una gráfica.** Piezas de dos cavidades, husillos o proveedores en el mismo subgrupo inflan los rangos y esconden diferencias. Grafica cada flujo por separado, o forma los subgrupos de modo que cada uno venga de un solo flujo.
- **Graficar sin plan de reacción.** Una señal ante la que nadie actúa se desperdicia. Escribe quién hace qué cuando la gráfica da una señal.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre una gráfica de control y una gráfica de corridas?

Una gráfica de corridas muestra los datos en orden de tiempo alrededor de la mediana y usa reglas sencillas sobre corridas para detectar patrones no aleatorios. Una gráfica de control agrega límites basados en la variación de corto plazo del propio proceso, lo que permite que un solo punto dé una señal y hace la gráfica más sensible.

### ¿Cuántos subgrupos necesito para armar una gráfica de control?

Por lo general de 20 a 25 subgrupos, o de 20 a 30 valores individuales, que cubran los cambios normales como turnos y lotes de material. Con menos puntos obtienes límites de prueba que conviene actualizar cuando haya más datos.

### ¿Un proceso puede estar bajo control y aun así producir piezas malas?

Sí. Una gráfica de control compara el proceso consigo mismo, no con la especificación. Un proceso estable cuya dispersión es demasiado amplia para la tolerancia produce una fracción predecible de piezas malas. El análisis de [capacidad de proceso](learn:process-capability-explained) mide esa fracción.

### ¿Por qué los límites de control usan tres sigma?

Los límites a tres sigma dan pocas falsas alarmas (alrededor del 0.27% de los puntos en un proceso estable con datos normales) y aun así detectan cambios reales. Las pruebas de corridas agregan sensibilidad a desplazamientos más pequeños a costa de algunas falsas alarmas adicionales.

### ¿Qué gráfica de control debo usar?

Depende de si mides o cuentas, del tamaño de subgrupo y de lo que necesitas detectar. La [guía para elegir](learn:choosing-a-control-chart) recorre la decisión con una tabla.
