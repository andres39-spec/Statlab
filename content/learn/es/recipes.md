---
title: Recetas: repite análisis o deja que una IA arme tu proyecto
description: Cómo las recetas de StatLab guardan las opciones de tus resultados y los repiten con datos nuevos, y cómo un asistente de IA puede entrevistarte y darte un proyecto completo, listo para el reporte.
slug: recetas
category: data
tools: file.run-recipe, file.save-recipe, file.history, help.ai-assistants
related: project-files, project-reports, i-mr-chart, cp-cpk-pp-ppk
updated: 2026-12-26
---

Una **receta** es una lista corta de comandos de StatLab, cada uno con sus opciones, que nombra las columnas por su nombre. StatLab escribe una a partir de los resultados que ya tienes y la ejecuta con los datos que tenga la hoja en ese momento: el lote de la próxima semana, otra línea, otro turno. Una receta también puede llevar un proyecto completo: los datos, un título y una descripción, y notas entre los análisis. Como una receta es texto simple, puede escribirla un asistente de IA. Le das al asistente un archivo que explica StatLab, te pregunta qué necesitas y te pide tus datos, y te entrega un proyecto que StatLab abre y ejecuta, haciendo todos los cálculos.

## En palabras sencillas

Una receta es una lista escrita corta de pasos de StatLab, cada uno con sus ajustes, que se refiere a las columnas por su nombre, como una receta de cocina que funciona con cualquier tanda de ingredientes que tengas. StatLab escribe una a partir de análisis que ya corriste, y la vuelve a correr sobre datos nuevos, como el lote de la próxima semana, en segundos. Como es texto simple, un asistente de IA puede escribirte una después de preguntarte qué necesitas, y tú puedes revisarla antes de que corra nada.

## Cuándo usarla

- Haces los mismos análisis con cada lote nuevo de datos: la revisión semanal de capacidad, las gráficas de control del mes.
- Quieres que tus compañeros hagan las mismas gráficas con las mismas opciones, para que sus resultados se comparen con los tuyos.
- Eres nuevo en StatLab, o en la estadística, y quieres que un asistente de IA arme todo el proyecto a partir de tu pregunta y tus datos.
- Quieres ayuda de un asistente de IA para elegir análisis sin enviarle tus mediciones.
- Quieres un registro legible de qué comandos y opciones produjeron un resultado.

## Cómo funciona

### Guardar una receta

Haz tus análisis como siempre y elige **Archivo › Guardar receta…**. El cuadro de diálogo lista cada resultado del panel Resultados, todos marcados; desmarca los que la receta no debe llevar y ponle un nombre. La vista previa muestra la receta tal como se guardará. **Guardar** escribe un archivo `.recipe.json` y **Copiar** pone el texto en el portapapeles.

Una receta guarda el comando de cada resultado y las opciones con que se ejecutó, con las columnas por nombre. No lleva valores de la hoja.

### Guardar todo lo que hiciste como un guion

**Archivo › Guardar receta…** anota los análisis. Cuando los datos también necesitan la misma preparación cada vez (quitar las piezas de prueba, restar la tara, apilar cuatro cabezales en una columna), guarda el trabajo completo desde **Archivo › Historial de comandos…**. Lista cada comando que ejecutaste desde que abriste el proyecto, en orden: los de los menús **Datos** y **Calc** con lo que hicieron, y los de **Estadísticas** y **Gráfica** con las columnas que leyeron. Marca los que son parte del trabajo, ponle un nombre y elige **Guardar como receta…**. El mismo cuadro de diálogo vuelve a ejecutar los comandos marcados en la hoja como está ahora.

Un guion puede llevar estos comandos de Datos y Calc: ordenar, subconjunto, apilar, desapilar, recodificar, cambiar el tipo de datos, extraer de fecha y hora, la calculadora, datos con patrón, datos aleatorios y distribuciones de probabilidad. No incluye lo que escribiste, pegaste o importaste, ni las filas y columnas que insertaste o eliminaste a mano; el historial marca dónde ocurrió.

### Ejecutar una receta

Elige **Archivo › Ejecutar receta…** y pega una receta en el cuadro, o usa **Abrir un archivo de receta…**. También puedes pegar la respuesta completa de un asistente de IA: StatLab toma el primer bloque JSON que encuentre.

StatLab revisa cada paso con la hoja antes de ejecutar nada y lista los pasos:

