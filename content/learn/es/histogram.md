---
title: Histograma: cómo hacerlo y elegir el número de intervalos
description: Qué muestra un histograma, cómo elegir los intervalos con las reglas de Sturges, raíz cuadrada y Freedman-Diaconis, un ejemplo resuelto y cómo puede engañarte.
slug: histograma
category: graphs
tools: graph.histogram
related: descriptive-statistics, dotplot, boxplot, probability-plot, capability-analysis-normal, graphical-summary
updated: 2026-12-02
---

Un **histograma** muestra cómo se distribuye una columna de mediciones. Divide el rango de los datos en intervalos contiguos del mismo ancho, llamados clases, y dibuja sobre cada uno una barra tan alta como la cantidad de valores que caen en él. Responde preguntas que la media y la desviación estándar no pueden: si el proceso está centrado en el objetivo, si la dispersión es simétrica o sesgada, si hay un pico o dos, y si algún valor queda lejos de los demás.

## En palabras sencillas

Un histograma muestra cómo se reparten unas mediciones, con barras que cuentan los valores en cada rango. Divide el rango de valores en rebanadas iguales y dibuja una barra sobre cada rebanada, tan alta como el número de valores que caen en ella. De un vistazo ves dónde se amontonan los valores, qué tan ancho es el montón, si se inclina hacia un lado, si hay dos montones en vez de uno y si algún valor queda lejos del resto. Un promedio solo no puede decirte nada de eso.

## Cuándo usarlo

- Tienes unas 30 o más mediciones de una variable continua, como un diámetro, un peso o un tiempo de ciclo. Con menos, una [gráfica de puntos](learn:dotplot) o una [gráfica de valores individuales](learn:individual-value-plot) muestran los datos con más honestidad.
- Vas a hacer un [análisis de capacidad](learn:capability-analysis-normal) y quieres ver primero la forma y el centrado frente a los límites de especificación.
- Sospechas una mezcla en una sola columna: dos máquinas, dos cavidades de molde, dos proveedores o dos turnos.

## Cómo funciona

1. Encuentra el valor más pequeño y el más grande.
2. Elige el número de intervalos k, o el ancho h. Los límites de clase empiezan en un número redondo igual o menor que el mínimo.
3. Cuenta los valores de cada intervalo. Un valor que cae justo en un límite va al intervalo que empieza ahí.
4. Dibuja las barras pegadas, porque la escala es continua.

El eje vertical puede mostrar frecuencias, porcentajes o densidad (frecuencia dividida entre n × h), con la que el área total de las barras es 1. La densidad es la escala correcta cuando superpones una curva ajustada o comparas muestras de distinto tamaño.

La elección de los intervalos es la única decisión real. Cuatro reglas comunes dan un punto de partida:

```formula
Sturges:            k = 1 + log₂ n
Raíz cuadrada:      k = √n
Freedman-Diaconis:  h = 2 × RIC × n^(−1/3)
Scott:              h = 3.49 × s × n^(−1/3)
```

Aquí RIC es el rango intercuartílico (Q3 − Q1) y s la desviación estándar muestral. Redondea el resultado a un ancho cómodo, como 0.05 o 0.1, y que sea múltiplo exacto de la resolución de medición. Sturges y Scott suponen una muestra más o menos en forma de campana; Freedman-Diaconis usa el RIC para que los valores atípicos no estiren los intervalos. Ninguna regla sirve para todos los datos, así que tómalas como un primer intento.

## Ejemplo

Un molde de dos cavidades produce un clip de plástico con un peso objetivo de 25.10 g y límites de 24.70 a 25.50 g. Un técnico pesa 60 clips en el orden en que salen de la prensa, así que las cavidades se alternan. Los 60 pesos tienen una media de 25.090 g, una desviación estándar de 0.138 g y van de 24.85 a 25.32 g.

Las reglas sugieren:

- Sturges: 1 + log₂ 60 = 6.9, es decir, 7 intervalos.
- Raíz cuadrada: √60 = 7.7, es decir, 8 intervalos.
- Freedman-Diaconis: Q1 = 24.97 y Q3 = 25.22 con la regla (n + 1)p, así que RIC = 0.25 g y h = 2 × 0.25 × 60^(−1/3) = 0.128 g, unos 4 intervalos en el rango de 0.47 g.
- Scott: h = 3.49 × 0.138 × 60^(−1/3) = 0.123 g, también unos 4 intervalos.

Con 10 intervalos, el histograma muestra dos picos separados:

```chart
{"type": "histogram", "title": "Histograma del peso del clip, 10 intervalos", "values": [24.98, 25.14, 24.99, 25.2, 24.97, 25.17, 24.94, 25.18, 24.96, 25.27, 24.93, 25.18, 24.98, 25.22, 25.05, 25.26, 24.96, 25.19, 24.95, 25.21, 25.0, 25.23, 25.0, 25.22, 24.99, 25.16, 24.93, 25.22, 24.98, 25.29, 25.01, 25.14, 24.91, 25.26, 24.96, 25.23, 24.88, 25.19, 24.92, 25.32, 24.89, 25.26, 24.97, 25.16, 24.92, 25.22, 24.99, 25.25, 24.99, 25.21, 24.97, 25.25, 24.85, 25.22, 24.95, 25.25, 24.98, 25.29, 24.99, 25.19], "bins": 10, "lsl": 24.7, "usl": 25.5, "target": 25.1, "xLabel": "Peso (g)"}
```

