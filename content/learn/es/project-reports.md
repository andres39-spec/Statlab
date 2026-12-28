---
title: Reportes de proyecto: comparte resultados en PDF, HTML o Markdown
description: Cómo armar un reporte de tu proyecto de StatLab, elegir qué lleva y descargarlo en PDF, página web, Markdown o un ZIP con cada gráfica y tabla.
slug: reportes-de-proyecto
category: data
tools: file.report
related: project-files, export-data, descriptive-statistics, free-statistics-software
updated: 2026-12-03
---

Un **reporte de proyecto** es tu trabajo escrito para alguien que lo va a leer, no a rehacer: el título y la descripción del proyecto, los datos y cada resultado con su tabla, su gráfica y su explicación, en el orden en que los hiciste. StatLab lo arma a partir del panel Resultados, así que no hay nada que copiar y pegar. Marcas lo que lleva, lo ves como se va a imprimir y lo descargas en PDF, como página web, como archivo Markdown o en un ZIP con todo en archivos separados.

## En palabras sencillas

Un reporte de proyecto es tu trabajo redactado para alguien que lo va a leer en vez de rehacerlo, como una libreta de laboratorio convertida en un documento ordenado. StatLab lo arma a partir de tus resultados en el orden en que los hiciste, cada uno con su tabla, gráfica y explicación, así que no hay nada que copiar y pegar. Marcas lo que entra, lo ves tal como se imprimirá, y lo descargas como PDF, página web, archivo Markdown o un solo paquete con todo.

## Cuándo usarlo

- Un supervisor, un cliente o un auditor necesita los resultados, no el archivo de proyecto.
- Presentas en una revisión de fase o en la junta semanal y quieres un solo documento con todos los resultados.
- Anexas evidencia a una desviación, a un reporte 8D o a una solicitud de cambio.
- Quieres una sola gráfica o tabla para una presentación o una hoja de cálculo.
- Llevas el registro de un estudio y quieres una copia que se abra en cualquier lado, aun dentro de años.

## Cómo funciona

Elige **Archivo › Reporte…**. El cuadro de diálogo lista lo que puede llevar el reporte, cada cosa con su casilla, y junto a la lista muestra el reporte como se va a imprimir.

- **Portada**: el título y la descripción de **Archivo › Datos del proyecto…**, quién preparó el trabajo (los nombres que firmaron los resultados y notas, y el tuyo), la fecha de hoy y el nombre del archivo de proyecto.
- **Datos**: la hoja de trabajo como tabla. Empieza sin marcar cuando la hoja es grande (más de 1,000 celdas), y el reporte muestra a lo más las primeras 500 filas; los datos completos quedan en el archivo de proyecto y en el ZIP.
- **Cada análisis**, con sus propias casillas para la **tabla**, la **gráfica**, la **explicación** en palabras (con un enlace a su artículo de Aprende) y el **código de Python**. El código empieza sin marcar.
- **Notas**, marcadas, y **mensajes** como las importaciones, sin marcar.

Tus elecciones y el tamaño de papel se guardan con el proyecto, así que un compañero que abra tu archivo verá el mismo reporte. **Volver a lo predeterminado** borra tus elecciones.

Los botones de abajo descargan el reporte completo:

| Botón | Qué obtienes |
| --- | --- |
| **Imprimir…** | El cuadro de impresión de tu navegador, que también puede guardar un PDF. Las páginas van numeradas. |
| **PDF** | Un archivo PDF con páginas numeradas, marcadores para cada sección y enlaces que funcionan. |
| **Página web (HTML)** | Un solo archivo que se abre en cualquier navegador, con gráficas que se ven nítidas al hacer zoom. |
| **Markdown** | Texto simple con tablas, para wikis, repositorios de Git y apps de notas. Las gráficas van dentro del archivo. |
| **Todo (ZIP)** | El reporte en los tres formatos, cada gráfica en SVG y PNG, cada tabla en CSV, cada script como archivo `.py`, los datos en CSV y el archivo de proyecto. |

Los botones pequeños junto a cada elemento descargan solo esa parte: los datos en CSV o Excel, una tabla en CSV o Excel, una gráfica en SVG (nítida a cualquier tamaño) o PNG (para presentaciones), o el código como script de Python.

El tamaño de papel sigue tu región (Carta en América y Filipinas, A4 en el resto) a menos que elijas uno.

## Ejemplo

