---
title: Exportar datos a CSV o Excel sin perder decimales ni fechas
description: Cómo exportar una hoja de trabajo de StatLab a un archivo CSV o a un libro de Excel, cómo se escriben decimales, fechas y faltantes, y qué formato elegir.
slug: exportar-datos
category: data
tools: file.export.csv, file.export.xlsx
related: import-data, project-files, change-data-type, free-statistics-software
updated: 2026-12-02
---

**Exportar** escribe la hoja de trabajo en un archivo que otros programas pueden leer: un archivo CSV, que acepta casi cualquier programa, o un libro de Excel (.xlsx). Exportar hace una copia de tus datos para alguien o algo más. No cambia tu hoja ni tu proyecto, y no es la forma de guardar tu propio trabajo; para eso están los [archivos de proyecto](learn:project-files).

## En palabras sencillas

Exportar escribe una copia de tu hoja de trabajo en un archivo que otros programas pueden abrir: un archivo CSV, que casi cualquier programa lee, o un libro de Excel. Es como fotocopiar una página para dársela a alguien: tu hoja y tu proyecto quedan como estaban. Para guardar tu propio trabajo, guarda mejor el archivo del proyecto.

## Cuándo usarlo

- Un colega, un cliente o un proveedor te pide los datos en Excel.
- Un sistema de reportes, una base de datos o un script espera un archivo CSV.
- Limpiaste y reorganizaste datos en StatLab y quieres guardar una copia simple en una carpeta compartida.
- Necesitas anexar los datos crudos de un resultado a un reporte o a un registro de desviación.

## Cómo hacerlo en StatLab

1. Elige **Archivo › Exportar datos** y luego **Archivo CSV…** o **Libro de Excel (.xlsx)…**.
2. Elige dónde guardar el archivo. Se llama como el proyecto (`linea-3.csv` para `linea-3.statlab`), o *Sin título* si no has guardado un proyecto. En los navegadores que no permiten elegir carpeta, el archivo va a Descargas.
3. Resultados confirma la exportación.

Qué lleva el archivo:

- **La primera fila tiene los nombres de columna.** Una columna sin nombre lleva su etiqueta, como `C5`.
- **Los archivos CSV siguen tu región**, como los espera Excel en tu región: comas entre valores y punto decimal donde se escribe `1.5`; punto y coma y coma decimal donde se escribe `1,5`. El texto que contiene el delimitador va entre comillas. El archivo es UTF-8 y empieza con una marca de orden de bytes, que le indica a Excel que lea bien los acentos y símbolos como `·`.
- **Las fechas en CSV se escriben año-mes-día** (`2026-12-01`, o `2026-12-01 14:30` con hora), porque todos los programas leen esa forma igual.
- **Los valores faltantes quedan como celdas vacías.**
- **Los números conservan toda su precisión.** Las celdas muestran hasta 12 cifras significativas, pero exportar escribe el valor guardado, hasta 15 cifras significativas.
- **Los libros de Excel** tienen una hoja llamada *Data*, con los nombres de columna en negritas en una primera fila fija. Los números son números reales y las fechas son fechas reales de Excel, así que se ordenan y se calculan en Excel sin convertir nada.

## Ejemplo

Una ingeniera de procesos tiene lecturas de torque de dos estaciones. Una quinta columna, C5, cuenta los retrabajos, pero nadie le puso nombre. Falta un valor de torque y una nota lleva una coma:

| C1-D Fecha | C2-T Estación | C3 Torque (N·m) | C4-T Nota | C5 |
| --- | --- | --- | --- | --- |
| 2026-11-30 | ST-4 | 12.45 | | 0 |
| 2026-11-30 | ST-5 | \* | | 2 |
| 2026-12-01 14:30 | ST-4 | 12.6 | reapretado, OK | 1 |
| 2026-12-01 | ST-5 | 12.38 | | 0 |

Elige **Archivo › Exportar datos › Archivo CSV…**. Con un navegador configurado en una región que escribe `1.5` (México o Estados Unidos, por ejemplo), el archivo dice:

