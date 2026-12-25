---
title: Conglomerados jerárquicos de observaciones, con un ejemplo
description: Cómo el análisis de conglomerados jerárquico agrupa piezas, lotes o máquinas parecidas, qué enlace y distancia usar y cómo elegir el número de grupos.
slug: conglomerado-de-observaciones
category: multivariate
tools: stat.multivariate.cluster-observations
related: cluster-variables, discriminant-analysis, principal-components, scatterplot
updated: 2026-12-02
---

El **análisis de conglomerados de observaciones** agrupa elementos, como máquinas, lotes, proveedores o piezas, de modo que los del mismo grupo se parezcan en varias mediciones y los de grupos distintos no. El **conglomerado jerárquico aglomerativo** empieza con cada elemento como su propio grupo y en cada paso une los dos grupos más cercanos, hasta que queda uno solo. El registro de esas uniones, dibujado como dendrograma, te permite elegir cuántos grupos conservar.

## En palabras sencillas

Imagina que tienes ocho máquinas, cada una descrita por varias mediciones, y quieres saber cuáles se comportan parecido. El análisis de conglomerados agrupa los elementos de modo que los del mismo grupo se parezcan en todas las mediciones a la vez y los de grupos distintos no. Empieza con cada elemento solo, une los dos más parecidos, luego los dos siguientes y así, y un dibujo de árbol muestra el orden de las uniones para que elijas cuántos grupos conservar.

## Cuándo usarlo

- Tienes varias mediciones de cada máquina, herramienta, lote o planta y quieres ver cuáles se comportan parecido.
- Quieres agrupar elementos para una decisión: planes de mantenimiento, niveles de proveedores, familias de producto, cobertura de pruebas.
- No conoces los grupos de antemano. Si los conoces y quieres una regla para asignar elementos nuevos, usa el [análisis discriminante](learn:discriminant-analysis).
- El número de elementos es moderado (hasta unos cientos), así que un árbol de uniones se puede leer.

## Cómo funciona

**1. Estandariza.** Si las variables están en unidades distintas, convierte cada una a z = (x − x̄)/s para que ninguna domine solo por su unidad.

**2. Mide la distancia.** La opción usual es la distancia euclidiana entre elementos estandarizados. Otras son la euclidiana al cuadrado, la Manhattan (la suma de las diferencias absolutas) y la de Pearson, que divide cada diferencia al cuadrado entre la varianza de su variable, una forma de estandarizar dentro de la distancia.

**3. Elige un enlace**, la regla para la distancia entre dos grupos:

- **Enlace simple:** el par de miembros más cercano. Tiende a formar cadenas largas.
- **Enlace completo:** el par más lejano. Da grupos compactos de tamaño parecido.
- **Enlace promedio:** el promedio de todas las distancias entre pares. Un punto medio común, usado en este ejemplo.
- **Método de Ward:** une el par que menos aumenta la suma de cuadrados total dentro de los grupos. Da grupos compactos y parejos.
- **Enlaces centroide y mediana:** la distancia entre los centros de los grupos; el de la mediana pesa igual a ambos grupos sea cual sea su tamaño. Una unión posterior puede llegar a una distancia menor que una anterior, lo que hace el árbol más difícil de leer.
- **Enlace de McQuitty:** la distancia del grupo nuevo a otro es el promedio simple de las distancias de los dos grupos unidos a él.

Todos siguen una misma recursión, la de Lance y Williams (1967), que actualiza las distancias después de cada unión a partir de las de antes. Los enlaces de Ward, centroide y mediana tienen su significado de libro con distancias euclidianas al cuadrado.

**4. Une paso a paso.** En cada paso, une los dos grupos más cercanos y registra la distancia a la que se unieron. Algunos programas reportan también un nivel de similitud, 100 × (1 − d / d_máx), donde d_máx es la mayor distancia entre dos elementos.

**5. Corta el árbol.** Busca un salto grande en la distancia de unión. Detenerte justo antes del salto da grupos compactos por dentro y separados entre sí.

## Cómo hacerlo en StatLab

