---
title: El ciclo PDCA explicado: Planear, Hacer, Verificar, Actuar
description: Qué es el ciclo PDCA, qué pasa en cada uno de sus cuatro pasos, cómo se compara con DMAIC y 8D, y un ejemplo que prueba con datos una mejora en un cambio de herramental.
slug: ciclo-pdca
category: improvement
tools:
related: dmaic-explained, six-sigma-explained, root-cause-analysis-tools, two-sample-t-test, run-chart
updated: 2026-12-23
---

**El ciclo PDCA es un ciclo de cuatro pasos para mejorar un proceso: Planear un cambio y predecir su efecto, Hacerlo a pequeña escala, Verificar los resultados contra la predicción y Actuar adoptando el cambio, ajustándolo o descartándolo.** Después el ciclo vuelve a empezar desde la nueva base. El PDCA (por sus siglas en inglés: *Plan, Do, Check, Act*) es el método de mejora estructurado más sencillo y la base de casi todos los demás. Funciona mejor con cambios que se pueden probar rápido, cuando el riesgo principal es no saber si una idea realmente ayuda.

## En palabras sencillas

La mayoría de las mejoras son suposiciones hasta que se prueban. El ciclo planear, hacer, verificar y actuar convierte una suposición en una prueba pequeña y segura: planea un cambio y predice qué hará, pruébalo en pequeño, compara los resultados con la predicción y luego conserva el cambio, ajústalo o descártalo. Después empieza de nuevo desde el nuevo nivel, como un cocinero que prueba, ajusta y vuelve a probar. Sirve para cambios rápidos y de poco riesgo donde la pregunta principal es simplemente si una idea ayuda.

## De dónde viene

El ciclo nació de la visión de Walter Shewhart del control de calidad como un ciclo de especificación, producción e inspección. W. Edwards Deming presentó su versión a directivos japoneses en 1950, y ellos la convirtieron en Planear, Hacer, Verificar, Actuar. Más tarde el propio Deming prefirió **PDSA**, con Estudiar en lugar de Verificar, para subrayar que se aprende de los resultados y no solo se inspeccionan. Los dos nombres describen el mismo ciclo.

## Los cuatro pasos

### Planear

- **Plantea el problema y la meta** en términos medibles: "el cambio de herramental en la prensa 4 promedia unos 47 minutos; lo queremos abajo de 35".
- **Entiende la situación actual** con datos: una medición base, una [gráfica de corridas](learn:run-chart), un [diagrama de Pareto](learn:pareto-chart) de en qué se va el tiempo.
- **Encuentra la causa o la oportunidad**, con herramientas como un [diagrama de causa y efecto](learn:cause-and-effect-diagram) o los [5 porqués](learn:five-whys).
- **Elige un cambio y predice su efecto.** Escribir la predicción antes de la prueba es lo que convierte un ensayo en aprendizaje. "Esperamos de 30 a 35 minutos" se puede verificar; "debería mejorar" no.
- **Planea la prueba**: dónde, cuántas veces, quién mide qué y qué resultado te haría adoptar, ajustar o abandonar el cambio.

### Hacer

- Aplica el cambio a pequeña escala: una línea, un turno, diez cambios de herramental.
- Toma los datos exactamente como se planeó y registra cualquier cosa inesperada.

### Verificar

- Compara los resultados con la base y con la predicción.
- Usa la herramienta adecuada para la comparación: una [gráfica de corridas](learn:run-chart) o una [gráfica de control](learn:control-charts-explained) para ver el cambio en el tiempo, y una prueba como la [prueba t de 2 muestras](learn:two-sample-t-test) cuando necesitas saber si una diferencia es mayor que la variación normal.
- Pregúntate qué aprendiste, incluido lo que te sorprendió.

### Actuar

- **Si funcionó:** estandarízalo. Actualiza las instrucciones de trabajo, capacita a la gente y agrega el nuevo método al [plan de control](learn:control-plan) si afecta una característica controlada.
- **Si funcionó en parte:** ajusta y haz otro ciclo.
- **Si no funcionó:** abandónalo, conserva lo aprendido y regresa a Planear.

## Ejemplo: acortar un cambio de herramental en una prensa

