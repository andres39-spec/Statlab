---
title: ¿Qué es Six Sigma? Cinturones, DMAIC y la estadística detrás
description: Qué es Six Sigma (Seis Sigma), de dónde viene el nombre, cómo funcionan los proyectos DMAIC, qué hacen los cinturones y un ejemplo de mejora medida en DPMO.
slug: que-es-six-sigma
category: improvement
tools:
related: dmaic-explained, sigma-level-ppm-dpmo, process-capability-explained, pdca-cycle, root-cause-analysis-tools, what-is-spc
updated: 2026-12-02
---

**Six Sigma (Seis Sigma) es un método para mejorar procesos reduciendo la variación y los defectos, usando datos y estadística para encontrar las causas y demostrar que las soluciones funcionan.** El trabajo se organiza en proyectos, cada uno dirigido por una persona capacitada (un Green Belt o un Black Belt) y con cinco fases: Definir, Medir, Analizar, Mejorar y Controlar, conocidas como **DMAIC** por sus siglas en inglés. El nombre viene de su meta estadística: un proceso tan consistente que caben seis desviaciones estándar entre su media y el límite de especificación más cercano, lo que por convención significa no más de 3.4 defectos por millón de oportunidades.

## En palabras sencillas

Esta es una forma de llevar proyectos de mejora que se apoya en datos y no en opiniones: mide cómo se comporta en realidad un proceso, encuentra con evidencia las causas de sus defectos, cambia lo que importa y prueba que el cambio funcionó. Cada proyecto sigue cinco fases, Definir, Medir, Analizar, Mejorar y Controlar, como un médico que describe la molestia, hace estudios, diagnostica, trata y luego da seguimiento. Su meta a largo plazo es un proceso tan uniforme que los defectos se vuelven muy raros, unos cuantos de cada millón de oportunidades.

## De dónde viene

Six Sigma se desarrolló en Motorola a mediados de los años ochenta, a partir del control estadístico de calidad, las enseñanzas de Deming y la práctica japonesa de calidad. Se extendió mucho en los noventa, cuando varios fabricantes grandes lo adoptaron en toda la empresa y lo ligaron a resultados financieros. Desde entonces se ha combinado con la manufactura esbelta como **Lean Six Sigma**, y se usa mucho más allá de la manufactura, en hospitales, bancos y logística. La norma internacional ISO 13053 describe el método DMAIC y sus herramientas.

## Las ideas centrales

- **Empieza por el cliente.** Cada proyecto arranca con lo que necesita el cliente, traducido a características medibles llamadas requisitos **críticos para la calidad (CTQ)**.
- **Y = f(X).** Toda salida (Y) es resultado de las entradas y las condiciones del proceso (las X). Para cambiar la salida de forma confiable, encuentra las pocas X que la determinan y contrólalas, en lugar de inspeccionar la salida.
- **La variación es el enemigo.** El cliente siente la dispersión, no el promedio. Un proceso que en promedio está bien pero es inconsistente sigue entregando piezas malas.
- **Decide con datos.** Mide antes de cambiar nada, revisa que la medición sea confiable, confirma las causas con datos y demuestra la mejora con una comparación de antes y después.
- **Proyectos con un caso de negocio.** Cada proyecto tiene un alcance, una meta, un patrocinador y un beneficio esperado, y se revisa en puntos fijos llamados revisiones de fase (*tollgates*).

## La estadística detrás del nombre

La "sigma" es la desviación estándar, σ. El **nivel sigma** es el número de desviaciones estándar entre la media del proceso y el límite de especificación más cercano. En seis sigma, esa distancia es 6σ. Por una convención del método, se supone que la media del proceso se desplaza 1.5σ a largo plazo, lo que deja 4.5σ hasta el límite y una tasa de defectos de largo plazo de 3.4 por millón de oportunidades.

Un proceso de 3σ, con la misma convención, produce unos 66,800 defectos por millón de oportunidades; uno de 4σ, unos 6,200. El artículo de [nivel sigma, PPM y DPMO](learn:sigma-level-ppm-dpmo) da la tabla de conversión completa y explica el desplazamiento. En la práctica, pocos procesos necesitan o alcanzan seis sigma en todas sus características; el número es una meta y una vara de medir común, no una calificación aprobatoria.

