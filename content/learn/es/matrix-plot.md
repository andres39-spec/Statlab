---
title: Gráfica de matriz: dispersión de muchas variables a la vez
description: Qué muestra una gráfica de matriz (matriz de dispersión), cómo se organiza y un ejemplo de moldeo que revela una variable clave y dos entradas enredadas.
slug: grafica-de-matriz
category: graphs
tools: graph.matrix
related: scatterplot, correlation, correlogram, regression-analysis, parallel-coordinates-plot
updated: 2026-12-02
---

Una **gráfica de matriz**, también llamada matriz de dispersión, dibuja una [gráfica de dispersión](learn:scatterplot) para cada par de variables en una cuadrícula. Con cuatro variables obtienes seis pares distintos en una sola página, con ejes consistentes, así que puedes buscar relaciones, curvas, grupos y valores atípicos antes de decidir qué modelar. Es la primera mirada natural a un conjunto de datos con varias entradas del proceso y una o más salidas.

## En palabras sencillas

Una gráfica matricial dibuja una gráfica de dispersión para cada par de columnas, acomodadas en una cuadrícula, así que con cuatro columnas ves los seis pares en una página. Es un primer vistazo rápido a una tabla de ajustes y resultados del proceso: cuáles suben y bajan juntos, cuáles se curvan, dónde están los montones y los puntos sueltos. Eso te dice qué vale la pena estudiar antes de construir cualquier modelo.

## Cuándo usarla

- Tienes registros del proceso con tres a unas ocho variables numéricas y quieres ver cuáles se mueven juntas.
- Vas a ajustar una [regresión](learn:regression-analysis) y necesitas saber qué entradas se relacionan con la salida, y si las entradas se relacionan entre sí.
- Quieres encontrar puntos que parecen normales en cada variable por separado, pero raros en combinación.
- Necesitas una revisión visual de una tabla de [correlaciones](learn:correlation), que puede esconder curvas y valores atípicos.

## Cómo funciona

Para k variables, la gráfica es una cuadrícula de k × k:

- El panel de la fila i y la columna j es la gráfica de dispersión de la variable i (eje vertical) contra la variable j (eje horizontal).
- Todos los paneles de una fila comparten la escala vertical, y todos los de una columna comparten la escala horizontal, así que puedes seguir un punto a lo largo de la cuadrícula.
- La diagonal lleva los nombres de las variables o un histograma de cada una.
- Cada panel arriba de la diagonal es el reflejo de uno de abajo. Muchas gráficas muestran solo el triángulo inferior, que contiene los k(k − 1)/2 pares distintos: 6 para 4 variables, 15 para 6, 28 para 8.

Entre las opciones comunes están una recta ajustada en cada panel, símbolos distintos para una variable de agrupación y mostrar una salida contra varias entradas en una sola fila, en lugar de la cuadrícula completa.

## Ejemplo

Los registros de una celda de moldeo listan los ajustes y el peso promedio de la pieza en 10 corridas de producción. Los operadores ajustaron los parámetros a lo largo de varias semanas; no fue un experimento diseñado.

| Corrida | Temperatura de masa (°C) | Presión de sostenimiento (bar) | Tiempo de enfriamiento (s) | Peso de la pieza (g) |
| --- | --- | --- | --- | --- |
| 1 | 228 | 660 | 17.4 | 24.19 |
| 2 | 232 | 660 | 15.1 | 24.22 |
| 3 | 234 | 610 | 15.8 | 24.04 |
| 4 | 224 | 580 | 15.6 | 23.87 |
| 5 | 235 | 660 | 16.0 | 24.34 |
| 6 | 232 | 550 | 18.0 | 23.82 |
| 7 | 235 | 660 | 15.5 | 24.32 |
| 8 | 232 | 590 | 12.9 | 24.00 |
| 9 | 237 | 650 | 16.2 | 24.35 |
| 10 | 224 | 530 | 16.1 | 23.56 |

La gráfica de matriz de estas cuatro variables tiene seis paneles en su triángulo inferior. Las correlaciones detrás de ellos:

