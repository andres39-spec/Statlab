---
title: Bosque aleatorio: bagging, muestreo de variables y error OOB
description: Cómo un bosque aleatorio promedia árboles hechos con muestras bootstrap y subconjuntos de entradas, cómo funciona el error OOB y cómo leer la importancia.
slug: bosque-aleatorio
category: predictive
tools: stat.predictive.random-forest
related: decision-tree, gradient-boosting, automated-model-comparison, regression-analysis, bootstrap-one-sample
updated: 2026-12-28
---

Un **bosque aleatorio** es una colección de [árboles de decisión](learn:decision-tree), cada uno construido con una muestra bootstrap de las filas y obligado a elegir cada división entre solo un subconjunto aleatorio de las entradas. El bosque predice promediando los árboles: sus medias para un resultado medido, y para una clase sus fracciones de cada clase, de las que gana la mayor. Promediar cancela casi toda la inestabilidad de un solo árbol, y las filas que cada árbol no vio dan una estimación integrada del error de predicción, llamada error fuera de la bolsa (OOB, por sus siglas en inglés).

## En palabras sencillas

Un solo árbol de decisión, una cadena de preguntas de sí o no que lleva a una predicción, puede cambiar mucho si los datos cambian un poco. Un bosque aleatorio hace crecer cientos de árboles, cada uno con una selección un poco distinta de las filas y con unas cuantas entradas al azar para elegir en cada pregunta, y promedia sus respuestas, así como la adivinanza promedio de una multitud le gana a la mayoría de las adivinanzas sueltas. Las filas que cada árbol nunca vio dan una revisión honesta de qué tan bien predice.

## Cuándo usarlo

- Tienes datos de proceso en tabla con varias o muchas entradas y quieres buenas predicciones con poco ajuste.
- Las relaciones pueden ser no lineales, con umbrales e interacciones que no puedes especificar de antemano.
- Quieres ordenar las entradas por cuánto ayudan a predecir, como guía de cuáles merecen un experimento diseñado.
- Tienes al menos unos cientos de filas. Con unas cuantas decenas, un modelo de regresión o un solo árbol chico es más fácil de creer.

## Cómo funciona

1. **Bootstrap.** Saca n filas con reemplazo de las n filas de datos. Algunas filas aparecen dos o más veces; cerca de 37% no aparece.
2. **Construye un árbol con muestreo de variables.** En cada división, elige la mejor división entre solo m entradas tomadas al azar, no entre las p. Los árboles crecen profundos y se detienen en un tamaño mínimo de hoja chico.
3. **Repite y promedia.** Construye B árboles así. La predicción del bosque es su promedio; para una clase, es la clase con la mayor fracción promedio. (La primera descripción de Breiman, en "Random forests", Machine Learning 45, 2001, deja en cambio que cada árbol dé un voto, lo que dice menos sobre qué tan seguro está el bosque.)

```formula
Predicción(x) = (1/B) Σ árbolᵦ(x)
Fracción de filas fuera de una muestra bootstrap = (1 − 1/n)ⁿ ≈ e⁻¹ ≈ 0.368
Var(promedio de B árboles) = ρσ² + (1 − ρ)σ² / B
```

La última línea explica el diseño. σ² es la varianza de la predicción de un árbol y ρ la correlación entre árboles. Más árboles solo reducen el segundo término; el primero se queda. El muestreo de variables baja ρ: cuando las entradas fuertes no siempre están disponibles, los árboles toman formas distintas y sus errores se cancelan mejor. Valores iniciales comunes son m ≈ p/3 para un resultado medido y m ≈ √p para una clase.

**Error fuera de la bolsa (OOB).** Para cada fila, promedia las predicciones de solo los árboles cuya muestra bootstrap dejó fuera esa fila, y compáralas con el valor real. Se comporta como una validación cruzada sin volver a ajustar.