## DMAIC en breve

| Fase | Pregunta principal | Herramientas típicas | Entregable de la revisión |
| --- | --- | --- | --- |
| Definir | ¿Cuál es el problema, para quién y cuál es la meta? | Acta del proyecto, [SIPOC](learn:sipoc-diagram), voz del cliente, árbol CTQ | Acta aprobada con una métrica base y una meta |
| Medir | ¿Qué tan grande es el problema y podemos medirlo? | Mapa de proceso, plan de recolección de datos, [MSA](learn:measurement-system-analysis-explained), [gráfica de control](learn:control-charts-explained) y [capacidad](learn:process-capability-explained) base | Sistema de medición aceptado y capacidad base |
| Analizar | ¿Qué lo causa? | [Diagrama de causa y efecto](learn:cause-and-effect-diagram), [5 porqués](learn:five-whys), [gráfica multi-vari](learn:multi-vari-chart), [pruebas de hipótesis](learn:hypothesis-testing-explained), [regresión](learn:regression-analysis) | Causa raíz confirmada con datos |
| Mejorar | ¿Qué lo corrige y funciona? | [Diseño de experimentos](learn:doe-explained), matriz de Pugh, [AMEF](learn:fmea-explained), piloto | Mejora demostrada contra la base |
| Controlar | ¿Cómo conservamos la ganancia? | [Plan de control](learn:control-plan), gráficas de control, trabajo estandarizado, entrega | Proceso estable y firma del dueño |

Cada fase se explica a detalle en [DMAIC explicado](learn:dmaic-explained).

Para productos o procesos nuevos, donde todavía no hay nada que mejorar, muchas organizaciones usan **DMADV**: Definir, Medir, Analizar, Diseñar y Verificar. Usa muchas de las mismas herramientas, más herramientas de diseño como el despliegue de la función de calidad y el análisis de tolerancias.

## Cinturones y roles

Six Sigma toma nombres de cinturones de las artes marciales para los niveles de capacitación. No existe un único organismo certificador; los requisitos varían entre empresas y proveedores de capacitación, así que pregunta qué implicó un certificado dado.

| Rol | Capacitación típica | Qué hace |
| --- | --- | --- |
| Champion o patrocinador | Una sesión ejecutiva breve | Directivo que elige los proyectos, da recursos, quita barreras y aprueba cada revisión de fase |
| Master Black Belt | Black Belt más amplia experiencia | Capacita y asesora a Black Belts y Green Belts, aconseja en análisis difíciles y ayuda a elegir proyectos |
| Black Belt | Varias semanas de capacitación, por lo general repartidas en algunos meses con un proyecto real | Dirige proyectos más grandes e interfuncionales, muchas veces de tiempo completo; fuerte en estadística como DOE, regresión y MSA |
| Green Belt | Capacitación más corta, a menudo de una a dos semanas | Dirige proyectos más pequeños en su propia área, a tiempo parcial, y apoya proyectos de Black Belts |
| Yellow Belt | Uno o dos días | Integrante del equipo que reúne datos, aporta conocimiento del proceso y aplica herramientas básicas |
| Dueño del proceso | No se requiere | Gerente responsable del proceso, que recibe el proceso mejorado y mantiene los controles |

## Ejemplo resuelto: defectos en arneses

Una planta ensambla arneses eléctricos. Cada arnés tiene 25 oportunidades de defecto revisadas en la mesa de prueba eléctrica: 25 terminales que deben quedar bien insertadas en la cavidad correcta, con el aislamiento intacto y el encintado correcto. Un proyecto Green Belt arranca con una base de 2,000 arneses, en los que la mesa de prueba registró 410 defectos.

```formula
DPMO = 410 / (2,000 × 25) × 1,000,000 = 8,200
```

Convertidos con la convención habitual de 1.5σ, 8,200 DPMO son un nivel sigma de **3.90**. Después el equipo separa los 410 defectos por tipo:

```chart
{"type": "pareto", "title": "Defectos de arneses por tipo, base", "categories": ["Terminal mal insertada", "Cavidad equivocada", "Aislamiento dañado", "Falta cinta", "Otros"], "counts": [168, 97, 61, 44, 40], "yLabel": "Defectos"}
```

