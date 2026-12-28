---
title: Árbol de decisión: cómo funcionan las divisiones y la poda
description: Cómo elige un árbol de decisión sus divisiones con la impureza de Gini, por qué necesita poda y cómo leerlo, con un ejemplo de sellado que puedes seguir a mano.
slug: arbol-de-decision
category: predictive
tools: stat.predictive.decision-tree
related: random-forest, gradient-boosting, automated-model-comparison, binary-logistic-regression, regression-analysis
updated: 2026-12-28
---

Un **árbol de decisión** predice un resultado haciendo una secuencia de preguntas de sí o no sobre las entradas, como "¿la temperatura de sellado es de 167 °C o menos?". Cada respuesta lleva a otra pregunta o a una hoja, que da la predicción: la clase más común para un resultado pasa/no pasa, o el promedio para uno medido. Los árboles son fáciles de leer y encuentran interacciones y umbrales sin que nadie les diga dónde buscar. Un solo árbol también es inestable, y por eso el [bosque aleatorio](learn:random-forest) y la [potenciación del gradiente](learn:gradient-boosting) combinan muchos.

## En palabras sencillas

Un árbol de decisión funciona como el juego de las veinte preguntas. Para predecir si una bolsa tendrá fuga, hace una pregunta de sí o no sobre los ajustes, como "¿la temperatura de sellado es de 167 °C o menos?", luego otra pregunta según la respuesta, hasta llegar a un final con su predicción. La computadora elige cada pregunta para que los grupos que forma queden lo más puros posible, todas las fugas de un lado y todas las aprobadas del otro. El resultado se lee como una lista corta de reglas sencillas.

## Cuándo usarlo

- Tienes registros de proceso con muchas entradas candidatas y quieres reglas legibles, como "las fugas ocurren cuando la temperatura es baja o el tiempo de sellado es corto".
- El resultado es una clase (pasa/no pasa, tipo de defecto) o una medición, y las entradas mezclan números y categorías.
- Sospechas umbrales e interacciones que un modelo de línea recta no vería.
- Quieres un primer vistazo a qué entradas importan antes de planear un experimento diseñado.

Es una mala elección cuando necesitas predicciones suaves, tamaños de efecto precisos o resultados de unas cuantas decenas de filas que deban sostenerse con exactitud.

## Cómo funciona

**Elegir una división.** Para cada entrada y cada umbral entre dos valores observados consecutivos, el árbol divide las filas en dos grupos y mide qué tan mezclado queda cada grupo. Para un resultado de clase, la medida usual es la impureza de Gini; para un resultado medido, la suma de errores al cuadrado alrededor de la media de cada grupo.

```formula
Gini de un nodo = 1 − Σ pₖ²        (dos clases: 2p(1 − p))
Impureza después de dividir = (n_I · G_I + n_D · G_D) / n
```

Gana la división con la menor impureza después de dividir. Un nodo puro (todo de una clase) tiene Gini 0; un nodo 50/50 tiene Gini 0.5.

**Crecimiento.** La misma búsqueda se repite dentro de cada grupo nuevo hasta que se cumple una regla de paro: una profundidad máxima, un número mínimo de filas por hoja o que ninguna división mejore lo suficiente la impureza.

**Poda.** Un árbol que crece hasta que cada hoja es pura ajusta perfecto los datos de entrenamiento y mal los datos nuevos. La poda por costo-complejidad equilibra error contra tamaño:

```formula
Costo(T) = R(T) + α · (número de hojas)
```

R(T) es el error de entrenamiento. Para cada α, el mejor árbol es el de menor costo; α = 0 conserva el árbol completo y un α grande deja solo la raíz. α se elige por validación cruzada, como en la [comparación automática de modelos](learn:automated-model-comparison).

**Elegir el tamaño.** Las filas se reparten en diez partes. Por turnos se aparta una, se crece y poda un árbol con las otras nueve, y ese árbol predice la parte que nunca vio. Sumados, esos errores dicen cómo le va a un árbol de cada tamaño con filas que no conoce. El tamaño de menor error suele ganar por poco, así que el consejo habitual (Breiman, Friedman, Olshen y Stone, *Classification and Regression Trees*, 1984) es la **regla de un error estándar**: tomar el árbol más pequeño cuyo error esté a no más de un error estándar del menor.