**Importancia por permutación.** Para cada árbol, revuelve una entrada entre sus filas fuera de la bolsa y vuelve a predecirlas. Si el bosque se apoya en la entrada, su error fuera de la bolsa crece mucho; si no, se queda donde estaba, salvo por el azar. Ese azar se puede medir, así que una entrada cuya importancia está a menos de unos dos errores estándar de 0 no se ha distinguido del ruido. Y con muchas entradas, alguna pasa esa marca por suerte: con una docena que no dicen nada, hasta un tercio de los bosques simulados tuvo una que lo hizo. Por eso StatLab las pesa todas juntas (el método de Holm sobre pruebas t de una cola, por debajo de 0.025), con lo que fueron como mucho 9 de cada 100, y marca con "quizá" la que solo pasa por su cuenta.

**Importancia por impureza.** Suma cuánto ordenaron las preguntas de una entrada las filas con las que crecieron los árboles. Sale gratis, pero nunca es 0, ni siquiera para ruido puro, y favorece a las entradas con muchos valores distintos.

**Dependencia parcial.** Pon una entrada en el mismo valor en todas las filas, promedia las predicciones del bosque y repite a lo largo de su rango: la curva muestra la forma del efecto que halló el bosque.

## Cómo hacerlo en StatLab

Pon una fila por pieza, lote o prueba, con el resultado en una columna y todo lo que se sabe de ella en las demás. Elige **Estadísticas › Análisis predictivo › Bosque aleatorio** y luego:

- la **Respuesta**: una columna de texto es una clase, una de números una medición, salvo que marques **Estos números nombran clases**;
- los **Predictores continuos** y los **Predictores categóricos**, hasta 200 en total. Filas, árboles y predictores comparten un límite: con 10 predictores, 300 árboles admiten unas 36,000 filas, y 100 árboles el máximo que puede haber, 100,000;
- **Cómo juzgar el bosque**: con las filas fuera de la bolsa (recomendado), por turnos o con una parte de las filas apartada. Si varias filas vienen del mismo lote, indica su columna en **Filas que van juntas**: cada árbol sortea entonces lotes completos, y ninguna fila la juzga un árbol que conoce su lote;
- el número de árboles, m y la hoja más pequeña, o déjalos vacíos para usar los habituales: 300 árboles, m = p/3 y hojas de 5 filas para una medición, m = √p y hojas de 1 para una clase;
- para clases, **Qué cuenta igual**: cada fila, o cada clase, para que una rara no quede ignorada. Lo segundo necesita hojas más grandes para servir, de cerca de una vigésima parte de las filas: en simulaciones de un defecto raro con 400 filas atrapó el 4% con hojas de una sola fila, menos que el 7% de un bosque que cuenta igual cada fila, y el 45% con hojas de 20, a cambio de más falsas alarmas. Lo que da entonces el bosque es una puntuación para ordenar filas, no una probabilidad, y StatLab la llama así.

Una fila con sus predictores pero sin respuesta se predice, con el 90% central de las respuestas de los árboles al lado. Ese rango dice cuánto difieren los árboles entre sí. No es un intervalo de predicción: una pieza nueva también varía por su cuenta, así que mucho más del 10% de las piezas nuevas cae fuera.

StatLab muestra la exactitud fuera de la bolsa junto a la de las propias filas del bosque, la de un árbol solo y la de dar siempre la respuesta más común o el promedio, el error según se agregan árboles, la importancia de cada entrada y si se distingue del azar, la dependencia de las principales, el ajuste contra los valores reales (o la tabla de clases verdaderas contra predichas y la curva ROC) y los errores más grandes.

Al comparar con otro software, espera pequeñas diferencias por el azar, pues cada programa hace sus propios sorteos, y estas por el método. El software de calidad habitual prueba √p entradas también para un resultado medido, y deja de dividir los grupos chicos en vez de fijar una hoja mínima; para una clase deja votar a los árboles; y calcula la importancia por permutación con el error cuadrático medio, árbol por árbol, mientras que StatLab revuelve en cada árbol, promedia de nuevo el bosque entero y da la caída de su R². Una entrada que otros árboles compensan pierde menos así, de modo que el orden también puede cambiar. En StatLab, una pieza que sale dos veces en una muestra cuenta como dos para la hoja más pequeña; algunos programas la cuentan una vez, lo que hace más grandes sus hojas.

