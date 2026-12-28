---
title: Potenciación del gradiente: tasa de aprendizaje y árboles
description: Cómo la potenciación del gradiente suma árboles chicos uno a uno para corregir errores previos, y cómo se relacionan la tasa de aprendizaje y los árboles.
slug: potenciacion-del-gradiente
category: predictive
tools: stat.predictive.gradient-boosting
related: decision-tree, random-forest, automated-model-comparison, regression-analysis, binary-logistic-regression
updated: 2026-12-28
---

La **potenciación del gradiente** (gradient boosting) construye una predicción como la suma de muchos [árboles de decisión](learn:decision-tree) chicos, cada uno ajustado a los errores que dejaron todos los árboles anteriores. Una tasa de aprendizaje reduce el aporte de cada árbol para que el modelo mejore en pasos chicos, y el número de árboles se elige donde el error en datos reservados deja de bajar. Bien ajustada, suele estar entre los métodos más exactos para datos de proceso en tabla; mal ajustada, memoriza los datos de entrenamiento.

## En palabras sencillas

Este método hace una predicción sumando muchos árboles de decisión pequeños, que son diagramas de preguntas de sí o no, cada uno construido para corregir los errores que dejaron los anteriores. Es como un equipo de editores, cada uno corrigiendo lo que se les pasó a los anteriores, con cada corrección pequeña para que nadie se exceda. Si paras muy pronto quedan errores; si sigues demasiado, empieza a memorizar las peculiaridades de los datos con los que aprendió en lugar del patrón real. Por eso el número de árboles se elige con filas apartadas del aprendizaje, y otras filas apartadas dicen qué tan buenas son de verdad las predicciones.

## Cuándo usarla

- Necesitas la mejor predicción posible a partir de datos de proceso, por ejemplo para predecir un resultado de laboratorio con mediciones en línea antes de que el laboratorio lo reporte.
- Los efectos son no lineales e incluyen interacciones.
- Tienes al menos unos cientos de filas, o suficientes para hacer validación cruzada.
- Ya probaste un modelo más sencillo y quieres saber cuánta exactitud queda sobre la mesa. Consulta la [comparación automática de modelos](learn:automated-model-comparison).

No es la herramienta para encontrar causas. Para eso, cambia los ajustes a propósito en un [experimento diseñado](learn:doe-explained).

## Cómo funciona

```formula
F₀(x) = ȳ
Para m = 1, 2, …, M:
    rᵢ = yᵢ − Fₘ₋₁(xᵢ)                (residuos actuales)
    ajusta un árbol chico hₘ a los residuos rᵢ
    Fₘ(x) = Fₘ₋₁(x) + η · hₘ(x)
```

Con pérdida de error cuadrático, los residuos son el gradiente negativo de la pérdida respecto a las predicciones, de ahí el nombre del método. Para un resultado pasa/no pasa la misma idea usa la pérdida logarítmica: cada árbol ajusta su gradiente, y la salida del modelo es un logaritmo de momios. Con tres o más clases hay un árbol por clase en cada ronda.

Estos ajustes controlan el modelo:

- **Tasa de aprendizaje η** (contracción), normalmente de 0.01 a 0.3. Los pasos chicos necesitan más árboles pero suelen generalizar un poco mejor.
- **Número de árboles M.** Con muy pocos el modelo se queda corto; con demasiados empieza a ajustar ruido. Se elige con paro temprano: sigue el error en filas reservadas y quédate con el número de árboles donde es menor.
- **Profundidad del árbol.** Un árbol de profundidad d puede representar interacciones de hasta d entradas. Profundidades de 2 a 4 son lo típico.
- **Tamaño mínimo de hoja** y una parte aleatoria de las filas para cada árbol (la potenciación estocástica de Friedman, 2002); ambos frenan el sobreajuste.

## Cómo hacerlo en StatLab

**Estadísticas › Análisis predictivo › Potenciación del gradiente…** pide la columna que se predice (una medición, o de 2 a 10 clases) y hasta 50 predictores, en números o en categorías. Lo demás tiene valores habituales: como máximo 300 árboles, una tasa de aprendizaje de 0.1, árboles de 3 preguntas de profundidad, al menos 5 filas por hoja y la mitad de las filas, al azar, para cada árbol.

- **Cómo juzgar el modelo.** Hasta 2,000 filas StatLab hace validación cruzada en 5 partes; con más, aparta el 30% de las filas. Si varias filas vienen de la misma pieza, lote o día, indica esa columna en **Filas que van juntas**, para que queden del mismo lado.
- **Cuántos árboles.** Se conserva el número con menor error en filas apartadas. La exactitud que da StatLab no usa las filas que eligieron el número: en la validación cruzada, el número de árboles de cada parte se elige solo con las demás.
- **Filas por predecir.** Escribe los predictores de una fila nueva debajo de los datos y deja vacía su respuesta.