**Juzgar el árbol.** Las filas que eligieron el tamaño no pueden además juzgar el árbol con justicia: el menor de varios errores es en parte suerte. Por eso StatLab repite todo el trabajo para cada parte. Con esa parte apartada, hace crecer el árbol y elige su tamaño con las demás, por los mismos diez turnos entre ellas, y solo entonces deja que la parte juzgue. De ahí sale la exactitud que da, y también la comparación que importa: las mismas filas con una sola respuesta para todas. El árbol cuenta como mejor que esa respuesta simple solo cuando su ganancia, promediada entre las filas, pasa del doble de su error estándar. Con columnas que no dicen nada, eso ocurrió como mucho en 4 de cada 100 conjuntos simulados de cada tipo; si no llega, StatLab dice que el azar podría explicar las reglas.

**Valores faltantes.** Una fila a la que le falta el valor por el que se pregunta tiene que ir hacia algún lado. StatLab aprende hacia cuál: en cada pregunta prueba enviar las filas sin dato a uno y otro lado y se queda con el mejor, y "¿hay dato?" es una pregunta por sí misma.

## Cómo hacerlo en StatLab

Pon una fila por pieza, lote o prueba, con el resultado en una columna y todo lo que se sabe de ella en otras. Elige **Estadísticas › Análisis predictivo › Árbol de decisión** y luego:

- la **Respuesta**: una columna de texto es una clase y una de números una medición, salvo que marques **Estos números nombran clases** (para 0 y 1, o códigos de defecto);
- los **Predictores continuos** y los **Predictores categóricos**, hasta 50 en total. Con 10 partes, las filas por los predictores pueden llegar a unas 350,000, como 35,000 filas de 10 predictores (1,250,000 con 5 partes, y nunca más de 100,000 filas);
- para clases, **Qué tan común es cada clase**: como en estas filas, todas por igual (con lo que fallar en una clase rara cuenta tanto como en una común), o probabilidades tuyas. Entonces una hoja puede responder con una clase que solo unas pocas de sus filas eran, así que lee las cuentas junto a cada regla: cuántas de las filas así eran qué;
- **Cómo juzgar el árbol**: por turnos, con 10 partes salvo que lo cambies, o con una parte de las filas apartada, mientras las demás eligen el tamaño por turnos. Si varias filas vienen del mismo lote, indica su columna en **Filas que van juntas**, o las filas de un lote responderán unas por otras;
- el **Tamaño del árbol**: el menor a no más de un error estándar del mejor, el de menor error, o como máximo un número de hojas que tú das.

Una fila con sus predictores pero sin respuesta se predice, con un aviso cuando un predictor queda fuera de lo que el árbol ha visto.

StatLab imprime el árbol mismo, la regla de cada hoja con sus filas, la exactitud con filas que no había visto junto a la de responder siempre lo más común y a la de las filas propias, cuánto sobresale la ganancia del azar, la tabla de clases verdaderas contra predichas y la curva ROC (o R², el error típico y una gráfica del ajuste contra los valores reales), el error de cada tamaño y la importancia de cada predictor.

Tres cosas que conviene saber al comparar con otro software. Valores faltantes: el software de calidad habitual suele usar *divisiones sustitutas*, en las que una segunda entrada ocupa el lugar de la que falta, así que los árboles pueden diferir de los de StatLab cuando hay huecos. Tamaño: un árbol elegido por el menor error y no por la regla de un error estándar suele ser más grande. Azar: las partes se reparten al azar, así que dos programas, o dos semillas, pueden discrepar en el error más o menos en su error estándar, y a veces en el tamaño.

## Ejemplo

Una línea de empaque hace bolsas termoselladas. Los registros de 20 bolsas dan la temperatura de sellado, el tiempo de sellado y el resultado de una prueba de fugas.

