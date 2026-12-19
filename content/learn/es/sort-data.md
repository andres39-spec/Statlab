---
title: Ordenar datos por una o varias columnas sin separar filas
description: Cómo ordenar la hoja en StatLab por una o más columnas, de forma ascendente o descendente, con texto, fechas y faltantes, sin separar las filas.
slug: ordenar-datos
category: data
tools: data.sort
related: subset-worksheet, unstack-column, recode-values, run-chart, descriptive-statistics
updated: 2026-12-02
---

**Ordenar** acomoda las filas de una hoja de trabajo según los valores de una o varias columnas: del diámetro menor al mayor, o por línea y luego por diámetro dentro de cada línea. En una hoja de estadística cada fila pertenece a una pieza o una muestra, así que un ordenamiento correcto mueve juntas todas las columnas de la fila. Ordenar sirve para revisar los datos, encontrar extremos y agrupar filas; no es un paso que necesiten la mayoría de los análisis.

## En palabras sencillas

Ordenar pone las filas de una hoja en orden según una o más columnas, como del diámetro más chico al más grande, o por línea y luego por diámetro dentro de cada línea, como acomodar una baraja por palo y luego por número. Cada fila pertenece a una pieza, así que al ordenar se mueve junta toda la fila. Te ayuda a mirar los datos y encontrar los extremos; la mayoría de los análisis no lo necesitan.

## Cuándo usarlo

- Quieres ver los valores más grandes y más chicos con las filas de donde salieron: qué pieza, qué lote, qué operador.
- Quieres las filas agrupadas por una categoría, como línea o proveedor, antes de leerlas o de copiar un bloque a un reporte.
- Necesitas una lista en un orden fijo, por ejemplo las piezas por número de parte para un estudio de medición.
- Quieres buscar duplicados o errores de captura, que suelen quedar uno junto al otro al ordenar.

No ordenes datos que vas a graficar en orden de tiempo, como los de una [gráfica de corridas](learn:run-chart) o una gráfica de control, a menos que puedas regresarlos a su orden.

## Cómo hacerlo en StatLab

1. Selecciona una celda de la columna por la que quieres ordenar. El diálogo parte de ella.
2. Elige **Datos › Ordenar…**.
3. En **Columnas a ordenar**, elige las columnas que se mueven. Al principio están todas, lo que mantiene unida cada fila. Déjalo así a menos que tengas una razón.
4. Elige **Ordenar por** y su **Orden** (**Ascendente** o **Descendente**). Para desempatar, agrega hasta dos columnas **Luego por**, cada una con su propio orden.
5. Presiona **Aceptar**. Resultados anota el ordenamiento, y <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

Cómo se ordenan los valores:

- **Números y fechas** en orden numérico.
- **Texto** como lo leemos: mayúsculas y minúsculas van juntas, y los números dentro del texto se comparan por su valor, así que *Línea 2* va antes que *Línea 10*.
- **Los valores faltantes** van al final, sea el orden ascendente o descendente.
- **Los empates conservan su orden.** Las filas con claves iguales se quedan en el orden que tenían, así que el resultado es predecible y repetible.

## Ejemplo

Una celda de torneado tiene tres líneas. Una inspectora registra ocho piezas con su número de pieza y su diámetro (mm). La pieza 103 no se pudo medir, así que su diámetro falta.

Antes:

| C1-T Línea | C2 Pieza | C3 Diámetro |
| --- | --- | --- |
| Línea 10 | 101 | 12.031 |
| Línea 2 | 102 | 12.018 |
| Línea 10 | 103 | \* |
| Línea 1 | 104 | 12.044 |
| Línea 2 | 105 | 12.052 |
| Línea 10 | 106 | 12.027 |
| Línea 1 | 107 | 12.009 |
| Línea 2 | 108 | 12.035 |

Quiere cada línea junta, con su diámetro más grande primero. En **Datos › Ordenar…** deja las tres columnas en **Columnas a ordenar**, elige **Ordenar por** Línea, **Ascendente**, y **Luego por** Diámetro, **Descendente**. Resultados: *Se ordenaron 3 columnas por C1-T Línea ↑, C3 Diámetro ↓.*