Una planta de estampado cambia troqueles en la prensa 4 varias veces al día. El equipo cronometra diez cambios: 42, 39, 46, 50, 54, 48, 44, 42, 51 y 57 minutos, con una media de **47.3 minutos**.

**Planear.** Al observar un cambio se ve que mucho tiempo se va en traer el siguiente troquel, buscar las mordazas y encontrar las calzas correctas mientras la prensa está parada. El equipo decide preparar todo antes de que la prensa se detenga: el siguiente troquel en un carro junto a la prensa, un juego estándar de mordazas y las calzas preparadas de antemano. Predicción: de 30 a 35 minutos por cambio.

**Hacer.** Los siguientes diez cambios usan el método nuevo: 33, 27, 28, 38, 33, 25, 32, 27, 29 y 30 minutos.

```chart
{"type": "run", "title": "Tiempo de cambio de herramental en la prensa 4, antes y después del cambio", "y": [42, 39, 46, 50, 54, 48, 44, 42, 51, 57, 33, 27, 28, 38, 33, 25, 32, 27, 29, 30], "xLabel": "Cambio (1 a 10 antes, 11 a 20 después)", "yLabel": "Minutos"}
```

**Verificar.** La media después del cambio es de **30.2 minutos**, contra 47.3 antes: 17.1 minutos menos, una reducción del 36%. Los diez cambios posteriores son más rápidos que la mediana de los veinte (38.5 minutos), y los diez anteriores son más lentos. Una [prueba t de 2 muestras](learn:two-sample-t-test) (versión de Welch, desviaciones estándar de 5.76 y 3.85 minutos) da t = 7.81 con 15.7 grados de libertad y p < 0.001. El intervalo de confianza del 95% para la reducción es de **12.4 a 21.8 minutos**. El resultado coincide con la predicción: la mejora es real y del tamaño esperado.

El equipo también notó que el cambio nuevo más largo, de 38 minutos, ocurrió cuando un montacargas bloqueó el carro del troquel. Esa es una lección para el siguiente ciclo.

**Actuar.** La preparación previa al paro se vuelve el método estándar, con una lista de verificación en la prensa y un lugar marcado para estacionar el carro del troquel. El siguiente ciclo PDCA atacará la alineación del troquel, que ahora es el paso restante más largo.

## PDCA, DMAIC, 8D y A3

El PDCA es el ciclo básico de aprendizaje; los otros métodos le agregan estructura para problemas más grandes o riesgosos.

| Método | Ideal para | Estructura |
| --- | --- | --- |
| PDCA | Cambios rápidos y de bajo riesgo; mejora diaria | Cuatro pasos, muchas veces en una página |
| A3 | Problemas que necesitan un entendimiento compartido en un equipo | PDCA escrito en una hoja grande: antecedentes, situación actual, análisis, contramedidas, seguimiento |
| [DMAIC](learn:dmaic-explained) | Problemas crónicos de causa desconocida; variación y defectos | Cinco fases con revisiones y herramientas estadísticas |
| [8D](learn:8d-problem-solving) | Un problema específico, muchas veces una queja de cliente, que requiere contención | Ocho disciplinas, del equipo y la contención a la prevención |

Los cuatro siguen la misma lógica: entender, probar, verificar, estandarizar. Si no sabes cuál usar, empieza con PDCA; si la causa resulta poco clara, escala a DMAIC.

## Cómo escribir un ciclo en una página

Un PDCA no necesita un reporte largo. Una página, llenada conforme avanza el ciclo, mantiene al equipo honesto en cada paso:

| Sección | Qué escribir |
| --- | --- |
| Problema y meta | Una o dos oraciones con números: el valor actual, la meta, la fecha |
| Base | Cómo se midió, cuántas observaciones, el resultado |
| Causa u oportunidad | Lo que mostró el análisis, con la gráfica o los datos que lo respaldan |
| Cambio y predicción | Qué cambiará, dónde, por cuánto tiempo y el resultado esperado |
| Resultados | Los datos nuevos, medidos de la misma forma, junto a la base y la predicción |
| Decisión | Adoptar, ajustar o abandonar, y por qué |
| Estandarización | Qué documentos, listas de verificación o capacitaciones se actualizaron, y quién es responsable |

