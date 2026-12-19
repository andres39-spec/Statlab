---
title: Cómo implementar SPC en una línea de producción, paso a paso
description: Un plan práctico, paso a paso, para arrancar el SPC en una línea: elegir la característica, revisar el instrumento, planear subgrupos, fijar límites y reaccionar.
slug: como-implementar-spc
category: spc
tools:
related: what-is-spc, choosing-a-control-chart, control-charts-explained, measurement-system-analysis-explained, control-plan, special-cause-tests
updated: 2026-12-02
---

**Para arrancar el SPC en una línea de producción, elige una característica importante, asegúrate de poder medirla de forma confiable, decide cómo muestrearla, reúne de 20 a 25 subgrupos, calcula límites de control de prueba, elimina las causas especiales que puedas explicar, y después congela los límites y escribe lo que deben hacer los operadores cuando la gráfica dé una señal.** Las gráficas en sí toman una tarde. La mayor parte del esfuerzo está en las decisiones a su alrededor: qué medir, cómo muestrear y cómo reaccionar. Esta guía te lleva por once pasos, con un ejemplo resuelto de la fase I.

## En palabras sencillas

Vigilar un proceso con gráficas significa trazar una medición clave conforme se produce, con líneas que marcan su rango ordinario, para que un cambio real resalte del vaivén de todos los días, como una enfermera que registra la temperatura de un paciente. Dibujar las gráficas toma una tarde. El trabajo de verdad está en las decisiones alrededor de ellas: qué medición seguir, si se puede medir de forma confiable, cada cuándo y cuántas muestrear, y qué debe hacer un operador cuando la gráfica da una señal. Esta guía recorre esas decisiones en orden.

## Paso 1: elige el proceso y la característica

Empieza con una característica en una línea, no con un despliegue en toda la planta. Buenas candidatas:

- una característica que le importa al cliente, marcada como especial o crítica en el plano;
- una característica ligada a un modo de falla de severidad alta en el [AMEF de proceso](learn:fmea-explained);
- una fuente conocida de desperdicio, retrabajo o quejas, según muestre un [diagrama de Pareto](learn:pareto-chart);
- un parámetro de proceso que determina una característica del producto, como una temperatura que controla la dureza.

Mide el producto donde puedas, pero graficar una entrada clave del proceso muchas veces es más útil, porque avisa antes.

## Paso 2: revisa el sistema de medición

Una gráfica solo es tan buena como los números que tiene. Antes de reunir datos:

- Haz un estudio del instrumento: un [R&R cruzado](learn:gage-rr-crossed) para la mayoría de los instrumentos dimensionales, o un [estudio tipo 1](learn:type-1-gage-study) para una revisión rápida de repetibilidad y sesgo. La [guía de análisis del sistema de medición](learn:measurement-system-analysis-explained) explica cómo juzgar los resultados.
- Revisa la resolución. Si las lecturas solo toman tres o cuatro valores distintos, la gráfica mostrará escalones en lugar de variación; la [revisión de resolución de datos](learn:chunky-data-check) lo detecta.
- Acuerden el método: en qué punto de la pieza, con qué instrumento, cuántas veces y cómo registrar.

## Paso 3: planea los subgrupos y el muestreo

Un **subgrupo racional** es un conjunto de unidades fabricadas en condiciones lo más parecidas posible, para que la variación dentro de él sea solo variación por causas comunes. Una elección típica: 4 o 5 piezas consecutivas de una máquina, una cavidad o un husillo.

Luego decide:

- **Tamaño de subgrupo**: 1 para procesos lentos o por lotes, 4 o 5 para la mayoría de las piezas discretas.
- **Frecuencia**: la suficiente para detectar un cambio antes de producir mucho. Cada hora es común; después de un cambio de modelo o de herramienta, toma un subgrupo adicional.
- **Flujos**: si dos cavidades o dos cabezales hacen la misma pieza, grafícalos por separado o asegúrate de que cada subgrupo venga de uno solo.
- **Quién mide y registra**, y en qué formato o sistema.

## Paso 4: elige la gráfica

Ajusta la gráfica a los datos y al plan de subgrupos. La mayoría de las primeras gráficas son [Xbarra-R](learn:xbar-r-chart) para subgrupos de mediciones o [I-MR](learn:i-mr-chart) para valores individuales. La [guía para elegir](learn:choosing-a-control-chart) cubre el resto.

