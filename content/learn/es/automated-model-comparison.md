---
title: Comparación automática de modelos con validación cruzada
description: Cómo comparar con justicia regresión, árboles, bosques y potenciación con validación cruzada de k partes y R² de prueba, y cómo elegir el modelo a usar.
slug: comparacion-automatica-de-modelos
category: predictive
tools: stat.predictive.model-comparison
related: gradient-boosting, random-forest, decision-tree, regression-analysis, best-subsets
updated: 2026-12-28
---

La **comparación automática de modelos** ajusta varios modelos candidatos a los mismos datos y los ordena según qué tan bien predicen filas con las que no se ajustaron, normalmente con validación cruzada de k partes. Te protege de elegir el modelo que solo memoriza los datos, y muestra si un modelo complejo de verdad le gana a uno sencillo por lo suficiente para que valga la pena. La decisión final sigue siendo tuya: la exactitud es un criterio, y el uso que tendrá el modelo es otro.

## En palabras sencillas

Cuando varios tipos de modelo podrían predecir lo mismo, ¿en cuál confiar? Un modelo puede verse excelente solo porque memorizó los datos con los que se construyó, como un estudiante que memorizó el examen del año pasado y reprueba uno nuevo. La comparación automática de modelos prueba cada modelo con datos que no ha visto: esconde una parte de los datos, construye el modelo con el resto, revisa sus predicciones en la parte escondida y repite hasta que cada parte se escondió una vez. Gana el modelo que mejor predice los datos escondidos, y tú decides si su ventaja vale su complejidad.

## Cuándo usarla

- Quieres predecir una respuesta con datos de proceso y no sabes qué tipo de modelo le queda.
- Necesitas evidencia de que un modelo de aprendizaje automático justifica su complejidad frente a una ecuación de [regresión](learn:regression-analysis).
- Tienes que reportar qué tan exacto será un modelo de predicción con piezas nuevas.

## Cómo funciona

**Validación cruzada de k partes.** Divide las filas al azar en k partes (pliegues), normalmente 5 o 10. Para cada parte, ajusta el modelo con las otras k − 1 y predice la parte reservada. Cada fila termina con exactamente una predicción hecha por un modelo que nunca la vio.

```formula
ŷ₍₋ₖ₎ᵢ = predicción para la fila i del modelo ajustado sin su parte k
R² de prueba = 1 − Σ (yᵢ − ŷ₍₋ₖ₎ᵢ)² / Σ (yᵢ − ȳ)²
RMSE = √( Σ (yᵢ − ŷ₍₋ₖ₎ᵢ)² / n )
```

Tres reglas hacen justa la comparación:

- **Las mismas partes para todos los modelos.** Así las diferencias vienen de los modelos y no de la suerte de la división, y puedes comparar parte por parte.
- **Todo lo que aprende de los datos ocurre dentro de las partes.** Eso incluye elegir términos, el número de árboles o la profundidad. Ajustar con todos los datos y luego validar filtra información y favorece al modelo. Ajustar dentro de las filas de aprendizaje de cada parte se llama validación cruzada anidada.
- **Las filas que van juntas se quedan juntas.** Las mediciones repetidas de una pieza, o las piezas consecutivas de una corrida, van a la misma parte; si el proceso deriva, valida con datos posteriores.

Para un resultado pasa/no pasa, usa la pérdida logarítmica o la fracción de defectos atrapados con una tasa de falsas alarmas aceptable, no la exactitud simple.

**¿La diferencia es real?** Cada fila apartada compara los modelos en pares: dᵢ es lo que pierde un modelo en la fila i menos lo que pierde el otro. Con d̄ su media, s² su varianza y n filas, una prueba t pareada pregunta si d̄ es más que azar:

```formula
t = d̄ / √( (1 + K/(K − 1)) · s²/n )        con n − 1 grados de libertad
```

