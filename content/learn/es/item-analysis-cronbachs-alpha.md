---
title: Alfa de Cronbach: cómo calcularlo e interpretarlo
description: Qué mide el alfa de Cronbach, cómo calcularlo a mano y cómo leer la correlación ítem-total y el alfa si se elimina el ítem, con un ejemplo de encuesta resuelto.
slug: alfa-de-cronbach
category: multivariate
tools: stat.multivariate.item
related: factor-analysis, correlation, attribute-agreement-analysis, principal-components
updated: 2026-12-02
---

El **análisis de ítems** revisa si varias preguntas (ítems) que deben medir lo mismo, como la satisfacción con las instrucciones de trabajo, son lo bastante consistentes para sumarse en una sola puntuación. Su estadístico principal es el **alfa de Cronbach**, una medida de consistencia interna entre 0 y 1 (incluso puede ser negativa cuando algo está mal). Junto con el alfa, el análisis reporta cómo se correlaciona cada ítem con los demás y cuánto valdría el alfa sin él, lo que señala ítems que no encajan o que se calificaron al revés.

## En palabras sencillas

Una encuesta a menudo hace varias preguntas pensadas para medir una sola cosa, como qué tan buenas son las instrucciones de trabajo, y luego suma las respuestas en una calificación. El análisis de reactivos revisa si esas preguntas de verdad jalan juntas: si quienes califican alto una pregunta también tienden a calificar alto las demás, la calificación es congruente. Da un número entre 0 y 1 para todo el conjunto, y muestra para cada pregunta si encaja con las demás, lo que señala preguntas redactadas al revés o que miden otra cosa.

## Cuándo usarlo

- Construiste un cuestionario, una lista de verificación de auditoría o un formato de evaluación y quieres sumar varios ítems en una puntuación.
- Quieres comprobar que un grupo de ítems identificado con [análisis factorial](learn:factor-analysis) forma una escala consistente.
- Quieres encontrar ítems débiles, confusos o invertidos antes de aplicar una encuesta a toda la planta.
- Comparas la confiabilidad de una escala entre grupos, versiones o traducciones.

## Cómo funciona

Para k ítems, con varianzas de ítem s²ᵢ y la varianza s²_T de la puntuación total (la suma de los ítems de cada persona):

```formula
α = k / (k − 1) · ( 1 − Σ s²ᵢ / s²_T )
```

Si los ítems miden lo mismo, suben y bajan juntos, el total varía mucho más que los ítems por separado y el alfa se acerca a 1. Si los ítems no se relacionan, la varianza total se parece a la suma de las varianzas de los ítems y el alfa queda cerca de 0.

Dos estadísticos por ítem ayudan a diagnosticar problemas:

- **Correlación ítem-total corregida:** la correlación de cada ítem con la suma de los demás ítems. Valores bajos o negativos señalan ítems que no encajan.
- **Alfa si se elimina el ítem:** el alfa recalculado sin ese ítem. Si es claramente mayor que el alfa general, el ítem debilita la escala.

El alfa depende del número de ítems y de su correlación promedio. El **alfa estandarizado** usa la correlación promedio entre ítems r̄: α_est = k·r̄ / (1 + (k − 1)·r̄). Sirve cuando los ítems tienen varianzas muy distintas.

## Cómo hacerlo en StatLab

Pon una fila por persona (o pieza, o auditoría) y una columna por ítem, con todos los ítems puntuados en el mismo sentido: recodifica primero un ítem redactado al revés con **Calc › Calculadora** (6 − la respuesta, en una escala de 1 a 5). Elige **Estadísticas › Multivariado › Análisis de ítems**, escoge de 2 a 50 columnas de ítems y marca **Estandarizar cada ítem primero** si los ítems están en escalas distintas. Las filas con una respuesta faltante se dejan fuera, y StatLab dice cuántas. StatLab da el alfa de Cronbach y el alfa estandarizado con la correlación promedio entre ítems, la media y la desviación estándar de cada ítem y del total, las matrices de correlación y de covarianza, y para cada ítem quitado a su vez la media y la desviación estándar del total sin él, su correlación con el total de los demás, su correlación múltiple al cuadrado con los demás y el alfa sin él; se marca el ítem cuya eliminación subiría el alfa. Con los ítems estandarizados, todo se calcula con la matriz de correlación, así que el alfa es igual al alfa estandarizado. Con los datos recodificados de abajo da un alfa de 0.889, el mismo alfa estandarizado, y un alfa sin P2 de 0.893, marcado como el único ítem cuya eliminación lo subiría.

## Ejemplo

Una planta de ensamble prueba nuevas instrucciones de trabajo visuales en una celda. Ocho operadores califican cinco afirmaciones de 1 (totalmente en desacuerdo) a 5 (totalmente de acuerdo):

- P1: Las instrucciones son fáciles de seguir.
- P2: Las imágenes muestran el nivel de detalle correcto.
- P3: Encuentro rápido el paso que necesito.
- P4: Confío en que las instrucciones están actualizadas.
- P5: Seguido tengo que preguntarle a alguien qué significa un paso.

| Operador | P1 | P2 | P3 | P4 | P5 |
| --- | --- | --- | --- | --- | --- |
| 1 | 4 | 3 | 5 | 4 | 3 |
| 2 | 3 | 3 | 2 | 2 | 3 |
| 3 | 5 | 4 | 4 | 5 | 2 |
| 4 | 2 | 3 | 3 | 2 | 4 |
| 5 | 4 | 5 | 4 | 3 | 3 |
| 6 | 5 | 4 | 5 | 4 | 1 |
| 7 | 2 | 2 | 3 | 3 | 4 |
| 8 | 3 | 4 | 4 | 5 | 2 |