## Paso 5: reúne los datos base

Reúne de 20 a 25 subgrupos (o de 20 a 30 valores individuales) con el proceso funcionando normalmente. Repártelos en un tiempo que incluya los cambios habituales: turnos, operadores, lotes de material, arranques. No ajustes el proceso de manera distinta porque estás tomando datos. Anota cualquier cosa inusual en el momento: un cambio de herramienta a las 10:15, un carrete nuevo, un paro de mantenimiento. Esas notas son las que usarás en el siguiente paso.

## Paso 6: calcula límites de prueba y busca señales (fase I)

Calcula los límites con los datos base y grafica todos los subgrupos. Revisa primero la gráfica de dispersión, después la de ubicación, y aplica las [pruebas de causas especiales](learn:special-cause-tests) que hayas elegido.

### Ejemplo: altura de engargolado en una prensa de terminales

Una prensa engargola terminales en cables. La altura de engargolado tiene una especificación de 1.80 ± 0.05 mm. Cada hora, el operador mide 4 engargolados consecutivos con un micrómetro para engargolado. Después de 20 horas:

- Gran promedio x̄̄ = **1.7990 mm**; rango promedio R̄ = **0.0245 mm**.
- Para subgrupos de 4, A₂ = 0.729 y D₄ = 2.282.

```formula
LCS = 1.7990 + 0.729 × 0.0245 = 1.8169
LCI = 1.7990 − 0.729 × 0.0245 = 1.7812
LCS de la gráfica R = 2.282 × 0.0245 = 0.0559
```

```chart
{"type": "control", "title": "Gráfica Xbarra de altura de engargolado, límites de prueba", "y": [1.7905, 1.8103, 1.801, 1.7975, 1.7977, 1.8053, 1.8005, 1.7933, 1.777, 1.7973, 1.8008, 1.8045, 1.7967, 1.8075, 1.8047, 1.8007, 1.787, 1.8082, 1.7953, 1.8047], "center": 1.799, "ucl": 1.8169, "lcl": 1.7812, "xLabel": "Subgrupo (hora)", "yLabel": "Altura media de engargolado (mm)"}
```

Los 20 rangos están abajo de 0.0559 mm, así que la dispersión dentro de cada hora es estable. En la gráfica Xbarra, el subgrupo 9 (engargolados de 1.783, 1.779, 1.773 y 1.773 mm, media 1.7770 mm) está abajo del límite inferior. Las notas de esa hora muestran que se cargó un carrete de terminales de otro lote; al revisar ese lote se encontró lámina más delgada. El carrete se acabó en alrededor de una hora, lo que explica por qué el subgrupo 10 regresó a la normalidad.

## Paso 7: elimina los puntos explicados y congela los límites

Elimina un punto solo cuando hayas encontrado su causa, y de preferencia cuando esa causa ya se haya corregido o prevenido. Aquí el equipo de compras agregó una revisión del espesor de la lámina en la inspección de recibo, así que el subgrupo 9 puede salir.

Con los otros 19 subgrupos, x̄̄ = **1.8002 mm** y R̄ = **0.0253 mm**:

```formula
LCS = 1.8002 + 0.729 × 0.0253 = 1.8186
LCI = 1.8002 − 0.729 × 0.0253 = 1.7818
LCS de la gráfica R = 2.282 × 0.0253 = 0.0577
```

Ningún otro subgrupo da señal contra estos límites, así que se vuelven los **límites congelados** para el uso diario (fase II). Los puntos que dan señal pero no tienen explicación se quedan: quitarlos haría los límites más estrechos de lo que el proceso realmente es.

Si muchos puntos dan señal y no puedes explicarlos, no fuerces límites sobre un proceso inestable. Encuentra y corrige primero las causas especiales principales y después reúne una nueva base.

## Paso 8: escribe el plan de reacción

Cada gráfica necesita respuestas por escrito a estas preguntas, por lo general en el [plan de control](learn:control-plan) y en una hoja de una página en la estación:

- ¿Qué señales cuentan (qué pruebas están activas)?
- ¿Qué revisa primero el operador? En la prensa: lote del carrete, desgaste del aplicador, ajuste del dial de altura, cero del micrómetro.
- ¿Qué pasa con el producto fabricado desde el último subgrupo bueno: retener, seleccionar o liberar?
- ¿A quién se llama y cuándo se escala el problema al supervisor o al ingeniero?
- ¿Cómo se registran la señal y su causa?