Una técnica de calidad midió el diámetro interior de 60 bujes de un torno CNC y corrió [estadísticas descriptivas](learn:descriptive-statistics) con los diámetros. Su panel Resultados tiene un mensaje de importación, el análisis y una nota del líder de turno: *El diámetro está centrado; revisar el calibrador neumático la próxima semana.*

Abre **Archivo › Reporte…**. La vista previa muestra la portada con el título *Estudio de diámetros, línea 4*, los datos (una columna de 60 valores, marcada porque es pequeña), el análisis con su tabla, su gráfica de resumen y su explicación, y la nota. El mensaje de importación está sin marcar, que es lo que ella quiere.

El gerente de planta lee los reportes en papel, así que desmarca los datos para dejar el reporte en dos páginas y hace clic en **PDF**. El archivo `estudio-de-diametros-linea-4.pdf` llega a su carpeta de Descargas, listo para anexarlo a un correo.

El ingeniero de procesos quiere revisar los números en Python, así que la técnica marca **Código de Python** bajo el análisis y hace clic en **Todo (ZIP)**. El ZIP trae `report.pdf`, `report.html` y `report.md`, la gráfica de resumen como `graphs/01-descriptive-statistics.svg` y `.png`, la tabla de estadísticas como `tables/01-descriptive-statistics.csv`, el script como `code/01-descriptive-statistics.py`, los datos completos como `data/data.csv` y el archivo de proyecto. El ingeniero corre el script y obtiene la misma media, 20.006 mm.

Para la presentación semanal descarga solo la gráfica de resumen en PNG con el botón pequeño junto a **Gráfica de resumen**.

## Cómo interpretar los resultados

### En palabras sencillas

Lo que muestra la vista previa es lo que recibirá el lector, salvo los saltos de página, así que revísalo ahí. Cada nombre en la portada viene de los detalles del proyecto de quien añadió el trabajo; un nombre que falta significa que esa persona nunca los llenó. Los números siguen el formato de tu región, como la coma decimal en algunas regiones de habla hispana. Un resultado que falló o que sigue corriendo queda fuera, así que vuelve a correrlo antes de descargar.

### Los detalles

- **La vista previa es el reporte.** Lo que ves junto a la lista es lo que muestran el PDF, la página web y la impresión, salvo los saltos de página.
- **Los nombres de la portada** salen de los resultados y notas del proyecto. Si falta un nombre, esa persona no llenó **Archivo › Datos del proyecto…** antes de agregar su trabajo.
- **Los números usan el formato de tu región**: coma decimal en muchas regiones de habla hispana, por ejemplo. Los archivos CSV usan el separador que corresponde, así que una hoja de cálculo los abre bien.
- **Los resultados que fallaron o que siguen corriendo** no aparecen en el reporte; vuelve a correrlos primero.

## Errores comunes

- **Mandar el reporte cuando el lector necesita el proyecto.** Un reporte es una foto de los resultados. Para que alguien revise o amplíe el trabajo, manda el archivo de proyecto (**Archivo › Descargar una copia para compartir**) o el ZIP, que lo incluye.
- **Dejar muchos datos en un reporte impreso.** Cientos de filas hacen un PDF largo que nadie lee. Desmarca los datos y anexa el CSV del ZIP.
- **Olvidar el alfabeto del PDF.** El PDF usa fuentes que tiene cualquier lector, y cubren el español, el inglés y otros idiomas de Europa occidental. El texto en otros alfabetos aparece como `?` en el PDF; la página web y el Markdown lo muestran bien.
- **Reportar sin leer.** Las explicaciones describen los números, no tu proceso. Agrega una nota con tu propia conclusión antes de compartir el reporte.

## Preguntas frecuentes

### ¿Se envían mis datos a algún lado para hacer el PDF?

No. StatLab escribe el PDF, la página web y el ZIP en tu navegador. No se sube nada.

### ¿Un compañero puede obtener el mismo reporte?

Sí. Lo que eliges en el cuadro de Reporte se guarda en el archivo de proyecto. Cuando un compañero lo abre y elige **Archivo › Reporte…**, ve el mismo reporte, con los resultados que él haya agregado.

### ¿Por qué la tabla de datos se corta en 500 filas?

Un reporte es para leerse, y una tabla de miles de filas hace difícil encontrar los resultados. Los datos completos siempre están en el archivo de proyecto y en `data.csv` dentro del ZIP.

### ¿Qué formato me conviene?

PDF para correo e impresión, la página web para leer en pantalla y para idiomas fuera de Europa occidental, Markdown para wikis y control de versiones, y el ZIP cuando alguien necesita reutilizar las gráficas, tablas o código.