## Ejemplo

Una celda de fundición a presión hace carcasas de aluminio para bombas. Los registros de 400 de ellas, 40 coladas de 10, dan la porosidad (%) y siete entradas: presión con que se aprieta, temperatura del metal, temperatura del molde, velocidad del pistón, espera, humedad y la cavidad del molde (de la A a la D). Están en **Ayuda › Ejemplos › ¿Qué piezas tendrán fuga?**, así que puedes seguir los pasos. La porosidad promedia 1.45% con una desviación estándar de 0.75%. Los datos son simulados, así que la verdad se conoce: una presión por debajo de 62 MPa agrega 1.7 puntos de porosidad; por encima, un pistón más rápido que 3.4 m/s agrega 1.3 puntos, pero solo en las cavidades B y D; la temperatura del metal y la espera agregan un poco; la temperatura del molde y la humedad, nada.

Un bosque de 300 árboles con los ajustes habituales, 2 entradas probadas en cada división y al menos 5 carcasas por hoja, con las coladas sorteadas completas (semilla 1), da un **RMSE OOB de 0.312 puntos y un R² OOB de 0.828**. Sus árboles, cada uno juzgado solo con sus propias filas fuera de la bolsa, apenas llegan a 0.521 puntos. En promedio, 36.7% de las filas quedó fuera de la bolsa en cada árbol, como dice la teoría.

```chart
{"type": "lines", "title": "Error fuera de la bolsa contra número de árboles, porosidad de 400 carcasas", "x": ["9", "15", "30", "51", "75", "99", "150", "201", "249", "300"], "series": [{"name": "2 entradas por división", "y": [0.3744, 0.3437, 0.3335, 0.3306, 0.3231, 0.3203, 0.3245, 0.3173, 0.3152, 0.3121]}, {"name": "Las 7 entradas por división (bagging)", "y": [0.266, 0.2562, 0.2483, 0.2479, 0.2453, 0.2442, 0.2434, 0.2425, 0.2423, 0.2421]}], "xLabel": "Número de árboles", "yLabel": "RMSE OOB (%)"}
```

El error cae rápido y luego se aplana: de 99 árboles a 300 gana menos de 0.01 puntos. El número de entradas por división importa más:

| Entradas por división (m) | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RMSE OOB (puntos) | 0.445 | 0.312 | 0.270 | 0.246 | 0.240 | 0.240 | 0.242 |

Aquí tres entradas llevan casi toda la señal, así que con m = 1 o 2 muchas divisiones se ven forzadas a usar entradas débiles. Desde m = 5 el error ya es tan bajo como puede ser, y el bagging simple (m = 7) queda muy cerca. Con m = 5 el R² OOB es 0.898. Un [árbol de decisión](learn:decision-tree) de solo 5 hojas, juzgado con coladas completas que no había visto, llega a 0.878: cuando unas cuantas reglas tajantes explican los datos, un solo árbol queda cerca, y se puede leer.

La importancia por permutación (cuántos puntos de R², de 100, se pierden al revolver la entrada, con m = 2):

```chart
{"type": "bar", "title": "Importancia por permutación de cada entrada", "categories": ["Presión", "Velocidad", "Cavidad", "Metal", "Espera", "Molde", "Humedad"], "values": [60.0, 19.7, 14.1, 2.3, 1.3, -0.1, -0.5], "yLabel": "Caída del R² OOB (puntos)"}
```

Las primeras cinco se distinguen del azar, aun pesando las siete juntas, y son justo las cinco que importan en la simulación. La temperatura del molde y la humedad salen un pelo por debajo de 0: revolverlas no empeoró el bosque, así que nada dice que importen.

