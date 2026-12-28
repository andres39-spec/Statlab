---
title: Diagrama de Pareto: cómo hacerlo y encontrar los pocos vitales
description: Cómo construir un diagrama de Pareto con conteos de defectos, leer la línea de porcentaje acumulado, ponderar las categorías por costo y evitar errores comunes.
slug: diagrama-de-pareto
category: quality-tools
tools: stat.quality.pareto
related: cause-and-effect-diagram, bar-chart, root-cause-analysis-tools, concentration-chart, dmaic-explained
updated: 2026-12-02
---

Un **diagrama de Pareto** es una gráfica de barras de categorías de problemas, ordenadas de la más frecuente a la menos frecuente, con una línea que muestra el porcentaje acumulado. Responde una sola pregunta: ¿qué pocas categorías forman la mayor parte del problema? La idea viene del economista Vilfredo Pareto, y Joseph Juran la llevó al trabajo de calidad como "los pocos vitales y los muchos útiles".

## En palabras sencillas

La mayoría de los problemas tienen muchas causas, pero unas cuantas suelen explicar la mayor parte del daño, como los pocos cuartos que juntan la mayor parte del polvo en una casa. Una gráfica de Pareto ordena las categorías de un problema de la más grande a la más pequeña como barras, y añade una línea que lleva el total acumulado, para que veas de un vistazo cuáles pocas atacar primero.

## Cuándo usarlo

- Tienes una lista de defectos, quejas, motivos de paro o códigos de desperdicio y necesitas decidir por dónde empezar.
- Estás eligiendo un proyecto de mejora y quieres que la decisión se apoye en datos, no en opiniones.
- Quieres mostrarle a un equipo o a un gerente dónde están las pérdidas, en una sola imagen.
- Hiciste un cambio y quieres comparar la distribución de problemas antes y después.

## Cómo funciona

1. **Define el periodo y la fuente.** Por ejemplo, todos los rechazos de inspección final en octubre. Todos los conteos deben venir del mismo alcance.
2. **Cuenta por categoría.** Usa categorías que no se traslapen, para que cada defecto caiga en una sola barra.
3. **Ordena de mayor a menor.** Junta las categorías pequeñas en "Otros" y muéstrala al final.
4. **Agrega porcentajes.** La participación de cada barra es su conteo dividido entre el total. El porcentaje acumulado suma las participaciones de izquierda a derecha.

```formula
Participación = conteo / total × 100%
% acumulado (barra j) = (conteo₁ + … + conteoⱼ) / total × 100%
```

5. **Pondera los conteos cuando engañan.** Un defecto barato y frecuente puede importar menos que uno raro y caro. Multiplica cada conteo por su costo (o por una calificación de severidad) y vuelve a ordenar.

La "regla 80/20" (cerca del 80% del efecto viene de cerca del 20% de las causas) es una regla práctica, no una ley. Lo que importa es si unas pocas barras sobresalen, sin importar la proporción exacta.

## Ejemplo

Una planta de moldeo inspecciona carcasas de plástico para un electrodoméstico pequeño antes de embarcar. En un mes, los inspectores rechazan 313 carcasas.

| Defecto | Conteo | Participación | Acumulado |
| --- | --- | --- | --- |
| Pieza incompleta | 142 | 45.4% | 45.4% |
| Rebaba | 87 | 27.8% | 73.2% |
| Rechupes | 41 | 13.1% | 86.3% |
| Rayones | 23 | 7.3% | 93.6% |
| Color equivocado | 11 | 3.5% | 97.1% |
| Otros | 9 | 2.9% | 100.0% |

```chart
{"type": "pareto", "title": "Diagrama de Pareto de carcasas rechazadas por defecto", "categories": ["Pieza incompleta", "Rebaba", "Rechupes", "Rayones", "Color equivocado", "Otros"], "counts": [142, 87, 41, 23, 11, 9], "yLabel": "Carcasas rechazadas"}
```

Las piezas incompletas y la rebaba juntas son el 73.2% de los rechazos. Eso dirige al equipo hacia el proceso de moldeo.

Sin embargo, el costo de un rechazo no es igual para todos los defectos. Las piezas incompletas, los rechupes y los colores equivocados se detectan en la prensa y el material se muele para reusarlo (unos $0.90 por pieza). La rebaba se recorta y la pieza se conserva ($0.40). Los rayones ocurren después de pintar las carcasas, así que una carcasa rayada se desecha con todo su valor agregado ($6.50). Los rechazos variados de "Otros" cuestan en promedio $1.00. Al multiplicar los conteos por el costo, el orden cambia:

| Defecto | Costo | Participación | Acumulado |
| --- | --- | --- | --- |
| Rayones | $149.50 | 40.6% | 40.6% |
| Pieza incompleta | $127.80 | 34.7% | 75.4% |
| Rechupes | $36.90 | 10.0% | 85.4% |
| Rebaba | $34.80 | 9.5% | 94.9% |
| Color equivocado | $9.90 | 2.7% | 97.6% |
| Otros | $9.00 | 2.4% | 100.0% |

```chart
{"type": "pareto", "title": "Diagrama de Pareto del costo de rechazos por defecto", "categories": ["Rayones", "Pieza incompleta", "Rechupes", "Rebaba", "Color equivocado", "Otros"], "counts": [149.5, 127.8, 36.9, 34.8, 9.9, 9.0], "yLabel": "Costo (USD)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Dos de los seis defectos, las piezas incompletas y la rebaba, suman 73% de las carcasas rechazadas, y las piezas incompletas solas son 45%. Contar el costo en vez del número cambia el orden: los rayones son solo 7% de los rechazos pero 41% del dinero perdido, porque una carcasa rayada se desecha después de pintarla. Las piezas incompletas quedan arriba en ambas vistas, así que son un primer proyecto seguro en las prensas. Los rayones merecen su propio proyecto en pintura y empaque. Lo siguiente es desglosar las piezas incompletas por prensa, molde o turno, y listar sus posibles causas.

### Los detalles

- **Busca el quiebre.** En el diagrama de conteos, las dos primeras barras son altas y el resto son bajas. La línea acumulada sube con fuerza y luego se aplana. Ese quiebre separa a los pocos vitales del resto.
- **Lee la línea acumulada en el quiebre.** Dos defectos de seis causan el 73.2% de los rechazos. Eliminar solo las piezas incompletas quitaría el 45.4%.
- **Revisa si el orden se mantiene por costo.** Los rayones son solo el 7.3% del conteo pero el 40.6% del costo. Las piezas incompletas siguen arriba en ambas vistas, así que son un primer proyecto seguro. Los rayones merecen un segundo proyecto, en el área de pintura y empaque y no en la prensa.
- **Baja un nivel.** Un diagrama de Pareto ordena categorías; no las explica. Haz un segundo diagrama de las piezas incompletas por prensa, cavidad del molde o turno, y luego usa un [diagrama de causa y efecto](learn:cause-and-effect-diagram) para listar las causas posibles.

## Errores comunes

- **Categorías que se traslapan.** Si "cosmético" y "rayón" son categorías distintas, la misma pieza puede contarse dos veces y las participaciones dejan de significar algo.
- **Una barra de "Otros" grande.** Cuando "Otros" es mayor que las barras principales, las categorías son demasiado finas o están mal definidas. Divide "Otros" en categorías reales.
- **Mezclar periodos o volúmenes.** Comparar 313 rechazos en octubre con 250 en noviembre no dice nada si en noviembre se hizo la mitad de piezas. Compara tasas, como rechazos por cada mil piezas.
- **Contar síntomas como causas.** "Pieza incompleta" es un síntoma. El diagrama de Pareto te dice qué síntoma estudiar, no por qué ocurre.
- **Quedarse en el primer diagrama.** Un solo diagrama de Pareto rara vez lleva a una causa. Desglosa la barra principal por máquina, lote de material o ubicación, por ejemplo con una [gráfica de concentración](learn:concentration-chart).

## Preguntas frecuentes

### ¿Qué es la regla 80/20?

Es la observación de que una pequeña parte de las causas suele explicar la mayor parte de un efecto, como que el 20% de los tipos de defecto cause el 80% de los rechazos. Los números son aproximados. En algunos datos la división es 60/40, en otros 90/10. El diagrama de Pareto muestra la división real de tus datos.

### ¿Cuántas categorías debe tener un diagrama de Pareto?

Normalmente de 5 a 10. Menos de 4 hace que el diagrama no sirva de mucho; más de unas 10 lo vuelve difícil de leer. Agrupa las categorías más pequeñas en "Otros".

### ¿Por qué "Otros" siempre es la última barra?

Porque es un conjunto de categorías pequeñas, no una categoría propia. Ponerla al final, aunque sea mayor que la barra anterior, mantiene la atención en las categorías reales de la izquierda.

### ¿Uso conteos o costo?

Empieza con conteos, porque son fáciles de reunir y verificar. Agrega un diagrama ponderado por costo cuando los defectos difieran mucho en costo o severidad. Si los dos diagramas no coinciden, discute ambos con el equipo antes de elegir un proyecto.

### ¿Qué diferencia hay entre un diagrama de Pareto y un histograma?

Un histograma muestra la distribución de una medición, con las barras en orden numérico a lo largo del eje. Un diagrama de Pareto muestra conteos de categorías, con las barras ordenadas por tamaño. Para categorías con un orden natural, usa una [gráfica de barras](learn:bar-chart).