El factor 1 + K/(K − 1) es el margen de Nadeau y Bengio (2003) para modelos que aprendieron de casi las mismas filas. Una prueba t pareada común lo omite y declara un ganador demasiadas veces: en nuestras simulaciones de regresiones igual de buenas halló una diferencia hasta en 11.6% de los conjuntos de datos al nivel de 5%, contra 1% como máximo con la corrección. Cuando las filas vienen en grupos, como las piezas de una colada, comparten su suerte, así que StatLab suma las diferencias dentro de cada grupo y cuenta grupos en vez de filas.

La misma prueba suele hacerse solo con las medias de las K partes. Eso le deja apenas K − 1 grados de libertad: con 150 filas en 3 partes distinguió un modelo el doble de bueno que otro en 33% de nuestros conjuntos simulados, y la prueba con las filas, en 99%.

## Cómo hacerlo en StatLab

**Estadísticas › Análisis predictivo › Comparación automática de modelos…** pide la columna que se predice (una medición, o de 2 a 10 clases) y hasta 50 predictores, en números o en categorías. Salvo que desmarques alguno, compara regresión con el efecto propio de cada predictor, con la interacción de cada par, y también con los cuadrados (regresión logística para clases); un [árbol de decisión](learn:decision-tree); un [bosque aleatorio](learn:random-forest); y [potenciación del gradiente](learn:gradient-boosting). Suponer, la media o la proporción de cada clase, siempre participa.

- **Las partes** son 10, las mismas para todos los modelos. Si varias filas vienen de una misma pieza, lote o día, nombra esa columna en **Filas que van juntas**.
- **Los ajustes se eligen adentro.** El tamaño del árbol y el número de árboles potenciados se eligen de nuevo con las filas de aprendizaje de cada parte. Lo demás son los ajustes usuales de cada comando, así que un modelo que afines a mano puede acertar más que su cifra de aquí.
- **La sugerencia** es el modelo más sencillo que supera a suponer y que la prueba de arriba, ajustada por preguntar sobre varios modelos (método de Holm), no distingue del mejor. El mejor según los números siempre aparece a su lado. Si nada supera a suponer, StatLab lo dice primero y no sugiere ninguno.
- **La pérdida logarítmica tiene un límite,** pues un modelo que da probabilidad 0 a lo que pasó perdería sin fin. Una probabilidad menor que 1/(2n) cuenta como 1/(2n), igual para todos los modelos. Cuando ese límite actúa, StatLab dice en cuántas filas y cuál es la pérdida sin él, y un modelo que aventaja a suponer solo gracias al límite no lo supera.
- **Una categoría que solo tiene una parte,** como un proveedor con un único lote, deja a una regresión que aprendió sin esa parte sin respuesta para ella. Sus pocas filas entonces no juzgan a ningún modelo, StatLab las nombra, y todos los modelos se comparan con las mismas filas restantes. Si son más de la décima parte de las filas, las regresiones se listan con el motivo.
- **Las filas que repiten exactamente todos los predictores** suelen venir de un mismo lote. StatLab pregunta si es así, pues un modelo que ya vio una de ellas casi ha visto las demás.

Da la exactitud de cada modelo en sus propias filas y en filas apartadas, un punto por cada parte, las pruebas, las predicciones del modelo sugerido contra lo que pasó (para clases, una tabla de aciertos y errores y la curva ROC), las predicciones de las filas con la respuesta vacía, y qué comando abrir después y con qué ajustes.

## Ejemplo

Una celda de fundición a presión hace carcasas de aluminio para bombas. Los registros dan la porosidad (%) de 400 de ellas, 40 coladas de 10, y siete entradas: presión con que se aprieta, temperatura del metal, temperatura del molde, velocidad del pistón, espera, humedad y la cavidad del molde. Están en **Ayuda › Ejemplos › ¿Qué piezas tendrán fuga?**, los mismos datos del artículo de [bosque aleatorio](learn:random-forest), así que puedes seguir los pasos. El termopar del molde falló en dos coladas, y una regresión necesita todas las entradas, así que todos los modelos se comparan con las otras 380 carcasas, con las coladas completas en 10 partes (semilla 1):