| Temp. (°C) | Tiempo (s) | Resultado | Temp. (°C) | Tiempo (s) | Resultado |
| --- | --- | --- | --- | --- | --- |
| 158 | 0.8 | Fuga | 175 | 0.5 | Fuga |
| 161 | 0.6 | Fuga | 176 | 0.9 | Pasa |
| 163 | 0.9 | Fuga | 178 | 0.6 | Pasa |
| 164 | 0.7 | Fuga | 179 | 0.4 | Fuga |
| 166 | 0.8 | Fuga | 181 | 0.5 | Pasa |
| 168 | 0.9 | Pasa | 182 | 0.7 | Pasa |
| 169 | 0.6 | Fuga | 184 | 0.5 | Fuga |
| 171 | 0.8 | Pasa | 185 | 0.9 | Pasa |
| 172 | 0.4 | Fuga | 187 | 0.6 | Pasa |
| 174 | 0.7 | Pasa | 189 | 0.8 | Pasa |

**Raíz.** 10 fugas en 20 bolsas: Gini = 2 × 0.5 × 0.5 = 0.5.

**Primera división.** Al revisar los 19 umbrales de temperatura, el mejor es 167 °C: las 5 bolsas por debajo tienen fuga todas (Gini 0) y las 15 por arriba tienen 5 fugas (Gini 2 × ⅓ × ⅔ = 0.444). La impureza después de dividir es 15/20 × 0.444 = 0.333. La mejor división por tiempo en esta etapa, 0.55 s, solo llega a 0.44, así que la temperatura va primero.

```chart
{"type": "lines", "title": "Impureza de Gini después de dividir por temperatura de sellado", "x": ["159.5", "162", "163.5", "165", "167", "168.5", "170", "171.5", "173", "174.5", "175.5", "177", "178.5", "180", "181.5", "183", "184.5", "186", "188"], "series": [{"name": "Impureza después de dividir", "y": [0.4737, 0.4444, 0.4118, 0.375, 0.3333, 0.4048, 0.3626, 0.4167, 0.3737, 0.42, 0.3737, 0.4167, 0.4505, 0.4048, 0.44, 0.4688, 0.4118, 0.4444, 0.4737]}], "xLabel": "Umbral de temperatura (°C)", "yLabel": "Gini ponderado"}
```

**Segunda división.** Dentro de las 15 bolsas por arriba de 167 °C, la mejor división es el tiempo en 0.55 s: 5 bolsas con 4 fugas y 10 con 1 fuga, una impureza de 0.227 contra 0.444 antes. La mejor división por temperatura en esta rama solo llega a 0.389.

El árbol queda así:

- Temperatura ≤ 167 °C → fuga (5 de 5 tuvieron fuga)
- Temperatura > 167 °C y tiempo ≤ 0.55 s → fuga (4 de 5)
- Temperatura > 167 °C y tiempo > 0.55 s → pasa (9 de 10 pasaron)

Clasifica mal 2 de las 20 bolsas: una que pasó con 181 °C y 0.5 s, y una que tuvo fuga con 169 °C y 0.6 s.

**Poda.** El error de entrenamiento es 10/20 = 0.50 con la raíz sola, 5/20 = 0.25 con el árbol de una división y 2/20 = 0.10 con el árbol de tres hojas. El árbol de tres hojas tiene el menor costo mientras α < (0.25 − 0.10)/1 = 0.15; arriba de eso gana el árbol de una división, y arriba de 0.25 la raíz sola. Con datos reales, elige α por validación cruzada y no a ojo.

**Lo que imprime StatLab.** Si le pides como máximo 3 hojas, StatLab dibuja este mismo árbol, con 2 de las 20 bolsas equivocadas, 10%. Juzgado en diez turnos con las bolsas que cada árbol no había visto (semilla 1), se equivoca en 7 de 20, 35%, contra 50% de responder siempre lo mismo: esa es la cifra que hay que creer. Aun así, la ganancia de 15.0 puntos tiene un error estándar de 10.9, así que StatLab dice que el azar podría explicarla. Si lo dejas elegir el tamaño, StatLab se queda en la primera pregunta, cuyo error en la tabla de tamaños, 40%, está a no más de un error estándar (10.7 puntos) del 35%. Pero cuando también el tamaño se elige sin las bolsas que lo juzgan, los árboles se equivocan en 11 de 20, no mejor que adivinar, y StatLab lo dice antes que nada. Las reglas bien pueden ser ciertas; veinte bolsas no alcanzan para mostrarlo.

## Cómo interpretar los resultados

### En palabras sencillas