- **✓** el paso está listo. Debajo aparecen las columnas que leerá.
- **✕** el paso no se puede ejecutar, con cada razón: una columna que la hoja no tiene, una opción que falta, está mal escrita o fuera de rango, opciones que no van juntas (subgrupos de 1 en una gráfica Xbarra-R, por ejemplo) o un comando que StatLab todavía no tiene.
- **✎** una nota, que entra al panel Resultados tal como está escrita.

El botón dice cuántos pasos se ejecutarán, como **Ejecutar 3 pasos** o **Ejecutar 2 de 3 pasos**. Cada paso agrega un resultado o una nota al panel Resultados, igual que su cuadro de diálogo. Un mensaje registra qué receta se ejecutó.

### El archivo de receta

```json
{
  "format": "statlab-recipe",
  "version": 2,
  "name": "Revisión de lote de ejes",
  "steps": [
    { "command": "graph.histogram", "settings": { "columns": ["Diámetro"], "fit": true } },
    { "command": "stat.control-charts.individuals.i-mr", "settings": { "columns": ["Diámetro"] } }
  ]
}
```

Cada paso nombra un comando por su identificador (`graph.histogram` es **Gráfica › Histograma**) y da sus opciones. Las opciones omitidas toman los valores con que empieza el cuadro de diálogo del comando. Los nombres de columna coinciden sin importar mayúsculas, y una columna sin nombre es `C1`, `C2`, etc., según su lugar. 

Una receta que también prepara los datos lleva `"version": 3`, y sus pasos de Datos y Calc cambian la hoja para los pasos que siguen:

```json
{
  "format": "statlab-recipe",
  "version": 3,
  "name": "Pesos netos del día",
  "steps": [
    { "command": "data.subset", "settings": { "condition": "'Tara' > 0", "keep": true } },
    { "command": "calc.calculator", "settings": { "formula": "'Bruto' - 'Tara'", "name": "Neto" } },
    { "command": "stat.control-charts.individuals.i-mr", "settings": { "columns": ["Neto"] } }
  ]
}
```

Esta elimina las filas sin tara, calcula el peso neto de cada frasco y lo grafica. Cada paso se revisa con la hoja como la dejan los pasos anteriores, así que la gráfica encuentra la columna `Neto` que crea la calculadora. En la app, un paso que cambió la hoja se deshace con <kbd>Ctrl</kbd>+<kbd>Z</kbd>; en la línea de comandos, el proyecto lleva la hoja como la dejó el último paso, y tu archivo de datos queda como estaba.

### Un proyecto completo en un archivo

Una receta también puede traer sus propios datos, una descripción y notas:

```json
{
  "format": "statlab-recipe",
  "version": 2,
  "name": "Diámetros de ejes del torno 3",
  "description": "¿El torno 3 hace ejes dentro de 25.00 ± 0.05 mm?",
  "data": {
    "columns": [
      { "name": "Diámetro (mm)", "type": "numeric", "values": [25.012, 24.998, 25.004, 25.021, 24.99, 25.007] },
      { "name": "Operador", "type": "text", "values": ["Ana", "Ana", "Ana", "Luis", "Luis", "Luis"] }
    ]
  },
  "steps": [
    { "note": "Seis ejes medidos en el orden en que se hicieron. Primero, ¿el diámetro es estable?" },
    { "command": "stat.control-charts.individuals.i-mr", "settings": { "columns": ["Diámetro (mm)"] } },
    { "note": "Después, ¿los dos operadores son distintos?" },
    { "command": "graph.boxplot", "settings": { "columns": ["Diámetro (mm)"], "group": "Operador" } }
  ]
}
```

Las columnas son `numeric` (números JSON), `text` (textos) o `date` (escritas `"2026-12-01"` o `"2026-12-01 14:30"`), con `null` para un valor faltante. Una receta así empieza un proyecto nuevo: Ejecutar receta muestra los datos y revisa los pasos con ellos, y **Empezar el proyecto** pone los datos en la hoja, toma el nombre y la descripción como detalles del proyecto y agrega las notas y los resultados en orden. Si los datos tienen un problema, como texto en una columna numérica, StatLab lo nombra por columna y fila y no ejecuta nada. **Archivo › Abrir proyecto…** también abre un archivo de receta, igual que soltarlo sobre StatLab.

### Proyectos de un asistente de IA

