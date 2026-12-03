---
title: Recetas: repite análisis con datos nuevos o pídelos a una IA
description: Cómo las recetas de StatLab guardan las opciones de tus resultados, los repiten con datos nuevos y dejan que un asistente de IA sugiera análisis sin ver tus datos.
slug: recetas
category: data
tools: file.run-recipe, file.save-recipe, help.ai-assistants
related: project-files, project-reports, i-mr-chart, cp-cpk-pp-ppk
updated: 2026-12-03
---

Una **receta** es una lista corta de comandos de StatLab, cada uno con sus opciones, que nombra las columnas por su nombre. StatLab escribe una a partir de los resultados que ya tienes y la ejecuta con los datos que tenga la hoja en ese momento: el lote de la próxima semana, otra línea, otro turno. Como una receta es texto simple, también puede escribirla un asistente de IA. Le das al asistente un archivo que explica los comandos de StatLab, te responde con una receta y StatLab hace todos los cálculos.

## Cuándo usarla

- Haces los mismos análisis con cada lote nuevo de datos: la revisión semanal de capacidad, las gráficas de control del mes.
- Quieres que tus compañeros hagan las mismas gráficas con las mismas opciones, para que sus resultados se comparen con los tuyos.
- Quieres ayuda de un asistente de IA para elegir análisis sin enviarle tus mediciones.
- Quieres un registro legible de qué comandos y opciones produjeron un resultado.

## Cómo funciona

### Guardar una receta

Haz tus análisis como siempre y elige **Archivo › Guardar receta…**. El cuadro de diálogo lista cada resultado del panel Resultados, todos marcados; desmarca los que la receta no debe llevar y ponle un nombre. La vista previa muestra la receta tal como se guardará. **Guardar** escribe un archivo `.recipe.json` y **Copiar** pone el texto en el portapapeles.

Una receta guarda el comando de cada resultado y las opciones con que se ejecutó, con las columnas por nombre. No lleva valores de la hoja.

### Ejecutar una receta

Elige **Archivo › Ejecutar receta…** y pega una receta en el cuadro, o usa **Abrir un archivo de receta…**. También puedes pegar la respuesta completa de un asistente de IA: StatLab toma el primer bloque JSON que encuentre.

StatLab revisa cada paso con la hoja antes de ejecutar nada y lista los pasos:

- **✓** el paso está listo. Debajo aparecen las columnas que leerá.
- **✕** el paso no se puede ejecutar, con cada razón: una columna que la hoja no tiene, una opción que falta, está mal escrita o fuera de rango, opciones que no van juntas (subgrupos de 1 en una gráfica Xbarra-R, por ejemplo) o un comando que StatLab todavía no tiene.

El botón dice cuántos pasos se ejecutarán, como **Ejecutar 3 pasos** o **Ejecutar 2 de 3 pasos**. Cada paso agrega un resultado al panel Resultados, igual que su cuadro de diálogo. Un mensaje registra qué receta se ejecutó.

### El archivo de receta

```json
{
  "format": "statlab-recipe",
  "version": 1,
  "name": "Revisión de lote de ejes",
  "steps": [
    { "command": "graph.histogram", "settings": { "columns": ["Diámetro"], "fit": true } },
    { "command": "stat.control-charts.individuals.i-mr", "settings": { "columns": ["Diámetro"] } }
  ]
}
```

Cada paso nombra un comando por su identificador (`graph.histogram` es **Gráfica › Histograma**) y da sus opciones. Las opciones omitidas toman los valores con que empieza el cuadro de diálogo del comando. Los nombres de columna coinciden sin importar mayúsculas, y una columna sin nombre es `C1`, `C2`, etc., según su lugar. Las recetas ejecutan los comandos de los menús Estadísticas y Gráfica; los de Datos y Calc, que cambian la hoja, se hacen a mano.

### Recetas de un asistente de IA

Elige **Ayuda › StatLab para asistentes de IA…** y descarga el archivo. Lista cada comando que StatLab puede ejecutar con cada opción, sus valores y su valor predeterminado; el formato de las recetas; los comandos que todavía no existen; y los nombres y tipos de las columnas de tu hoja. Las estadísticas de resumen de cada columna solo se incluyen si marcas la casilla.

Dale el archivo a un asistente de IA con tu pregunta, como *"¿Está centrado el diámetro interior entre 9.98 y 10.02 mm?"*. Te responde con una receta y unas frases sobre lo que muestra cada paso. Pega la respuesta completa en **Archivo › Ejecutar receta…**. Si StatLab encuentra un problema en un paso, devuélvele el mensaje al asistente para que lo corrija.

### Recetas desde la línea de comandos