1. Pon cada medición en su propia columna numérica, una fila por elemento, y, si quieres, una columna que nombre cada elemento (un dado, un lote, un proveedor).
2. Elige **Estadísticas › Multivariado › Conglomerado de observaciones…**, escoge de 2 a 50 **Variables** y, si quieres, las **Etiquetas de las observaciones**. Marca **Estandarizar las variables** cuando están en unidades distintas.
3. Escoge la **Distancia** (euclidiana, euclidiana al cuadrado, Manhattan, Pearson o Pearson al cuadrado) y el **Enlace** (simple, completo, promedio, centroide, mediana, McQuitty o Ward).
4. En **Partición final**, da el **Número de conglomerados** que conservar, o un **Nivel de similitud**: StatLab hace entonces las uniones en orden mientras su similitud sea al menos ese nivel.
5. Presiona **Aceptar**. StatLab lista cada unión con sus niveles de similitud y de distancia, los conglomerados unidos, el número del conglomerado nuevo y su tamaño, y dibuja el dendrograma con los conglomerados finales en color y el corte como una línea punteada. Para la partición final da el tamaño de cada conglomerado, su suma de cuadrados dentro del conglomerado y la distancia promedio y máxima de sus miembros a su centroide, los centroides (y, si se estandarizó, las medias de cada conglomerado en las unidades de los datos), las distancias entre los centroides y el conglomerado de cada elemento. Una fila con un valor faltante en una columna elegida se deja fuera, y el resultado dice cuántas.

StatLab parte del enlace simple, la distancia euclidiana, sin estandarizar y un conglomerado, como el software de calidad habitual. Dos cosas que saber al compararlos. Cuando dos uniones empatan (sus distancias a no más de 10⁻¹² de la mayor distancia una de otra), StatLab une primero el par con los números de fila más bajos, y el conglomerado nuevo conserva el número menor; el software de calidad habitual no dice cómo rompe los empates, así que con distancias empatadas sus uniones pueden llegar en otro orden. Y los enlaces de Ward, centroide y mediana se calculan con la recursión de Lance y Williams sobre la distancia elegida, como también lo hace el software de calidad habitual; con una distancia que no sea la euclidiana al cuadrado pierden su significado de libro, y una unión puede pasar la mayor distancia entre dos elementos, lo que da una similitud menor que 0.

## Ejemplo

Una planta de extrusión trabaja con ocho dados para el mismo perfil. Para planear el mantenimiento, el ingeniero resume cada dado durante el último mes con su desviación promedio de espesor de pared, su rugosidad superficial y su producción:

| Dado | Desviación de pared (mm) | Rugosidad Ra (µm) | Producción (kg/h) |
| --- | --- | --- | --- |
| D1 | 0.046 | 0.92 | 413 |
| D2 | 0.079 | 1.18 | 448 |
| D3 | 0.021 | 1.07 | 424 |
| D4 | 0.113 | 1.75 | 376 |
| D5 | 0.052 | 0.72 | 405 |
| D6 | 0.082 | 0.97 | 465 |
| D7 | 0.082 | 1.15 | 460 |
| D8 | 0.116 | 1.48 | 385 |

Cada variable se estandariza (medias de 0.0739 mm, 1.155 µm y 422.0 kg/h; desviaciones estándar de 0.0328 mm, 0.326 µm y 33.4 kg/h). Con distancia euclidiana y enlace promedio, las uniones son:

| Paso | Se unen | Distancia | Grupos restantes |
| --- | --- | --- | --- |
| 1 | D2 + D7 | 0.382 | 7 |
| 2 | D1 + D5 | 0.683 | 6 |
| 3 | (D2, D7) + D6 | 0.698 | 5 |
| 4 | D4 + D8 | 0.874 | 4 |
| 5 | (D1, D5) + D3 | 1.244 | 3 |
| 6 | (D1, D3, D5) + (D2, D6, D7) | 2.041 | 2 |
| 7 | todos | 3.193 | 1 |