Descarga el archivo para asistentes de IA: en StatLab, **Ayuda › StatLab para asistentes de IA…**, o directo del sitio, sin abrir StatLab, en [statlab.cc/ai/statlab-para-asistentes-de-ia.md](https://statlab.cc/ai/statlab-para-asistentes-de-ia.md). Dáselo a un asistente de IA con tu pregunta, como *"¿Está centrado el diámetro interior entre 9.98 y 10.02 mm?"*.

El archivo le indica al asistente que te entreviste: qué quieres averiguar, los datos que necesita (límites de especificación, cómo se tomaron las muestras) y después tus datos, que pegas desde una hoja de cálculo, adjuntas o escribes. Te lee tus datos de vuelta, te pregunta por lo que se vea raro y te propone un plan. Luego escribe todo el proyecto como una receta: tus datos, un título y una descripción, notas que explican cada paso y los análisis. Abre su archivo con **Archivo › Abrir proyecto…**, o pega su respuesta en **Archivo › Ejecutar receta…**, y haz clic en **Empezar el proyecto**. El proyecto queda listo para **Archivo › Reporte…**, y si StatLab encuentra un problema, devuélvele el mensaje al asistente para que lo corrija.

El archivo lista cada comando que StatLab puede ejecutar con cada opción, sus valores y su valor predeterminado, qué preguntas responde cada comando, el formato del proyecto con un ejemplo completo y los comandos que todavía no existen. Hecho desde la app, también da los nombres y tipos de las columnas de tu hoja, para que el asistente escriba una receta para datos que ya tienes; las estadísticas de resumen de cada columna solo se incluyen si marcas la casilla. Le indica al asistente que nunca dé resultados: todos los números salen de StatLab.

### Recetas desde la línea de comandos

La línea de comandos de StatLab ejecuta una receta sobre un archivo de datos sin abrir la app, lo que conviene para un archivo que llega cada turno o un banco de pruebas que escribe uno por lote. Con [Node.js](https://nodejs.org/) 22 o posterior instalado:

```
npx -y https://statlab.cc/cli/statlab-2.6.0.tgz run semanal.recipe.json lote-12.csv -o lote-12.pdf -o lote-12.statlab
```

Lee archivos CSV, de texto y de Excel y proyectos `.statlab`, revisa cada paso como lo hace **Archivo › Ejecutar receta…**, los ejecuta con los mismos cálculos que la app y escribe el reporte como PDF, página web, Markdown o ZIP, además del proyecto y un cuaderno con el código si los pides. Una receta que trae sus propios datos no necesita archivo de datos. `statlab check` solo revisa los pasos y `statlab ai-file` escribe el archivo para asistentes de IA. El estado de salida dice si todos los pasos se ejecutaron, para que un script dé una alarma cuando no. Los datos se quedan en la computadora y no se descarga nada más: la línea de comandos es el código propio de StatLab en Rust, sin Python. Sin Node.js, la misma línea de comandos es un programa para Windows, macOS y Linux en [las versiones de StatLab en GitHub](https://github.com/andres39-spec/Statlab/releases/latest). `statlab help --lang es` lista todas las opciones, y la guía de la app (**Ayuda › Cómo usar StatLab**) las explica.

### Apps de IA en tu computadora (MCP)

Las apps de IA compatibles con el Model Context Protocol, como Claude y Codex, pueden ejecutar StatLab por su cuenta con `statlab mcp`. Agrégalo una vez, por ejemplo con `claude mcp add statlab -- npx -y https://statlab.cc/cli/statlab-2.6.0.tgz mcp`, y la app obtiene cuatro herramientas: la guía, una descripción de un archivo de datos (columnas, tipos y estadísticas de resumen, nunca los valores), una revisión y una ejecución que escribe el reporte y el proyecto `.statlab`. La app te entrevista como dice el archivo para asistentes de IA, ejecuta el proyecto en tu computadora y te explica el reporte con los números de StatLab.

En Claude Code, el plugin de StatLab lo configura por ti: ejecuta `claude plugin marketplace add andres39-spec/Statlab` y luego `claude plugin install statlab@statlab`. La sección de la guía de uso sobre conectar una app de IA tiene los comandos para otras apps y cómo actualizar.

## Ejemplo

Una ingeniera de proceso revisa cada lote de ejes de un centro de torneado: un histograma de los diámetros, una gráfica Xbarra-R y un resumen de capacidad con límites de especificación de 24.95 y 25.05 mm, con los datos en subgrupos de 5. Después de hacer los tres análisis con el primer lote, elige **Archivo › Guardar receta…**, llama a la receta *Revisión de lote de ejes* y guarda `Revisión de lote de ejes.recipe.json`.

El siguiente lote llega como archivo CSV. Lo importa con **Archivo › Importar datos…**, elige **Archivo › Ejecutar receta…** y abre el archivo de receta. Los tres pasos muestran ✓ con la columna `Diámetro`, así que hace clic en **Ejecutar 3 pasos** y en segundos tiene los mismos tres resultados para el lote nuevo.

Un mes después, un archivo de lote llama a la columna `Diam`. Ahora cada paso muestra *"La hoja no tiene una columna llamada “Diámetro”."* Cambia el nombre de la columna en la hoja y vuelve a ejecutar la receta.

Su supervisor pregunta si los ejes del turno de noche son distintos de los del turno de día. La ingeniera descarga el archivo para asistentes de IA y le pregunta a un asistente. Este responde con una receta de una gráfica de caja de `Diámetro` agrupado por `Turno` y una prueba t de 2 muestras de `Diámetro` entre los dos turnos. Ella pega la respuesta, ejecuta los dos pasos y lee la gráfica y la prueba por su cuenta.

## Cómo interpretar los resultados

### En palabras sencillas

Antes de que corra nada, la lista de pasos muestra una marca junto a cada paso que puede correr con la hoja actual, y un mensaje junto a los que no, como un nombre de columna que la hoja no tiene. Corrige la causa, a menudo renombrando una columna, y abre la receta otra vez. Los resultados que produce son resultados normales: muestran su código, entran en los reportes y se actualizan cuando cambian sus datos. El panel de resultados registra qué receta corrió y cuántos de sus pasos, así que el proyecto guarda un rastro.

### Los detalles

- **La lista de pasos es el plan.** Nada se ejecuta hasta que haces clic en el botón, y solo se ejecutan los pasos marcados con ✓.
- **Los resultados son resultados normales.** Muestran su código, entran en los reportes y se vuelven a calcular cuando cambian sus datos, igual que los que se hacen con los cuadros de diálogo.
- **El mensaje en el panel Resultados** dice qué receta se ejecutó y cuántos de sus pasos, así el proyecto guarda un registro.

## Errores comunes

- **Ejecutar un guion dos veces en la misma hoja.** Un guion que ordena y toma subconjuntos no hace daño la segunda vez, pero uno que calcula o apila columnas las agrega otra vez. Ejecútalo con datos recién importados.
- **Ejecutar una receta con datos que tienen otros nombres de columna.** Una receta encuentra las columnas por su nombre. Cambia el nombre de las columnas, o los nombres en la receta, en lugar de renombrar cualquier columna para que los pasos funcionen.
- **Conservar opciones que ya no aplican.** Una receta guardada con subgrupos de 5 sigue usando 5 aunque los datos nuevos se hayan tomado en subgrupos de 4. Lee los pasos antes de ejecutarlos.
- **Creerle al asistente los resultados.** El asistente escribe la receta sin ver tus datos; StatLab calcula los números. Lee tú los resultados y revisa que el análisis responda tu pregunta.
- **Compartir más de lo que tus reglas permiten.** Los datos que le das a un asistente de IA van a la empresa que lo opera. El archivo para asistentes de IA lleva los nombres de tus columnas, y las estadísticas de resumen si las agregas. Si puedes compartir tus datos, o aunque sea eso, depende de tu organización.

## Preguntas frecuentes

### ¿Una receta lleva mis datos?

Una que guarda StatLab, no: lleva comandos, opciones y nombres de columna, y los valores de la hoja se quedan en StatLab y en tu archivo de proyecto. Una receta puede llevar datos, como el proyecto de un asistente de IA, pero solo los que alguien escribió en ella.

### ¿Puedo editar una receta a mano?

Sí. Es texto JSON simple, un paso por línea. StatLab revisa cada paso cuando la ejecutas y nombra lo que no acepta, con la ruta de la opción, como `subgroup.value`.

### ¿Qué asistentes de IA pueden escribir recetas?

Cualquier asistente que pueda leer un archivo o un mensaje largo. El archivo explica cómo entrevistarte, los comandos, el formato del proyecto y qué responder, así que el asistente no necesita nada más de StatLab.

### ¿Qué pasa con un paso que StatLab no puede ejecutar?

Se omite. Los demás pasos se ejecutan si así lo eliges, y el cuadro de diálogo lista las razones, para que corrijas la receta o la hoja y ejecutes el resto después.
