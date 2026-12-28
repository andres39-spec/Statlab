---
title: Apilar columnas: de una columna por grupo a datos apilados
description: Cómo apilar varias columnas en una sola en StatLab, con una columna de grupos que dice de dónde vino cada valor, lista para comparar grupos.
slug: apilar-columnas
category: data
tools: data.stack
related: unstack-column, two-sample-t-test, one-way-anova, boxplot, import-data
updated: 2026-12-02
---

**Apilar** pone varias columnas una debajo de otra en una sola columna nueva, y puede agregar una segunda columna que diga de qué columna original viene cada valor. Convierte datos *anchos*, con una columna por grupo (*Antes*, *Después*; *Proveedor A*, *Proveedor B*, *Proveedor C*), en datos *apilados*, con una columna de valores y una columna con el nombre del grupo. La mayoría de las herramientas estadísticas, desde una [gráfica de caja](learn:boxplot) por grupo hasta el [ANOVA de un factor](learn:one-way-anova), funcionan mejor con la forma apilada.

## En palabras sencillas

Los datos a menudo llegan con una columna por grupo, como una columna para el sujetador viejo y otra para el nuevo. La mayoría de los análisis los quieren apilados: una columna con todos los valores y una segunda columna que dice de qué grupo vino cada valor, como vaciar varios frascos etiquetados en un solo tazón conservando una etiqueta en cada cucharada. Apilar hace eso en un solo paso.

## Cuándo usarlo

- Los datos llegan con una columna por máquina, cavidad, proveedor o condición, y quieres comparar los grupos en una gráfica o una prueba.
- Tienes columnas *Antes* y *Después* de una prueba de mejora, con distinto número de piezas.
- Quieres agregar un grupo nuevo más adelante escribiendo filas al final, en lugar de agregar una columna.
- Quieres una sola columna con todos los valores para describir toda la población, sin perder el grupo de cada valor.

Lo contrario, separar una columna en una columna por grupo, es [Desapilar columna](learn:unstack-column).

## Cómo hacerlo en StatLab

1. Selecciona una celda de una de las columnas que vas a apilar, o selecciona varias columnas. El diálogo parte de tu selección.
2. Elige **Datos › Apilar columnas…**.
3. En **Columnas a apilar**, elige las columnas. Mantén <kbd>Ctrl</kbd> (<kbd>⌘</kbd> en Mac) o <kbd>Shift</kbd> para elegir varias. Se apilan en el orden de la hoja, de izquierda a derecha.
4. Escribe el **Nombre de la columna apilada**. Es *Apilada* si no lo cambias.
5. Deja marcada **Guardar también de qué columna viene cada valor** para tener la columna de grupos, y escribe el **Nombre de esa columna** (*Origen* de forma predeterminada).
6. Presiona **Aceptar**. Las columnas nuevas van después de la última columna en uso. Resultados anota cuántas columnas se apilaron y dónde, y <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

Qué llevan las columnas nuevas:

- Los valores de la columna elegida más a la izquierda, luego los de la siguiente, y así, de arriba abajo.
- La columna de grupos guarda el nombre de la columna de cada valor (o su etiqueta, como C2, si la columna no tiene nombre).
- Las columnas pueden tener distinto largo. Una columna termina en su último valor, así que las celdas vacías debajo no se apilan; los faltantes (\*) dentro de una columna se apilan como faltantes.
- Las columnas originales se quedan como estaban.
- Apilar números con texto da una columna de texto, porque una columna guarda un solo tipo.

## Ejemplo

Una celda de maquinado sospecha que su dispositivo de sujeción de flechas causa cabeceo. Mide el cabeceo total (mm) en seis flechas con el dispositivo anterior y en cinco con uno nuevo, y los anota lado a lado:

| C1 Dispositivo anterior | C2 Dispositivo nuevo |
| --- | --- |
| 0.42 | 0.31 |
| 0.38 | 0.27 |
| 0.45 | 0.33 |
| 0.41 | 0.29 |
| 0.47 | 0.34 |
| 0.36 | |

En **Datos › Apilar columnas…** el ingeniero elige las dos columnas, llama a la columna apilada *Cabeceo (mm)*, deja marcada **Guardar también de qué columna viene cada valor** y llama a esa columna *Dispositivo*. Resultados: *Se apilaron 2 columnas en C3.*

Después:

| C1 Dispositivo anterior | C2 Dispositivo nuevo | C3 Cabeceo (mm) | C4-T Dispositivo |
| --- | --- | --- | --- |
| 0.42 | 0.31 | 0.42 | Dispositivo anterior |
| 0.38 | 0.27 | 0.38 | Dispositivo anterior |
| 0.45 | 0.33 | 0.45 | Dispositivo anterior |
| 0.41 | 0.29 | 0.41 | Dispositivo anterior |
| 0.47 | 0.34 | 0.47 | Dispositivo anterior |
| 0.36 | | 0.36 | Dispositivo anterior |
| | | 0.31 | Dispositivo nuevo |
| | | 0.27 | Dispositivo nuevo |
| | | 0.33 | Dispositivo nuevo |
| | | 0.29 | Dispositivo nuevo |
| | | 0.34 | Dispositivo nuevo |

C3 tiene los once valores de cabeceo y C4 dice qué dispositivo produjo cada uno. La celda vacía al final de *Dispositivo nuevo* no se apiló: esa columna simplemente termina después de cinco valores. Esta forma está lista para una gráfica de caja del cabeceo por dispositivo o para una [prueba t de 2 muestras](learn:two-sample-t-test):

```chart
{"type": "boxplot", "title": "Cabeceo de flechas por dispositivo", "groups": [{"name": "Dispositivo anterior", "values": [0.42, 0.38, 0.45, 0.41, 0.47, 0.36]}, {"name": "Dispositivo nuevo", "values": [0.31, 0.27, 0.33, 0.29, 0.34]}], "yLabel": "Cabeceo (mm)"}
```

El cabeceo promedio con el dispositivo anterior es 0.415 mm y con el nuevo 0.308 mm, y los dos grupos no se traslapan. Una prueba formal diría qué tan seguro puedes estar, pero la gráfica ya indica dónde mirar.

## Cómo interpretar los resultados

### En palabras sencillas

La nueva columna de descentramiento contiene los once valores, y la columna de sujetador junto a ella dice qué sujetador hizo cada uno; el espacio en blanco al final de la columna del sujetador nuevo no se pasó. Revisa que el conteo cuadre, aquí 6 más 5 da 11, y que la columna de grupo muestre cada nombre en un solo bloque. Si la columna apilada aparece como texto, una de las columnas originales tenía texto: corrígelo ahí y vuelve a apilar. Los datos ya están listos para una gráfica de caja por sujetador, que ya muestra todos los descentramientos del sujetador nuevo más bajos que los del viejo.

### Los detalles

- **Cuenta las filas.** La columna apilada debe tener tantos valores como las columnas elegidas juntas (aquí 6 + 5 = 11). Si hay menos, alguna columna terminaba antes de lo que creías.
- **Revisa la columna de grupos.** Debe mostrar cada nombre de grupo, cada uno en un bloque, en el orden de las columnas en la hoja.
- **Revisa el tipo.** Una columna apilada de mediciones con -T (texto) significa que alguna de las columnas tenía texto. Corrígelo en la columna de origen y vuelve a apilar.

## Errores comunes

- **Apilar columnas medidas en unidades distintas.** Apilar diámetros en mm con diámetros en pulgadas da una columna que no significa nada. Convierte antes con la [calculadora](learn:calculator).
- **Apilar datos pareados y olvidar los pares.** Si *Antes* y *Después* son las mismas piezas medidas dos veces, la forma apilada pierde qué filas van juntas. Para una [prueba t pareada](learn:paired-t-test), deja las dos columnas lado a lado, o agrega una columna de pieza antes de apilar.
- **Dejar fuera la columna de grupos.** Sin **Guardar también de qué columna viene cada valor**, obtienes una columna de valores sin forma de distinguir los grupos. Déjala marcada a menos que de verdad quieras una sola columna combinada.
- **Mezclar texto con números.** Un solo `n/a` en una columna de origen vuelve texto la columna apilada. Bórralo o usa \* para faltante.

## Preguntas frecuentes

### ¿Las columnas pueden tener distinta cantidad de valores?

Sí. Cada columna aporta los valores que tiene. Los faltantes (\*) dentro de una columna pasan como faltantes.

### ¿Apilar elimina las columnas originales?

No. Se quedan como estaban. Elimínalas con **Datos › Eliminar columnas** si ya no las necesitas.

### ¿Qué pasa si una columna no tiene nombre?

La columna de grupos guarda entonces su etiqueta, como C2. Ponle nombre a tus columnas antes de apilar para tener nombres de grupo legibles.

### ¿Cómo regreso a una columna por grupo?

Usa **Datos › Desapilar columna…** sobre la columna apilada, con la columna de grupos como **Grupos (subíndices)**.