Muestra la exactitud en filas apartadas junto a la de la respuesta simple (la media, o la proporción de cada clase), el error según el número de árboles, cuánto importa cada predictor de dos maneras, la predicción media a lo largo de los más importantes, si el par más fuerte actúa junto, las filas en que más falla y las predicciones.

## Ejemplo

Una línea sella bolsas con calor, y la resistencia al despegado del sello (N) se mide en 60 bolsas con distintas temperaturas de sellado (°C), tiempos de contacto (s) y presiones (bar). Los datos son simulados, con un ruido de desviación estándar 0.8 N. Cada grupo de cuatro números es una bolsa: temperatura, tiempo, presión y resistencia, leídos por renglón.

```
187 1.2 2.0 13.0    155 1.4 3.0 20.3    173 0.8 2.5 19.0    154 1.0 4.0 10.3    160 1.4 3.5 20.9
157 0.8 3.0 6.7     146 0.8 3.0 3.4     158 1.4 3.0 18.6    133 1.0 4.0 5.4     136 1.0 2.0 4.0
145 1.2 3.0 7.3     162 1.0 3.5 17.7    153 1.4 3.0 19.2    182 1.2 4.0 16.7    164 0.6 4.0 6.5
144 0.6 4.0 4.0     159 1.0 3.0 14.7    174 1.4 4.0 20.4    139 0.6 2.0 3.2     169 1.2 3.5 20.5
181 1.2 2.5 17.7    150 1.2 2.5 11.9    130 1.4 3.5 2.5     185 0.6 3.5 14.8    137 1.0 4.0 6.1
152 1.4 2.5 18.3    186 0.8 4.0 13.0    168 0.6 4.0 10.2    147 1.0 2.5 4.5     149 0.6 2.0 3.6
184 0.8 3.5 14.7    166 1.4 4.0 20.4    134 1.2 3.0 3.9     151 1.4 2.0 19.1    159 1.4 2.0 19.7
131 1.4 2.5 4.0     141 0.8 3.5 3.8     176 1.0 2.5 18.2    172 1.2 2.0 20.0    179 0.8 3.5 16.4
177 1.4 3.5 17.6    188 0.6 2.0 14.1    156 1.4 3.0 19.7    178 1.2 2.5 18.0    163 0.8 3.0 12.4
132 1.2 2.0 3.8     171 1.0 3.5 19.6    142 1.4 2.5 12.3    140 1.4 3.0 10.0    165 0.8 3.0 13.3
135 1.0 3.5 4.7     138 0.8 2.0 3.5     161 1.2 2.5 18.7    170 1.2 3.5 19.2    175 1.4 3.5 19.2
148 1.4 2.5 18.9    183 1.4 2.0 14.6    143 1.4 3.5 13.3    167 1.4 3.0 18.3    180 0.6 3.5 16.1
```

Debajo se agregan dos filas sin resistencia, para predecirlas: 165 °C, 1.0 s y 3.0 bar; y 195 °C, 1.4 s y 2.0 bar.

**Un paso a mano.** La predicción inicial es la media, F₀ = 13.03 N. Ajusta un árbol de una sola pregunta a los residuos de las 60 bolsas: divide la temperatura entre 147 y 148 °C. Las 18 bolsas a 147 °C o menos tienen un residuo promedio de −7.49 N y las otras 42, de +3.21 N. Con η = 0.1, sus predicciones pasan a 13.03 − 0.75 = 12.28 N y 13.03 + 0.32 = 13.35 N. El siguiente árbol ajusta lo que todavía queda.

**Tasa de aprendizaje y número de árboles.** El RMSE con validación cruzada (N), con los ajustes habituales de StatLab y cuatro tasas de aprendizaje:

| Tasa de aprendizaje | 10 árboles | 50 árboles | 100 árboles | 200 árboles | 300 árboles | Mejor (árboles) |
| --- | --- | --- | --- | --- | --- | --- |
| 0.05 | 4.86 | 3.18 | 2.96 | 2.91 | 2.79 | 2.79 (300) |
| 0.1 | 4.00 | 2.87 | 2.76 | 2.74 | 2.67 | 2.66 (240) |
| 0.5 | 3.13 | 3.12 | 2.98 | 3.02 | 2.98 | 2.93 (123) |
| 1.0 | 4.13 | 4.26 | 4.06 | 3.97 | 3.92 | 3.57 (25) |