Sigue el árbol desde arriba. Las bolsas selladas a 167 °C o menos tuvieron fuga todas, 5 de 5. Arriba de eso, decide el tiempo que las mordazas permanecen cerradas: con 0.55 segundos o menos, 4 de 5 tuvieron fuga; con más tiempo, 9 de 10 pasaron. Así que la regla es mantener la temperatura arriba de 167 °C y el tiempo de cierre arriba de 0.55 segundos. Fíjate en que el tiempo de cierre solo importa cuando la temperatura ya es suficiente: el efecto de un ajuste depende del otro, y el árbol lo encontró solo. Cada final tiene apenas unas cuantas bolsas, y con bolsas que no había visto el árbol le ganó a una simple adivinanza por no más de lo que permite el azar. Así que toma la regla como una idea para probar en una prueba planeada, no como una razón para cambiar la línea.

### Los detalles

- **Sigue un camino desde arriba.** Cada hoja es una regla: aquí, mantener la temperatura arriba de 167 °C y el tiempo arriba de 0.55 s.
- **El árbol encontró una interacción.** El tiempo solo importa una vez que la temperatura es suficiente. Un árbol lo muestra sin que nadie agregue un término de interacción.
- **Mira los conteos de cada hoja.** "4 de 5" es evidencia mucho más débil que "9 de 10", y ambas son chicas.
- **Cree en el error con filas apartadas.** 10% con sus propias bolsas, 35% con bolsas que no había visto, y una ganancia de 15.0 ± 10.9 puntos sobre adivinar: menos del doble de su error estándar.
- **Los umbrales son puntos medios.** 167 °C quiere decir "en algún lugar entre 166 y 168 °C, donde no hay datos".

## Errores comunes

- **Creer reglas halladas en el ruido.** Un árbol encuentra reglas en cualquier tabla, hasta en una de números al azar. Mira primero si le gana a la respuesta simple, con filas que no había visto, por más que el azar.
- **Dejar crecer un árbol profundo sin poda.** Con 20 filas un árbol puede clasificar bien cada bolsa y aun así predecir mal las bolsas nuevas.
- **Leer el árbol como causa y efecto.** Con registros de proceso, una entrada que sigue a la causa real (como la velocidad de línea que cambia junto con la temperatura) puede ocupar su lugar en el árbol. Confírmalo con un experimento diseñado.
- **Juzgar el árbol por su exactitud de entrenamiento.** Usa validación cruzada o un conjunto reservado.
- **Usar la exactitud con defectos raros.** Con 1% de defectos, un árbol que predice "pasa" para todo tiene 99% de exactitud y no sirve. Revisa cuántos defectos atrapa, que StatLab dice junto a lo que acertaría responder siempre "pasa".

## Preguntas frecuentes

### ¿Gini o entropía?

Casi siempre dan el mismo árbol o uno muy parecido. La entropía es −Σ pₖ log pₖ. Ambas premian divisiones que hacen más puros los nodos aunque la clase mayoritaria no cambie, cosa que la simple tasa de error de clasificación no hace.

### ¿En qué se distingue un árbol de regresión?

Solo en la impureza y en el valor de la hoja: divide para reducir la suma de errores al cuadrado, y cada hoja predice la media de sus filas.

### ¿Por qué cambió mi árbol al agregar unas cuantas filas?

Los árboles son inestables: si dos divisiones casi empatan, unas cuantas filas deciden cuál gana, y todo lo que está debajo cambia. Promediar muchos árboles lo corrige, a costa de la facilidad de lectura.

### ¿Qué pasa con las filas con valores faltantes?

Se usan. Cada pregunta envía las filas a las que les falta su valor hacia el lado que resulta mejor para ellas, y una fila nueva con el mismo hueco sigue el mismo camino. Solo queda fuera del crecimiento una fila sin respuesta, o sin ningún predictor.

### ¿La entrada más importante es la causa?

No por sí sola. La importancia suma cuánto ordenaron estas filas las preguntas de una entrada. Favorece a las entradas con muchos valores distintos, y dos entradas que se mueven juntas se la reparten por suerte. Tómala como una lista de lo que conviene probar primero.

### ¿Un árbol puede usar entradas categóricas?

Sí. Una división manda algunas categorías a la izquierda y el resto a la derecha, como "proveedor A o C" contra "proveedor B".
