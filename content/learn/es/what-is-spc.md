---
title: ¿Qué es el SPC? Control estadístico de procesos explicado
description: Qué es el control estadístico de procesos, cómo las gráficas de control separan causas comunes de causas especiales y en qué difieren de las especificaciones.
slug: que-es-el-control-estadistico-de-procesos
category: spc
tools:
related: control-charts-explained, common-vs-special-cause-variation, how-spc-improves-manufacturing, choosing-a-control-chart, spc-implementation-guide, process-capability-explained
updated: 2026-12-02
---

El **control estadístico de procesos (SPC, por sus siglas en inglés)** es una forma de dirigir un proceso observando sus datos a lo largo del tiempo. Graficas una medición clave en una gráfica de control, y los límites de la gráfica te dicen si el último resultado forma parte de la variación normal y rutinaria del proceso o si es señal de que algo cambió. Actúas ante los cambios reales y dejas el proceso en paz el resto del tiempo. El objetivo es detectar los problemas cuando las piezas todavía son buenas, en lugar de separar piezas malas en la inspección final.

## En palabras sencillas

Todo proceso se mueve un poco: no hay dos flechas, llenados o entregas que salgan exactamente iguales. Casi todo ese movimiento es el ruido de todos los días de un proceso que trabaja como se ajustó, y perseguirlo solo empeora las cosas. De vez en cuando algo real cambia, como una herramienta gastada, un lote nuevo de material o un sujetador flojo. El CEP es la costumbre de graficar una medición clave a lo largo del tiempo, con líneas que muestran el rango ordinario que el proceso mantiene cuando nada ha cambiado, para poder distinguir una cosa de la otra, como un médico distingue las subidas y bajadas normales de tu temperatura en un día de una fiebre. Actúas cuando un punto sale de ese rango ordinario o forma un patrón raro, y dejas el proceso en paz el resto del tiempo. La meta es atrapar un cambio mientras las piezas todavía son buenas, en lugar de separar las malas al final.

## De dónde viene el SPC

Walter Shewhart dibujó la primera gráfica de control en 1924, como ingeniero dedicado a la calidad de equipo telefónico en el sistema Bell, para mantener los productos consistentes de un lote a otro. W. Edwards Deming llevó las ideas más lejos, las enseñó a fabricantes japoneses a partir de 1950 y les dio los nombres que casi todos usan hoy: causas comunes y causas especiales. Un siglo después, el método es el mismo: grafica los datos en orden de tiempo, calcula los límites a partir del propio proceso y reacciona solo ante las señales.

## La idea central: dos tipos de variación

Ningún proceso produce dos piezas exactamente iguales. Los diámetros de flechas, los pesos de llenado, las lecturas de torque y los tiempos de ciclo varían un poco de una unidad a otra. El SPC separa esa variación en dos tipos.

- La **variación por causas comunes** es el ruido de fondo que forma parte del proceso: pequeñas diferencias en el material, la temperatura, el desgaste de la herramienta, la técnica del operador y la medición. Cada causa es pequeña, hay muchas, y juntas producen una dispersión estable y predecible. Reducirla exige cambiar el proceso mismo (un mejor dispositivo de sujeción, una especificación de material más estrecha, una máquina nueva), y esa es una decisión de la dirección.
- La **variación por causas especiales** viene de algo específico que normalmente no está ahí: una herramienta rota, un lote nuevo de resina, un ajuste equivocado después de un cambio de modelo, un instrumento que se cayó. Aparece como un resultado que no encaja con el patrón habitual. Por lo general la pueden encontrar y corregir las personas que operan el proceso.

Un proceso con solo variación por causas comunes está **bajo control estadístico**, o es **estable**: puedes predecir lo que producirá mañana, dentro de ciertos límites. Un proceso con causas especiales es impredecible. El artículo sobre [variación por causas comunes y especiales](learn:common-vs-special-cause-variation) profundiza en el tema, con ejemplos de cada una.

Los dos errores de los que te protege el SPC son el reflejo uno del otro: reaccionar al ruido de causas comunes como si fuera una señal (ajustar una máquina que estaba bien, lo que aumenta la variación) e ignorar una señal real porque parece ruido.

## Las gráficas de control: la herramienta principal

Una [gráfica de control](learn:control-charts-explained) es una gráfica en orden de tiempo de un estadístico, como una medición, el promedio de un subgrupo o una proporción de defectuosos, con tres líneas:

- la **línea central**, por lo general el promedio de los datos;
- el **límite de control superior (LCS)** y el **límite de control inferior (LCI)**, normalmente a tres desviaciones estándar arriba y abajo de la línea central.

Aquí la desviación estándar se estima a partir de la variación de corto plazo, como los rangos dentro de subgrupos pequeños o las diferencias entre puntos consecutivos, y no con todos los datos a la vez. Eso importa: si el proceso se desplazó durante la toma de datos, la desviación estándar global se infla por el desplazamiento, y los límites calculados con ella ocultarían justo los cambios que la gráfica debe mostrar.

