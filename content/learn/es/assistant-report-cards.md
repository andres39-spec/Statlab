---
title: El Asistente y sus boletas de revisión
description: Cómo el Asistente de StatLab elige un análisis con preguntas de todos los días y qué revisa su boleta: cada revisión, su umbral y la razón.
slug: boletas-de-revision-del-asistente
category: quality-tools
tools: assistant.msa, assistant.capability, assistant.graphs, assistant.tests, assistant.regression, assistant.doe, assistant.control-charts
related: choosing-a-hypothesis-test, choosing-a-control-chart, how-many-samples, hypothesis-testing-explained
updated: 2026-12-25
---

El menú **Asistente** encuentra el análisis por ti. Te hace unas cuantas preguntas sobre lo que quieres saber y cómo se tomaron tus datos, sugiere uno de los análisis de StatLab con la razón por la que va bien, te ayuda a elegir las columnas y lo ejecuta. Junto al resultado pone una **boleta de revisión**: una lista de revisiones de los datos que hay detrás, cada una marcada Bien, Cuidado o Alto, con lo que se encontró, por qué importa y qué hacer.

## En palabras sencillas

Piensa en comprar un auto usado. El precio te da un número, pero un amigo cuidadoso primero le da una vuelta al auto: ¿están gastadas las llantas, arranca bien en frío, hay algo escondido bajo los tapetes? Un resultado de tus datos es el precio. La boleta de revisión es el amigo cuidadoso.

Empiezas en el menú Asistente y eliges lo que quieres hacer: comprobar un instrumento, ver si un proceso cumple sus límites, elegir una gráfica, comparar cosas, relacionar una cosa con otra, hacer un experimento o vigilar un proceso en el tiempo. Cada pregunta viene con palabras de todos los días, y cada respuesta dice qué significa. Donde la gente suele dudar hay una respuesta que dice que no estás seguro, con una forma segura de seguir. Puedes regresar en cualquier momento y cambiar una respuesta.

Después la boleta dice cuáles de sus revisiones salieron bien y cuáles no. Bien quiere decir que nada estorba. Cuidado quiere decir que puedes usar el resultado, pero que leas antes la nota. Alto quiere decir que no actúes con el resultado hasta atender la nota. Una revisión marcada sin revisar no se pudo hacer con estos datos, y la boleta dice por qué.

Un cuidado no prueba que algo esté mal. El puro azar hace saltar uno de vez en cuando, hasta con datos perfectos, así que mira tus datos donde la boleta señala antes de cambiar nada.

## Cuándo usarlo

- Sabes qué quieres averiguar, pero no qué análisis lo contesta.
- Tienes un resultado y quieres saber si los datos que hay detrás aguantan la decisión.
- Alguien va a revisar tu estudio y preguntará cuántas piezas mediste, en qué orden y si el proceso era estable.

Si ya sabes qué comando necesitas, ejecútalo desde el menú Estadísticas o Gráfica; nada en el Asistente se calcula de otra manera. Las guías para [elegir una prueba de hipótesis](learn:choosing-a-hypothesis-test) y para [elegir una gráfica de control](learn:choosing-a-control-chart) cubren el mismo terreno como una página que puedes leer.

## Cómo funciona

**Elegir.** Cada entrada del menú hace de dos a cuatro preguntas. El diálogo dice en qué pregunta vas y cuántas puede haber. Las respuestas llevan a un comando común de StatLab con algunos de sus ajustes ya elegidos, y el último paso ofrece las columnas que le sirven: columnas de números donde van números, columnas que nombran grupos donde van grupos. Lo que está mal en una elección, como texto donde hace falta una medición, la misma columna dos veces o muy pocos valores, se dice antes de que puedas ejecutarlo.

**Ejecutar.** El análisis se ejecuta igual que desde su propio diálogo, así que su resultado, su Mostrar código, su reporte y sus recálculos cuando cambian los datos son los de siempre. La boleta es un resultado aparte y también se vuelve a ejecutar con los datos.

**Las revisiones.** Una boleta no calcula nada de una manera nueva. Cada revisión ejecuta uno de los propios análisis de StatLab (una prueba de normalidad, una gráfica de control, un cálculo de potencia) con los mismos datos y compara lo que da con un umbral. Los umbrales son elección de StatLab, tomados de las reglas prácticas usuales donde hay una. Dos ideas los recorren:

- Una revisión que es una prueba de hipótesis pide cuidado con p < 0.01, no con 0.05, y lo reparte entre las pruebas que hace (Bonferroni). Una boleta hace cerca de media docena de revisiones a la vez, y una que advirtiera sobre datos buenos una de cada dos veces pronto se ignoraría.
- Se permiten puntos fuera de los límites de control: uno, y uno más por cada 50 puntos. Un proceso estable pone cerca de 1 punto de cada 370 fuera de los límites de 3 sigma, y algo más cuando los límites salen de los mismos pocos puntos.

### Comparaciones

| Revisión | Bien | Cuidado | Alto | Por qué ahí |
| --- | --- | --- | --- | --- |
| Datos suficientes, si das la diferencia que importa | Potencia de 80% o más, o se encontró una diferencia | Potencia de 50% a 80% | Potencia por debajo de 50% | 80% es la meta usual; por debajo de un volado, no encontrar nada casi no dice nada |
| Datos suficientes, si no das una diferencia | 10 valores por grupo | De 3 a 9 | 2 | Diez valores conocen una dispersión con un margen de entre un cuarto y la mitad |
| Datos suficientes, para una desviación estándar | 30 valores | De 10 a 29 | Menos de 10 | El margen de 95% es cerca de 1.96/√(2(n − 1)): 26% con 30, 46% con 10 |
| Datos suficientes, para una proporción, si no das una diferencia | 30 artículos por muestra | Menos | | Una proporción se conoce entonces con un margen de cerca de 18 puntos en el peor caso |
| Datos suficientes, para una tasa | 10 eventos | De 3 a 9 | Menos de 3 | Con 10 eventos el intervalo de 95% va de cerca de la mitad a casi el doble de la tasa |
| Valores raros | p de Grubbs de 0.01 o más | Por debajo de 0.01 | | Repartido entre las muestras |
| Forma de los datos | 30 valores o más, o p de Anderson-Darling de 0.01 o más | p por debajo de 0.01 con menos de 30 valores | | Las medias de 30 valores son casi normales, salvo con datos muy sesgados; en las pruebas F, chi-cuadrada y de Bartlett la forma cuenta con cualquier tamaño |
| Dispersión pareja | Siempre, con el método de Welch | p de Levene por debajo de 0.01 con el método agrupado | | El método de Welch no necesita dispersiones iguales |
| Estable en el tiempo, si las filas están en orden | Puntos fuera dentro de lo permitido y p de rachas de 0.01 o más | Si no | | Con un corrimiento se comparan momentos, no grupos |
| Un lado o los dos | De dos lados, o de un lado y clara | Los datos están del otro lado, o solo la prueba de un lado es significativa | | El lado se elige antes de ver los datos |
| Suficientes de cada resultado | 5 eventos y 5 no eventos por muestra, o una prueba exacta | Menos | | Por debajo de eso la aproximación normal es mala |
| Conteos esperados en una tabla | A lo más un quinto de las celdas por debajo de 5 y ninguna por debajo de 1, o una tabla de 2 × 2 | Si no | | La regla de Cochran (1954); una tabla de 2 × 2 tiene la prueba exacta de Fisher |

### Capacidad

| Revisión | Bien | Cuidado | Alto | Por qué ahí |
| --- | --- | --- | --- | --- |
| Datos suficientes | 100 valores en 20 subgrupos | De 25 a 99, o menos subgrupos | Menos de 25 | El índice se conoce con un margen de cerca de 15% con 100 valores y de 30% con 25 |
| Proceso estable | Puntos fuera dentro de lo permitido (con otras formas que la normal, p de rachas de 0.01 o más) | Más, o p por debajo de 0.01 | 4 o más, y más de la décima parte de los puntos | Un índice describe un proceso solo si hay un solo proceso |
| Forma de los datos, contra la distribución usada | p de Anderson-Darling de 0.01 o más | Por debajo de 0.01 | | Las partes por millón dependen de la cola |
| Registro lo bastante fino | Adecuado según la [revisión de resolución de datos](learn:chunky-data-check) | Al límite o grueso | Grave | Los valores redondeados esconden la dispersión |
| Puntería y límites | Promedio dentro de la cuarta parte del camino al límite más cercano, o Ppk de 1.33 o más | Más lejos | | Un cuarto del camino cuesta un cuarto de la capacidad |

### Gráficas de control