```
Fecha,Estación,Torque (N·m),Nota,C5
2026-11-30,ST-4,12.45,,0
2026-11-30,ST-5,,,2
2026-12-01 14:30,ST-4,12.6,"reapretado, OK",1
2026-12-01,ST-5,12.38,,0
```

Un colega en España, cuyo navegador escribe `1,5`, exporta la misma hoja y obtiene:

```
Fecha;Estación;Torque (N·m);Nota;C5
2026-11-30;ST-4;12,45;;0
2026-11-30;ST-5;;;2
2026-12-01 14:30;ST-4;12,6;reapretado, OK;1
2026-12-01;ST-5;12,38;;0
```

Cada archivo está escrito como espera leerlo Excel configurado en esa región. Fíjate en tres cosas: el torque faltante es una celda vacía (dos delimitadores seguidos), la columna sin nombre se encabeza `C5`, y la nota con coma va entre comillas solo en el archivo separado por comas, donde la coma la partiría.

Si exporta a Excel, el libro tiene las mismas cinco columnas en una hoja llamada *Data*, con el encabezado en negritas y fijo, las fechas como fechas de Excel y el torque como números.

## Cómo interpretar los resultados

### En palabras sencillas

El archivo tiene una fila de encabezado con los nombres de las columnas y luego una fila por cada fila de la hoja. Un valor faltante es una celda vacía, una columna sin nombre lleva su número como encabezado, por ejemplo C5, y una nota que contiene el separador va entre comillas para que quede en una sola celda. El separador y la marca decimal siguen tu región, como los lee Excel configurado para esa región: comas y puntos decimales en Estados Unidos o México, punto y coma y comas decimales en España. Abre el archivo una vez antes de enviarlo y revisa que las columnas, los decimales y las fechas hayan salido bien.

### Los detalles

- **Abre el archivo una vez antes de enviarlo.** Revisa que las columnas estén separadas, los decimales bien y las fechas sean fechas.
- **Mira la fila de encabezados.** Una etiqueta como `C5` significa que una columna no tiene nombre; ponle nombre en la hoja y vuelve a exportar si quien lo recibe necesita saber qué es.
- **Cuenta las filas.** El archivo tiene una fila de encabezados más tantas filas como la columna más larga.

## Errores comunes

- **Mandar un CSV a alguien de otra región.** Un archivo con punto y coma y coma decimal puede abrirse en una sola columna en un Excel configurado con punto decimal, y al revés. Si quien lo recibe está en otra región, manda el libro de Excel: guarda números reales y no tiene separadores que se puedan malinterpretar.
- **Usar CSV para guardar tu propio trabajo.** El CSV pierde los tipos de columna: los lotes como `0012` regresan como números, y las columnas de texto con números se vuelven numéricas al importar. Guarda un archivo de proyecto para ti.
- **Esperar ceros donde faltan valores.** Los faltantes se exportan como celdas vacías. Es lo correcto: una celda vacía no es un cero, y un programa que la tome como cero sesgaría cualquier promedio.
- **Redondear antes de exportar.** No necesitas redondear para que el archivo se vea ordenado, y redondear tira precisión que otros pueden necesitar. Si un reporte pide menos decimales, redondea en el reporte.

## Preguntas frecuentes

### ¿Exportar cambia mi hoja o mi proyecto?

No. Exportar escribe una copia. La hoja, el nombre del proyecto y el punto de cambios sin guardar se quedan como estaban.

### ¿Por qué mi CSV usa punto y coma?

La región de tu navegador escribe los decimales con coma, así que StatLab escribe el CSV como lo espera Excel en esa región: punto y coma entre valores y coma decimal. Para tener comas y punto decimal, cambia el idioma y la región del navegador, o exporta a Excel.

### ¿Puedo exportar solo algunas columnas o filas?

Exportar escribe toda la hoja. Guarda tu proyecto, quita lo que no necesitas (por ejemplo con [Subconjunto de la hoja](learn:subset-worksheet) o **Datos › Eliminar columnas**), exporta y luego deshaz o vuelve a abrir el proyecto.

### ¿Qué pasa si la hoja está vacía?

No se escribe nada, y Resultados dice que no hay nada que exportar.
