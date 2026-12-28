---
title: Archivos de proyecto: guardar, compartir y respaldar tu trabajo
description: Cómo StatLab guarda tus datos, resultados y notas en un archivo .statlab, cómo compartirlo con un compañero y por qué el autoguardado no es respaldo.
slug: archivos-de-proyecto
category: data
tools: file.new, file.open, file.save, file.save-as, file.share, file.details, file.preferences
related: import-data, export-data, subset-worksheet, free-statistics-software
updated: 2026-12-26
---

Un **archivo de proyecto** es un solo archivo con extensión `.statlab` que guarda todo tu proyecto: la hoja de trabajo (cada valor, nombre y tipo de columna), los resultados y notas del panel Resultados, y el título y la descripción del proyecto. Lo guardas donde guardas tu trabajo, lo vuelves a abrir después en cualquier computadora con navegador y se lo puedes mandar a un compañero, que puede agregarle cosas y devolvértelo. Es la copia segura de tu trabajo; la copia que el navegador conserva por su cuenta es solo una comodidad.

## En palabras sencillas

Un archivo de proyecto es como una carpeta que guarda todo sobre un trabajo: los datos, los resultados con sus notas, y el título y la descripción del proyecto, todo en un solo archivo que termina en .statlab. Lo guardas donde guardas tu trabajo, lo abres después en cualquier computadora con navegador, y se lo mandas a un compañero que puede añadirle cosas y devolvértelo. Es tu copia segura; lo que el navegador guarda por su cuenta es solo una comodidad.

## Cuándo usarlo

- Capturaste datos hoy y quieres seguir mañana, tal vez en otra computadora.
- Vas a hacer un cambio grande, como eliminar filas con [Subconjunto de la hoja](learn:subset-worksheet), y quieres una copia a la cual regresar.
- Quieres que un compañero revise tu análisis, agregue sus propios resultados o notas y te lo devuelva.
- Quieres pasarle un conjunto de datos a un colega con sus nombres y tipos de columna intactos, algo que un archivo de hoja de cálculo no siempre conserva.
- Llevas el registro de un estudio (una línea base de capacidad, un estudio del sistema de medición) y quieres los datos exactos que dieron el resultado.

## Cómo hacerlo en StatLab

Todos estos comandos están en el menú **Archivo**.

1. **Archivo › Guardar proyecto** (<kbd>Ctrl</kbd>+<kbd>S</kbd>). La primera vez, elige una carpeta y un nombre de archivo. Desde entonces el nombre aparece en la esquina superior derecha y en la pestaña del navegador.
2. **Archivo › Guardar proyecto como…** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>) guarda una copia con otro nombre, por ejemplo antes de probar algo arriesgado. A partir de ahí, Guardar escribe en el archivo nuevo.
3. **Archivo › Abrir proyecto…** (<kbd>Ctrl</kbd>+<kbd>O</kbd>) abre un archivo `.statlab`. También puedes arrastrar el archivo desde tu computadora y soltarlo sobre la hoja. Abrir reemplaza lo que tienes abierto; si hay cambios sin guardar, StatLab primero pregunta si quieres guardarlos.
4. **Archivo › Descargar una copia para compartir** descarga el proyecto como archivo `.statlab` para mandárselo a alguien, sin cambiar el archivo donde escribe Guardar.
5. **Archivo › Datos del proyecto…** guarda el título y la descripción del proyecto, y tu nombre, que firma los resultados y notas que agregas.
6. **Archivo › Proyecto nuevo** empieza con una hoja y unos resultados vacíos, después de preguntar si quieres guardar el trabajo sin guardar.

Un punto (**•**) junto al nombre del proyecto significa que tienes cambios que todavía no están en el archivo. El panel Resultados anota cada vez que abres un proyecto, con el número de columnas y filas y quién guardó el archivo por última vez.

Lo que hace Guardar depende de lo que permite tu navegador:

| Navegador | Qué hace Guardar |
| --- | --- |
| Chrome, Edge | Escribe sobre el mismo archivo cada vez, después de que lo eliges una vez. |
| Firefox, Safari y otros | Descarga una copia nueva a tu carpeta de Descargas cada vez. Se quitan los acentos del nombre del archivo para que todos los navegadores conserven el nombre y la extensión. |

Aparte, StatLab guarda cada cambio automáticamente en el navegador, así que cerrar la pestaña no pierde nada. Esa copia vive solo en este navegador de esta computadora. Si borras los datos de navegación se pierde, y una ventana privada la olvida al cerrarse. Usa archivos de proyecto para todo lo que quieras conservar.

Cómo se comporta StatLab no forma parte de un proyecto. **Archivo › Preferencias…** reúne el idioma, el tema claro u oscuro, el tamaño del texto, el separador decimal y el orden de las fechas, el nivel de confianza y las pruebas de causas especiales con que empiezan los diálogos, y el tamaño del papel de los reportes. Se quedan en tu navegador, así que un proyecto que compartes se abre con las preferencias de tu compañero y conserva los ajustes con que se hizo cada resultado.

## Ejemplo

Una ingeniera de procesos registra el torque de seis tornillos en una estación de ensamble nueva. Así queda la hoja cuando se va el lunes:

| C1-D Fecha | C2-T Estación | C3 Torque (N·m) |
| --- | --- | --- |
| 2026-11-30 | ST-4 | 12.45 |
| 2026-11-30 | ST-4 | 12.61 |
| 2026-11-30 | ST-4 | 12.38 |
| 2026-11-30 | ST-5 | 12.72 |
| 2026-11-30 | ST-5 | \* |
| 2026-11-30 | ST-5 | 12.55 |