| Revisión | Bien | Cuidado | Alto | Por qué ahí |
| --- | --- | --- | --- | --- |
| Datos suficientes | 20 puntos | De 10 a 19 | Menos de 10 | El consejo usual es de 20 a 25; por debajo de 10 los límites cambian mucho de unos datos a otros |
| Puntos fuera de los límites | Los permitidos | Más | 4 o más, y más de la décima parte | Los límites calculados con un proceso alterado salen demasiado anchos |
| Forma de los datos (valores individuales) | p de Anderson-Darling de 0.01 o más | Por debajo de 0.01 | | Los datos sesgados ponen más puntos más allá de un límite |
| Cada punto por su cuenta | Primera autocorrelación r₁ de 2.58/√n o menos | Por encima | | Los puntos que siguen al anterior dejan los límites demasiado estrechos |
| Cómo se tomaron los grupos | Entre subgrupos, cerca de la dispersión que explica la de adentro | Más de 1.5 veces, o menos de 0.6 veces, y más allá del azar | | O el proceso se mueve entre subgrupos, o cada subgrupo mezcla varias corrientes |
| Suficientes de cada resultado (P, NP, C y U) | 5 eventos por muestra en promedio | Menos | | El límite inferior cae a 0 |
| Dispersión más allá del azar (P y U) | σ_z de Laney de hasta 1.5, o dentro del azar | Más | | Entonces le va mejor una gráfica de Laney |

### Sistemas de medición

| Revisión | Bien | Cuidado | Alto | Por qué ahí |
| --- | --- | --- | --- | --- |
| Piezas suficientes | 10 | De 5 a 9 | Menos de 5 | El estudio usual es de 10 piezas por 3 operadores por 2 o 3 lecturas |
| Personas suficientes | 3 (2 en un estudio de concordancia) | Menos | | Una o dos personas dicen poco de las demás |
| Repeticiones parejas | Cada persona lee cada pieza las mismas veces, dos o más | | Si no | Sin repeticiones no hay repetibilidad |
| Piezas que cubren el rango | Los promedios de las piezas se reparten en más de un quinto de la tolerancia, o se dio la dispersión conocida del proceso | | | Con menos no se juzga: un proceso muy capaz da piezas tan parecidas como las elegidas parecidas, con las que cualquier instrumento se ve mal |
| Lecturas repetidas parejas | Rangos por encima del límite, los permitidos | Más | | Una lectura descuidada infla el error del instrumento |
| Registro lo bastante fino | Un paso de a lo más un décimo de la tolerancia y de la dispersión de las lecturas (un veinteavo de la tolerancia en un estudio tipo 1) | Hasta el doble | Más | La regla de diez |
| Estudio tipo 1: lecturas | 50 | De 25 a 49 | Menos de 25 | El número usual es 50 |
| Linealidad: patrones, y lecturas de cada uno | 5 patrones, 10 lecturas | 3 o 4, de 3 a 9 | 2, menos de 3 | El arreglo usual es de 5 patrones por 12 lecturas |
| Concordancia de atributos: artículos | 20, con la respuesta más rara en la décima parte | De 10 a 19, o más rara | Menos de 10 | Con 20 artículos todos de acuerdo, el intervalo de 95% todavía empieza en 86% |

### Regresión

| Revisión | Bien | Cuidado | Alto | Por qué ahí |
| --- | --- | --- | --- | --- |
| Datos suficientes | 10 filas por cada pendiente y 10 de sobra | Menos | Menos de 3 de sobra | La regla práctica usual; para una probabilidad o un conteo, 10 eventos por cada pendiente |
| Una curva sin incluir | p de los cuadrados de 0.01 o más | Por debajo de 0.01 | | Una recta sobre una curva engaña en los dos extremos y en el centro |
| Valores raros | Ninguna fila muy lejos ni jalando la recta | p del residuo estudentizado por debajo de 0.01, o distancia de Cook mayor que 1 | | Quitar esa fila podría cambiar la respuesta |
| El modelo se ajusta (una probabilidad o un conteo) | p de la devianza o de Hosmer-Lemeshow de 0.01 o más | Por debajo de 0.01 | | La dispersión de más hace que los valores p parezcan más seguros de lo que son |
| Dispersión uniforme | El tamaño de los residuos no depende del ajuste | p de Spearman por debajo de 0.01 | | Los intervalos quedan muy anchos en un lugar y muy estrechos en otro |
| Estable en el tiempo, si las filas están en orden | r₁ de los residuos dentro de ±2.58/√n | Más allá | | Al modelo le falta algo que cambió con el tiempo |
| Predictores que se mueven juntos | VIF menor que 5 | De 5 a 10 | 10 o más | Con 5, el error estándar de un coeficiente es 2.2 veces el que darían predictores separados |
| Predicciones dentro de los datos | Todas | Alguna afuera | | Los datos no dicen nada de lo que pasa ahí |