```chart
{"type": "lines", "title": "Distancia de unión en cada paso (enlace promedio)", "x": ["7", "6", "5", "4", "3", "2", "1"], "series": [{"name": "Distancia de unión", "y": [0.382, 0.683, 0.698, 0.874, 1.244, 2.041, 3.193]}], "xLabel": "Grupos después de la unión", "yLabel": "Distancia"}
```

La distancia sube despacio hasta 1.244 y luego salta a 2.041. Deteniéndose en tres grupos:

| Grupo | Dados | Desviación de pared | Rugosidad | Producción |
| --- | --- | --- | --- | --- |
| 1 | D1, D3, D5 | 0.040 mm | 0.90 µm | 414 kg/h |
| 2 | D2, D6, D7 | 0.081 mm | 1.10 µm | 458 kg/h |
| 3 | D4, D8 | 0.115 mm | 1.62 µm | 381 kg/h |

El grupo 1 reúne dados precisos y lisos con producción normal. El grupo 2 produce más rápido, pero con más desviación de pared, probablemente un ajuste de velocidad que conviene revisar. El grupo 3 es peor en las tres medidas: los dados desgastados, primeros en la fila para reacondicionar. Con enlace completo y enlace simple salen los mismos tres grupos con estos datos, lo que da más confianza. En StatLab, estas opciones (estandarizado, euclidiana, enlace promedio, 3 conglomerados) dan las mismas uniones, con niveles de similitud desde 89.9034 para D2 y D7 hasta 15.4993 en la última unión.

## Cómo interpretar los resultados

### En palabras sencillas

Los dados forman tres grupos. Tres dados son precisos y lisos con producción normal. Tres trabajan más rápido pero con paredes que varían más, lo que apunta a un ajuste de velocidad que conviene revisar. Los últimos dos, D4 y D8, son peores en las tres mediciones: son los dados gastados y los primeros para reacondicionar. Los grupos no cambiaron al cambiar la regla de unión, lo que los hace más creíbles.

### Los detalles

- **Busca el salto grande en la distancia de unión.** Marca el número natural de grupos.
- **Describe cada grupo en unidades originales.** Las medias de cada variable por grupo convierten la agrupación en una historia de ingeniería.
- **Revisa la estabilidad.** Repite con otro enlace u otra distancia. Los grupos que resisten el cambio son reales; los que no, son frágiles.
- **Recuerda que el análisis siempre encuentra grupos.** Hasta datos aleatorios producen un árbol. Pregúntate si los grupos tienen sentido físico.

## Errores comunes

- **Agrupar datos sin estandarizar.** La producción en kg/h, con valores en cientos, decidiría sola los grupos.
- **Fijar el número de grupos antes de mirar.** Deja que las distancias de unión y el significado de los grupos te guíen.
- **Incluir variables redundantes.** Tres medidas casi idénticas de rugosidad cuentan la rugosidad tres veces. Usa primero el [conglomerado de variables](learn:cluster-variables) o los [componentes principales](learn:principal-components).
- **Confiar ciegamente en el enlace simple.** Puede encadenar elementos distintos a través de una serie de vecinos cercanos.

## Preguntas frecuentes

### ¿Qué es un dendrograma?

Un diagrama de árbol de las uniones: los elementos en un eje y la distancia (o similitud) de unión en el otro. Cada unión es una barra a la altura en que se juntaron dos grupos. Cortar el árbol a una altura da los grupos.

### ¿Qué enlace uso?

El enlace promedio y el método de Ward son buenas opciones por omisión. Usa el enlace completo para grupos compactos de tamaño parecido. Evita el enlace simple, salvo que busques cadenas o valores atípicos.

### ¿En qué se diferencia de k-medias?

K-medias necesita el número de grupos de antemano y mueve elementos entre grupos para minimizar la dispersión interna. El método jerárquico construye todo el árbol, así que eliges el número después, pero un elemento no puede cambiar de grupo una vez unido.

### ¿Puedo agrupar observaciones con variables categóricas?

No con distancia euclidiana. Usa una distancia pensada para datos mixtos, como la de Gower, o recodifica las categorías con cuidado.
