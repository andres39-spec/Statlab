---
title: Insertar y eliminar filas y columnas en la hoja de trabajo
description: Cómo insertar y eliminar filas y columnas en la hoja de StatLab: dónde quedan las celdas nuevas, qué pasa con los faltantes y cómo deshacerlo.
slug: insertar-eliminar-filas-columnas
category: data
tools: data.insert-rows, data.delete-rows, data.insert-columns, data.delete-columns
related: subset-worksheet, sort-data, patterned-data, calculator
updated: 2026-12-02
---

**Insertar y eliminar filas y columnas** cambia la forma de la hoja de trabajo: una fila para una lectura que faltó, ninguna fila para piezas de ajuste que nunca debieron registrarse, una columna nueva para el operador, ninguna columna para notas que ya no necesitas. En una hoja de estadística cada fila suele ser una pieza, una muestra o una corrida, así que estos comandos siempre actúan sobre filas completas en todas las columnas. Así los valores de cada pieza se mantienen juntos.

## En palabras sencillas

Estos comandos cambian la forma de la hoja de trabajo: añadir una fila para una lectura que faltó, quitar filas de piezas de arranque que nunca debieron registrarse, añadir una columna para el operador, quitar una columna que ya no necesitas. En una hoja cada fila suele ser una pieza o una muestra, así que las filas siempre se insertan o eliminan en todas las columnas a la vez. Eso mantiene juntos los valores de cada pieza, como quitar un renglón completo de un formulario en lugar de una sola casilla.

## Cuándo usarlo

- Se registraron piezas de ajuste, tiros de prueba o primeras piezas junto con las de producción, y no deben contar en un estudio de capacidad.
- Falta una lectura en el registro y la encuentras en el formato de papel: necesita una fila en el lugar correcto, para que el orden en el tiempo siga bien en una [gráfica de corridas](learn:run-chart) o en una gráfica de control.
- Quieres una columna nueva entre dos existentes, por ejemplo una de operador o de lote junto al número de pieza.
- Una columna tiene notas o resultados intermedios que ya no necesitas.

Para eliminar filas que cumplen una condición, como todas las del turno de noche, [Subconjunto de la hoja](learn:subset-worksheet) es más rápido que seleccionarlas a mano.

## Cómo hacerlo en StatLab

Estos cuatro comandos están en el menú **Datos**. Actúan sobre las celdas seleccionadas y no abren ningún diálogo.

1. **Primero selecciona.** Haz clic en un número de fila para seleccionar toda la fila, o en una etiqueta de columna (C1, C2…) para seleccionar toda la columna. <kbd>Shift</kbd>+clic en otro número de fila o etiqueta amplía la selección. También sirve seleccionar celdas comunes: los comandos usan las filas o columnas que cubre tu selección.
2. Elige el comando:
   - **Datos › Insertar filas** agrega tantas filas vacías como filas tengas seleccionadas, arriba de la selección. Todas las columnas bajan desde ahí, así las filas se mantienen unidas.
   - **Datos › Eliminar filas** elimina las filas seleccionadas de todas las columnas.
   - **Datos › Insertar columnas** agrega tantas columnas vacías como columnas tengas seleccionadas, a la izquierda de la selección.
   - **Datos › Eliminar columnas** elimina las columnas seleccionadas con sus nombres. Las columnas de la derecha se recorren a la izquierda y cambian de etiqueta (C4 pasa a ser C3).
3. Resultados anota lo que cambió, por ejemplo *Se eliminaron las filas 1 a 2.* Cada comando es un paso que <kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace.

Una fila insertada está vacía: muestra \* (faltante) en las columnas numéricas y de fechas, y queda en blanco en las de texto, hasta que escribas valores.

## Ejemplo

Un inspector mide la holgura entre un panel de puerta y su marco (mm) con un bloque calibrador y la registra por número de muestra. El registro tiene tres problemas: las muestras 1 y 2 fueron piezas de ajuste, la muestra 5 quedó anotada en papel pero nunca se capturó, y la columna Nota solo existe por las piezas de ajuste.

Antes:

| C1 Muestra | C2-T Nota | C3 Holgura (mm) |
| --- | --- | --- |
| 1 | ajuste | 0.52 |
| 2 | ajuste | 0.47 |
| 3 | | 0.42 |
| 4 | | 0.44 |
| 6 | | 0.41 |
| 7 | | 0.45 |