### Experimentos diseñados

| Revisión | Bien | Cuidado | Alto | Por qué ahí |
| --- | --- | --- | --- | --- |
| Corridas para juzgar el azar | Corridas repetidas y 3 corridas de sobra | Sin repetir, o menos de sobra | | Solo las corridas repetidas miden el azar con honestidad |
| Datos suficientes, si das el efecto que importa | Potencia de 80% o más | De 50% a 80% | Por debajo de 50% | Igual que en las comparaciones |
| Repeticiones parejas | Tantas corridas en bajo como en alto en cada factor | Si no | | Los efectos se mezclan |
| Corridas en su nivel | Todas como se planearon | Alguna falló | | El análisis usa cada corrida como se hizo |
| Efectos que se distinguen | Ningún efecto principal comparte su columna con un par | Alguno la comparte | | Lo que uno parece hacer puede ser del otro |
| Una curva sin incluir | p de 0.01 o más de los puntos centrales, o de la falta de ajuste de una superficie de respuesta | Por debajo de 0.01 | | Dos niveles no pueden mostrar dónde está la curva |

### Gráficas

| Revisión | Bien | Cuidado | Alto | Por qué ahí |
| --- | --- | --- | --- | --- |
| Datos suficientes | 30 valores para un histograma, 10 para una gráfica de caja o una serie de tiempo, 20 puntos para una gráfica de dispersión, 2 para una de valores individuales | Menos | Menos de 10, 5, 3, 5 y 1 | Con pocos valores la forma de un histograma es ruido |
| Valores faltantes | Menos de una décima parte | Una décima parte o más | | Lo que falta rara vez falta por azar |
| Puntos encimados | A lo más la mitad repetidos, y a lo más 5,000 puntos | Más | | Los puntos escondidos hacen que una nube se vea más rala de lo que es |

## Ejemplo

Una línea de envasado llena frascos con dos cabezales. El proyecto de pesos de llenado de Ayuda › Ejemplos pesó 30 frascos de cada uno, en el orden en que se llenaron, y una diferencia de 1 g ameritaría un ajuste. Desde Asistente › Comparar con un objetivo, dos grupos o más, las respuestas son: un promedio, otro grupo, artículos distintos, una columna para cada grupo. StatLab sugiere la [t de 2 muestras](learn:two-sample-t-test), y la persona escribe 1 como la diferencia más chica que importaría y marca que las filas están en orden.

La prueba pone el cabezal 1 a 1.04 g por encima del cabezal 2, con un intervalo de 95% de 0.357 a 1.723 g y p = 0.003. La boleta que la acompaña dice:

| Revisión | Veredicto | Qué se encontró |
| --- | --- | --- |
| Datos suficientes | Bien | 30 valores por muestra; una diferencia verdadera de 1 g se notaría alrededor de 82.2% de las veces |
| Valores raros | Bien | El valor más alejado es 498.8 g, p = 0.029 |
| Forma de los datos | Bien | Por lo menos 30 valores en cada muestra |
| Dispersión pareja | Bien | La dispersión más ancha es 1.09 veces la más angosta, p = 0.422 |
| Estable en el tiempo | Bien | 1 de 60 puntos fuera, p de rachas = 0.690 |
| Un lado o los dos | Bien | La prueba busca una diferencia hacia cualquier lado |

## Cómo interpretar los resultados

### En palabras sencillas

El cabezal 1 llena cerca de 1 g más que el cabezal 2, y la boleta no encontró motivo para dudarlo. Hubo frascos suficientes para notar una diferencia del tamaño que importa, ningún frasco por sí solo está detrás del resultado y nada se movió mientras se llenaban. Así que el ajuste puede hacerse.

Un frasco sí cayó fuera de los límites ordinarios. Con 60 frascos, el puro azar hace eso de vez en cuando, y por eso la boleta lo dejó pasar y aun así lo menciona. Si hubiera habido tres o cuatro frascos así, la boleta habría pedido cuidado, y el siguiente paso habría sido preguntar qué pasó en la línea en esos momentos, antes de tocar un cabezal.

### Los detalles