| | Temperatura de masa | Presión de sostenimiento | Tiempo de enfriamiento |
| --- | --- | --- | --- |
| Presión de sostenimiento | 0.59 | | |
| Tiempo de enfriamiento | −0.09 | −0.06 | |
| Peso de la pieza | 0.76 | 0.96 | −0.09 |

Cómo leer los paneles:

- **Peso contra presión de sostenimiento** es una banda recta y estrecha que sube hacia la derecha (r = 0.96). La corrida 10, a 530 bar, dio las piezas más ligeras (23.56 g); las corridas de 650 a 660 bar dieron las más pesadas.
- **Peso contra temperatura de masa** también sube (r = 0.76), pero con más dispersión.
- **Presión contra temperatura**, el panel que más se suele pasar por alto, también sube (r = 0.59). Las corridas con la masa más caliente también tendían a usar más presión, probablemente porque los operadores ajustaban ambas cuando las piezas salían incompletas.
- **Todos los paneles con el tiempo de enfriamiento** son nubes sin forma. Entre 12.9 y 18.0 s, el tiempo de enfriamiento no muestra relación con el peso ni con los otros ajustes.

El tercer panel es el importante. Como la temperatura y la presión se movieron juntas en estos registros, parte del aparente efecto de la temperatura sobre el peso puede ser el efecto de la presión que se asoma, o al revés. Los datos no pueden separarlos. Un pequeño [diseño factorial](learn:factorial-design) que fije la temperatura y la presión de forma independiente sí podría.

## Cómo interpretar los resultados

### En palabras sencillas

El peso de la pieza sube en una banda recta y apretada con la presión de sostenimiento, y de forma más suelta con la temperatura de la masa fundida. El tiempo de enfriamiento no muestra relación con nada en el rango usado. El panel que casi todos se saltan es el que más importa aquí: la presión de sostenimiento y la temperatura también subieron juntas, probablemente porque los operadores subían ambas cuando las piezas salían incompletas. Como las dos se movieron juntas en estos registros, los datos no pueden decir cuánto del cambio de peso se debe a cada una. Un pequeño experimento planeado que fije la temperatura y la presión por separado lo resolvería.

### Los detalles

- **Revisa primero la fila de la salida.** Muestra qué entradas se relacionan con la respuesta y con qué forma.
- **Luego revisa los paneles entre entradas.** Relaciones fuertes entre entradas (colinealidad) hacen difícil estimar sus efectos por separado, en una regresión o a simple vista.
- **Busca curvas y grupos** que un coeficiente de correlación no mostraría.
- **Sigue los puntos inusuales.** Un punto que destaca en un panel se puede seguir por su fila y su columna para ver si también es inusual en otros.
- **Cuida las escalas.** Cada panel se escala con sus propias variables; una pendiente que parece empinada no es necesariamente un efecto grande.

## Errores comunes

- **Demasiadas variables.** Con 12 variables, la cuadrícula tiene 66 paneles pequeños y ninguno se puede leer. Elige primero las candidatas, o usa un [correlograma](learn:correlogram) para filtrar.
- **Saltarse los paneles de entrada contra entrada.** Ahí es donde aparece la confusión de efectos.
- **Concluir causas a partir de registros.** Las relaciones en datos históricos pueden venir de cómo la gente operó el proceso. Confírmalas con un experimento.
- **Ignorar los puntos encimados.** Muchos ajustes idénticos se apilan en un solo punto y esconden cuántos datos lleva cada uno.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de matriz y una matriz de correlación?

Una matriz de correlación da un número por par. Una gráfica de matriz muestra la gráfica de dispersión completa de cada par, así que puedes ver curvas, grupos y valores atípicos que el número esconde. Usa las dos juntas.

### ¿Cuántas variables puede mostrar una gráfica de matriz?

Unas ocho como máximo en una página. Más allá, los paneles quedan demasiado pequeños para leerse.

### ¿Por qué los paneles arriba y abajo de la diagonal son iguales?

Muestran el mismo par con los ejes intercambiados. Muchas gráficas dibujan solo el triángulo inferior para ahorrar espacio.

### ¿Qué hago cuando dos entradas están correlacionadas?

Reconoce que los datos no pueden separar sus efectos. Recoge datos en los que varíen de forma independiente, idealmente con un experimento diseñado, o trátalas como un solo factor combinado en el análisis.
