---
title: Modelo lineal general (MLG): ANOVA desbalanceado con covariables
description: Cómo el modelo lineal general maneja diseños desbalanceados, varios factores y covariables, por qué importan las sumas de cuadrados ajustadas (tipo III).
slug: modelo-lineal-general
category: anova
tools: stat.anova.glm
related: one-way-anova, regression-analysis, mixed-effects-model, main-effects-plot, interaction-plot
updated: 2026-12-27
---

El **modelo lineal general (MLG)** es ANOVA y regresión en una sola herramienta. Ajusta por mínimos cuadrados una respuesta a cualquier mezcla de factores categóricos (proveedor, horno, turno), sus interacciones y covariables continuas (espesor, contenido, temperatura), y da pruebas correctas cuando los datos están desbalanceados: distinto número de observaciones por celda, que es como casi siempre se ven los datos reales de planta. Sus salidas clave son las sumas de cuadrados ajustadas y las medias ajustadas (de mínimos cuadrados).

## En palabras sencillas

Los datos reales de planta casi nunca están ordenados: algunos grupos tienen más resultados que otros, y una cantidad medida como el contenido de vidrio puede ser distinta entre grupos. El modelo lineal general compara grupos, como proveedores y hornos, tomando en cuenta esas cantidades medidas y los números desiguales. Sus promedios ajustados responden la pregunta justa: ¿qué daría cada grupo si todo lo demás fuera igual?

## Cuándo usarlo

- Tienes dos o más factores y los tamaños de celda son desiguales, porque se perdieron corridas o porque los datos vienen de registros de producción.
- Una variable continua que no controlaste, como el contenido de vidrio o la dureza de entrada, también afecta la respuesta, y quieres comparar los niveles del factor como si fuera igual para todos (análisis de covarianza).
- Quieres pruebas de los factores y comparaciones de niveles que no dependan del orden en que escribes los términos.

Para un solo factor con grupos de tamaño parecido, el [ANOVA de un factor](learn:one-way-anova) es más simple. Para factores cuyos niveles son una muestra aleatoria (lotes, operadores), consulta el [modelo de efectos mixtos](learn:mixed-effects-model). Con solo predictores continuos, usa el [análisis de regresión](learn:regression-analysis).

## Cómo funciona

Cada factor categórico con a niveles se convierte en a − 1 columnas codificadas (con codificación de efectos, las columnas suman cero entre niveles); las interacciones son productos de esas columnas; las covariables entran tal cual, por lo general centradas. El modelo es entonces una regresión múltiple. Para dos factores y una covariable x:

```formula
y = μ + αᵢ + βⱼ + γ·(x − x̄) + ε
```

La pregunta es cuánta variación acreditar a cada término. Cuando el diseño está desbalanceado o una covariable se correlaciona con los factores, los términos se traslapan y hay dos respuestas comunes:

- **SC secuenciales (tipo I)**: la reducción del error cuando se agrega el término, en el orden en que escribiste los términos. El primer término se lleva el crédito de todo lo que comparte con los siguientes, así que el resultado depende del orden.
- **SC ajustadas (tipo III)**: la reducción del error cuando el término se agrega al final, después de todos los demás:

```formula
SC_ajust(término) = SCE(modelo sin el término) − SCE(modelo completo)
```

Las SC ajustadas responden "¿importa este término, dado todo lo demás del modelo?" y no dependen del orden. Son la base habitual de las pruebas F. (Las SC tipo II, que ajustan cada término por todos los que no lo contienen, son iguales a las de tipo III cuando el modelo no tiene interacciones.)

Las **medias ajustadas**, también llamadas medias de mínimos cuadrados, son la media predicha por el modelo para cada nivel, con los demás factores promediados por igual y las covariables en su media. Son las medias que hay que comparar, no las crudas, que arrastran el desbalance. Las **comparaciones de Tukey** toman todos los pares de niveles de un factor; las **de Dunnett** toman cada nivel solo contra uno que tú nombras, el proveedor o el ajuste actual, y así encuentran una diferencia más chica con los mismos datos. El valor crítico de Dunnett es exacto cuando las correlaciones de las diferencias tienen estructura de producto, como pasa con tres niveles o menos, en un diseño balanceado y con un solo factor. Con cinco niveles o más y una covariable casi nunca la tienen, y entonces StatLab lo dice y deja la comparación a las de Tukey en vez de imprimir un valor p aproximado.