## Cómo interpretar los resultados

### En palabras sencillas

El bosque predice qué tan porosa saldrá una carcasa, y con carcasas que sus árboles nunca habían visto suele fallar por unos 0.31 puntos. Dar siempre el promedio fallaría por unos 0.75, y uno solo de sus árboles por 0.52, así que el grupo lo hace mucho mejor que sus integrantes. Más de 300 árboles casi no ayudarían; dejar que cada pregunta elija entre 5 de los 7 registros sí, y baja el fallo a 0.24. Los registros que más ayudan son, en orden, la presión, la velocidad del pistón y la cavidad. La humedad, a la que culpaban en la planta, no ayuda más de lo que ayudaría la suerte. Ese orden dice qué ayuda a predecir, no qué causa los poros: prueba a propósito la presión y la velocidad, altas y bajas, antes de cambiar la línea.

### Los detalles

- **El error OOB es el número honesto.** Con sus propias filas este bosque tiene un R² de 0.922, contra 0.828 fuera de la bolsa; el primero dice poco.
- **Una curva OOB plana quiere decir que hay suficientes árboles.** Más árboles cuestan tiempo, nunca exactitud.
- **La importancia habla de predicción, no de causa.** Dos entradas correlacionadas se reparten la importancia, y una entrada puede salir alta porque sigue a la causa real. Léela con su error estándar: los 2.3 puntos del metal tienen uno de 0.6, los −0.5 de la humedad uno de 0.3.
- **Para ver la forma de un efecto,** mira la dependencia parcial: la de la presión es un escalón entre 61 y 62 MPa, no una rampa.

## Errores comunes

- **Tratar mediciones repetidas como filas independientes.** Si cada pieza se midió tres veces, copias de la misma pieza caen dentro y fuera de la muestra bootstrap, y el error OOB se ve mucho mejor de lo que es. Promedia las repeticiones primero, o indica la columna de la pieza en **Filas que van juntas**. Lo mismo vale para las piezas de un mismo lote.
- **Extrapolar.** Un bosque predice un valor plano fuera del rango de los datos. StatLab marca esas filas.
- **Ajustar m y el tamaño de hoja con el error OOB y luego reportar ese mismo error.** Se vuelve un poco optimista; confírmalo con datos reservados.
- **Leer un vaivén como un pico.** Más allá de un escalón, la curva de un bosque oscila con las pocas filas que hay ahí. Busca una subida y una bajada que sean ambas grandes frente a la curva entera.
- **Confiar en la importancia por conteo de divisiones o por impureza con entradas mixtas.** Favorece a las entradas con muchos valores distintos. Prefiere la importancia por permutación.

## Preguntas frecuentes

### ¿Cuántos árboles necesito?

Los suficientes para que la curva OOB se aplane: aquí, unos 100. Usa unos cientos si el tiempo de cómputo es barato, lo que da valores de importancia más estables.

### ¿Un bosque aleatorio puede sobreajustar?

Agregar árboles no aumenta el error. Los árboles en sí pueden ajustar ruido, así que un tamaño de hoja muy chico con datos ruidosos puede perjudicar; un tamaño mínimo de hoja de unas 5 filas es un punto de partida común para un resultado medido.

### ¿Cuál es la diferencia entre bagging y un bosque aleatorio?

El bagging usa las p entradas en cada división (m = p). Un bosque aleatorio usa m < p para que los árboles se parezcan menos. Cuando pocas entradas llevan la señal, como en el ejemplo, el bagging puede salir mejor que el m habitual.

### ¿Puedo sacar reglas de un bosque?

No directamente; son cientos de árboles. Usa la importancia y las gráficas de dependencia parcial, o haz crecer un [árbol de decisión](learn:decision-tree) con los mismos datos y compara su error con el del bosque: si queda cerca, quédate con el árbol.