En el ejemplo de la prensa, todo el ciclo cabe en esta página: la base de 47.3 minutos, la observación de que el troquel y las mordazas se traían con la prensa parada, la predicción de 30 a 35 minutos, el resultado de 30.2 minutos con su intervalo de confianza y la nueva lista de verificación. Publicar la página en la prensa también les dice a los operadores por qué cambió el método, lo que ayuda a que se quede.

## Consejos para un buen ciclo

- **Mantenlo pequeño y rápido.** Un ciclo de una semana enseña más que uno de un trimestre.
- **Mide primero la base,** de la misma forma en que medirás el resultado.
- **Escribe la predicción** antes del paso Hacer.
- **Cambia una cosa a la vez,** o usa un [experimento diseñado](learn:doe-explained) cuando haya que probar varios factores juntos.
- **Haz real el paso Actuar:** un cambio que no se escribe en el estándar se desvanece.

## En el espacio de trabajo del proyecto

Elige **Proyecto › Nuevo espacio de trabajo…** y la ruta **PHVA** (el nombre en español del PDCA: Planear, Hacer, Verificar, Actuar) para llevar un ciclo en StatLab junto con sus datos. Planear sugiere el [acta](learn:project-charter), una [espina de pescado](learn:cause-and-effect-diagram) y el [plan de acción](learn:action-plan), y su revisión pide un plan con una predicción que probar. Hacer sugiere un plan piloto y un [plan de recolección de datos](learn:data-collection-plan). Verificar lista los análisis que comparan el resultado con la predicción, una prueba t de 2 muestras y una gráfica de series de tiempo, que puedes ligar a la fase. Actuar sugiere el trabajo estandarizado y las lecciones aprendidas, y su lista de verificación registra si el cambio se adoptó, se ajustó o se descartó. **Proyecto › Revisión de fase…** cierra cada paso, y **Proyecto › Reporte storyboard…** imprime el ciclo en pocas páginas. Para un arreglo cuya causa ya se conoce basta la ruta más ligera [solo hazlo](learn:just-do-it); para una historia en una hoja, usa el [A3](learn:a3-report).

## Errores comunes

- **Planear-Hacer-Hacer-Hacer.** Hacer cambio tras cambio sin verificar resultados. Nadie sabe cuál ayudó.
- **Verificar contra la memoria.** "Se siente más rápido" no es una verificación. Usa los números.
- **Declarar el éxito con un buen resultado.** Los procesos varían; diez cambios dicen mucho más que uno.
- **Saltarse Actuar.** La prueba funcionó, todos siguieron con otra cosa y seis meses después regresó el método anterior.
- **Usar PDCA en un problema de causa desconocida.** Si no puedes decir por qué un cambio debería funcionar, primero necesitas más análisis, como las [herramientas de análisis de causa raíz](learn:root-cause-analysis-tools).

## Preguntas frecuentes

### ¿Cuál es la diferencia entre PDCA y PDSA?

Solo el nombre del tercer paso. Deming prefería "Estudiar" a "Verificar" para enfatizar que se aprende de los resultados y se comparan con la predicción, no solo se comprueban. La mayoría de la gente usa los dos términos como sinónimos.

### ¿Cuánto debe durar un ciclo PDCA?

Lo más corto que permita la prueba: días o unas pocas semanas para la mayoría de los cambios en piso. Los ciclos más largos están bien cuando los datos tardan más en reunirse, pero divide los cambios grandes en varios ciclos pequeños cuando puedas.

### ¿El PDCA forma parte de ISO 9001?

La norma de gestión de calidad ISO 9001 dice que su enfoque a procesos puede aplicarse con el ciclo PDCA, y su estructura sigue la secuencia de planificación, apoyo y operación, evaluación del desempeño y mejora. No necesitas un formato PDCA formal para cumplirla.

### ¿Cuál es la diferencia entre PDCA y DMAIC?

El PDCA es un ciclo corto de aprendizaje para probar un cambio. DMAIC es un proyecto más largo y estructurado para problemas de causa desconocida, con revisión del sistema de medición, análisis estadístico y revisiones formales de fase. Un proyecto DMAIC muchas veces contiene varios ciclos PDCA en su fase de Mejorar.