Después:

| C1-T Línea | C2 Pieza | C3 Diámetro |
| --- | --- | --- |
| Línea 1 | 104 | 12.044 |
| Línea 1 | 107 | 12.009 |
| Línea 2 | 105 | 12.052 |
| Línea 2 | 108 | 12.035 |
| Línea 2 | 102 | 12.018 |
| Línea 10 | 101 | 12.031 |
| Línea 10 | 106 | 12.027 |
| Línea 10 | 103 | \* |

Fíjate en tres detalles. *Línea 10* va después de *Línea 2*, porque el número dentro del texto se compara por su valor. Dentro de la Línea 10, el diámetro faltante queda al final aunque el orden sea descendente. Y cada diámetro sigue junto a su propio número de pieza.

## Cómo interpretar los resultados

### En palabras sencillas

Las piezas de cada línea ahora están juntas, con el diámetro mayor primero, y cada diámetro sigue junto a su propio número de pieza. Los extremos quedan en las orillas de cada grupo: el diámetro mayor, 12.052 mm, es la pieza 105 de la Línea 2. La Línea 10 va después de la Línea 2 porque el número dentro del nombre se compara como número. Los diámetros faltantes quedan al fondo de su grupo, lo que facilita contar las piezas que no se midieron. La línea de Resultados nombra las columnas que se movieron y el orden usado, así que revisa que coincida con lo que querías.

### Los detalles

- **Lee las primeras y las últimas filas.** Después de ordenar por una medición, los extremos quedan en las puntas, con su pieza, lote u operador al lado. Aquí el diámetro más grande, 12.052 mm, es la pieza 105 de la Línea 2.
- **Cuenta los faltantes del final.** Se juntan al final de cada grupo, así es fácil ver cuántas piezas de cada grupo no se midieron.
- **Revisa la línea de Resultados.** Nombra las columnas que se movieron y las claves con su dirección (↑ ascendente, ↓ descendente).

## Errores comunes

- **Ordenar una columna sola.** Si en **Columnas a ordenar** solo eliges Diámetro, los diámetros se ordenan pero los números de pieza se quedan donde estaban. En el ejemplo, 12.009 quedaría junto a la pieza 101, lo cual es falso. Deja todas las columnas elegidas a menos que de verdad quieras reordenar una columna sola, y deshaz de inmediato si lo hiciste por error.
- **Romper el orden de tiempo.** Las gráficas de control, las gráficas de corridas y muchas pruebas suponen que las filas están en orden de producción. Antes de ordenar, agrega una columna de secuencia (**Calc › Crear datos con patrón…** desde 1 hasta el número de filas) para poder regresar a ese orden.
- **Texto que parece número.** Si una columna numérica se volvió texto por un valor equivocado, se ordena como texto. Corrige antes la columna con [Cambiar tipo de datos](learn:change-data-type).
- **Ordenar para quitar datos atípicos.** Ordenar hace muy visibles los valores extremos, y dan ganas de borrarlos. Averigua por qué un valor es extremo antes de quitarlo: puede ser la pieza más importante de los datos.

## Preguntas frecuentes

### ¿Cómo ordeno de mayor a menor?

Elige **Descendente** en **Orden** para esa clave. Cada clave tiene su propio orden, así que puedes ordenar por Línea ascendente y Diámetro descendente a la vez.

### ¿Dónde quedan los valores faltantes?

Siempre al final, tanto en orden ascendente como descendente.

### ¿Por qué Línea 10 va después de Línea 2?

Los números dentro del texto se comparan por su valor, como los leemos. Un ordenamiento carácter por carácter pondría *Línea 10* antes que *Línea 2*.

### ¿Puedo deshacer un ordenamiento?

Sí. Ordenar es un solo paso: presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd>. Para recuperar el orden original después de otros cambios, ordena por una columna de secuencia que hayas agregado antes.

### ¿Se ordenan por separado mayúsculas y minúsculas?

No. *línea a* y *Línea A* quedan juntas.