Muchas plantas llaman a esta hoja plan de acción fuera de control (OCAP, por sus siglas en inglés).

## Paso 9: capacita y entrega

Los operadores necesitan saber tres cosas: cómo medir y registrar, cómo leer la gráfica y que **no** deben ajustar cuando los puntos están dentro de los límites sin ningún patrón. Este último punto suele requerir un ejemplo, porque va contra la costumbre. El artículo sobre [cómo el SPC mejora la manufactura](learn:how-spc-improves-manufacturing) tiene uno.

Decide quién llena la gráfica. Una gráfica que el operador actualiza a mano es más lenta pero mantiene la atención en el proceso; una actualizada por software es más rápida pero fácil de ignorar. Cualquiera funciona si alguien la revisa en cada subgrupo.

## Paso 10: evalúa la capacidad

Cuando la gráfica muestre un proceso estable, compara su dispersión con la tolerancia. En la prensa, la desviación estándar combinada dentro de los subgrupos de los 19 subgrupos es 0.0123 mm, lo que da Cp = 0.10 / (6 × 0.0123) = **1.35** y, con la media en 1.8002 mm, Cpk = **1.35**. El proceso está centrado y es razonablemente capaz; la siguiente mejora sería reducir la variación, no mover la media. Consulta [capacidad de proceso](learn:process-capability-explained) y [Cp, Cpk, Pp y Ppk](learn:cp-cpk-pp-ppk) para los detalles.

## Paso 11: revisa y mantén

- **Revisa cada semana.** Alguien fuera de la línea (un supervisor o un ingeniero) revisa las gráficas, la bitácora de señales y los tiempos de reacción.
- **Recalcula los límites solo con una razón**: un cambio deliberado del proceso, una máquina nueva o una mejora confirmada. Nunca porque un punto cayó fuera.
- **Usa la bitácora de señales.** Un [diagrama de Pareto](learn:pareto-chart) de las causas registradas muestra cuáles regresan una y otra vez; esas se vuelven proyectos de mejora.
- **Retira las gráficas que ya no ayudan.** Una característica que lleva meses estable y muy capaz puede pasar a un muestreo menos frecuente, y ese esfuerzo se dedica a otra que lo necesite.
- **Amplía poco a poco.** Agrega la siguiente característica cuando la primera gráfica funcione sin problemas.

## Errores comunes

- **Graficar todo a la vez.** Decenas de gráficas que nadie revisa enseñan que las gráficas no importan. Empieza con pocas que sí importen.
- **Saltarse el estudio del instrumento.** Una gráfica de ruido de medición produce señales falsas y erosiona la confianza.
- **Usar los límites de especificación como límites de control.** Responden otra pregunta; consulta [qué es el SPC](learn:what-is-spc).
- **Calcular los límites con la desviación estándar global.** Los límites quedan demasiado anchos y esconden desplazamientos, un problema frecuente en las [gráficas hechas en hoja de cálculo](learn:spc-in-spreadsheets).
- **No tener plan de reacción.** Sin él, las señales se ignoran o se responden con ajustes al azar.

## Preguntas frecuentes

### ¿Cuánto tiempo toma implementar SPC en una característica?

El tiempo de calendario es sobre todo la toma de datos: de 20 a 25 subgrupos a uno por hora son tres o cuatro turnos. Agrega unos días para el estudio del instrumento y para escribir y acordar el plan de reacción.

### ¿Las gráficas deben llevarlas los operadores o los técnicos de calidad?

Los operadores, siempre que sea posible. Están más cerca del proceso y pueden reaccionar de inmediato. Calidad e ingeniería los apoyan con capacitación, revisiones y ayuda en las señales difíciles.

### ¿Cuándo debo recalcular los límites de control?

Después de un cambio deliberado en el proceso (nuevo diseño de herramienta, nuevo material, nuevos parámetros), cuando haya unos 20 subgrupos nuevos, o cuando una gráfica muestre una mejora sostenida y explicada. No los recalcules solo para que desaparezcan las señales.

### ¿Y si el proceso no es estable cuando empiezo?

Es común y es útil saberlo. Usa la gráfica de prueba para encontrar y eliminar las causas especiales más grandes, y después reúne una nueva base. Los números de capacidad significan poco hasta que el proceso es estable.