## Ejemplo

Una planta moldea soportes de compuesto para moldeo en lámina (SMC) comprado a tres proveedores y los cura en dos hornos. De tres semanas de pruebas de producción tiene 18 resultados de resistencia a la flexión (MPa), con el contenido de vidrio (%) de cada carga, que varía de lote a lote:

| Horno | Proveedor | Vidrio (%) | Resistencia | Horno | Proveedor | Vidrio (%) | Resistencia |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | A | 30.0 | 123.4 | 2 | A | 31.3 | 121.9 |
| 1 | A | 25.4 | 107.3 | 2 | A | 28.2 | 112.6 |
| 1 | A | 28.4 | 116.7 | 2 | B | 28.6 | 120.3 |
| 1 | A | 27.4 | 116.8 | 2 | B | 28.7 | 116.8 |
| 1 | B | 28.5 | 122.1 | 2 | B | 28.3 | 116.8 |
| 1 | B | 28.8 | 120.9 | 2 | B | 27.9 | 118.0 |
| 1 | C | 29.5 | 120.6 | 2 | C | 31.1 | 124.0 |
| 1 | C | 31.3 | 127.5 | 2 | C | 32.0 | 125.7 |
| 1 | C | 30.6 | 128.2 | 2 | C | 31.3 | 124.7 |

Las celdas están desbalanceadas (de 2 a 4 por horno y proveedor), y las cargas del proveedor C traen por casualidad más vidrio. Un primer modelo con la interacción horno × proveedor muestra que no es significativa (F = 0.61, p = 0.562), así que el ingeniero ajusta horno, proveedor y contenido de vidrio:

| Fuente | GL | SC sec. | SC ajust. | CM ajust. | F | P |
| --- | --- | --- | --- | --- | --- | --- |
| Horno | 1 | 0.41 | 49.51 | 49.51 | 19.27 | 0.001 |
| Proveedor | 2 | 239.54 | 41.47 | 20.73 | 8.07 | 0.005 |
| Contenido de vidrio | 1 | 202.20 | 202.20 | 202.20 | 78.70 | < 0.001 |
| Error | 13 | 33.40 | 33.40 | 2.569 | | |
| Total | 17 | 475.54 | | | | |

S = 1.603 MPa, R² = 92.98%, R² (ajustado) = 90.82%. El coeficiente del contenido de vidrio es 3.047 MPa por punto porcentual (EE 0.343).

El Modelo lineal general de StatLab (Estadísticas › ANOVA › Modelo lineal general) pone las covariables antes que los factores, así que sus sumas de cuadrados secuenciales le dan crédito primero al contenido de vidrio y difieren de la columna SC sec. de arriba; las sumas de cuadrados ajustadas, las pruebas F, los coeficientes y las medias ajustadas son las que se muestran aquí.

Medias crudas y ajustadas (al contenido medio de vidrio de 29.29%, con los hornos ponderados por igual):

| Nivel | N | Vidrio medio (%) | Media cruda | Media ajustada (EE) |
| --- | --- | --- | --- | --- |
| Proveedor A | 6 | 28.45 | 116.45 | 118.41 (0.71) |
| Proveedor B | 6 | 28.47 | 119.15 | 122.29 (0.75) |
| Proveedor C | 6 | 30.97 | 125.12 | 120.02 (0.87) |
| Horno 1 | 9 | 28.88 | 120.39 | 122.09 (0.57) |
| Horno 2 | 9 | 29.71 | 120.09 | 118.39 (0.57) |

```chart
{"type": "lines", "title": "Resistencia media cruda y ajustada por proveedor", "x": ["A", "B", "C"], "series": [{"name": "Media cruda", "y": [116.45, 119.15, 125.12]}, {"name": "Media ajustada", "y": [118.41, 122.29, 120.02]}], "xLabel": "Proveedor", "yLabel": "Resistencia a la flexión (MPa)"}
```

Con el proveedor A como control, el que se usa hoy, las comparaciones de Dunnett que da StatLab de las medias ajustadas (valor crítico 2.500 con 13 grados de libertad) son:

| Diferencia | Medias ajustadas | EE | Intervalo del 95% | T | p ajustado |
| --- | --- | --- | --- | --- | --- |
| B − A | 3.88 | 0.97 | 1.47 a 6.30 | 4.02 | 0.003 |
| C − A | 1.61 | 1.24 | −1.48 a 4.71 | 1.30 | 0.366 |

