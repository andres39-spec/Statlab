---
title: Desapilar una columna: una columna por cada grupo
description: Cómo desapilar una columna en StatLab: separa los valores en una columna por grupo, como una por cavidad, máquina u operador.
slug: desapilar-columna
category: data
tools: data.unstack
related: stack-columns, sort-data, paired-t-test, correlation, recode-values
updated: 2026-12-02
---

**Desapilar** divide una columna de valores en varias columnas, una por grupo, usando una segunda columna que dice a qué grupo pertenece cada valor. Es lo contrario de [apilar](learn:stack-columns): una columna de pesos con una columna de cavidad al lado se vuelve *Peso_1*, *Peso_2*, *Peso_3*. Úsalo cuando una herramienta, un reporte o tus propios ojos necesiten los grupos lado a lado.

## En palabras sencillas

Desapilar divide una columna de valores en varias, una por grupo, usando una segunda columna que dice a qué grupo pertenece cada valor, como repartir un montón de cartas en un casillero por nombre. Una columna de pesos con el número de cavidad junto a cada uno se vuelve una columna de pesos por cavidad. Es lo contrario de apilar, y ayuda cuando una herramienta, un reporte o tus propios ojos necesitan los grupos lado a lado.

## Cuándo usarlo

- Quieres ver los valores de cada grupo uno junto al otro, por ejemplo para comparar cavidades o cabezales de un vistazo.
- La hoja de cálculo de un colega o una plantilla de reporte espera una columna por máquina, cavidad o proveedor.
- Una herramienta necesita los grupos en columnas separadas, como una [prueba t pareada](learn:paired-t-test) sobre dos columnas o una [correlación](learn:correlation) entre dos grupos medidos en las mismas ocasiones.
- Quieres copiar rápido los valores de un grupo sin filtrar.

Para la mayoría de las comparaciones entre grupos (gráficas de caja por grupo, ANOVA, pruebas de 2 muestras) la forma apilada ya es la correcta y no necesitas desapilar.

## Cómo hacerlo en StatLab

1. Selecciona una celda de la columna de valores. El diálogo parte de ella.
2. Elige **Datos › Desapilar columna…**.
3. Revisa la **Columna a desapilar**: la columna de valores.
4. Elige **Grupos (subíndices)**: la columna que dice a qué grupo pertenece cada fila. Cada valor distinto de ella se vuelve una columna nueva.
5. Presiona **Aceptar**. Resultados anota cuántas columnas se hicieron, y <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

Cómo se arman las columnas nuevas:

- Van después de la última columna en uso, **en el orden en que aparece cada grupo por primera vez** en la columna de grupos, no en orden alfabético ni numérico.
- Cada una se llama como la columna original más el grupo: *Peso_1*, *Peso_A*. Si el nombre ya existe, se le agrega un número.
- Dentro de cada columna nueva los valores conservan su orden original de arriba abajo.
- **Las filas sin grupo se omiten.** Un faltante en la columna de grupos significa que la fila no se puede ubicar.
- **Los faltantes en la columna de valores se conservan** en su grupo, como \*.
- Las columnas originales se quedan como estaban.

## Ejemplo

Un molde de inyección de 3 cavidades produce clips. Una técnica pesa doce clips (g) y anota el número de cavidad grabado en cada uno. Un clip de la cavidad 2 se rompió antes de pesarlo, y en otro clip el número de cavidad no se podía leer.

Antes:

| C1 Cavidad | C2 Peso |
| --- | --- |
| 1 | 18.42 |
| 2 | 18.61 |
| 3 | 18.37 |
| 1 | 18.45 |
| 2 | 18.66 |
| 3 | 18.35 |
| 1 | 18.41 |
| 2 | \* |
| 3 | 18.39 |
| \* | 18.52 |
| 1 | 18.44 |
| 2 | 18.63 |

En **Datos › Desapilar columna…** elige Peso como **Columna a desapilar** y Cavidad como **Grupos (subíndices)**. Resultados: *Se desapiló C2 Peso en 3 columnas.*

Las columnas nuevas (C1 y C2 no cambian):

| C3 Peso_1 | C4 Peso_2 | C5 Peso_3 |
| --- | --- | --- |
| 18.42 | 18.61 | 18.37 |
| 18.45 | 18.66 | 18.35 |
| 18.41 | \* | 18.39 |
| 18.44 | 18.63 | |

