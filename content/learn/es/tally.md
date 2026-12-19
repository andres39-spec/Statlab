---
title: Recuento de variables: conteos, porcentajes y acumulados
description: Cómo un recuento cuenta cada categoría de una columna, con porcentajes, porcentajes acumulados y faltantes, y un ejemplo de devoluciones en garantía.
slug: recuento-de-variables
category: hypothesis-tests
tools: stat.tables.tally
related: pareto-chart, cross-tabulation-chi-square, chi-square-goodness-of-fit-test, bar-chart, recode-values, descriptive-statistics
updated: 2026-12-02
---

Un **recuento** cuenta cuántas veces aparece cada valor distinto en una columna. Para cada categoría puede mostrar el conteo, el conteo acumulado, el porcentaje y el porcentaje acumulado. Es la estadística descriptiva de los datos categóricos: tipos de defecto, códigos de motivo, turnos, proveedores o números enteros pequeños como defectos por unidad. No incluye ninguna prueba, pero suele ser el primer paso antes de un [diagrama de Pareto](learn:pareto-chart), una [prueba de bondad de ajuste de chi-cuadrada](learn:chi-square-goodness-of-fit-test) o una [tabulación cruzada](learn:cross-tabulation-chi-square).

## En palabras sencillas

Un conteo de frecuencias cuenta cuántas veces aparece cada valor distinto en una columna, como un maestro que cuenta las manos levantadas para cada respuesta. Para cada categoría también puede mostrar su proporción del total y un total acumulado. Es la primera mirada a categorías como tipos de defecto, códigos de motivo o proveedores, y a menudo el paso previo a una gráfica que las ordena por tamaño.

## Cuándo usarlo

- Tienes una columna de categorías (códigos de texto o números) y necesitas saber con qué frecuencia aparece cada una.
- Quieres revisar la captura de datos: un recuento lista cada forma distinta de escribir un valor, así que los errores de dedo y los códigos inconsistentes salen a la vista de inmediato.
- Necesitas conteos y porcentajes para un reporte, o la entrada para un diagrama de Pareto o una gráfica de barras.
- Quieres la distribución de un conteo discreto, como el número de fallas por rollo, antes de ajustar un modelo.

## Cómo funciona

Para una columna con N valores no faltantes, ordena los valores distintos (alfabéticamente si son texto, numéricamente si son números) y para cada valor v:

- **Conteo**: el número de filas iguales a v.
- **Conteo acumulado**: la suma corrida de los conteos hasta v.
- **Porcentaje**: 100 × conteo / N.
- **Porcentaje acumulado**: 100 × conteo acumulado / N.

```formula
Porcentajeₖ = 100 · conteoₖ / N,      Porcentaje acumuladoₖ = 100 · (conteo₁ + … + conteoₖ) / N
```

Los valores faltantes (que se muestran como \*) se cuentan aparte y quedan fuera de N, así que los porcentajes describen las filas que tienen un valor. Si quieres la fracción de todas las filas, incluidas las faltantes, divide entre el número total de filas.

Un recuento de varias columnas da una tabla por columna. Para contar combinaciones de dos variables, como tipo de defecto por turno, usa una tabulación cruzada.

## Ejemplo

Un fabricante de aspiradoras de mano inalámbricas registra cada unidad devuelta en garantía con un código de motivo. El ingeniero de calidad quiere saber dónde enfocarse. El registro de devoluciones de un trimestre tiene 66 filas.

El primer recuento muestra un problema en los datos: junto a 19 filas de "Batería no carga" hay 2 filas de "batería no carga" en minúsculas, que el recuento cuenta como una categoría aparte. Después de unir las dos formas con [recodificar valores](learn:recode-values), el recuento queda así:

| Motivo | Conteo | Conteo acum. | Porcentaje | Porc. acum. |
| --- | --- | --- | --- | --- |
| Batería no carga | 21 | 21 | 32.81 | 32.81 |
| Cerradura rota | 9 | 30 | 14.06 | 46.88 |
| Daño cosmético | 8 | 38 | 12.50 | 59.38 |
| Faltan piezas | 4 | 42 | 6.25 | 65.63 |
| Otro | 3 | 45 | 4.69 | 70.31 |
| Ruido del motor | 12 | 57 | 18.75 | 89.06 |
| Sin falla encontrada | 7 | 64 | 10.94 | 100.00 |
| N = 64 | N\* = 2 | | | |

