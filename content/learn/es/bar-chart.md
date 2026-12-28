---
title: Gráfica de barras: cuándo usarla y cómo leerla bien
description: Cómo una gráfica de barras compara conteos o totales entre categorías, por qué las barras empiezan en cero, conteos contra tasas y un ejemplo de desecho.
slug: grafica-de-barras
category: graphs
tools: graph.bar
related: pareto-chart, pie-chart, histogram, interval-plot, tally, heatmap
updated: 2026-12-02
---

Una **gráfica de barras** compara un número entre categorías con una barra por categoría, de largo proporcional al valor. Las categorías pueden ser líneas, turnos, tipos de defecto, proveedores o meses; el valor suele ser un conteo, un total o una tasa. Como las personas comparan con mucha exactitud largos sobre una base común, la gráfica de barras es la forma más confiable de mostrar en qué difieren las categorías.

## En palabras sencillas

Una gráfica de barras le da a cada categoría, como una línea, un turno o un proveedor, una barra tan larga como su número, todas paradas sobre el mismo piso. Las personas comparan longitudes lado a lado muy bien, así que las barras dejan ver fácilmente qué categoría es la mayor y por cuánto. Revisa dos cosas antes de creerle a una gráfica de barras: si las barras empiezan en cero y qué cuentan exactamente.

## Cuándo usarla

- Comparas conteos o totales entre categorías: desecho por línea, quejas por producto, tiempo muerto por causa.
- Muestras una tasa por categoría, como defectos por cada mil piezas, siempre que todas las tasas usen la misma base.
- Quieres mostrar partes de un todo con muchas categorías, donde una [gráfica circular](learn:pie-chart) tendría demasiadas rebanadas.
- Para causas de un problema ordenadas por tamaño, usa su forma especializada, el [diagrama de Pareto](learn:pareto-chart).

No uses una gráfica de barras para la distribución de una medición continua; eso es un [histograma](learn:histogram). Y para medias de grupos, una [gráfica de intervalos](learn:interval-plot) o una [gráfica de valores individuales](learn:individual-value-plot) muestran la incertidumbre que una barra esconde.

## Cómo funciona

1. Lista las categorías y el valor de cada una: un conteo de filas (como en un [recuento de variables individuales](learn:tally)), o una suma, media o tasa de otra columna.
2. Dibuja una barra por categoría sobre una base común en cero, con espacios entre barras para indicar que las categorías son distintas.
3. Ordena las barras con sentido: en su orden natural cuando lo tienen (días, meses, turnos); si no, por tamaño.
4. Con dos variables de categoría, dibuja barras agrupadas (lado a lado) para comparar dentro de cada grupo, o barras apiladas para mostrar totales y su composición.

La base debe ser cero. El ojo lee el largo de una barra como su valor, así que una gráfica de barras cuyo eje empieza arriba de cero distorsiona todas las proporciones.

## Ejemplo

Una planta tiene cinco líneas de ensamble. El reporte de desecho de octubre lista las unidades desechadas por línea:

| Línea | Unidades desechadas | Unidades producidas | Desecho por cada 1,000 producidas |
| --- | --- | --- | --- |
| L1 | 198 | 41,000 | 4.83 |
| L2 | 212 | 44,500 | 4.76 |
| L3 | 240 | 58,200 | 4.12 |
| L4 | 205 | 39,800 | 5.15 |
| L5 | 225 | 46,100 | 4.88 |

```chart
{"type": "bar", "title": "Unidades desechadas por línea, octubre", "categories": ["L1", "L2", "L3", "L4", "L5"], "values": [198, 212, 240, 205, 225], "yLabel": "Unidades desechadas"}
```

Por conteo, L3 parece la peor, con 240 unidades desechadas. Pero L3 también fue la que más produjo: 58,200 unidades, 42% más que L1. Al dividir entre la producción se obtiene la tasa de desecho, que cuenta otra historia:

```chart
{"type": "bar", "title": "Desecho por cada 1,000 unidades producidas, octubre", "categories": ["L1", "L2", "L3", "L4", "L5"], "values": [4.83, 4.76, 4.12, 5.15, 4.88], "yLabel": "Desecho por cada 1,000 unidades"}
```

L3 tiene la tasa más baja (4.12 por mil) y L4 la más alta (5.15), frente a una tasa de planta de 1,080 / 229,600 = 4.70 por mil. Cuál gráfica es la correcta depende de la pregunta. Para reducir el costo total del desecho importan los conteos, y L3 es la que más aporta. Para saber qué línea trabaja peor, compara tasas, y L4 es la que destaca.

Ahora supón que alguien vuelve a dibujar la gráfica de conteos con el eje vertical empezando en 190 para "acercar". La barra de L3 mide 240 − 190 = 50 unidades y la de L1 198 − 190 = 8 unidades, así que L3 parece 6.25 veces peor que L1. La proporción real es 240 / 198 = 1.21. Las diferencias son moderadas, y una gráfica con base en cero las muestra así.

## Cómo interpretar los resultados

### En palabras sencillas

Por cantidad, la línea L3 desechó más que las demás, 240 unidades, pero también fue la que más produjo. Por cada mil unidades producidas, L3 es la mejor línea, con 4.12, y L4 la peor, con 5.15. Así que la gráfica correcta depende de la pregunta: para bajar el costo total del desperdicio, empieza por L3; para encontrar la línea que trabaja peor, mira L4. Y si las barras no empiezan en cero, L3 puede verse seis veces peor que L1 cuando solo es cerca de una quinta parte peor.

### Los detalles

- **Compara largos contra la base común.** Revisa que el eje empiece en cero antes de leer proporciones.
- **Pregúntate qué cuentan las barras.** Unidades, costo, eventos y tasas pueden ordenar las mismas categorías de forma distinta.
- **Revisa la base de cada tasa.** Una tasa solo compara con justicia cuando el denominador de cada categoría está indicado y tiene un significado similar (por unidad producida, por hora, por lote).
- **Mira la diferencia entre barras frente al azar.** Diferencias pequeñas entre conteos, como 198 contra 212, pueden ser ruido. Una [gráfica P](learn:p-chart) o una [prueba de 2 proporciones](learn:two-proportions-test) te dicen si una diferencia de tasas supera la variación aleatoria.

## Errores comunes

- **Recortar el eje.** Una base arriba de cero exagera las diferencias, como muestra el ejemplo. Si las diferencias pequeñas importan, grafica las diferencias mismas o usa puntos en lugar de barras.
- **Comparar conteos cuando la exposición difiere.** Las líneas, turnos o meses con más producción tendrán más defectos.
- **Barras 3D y sombras.** La perspectiva dificulta leer las barras contra el eje y no añade información.
- **Barras de medias de muestras pequeñas.** Una barra de una media esconde la dispersión y la cantidad de valores. Muestra los datos o un intervalo.
- **Categorías en orden arbitrario.** Ordena por tamaño las categorías sin orden natural, para que se vea la jerarquía.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de barras y un histograma?

Una gráfica de barras compara categorías separadas, así que las barras van separadas y se pueden ordenar. Un histograma muestra cómo se distribuye una medición continua en intervalos contiguos, así que sus barras se tocan y siguen la escala.

### ¿Cuándo conviene más un diagrama de Pareto?

Cuando las categorías son causas o tipos de defecto y quieres enfocarte en las pocas más grandes. Un [diagrama de Pareto](learn:pareto-chart) ordena las barras de mayor a menor y añade una línea de porcentaje acumulado.

### ¿Las gráficas de barras siempre deben empezar en cero?

Sí. El largo de una barra se lee como su valor, así que una base distinta de cero distorsiona cada comparación. Si necesitas mostrar diferencias pequeñas, grafica las diferencias o usa una gráfica de puntos con un eje angosto.

### ¿Uso barras verticales u horizontales?

Cualquiera. Las barras horizontales dejan espacio para nombres de categoría largos, como descripciones de defectos; las verticales van bien con categorías de tiempo como los meses.