La línea de comandos de StatLab ejecuta una receta sobre un archivo de datos sin abrir la app, lo que conviene para un archivo que llega cada turno o un banco de pruebas que escribe uno por lote. Con [Node.js](https://nodejs.org/) 22 o posterior instalado:

```
npx -y https://statlab.cc/cli/statlab.tgz run semanal.recipe.json lote-12.csv -o lote-12.pdf -o lote-12.statlab
```

Lee archivos CSV, de texto y de Excel y proyectos `.statlab`, revisa cada paso como lo hace **Archivo › Ejecutar receta…**, los ejecuta con el mismo código de Python que la app y escribe el reporte como PDF, página web, Markdown o ZIP, además del proyecto y un cuaderno con el código si los pides. `statlab check` solo revisa los pasos y `statlab ai-file` escribe el archivo para asistentes de IA. El estado de salida dice si todos los pasos se ejecutaron, para que un script dé una alarma cuando no. Los datos se quedan en la computadora; la primera ejecución descarga NumPy y SciPy para Python. `statlab help --lang es` lista todas las opciones, y la guía de la app (**Ayuda › Cómo usar StatLab**) las explica.

## Ejemplo

Una ingeniera de proceso revisa cada lote de ejes de un centro de torneado: un histograma de los diámetros, una gráfica Xbarra-R y un resumen de capacidad con límites de especificación de 24.95 y 25.05 mm, con los datos en subgrupos de 5. Después de hacer los tres análisis con el primer lote, elige **Archivo › Guardar receta…**, llama a la receta *Revisión de lote de ejes* y guarda `Revisión de lote de ejes.recipe.json`.

El siguiente lote llega como archivo CSV. Lo importa con **Archivo › Importar datos…**, elige **Archivo › Ejecutar receta…** y abre el archivo de receta. Los tres pasos muestran ✓ con la columna `Diámetro`, así que hace clic en **Ejecutar 3 pasos** y en segundos tiene los mismos tres resultados para el lote nuevo.

Un mes después, un archivo de lote llama a la columna `Diam`. Ahora cada paso muestra *"La hoja no tiene una columna llamada “Diámetro”."* Cambia el nombre de la columna en la hoja y vuelve a ejecutar la receta.

Su supervisor pregunta si los ejes del turno de noche son distintos de los del turno de día. La ingeniera descarga el archivo para asistentes de IA y le pregunta a un asistente. Este responde con una receta de una gráfica de caja y una gráfica de intervalos de `Diámetro` agrupado por `Turno`, y dice que la prueba t de 2 muestras llegará en una versión posterior de StatLab. Ella pega la respuesta, ejecuta los dos pasos y lee las gráficas por su cuenta.

## Cómo interpretar los resultados

- **La lista de pasos es el plan.** Nada se ejecuta hasta que haces clic en el botón, y solo se ejecutan los pasos marcados con ✓.
- **Los resultados son resultados normales.** Muestran su código, entran en los reportes y se vuelven a calcular cuando cambian sus datos, igual que los que se hacen con los cuadros de diálogo.
- **El mensaje en el panel Resultados** dice qué receta se ejecutó y cuántos de sus pasos, así el proyecto guarda un registro.

## Errores comunes

- **Ejecutar una receta con datos que tienen otros nombres de columna.** Una receta encuentra las columnas por su nombre. Cambia el nombre de las columnas, o los nombres en la receta, en lugar de renombrar cualquier columna para que los pasos funcionen.
- **Conservar opciones que ya no aplican.** Una receta guardada con subgrupos de 5 sigue usando 5 aunque los datos nuevos se hayan tomado en subgrupos de 4. Lee los pasos antes de ejecutarlos.
- **Creerle al asistente los resultados.** El asistente escribe la receta sin ver tus datos; StatLab calcula los números. Lee tú los resultados y revisa que el análisis responda tu pregunta.
- **Compartir más de lo que tus reglas permiten.** El archivo para asistentes de IA lleva los nombres de tus columnas, y las estadísticas de resumen si las agregas. Si puedes compartir aunque sea eso con un servicio de IA depende de tu organización.

## Preguntas frecuentes

### ¿Una receta lleva mis datos?

No. Lleva comandos, opciones y nombres de columna. Los valores de la hoja se quedan en StatLab y en tu archivo de proyecto.

### ¿Puedo editar una receta a mano?

Sí. Es texto JSON simple, un paso por línea. StatLab revisa cada paso cuando la ejecutas y nombra lo que no acepta, con la ruta de la opción, como `subgroup.value`.

### ¿Qué asistentes de IA pueden escribir recetas?

Cualquier asistente que pueda leer un archivo o un mensaje largo. El archivo explica los comandos, el formato de las recetas y qué responder, así que el asistente no necesita nada más de StatLab.

### ¿Qué pasa con un paso que StatLab no puede ejecutar?

Se omite. Los demás pasos se ejecutan si así lo eliges, y el cuadro de diálogo lista las razones, para que corrijas la receta o la hoja y ejecutes el resto después.