¿Por qué tres desviaciones estándar? En un proceso estable con datos más o menos normales, solo alrededor del 0.27% de los puntos cae fuera de ±3σ por azar, más o menos un punto de cada 370. Así las falsas alarmas son raras y aun así se detectan cambios reales de un tamaño útil. Shewhart eligió tres sigma como un equilibrio económico, no como una ley de la naturaleza.

Un punto fuera de un límite es la señal más clara, pero no la única. Patrones como nueve puntos seguidos del mismo lado de la línea central también indican un cambio; las [pruebas de causas especiales](learn:special-cause-tests) enumeran los ocho patrones estándar.

La gráfica que uses depende de los datos: [gráficas Xbarra-R](learn:xbar-r-chart) para subgrupos pequeños de mediciones, [gráficas I-MR](learn:i-mr-chart) para una medición a la vez, [gráficas P](learn:p-chart) para la fracción defectuosa, [gráficas C](learn:c-chart) y [U](learn:u-chart) para conteos de defectos, y otras. La [guía para elegir](learn:choosing-a-control-chart) recorre la decisión.

Pruébalo: mueve los controles para desplazar la media del proceso, ampliar su dispersión o agregar una deriva lenta, y observa qué puntos marca la gráfica.

```demo
{"type": "control-shift", "title": "Peso de llenado: lo que un cambio en el proceso le hace a la gráfica", "mean": 500, "sigma": 1.2, "unit": "g", "xLabel": "Botella", "yLabel": "Peso de llenado (g)"}
```

## Los límites de control no son límites de especificación

Es la confusión más común en SPC, así que vale la pena explicarla con detalle.

| | Límites de control | Límites de especificación |
| --- | --- | --- |
| Quién los fija | El proceso, a través de sus propios datos | El cliente o el ingeniero de diseño |
| Qué describen | Lo que el proceso realmente hace | Lo que el producto debe cumplir |
| Se basan en | La media del proceso y su desviación estándar de corto plazo | Función, ensamble, seguridad, contrato |
| Pregunta que responden | ¿Cambió el proceso? | ¿Esta pieza es aceptable? |
| Cuándo cambian | Cuando el proceso se cambia a propósito y se recalculan | Cuando cambia el plano |

Un proceso puede estar bajo control y aun así producir piezas fuera de especificación, porque su variación por causas comunes es demasiado amplia para la tolerancia. También puede estar fuera de control mientras todas las piezas siguen dentro de especificación. Comparar los dos tipos de límites es tarea del análisis de [capacidad de proceso](learn:process-capability-explained), no de la gráfica de control. Nunca dibujes límites de especificación en una gráfica de promedios: los promedios varían menos que las piezas individuales, así que la comparación no tiene sentido.

## Ejemplo: diámetro de flechas en un torno CNC

Un torno produce flechas de acero con una especificación de diámetro de 20.00 ± 0.03 mm (de 19.97 a 20.03 mm). Cada 30 minutos el operador mide una flecha. Estos son 20 resultados consecutivos en milímetros, leídos por renglones:

| Flechas | | | | |
| --- | --- | --- | --- | --- |
| 19.999 | 19.997 | 20.001 | 20.004 | 20.007 |
| 20.002 | 20.000 | 19.999 | 20.005 | 20.009 |
| 20.003 | 19.997 | 19.998 | 20.008 | 20.003 |
| 20.018 | 20.002 | 19.997 | 19.999 | 20.000 |

Con un valor a la vez, la gráfica adecuada es una [gráfica de individuos](learn:individuals-chart), que suele acompañarse de su [gráfica de rango móvil](learn:moving-range-chart) como gráfica I-MR. El cálculo:

1. La media de los 20 valores es **20.0024 mm**. Esa es la línea central.
2. Los rangos móviles son las diferencias absolutas entre valores consecutivos: |19.997 − 19.999| = 0.002, |20.001 − 19.997| = 0.004, y así sucesivamente. Los 19 rangos móviles suman 0.097 mm, así que el rango móvil promedio es MR̄ = 0.097 / 19 = **0.00511 mm**.
3. La desviación estándar de corto plazo es MR̄ dividido entre la constante d₂ = 1.128 para rangos de dos valores: σ̂ = 0.00511 / 1.128 = **0.00453 mm**.
4. Los límites son la media más y menos tres de esas desviaciones estándar.

```formula
LCS = x̄ + 3 × MR̄ / 1.128 = 20.0024 + 3 × 0.00453 = 20.0160
LCI = x̄ − 3 × MR̄ / 1.128 = 20.0024 − 3 × 0.00453 = 19.9888
```

```chart
{"type": "control", "title": "Gráfica de individuos del diámetro de flechas", "y": [19.999, 19.997, 20.001, 20.004, 20.007, 20.002, 20.000, 19.999, 20.005, 20.009, 20.003, 19.997, 19.998, 20.008, 20.003, 20.018, 20.002, 19.997, 19.999, 20.000], "center": 20.0024, "ucl": 20.016, "lcl": 19.9888, "xLabel": "Flecha", "yLabel": "Diámetro (mm)"}
```

