---
title: Gráfica de coordenadas paralelas: muchas variables por fila
description: Cómo una gráfica de coordenadas paralelas dibuja cada fila como una línea a través de un eje por variable, y un ejemplo con lotes buenos y malos.
slug: grafica-de-coordenadas-paralelas
category: graphs
tools: graph.advanced.parallel
related: matrix-plot, correlogram, heatmap, principal-components, product-process-search
updated: 2026-12-02
---

Una **gráfica de coordenadas paralelas** dibuja un eje vertical por variable, uno junto a otro, y representa cada fila de datos como una línea que cruza cada eje en el valor de esa fila. Un lote con cinco parámetros registrados se vuelve un zigzag a través de cinco ejes. Cuando las filas se colorean por resultado, como pasa y no pasa, ves de un vistazo qué variables separan a los grupos: las líneas buenas y las malas se agrupan aparte en esos ejes y se mezclan en los demás.

## En palabras sencillas

Cuando cada lote o pieza viene con muchos ajustes registrados, es difícil ver cuáles importan. Esta gráfica pone una escala vertical por ajuste, una junto a otra, y dibuja cada lote como una línea que zigzaguea entre ellas. Colorea los lotes buenos de una forma y los malos de otra, y los ajustes donde los dos colores se agrupan por separado son tus sospechosos, mientras que los ajustes donde se mezclan libremente probablemente son inocentes.

## Cuándo usarla

- Cada elemento (un lote, una corrida, una pieza) tiene varias mediciones numéricas, y quieres comparar los elementos en todas a la vez.
- Tienes elementos buenos y malos y quieres encontrar las variables en que difieren, como en una [búsqueda de producto/proceso](learn:product-process-search).
- Quieres detectar elementos cuya combinación de valores es inusual aunque ningún valor por sí solo sea extremo.
- Hay demasiadas variables para que una [gráfica de matriz](learn:matrix-plot) se lea bien, pero pocas filas (hasta unos cientos) para poder seguir las líneas.

## Cómo funciona

1. Dibuja un eje vertical por variable, con la misma separación.
2. Escala cada eje por separado, ya que las variables tienen unidades distintas. La escala más común lleva el mínimo de cada variable abajo y su máximo arriba:

```formula
valor escalado = (x − mín) / (máx − mín)
```

3. Para cada fila, marca su valor escalado en cada eje y une las marcas con segmentos rectos.
4. Colorea las líneas por una variable de agrupación o por el resultado, y dibuja al final el grupo de interés para que quede encima.

Dos decisiones cambian la imagen. **El orden de los ejes** importa, porque solo ves las relaciones entre ejes vecinos: líneas paralelas entre dos ejes indican una relación positiva, y líneas que se cruzan en X, una negativa. **La dirección de un eje** se puede invertir para que una relación negativa también aparezca como líneas paralelas. Una buena herramienta te deja reordenar e invertir ejes.

## Ejemplo

Una planta de recubrimientos fabricó 8 lotes de una resina. La viscosidad no debe pasar de 1,600 cP, y tres lotes fallaron. Para cada lote, los registros guardan la temperatura del reactor, el pH, el tiempo de mezclado y el nivel de catalizador:

| Lote | Temperatura (°C) | pH | Mezclado (min) | Catalizador (%) | Viscosidad (cP) | Resultado |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 78 | 6.8 | 42 | 1.2 | 1,450 | Pasa |
| 2 | 82 | 6.6 | 38 | 1.1 | 1,510 | Pasa |
| 3 | 80 | 6.9 | 45 | 1.3 | 1,430 | Pasa |
| 4 | 85 | 6.1 | 40 | 1.2 | 1,820 | No pasa |
| 5 | 79 | 6.7 | 36 | 1.0 | 1,480 | Pasa |
| 6 | 86 | 6.0 | 44 | 1.1 | 1,880 | No pasa |
| 7 | 81 | 6.5 | 39 | 1.3 | 1,530 | Pasa |
| 8 | 84 | 6.2 | 41 | 1.2 | 1,760 | No pasa |

Cada eje va del mínimo al máximo de su variable: temperatura de 78 a 86 °C, pH de 6.0 a 6.9, mezclado de 36 a 45 min, catalizador de 1.0 a 1.3%, viscosidad de 1,430 a 1,880 cP. El lote 4, por ejemplo, queda en (85 − 78) / 8 = 0.88 en el eje de temperatura, (6.1 − 6.0) / 0.9 = 0.11 en el de pH, 0.44 en mezclado, 0.67 en catalizador y (1,820 − 1,430) / 450 = 0.87 en viscosidad.

Con los ejes en el orden de la tabla y los lotes que no pasaron en un color contrastante, la gráfica muestra:

- **Temperatura:** las tres líneas que fallaron empiezan arriba (84 a 86 °C); todas las que pasaron empiezan en 82 °C o menos.
- **pH:** las líneas que fallaron bajan hasta abajo (6.0 a 6.2), y las que pasaron se quedan en 6.5 o más. Entre estos dos ejes casi todas las líneas se cruzan, el patrón en X de una relación negativa fuerte (r = −0.94).
- **Mezclado y catalizador:** las líneas que fallaron se reparten en todo el rango, mezcladas con las que pasaron. Ninguna de estas variables separa a los grupos.
- **Viscosidad:** las líneas que fallaron terminan arriba, como debe ser.

La gráfica reduce cuatro entradas candidatas a dos sospechosas: temperatura y pH. No puede decir cuál de las dos importa, porque en estos lotes se movieron juntas; un lote caliente siempre fue un lote de pH bajo. El siguiente paso es un pequeño experimento que las varíe de forma independiente, o una revisión de la química.

## Cómo interpretar los resultados

### En palabras sencillas

Dos ajustes separan los lotes. Los tres lotes fallidos corrieron calientes, de 84 a 86 grados, y con lecturas de acidez bajas, pH de 6.0 a 6.2, mientras que cada lote aprobado corrió a 82 grados o menos y con pH de 6.5 o más. El tiempo de mezclado y el nivel de catalizador se mezclan en ambos grupos, así que probablemente no son la causa. La gráfica no puede decir si el culpable es el calor o el pH, porque en estos lotes los calientes siempre fueron los de pH bajo. Haz un pequeño experimento que cambie los dos por separado para averiguarlo.

### Los detalles

- **Separación en un eje** (líneas buenas en una zona, malas en otra) marca una variable relacionada con el resultado.
- **Mezcla en un eje** indica que esa variable no distingue a los grupos en estos datos.
- **Segmentos paralelos** entre ejes vecinos indican una relación positiva; **segmentos que se cruzan**, una negativa.
- **Una línea solitaria** que se sale del haz en un eje es un elemento inusual que vale la pena revisar.

## Cómo dibujarla en StatLab

Elige **Gráfica › Gráficas avanzadas › Gráfica de coordenadas paralelas**, marca de 2 a 20 columnas numéricas y ponlas en orden con los botones de subir y bajar; **Al revés** voltea un eje. Los ejes pueden ir del mínimo al máximo de cada columna, en desviaciones estándar desde la media de cada una, o todos en una misma escala. Elige una columna de grupo (hasta 7 grupos) para colorear las líneas, y el grupo que se dibuja al final, encima.

Junto a la imagen, el resultado da el rango de cada eje, la correlación de cada par de ejes vecinos y, para el grupo de encima, si sus valores quedan separados de los demás en cada eje y la proporción de pares de filas en que el suyo es el mayor. Con los lotes de arriba y Falla encima, los lotes fallados quedan separados en temperatura, pH y viscosidad (proporciones de 1, 0 y 1) y se mezclan con el resto en tiempo de mezclado y catalizador (0.667 y 0.433). Con 3 lotes fallados entre 8 y cinco ejes, el puro azar podría separar los grupos en al menos un eje con una probabilidad de hasta 0.179, así que incluso una separación limpia es aquí una pista por comprobar, no un hallazgo. Una fila con un valor faltante se dibuja en los tramos que existen, y se cuenta.

## Errores comunes

- **Leer relaciones entre ejes que no son vecinos.** Reordena los ejes para comparar otro par.
- **Demasiadas líneas.** Cientos de líneas encimadas se vuelven una banda sólida. Usa transparencia, resalta un grupo o resume los grupos con sus líneas medianas.
- **Olvidar la escala.** Cada eje tiene su propio rango; una línea arriba en dos ejes no significa que los dos valores sean iguales.
- **Tomar la separación como causa.** Como cualquier revisión de datos históricos, la gráfica muestra asociación. Las variables que se mueven juntas, como aquí la temperatura y el pH, no se pueden distinguir.

## Preguntas frecuentes

### ¿Cómo se lee una gráfica de coordenadas paralelas?

Sigue los haces, no las líneas sueltas. Busca ejes donde los grupos de líneas se separan, cruces entre ejes vecinos (relaciones negativas) y líneas que se salen del haz.

### ¿Cómo se deben escalar los ejes?

Por lo general, cada uno de su propio mínimo a su máximo. Cuando las variables comparten unidades y un rango común importa, como varias temperaturas, usa una escala común.

### ¿Cuántas variables puede mostrar?

Muchas más que una [gráfica de matriz](learn:matrix-plot): de 10 a 20 ejes se leen bien, siempre que la cantidad de líneas sea moderada.

### ¿Qué diferencia hay con una gráfica de matriz?

Una gráfica de matriz muestra cada par de variables en su propia gráfica de dispersión, lo que es mejor para ver la forma de cada relación. Una gráfica de coordenadas paralelas muestra todas las variables de todas las filas a la vez, lo que es mejor para comparar perfiles completos y grupos.