Ningún clip pesó entre 25.06 y 25.13 g, y el objetivo queda justo en ese hueco. Separar los datos por cavidad lo explica: la cavidad 1 promedia 24.960 g con una desviación estándar de 0.042 g, y la cavidad 2 promedia 25.219 g con 0.045 g. Cada cavidad por sí sola es angosta; la desviación estándar total de 0.138 g es tres veces mayor por la diferencia de 0.26 g entre ellas.

Los mismos datos en 4 intervalos iguales de 24.85 a 25.32 g, más o menos el ancho que sugieren Freedman-Diaconis y Scott, contienen 14, 16, 11 y 19 valores: un bloque plano sin ninguna señal de dos cavidades.

```chart
{"type": "histogram", "title": "Histograma del peso del clip, 4 intervalos", "values": [24.98, 25.14, 24.99, 25.2, 24.97, 25.17, 24.94, 25.18, 24.96, 25.27, 24.93, 25.18, 24.98, 25.22, 25.05, 25.26, 24.96, 25.19, 24.95, 25.21, 25.0, 25.23, 25.0, 25.22, 24.99, 25.16, 24.93, 25.22, 24.98, 25.29, 25.01, 25.14, 24.91, 25.26, 24.96, 25.23, 24.88, 25.19, 24.92, 25.32, 24.89, 25.26, 24.97, 25.16, 24.92, 25.22, 24.99, 25.25, 24.99, 25.21, 24.97, 25.25, 24.85, 25.22, 24.95, 25.25, 24.98, 25.29, 24.99, 25.19], "bins": 4, "lsl": 24.7, "usl": 25.5, "target": 25.1, "xLabel": "Peso (g)"}
```

Dos picos inflan el RIC y la desviación estándar, así que las reglas basadas en la dispersión piden intervalos anchos, que esconden los picos. La solución aquí no es reducir la variación total, sino llevar las dos cavidades al mismo peso.

## Cómo interpretar los resultados

### En palabras sencillas

Con 10 barras, los clips forman dos montones separados, y ningún clip pesa entre 25.06 y 25.13 g, justo donde está el objetivo de 25.10 g. Separar por cavidad lo explica: la cavidad 1 hace clips de unos 24.96 g y la cavidad 2 de unos 25.22 g, cada una muy agrupada. La dispersión total se ve tres veces más ancha que la de cualquier cavidad solo porque las dos cavidades están separadas 0.26 g. Con solo 4 barras los dos montones se funden en un bloque plano y el problema desaparece de la vista, así que prueba más de un ancho de barra. La solución no es apretar todo el proceso sino llevar las dos cavidades al mismo peso.

### Los detalles

- **Centro.** ¿La parte más alta del histograma está en el objetivo o cargada hacia un lado?
- **Dispersión.** Compara el ancho de las barras con la distancia entre los límites. Barras cerca de un límite indican un problema de capacidad aunque todavía no haya piezas fuera.
- **Forma.** Una sola joroba simétrica es típica de un proceso estable. Una cola larga hacia un lado es normal en características acotadas en cero, como el cabeceo o la planitud. Dos picos apuntan a una mezcla de dos fuentes. Una parte superior plana puede venir de una deriva o del desgaste de la herramienta durante la muestra. Un corte abrupto en un límite de especificación suele indicar que se seleccionaron y retiraron las piezas de afuera.
- **Barras aisladas.** Una barra lejos del resto puede ser un error de captura, un problema de medición o una causa especial real.
- **Huecos en forma de peine.** Intervalos vacíos con regularidad suelen indicar que el ancho no coincide con la resolución de medición, o que los datos son demasiado gruesos; revisa la [revisión de resolución de datos](learn:chunky-data-check).

## Errores comunes

- **Confiar en una sola elección de intervalos.** Prueba dos o tres anchos antes de concluir algo sobre la forma.
- **Comparar histogramas con intervalos o ejes distintos.** Usa los mismos límites de clase y la misma escala para comparar antes y después.
- **Buscar patrones en el tiempo.** Un histograma descarta el orden de los datos. Un proceso con deriva y uno estable pueden dar el mismo histograma; para eso usa una [gráfica de corridas](learn:run-chart) o una [gráfica de control](learn:control-charts-explained).
- **Leer la forma en muestras muy pequeñas.** Con 20 valores, los altibajos aleatorios parecen rasgos reales.
- **Tomar una forma de campana como prueba de normalidad.** Usa una [gráfica de probabilidad](learn:probability-plot) o una [prueba de normalidad](learn:normality-test).

## Preguntas frecuentes

### ¿Cuántos intervalos debe tener un histograma?

Empieza con la regla de Sturges o la de raíz cuadrada (unos 7 a 10 intervalos para 50 a 100 valores) y ajusta. Muy pocos intervalos esconden rasgos; demasiados convierten cada barra en un altibajo aleatorio.

### ¿Qué diferencia hay entre un histograma y una gráfica de barras?

Un histograma muestra la distribución de una variable continua, así que sus barras se tocan y su orden lo fija la escala. Una [gráfica de barras](learn:bar-chart) compara categorías separadas, como tipos de defecto o líneas, así que sus barras van separadas y se pueden ordenar.

### ¿Cuántos datos necesito para un histograma?

Unos 30 es un mínimo práctico; 50 a 100 es mejor. Con menos de 30, usa una gráfica de puntos.

### ¿Qué significa un histograma con dos picos?

Por lo general, que los datos vienen de dos fuentes con promedios distintos: dos cavidades, máquinas, operadores, lotes de material o instrumentos. Separa los datos por la fuente probable y grafica cada grupo por su cuenta.