```chart
{"type": "lines", "title": "Error con validación cruzada según el número de árboles, para cuatro tasas de aprendizaje", "x": ["0", "5", "10", "25", "50", "75", "100", "150", "200", "250", "300"], "series": [{"name": "η = 0.05", "y": [6.363, 5.456, 4.862, 3.855, 3.185, 2.996, 2.955, 2.921, 2.909, 2.841, 2.792]}, {"name": "η = 0.1", "y": [6.363, 4.797, 3.995, 3.156, 2.866, 2.831, 2.764, 2.733, 2.736, 2.678, 2.669]}, {"name": "η = 0.5", "y": [6.363, 3.247, 3.126, 3.097, 3.118, 3.052, 2.982, 2.977, 3.023, 2.978, 2.977]}, {"name": "η = 1.0", "y": [6.363, 4.076, 4.134, 3.569, 4.256, 4.115, 4.063, 4.003, 3.966, 3.887, 3.92]}], "xLabel": "Número de árboles", "yLabel": "RMSE (N)"}
```

Con η = 0.1 el error baja rápido a 2.87 N con 50 árboles y luego despacio hasta su mínimo, 2.66 N, con 240 árboles. Mientras tanto, el error en las filas de las que aprende sigue bajando, a 1.81 N con 50 árboles, 0.88 N con 240 y 0.75 N con 300: la brecha que crece es el modelo aprendiéndose estas bolsas de memoria. η = 0.05 no había terminado con 300 árboles, y los pasos completos (η = 1) nunca se acercan.

**Exactitud.** Juzgado con filas que no eligieron ni los árboles ni su número, el RMSE es 2.72 N (R² 80.97%, MAE 1.97 N), frente a 6.36 N de predecir siempre la media. En sus propias filas es 0.70 N, lo que no dice nada de bolsas nuevas.

**Qué importa.** La temperatura es lo más importante (100%), luego el tiempo (28.8%) y la presión (6.6%). Barajar la temperatura sube el RMSE en filas reservadas de 2.72 a 7.73 N, y barajar el tiempo, a 5.29 N. Barajar la presión lo deja en 2.65 N, no peor que antes: el 6.6% de la presión es ruido que ajustaron los árboles. La temperatura y el tiempo actúan juntos: el 7.6% de su efecto conjunto no es de ninguna por separado (H²), y los árboles de una sola pregunta, que solo pueden sumar efectos, fallan más en bolsas reservadas (RMSE de 3.22 N aun con hasta 900 de ellos, p = 0.003). En la gráfica un tiempo largo alcanza la resistencia completa a menor temperatura.

**Predicciones.** De la bolsa a 165 °C se esperan 16.4 N. La de 195 °C recibe 14.4 N, con un aviso: ninguna bolsa se selló a más de 188 °C, y el modelo repite lo que aprendió en el borde.

## Cómo interpretar los resultados

### En palabras sencillas

Probado con bolsas de las que no había aprendido, el pronóstico falla por alrededor de 2.7 N en una bolsa típica, frente a unos 6.4 N si a cada bolsa se le pronosticara simplemente el promedio, así que ayuda bastante. Después de unas 240 rondas de correcciones pequeñas, añadir más dejó de ayudar. La temperatura es lo que más importa y después el tiempo, y lo que hace una depende del otro; la presión no hace una diferencia que estos datos muestren. Los saltos de la gráfica de temperatura son donde estas 60 bolsas se dividían mejor, no límites exactos del proceso, y nada de esto dice qué pasaría si se cambiara la temperatura: para eso hace falta un ensayo.

### Los detalles

- **Lee la curva de las filas reservadas, no la de entrenamiento.** El error de entrenamiento siempre baja; el de las filas reservadas tiene un mínimo.
- **Un mínimo plano es buena señal.** Significa que el resultado no depende del número exacto de árboles.
- **Compara con la respuesta simple y con modelos más sencillos.** Aquí el RMSE bajó de 6.36 a 2.72 N. El ruido es de 0.8 N, así que queda bastante: con 60 bolsas, los escalones son un retrato burdo de una curva suave y empinada.
- **Fíate del error al barajar más que de la importancia relativa.** La importancia de las divisiones se cuenta en las filas de las que aprende, así que hasta un predictor inútil recibe algo; barajar se juzga en filas reservadas. StatLab dice que la subida es más que ruido cuando una prueba t unilateral, ajustada por preguntar sobre cada predictor (método de Holm), da p menor que 0.025; cuando solo lo da la p sin ajustar, dice quizá.
- **Una parte de H² no demuestra por sí sola que dos entradas actúen juntas.** Los árboles sacan algo de ella de efectos que solo se suman: en nuestras simulaciones de datos así H² pasó del 5% hasta en 77% de los conjuntos. Por eso StatLab prueba el par más fuerte contra árboles que solo pueden sumar, y esa prueba lo afirmó sin razón en 1% como máximo.
- **Con pocos datos la respuesta se mueve.** Con la semilla 2 en lugar de 1, los mismos ajustes dan un RMSE de 3.18 N.

