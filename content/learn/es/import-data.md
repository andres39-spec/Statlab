---
title: Importar datos CSV y Excel: delimitadores, decimales y fechas
description: Cómo importar archivos CSV, de texto y de Excel a StatLab, cómo detecta delimitadores, comas decimales y orden de fechas, y cómo revisar la vista previa.
slug: importar-datos
category: data
tools: file.import
related: export-data, change-data-type, project-files, stack-columns, descriptive-statistics
updated: 2026-12-02
---

**Importar** trae datos de un archivo a la hoja de trabajo: un CSV o un archivo de texto que exportó una máquina de medición, un registrador de datos o una hoja de cálculo, o un libro de Excel. Lo difícil no es leer el archivo sino leerlo bien: qué carácter separa las columnas, si `1,252` es uno y cuarto o mil doscientos cincuenta y dos, y si `09/11/2026` es de septiembre o de noviembre. StatLab lo deduce del archivo y te muestra una vista previa antes de cambiar nada.

## En palabras sencillas

Importar trae datos de un archivo a la hoja de trabajo: un archivo CSV o de texto de una máquina de medición, un registrador de datos o una hoja de cálculo, o un libro de Excel. Lo difícil es leerlo bien: qué carácter separa las columnas, si 1,252 significa uno y cuarto o mil doscientos cincuenta y dos, y si 09/11/2026 es en septiembre o en noviembre. StatLab lo deduce del archivo mismo y te muestra una vista previa antes de cambiar nada.

## Cuándo usarlo

- Una máquina de medición por coordenadas, un calibrador o un equipo de prueba guarda sus resultados en un archivo CSV o TXT.
- Un proveedor u otra planta te manda datos en Excel, o en un CSV guardado por Excel en otro idioma.
- Tienes datos históricos en un libro y quieres una de sus hojas en StatLab.
- Quieres agregar columnas nuevas junto a los datos que ya tienes, como un segundo día de lecturas.

Para unos cuantos valores es más rápido copiar las celdas en la hoja de cálculo y pegarlas en la hoja de trabajo. Importar es mejor para archivos completos y para archivos de otras regiones.

## Cómo hacerlo en StatLab

1. Elige **Archivo › Importar datos…** y escoge el archivo, o arrástralo desde tu computadora y suéltalo sobre la hoja.
2. StatLab lee archivos CSV y de texto (`.csv`, `.tsv`, `.txt`, `.tab`, `.dat`) y libros de Excel (`.xlsx`, `.xlsm`). Los archivos antiguos `.xls` no se pueden leer: guárdalos antes como `.xlsx` en Excel.
3. El diálogo de importación muestra las primeras 10 filas, con los tipos que tendrá la hoja, y el tamaño de los datos (por ejemplo *6 filas × 3 columnas*). Revisa estas opciones; cambia las que se vean mal y la vista previa se actualiza:
   - **Delimitador**: coma, punto y coma, tabulador o barra vertical.
   - **Separador decimal**: punto (`1.5`) o coma (`1,5`).
   - **Fechas**: día/mes/año, mes/día/año o año-mes-día.
   - **La primera fila tiene los nombres de columna**.
   - **Hoja**, en un libro con varias hojas.
   - **Dónde poner los datos**, cuando la hoja ya tiene datos: **Reemplazar la hoja de trabajo** o **Agregar después de las columnas actuales**.
4. Presiona **Importar**. Resultados anota el nombre del archivo y el número de columnas y filas. <kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace la importación.

Así se deducen las opciones:

- **Delimitador:** el carácter que divide cada línea en el mismo número de celdas, y cuyas celdas se leen como números o fechas.
- **Separador decimal:** el que la mayoría de los números solo admite. `1,26` solo puede llevar coma decimal; `1,252` puede ser cualquiera de los dos, así que no cuenta. Si nada en el archivo lo decide, StatLab usa la región de tu navegador.
- **Orden de las fechas:** una fecha cuyo primer número pasa de 12 (`13/11/2026`) tiene que empezar por el día, y una cuyo segundo número pasa de 12 tiene que empezar por el mes. Si ninguna fecha lo decide, StatLab usa la región de tu navegador.
- **Codificación del texto:** los archivos que Excel guarda como *CSV* (Windows-1252), *CSV UTF-8* o *Texto Unicode* se leen con sus acentos.

Delimitador, separador decimal y fechas solo aplican a archivos de texto. Los archivos de Excel guardan números y fechas reales, y las celdas guardadas como texto en Excel siguen siendo texto, así que un lote `0012` conserva sus ceros.

## Ejemplo

Un proveedor en España envía `espesor-nov.csv`, guardado con un Excel en español. Abierto en un editor de texto, dice:

```
Fecha;Lote;Espesor (mm)
09/11/2026;A-117;1,252
10/11/2026;A-117;1,248
11/11/2026;A-118;
12/11/2026;A-118;1,261
13/11/2026;A-119;1,239
16/11/2026;A-119;1,26

```

Tu navegador está configurado en inglés (Estados Unidos), que escribe `1.5` y mes/día/año. Sueltas el archivo sobre la hoja y el diálogo propone:

| Opción | Detectado | Por qué |
| --- | --- | --- |
| Delimitador | Punto y coma | Cada línea se divide en 3 celdas en los punto y coma |
| Separador decimal | Coma (1,5) | `1,26` solo se puede leer con coma decimal |
| Fechas | Día/mes/año | `13/11/2026` y `16/11/2026` no pueden empezar por el mes |
| La primera fila tiene los nombres de columna | Marcada | La primera fila es texto sobre números y fechas |

La vista previa muestra *6 filas × 3 columnas*: la línea vacía del final se ignora. Después de **Importar**, Resultados dice *Se importó espesor-nov.csv: 3 columnas, 6 filas*, y la hoja contiene:

| C1-D Fecha | C2-T Lote | C3 Espesor (mm) |
| --- | --- | --- |
| 2026-11-09 | A-117 | 1.252 |
| 2026-11-10 | A-117 | 1.248 |
| 2026-11-11 | A-118 | \* |
| 2026-11-12 | A-118 | 1.261 |
| 2026-11-13 | A-119 | 1.239 |
| 2026-11-16 | A-119 | 1.26 |

(Aquí las fechas van como año-mes-día; la hoja las muestra en el orden de tu región). El espesor vacío del 11 de noviembre quedó como valor faltante (\*), no como cero.

Si hubieras forzado las opciones equivocadas (punto decimal y mes/día/año), la vista previa te habría avisado: el espesor se leería 1252, 1248 y así, y la columna de fechas se volvería texto, porque `13/11/2026` no es una fecha válida que empiece por el mes.

## Cómo interpretar los resultados

### En palabras sencillas

StatLab leyó bien el archivo español: encontró el punto y coma entre columnas, las comas decimales y las fechas con el día primero, porque 1,26 solo tiene sentido con coma decimal y 13/11/2026 no puede llevar el mes primero. La hoja recibió 3 columnas y 6 filas, con una columna de fechas, una de texto y una de números, y el espesor vacío se volvió un valor faltante y no un cero. Antes de analizar, revisa tres cosas: que el número de filas coincida con el origen, que un valor que conoces se lea bien (1.252 mm, no 1252) y que una columna de mediciones no esté marcada como texto, lo que significaría que alguna celda no se pudo leer como número.

### Los detalles

- **Revisa las etiquetas de columna.** C1-D es una columna de fechas, C2-T una de texto y una C3 sin terminación es numérica. Una columna de mediciones con -T significa que alguna celda no se pudo leer como número.
- **Revisa el tamaño.** Compara el número de filas con lo que esperas del origen. Si salen muy pocas, puede ser que un delimitador equivocado juntó columnas o que se eligió la hoja equivocada.
- **Revisa un valor que conozcas.** Compara el primer espesor con el archivo: 1.252 mm, no 1252.
- **Revisa los faltantes.** Las celdas vacías del archivo quedan como faltantes. Asegúrate de que de verdad falten y de que no sean un código como `-` o `n/a`, que volvería texto la columna.

## Errores comunes

- **No revisar el separador decimal cuando todos los números tienen tres decimales.** Si un archivo solo trae valores como `1,252`, nada en él demuestra si la coma es decimal o de miles, y StatLab sigue la región de tu navegador. Mira la vista previa y ajusta tú el **Separador decimal**.
- **Fechas donde todos los días son 12 o menos.** En un archivo del 1 al 12 de noviembre, cada fecha se puede leer de las dos formas. StatLab sigue tu región; revisa una fecha que conozcas.
- **Ceros a la izquierda en archivos CSV.** El CSV no tiene forma de marcar una celda como texto, así que una columna de `0012`, `0013` entra como números. Importa un archivo de Excel para conservar los ceros.
- **Marcas de texto en columnas numéricas.** Valores como `<0.5` o `FDT` vuelven texto toda la columna. Corrígelos y luego usa [Cambiar tipo de datos](learn:change-data-type) para regresar la columna a números.
- **Reemplazar cuando querías agregar.** Si la hoja ya tiene datos, elige **Agregar después de las columnas actuales** para conservarlos. Deshacer recupera una hoja reemplazada.

## Preguntas frecuentes

### ¿Puedo importar archivos antiguos .xls?

No. Abre el archivo en Excel, elige *Guardar como › Libro de Excel (.xlsx)* e importa ese archivo.

### ¿Cómo importo una sola hoja de un libro con varias?

Elígela en **Hoja** dentro del diálogo de importación. Para traer una segunda hoja, importa otra vez el archivo y elige **Agregar después de las columnas actuales**.

### ¿Qué pasa con los nombres de columna repetidos?

Si un nombre importado ya está en uso, StatLab le agrega un número, como *Lote_2*, porque cada nombre de columna debe ser único.

### ¿Se sube mi archivo a algún lado?

No. El archivo se lee dentro de tu navegador y nunca sale de tu computadora.

### ¿Por qué las celdas VERDADERO/FALSO de Excel entraron como texto?

Se importan como el texto `TRUE` y `FALSE`. Si necesitas números, usa [Recodificar valores](learn:recode-values) con las reglas `TRUE` → 1 y `FALSE` → 0.