| Modelo | R² en sus propias filas | R² de VC | RMSE de VC (puntos) | RMSE por parte |
| --- | --- | --- | --- | --- |
| Suponer el promedio | 0.000 | −0.007 | 0.760 | 0.67 a 0.82 |
| Regresión | 0.393 | 0.359 | 0.606 | 0.45 a 0.71 |
| Regresión con pares | 0.505 | 0.354 | 0.609 | 0.50 a 0.76 |
| Regresión con pares y curvas | 0.680 | 0.558 | 0.503 | 0.35 a 0.58 |
| Árbol de decisión, 5 hojas | 0.893 | 0.887 | 0.255 | 0.19 a 0.29 |
| Bosque aleatorio, 300 árboles | 0.918 | 0.812 | 0.329 | 0.21 a 0.41 |
| Potenciación del gradiente, 49 árboles | 0.942 | 0.898 | 0.242 | 0.15 a 0.28 |

```chart
{"type": "boxplot", "title": "RMSE en cada una de las 10 partes, modelo por modelo", "groups": [{"name": "Suponer", "values": [0.767, 0.675, 0.819, 0.801, 0.791, 0.734, 0.758, 0.742, 0.666, 0.82]}, {"name": "Regresión", "values": [0.644, 0.529, 0.707, 0.692, 0.647, 0.612, 0.505, 0.632, 0.454, 0.539]}, {"name": "Con pares", "values": [0.572, 0.6, 0.761, 0.626, 0.621, 0.649, 0.495, 0.657, 0.499, 0.505]}, {"name": "Y curvas", "values": [0.482, 0.521, 0.576, 0.557, 0.56, 0.528, 0.371, 0.576, 0.346, 0.383]}, {"name": "Árbol", "values": [0.285, 0.239, 0.269, 0.286, 0.252, 0.263, 0.227, 0.246, 0.188, 0.265]}, {"name": "Bosque", "values": [0.325, 0.318, 0.414, 0.352, 0.326, 0.356, 0.252, 0.358, 0.206, 0.3]}, {"name": "Potenciación", "values": [0.26, 0.227, 0.282, 0.255, 0.228, 0.268, 0.222, 0.247, 0.152, 0.232]}], "yLabel": "RMSE de la porosidad (puntos)"}
```

**Sus propias filas habrían engañado.** Agregar todos los pares a la regresión sube el R² en sus propias filas de 0.393 a 0.505, y sin embargo no predice mejor las coladas nuevas: 0.354 contra 0.359. El bosque parece mejor que el árbol en sus propias filas (0.918 contra 0.893) y es peor en las nuevas (0.812 contra 0.887).

**La potenciación queda adelante, pero no por lo suficiente para estar seguro.** Su RMSE es 0.242 puntos contra 0.255 del árbol, y acierta más en 7 de las 10 partes. La prueba corregida, con las 38 coladas, da t = 1.19 y p = 0.241: una ventaja así podría ser la suerte de estas coladas. El bosque y las tres regresiones son peores en las 10 partes, con valores p ajustados menores que 0.001.

**Por eso StatLab sugiere el árbol.** Sus 5 hojas se pueden leer, pegar junto a la máquina y revisar. Los datos son simulados, así que se conoce la verdad: la porosidad salta 1.7 puntos por debajo de cierta presión y 1.3 por encima de cierta velocidad del pistón, en dos de las cuatro cavidades. Son escalones, que un árbol encuentra y una regresión solo puede difuminar en pendientes. Lo que queda, la dispersión de carcasa a carcasa (0.2) y de colada a colada (0.12), es de unos 0.23 puntos en total, así que ninguno de los dos modelos deja mucho por ganar.

**Un bosque con sus ajustes usuales no es cualquier bosque.** Prueba 2 entradas en cada división; el artículo de [bosque aleatorio](learn:random-forest) muestra que probar 5 da mucho mejor resultado con estos registros. Si un modelo se va a usar solo por su exactitud, afina los finalistas en sus propios comandos.