## Qué hace StatLab y cómo se compara

StatLab sigue los algoritmos de Friedman (2001): mínimos cuadrados para un número y, para clases, la pérdida logarítmica con un paso de Newton en cada hoja. En qué difiere del software de calidad habitual y de otros programas:

- La pérdida para un número es el error cuadrático. No se ofrecen las pérdidas absoluta ni de Huber, que resisten los valores atípicos.
- La mitad de las filas, sorteadas sin reemplazo, para cada árbol es el valor habitual; Friedman (2002) la halló la mejor o casi en la mayoría de los casos, y más útil en muestras pequeñas. Con una parte de 1 se usan todas.
- En una hoja de una sola clase la pérdida logarítmica no tiene un mejor paso finito, así que StatLab mantiene cada paso dentro de ±4 antes de la tasa de aprendizaje.
- Una probabilidad de casi 0 para lo que luego pasó haría enorme la pérdida logarítmica, así que al juzgar una probabilidad menor que 1/(2n) cuenta como 1/(2n). StatLab dice en cuántas filas actúa ese límite y da la pérdida sin él, y no dice que un modelo supere a la respuesta simple si la aventaja solo gracias al límite.
- Las filas de un mismo lote comparten su suerte, así que con una columna de grupos todas las pruebas cuentan lotes, no filas.
- Un valor faltante se envía, en cada pregunta, al lado que mejor ajusta, así que las filas con huecos se usan.
- La exactitud es anidada, como se describe arriba. Los programas que dan el menor error de validación cruzada tal cual dan un número menor y más optimista: aquí 2.66 N en lugar de 2.72 N.

Los ajustes y los sorteos cambian de un programa a otro, así que espera números parecidos, no iguales, con los mismos datos.

Las fuentes son Friedman, «Greedy function approximation: a gradient boosting machine», Annals of Statistics 29 (2001), y «Stochastic gradient boosting», Computational Statistics & Data Analysis 38 (2002); Friedman y Popescu, «Predictive learning via rule ensembles», Annals of Applied Statistics 2 (2008), para cuánto actúan juntos los pares; y Hastie, Tibshirani y Friedman, The Elements of Statistical Learning, 2.ª ed. (2009), capítulo 10, para una exposición completa.

## Errores comunes

- **Sin paro temprano.** Más árboles siempre ajustan mejor las filas de las que aprenden y, a partir de cierto punto, peor las nuevas.
- **Reportar el error de los datos usados para elegir el número de árboles.** El mínimo de una curva es algo optimista. Aparta un conjunto de prueba, o anida la elección dentro de la validación cruzada, como hace StatLab.
- **Divisiones al azar de datos ordenados en el tiempo o repetidos.** Si el proceso deriva, valida con datos posteriores; si las piezas se midieron varias veces, deja todas las mediciones de una pieza del mismo lado.
- **Confiar en predicciones fuera de los datos.** Como cualquier modelo de árboles, la potenciación predice valores planos más allá del rango que vio.
- **Leer la importancia como causa.** Un predictor puede hacer las veces de otro que se mueve con él.

## Preguntas frecuentes

### ¿En qué se distingue la potenciación de un bosque aleatorio?

Un [bosque aleatorio](learn:random-forest) hace crecer árboles profundos por separado y los promedia, lo que sobre todo reduce la varianza y necesita pocos ajustes. La potenciación hace crecer árboles poco profundos en secuencia, cada uno corrigiendo al anterior, lo que sobre todo reduce el sesgo. Cuál predice mejor depende de los datos, así que compáralos con las mismas filas reservadas.

### ¿Con qué tasa de aprendizaje empiezo?

De 0.05 a 0.1 es un comienzo común. Bájala si puedes permitirte más árboles, y deja que el paro temprano elija cuántos.

### ¿Qué tan profundos deben ser los árboles?

Empieza con profundidad 2 o 3. En el ejemplo, la profundidad 1, donde los predictores solo se suman, da un RMSE de 3.39 N, la 2 da 2.97 N y la 3 da 2.72 N. Auméntala solo si mejora el error en filas reservadas; los árboles más profundos sobreajustan antes.

### ¿La potenciación del gradiente sirve para resultados pasa/no pasa?

Sí. Con la pérdida logarítmica, el modelo predice el logaritmo de momios de fallar, que se convierte en una probabilidad. Júzgalo por la pérdida logarítmica o por cuántas fallas detecta, no por el simple porcentaje de aciertos. Cuando las fallas son raras, StatLab puede contar todas las clases por igual.