(Aquí las fechas van como año-mes-día; la hoja las muestra en el orden de tu región).

Presiona <kbd>Ctrl</kbd>+<kbd>S</kbd>, llama al archivo `torque-st4-st5.statlab` y lo guarda en la carpeta de red del equipo. El punto junto al nombre desaparece.

El martes abre StatLab en una laptop en piso, elige **Archivo › Abrir proyecto…** y escoge el mismo archivo. El panel Resultados muestra *Se abrió torque-st4-st5.statlab: 3 columnas, 6 filas.* La hoja está tal como la dejó: la columna de fechas sigue siendo de fechas (C1-D), Estación sigue siendo texto y el torque faltante de la fila 5 sigue faltando; no se volvió cero. Agrega cuatro lecturas y el punto vuelve a aparecer hasta que guarda.

Su laptop usa Firefox, así que cada vez que guarda se descarga una copia nueva. Al final del turno mueve la más reciente a la carpeta de red.

El miércoles calcula la estadística descriptiva del torque, agrega una nota (*ST-5 lee más alto; revisar la calibración de la herramienta*) y elige **Archivo › Descargar una copia para compartir** para mandarle el archivo por correo al líder de mantenimiento. Él lo abre en [statlab.cc](https://statlab.cc), agrega una nota de que ya recalibró la herramienta, lo guarda y se lo regresa. Cuando ella abre la copia de él, su nota está al final de los resultados, firmada con el nombre que él escribió en **Archivo › Datos del proyecto…**.

## Cómo interpretar los resultados

### En palabras sencillas

Después de abrirlo, el panel de resultados dice cuántas columnas y filas entraron; si no es lo que esperabas, probablemente abriste una copia más vieja. El nombre arriba a la derecha es el archivo en el que escribe Guardar, y un punto junto a él significa que la hoja tiene cambios que el archivo todavía no tiene, así que guarda antes de irte. Las notas de tus compañeros aparecen firmadas con el nombre que cada uno puso en los detalles del proyecto. Si un mensaje dice que el archivo viene de una versión más nueva, recarga la página y ábrelo otra vez.

### Los detalles

- **El nombre en la esquina superior derecha** es el archivo donde escribe Guardar. Si es el archivo equivocado, usa **Guardar proyecto como…**.
- **El punto (•)** te dice que el archivo va atrasado respecto a la hoja. Sin punto, el archivo tiene exactamente lo que ves.
- **El panel Resultados** confirma cuántas columnas y filas se abrieron y dice quién guardó el archivo por última vez. Si no coinciden con lo que esperabas, probablemente abriste una copia anterior.
- **Un error que dice que el archivo se guardó con una versión más nueva** significa que alguien lo guardó con un StatLab más reciente. Recarga la página para obtener la última versión y vuelve a abrirlo.

## Errores comunes

- **Tomar el guardado automático como respaldo.** La copia automática está ligada a un navegador en una computadora. Si se borra el historial, cambias de navegador o usas una ventana privada, se pierde. Guarda un archivo de proyecto al final de cada sesión.
- **Perder la pista de las copias descargadas.** En los navegadores que descargan cada vez que guardas, el archivo más nuevo está en Descargas, quizá con un número que agrega el navegador. Abre el más reciente, o usa Chrome o Edge para guardar sobre el mismo archivo.
- **Abrir la copia de un compañero encima de tu trabajo.** Abrir reemplaza lo que tienes abierto. Cuando StatLab pregunte por los cambios sin guardar, guárdalos primero si quieres comparar las dos versiones.
- **Olvidar tu nombre.** Sin un nombre en **Archivo › Datos del proyecto…**, tus resultados y notas no quedan firmados y tu compañero no sabe quién agregó qué.
- **Exportar a CSV en lugar de guardar.** Un CSV conserva los valores pero no los tipos de columna, así que una columna de lotes como `0012` regresa como números. Usa un archivo de proyecto para tu propio trabajo y [exporta](learn:export-data) solo para compartir con otros programas.

## Preguntas frecuentes

### ¿Dónde queda guardado mi archivo de proyecto?

Donde elegiste guardarlo, o en tu carpeta de Descargas en los navegadores que descargan cada vez. StatLab nunca lo sube: el archivo va solo entre el navegador y tu computadora.

### ¿Puedo abrir un archivo .statlab en otra computadora?

Sí. Cópialo como quieras (unidad de red, memoria USB, correo) y ábrelo con **Archivo › Abrir proyecto…** en cualquier navegador moderno.

### ¿Qué contiene un archivo de proyecto?

La hoja de trabajo (datos, nombres y tipos de columna), los resultados y notas del panel Resultados con quién los agregó y cuándo, el título y la descripción del proyecto, y la configuración del reporte. Es un archivo de texto en formato JSON, con un número de versión del formato para que StatLab sepa qué versión del formato lo escribió. Los archivos guardados con versiones anteriores de StatLab se siguen abriendo.

### ¿Pueden dos personas editar el mismo proyecto al mismo tiempo?

No. Un archivo de proyecto es una copia, no un documento compartido: cada quien trabaja en su copia y la pasa al siguiente. Tomen turnos y abran la copia más reciente antes de agregarle algo.

### ¿Puedo usar datos de producción confidenciales?

StatLab nunca sube tus datos: se quedan en tu navegador y en los archivos que guardas, y no hay cuenta. Si puedes usar datos confidenciales, y con quién puedes compartir un archivo de proyecto, lo deciden las reglas de tu empresa. Trata el archivo `.statlab` como cualquier otro archivo confidencial que guardas o envías por correo.