## Cómo interpretar los resultados

### En palabras sencillas

Seis tipos de modelo aprendieron a predecir qué tan porosa saldrá una carcasa, y cada uno se examinó con coladas que nunca había visto. Suponer siempre el promedio falla por unos 0.76 puntos. Las fórmulas fallan por 0.5 a 0.6, un esquema de unas pocas preguntas de sí o no por cerca de 0.25, y el modelo más elaborado por cerca de 0.24. Ese último paso es tan pequeño que repartir las coladas de otra forma podría borrarlo. Así que quédate con el esquema de preguntas: cualquiera en la planta puede seguirlo y casi no pierde nada. Antes de confiar en él, revísalo con las siguientes coladas, y recuerda que predice los poros; no demuestra qué los causa.

### Los detalles

- **Ordena por el puntaje de validación cruzada, nunca por el de las propias filas del modelo.** La brecha entre ambos muestra cuánto sobreajusta un modelo.
- **Compara con suponer.** Un R² de VC de 0 o menos significa no ser mejor que el promedio para cada pieza.
- **"No se distingue" no es "igual de bueno".** Con pocas filas o pocos grupos la prueba pasa por alto diferencias reales. Aquí p = 0.241 deja abierto que la potenciación sea un poco mejor; dice que estos registros no lo resuelven.
- **La prueba habla de los modelos que aprendieron de estas filas.** Dos tipos de modelo igual de buenos en promedio, sobre todo los árboles, aún pueden distinguirse cuando uno de ellos aprendió mejor aquí. Eso dice cuál usar ahora, no qué tipo es mejor en general.
- **El puntaje del ganador lo favorece.** Se eligió por ser el mejor, y parte de ser el mejor es suerte. StatLab da también el puntaje de su propia sugerencia, hecha de nuevo sin cada parte con la misma regla. Aquí esa regla eligió el árbol todas las veces, así que el puntaje es el del árbol, 0.255.
- **El mejor puntaje no es toda la decisión.** También cuentan qué tan explicable es, cómo se comporta fuera de los datos y lo que cuesta mantener el modelo.

## Errores comunes

- **Elegir entradas o ajustes con todos los datos y después hacer validación cruzada.** Haz cada paso que use datos dentro de las partes.
- **Usar divisiones al azar distintas para cada modelo.** Parte de la diferencia es entonces solo la división.
- **Repartir mediciones repetidas de la misma pieza entre partes.** El modelo "predice" piezas que ya vio.
- **Declarar un ganador por una diferencia pequeña.** En el ejemplo el mejor modelo aventaja por 0.013 puntos de RMSE, y 38 coladas no resuelven si eso es más que suerte.

## Preguntas frecuentes

### ¿En cuántas partes divido las filas?

5 o 10 es lo usual: cada modelo aprende entonces del 80% o el 90% de las filas, cerca de lo que tendrá el final. Con conjuntos de datos chicos, corre la comparación otra vez con otras semillas: si la sugerencia cambia con la división, las filas no resuelven la pregunta.

### ¿El R² de prueba puede ser negativo?

Sí. Es negativo cuando el modelo predice las filas nuevas peor que su media, señal de un sobreajuste grave o de un modelo descompuesto.

### ¿Todavía necesito un conjunto de prueba aparte?

Si comparaste muchos modelos y ajustes, el mejor puntaje de validación cruzada es un poco optimista. La validación cruzada anidada o un conjunto de prueba final sin tocar da el número honesto; el puntaje que StatLab da de la propia elección es de la primera clase.

### ¿Qué modelo se usa para predecir después de la comparación?

El tipo de modelo elegido, ajustado de nuevo con todos los datos y los ajustes elegidos. Los modelos de cada parte solo existen para medir la exactitud. Así predice StatLab las filas con la respuesta vacía, con el modelo que sugiere y con el mejor.