1. **Elimina las filas de ajuste.** Haz clic en el número de fila 1, <kbd>Shift</kbd>+clic en el número de fila 2 y elige **Datos › Eliminar filas**. Resultados: *Se eliminaron las filas 1 a 2.* Las muestras 3 a 7 suben a las filas 1 a 4.
2. **Inserta la lectura que falta.** Haz clic en cualquier celda de la fila 3 (muestra 6) y elige **Datos › Insertar filas**. Resultados: *Se insertó una fila vacía antes de la fila 3.* La fila 3 muestra ahora \* en Muestra y Holgura. Escribe `5` y `0.43`.
3. **Elimina la columna Nota.** Ya está vacía. Haz clic en la etiqueta C2 y elige **Datos › Eliminar columnas**. Resultados: *Se eliminó la columna C2.* Holgura pasa de C3 a C2.
4. **Haz lugar para el operador.** Haz clic en la etiqueta C2 y elige **Datos › Insertar columnas**. Resultados: *Se insertó una columna vacía antes de C2.* Holgura regresa a C3, y C2 queda lista para las iniciales del operador.

Después:

| C1 Muestra | C2 | C3 Holgura (mm) |
| --- | --- | --- |
| 3 | | 0.42 |
| 4 | | 0.44 |
| 5 | | 0.43 |
| 6 | | 0.41 |
| 7 | | 0.45 |

Cada lectura sigue junto a su número de muestra, y las muestras vuelven a estar en orden de tiempo.

## Cómo interpretar los resultados

### En palabras sencillas

Después de los cuatro pasos, las piezas de arranque ya no están, la lectura faltante está de vuelta en su lugar, la columna de notas vacía se eliminó y una columna vacía espera las iniciales del operador. Cada lectura sigue junto a su número de muestra, en orden de tiempo. Después de cada comando, lee el mensaje en el panel de resultados para confirmar qué filas o columnas cambiaron. Los números de columna se recorren cuando entran y salen columnas, así que refiérete a las columnas por su nombre cuando puedas. Y llena o quita cualquier fila insertada que dejes vacía, o contará como valor faltante en análisis posteriores.

### Los detalles

- **Lee el panel Resultados después de cada comando.** Nombra las filas o columnas que cambiaron, así confirmas que eliminaste las filas 1 a 2 y no la 1 a la 20.
- **Revisa las etiquetas de columna.** Después de eliminar o insertar columnas, las etiquetas se recorren. Una fórmula o una nota que dice "C3" puede referirse ahora a otra columna; usa los nombres de columna cuando puedas.
- **Busca \* en las filas insertadas.** Una fila insertada vacía cuenta como valor faltante en cada columna numérica hasta que la llenes. Si insertas una fila por error, elimínala o deshaz, o se sumará a N\* en los análisis.

## Errores comunes

- **Borrar celdas en lugar de eliminar filas.** La tecla <kbd>Supr</kbd> vacía las celdas pero conserva las filas, así que los valores de abajo no suben y las otras columnas conservan sus valores en esa fila. Para quitar una pieza de los datos, elimina su fila.
- **Eliminar filas en una sola columna.** Cortar valores de una columna y pegarlos más arriba desfasa esa columna respecto a las demás, y las mediciones quedan junto a números de pieza equivocados. **Datos › Eliminar filas** siempre quita la fila completa.
- **Seleccionar las filas equivocadas.** Es fácil pasarse en una selección larga. Revisa los números de fila en Resultados y deshaz de inmediato si están mal.
- **Eliminar datos que vas a necesitar como registro.** Quitar piezas de ajuste de un análisis está bien; perder su registro no. Guarda antes un [archivo de proyecto](learn:project-files), o conserva los datos completos en otro proyecto.

## Preguntas frecuentes

### ¿Cómo elimino muchas filas que cumplen una condición?

Usa **Datos › Subconjunto de la hoja…** con una condición como `Nota = "ajuste"` y elige **Eliminar estas filas**. Te dice cuántas filas quedan antes de cambiar nada.

### ¿Puedo deshacer una eliminación?

Sí. Cada comando es un paso en el historial, hasta 100 pasos atrás. Presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd>.

### ¿Los nombres de columna se mueven con las columnas?

Sí. Al eliminar una columna se va con su nombre, y los nombres de las columnas de la derecha se recorren a la izquierda con sus datos.

### ¿Por qué una etiqueta de columna perdió su terminación -T?

Una etiqueta muestra -T o -D solo mientras la columna tiene datos. En el ejemplo, la columna Nota quedó vacía al eliminar las filas de ajuste, así que su etiqueta cambió de C2-T a C2.