Dos devoluciones no tienen motivo registrado (N\* = 2), así que los porcentajes son de las 64 devoluciones con motivo.

En orden alfabético, las columnas acumuladas son solo una suma corrida. Si ordenas los mismos conteos de mayor a menor, obtienes el orden que usa un diagrama de Pareto, y entonces el porcentaje acumulado cobra sentido: los dos primeros motivos, batería y ruido del motor, suman 51.56% de las devoluciones, y los tres primeros 65.63%.

```chart
{"type": "pareto", "title": "Devoluciones en garantía por motivo", "categories": ["Batería no carga", "Ruido del motor", "Cerradura rota", "Daño cosmético", "Sin falla encontrada", "Faltan piezas", "Otro"], "counts": [21, 12, 9, 8, 7, 4, 3], "yLabel": "Devoluciones"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Las quejas de batería encabezan con 21 de las 64 devoluciones que tienen motivo, cerca de un tercio, así que empieza ahí la búsqueda de causas: el cargador, el proveedor de baterías, el circuito de carga. El ruido del motor va segundo, y los dos juntos suman poco más de la mitad. Siete devoluciones, 11%, no mostraron falla, lo que a menudo apunta a instrucciones poco claras o a una prueba que no reproduce cómo usan el producto los clientes. Dos devoluciones no tienen motivo registrado. Antes de leer cualquier conteo, revisa la lista de categorías en busca de duplicados como mayúsculas distintas, y pondera los conteos por costo antes de fijar prioridades.

### Los detalles

- **Empieza por N\* y la lista de categorías.** Categorías inesperadas, formas casi iguales de escribir lo mismo y muchos faltantes son problemas de calidad de datos que hay que corregir antes de cualquier análisis.
- **El conteo más grande es el primer objetivo.** Un tercio de todas las devoluciones son quejas de batería. Ahí es donde el trabajo de causa raíz rinde más: revisa el cargador, el proveedor de las baterías y el circuito de carga.
- **"Sin falla encontrada" es una categoría que hay que vigilar.** 7 unidades (10.9%) regresaron sin un defecto confirmado. Suelen apuntar a instrucciones poco claras o a una prueba que no reproduce el uso del cliente, y cuestan lo mismo de atender que las fallas reales.
- **Los conteos no son costos.** Una cerradura rota es barata de reparar; un cambio de batería no. Pondera el recuento por el costo de cada devolución al decidir prioridades.
- **Compara periodos con cuidado.** Si el próximo trimestre hay 15 devoluciones por batería, es una baja solo si el número de unidades en el campo fue parecido. Convierte a tasas para comparar en el tiempo.

## Errores comunes

- **Confiar en las categorías tal como se capturaron.** Mayúsculas, espacios de más y sinónimos ("motor ruidoso", "ruido del motor") dividen una categoría en varias. Primero haz el recuento, luego recodifica.
- **Leer el porcentaje acumulado en orden alfabético.** Solo tiene sentido cuando las categorías están ordenadas por conteo, como en un diagrama de Pareto, o tienen un orden natural, como los conteos numéricos.
- **Olvidar los faltantes.** Dos motivos faltantes de 66 es poco; veinte cambiarían el panorama. Reporta N\* junto con el recuento.
- **Dejar que "Otro" crezca.** Cuando "Otro" se vuelve una de las categorías más grandes, divídelo en códigos reales.

## Preguntas frecuentes

### ¿Qué diferencia hay entre un recuento y un diagrama de Pareto?

Un recuento es la tabla de conteos y porcentajes en el orden de las categorías. Un diagrama de Pareto ordena los mismos conteos de mayor a menor, los dibuja como barras y agrega una línea de porcentaje acumulado, para que destaquen las pocas categorías más grandes.

### ¿Puedo hacer el recuento de una columna numérica?

Sí. Cada número distinto se vuelve una categoría, lo que sirve para conteos pequeños como defectos por unidad o número de intentos. Para mediciones continuas es más útil un [histograma](learn:histogram), porque casi todos los valores son distintos.

### ¿Los faltantes entran en los porcentajes?

No en los porcentajes que se describen aquí: se dividen entre N, el número de valores no faltantes, y el conteo de faltantes se reporta como N\*. Di qué base usas cuando reportes porcentajes.

### ¿Cómo pruebo si los conteos coinciden con proporciones esperadas?

Usa la [prueba de bondad de ajuste de chi-cuadrada](learn:chi-square-goodness-of-fit-test). Compara los conteos del recuento con los esperados según proporciones iguales o históricas.