Los dos primeros tipos suman 168 + 97 = 265 defectos, el 64.6% del total. El proyecto se enfoca en ellos. En la fase de Analizar, un [estudio multi-vari](learn:multi-vari-chart) y una prueba de la fuerza de inserción muestran que las terminales mal insertadas vienen sobre todo de dos tipos de conector con un seguro rígido, y los errores de cavidad de conectores cuyas cavidades solo están numeradas por detrás. La fase de Mejorar agrega una prueba de jalón en los dos conectores rígidos y dispositivos de ensamble con código de colores, probados en una línea piloto.

Después del cambio, 3,000 arneses pasan por la mesa de prueba con 96 defectos:

```formula
DPMO = 96 / (3,000 × 25) × 1,000,000 = 1,280
```

Eso es un nivel sigma de **4.52**, y una reducción de los DPMO por un factor de alrededor de 6.4. Una [prueba de tasas de Poisson de 2 muestras](learn:two-sample-poisson-rate-test) sobre los defectos por arnés (0.205 antes, 0.032 después) confirma que la diferencia es demasiado grande para ser azar. En la fase de Controlar, la prueba de jalón y los dispositivos entran al [plan de control](learn:control-plan), una [gráfica U](learn:u-chart) de defectos por arnés sigue la mesa de prueba y el supervisor de línea asume la responsabilidad.

## Lean y Six Sigma

Lean se enfoca en el flujo y el desperdicio: esperas, inventario, movimientos, sobreproducción. Six Sigma se enfoca en la variación y los defectos. Muchos problemas tienen de ambos, y los programas Lean Six Sigma usan herramientas de los dos lados, como mapas de flujo de valor junto con gráficas de control y experimentos diseñados. Para mejoras rápidas y de bajo riesgo, un sencillo [ciclo PDCA](learn:pdca-cycle) suele bastar; DMAIC justifica su estructura en problemas cuya causa no se conoce.

## Tropiezos comunes

- **Proyectos sin una métrica clara.** Si la base no se mide, la mejora no se puede demostrar.
- **Saltarse la revisión del sistema de medición.** Un instrumento que no distingue lo bueno de lo malo vuelve poco confiable todo análisis posterior.
- **Saltar a soluciones en Definir.** El método existe para confirmar las causas antes de gastar dinero en correcciones.
- **Tratar los cinturones como la meta.** Los certificados no mejoran procesos; los proyectos terminados con resultados sostenidos sí.
- **Una fase de Controlar débil.** Las ganancias se pierden en meses si nadie es dueño del nuevo proceso y nada avisa cuando se desvía.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre Six Sigma y Lean Six Sigma?

Six Sigma se concentra en reducir la variación y los defectos con herramientas estadísticas. Lean Six Sigma agrega herramientas esbeltas para eliminar desperdicio y mejorar el flujo. En la práctica, la mayoría de los programas actuales los combinan.

### ¿Necesito ser estadístico para usar Six Sigma?

No. Los Green Belts usan un conjunto manejable de herramientas: mapas de proceso, diagramas de Pareto, gráficas de control, capacidad y pruebas de hipótesis básicas. Los Black Belts van más lejos, a los experimentos diseñados y la regresión, y el software estadístico hace los cálculos. Lo que importa es saber qué herramienta responde qué pregunta.

### ¿Cuánto dura un proyecto Six Sigma?

Por lo general de tres a seis meses para un proyecto Black Belt y algo menos para uno Green Belt, según el alcance y la rapidez con que se puedan reunir datos. Los proyectos que se alargan más de seis meses suelen tener un alcance demasiado amplio.

### ¿Cuál es la diferencia entre Six Sigma y SPC?

El [SPC](learn:what-is-spc) es un conjunto de herramientas para vigilar y controlar un proceso día a día. Six Sigma es un método de proyectos para mejorar un proceso; usa el SPC para establecer la base en Medir y para conservar las ganancias en Controlar.

### ¿Six Sigma es solo para manufactura?

No. El mismo enfoque funciona dondequiera que un proceso tenga una salida medible y un cliente: exactitud de facturas, tiempos de espera en hospitales, resolución de llamadas, errores de embarque. Definir las oportunidades y las mediciones exige más reflexión en los servicios, pero el método es el mismo.