La flecha 16, con 20.018 mm, está arriba del límite de control superior. Sigue muy dentro de la especificación (20.03 mm), así que la inspección final la habría aceptado sin comentarios. La gráfica dice otra cosa: esta flecha no salió del mismo proceso que las demás. El operador revisó la máquina y encontró una viruta atorada en la boquilla, que sujetaba la barra ligeramente descentrada. Después de limpiarla, las siguientes flechas regresaron a alrededor de 20.000 mm.

Eso es el SPC en una sola imagen. La señal llegó cuando todas las piezas todavía eran buenas, apuntó a una causa específica que se podía eliminar, y los otros 19 puntos, que oscilan entre 19.997 y 20.009 mm, se dejaron en paz, como debía ser. En la práctica, ahora recalcularías los límites sin la flecha 16 (su valor y sus rangos móviles inflan un poco MR̄) y los usarías para las flechas siguientes.

## Qué más forma parte del SPC

Las gráficas de control son el centro del SPC, pero un sistema de SPC que funciona usa algunas herramientas más a su alrededor:

- **Una medición confiable.** Si el instrumento varía tanto como las piezas, la gráfica muestra ruido del instrumento. Revísalo primero con un [análisis del sistema de medición](learn:measurement-system-analysis-explained).
- **Subgrupos racionales.** Decide qué medir, cuántas piezas a la vez y con qué frecuencia, para que cada subgrupo contenga solo variación por causas comunes. Esa decisión define lo que la gráfica puede ver.
- **Análisis de capacidad.** Una vez que el proceso es estable, los [índices de capacidad como Cp y Cpk](learn:cp-cpk-pp-ppk) comparan su dispersión con la tolerancia.
- **Herramientas para resolver problemas.** Un [diagrama de Pareto](learn:pareto-chart) ordena los tipos de defecto, un [diagrama de causa y efecto](learn:cause-and-effect-diagram) organiza las causas posibles y una [gráfica de corridas](learn:run-chart) es un primer vistazo rápido antes de tener límites.
- **Un plan de reacción.** Cada gráfica necesita una respuesta por escrito a "¿qué hago cuando da una señal?". Por lo general vive en el [plan de control](learn:control-plan).

## Cómo empezar

Empieza en pequeño: una característica importante en una línea, medida con un instrumento confiable. Reúne de 20 a 25 subgrupos (o de 20 a 30 valores individuales), calcula límites de prueba, investiga cualquier señal y acuerda el plan de reacción con las personas que operan el proceso. La [guía de implementación paso a paso](learn:spc-implementation-guide) cubre cada etapa, y [cómo el SPC mejora la manufactura](learn:how-spc-improves-manufacturing) describe lo que cambia en piso una vez que está funcionando.

## Preguntas frecuentes

### ¿El SPC es lo mismo que la inspección?

No. La inspección separa las piezas terminadas en buenas y malas después de fabricarlas. El SPC vigila el proceso mientras trabaja y avisa de un cambio antes de que produzca piezas malas. La inspección sigue siendo necesaria donde el riesgo lo exige, pero el SPC reduce cuánto dependes de ella.

### ¿Por qué los límites de control están a tres desviaciones estándar?

Es un equilibrio práctico. Con límites a ±3σ, un proceso estable da una falsa alarma más o menos una vez cada 370 puntos, lo bastante rara para que la gente confíe en la gráfica, mientras que los desplazamientos reales de una o dos desviaciones estándar se detectan en un número razonable de puntos, sobre todo si también se usan las pruebas de corridas.

### ¿Cuántos datos necesito para calcular los límites de control?

Una guía común es de 20 a 25 subgrupos, o de 20 a 30 valores individuales, tomados durante un periodo que incluya los cambios normales, como turnos y lotes de material. Los límites con menos puntos pueden usarse como límites de prueba y conviene recalcularlos cuando haya más datos.

### ¿El SPC requiere datos con distribución normal?

No de forma estricta. Los límites a tres sigma funcionan razonablemente bien con la mayoría de los datos de proceso, y las gráficas de promedios de subgrupos son poco sensibles a la forma de la distribución. Las gráficas de individuos se ven más afectadas: datos muy sesgados, como planitud o niveles de impurezas cercanos a cero, pueden dar falsas alarmas adicionales de un lado y requerir una transformación u otra gráfica.

### ¿Cuál es la diferencia entre SPC y Six Sigma?

El SPC es un conjunto de herramientas para vigilar y controlar un proceso día a día. [Six Sigma](learn:six-sigma-explained) es un programa de mejora basado en proyectos que siguen las etapas DMAIC; usa el SPC, sobre todo en sus fases de Medir y Controlar, junto con muchas otras herramientas.