La cavidad 1 tiene cuatro pesos. La cavidad 2 tiene cuatro entradas, una de ellas faltante. La cavidad 3 tiene tres. El clip con la cavidad ilegible (18.52 g) no aparece en ninguna columna nueva, porque no se puede asignar a una cavidad.

Lado a lado, el patrón es claro: los clips de la cavidad 2 promedian 18.63 g, contra 18.43 g de la cavidad 1 y 18.37 g de la cavidad 3.

```chart
{"type": "boxplot", "title": "Peso del clip por cavidad", "groups": [{"name": "Peso_1", "values": [18.42, 18.45, 18.41, 18.44]}, {"name": "Peso_2", "values": [18.61, 18.66, 18.63]}, {"name": "Peso_3", "values": [18.37, 18.35, 18.39]}], "yLabel": "Peso (g)"}
```

La cavidad 2 merece una revisión: una entrada más grande, una zona más caliente o un inserto gastado harían clips más pesados.

## Cómo interpretar los resultados

### En palabras sencillas

Los pesos ahora están en una columna por cavidad: cuatro para la cavidad 1, cuatro para la cavidad 2, uno de ellos faltante, y tres para la cavidad 3. El clip con el número de cavidad ilegible no aparece en ninguna, porque no se le puede asignar. Revisa que el número de columnas nuevas sea igual al número de cavidades; una de más suele significar un código de grupo escrito de dos formas. Lado a lado, los clips de la cavidad 2 pesan más, unos 18.63 g contra 18.43 y 18.37, así que revisa su entrada, su temperatura y el desgaste de su inserto.

### Los detalles

- **Revisa cuántas columnas nuevas hay.** Es igual al número de valores distintos del grupo. Una de más suele indicar un código inconsistente en la columna de grupos, como `Cav 2` junto a `2`.
- **Suma los valores.** Entre todas, las columnas nuevas deben tener cada fila que tiene grupo. Aquí 4 + 4 + 3 = 11 de las 12 filas; la que falta no tiene cavidad.
- **Busca \* en las columnas nuevas.** Son mediciones faltantes, no espacio vacío. Las celdas vacías al final de una columna más corta son solo el final de esa columna.

## Errores comunes

- **Leer las filas de las columnas nuevas como pareadas.** En el ejemplo, la fila 1 de Peso_1 y la fila 1 de Peso_2 no son el mismo disparo del molde; solo son el primer clip de cada cavidad en el registro. Trata las filas como pares solo si los datos de verdad son pareados, por ejemplo un clip de cada cavidad por disparo, registrados en el mismo orden.
- **Códigos de grupo que solo difieren en la escritura.** `Línea A`, `línea A` y `Línea-A` son tres grupos distintos. Límpialos antes con [Recodificar valores](learn:recode-values).
- **Esperar las columnas ordenadas.** Las columnas nuevas siguen el orden en que aparece cada grupo por primera vez. Si quieres Cavidad 1, 2, 3 en ese orden, asegúrate de que una fila de la cavidad 1 vaya primero, u [ordena](learn:sort-data) por la columna de grupos antes de desapilar.
- **Perder filas sin grupo.** Las filas con grupo faltante se omiten sin aviso. Cuéntalas antes de desapilar, por ejemplo con `NMISS(Cavidad)` en la [supercalculadora](learn:super-calculator).

## Preguntas frecuentes

### ¿Qué diferencia hay entre apilar y desapilar?

Apilar convierte varias columnas en una columna de valores más una columna de grupos. Desapilar convierte una columna de valores más una columna de grupos en una columna por grupo. Una deshace a la otra.

### ¿La columna de grupos puede tener texto, números o fechas?

Cualquiera de ellos. Cada valor distinto se vuelve un grupo, y su nombre aparece en el nombre de la columna nueva, como *Peso_A* o *Peso_3*.

### ¿Por qué algunas columnas nuevas son más cortas que otras?

Cada grupo recibe tantos valores como filas tenía. Los grupos no necesitan tener el mismo tamaño.

### ¿Desapilar cambia las columnas originales?

No. Las columnas de valores y de grupos se quedan como estaban.