- **Datos suficientes.** La potencia de la prueba t de 2 muestras para 30 valores por grupo, una diferencia de 1 y la desviación estándar de los datos es 0.822, por encima del 0.80 que pide la boleta. La potencia calculada después del estudio describe un estudio de este tamaño; no es evidencia a favor ni en contra de la hipótesis nula, y con p = 0.003 la revisión habría salido bien de todos modos.
- **Valores raros.** La prueba de Grubbs en cada cabezal, con su valor p multiplicado por dos por ser dos pruebas, da 0.029 para el frasco de 498.8 g: no queda por debajo del 0.01 de la boleta, así que se queda.
- **Forma de los datos.** Con 30 valores por muestra se confía en el teorema del límite central, y no se hace una prueba de normalidad.
- **Dispersión pareja.** El valor p de Levene es 0.422, y el método de Welch de todos modos no necesita dispersiones iguales.
- **Estable en el tiempo.** La gráfica de individuales de cada cabezal y sus rachas alrededor de la media: 1 de 60 puntos más allá de 3 sigma, donde se permiten hasta 2, y el menor valor p de rachas, multiplicado por dos, es 0.690.
- **Un lado o los dos.** La alternativa es de dos lados, así que nada depende de un lado elegido tarde.

## Qué tan seguido se advierte sobre datos buenos

Una revisión que nunca advierte no sirve, y una que advierte sobre todo es peor. Las propias pruebas de StatLab simulan datos sin nada malo, mil conjuntos de cada tipo, y cuentan las boletas con algún Cuidado o Alto:

| Estudio sin nada malo | Boletas con un Cuidado o un Alto |
| --- | --- |
| Dos muestras de 25 valores, t de 2 muestras | 2.9% |
| Tres grupos de 25 valores, ANOVA de un factor | 3.7% |
| 125 valores en subgrupos de 5, capacidad normal | 2.3% |
| 40 valores individuales, gráfica I-MR | 7.0% |
| 125 valores en subgrupos de 5, gráfica Xbarra-R | 2.3% |
| 10 piezas por 3 personas por 2 lecturas, estudio R&R | 2.3% |
| 40 filas, regresión con dos predictores | 4.0% |
| 16 corridas y 3 puntos centrales, tres factores | 2.3% |

La gráfica de valores individuales es la más alta porque sus límites salen de los mismos 40 puntos, así que dos de ellos caen fuera un poco más seguido de lo que sugiere la regla simple de los límites de 3 sigma.

Así que un solo Cuidado es una razón para mirar, no un veredicto. Dos o más en la misma boleta, o un Alto, rara vez son azar.

## Errores comunes

- **Elegir un lado después de ver los datos.** La boleta puede decir que un resultado depende de haber elegido un lado, pero solo tú sabes cuándo lo elegiste.
- **Borrar el valor raro para que la boleta salga bien.** Averigua primero qué le pasó. Si fue un error al escribir, corrígelo; si fue una pieza de verdad, es la más interesante que tienes.
- **Inventar la diferencia que importa.** La revisión de la potencia vale lo que vale ese número. Tómalo del plano, del cliente o del costo, no de los datos.
- **Leer una boleta con todo Bien como prueba de que el resultado es correcto.** Dice que los datos aguantan el análisis. No puede ver una muestra que no fue aleatoria, un instrumento que lee mal o una pregunta que no era la correcta.

## Preguntas frecuentes

### ¿Puedo tener una boleta sin las preguntas del Asistente?

Sí, en una receta: un paso cuyo comando es `assistant.tests` (u otra área) y cuyos ajustes contienen el análisis como un paso propio. La sección de recetas de la guía y el archivo para asistentes de IA muestran cómo.

### ¿Por qué la boleta usa 0.01 si mi análisis usa 0.05?

Contestan preguntas distintas. Tu análisis pregunta una cosa una vez. Una boleta pregunta media docena de cosas a la vez sobre datos que casi siempre están bien, así que con 0.05 cerca de una de cada cuatro boletas buenas llevaría un cuidado falso.

### ¿Otros programas dan los mismos veredictos?

No. Los umbrales son propios de StatLab. Los asistentes guiados del software de calidad habitual revisan cosas parecidas, con sus propias reglas, así que un estudio al límite puede pasar en uno y no en el otro. Los números que hay detrás de las revisiones, como la potencia o el valor p de una prueba de normalidad, sí se pueden comparar.

### ¿Por qué la boleta de mi gráfica dice que los puntos se siguen unos a otros?

Las mediciones tomadas muy seguidas suelen parecerse: la temperatura de un tanque un minuto después es casi la misma. Los límites de una gráfica de valores individuales salen de los cambios entre vecinos, así que quedan demasiado estrechos. Toma las lecturas más espaciadas o grafica promedios.