## Cómo interpretar los resultados

### En palabras sencillas

Mirar solo los promedios brutos engaña dos veces. El proveedor C parece el mejor, pero su material traía más vidrio, y con el vidrio igualado, el mejor es el proveedor B, luego C, luego A. Frente a A, el proveedor que se usa hoy, los datos dan buenas razones para concluir que el material de B es más resistente, entre 1.5 y 6.3 MPa; la ventaja de C sobre A es una que el puro azar podría dar con facilidad. Los dos hornos parecen iguales, pero el horno 2 recibió más del material fuerte de C, lo que escondía su debilidad: con proveedor y vidrio igualados, el horno 1 da piezas unos 3.7 MPa más resistentes, con solo cerca de 1 probabilidad en 1,000 de una diferencia así por puro azar. El contenido de vidrio es lo que más importa: cada punto porcentual adicional añade unos 3 MPa. Controlar el contenido de vidrio con el proveedor haría más que cambiar de proveedor, y el horno 2 merece una revisión.

### Los detalles

- **Las medias crudas engañan dos veces.** Por medias crudas, el proveedor C es el mejor por 6 MPa. Ajustado por su vidrio extra, que beneficiaría al material de cualquier proveedor, C queda detrás de B. La comparación de proveedores que le importa a la planta es B primero, luego C y luego A. Solo frente a A, con las comparaciones de Dunnett, los 3.88 MPa de B resaltan (p = 0.003) y los 1.61 MPa de C no (p = 0.366).
- **El efecto del horno estaba oculto.** Los dos hornos tienen casi la misma media cruda (120.39 y 120.09 MPa), y la SC secuencial del horno, escrito primero, es apenas 0.41. Ajustado por la mezcla de proveedores y el contenido de vidrio, el horno 1 da 3.7 MPa más (p = 0.001). El horno 2 recibió más material del proveedor C, que es resistente, y eso tapó su debilidad.
- **El orden solo importa para las SC secuenciales.** Escribir primero el proveedor cambia la SC secuencial del horno de 0.41 a 3.94; las SC ajustadas no cambian.
- **La covariable es el efecto más grande.** Cada punto adicional de vidrio agrega unos 3 MPa. Controlar el contenido de vidrio con el proveedor haría más que cambiar de proveedor.

## Errores comunes

- **Comparar medias crudas con datos desbalanceados.** Mezclan el efecto del factor con los efectos de lo que esté desbalanceado con él.
- **Leer las SC secuenciales como la importancia de un término.** Dependen del orden de los términos.
- **Ajustar por una covariable que causa el propio factor.** Si el horno cambiara el contenido de vidrio, ajustar por él quitaría parte del efecto del horno. Las covariables deben medirse antes del tratamiento o no verse afectadas por él.
- **Suponer sin revisar que la pendiente de la covariable es igual en todos los grupos.** Ajusta una vez la interacción factor × covariable; si es significativa, los grupos necesitan pendientes separadas.
- **Extrapolar medias ajustadas.** Ajustar al proveedor A a 31% de vidrio es arriesgado si A nunca entregó material arriba de 30%.

## Preguntas frecuentes

### ¿Qué diferencia hay entre las sumas de cuadrados tipo I y tipo III?

Las tipo I (secuenciales) acreditan a cada término lo que agrega en el orden escrito; las tipo III (ajustadas) le acreditan lo que agrega después de todos los demás. En diseños balanceados sin covariables son iguales; en otro caso, usa las tipo III para las pruebas.

### ¿Qué son las medias ajustadas o de mínimos cuadrados?

Las medias predichas por el modelo para cada nivel de un factor, con los demás factores promediados por igual y las covariables fijas en su media. Comparan los niveles en igualdad de condiciones.

### ¿El MLG es lo mismo que el ANCOVA?

El análisis de covarianza es un caso especial: un MLG con factores y una o más covariables. El MLG también cubre el ANOVA simple, los diseños desbalanceados y la regresión.

### ¿El MLG puede manejar factores aleatorios?

Solo de forma limitada. Para lotes, operadores o piezas que son muestras aleatorias, un [modelo de efectos mixtos](learn:mixed-effects-model) da pruebas correctas y componentes de varianza.