**Primera pasada, tal como se capturó:** alfa = 0.335. Las correlaciones ítem-total corregidas muestran por qué:

```chart
{"type": "bar", "title": "Correlación ítem-total corregida antes de recodificar P5", "categories": ["P1", "P2", "P3", "P4", "P5"], "values": [0.62, 0.476, 0.731, 0.538, -0.821], "yLabel": "Correlación con los demás ítems"}
```

P5 se correlaciona −0.82 con el resto, y el alfa sin ella sería 0.845. P5 no es un mal ítem: está **redactada al revés**. Estar de acuerdo con ella es mala señal, así que hay que recodificarla antes de sumar: nueva puntuación = 6 − puntuación anterior (1 pasa a 5, 2 pasa a 4, y así).

**Segunda pasada, con P5 recodificada** (P5 queda 3, 3, 4, 2, 3, 5, 2, 4):

- Varianzas de los ítems: 1.429, 0.857, 1.071, 1.429 y 1.071, que suman 5.857.
- Puntuaciones totales por operador: 19, 13, 22, 12, 19, 23, 12, 20, con varianza 20.286.

```formula
α = 5/4 · (1 − 5.857 / 20.286) = 1.25 × 0.7113 = 0.889
```

| Ítem | Media | DE | r ítem-total corregida | Alfa si se elimina |
| --- | --- | --- | --- | --- |
| P1 | 3.50 | 1.195 | 0.828 | 0.841 |
| P2 | 3.50 | 0.926 | 0.595 | 0.893 |
| P3 | 3.75 | 1.035 | 0.729 | 0.866 |
| P4 | 3.50 | 1.195 | 0.700 | 0.874 |
| P5 (recodificada) | 3.25 | 1.035 | 0.821 | 0.845 |

Ahora la escala es consistente (α = 0.889). P2 es el ítem más débil: quitarlo apenas subiría el alfa a 0.893, una ganancia despreciable, y cubre otro aspecto (el detalle de las imágenes), así que el equipo lo conserva. Con solo ocho personas, estos números son aproximados; la planta repetirá el análisis cuando la encuesta cubra todas las celdas.

## Cómo interpretar los resultados

### En palabras sencillas

Al principio las preguntas no jalaban juntas, con una congruencia de apenas 0.34. La culpable era la pregunta 5, redactada al revés: estar de acuerdo con ella es mala señal. Una vez invertidas sus respuestas, para que un 1 cuente como 5 y así sucesivamente, la congruencia subió a 0.89, holgadamente arriba del umbral usual de 0.7 para comparar grupos. La pregunta 2 es la que encaja menos, pero quitarla apenas ayudaría y cubre su propio tema, así que se queda. Con solo ocho operadores, toma estos números como aproximados, y repite la revisión cuando la encuesta abarque a más gente.

### Los detalles

- **Reglas prácticas comunes:** un alfa de 0.7 o más suele aceptarse para comparar grupos, y de 0.8 o más para decisiones sobre personas. Tómalas como convenciones, no como leyes.
- **Un alfa muy alto (más de unos 0.95)** suele indicar ítems casi duplicados: podrías hacer menos preguntas.
- **Lee primero una correlación ítem-total negativa como un problema de calificación.** Los ítems redactados al revés son la causa usual. Una correlación apenas menor que 0 es otra cosa: los ítems que nada tienen que ver con el resto caen ahí por azar, así que StatLab lee un ítem como calificado al revés solo cuando su correlación es −0.2 o menor y está al menos 2/√n por debajo de 0, y si no, dice que no sigue a los demás.
- **El alfa no prueba que haya una sola dimensión.** Una escala larga puede alcanzar un alfa alto midiendo dos cosas relacionadas; revísalo con análisis factorial.

## Errores comunes

- **Olvidar invertir la calificación.** Como muestra el ejemplo, un solo ítem sin invertir puede bajar el alfa de 0.89 a 0.34.
- **Quitar ítems solo para subir el alfa.** Cada eliminación estrecha lo que cubre la escala; quita un ítem solo si su contenido también está fuera de lugar.
- **Confiar en el alfa de muestras diminutas.** Con menos de unas 30 personas, el alfa puede cambiar mucho de una muestra a otra.
- **Usar el alfa para la concordancia entre evaluadores.** Para ver si los inspectores coinciden en las mismas piezas, usa el [análisis de concordancia de atributos](learn:attribute-agreement-analysis) o un estudio del sistema de medición.

## Preguntas frecuentes

### ¿Puede el alfa de Cronbach ser negativo?

Sí. Un alfa negativo significa que los ítems, en promedio, se correlacionan negativamente, lo que casi siempre indica que algunos ítems necesitan calificación invertida o que los ítems no miden una sola cosa.

### ¿Más ítems significan un alfa más alto?

Con la misma correlación promedio, sí. Una escala de 20 ítems con correlaciones débiles puede mostrar un alfa más alto que una de 4 ítems con correlaciones fuertes, así que compara escalas de longitud parecida.

### ¿Qué diferencia hay entre el alfa y el alfa estandarizado?

El alfa usa las varianzas originales de los ítems; el alfa estandarizado usa la matriz de correlación, como si cada ítem tuviera varianza 1. Son parecidos cuando los ítems tienen dispersiones similares. Aquí la correlación promedio entre ítems después de recodificar es 0.616, lo que da un alfa estandarizado de 0.889, igual al alfa original con tres decimales.

### ¿El alfa es lo mismo que la confiabilidad?

Bajo ciertos supuestos, el alfa es una cota inferior de la confiabilidad, y es la estimación más común de la consistencia interna. Otras medidas, como la correlación test-retest, evalúan la estabilidad en el tiempo.
