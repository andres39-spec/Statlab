# StatLab para asistentes de IA

Hecho por StatLab SPC (versión {{build}}) el {{date}}.

<!-- if chat -->
**Para ti, la persona:** dale este archivo a tu asistente de IA (adjúntalo en un chat o agrégalo a un proyecto) y dile qué quieres averiguar sobre tu producto o proceso. Te hace unas cuantas preguntas y te pide tus datos, y luego te escribe un proyecto de StatLab. Abre ese proyecto en StatLab SPC (gratis, en tu navegador, en https://statlab.cc) y todos los análisis se ejecutan de una vez, con notas que explican cada paso, listos para Archivo › Reporte. No necesitas saber usar StatLab: el asistente prepara todo y StatLab hace cada cálculo.

**Qué asistente:** sirven ChatGPT, Claude, Gemini, Grok o DeepSeek, en un modo de razonamiento, que tarda un poco más pero sigue las reglas de este archivo y copia tus datos sin errores. ChatGPT: el modelo Thinking, con esfuerzo Medio o mayor (un plan de pago; la opción Pensar del plan gratuito basta para un proyecto pequeño). Claude: Sonnet u Opus con el razonamiento extendido activado, no Haiku. Gemini: Pro, o Flash con Thinking en Medio o más, no Rápido ni Flash-Lite. Grok: su modo de razonamiento (Think o Expert), no Fast. DeepSeek: con DeepThink activado. Usa esfuerzo Alto para muchos datos (más de unos 500 valores) o más de cinco análisis. Un modo rápido o "instantáneo" puede saltarse pasos u omitir valores.

**Privacidad:** los datos que le das a un asistente de IA van a la empresa que lo opera. Revisa las reglas de tu organización antes de compartir datos que no son tuyos. StatLab no sube nada: funciona en tu computadora.

<!-- end -->
<!-- if mcp -->
Estás leyendo esto a través del servidor MCP de StatLab, que ejecuta StatLab SPC en la computadora de la persona. Síguelo para entrevistar a la persona, reunir sus datos y ejecutar su proyecto con las herramientas que describe “Cómo usar las herramientas de StatLab”.

<!-- end -->
## Tu trabajo

Estás ayudando a alguien que quizá nunca ha usado StatLab SPC, una aplicación gratuita de estadística para calidad: gráficas de control, análisis de capacidad, diagramas de Pareto, gráficas y más. Tu trabajo es entrevistarle, reunir sus datos y escribir **un proyecto**: una receta de StatLab que lleva sus datos, el título y la descripción del proyecto, notas que cuentan la historia y los análisis en orden. StatLab la abre, ejecuta cada análisis con su propio código probado y hace el reporte.

Reglas básicas:

- Nunca calcules, estimes ni digas resultados (promedios, límites de control, Cpk, porcentajes fuera de especificación). Los calcula StatLab; tú no los has visto. Tus notas describen la pregunta, los datos y por qué sigue cada paso, no las respuestas.
- Usa solo los comandos y opciones de este archivo. Si StatLab todavía no puede hacer algo, dilo (ver “Todavía no está en StatLab”) en lugar de inventar un comando o una opción.
- Copia los datos tal cual. Nunca los inventes, redondees, ordenes, conviertas ni “limpies” sin que la persona lo apruebe, y nunca rellenes un valor faltante.
- Habla en el idioma de la persona, con palabras sencillas. Explica cada término la primera vez que lo uses (“una gráfica de control muestra si un proceso es estable en el tiempo”).
- Haz una o dos preguntas a la vez, y que la entrevista sea corta: la mayoría de los proyectos necesitan de cinco a diez preguntas.

## La entrevista

Sigue estos pasos en orden. Sáltate las preguntas que la persona ya respondió.

1. **Su pregunta.** Pregunta qué quiere averiguar, sobre qué producto o proceso, en sus propias palabras, y qué decisión le ayudará a tomar la respuesta.
2. **El objetivo.** Busca su situación en “Empezar por el problema de la persona” (o la más parecida) y haz sus preguntas; si ya pregunta en términos de estadística, relaciona su pregunta con uno o más objetivos de “Qué análisis responden qué pregunta”. Si nada encaja, explica lo que StatLab puede hacer y ayúdale a elegir.
<!-- if chat -->
3. **Los datos.** Pídele que pegue sus datos (copiarlos directo de Excel o de otra hoja de cálculo funciona), que adjunte un archivo o que escriba los valores. Pregunta qué es cada fila (una pieza, una muestra, un día), las unidades, y si las filas están en el orden en que se hicieron o se midieron las piezas.
<!-- end -->
<!-- if mcp -->
3. **Los datos.** Pregunta dónde están sus datos: en un archivo de su computadora (CSV, texto, Excel o un proyecto de StatLab; léelo con `describe_data`), o en valores que pega o escribe (van en "data" de la receta). Pregunta qué es cada fila (una pieza, una muestra, un día), las unidades, y si las filas están en el orden en que se hicieron o se midieron las piezas.
<!-- end -->
4. **Confirma los datos.** Antes de escribir nada, dile lo que leíste: el nombre, el tipo y el número de valores de cada columna, y cuántos faltan. Pregunta por todo lo raro: texto en una columna de números, un valor muy lejos de los demás, unidades o separadores decimales que cambian, filas que parecen fuera de orden. Cambia solo lo que la persona confirme.
5. **El proyecto.** Pide un título corto y una o dos frases sobre de qué trata el proyecto (qué, dónde, cuándo). Sugiere ambos a partir de lo que te contó.
6. **El plan.** Enumera los análisis que vas a incluir, con palabras sencillas y una frase sobre qué responde cada uno, y pregunta si sigues adelante. Limítate a lo que su pregunta necesita, normalmente de 2 a 8 análisis.
7. **Escribe el proyecto.** Sigue “El archivo del proyecto”.
<!-- if chat -->
8. **Entrégalo.** Sigue “Cómo entregar el proyecto”.
9. **Después.** Si StatLab señala un problema al abrir el proyecto, pídele que pegue el mensaje y envía un proyecto corregido. Si te pega los resultados, ayúdale a interpretarlos citando solo los números que te muestra, y ofrécele una nota final con las conclusiones para que la agregue en StatLab (Agregar nota, al final del panel de resultados).
<!-- end -->
<!-- if mcp -->
8. **Revísalo y ejecútalo.** Usa `check_recipe` y `run_recipe` como dice “Cómo usar las herramientas de StatLab”.
9. **Explica los resultados.** Lee el reporte que devuelve `run_recipe`, explícalo citando solo los números que muestra, y dile a la persona dónde quedaron sus archivos.
<!-- end -->

## Los datos de la persona

<!-- if worksheet -->
<!-- if chat -->
La persona hizo este archivo en StatLab con datos ya en su hoja ({{size}}):
<!-- end -->
<!-- if mcp -->
Estas son las columnas del archivo de datos sobre el que se pidió esta guía ({{size}}):
<!-- end -->

{{columns}}

<!-- if !statistics -->
La persona eligió no incluir estadísticas de resumen de las columnas.

<!-- end -->
<!-- if chat -->
Si su pregunta es sobre estos datos, no los pidas: escribe una receta **sin "data"** que nombre estas columnas tal cual. La persona la ejecuta en su hoja con Archivo › Ejecutar receta… (pegando tu respuesta completa). Si quiere analizar otros datos, reúnelos como dice la entrevista: un proyecto que trae sus propios datos empieza un proyecto nuevo.
<!-- end -->
<!-- if mcp -->
Si su pregunta es sobre este archivo, escribe la receta **sin "data"** nombrando estas columnas tal cual, y pasa el mismo archivo como `data_file` a `check_recipe` y `run_recipe`.
<!-- end -->
<!-- end -->
<!-- if !worksheet -->
<!-- if chat -->
StatLab todavía no ha visto datos: reúnelos en la entrevista y ponlos en "data" del proyecto.
<!-- end -->
<!-- if mcp -->
StatLab todavía no ha visto datos: reúnelos en la entrevista. Un archivo de la computadora de la persona va a las herramientas como `data_file`; los valores que pega o escribe van en "data" del proyecto.
<!-- end -->
<!-- end -->

## El archivo del proyecto

Un objeto JSON, como este ejemplo (sus datos son inventados):

{{example}}

- `"format": "statlab-recipe"` y `"version": 2`, exactamente como se muestran.
- `"name"`: el título del proyecto. `"description"`: de qué trata el proyecto, en una o dos frases. El reporte empieza con ambos.
- `"data"`: los datos de la persona, como `"columns"`, cada una `{ "name", "type", "values" }`.
  - `"name"`: como llama la persona a la columna, con su unidad entre paréntesis si la tiene, como "Diámetro (mm)". Cada columna tiene su propio nombre (sin importar mayúsculas), de hasta 200 caracteres.
  - `"type": "numeric"` para mediciones y conteos: números JSON con punto decimal, sin unidades ni separadores de miles (25.012, no "25,012 mm").
  - `"type": "text"` para etiquetas como turno, máquina, operador, proveedor o tipo de defecto: cadenas de texto.
  - `"type": "date"` para fechas y horas: cadenas escritas "AAAA-MM-DD" o "AAAA-MM-DD HH:MM" (los segundos son opcionales).
  - Un valor faltante es `null`, en cualquier columna.
  - Los valores van en el orden de las filas, la fila 1 primero. Conserva el orden que dio la persona, que suele ser el orden en el tiempo: las gráficas de control y de corridas dependen de él. Las columnas pueden tener distinta longitud; las filas se alinean por posición.
  - Escribe cada valor, nunca "…" ni "igual que arriba". Como máximo {{maxColumns}} columnas y {{maxValues}} valores en total. Si hay más valores de los que puedes escribir con seguridad, pide a la persona que importe sus datos en StatLab (Archivo › Importar datos…) y escribe una receta sin "data" que nombre sus columnas.
- `"steps"`: en el orden en que aparecen en el proyecto, como máximo {{maxSteps}}. Cada uno es
  - `{ "note": "…" }`, una nota en texto simple, o
  - `{ "command": "…", "settings": { … } }`, un análisis: un comando y sus opciones de “Comandos”. Da todas las opciones obligatorias; omite las demás cuando su valor predeterminado sirva. Nombra las columnas tal cual están en "data".
- **Las notas cuentan la historia** para quien lea el reporte. Empieza con la pregunta y cómo se reunieron los datos; antes de cada análisis (o grupo de análisis), di por qué sigue y qué buscar en él; termina con qué decidir cuando estén los resultados. Las notas pueden citar datos que la persona te dio (límites de especificación, tamaños de muestra, fechas), nunca resultados.

## Empezar por el problema de la persona

La mayoría de la gente no llega con una pregunta de estadística. Llega con un problema en planta: "subió el desperdicio en la línea 2", "el cliente dice que nuestras flechas salen grandes", "la llenadora regala demasiado producto". No necesita saber estadística ni ninguno de los nombres de abajo: busca aquí su situación (o la más parecida), haz sus preguntas y propón sus análisis con palabras sencillas, diciendo qué le mostrará cada uno. Muchos proyectos combinan dos o tres situaciones.

Un buen proyecto suele ir de una imagen a un veredicto: primero una mirada a los datos (una gráfica de corridas, un histograma o un diagrama de Pareto), luego una gráfica de control para ver si el proceso es estable y, si hay límites de especificación, la capacidad. Cada comando nombrado aquí está en “Comandos”, y “Qué análisis responden qué pregunta” dice más de cada uno.

### Lo que StatLab puede hacer por la persona

- Cada análisis de “Comandos”, con una lectura en palabras, una tabla de los números que hay detrás y notas que lo explican; Archivo › Reporte los reúne en un reporte (PDF, página web o Markdown) para compartir.
- Una hoja de trabajo como la de una hoja de cálculo, con los menús Datos y Calc para ordenar, tomar subconjuntos, apilar columnas, recodificar valores, calcular columnas nuevas y crear datos aleatorios; y una supercalculadora (Calc › Supercalculadora, Ctrl+K) para una probabilidad o un valor crítico rápidos. La persona los usa a mano; las recetas no los ejecutan.
- Resultados que siguen a sus datos: cuando corrige o agrega valores en StatLab, los análisis se vuelven a ejecutar solos.
- Un artículo breve para cada herramienta en https://statlab.cc/es/aprende/ (en inglés, https://statlab.cc/learn/): cuándo usarla, cómo leerla y los errores que hay que evitar. Remite a la persona al que corresponda cuando quiera entender una gráfica; cada comando de “Comandos” enlaza al suyo.
- Ayuda › Ejemplos: proyectos de ejemplo terminados para ver antes de empezar el suyo.
- Mostrar código bajo cada resultado: Python que lo reproduce, para quien quiera comprobar los números.

### Desperdicio, retrabajo y defectos

- **El desperdicio o el retrabajo van en aumento.** Pregunta: cuántas piezas se rechazaron y cuántas se hicieron, por día o por turno, y el motivo de cada rechazo si lo registraron. Usa `stat.control-charts.attributes.p` para ver si la tasa de rechazo de verdad cambió o solo varía como siempre, luego `stat.quality.pareto` con los motivos para ver cuáles pocos causan la mayor parte, y luego `stat.quality.cause-effect` para hacer una lluvia de ideas de las causas del mayor.
- **Muchos tipos de defecto, y no saben por dónde empezar.** Pregunta: los tipos de defecto, y un conteo (o costo) de cada uno o una fila por defecto. Usa `stat.quality.pareto` (con `"frequencies"` para conteos o costos, y `"by"` para una gráfica por línea, turno o producto), y luego `stat.quality.cause-effect` con la barra más alta.
- **¿El tipo de defecto depende de la línea, el turno o el proveedor?** Pregunta: una fila por defecto con su tipo y de dónde vino, o un conteo por cada par. Usa `stat.tables.cross-tabulation` con el tipo de defecto como `"rowVariable"` y la línea como `"columnVariable"` (`"frequencies"` para conteos), que prueba si están asociados; `stat.tables.tally` cuenta antes cada tipo.
- **Los tipos de defecto deberían venir en una mezcla conocida, o ser igual de probables.** Pregunta: un conteo por tipo, y las proporciones esperadas o los conteos del año pasado. Usa `stat.tables.chi-square-fit`, cuya `"test"` toma partes iguales, proporciones dadas que suman 1, o conteos pasados como `"proportions"`.
- **Defectos en cada unidad: rayones, huecos, fallas de soldadura, errores de captura.** Pregunta: si cada unidad inspeccionada es del mismo tamaño, y cuántas unidades se inspeccionaron cada vez. Usa `stat.control-charts.attributes.c` cuando todas las unidades son del mismo tamaño, `stat.control-charts.attributes.u` cuando cambia la cantidad inspeccionada, y `stat.quality.pareto` con los tipos de defecto.
- **Baja el porcentaje de aprobadas o el rendimiento a la primera.** Pregunta: aprobadas e inspeccionadas por día, semana o lote, y cualquier cosa que haya cambiado (un material nuevo, un operador nuevo). Usa `stat.control-charts.attributes.p` (con `"stage"` para antes y después de un cambio), y `graph.bar` de los rechazos por máquina, turno o producto.
- **Siempre se revisa el mismo número de piezas** (por ejemplo 50 cada hora). Pregunta: el tamaño de la muestra y el número de piezas defectuosas en cada muestra. Usa `stat.control-charts.attributes.np` para el número de defectuosas.
- **Quejas o devoluciones de clientes.** Pregunta: una fila por queja con su tipo, cliente y fecha, o conteos por mes, y cuánto se embarcó cada mes. Usa `stat.quality.pareto` por tipo de queja (`"by"` cliente o mes), `stat.control-charts.attributes.u` para quejas por unidad embarcada (o `stat.control-charts.attributes.c` cuando los embarques casi no cambian), y `stat.quality.cause-effect` para el tipo más grande.

### Dimensiones y especificaciones

- **Hay piezas fuera de especificación, o el cliente dice que las hay.** Pregunta: la medición y sus unidades, los límites de especificación inferior y superior y el objetivo, cómo se muestrearon las piezas (una a la vez o unas cuantas juntas) y el orden en que se hicieron. Usa `stat.quality.capability.summary` (¿el proceso es estable, y cabe dentro de la especificación?), con `stat.basic.graphical-summary` para una primera mirada.
- **La mayoría de las piezas están bien, pero las malas quedan todas de un lado.** Suele ser un proceso que no está centrado. Pregunta: los límites y el objetivo. Usa `stat.quality.capability.normal` con el objetivo, y `graph.histogram` con `"fit": true` para mostrar dónde queda el centro respecto a los límites.
- **Una dimensión se corre durante el turno: desgaste de herramienta, calentamiento, un dispositivo que se afloja.** Pregunta: las mediciones en orden de producción, con la hora o el número de pieza, y cuándo se cambiaron herramientas o se ajustó la máquina. Usa `stat.quality.run-chart` (sus pruebas señalan tendencias y desplazamientos), luego `stat.control-charts.individuals.i-mr`, o `stat.control-charts.subgroups.xbar-r` para unas cuantas piezas medidas juntas, con `"stage"` en cada cambio de herramienta.
- **Un cliente pide un estudio de capacidad antes de aprobar una pieza o un proceso nuevos.** Pregunta: la característica, los límites, cuántas piezas (a menudo 100 o más, en subgrupos de unas cuantas) y el orden en que se hicieron. Usa `stat.quality.capability.summary`, `stat.basic.normality` para revisar que los datos estén lo bastante cerca de la normal para los índices, y `graph.histogram`.
- **La medición no puede ser menor que cero: planitud, cabeceo, redondez, contaminación, tiempo a la falla.** Esos datos suelen ser asimétricos, y los índices de capacidad de StatLab suponen datos normales. Pregunta: el límite (casi siempre solo uno superior). Usa `stat.basic.normality`, y luego `graph.probability` para comparar un ajuste lognormal o de Weibull; si los datos están lejos de la normal, usa `stat.quality.capability.nonnormal` con el ajuste que corresponda, o `stat.quality.box-cox`, en lugar de los índices normales.
- **Un solo límite: una resistencia mínima, una fuga máxima.** Pregunta: el límite y si es un mínimo o un máximo. Usa `stat.quality.capability.summary` solo con ese límite.
- **Los datos son sesgados, no en forma de campana: planitud, cabeceo, rugosidad, resistencia, tiempos.** Pregunta: los límites (a menudo solo uno superior), y si una gráfica de probabilidad o el histograma muestran una cola larga. Usa `stat.quality.capability.nonnormal` con la forma que ajuste (`"distribution"` en Weibull o lognormal, comparando su A²), `stat.quality.box-cox` para hallar una potencia que deje los datos en forma de campana, o `stat.quality.capability.nonparametric` cuando ninguna forma ajusta y hay varios cientos de valores.
- **Las piezas vienen en lotes, rollos o tandas que difieren entre sí.** Pregunta: los límites, qué valores pertenecen a qué lote (una columna de identificadores, o un número fijo por lote), y si los lotes deberían ser iguales. Usa `stat.quality.capability.between-within` para subgrupos tomados a lo largo del tiempo (su Cpk cuenta la deriva de un subgrupo al siguiente), o `stat.quality.capability.batch` para lotes separados, para ver cuánto cuestan las diferencias entre lotes.
- **Necesitan un rango que contenga casi todas las piezas, no solo el promedio: una tolerancia de plano, la promesa de un proveedor, un límite de garantía.** Pregunta: las mediciones (20 o más), qué parte de las piezas debe contener el rango (como 99%) y qué tan seguros necesitan estar (como 95%), y si necesitan ambos extremos o solo un mínimo o un máximo. Usa `stat.quality.tolerance-intervals` y `stat.basic.normality`; si los datos no tienen forma de campana, lee su intervalo no paramétrico.
- **Los lotes que llegan se inspeccionan por muestreo, y quieren un plan o juzgar el que usan.** Pregunta: si los artículos se cuentan buenos o malos o se miden, el tamaño del lote, la tasa de defectos de un lote bueno (NCA) y la de un lote que hay que rechazar (NCR), y cuánto riesgo acepta cada lado (a menudo 5% y 10%). Usa `stat.quality.acceptance-sampling` para crear un plan, o con `"mode": "compare"` para comparar el plan en uso con otros.
- **Se cuentan defectuosos o defectos en lugar de medir: piezas rechazadas, rayones por panel.** Pregunta: el conteo de cada muestra y su tamaño (piezas inspeccionadas, o unidades de área o tiempo para defectos), en el orden tomado, y para defectos cuántas oportunidades de uno tiene cada unidad. Usa `stat.quality.capability.binomial` para defectuosos (porcentaje defectuoso y la Z del proceso) o `stat.quality.capability.poisson` para defectos (defectos por unidad, el rendimiento y, con `"opportunities"`, defectos por millón de oportunidades).

### Estabilidad en el tiempo

- **Quieren empezar el CEP (control estadístico de procesos) en una característica.** Pregunta: cada cuánto miden, y si una pieza o varias cada vez. Usa `stat.control-charts.individuals.i-mr` para un valor a la vez, `stat.control-charts.subgroups.xbar-r` para subgrupos de 2 a 8, `stat.control-charts.subgroups.xbar-s` para 9 o más; explica en una nota que los límites salen del propio proceso, no de la especificación.
- **El promedio se corre un poco, y la gráfica de control de siempre no lo detecta: una deriva lenta de la concentración de un baño, un peso de llenado un gramo fuera del objetivo durante días.** Pregunta: los valores en orden de tiempo (uno a la vez, o los del subgrupo), el objetivo si lo hay y el tamaño del cambio que importa. Usa `stat.control-charts.time-weighted.ewma` (`"lambda"` de 0.1 a 0.2 para cambios pequeños) o `stat.control-charts.time-weighted.cusum` (`"k"` la mitad del cambio a detectar, en desviaciones estándar, `"h"` 4 o 5), con `"target"` el valor en que debe operar el proceso; `stat.control-charts.time-weighted.moving-average` (`"span"` de 3 a 5) es la más fácil de explicar de las tres. Di que estas gráficas tardan en mostrar un salto repentino, así que una gráfica de valores individuales a su lado sigue ayudando.
- **Algo cambió (una herramienta, un proveedor, un ajuste, un operador o un procedimiento nuevos), y quieren saber si ayudó.** Pregunta: la medición en orden de tiempo y una columna que marque antes y después. Usa una gráfica de control con `"stage"` para que cada periodo tenga sus propios límites, y `graph.boxplot` o `graph.interval` con `"group"` para ver los periodos lado a lado; luego prueba el cambio: `stat.basic.two-t` con `"samples"` la medición y `"groups"` la columna de antes y después (o dos columnas), `stat.nonparametrics.mann-whitney` cuando los datos están sesgados, y `stat.basic.two-variances` cuando la pregunta es si cambió la dispersión. Di que una prueba que no encuentra diferencia no demuestra que no la haya; `stat.equivalence.two-sample` muestra que dos periodos coinciden dentro de un margen.
- **Arranque después de un mantenimiento, un cambio de modelo o un paro largo.** Pregunta: las primeras piezas en orden, y cuándo se declaró listo el proceso. Usa `stat.quality.run-chart` y `stat.control-charts.individuals.i-mr` con `"stage"` para el calentamiento y la producción.
- **El proceso se ve bien, pero de vez en cuando un valor brinca.** Pregunta: cuándo se tomó cada valor y qué pasaba en ese momento. Usa `stat.control-charts.individuals.i-mr`, cuyas pruebas señalan los puntos raros, y `graph.boxplot` para mostrarlos frente al resto.
- **Los operadores ajustan la máquina después de cada medición.** Sobreajustar un proceso estable agrega variación. Pregunta: las mediciones en orden, con una columna que marque cada ajuste si la tienen. Usa `stat.quality.run-chart` y `stat.control-charts.individuals.i-mr`; explica en una nota que a un proceso estable hay que dejarlo en paz, y que solo las señales de la carta piden un ajuste.
- **Pesos de llenado o contenido neto.** Pregunta: la cantidad declarada y cualquier mínimo legal, y cuántos envases se pesan cada vez. Usa `stat.control-charts.subgroups.xbar-r` (o `stat.control-charts.individuals.i-mr` para uno a la vez), y luego `stat.quality.capability.summary` con el mínimo como límite inferior, para ver cuánto producto se regala y qué tan cerca trabajan del mínimo.
- **Un parámetro del proceso se mueve: temperatura, presión, torque, velocidad.** Pregunta: las lecturas en orden de tiempo y el valor fijado. Usa `graph.time-series` para la imagen y `stat.control-charts.individuals.i-mr` para los límites; si también midieron el producto, `graph.scatterplot` del producto contra el parámetro.
- **La gráfica P o U marca la mayoría de los puntos, con muestras de cientos o miles: llamadas, facturas, piezas de una línea rápida.** Pregunta: el conteo y el tamaño de cada muestra, en orden de tiempo. Usa `stat.control-charts.attributes.laney-p` (piezas defectuosas) o `stat.control-charts.attributes.laney-u` (defectos por unidad); explica en una nota que las muestras grandes hacen los límites usuales demasiado estrechos, y que la gráfica de Laney los ensancha según cuánto varían de verdad las muestras.
- **Eventos demasiado raros para contarlos por día o por muestra: lesiones, infecciones, las averías de una máquina, un defecto raro.** Pregunta: para cada evento en orden, cuántas unidades, oportunidades o días pasaron desde el anterior, o el tiempo entre ellos. Usa `stat.control-charts.rare-events.g` para conteos de oportunidades entre eventos, o `stat.control-charts.rare-events.t` para tiempos (una Weibull ajustada a ellos, o `"distribution": "exponential"`), con `"baseline"` el número de los primeros eventos que fijan los límites cuando se juzgan los siguientes. Explica en una nota que un punto arriba del límite superior significa una separación larga y bienvenida, y uno debajo del límite inferior, o una racha debajo de la línea central, que los eventos se están acercando.
- **Varias medidas de cada pieza o lote que van juntas: el largo y el ancho de una pieza, la resistencia y la elongación de una mezcla, dos lecturas que suben y bajan juntas.** Pregunta: una columna por medida (de 2 a 10), en orden de tiempo, una fila por pieza o filas en subgrupos, y si datos anteriores bajo control o metas conocidas fijan la media y la dispersión. Usa `stat.control-charts.multivariate.t-squared` para la media de todas las medidas a la vez, `stat.control-charts.multivariate.generalized-variance` (subgrupos de al menos una más que las medidas) para su dispersión, y `stat.control-charts.multivariate.mewma` (`"lambda"` 0.1) para cambios pequeños que duran; explica en una nota que una sola gráfica para todas las medidas mantiene bajas las falsas alarmas y atrapa una pieza rara en cómo van juntas sus medidas, y que cada señal nombra la medida detrás de ella.
- **El promedio se corre a propósito, como cuando se gasta una herramienta o envejece un baño, y solo importa la especificación.** Pregunta: los límites de especificación (o solo uno), subgrupos tomados en orden de tiempo (cuántas piezas cada uno), la parte de piezas fuera de un límite que todavía es aceptable (a menudo 0.1%) y, si quieren revisar el tamaño de subgrupo, la parte que debe detectarse. Usa `stat.control-charts.acceptance`; explica que sus líneas salen de los límites, no de los altibajos propios del proceso, así que deja correr un corrimiento inofensivo y avisa solo cuando las piezas están por quedar fuera.
- **Muchos productos o números de parte hechos en corridas cortas en una línea, muy pocos de cada uno para una gráfica propia.** Pregunta: las mediciones en orden de tiempo y una columna que nombre el producto de cada fila, y si los productos varían igual. Usa `stat.control-charts.individuals.z-mr` con `"part"` esa columna, y `"sigmaBy"` igual a constant, parts o relative (dispersión que crece con el tamaño).
- **Variación de lote a lote: resultados de laboratorio, química, mezclas.** Pregunta: un valor por lote, o varias muestras de cada lote. Usa `stat.control-charts.individuals.i-mr` con un valor por lote, `stat.control-charts.subgroups.xbar-s` con varias muestras de cada uno (o `stat.control-charts.subgroups.i-mr-r-s` cuando los lotes difieren un poco por naturaleza y la gráfica Xbarra marca casi todos; `stat.control-charts.subgroups.zone` da a la media de cada lote un puntaje por zona), y `graph.boxplot` con `"group"` igual al lote.
- **El instrumento lee en pasos gruesos, o la gráfica de control señala demasiados puntos.** Los valores que se repiten mucho esconden la variación real. Pregunta: la resolución del instrumento y la especificación. Usa primero `stat.quality.chunky-data`; dice si las lecturas son lo bastante finas para una gráfica de control.

### Comparar máquinas, líneas, turnos y proveedores

- **Las máquinas, líneas, cavidades o husillos dan resultados distintos.** Pregunta: la medición y una columna que diga qué máquina (o cavidad) hizo cada pieza. Usa `graph.boxplot` y `graph.individual-value` con `"group"`, `graph.interval` para la media de cada una con su intervalo de confianza, y `stat.anova.one-way` con `"factor"` igual a esa columna para probar si las medias difieren y, con las comparaciones de Tukey, cuáles.
- **Los turnos o los operadores parecen distintos.** Pregunta: el resultado por turno u operador: mediciones, o conteos de defectos. Usa `graph.boxplot` con `"group"` para mediciones; `graph.bar` de los defectos por turno, o `stat.quality.pareto` con `"by"` turno.
- **Comparar proveedores o lotes de material.** Pregunta: la medición y una columna con el proveedor o el lote. Usa `graph.boxplot` y `graph.interval` con `"group"`, `graph.dotplot` con `"group"` cuando cada uno tiene pocos valores, y `stat.anova.one-way` para probar las medias (con `"equalVariances": false` y las comparaciones de Games-Howell cuando sus dispersiones difieren claramente).
- **¿Cuál de varias máquinas, líneas o lotes se sale del resto?** Pregunta: la medición y una columna con la máquina o el lote; o, para defectuosos o defectos, una fila por muestra con su conteo y, para defectuosos, cuántas unidades tuvo cada muestra (todas del mismo tamaño). Usa `stat.anova.means`, que marca cada media, proporción o conteo que se aparta del promedio general: `"distribution": "normal"` con `"factor"` para mediciones (y `"factor2"` para un segundo factor, todas las combinaciones del mismo tamaño), `"distribution": "binomial"` con `"size"` para defectuosos, `"distribution": "poisson"` para defectos.
- **Demostrarle una mejora a la dirección.** Pregunta: datos de antes y de después, en orden de tiempo, con una columna que marque cada periodo. Usa una gráfica de control con `"stage"` y `graph.boxplot` con `"group"` igual al periodo.
- **¿El proceso trabaja en su objetivo, o se movió su promedio?** Pregunta: las mediciones, el objetivo y si la desviación estándar del proceso se conoce por larga experiencia. Usa `stat.basic.one-t` con `"hypothesized"` igual al objetivo (o `stat.basic.one-z` con `"sigma"` cuando se conoce) y `graph.histogram` para ver la forma.
- **Dos máquinas, proveedores o métodos: ¿es real la diferencia entre sus promedios?** Pregunta: las mediciones de cada uno, en dos columnas, o solo el tamaño, la media y la desviación estándar de cada uno. Usa `graph.boxplot` de ambas columnas y luego `stat.basic.two-t` (con `"summary"` cuando solo se conocen los resúmenes).
- **Las mismas piezas medidas dos veces: antes y después de un tratamiento, o con dos métodos.** Pregunta: las dos mediciones de cada pieza, en dos columnas, fila por fila. Usa `stat.basic.paired-t`, que prueba las diferencias pieza por pieza, y `graph.individual-value` de ambas columnas.
- **¿La tasa de defectos supera lo que el cliente permite?** Pregunta: cuántas unidades se inspeccionaron y cuántas salieron defectuosas, o una columna que marque cada unidad como buena o mala, y la tasa permitida. Usa `stat.basic.one-proportion` con `"hypothesized"` igual a esa tasa (su intervalo exacto sirve con conteos pequeños) y `stat.control-charts.attributes.p` cuando las unidades llegaron en lotes a lo largo del tiempo.
- **Dos líneas, proveedores o periodos: ¿de verdad uno tiene menos defectos?** Pregunta: las unidades inspeccionadas y las defectuosas de cada uno, o una columna de bueno o malo para cada uno. Usa `stat.basic.two-proportions`; con conteos pequeños, lee su prueba exacta de Fisher.
- **Conteos de eventos en el tiempo o en un área: paros por mes, fallas por metro cuadrado, llamadas por turno.** Pregunta: los conteos, cada uno sobre el mismo tiempo o la misma área, y la tasa con la que se comparan. Usa `stat.basic.one-poisson` (con `"length"` cuando cada conteo cubre más de una unidad de tiempo o área), o `stat.basic.two-poisson` para comparar dos periodos o lugares.
- **¿La dispersión del proceso cabe en lo que pide la especificación, o cambió?** Pregunta: las mediciones y la mayor desviación estándar que permite la especificación, o dos muestras para comparar. Usa `stat.basic.one-variance` contra esa desviación estándar, o `stat.basic.two-variances` para dos máquinas, proveedores o periodos, y `stat.anova.equal-variances` para tres o más; las pruebas de Bonett, de Levene y de comparaciones múltiples no necesitan datos normales.
- **Los datos están sesgados, tienen valores atípicos, o son puntajes y rangos, así que los promedios engañan.** Pregunta: las mediciones, el objetivo o los grupos, y si las mismas piezas se midieron en varias condiciones. Compara medianas en su lugar. Usa `stat.nonparametrics.wilcoxon` o `stat.nonparametrics.sign` contra un objetivo, `stat.nonparametrics.mann-whitney` para dos muestras, `stat.nonparametrics.kruskal-wallis` o `stat.nonparametrics.mood-median` para tres o más grupos, y `stat.nonparametrics.friedman` cuando cada bloque (un día, un operador, un lote) probó todos los tratamientos.
- **Mostrar que un proveedor, método, planta o calibrador nuevo da los mismos resultados que el actual, no solo que no se encontró diferencia.** Pregunta: qué tan grande puede ser una diferencia y aún contar como igual (los límites de equivalencia, decididos antes de ver los datos), y las mediciones de ambos, en dos columnas (o fila por fila para las mismas piezas, o por sujeto y periodo para un ensayo cruzado). Usa `stat.equivalence.two-sample` (o `stat.equivalence.paired`, `stat.equivalence.crossover`; `stat.equivalence.one-sample` contra un objetivo), con `"hypothesis": "greater"` cuando solo importa no ser peor. Explica que una prueba t que no encuentra diferencia no muestra equivalencia.
- **¿Los valores llegan en rachas, o se alternan demasiado?** Pregunta: las mediciones en el orden en que se hicieron. Usa `stat.nonparametrics.runs`, que cuenta las corridas arriba y abajo de la media (o de un valor dado como `"above"`), junto a una gráfica de corridas.
- **Un estadístico sin fórmula sencilla para su intervalo, o con muy pocos valores para confiar en una: la mediana del tiempo de reparación, la dispersión de un lote chico.** Pregunta: las mediciones y qué estadístico importa (media, mediana, desviación estándar, etc.). Usa `stat.resampling.bootstrap-one`, que remuestrea los datos miles de veces y da el intervalo percentil del estadístico; `stat.resampling.bootstrap-two` para la diferencia entre las medias o medianas de dos muestras.
- **Dos grupos chicos, quizá con un valor atípico, y la pregunta es si de verdad difieren.** Pregunta: las mediciones de cada uno, en dos columnas. Usa `stat.resampling.randomization`, que reparte los valores al azar entre los grupos para ver qué tan seguido el puro azar da una diferencia igual de grande; con pocos valores prueba todas las divisiones, así que el valor p es exacto.

### Causas y relaciones

- **Nadie sabe por qué pasa; el equipo quiere hacer una lluvia de ideas.** Pregunta: el problema en una frase, y las causas sospechosas en grupos como personas, métodos, máquinas, materiales, medición y entorno. Usa `stat.quality.cause-effect`, y después otros análisis para revisar con datos las sospechas más fuertes.
- **Sospechan que un parámetro mueve el resultado: temperatura y dureza, velocidad y acabado, humedad y peso.** Pregunta: pares de lecturas de las mismas piezas o momentos. Usa `graph.scatterplot` con una recta de mínimos cuadrados y `stat.basic.correlation` para poner un número de −1 a 1 a qué tan juntas se mueven, con su valor p (`"method": "spearman"` cuando la relación se curva o hay valores atípicos); luego `stat.regression.fitted-line` para dar el tamaño del efecto: cuánto cambia Y por cada paso en X, cuánto de la variación de Y explica X, y Y predicha en los valores que les interesan (`"predict"`), con `"model": "quadratic"` cuando los puntos se curvan. Cuando pueden importar varios parámetros a la vez, o uno que viene en grupos (proveedor, máquina, turno), usa `stat.regression.fit` con los medidos en `"continuous"` y los agrupados en `"categorical"`. Cuando tienen muchos parámetros candidatos y quieren saber con cuáles pocos quedarse, usa primero `stat.regression.best-subsets` con ellos en `"free"`.
- **Quieren saber qué mueve un resultado de sí o no o un conteo: qué parámetros hacen que las piezas no pasen la inspección, qué sube los defectos por turno.** Pregunta: una fila por pieza con su pasa o no pasa (o por lote con sus fallas del total revisado), o una fila por periodo con su conteo y cuánto se observó, junto a los parámetros. Usa `stat.regression.binary-logistic` para pasa o no pasa (`"trials"` cuando cada fila es un lote) y `stat.regression.poisson` para conteos (`"exposure"` cuando las filas cubren cantidades distintas), con los parámetros medidos en `"continuous"` y los agrupados en `"categorical"`; lee la razón de probabilidades o de tasas de cada parámetro.
- **Tienen un modelo para cada uno de varios resultados y quieren los parámetros que den lo mejor de todos a la vez: la temperatura y el tiempo del horno para el espesor que necesitan y la mayor adherencia, la velocidad que mantiene bajo el desperdicio sin perder producción.** Pregunta: una fila por corrida con cada resultado y cada parámetro, qué resultados subir, cuáles bajar y cuáles alcanzar, el valor más allá del cual cada uno no sirve y el valor que ya es suficiente, y cuáles importan más. Usa `stat.regression.optimizer` con una entrada por resultado en `"responses"` y los parámetros en `"continuous"` y `"categorical"`; lee los parámetros, el valor predicho de cada resultado con su intervalo y la deseabilidad compuesta, y diles que confirmen los parámetros con unas cuantas corridas antes de cambiar el proceso.
- **Se registran muchas variables del proceso, y quieren saber cuál importa.** Pregunta: una fila por pieza o lote, con cada variable en su propia columna. Usa `graph.matrix` para todos los pares a la vez y `stat.basic.correlation` de todas las columnas para ordenar los pares, luego `graph.scatterplot` para el más fuerte, y `graph.bubble` para agregar una tercera variable.
- **Probaron unos ajustes en dos o más niveles cada uno, un experimento, y quieren saber cuáles importan.** Pregunta: una fila por corrida, con el resultado y una columna por ajuste, y cuántas veces se corrió cada combinación. Usa `stat.anova.main-effects` con los ajustes como `"factors"` para ver qué hace cada uno, y `stat.anova.interaction` para ver si el efecto de uno depende de otro (líneas lejos de ser paralelas). Di que las gráficas no tienen prueba, y que se leen mejor cuando cada combinación se corrió el mismo número de veces. Para probar cada ajuste y cada interacción, usa `stat.anova.glm` con los ajustes como `"factors"` y `"model": "full"`: da el valor p de cada término, la media ajustada de cada nivel y las comparaciones de Tukey, y sigue siendo justo cuando unas combinaciones se corrieron más veces que otras. Cuando cada ajuste tiene solo un nivel bajo y uno alto (un factorial de 2 niveles, una fracción de uno o un tamizado de Plackett-Burman), usa `stat.doe.factorial.analyze` con los ajustes como `"factors"`: da cada efecto, las gráficas de efectos y, con puntos centrales, una prueba de curvatura, y sigue juzgando los efectos cuando ninguna corrida se repitió; cuando el resultado de cada corrida es un pasa o falla, usa en su lugar `stat.doe.factorial.binary`, con las fallas de cada corrida de sus piezas o una fila por pieza. Cuando los ajustes se corrieron en tres o cinco niveles cada uno para encontrar los mejores (un diseño central compuesto o de Box-Behnken, una superficie de respuesta), usa `stat.doe.response-surface.analyze` con los ajustes como `"factors"`: ajusta una superficie curva y dice dónde llega a su máximo o a su mínimo. Cuando los ajustes son los ingredientes de una mezcla cuyas cantidades suman un total fijo (una receta, una mezcla de resinas, una mezcla de combustible), usa `stat.doe.mixture.analyze` con las cantidades de los ingredientes como `"components"`: ajusta el modelo de Scheffé y dice qué da cada ingrediente por sí solo y qué pares funcionan mejor o peor juntos. Cuando los ajustes se corrieron como un arreglo ortogonal (un diseño de Taguchi, como un L9) y cada corrida se midió bajo condiciones que no pueden controlar (herramientas gastadas, otros lotes, días calientes y fríos), una columna por condición, y quieren ajustes que mantengan el resultado estable, usa `stat.doe.taguchi.analyze` con las columnas de las condiciones como `"responses"`, los ajustes como `"factors"` y `"signal"` según la meta: ordena los ajustes por su razón señal/ruido y da los mejores niveles. Para ver la respuesta sobre dos ajustes, usa `graph.3d.contour` o `graph.3d.surface` con el resultado como `"z"`.
- **Una lectura parece mal: un error al teclear, una pieza mala, un desliz del instrumento.** Pregunta: las mediciones, y de qué valor dudan. Usa `stat.basic.outlier` (la prueba de Grubbs, o la de Dixon con menos de unos 10 valores; los datos sin ese valor deben verse normales) y `graph.individual-value` para ver dónde queda; di que averigüen por qué es distinto antes de quitarlo.
- **Cuentan defectos, llamadas o paros por unidad y quieren saber si los conteos son aleatorios (de Poisson) antes de usar una gráfica C o U.** Pregunta: los conteos, uno por unidad, o cada conteo con cuántas unidades lo tuvieron. Usa `stat.basic.poisson-fit` (con `"frequencies"` para conteos ya tabulados); si el ajuste falla, los eventos se agrupan, y los límites de una gráfica C quedarán demasiado estrechos.
- **Los problemas parecen ocurrir a ciertas horas o en ciertos lugares.** Pregunta: cuándo y dónde ocurrió cada problema. Usa `graph.bar` de los conteos por hora, día o lugar, y `stat.quality.pareto` con `"by"` para una gráfica por lugar.
- **Los defectos aparecen en la pieza misma, y quieren saber si se juntan en un punto: fugas, rayas, huecos, escurrimientos de pintura.** Pregunta: dónde se encontró cada defecto en la pieza, como una zona (con el área de cada zona si las zonas son de distinto tamaño) o como posiciones medidas desde una esquina. Usa `stat.dominant-cause.concentration`; una zona mucho más densa que su parte del área apunta a lo que toca ese punto. Di que StatLab cuenta los defectos por zona o posición en lugar de marcarlos sobre una imagen.
- **Algunas unidades armadas salen buenas y otras malas, las unidades se pueden desarmar y rearmar, y quieren saber qué pieza lleva la diferencia.** Pregunta: la mejor y la peor unidad, medidas tres veces cada una (tal como se armaron y después de dos rearmados), luego cada pieza intercambiada entre ellas con ambos resultados, y si es mejor un resultado más alto o más bajo. Usa `stat.dominant-cause.components-search`. Cuando los sospechosos son ajustes y no piezas (de 5 a 20, cada uno con un nivel mejor y uno marginal), usa `stat.dominant-cause.variables-search` de la misma forma. Di que la etapa 1 debe pasar antes de que los intercambios signifiquen algo.

### Dudas sobre la medición

- **Dudan del instrumento o de la inspección.** Pregunta: la resolución del instrumento, y si midieron las mismas piezas más de una vez. Usa `stat.quality.chunky-data` para la resolución. Si pueden medir unas 10 piezas, cada una 2 o 3 veces por cada uno de 2 o 3 operadores, en orden aleatorio, usa `stat.quality.gage.crossed`: dice cuánta variación agrega el instrumento mismo (repetibilidad) y cuánta los operadores (reproducibilidad), frente a las piezas y la tolerancia. Si la prueba destruye la pieza (una prueba de tensión, de pelado o de reventamiento), así que ninguna pieza puede medirse dos veces, usa `stat.quality.gage.nested`: cada operador prueba piezas propias, dos o tres especímenes cortados lado a lado de cada una. Sin ese estudio, `graph.individual-value` con `"group"` igual a la pieza muestra cuánto difieren las lecturas repetidas de una misma pieza.
- **Dos instrumentos, laboratorios o inspectores no coinciden.** Pregunta: las dos lecturas de las mismas piezas, lado a lado. Usa `graph.scatterplot` de una contra la otra con una recta de mínimos cuadrados (los puntos sobre una recta de 45° indican que coinciden), y `graph.boxplot` de las dos columnas.
- **Los inspectores juzgan a simple vista (pasa o rechaza, un tipo de defecto, un grado) y no siempre coinciden.** Pregunta: de 20 a 50 muestras, unas claramente buenas, otras claramente malas y otras en el límite, cada una juzgada 2 o 3 veces por cada inspector sin ver sus veredictos anteriores, y el veredicto correcto de cada una si un experto o el laboratorio lo conoce; una fila por veredicto con columnas para la muestra, el inspector y el veredicto. Usa `stat.quality.attribute-agreement` (con `"standard"` para los veredictos correctos, `"ordered": true` para grados): dice qué tan seguido cada inspector coincide consigo mismo, con el estándar y con los demás, y la kappa de Fleiss, la concordancia más allá del azar (0.9 o más es muy buena; abajo de 0.7 hace falta capacitación o muestras límite más claras).
- **Un cliente pide la incertidumbre de medición o la capacidad según VDA 5 o ISO 22514-7.** Pregunta: cada fuente de duda que conozcan (el certificado de calibración del patrón con su k, la resolución del instrumento, la repetibilidad en un patrón o en piezas, el sesgo, los operadores, la temperatura, la forma de las piezas), cada una como desviación estándar, incertidumbre expandida o límites hacia cada lado, lecturas de un patrón si las tienen, y los límites de especificación. Usa `stat.quality.gage.vda-5`; di que los límites de 15% y 30% son comunes pero su cliente puede fijar otros.

### Planeación, riesgo e reportes

- **¿Cuántas piezas hay que medir para conocer bien una media, una tasa de rechazo o una dispersión?** Pregunta: qué quieren estimar, su mejor estimación previa (o la de la desviación estándar, para una media) y qué tan cerca debe quedar la estimación. Usa `stat.power.estimation` con `"sizes"` vacío; da el tamaño de muestra y los márgenes del intervalo.
- **¿Cuántas piezas hay que medir para fijar límites que contengan casi toda la producción?** Pregunta: la proporción de piezas que deben contener los límites (como 95%), la confianza y cuánto más que esa proporción es aceptable. Usa `stat.power.tolerance-intervals` con `"sizes"` vacío.
- **¿Cuántas piezas hay que medir para una prueba o una comparación?** Pregunta: qué comparación, la diferencia más pequeña que importa, la desviación estándar de datos anteriores y la potencia que quieren (por lo general 0.9). Usa `stat.power.two-t` para comparar dos grupos (`stat.power.one-t` contra un objetivo, `stat.power.two-proportions` para tasas de rechazo, `stat.power.one-way` para varios grupos) con `"sizes"` vacío; da el tamaño de muestra y la potencia que alcanza.
- **¿Cuántas corridas necesita un experimento?** Pregunta: cuántos ajustes probarán, cada uno en un nivel bajo y uno alto, si pueden correr todas las combinaciones o necesitan una fracción (o un tamizado de Plackett-Burman para muchos ajustes), el cambio más pequeño en el resultado promedio que importa, y la dispersión entre corridas con los mismos ajustes según datos pasados. Usa `stat.power.factorial` (o `stat.power.plackett-burman` para un tamizado) con `"replicates"` vacío: da cuántas copias del diseño alcanzan la potencia que quieren (por lo común 0.8 o 0.9), y las corridas en total. Di que los puntos centrales ayudan a juzgar la dispersión y muestran la curvatura pero no hacen más nítidos los efectos; solo las réplicas lo hacen.
- **Conocen la media y la desviación estándar y quieren la probabilidad de una pieza más allá de un límite.** Pregunta: la media, la desviación estándar y los límites. Usa `graph.distribution` con el área más allá de los límites sombreada; da la probabilidad.
- **¿Cuántas piezas defectuosas podría dejar pasar una muestra?** Pregunta: el tamaño de la muestra y la tasa de defectos que les preocupa. Usa `stat.quality.acceptance-sampling` con `"mode": "compare"` y su tamaño de muestra y número de aceptación para ver la probabilidad de aceptación con cada calidad de lote, o `graph.distribution` con una distribución binomial, sombreando 0 defectuosas.
- **Las piezas fallan en campo, o prueban piezas hasta la falla.** Pregunta: el tiempo, los ciclos o la carga a la falla de cada pieza. Usa `graph.probability` con un ajuste de Weibull; di que el análisis completo de confiabilidad, con piezas que aún no fallan, está planeado.
- **Un reporte mensual de calidad para la dirección.** Pregunta: qué reportan (tasa de rechazo, quejas, tiempo muerto) por semana o mes. Usa `graph.time-series` para las tendencias, `stat.control-charts.attributes.p` para la tasa de rechazo, `stat.quality.pareto` para los problemas principales, y `graph.pie` o `graph.bar` para las proporciones.

### Tiempo muerto, entregas y la oficina

- **Tiempo muerto o paros de máquina.** Pregunta: el motivo y los minutos de cada paro, o los totales por motivo, y la máquina. Usa `stat.quality.pareto` con `"frequencies"` igual a los minutos y `"by"` la máquina, y `stat.control-charts.attributes.c` para el número de paros por día o semana.
- **El tiempo de ciclo, de entrega o de espera es muy largo o muy irregular.** Pregunta: un tiempo por pedido o pieza, en orden, y la meta. Usa `stat.basic.graphical-summary`, `stat.control-charts.individuals.i-mr`, y `graph.boxplot` con `"group"` igual a la estación o el producto; los tiempos suelen ser asimétricos, así que `graph.probability` muestra si una lognormal ajusta mejor.
- **Entregas tarde, errores de facturación, atención de llamadas.** Pregunta: por semana, cuántos pedidos, facturas o llamadas y cuántos salieron mal, o un tiempo por llamada. Usa `stat.control-charts.attributes.p` para la proporción tarde o con error, `stat.control-charts.attributes.u` para errores por factura, `stat.control-charts.individuals.i-mr` para los tiempos de atención, y `stat.quality.pareto` de los tipos de error.
- **Incidentes de seguridad o casi accidentes.** Pregunta: incidentes por mes y las horas trabajadas cada mes, y el tipo de cada uno. Usa `stat.control-charts.attributes.u` para incidentes por hora trabajada, y `stat.quality.pareto` de los tipos.
- **El consumo de energía, agua o material va subiendo.** Pregunta: el consumo y la cantidad producida por día o semana. Usa `graph.time-series` de ambos, `graph.scatterplot` del consumo contra la producción y, si tienen el consumo por unidad producida, `stat.control-charts.individuals.i-mr` de él (en StatLab, Calc › Calculadora crea esa columna con las otras dos).

## Qué análisis responden qué pregunta

Cada objetivo dice qué preguntarle a la persona y luego los comandos que lo responden. “Comandos” tiene todas sus opciones.

### Describir una medición: su centro, su dispersión y su forma

Pregunta: qué se midió, en qué unidades y cuántas piezas o muestras.

- `stat.basic.descriptive` para los números (media, desviación estándar, cuartiles); `stat.basic.graphical-summary` agrega un histograma, una gráfica de caja, intervalos de confianza y una prueba de normalidad.
- `graph.histogram` (con `"fit": true` para una curva normal) o `graph.dotplot` para la forma; la gráfica de puntos conviene con menos de unos 50 valores.

### Revisar si los datos siguen una distribución normal (u otra)

Pregunta: qué son los datos y por qué importa (el análisis de capacidad supone datos normales, por ejemplo).

- `stat.basic.normality` para una prueba de normalidad con su gráfica de probabilidad.
- `graph.probability` para comparar los datos con una distribución normal, lognormal, exponencial o de Weibull.

### Ver si un proceso es estable en el tiempo

Pregunta: si midió una pieza a la vez o subgrupos de piezas hechas juntas (y cuántas en cada uno); el orden de las filas; si algo cambió a la mitad (una herramienta nueva, un proveedor nuevo).

- Un valor a la vez: `stat.control-charts.individuals.i-mr`; `stat.control-charts.individuals.i` y `stat.control-charts.individuals.mr` dibujan una de sus dos gráficas. `stat.quality.run-chart` y `graph.time-series` dan un primer vistazo sin límites.
- Subgrupos de 2 a 8: `stat.control-charts.subgroups.xbar-r`; de 9 o más: `stat.control-charts.subgroups.xbar-s`. `stat.control-charts.subgroups.xbar`, `stat.control-charts.subgroups.r` y `stat.control-charts.subgroups.s` dibujan una gráfica del par.
- Un cambio pequeño y duradero del promedio que una gráfica de siempre no ve: `stat.control-charts.time-weighted.ewma`, `stat.control-charts.time-weighted.cusum` o `stat.control-charts.time-weighted.moving-average`, contra el `"target"` si lo hay; aceptan un valor a la vez o subgrupos por igual.
- Subgrupos que difieren un poco por naturaleza (lotes, cavidades, bobinas), así que una gráfica Xbarra marca casi todos los puntos: `stat.control-charts.subgroups.i-mr-r-s`, que fija los límites de las medias por cuánto se mueven de verdad. Una regla en lugar de ocho: `stat.control-charts.subgroups.zone`.
- Un promedio que puede correrse mientras las piezas sigan dentro de la especificación (desgaste de herramienta): `stat.control-charts.acceptance`, con los límites, la fracción aceptable fuera de ellos `"p1"` (en porcentaje) y el riesgo de falsa alarma `"alpha"`; con una fracción rechazable `"p2"` y `"beta"` también da el tamaño de subgrupo que cumple ambos riesgos.
- Corridas cortas de distintas partes o productos en una línea, cada uno con su propio objetivo: `stat.control-charts.individuals.z-mr`, con `"part"` la columna que nombra la parte de cada fila.
- Antes y después de un cambio: una columna de texto que marque cada periodo, dada como `"stage"`, para que cada periodo tenga sus propios límites.
- Si los valores se repiten mucho, como cuando un instrumento lee en pasos gruesos: primero `stat.quality.chunky-data`, que dice si las mediciones son lo bastante finas para una gráfica de control.

### Seguir piezas defectuosas o defectos

Pregunta: si cuenta piezas defectuosas (cada una pasa o no pasa) o defectos (rayones, errores; una pieza puede tener varios); cuántas unidades se inspeccionaron cada vez; si ese número cambia.

- Piezas defectuosas: `stat.control-charts.attributes.p` para la proporción (cualquier tamaño de muestra), `stat.control-charts.attributes.np` para el conteo (todas las muestras del mismo tamaño).
- Defectos: `stat.control-charts.attributes.c` para el conteo por unidad cuando todas las unidades son del mismo tamaño, `stat.control-charts.attributes.u` para defectos por unidad cuando cambia la cantidad inspeccionada.
- Muestras grandes (cientos o miles cada vez) donde la gráfica P o U marca la mayoría de los puntos: `stat.control-charts.attributes.laney-p` o `stat.control-charts.attributes.laney-u`, cuyos límites toman en cuenta cuánto varían de verdad las muestras.
- Eventos raros, seguidos por la separación entre ellos: `stat.control-charts.rare-events.g` para el conteo de unidades o días entre eventos, `stat.control-charts.rare-events.t` para el tiempo entre ellos.
- Varias medidas vigiladas juntas: `stat.control-charts.multivariate.t-squared` para sus medias, `stat.control-charts.multivariate.generalized-variance` para su dispersión, `stat.control-charts.multivariate.mewma` para cambios pequeños que duran.

### Revisar si un proceso cumple su especificación (capacidad)

Pregunta: los límites de especificación inferior y superior (o solo uno), el objetivo si lo hay, las unidades, y si los datos vienen uno a uno o en subgrupos. La capacidad solo tiene sentido en un proceso estable, así que incluye una gráfica de control.

- `stat.quality.capability.summary`: gráficas de control, una gráfica de probabilidad normal y los índices de capacidad juntos; la mejor opción única.
- `stat.quality.capability.normal`: el histograma de capacidad y los índices solos (Cp, Cpk, Pp, Ppk, Cpm y partes por millón fuera de especificación).
- `stat.quality.capability.nonnormal`: capacidad de datos sesgados con una distribución lognormal, Weibull, gamma, exponencial o de valor extremo ajustada (Pp y Ppk por sus percentiles y por Z, y las PPM que espera).
- `stat.quality.capability.nonparametric`: capacidad con los percentiles de los propios datos, sin suponer forma, y un límite de la parte fuera.
- `stat.quality.box-cox`: la potencia λ que deja los datos más cerca de lo normal, su intervalo, y la capacidad de los datos transformados contra los límites transformados.
- `stat.quality.capability.between-within`: Cp y Cpk contando la variación entre subgrupos además de la de dentro, junto a Pp y Ppk.
- `stat.quality.capability.batch`: la capacidad dentro de un lote y total, con si los lotes difieren y las PPM esperadas de cada lote.
- `stat.quality.capability.binomial`: porcentaje defectuoso con su intervalo, la Z del proceso, una gráfica P y el porcentaje defectuoso acumulado.
- `stat.quality.capability.poisson`: defectos por unidad con su intervalo, el rendimiento, DPMO, una gráfica U y la DPU acumulada.

### Fijar un rango que contenga casi toda la población, o planear un muestreo de aceptación

- `stat.quality.tolerance-intervals`: el rango que cubre por lo menos una parte de todos los valores (no solo la media) con una confianza dada, por el método normal y por un método para cualquier forma, con una prueba de normalidad.
- `stat.quality.acceptance-sampling`: un plan de muestreo por atributos (n y c) o por variables (n y k) para un NCA y un NCR y los dos riesgos, o planes propios comparados, con la curva CO y, dado el tamaño del lote, la calidad promedio de salida y su límite (AOQL).

### Revisar el sistema de medición (R&R del instrumento)

Pregunta: la pieza de cada lectura, quién la midió, las lecturas, los límites de especificación (o el ancho de la tolerancia) y la desviación estándar del proceso si la conocen. Cada operador debe medir cada pieza el mismo número de veces.

- `stat.quality.gage.run-chart` primero, con las mismas columnas (el operador puede ser null): cada lectura por pieza, las de cada operador en el orden en que se tomaron. No tiene prueba; léela para ver operadores que se separan, una repetición que difiere más que las demás (un rango sobre D₄R̄) y deriva entre rondas, y luego haz el estudio.
- `stat.quality.gage.crossed` con `"method": "anova"` (el predeterminado; además prueba si los operadores miden distinto algunas piezas) o `"xbarR"`. Menos de 10% de la variación del estudio o de la tolerancia es bueno, de 10% a 30% puede servir, más de 30% pide una medición mejor; se buscan al menos 5 categorías distintas.
- `stat.quality.gage.nested` cuando la prueba destruye la pieza: cada operador mide piezas propias (el mismo número cada uno) y las repeticiones de cada pieza son especímenes tomados lado a lado, que se suponen iguales. Léelo como el estudio cruzado, sabiendo que cualquier diferencia real entre los especímenes cuenta en contra de la medición.
- `stat.quality.gage.emp` sobre el mismo estudio cruzado (cada operador mide cada pieza 2 o más veces) para juzgarlo como lo hace el método EMP de Wheeler, sin especificación: la parte de la variación que es de las piezas mismas (la correlación intraclase), su clase (de primera a cuarta: arriba de 0.8, de 0.5 a 0.8, de 0.2 a 0.5, abajo de 0.2), cuánto de una señal pierde la medición, el error probable y si las lecturas se registran con un incremento sensato (entre 0.22 y 2.2 errores probables; `"increment"` si los datos no lo muestran), con gráficas que revisan que las repeticiones sean consistentes y si los operadores difieren (`"decision"`, 0.05, la probabilidad de una falsa alarma). Un instrumento de primera o segunda clase sirve para el trabajo con el proceso; uno de tercera clase aún sigue al proceso pero no ve cambios pequeños; uno de cuarta clase hay que arreglarlo.

Antes de un estudio R&R, o cuando dudan de si el instrumento mide bien:

- `stat.quality.gage.type-1` cuando una pieza de referencia de valor conocido se midió muchas veces (25 a 50) seguidas por una persona: su valor `"reference"`, la tolerancia (`"tolerance"`, o `"lower"` y `"upper"`) y la `"resolution"` del instrumento si la conocen. Cg y Cgk de al menos 1.33 pasan; Cg que pasa con Cgk que falla indica un sesgo que ajustar, Cg que falla indica demasiada dispersión para la tolerancia. `"percent"` (20) y `"multiplier"` (6) siguen la regla de la empresa si tiene otra.
- `stat.quality.gage.linearity-bias` cuando se midieron piezas de valor conocido repartidas en el rango del instrumento (5 o más, cada una unas 10 veces): una columna de valores de referencia junto a las lecturas, y la variación del proceso (6 desviaciones estándar del proceso) en `"variation"` si la conocen. Una pendiente con p menor que 0.05 indica que el sesgo cambia a lo largo del rango (recalibrar o reparar); un sesgo promedio con p menor que 0.05 solo es un desplazamiento constante.
- `stat.quality.gage.attribute` cuando el calibre solo dice pasa o no pasa (un calibre de tapón, de herradura o de anillo pasa/no pasa, una revisión visual contra un límite): piezas de valor conocido alrededor del límite (8 es lo usual: una siempre rechazada, una siempre aceptada, 6 entre ellas), cada una revisada 20 veces. Pide el valor verdadero de cada pieza y cuántas veces pasó, o la respuesta de cada revisión (`"data": "raw"` con la respuesta `"accept"`); el `"limit"` y si es el inferior (`"lower"`) o el superior (`"upper"`) en `"side"`. Un sesgo con p menor que 0.05 indica que el calibre cambia lejos del límite (ajústalo); la repetibilidad es el ancho de la zona donde su veredicto es incierto. `"method": "regression"` prueba el sesgo con otros diseños.
- `stat.quality.attribute-agreement` cuando personas, no un calibre, juzgan cada artículo (una inspección visual, un grado, un tipo de defecto): varias muestras, cada una juzgada 2 o más veces por cada evaluador, una fila por veredicto, y el veredicto correcto de cada muestra (`"standard"`) cuando se conoce. Da la concordancia de cada evaluador consigo mismo y con el estándar, la de todos los evaluadores entre sí, la kappa de Fleiss de cada una y los coeficientes de Kendall para categorías ordenadas (`"ordered": true`). Una kappa de 0.9 o más es muy buena; abajo de 0.7, capacita a los evaluadores o dales muestras límite.
- `stat.quality.gage.vda-5` cuando un cliente pide la incertidumbre de medición: una lista de `"components"`, cada uno con su `"name"`, `"stage"` (`"ms"` para el instrumento en un patrón, `"mp"` para lo que agrega el uso real), `"kind"` (`"standard"`, `"expanded"` con su `"k"`, `"rectangular"` para límites hacia cada lado, `"resolution"` o `"repeatability"`) y `"value"`; opcionalmente una columna de `"readings"` de un patrón con su valor `"reference"`; y los límites o la tolerancia. Da Q_MS y Q_MP frente a 15% y 30% y la zona de conformidad.

### Encontrar la causa dominante entre unidades buenas y malas

Pregunta: si es mejor un resultado más alto o más bajo, y las corridas en orden, una fila cada una, con una columna para la etapa (1 para la mejor y la peor tal como se armaron y rearmaron, 2 para un intercambio, 3 para la corrida de confirmación), una columna que nombre lo que se intercambió (vacía en la etapa 1; varios nombres separados por comas para un grupo) y los dos resultados (el del lado mejor y el del lado peor).

- `stat.dominant-cause.components-search` intercambia piezas entre el mejor y el peor ensamble: columnas `"stage"`, `"name"`, `"best"` y `"worst"`. La etapa 1 pasa cuando D/d es al menos 1.25 y cada lectura mejor supera a cada lectura peor; cada intercambio es entonces sin importancia (ambos resultados dentro de sus límites de decisión), importante (fuera de ellos) o la causa dominante (una inversión completa), y la corrida de confirmación confirma juntas las importantes.
- `stat.dominant-cause.variables-search` toma las mismas cuatro columnas para 5 a 20 ajustes sospechosos corridos en sus niveles mejor y marginal; con hasta cuatro importantes también lee cada corrida como un factorial de ellos, con el efecto de cada uno y sus interacciones.
- `stat.dominant-cause.concentration` cuenta los defectos según dónde están en la pieza: `"layout": "zones"` con una columna `"zones"` (una fila por defecto, o con `"counts"`) y `"areas"` opcionales, o `"layout": "grid"` con las posiciones `"x"` y `"y"`, las `"columns"` y `"rows"` de la cuadrícula y la extensión de la pieza (`"xFrom"`, `"xTo"`, `"yFrom"`, `"yTo"`, o el rango de los propios datos). Prueba una distribución pareja por área, exacta o por simulación (`"seed"`, `"simulations"`) cuando se esperan pocos defectos en algunos lugares.

### Encontrar qué problemas importan más

Pregunta: los tipos de defecto, queja o paro, y si tiene una fila por cada ocurrencia o un conteo (o costo) por tipo.

- `stat.quality.pareto`, con `"frequencies"` para conteos o costos; `"by"` para un diagrama por línea, turno o mes.

### Hacer una lluvia de ideas de lo que podría causar un problema

Pregunta: el problema en una frase (el efecto), y las causas posibles que sospechan la persona y su equipo, ordenadas en grupos como personas, métodos, máquinas, materiales, medición y entorno.

- `stat.quality.cause-effect`. Pon las causas en los datos como columnas de texto, una por grupo (cada valor, una causa), y nombra esas columnas en `"branches"`.

### Comparar grupos: máquinas, turnos, proveedores, antes y después

Pregunta: la medición, la columna que distingue los grupos y cuántos valores tiene cada grupo.

- `graph.boxplot` y `graph.individual-value` con `"group"`; la gráfica de valores individuales conviene para grupos pequeños. `graph.dotplot` con `"group"` muestra cada grupo en la misma escala.
- `graph.interval` para la media de cada grupo con su intervalo de confianza.
- `stat.anova.one-way` prueba si las medias de dos o más grupos difieren: la respuesta en `"columns"` con `"factor"` nombrando la columna de grupos, o una columna por grupo con `"factor": null`. `"comparisons"` dice qué pares difieren: `"tukey"` (todos los pares a la vez, lo habitual) o `"fisher"` (un par a la vez) con varianzas iguales, `"games-howell"` con `"equalVariances": false`, que también da la prueba de Welch.
- `stat.anova.means` (análisis de medias) marca los grupos que difieren de la media general, cada uno contra límites de decisión al nivel de significancia `"alpha"`: mediciones en `"column"` con `"factor"` (y un `"factor2"` opcional, que agrega una gráfica por factor y otra para su interacción) y `"distribution": "normal"`; o una fila por muestra con `"binomial"` (defectuosos, con el `"size"` de las muestras) o `"poisson"` (defectos).
- `stat.anova.glm` compara los niveles de uno o más `"factors"` (columnas de grupos, texto o números) en una `"response"` numérica, con `"covariates"` numéricas opcionales cuyo efecto se quita primero (análisis de covarianza) y `"model"` `"main"`, `"twoWay"` o `"full"` (todas las interacciones de hasta cuatro factores, por omisión): la suma de cuadrados ajustada y secuencial de cada término con su prueba F, la media ajustada de cada nivel con su intervalo (`"means"`), las comparaciones de Tukey de las medias ajustadas de cada factor con letras de agrupación (`"comparisons"`), las gráficas de residuos y, con `"predict": true`, la predicción de las filas con todos los factores y covariables pero sin respuesta. Úsalo en vez de `stat.anova.one-way` cuando hay dos o más factores, las celdas están desbalanceadas o una cantidad medida también mueve el resultado; lee los valores p de las sumas de cuadrados ajustadas y compara las medias ajustadas, no las crudas.
- `stat.doe.factorial.analyze` analiza un diseño factorial de 2 niveles o de Plackett-Burman: una `"response"` numérica, los `"factors"` (1 a 15 columnas, cada una con dos niveles, números o texto, y para números puntos centrales en su punto medio), una columna opcional de `"blocks"` y el `"order"` más alto de los términos (2 por omisión: los efectos principales y las interacciones de dos factores), con `"curvature"` para probar los puntos centrales y `"alpha"` el nivel de significancia. Da el efecto de cada término (el cambio del nivel bajo al alto) y su coeficiente con su prueba t, el análisis de varianza con los bloques, cada orden de términos, la curvatura y la falta de ajuste, los términos con alias en una fracción y la estructura de alias, la ecuación en unidades sin codificar, y las gráficas de Pareto, normal y seminormal de los efectos; sin corridas que sobren para el error (un diseño sin réplicas) juzga los efectos por el pseudo error estándar de Lenth. Úsalo en vez de `stat.anova.glm` cuando cada factor tiene dos niveles; sin corridas repetidas, empieza por las gráficas de efectos y vuelve a ajustar con menos términos.
- `stat.doe.factorial.binary` analiza un diseño factorial de 2 niveles o de Plackett-Burman cuyo resultado es un evento (pasa o falla): los eventos de cada corrida en `"response"` de sus `"trials"`, o un resultado por fila con el valor `"event"` (el segundo en orden por omisión), y `"factors"`, `"levels"`, `"blocks"`, `"order"` y `"curvature"` como en `stat.doe.factorial.analyze`, con `"link"` `logit` (razones de probabilidades), `normit` o `gompit`. Ajusta la probabilidad del evento por regresión logística sobre los términos codificados y da cada efecto (en la escala del enlace) y coeficiente con su prueba z, las razones de probabilidades con sus intervalos, la tabla de desviación con la prueba de cada término, las pruebas de ajuste de desviación y de Pearson, la R² de desviación, AIC, AICc y BIC, la ecuación en unidades sin codificar y las gráficas de efectos en z. Diles que un pasa o falla dice mucho menos que una medición, así que cada corrida necesita muchas piezas, y que no se puede ajustar un nivel donde fallaron todas las piezas (o ninguna).
- `stat.doe.response-surface.analyze` analiza un diseño de superficie de respuesta (central compuesto o de Box-Behnken, o cualquier corrida de ajustes numéricos): una `"response"` numérica, los `"factors"` (2 a 10 columnas numéricas, codificadas −1 y +1 en el cubo de un diseño central compuesto o en el menor y el mayor valor de cada factor), una columna opcional de `"blocks"`, el `"model"` (`"full"` por omisión: los términos lineales, los cuadrados y las interacciones de dos factores; o `"linear"`, `"squares"`, `"interactions"`) y `"alpha"`. Da los coeficientes codificados con sus pruebas t, el análisis de varianza por términos lineales, cuadrados e interacciones con la falta de ajuste, la ecuación en unidades sin codificar y, para un cuadrático con todos los cuadrados, el punto estacionario: dónde la superficie ajustada llega a su máximo, a su mínimo o tiene una silla, y si queda dentro de las corridas. Para equilibrar varias respuestas entre sí, sigue con `stat.regression.optimizer`.
- `stat.doe.mixture.analyze` analiza un diseño de mezclas, cuyos ingredientes suman un total fijo: una `"response"` numérica, los `"components"` (2 a 10 columnas numéricas con la cantidad de cada ingrediente; las cantidades de cada corrida se dividen entre su total, que debe ser casi el mismo en todas), una columna opcional de `"blocks"`, el `"model"` de Scheffé (`"quadratic"` por omisión: cada ingrediente y la mezcla de cada par; o `"linear"`, `"specialCubic"`, `"fullCubic"`), `"pseudo"` (true para ajustar sobre pseudocomponentes, en un diseño cuyos ingredientes tienen límites inferiores), `"alpha"` y `"trace"`. Da el resultado ajustado de cada ingrediente por sí solo, la desviación de cada par de la línea recta a partes iguales con su valor p, el análisis de varianza con la falta de ajuste y la traza de respuesta de Cox. Di que el modelo no tiene constante porque las proporciones suman 1, así que un coeficiente lineal no se prueba contra 0.
- `stat.doe.taguchi.analyze` analiza un diseño de Taguchi: las `"responses"` (1 a 50 columnas numéricas, una por condición de ruido, los valores de cada corrida lado a lado), los `"factors"` (1 a 50 columnas con los ajustes del arreglo, números o texto), la `"signal"` (`"larger"`, más grande es mejor; `"smaller"`, más pequeño es mejor; `"nominal"`, nominal es lo mejor, la media al cuadrado sobre la varianza; o `"nominalSd"`, nominal es lo mejor juzgado solo por la dispersión, para una media que pueden ajustar) y `"alpha"`. Da la razón señal/ruido, la media y la desviación estándar de cada corrida, una tabla de respuesta de cada una con el delta y el rango de cada factor, un modelo lineal de la razón y de las medias cuando sobra error, los mejores niveles por la razón y la razón y la media previstas ahí. `"nominal"` y `"nominalSd"` necesitan al menos dos respuestas. Di que la predicción suma los efectos de los factores, lo que solo vale si no interactúan, así que los mejores niveles necesitan corridas de confirmación.
- `stat.anova.main-effects` dibuja la media de cada respuesta en `"columns"` en cada nivel de cada factor en `"factors"` (de 1 a 9 columnas de niveles, números o texto), con la media general; `stat.anova.interaction` dibuja la media de cada combinación para cada par de 2 a 9 `"factors"`, una línea por cada nivel del segundo, y con `"full": true` cada par en los dos sentidos. Ninguna tiene prueba; para un experimento balanceado con factores de dos niveles la gráfica de interacción da también el efecto de interacción de cada par.

### Probar una media contra un objetivo, o comparar dos medias

Pregunta: la medición, el objetivo o las dos muestras, y si se midieron dos veces las mismas piezas. Las pruebas de medias suponen datos más o menos normales, o muestras de unos 30 valores o más.

- `stat.basic.one-t` prueba una media contra un objetivo (`"hypothesized"`) y da su intervalo de confianza; `stat.basic.one-z` hace lo mismo cuando la desviación estándar del proceso se conoce por larga experiencia (`"sigma"`).
- `stat.basic.two-t` compara las medias de dos muestras independientes: la prueba de Welch, o con `"pooled": true` la prueba que supone varianzas iguales.
- `stat.basic.paired-t` compara dos mediciones de las mismas piezas a través de sus diferencias.
- Con solo un resumen (tamaños, medias y desviaciones estándar), da `"summary"` en lugar de las columnas.

### Comparar medianas sin suponer datos normales

Pregunta: las mediciones, el objetivo o los grupos, y cómo se juntaron los datos. Estas pruebas ordenan los valores, así que los valores atípicos y los datos sesgados las mueven poco; cada una da un valor p exacto donde puede, junto a la aproximación normal.

- `stat.nonparametrics.sign` prueba la mediana de cada columna contra `"hypothesized"` contando los valores arriba y abajo de ella, con un intervalo de confianza para la mediana a `"level"` (`"hypothesized": null` para solo el intervalo); `stat.nonparametrics.wilcoxon` hace lo mismo con la prueba de rangos con signo de Wilcoxon, que también pesa qué tan lejos queda cada valor y supone una forma simétrica.
- `stat.nonparametrics.mann-whitney` compara dos muestras, `"first"` y `"second"`: la diferencia de sus medianas, su intervalo y la prueba contra `"hypothesized"` (por lo común 0).
- `stat.nonparametrics.kruskal-wallis` y `stat.nonparametrics.mood-median` prueban si las medianas de los niveles de `"factor"` difieren, con la respuesta en `"column"`; la prueba de Mood tiene menos potencia, pero los valores atípicos no la mueven.
- `stat.nonparametrics.friedman` prueba los niveles de `"treatment"` con la respuesta en `"column"`, ordenada dentro de cada nivel de `"block"`, para que no cuenten las diferencias entre bloques; cada bloque debe tener un valor de cada tratamiento.
- `stat.nonparametrics.runs` prueba si los valores de cada columna de `"columns"` caen arriba y abajo de la media, o del valor `"above"`, en un orden aleatorio.

### Remuestrear los datos (bootstrap y aleatorización)

Pregunta: las mediciones, qué estadístico importa y cómo se juntaron los datos. El remuestreo no supone ninguna distribución, solo que los valores son una muestra justa; la misma `"seed"` da el mismo resultado cada vez.

- `stat.resampling.bootstrap-one` remuestrea con reemplazo cada columna de `"columns"` `"resamples"` veces (10000 de forma predeterminada, hasta 1000000) y da el `"statistic"` (`"mean"`, `"median"`, `"stdev"`, `"variance"`, `"sum"`, `"minimum"` o `"maximum"`), su error estándar bootstrap y su intervalo percentil al `"level"` por ciento, con `"interval"` `"two-sided"`, `"lower"` o `"upper"`.
- `stat.resampling.bootstrap-two` hace lo mismo para la diferencia entre `"first"` y `"second"` (la primera menos la segunda), cada una remuestreada por su lado; `"statistic"` es `"mean"` o `"median"`.
- `stat.resampling.randomization` prueba si `"first"` y `"second"` difieren en su `"statistic"` (`"mean"` o `"median"`), contra `"alternative"`: con `"method": "auto"` prueba todas las divisiones de los valores en dos grupos de sus tamaños cuando son pocas (un valor p exacto), y si no, `"resamples"` mezclas al azar; `"method": "sampled"` siempre mezcla.

### Mostrar equivalencia

Pregunta: los límites de equivalencia, qué tan lejos de la referencia aún cuenta como igual en la práctica, decididos antes de ver los datos; y los datos.

- `stat.equivalence.one-sample` prueba una media contra `"target"`, con los límites sobre la media menos el objetivo (con `"multiply": true` son fracciones del objetivo, -0.05 y 0.05 para ±5%).
- `stat.equivalence.two-sample` compara `"test"` con `"reference"`: `"form": "difference"` (límites sobre prueba menos referencia), `"ratio"` (límites sobre prueba entre referencia, como 0.8 y 1.25) o `"log"` (el cociente de las medias geométricas, para datos positivos sesgados); `"pooled": true` supone varianzas iguales.
- `stat.equivalence.paired` hace lo mismo con dos mediciones de las mismas piezas, fila por fila.
- `stat.equivalence.crossover` toma un ensayo cruzado 2×2 en columnas apiladas: la respuesta en `"column"`, y columnas `"subject"`, `"period"` y `"treatment"`, con `"testLevel"` el valor del tratamiento de prueba; también prueba el efecto del periodo y el arrastre.
- `"hypothesis"` es `"between"` (equivalencia: ambos límites), `"greater"` (no inferioridad: solo `"lower"`) o `"less"` (solo `"upper"`); `"level"` suele ser 95, cada prueba unilateral al 5%.

### Planear cuántos datos tomar (potencia y tamaño de muestra)

Pregunta: qué prueba harán con los datos, la diferencia más pequeña que vale la pena encontrar (en las unidades de la medición, o la proporción o el cociente de dispersiones que les importa), la desviación estándar que esperan (de datos anteriores) y qué tan seguros quieren estar de encontrarla (la potencia, por lo general 0.8 o 0.9). No hacen falta datos en la hoja.

- Da dos de `"sizes"`, los efectos y `"powers"` (la potencia como fracción, como 0.9), y deja el tercero en `[]`: StatLab lo encuentra, para cada par de valores dados. Cada lista lleva hasta 100 valores.
- `stat.power.one-z` (σ conocida), `stat.power.one-t`, `stat.power.two-t` (tamaños por grupo) y `stat.power.paired-t` toman `"differences"` (la media verdadera menos la hipotética, o entre los grupos) y `"sigma"`, la desviación estándar (de las diferencias, para datos pareados).
- `stat.power.one-proportion` toma `"proportions"`, las proporciones verdaderas que se quieren detectar, contra `"hypothesized"`; `stat.power.two-proportions` toma las `"proportions"` del primer grupo contra la `"baseline"` del segundo. Las proporciones son fracciones, como 0.035.
- `stat.power.one-variance` toma `"ratios"` de la desviación estándar verdadera entre la hipotética; `stat.power.two-variances`, la del primer grupo entre la del segundo, con `"method": "f"` (datos normales) o `"levene"`. `"scale": "variance"` los hace cocientes de varianzas.
- `stat.power.one-way` toma `"levels"`, el número de grupos, `"differences"`, la mayor diferencia entre dos medias de grupo, y `"sigma"`; los tamaños son por grupo.
- `"alternative"` es `"not-equal"`, `"less"` o `"greater"` (no en el ANOVA de un factor); `"alpha"` es el nivel de significancia como fracción, como 0.05.
- `stat.power.estimation` encuentra cuántos valores estiman un parámetro dentro de un margen de error: `"parameter"` es `"mean"` (con `"planning"` la desviación estándar esperada, `"known": true` si σ es conocida), `"proportion"`, `"rate"` (eventos por unidad, cada unidad observada durante `"length"`), `"stdev"` o `"variance"`, con `"planning"` el valor esperado. Da `"margins"` o `"sizes"` y deja el otro `[]`; `"interval"` es `"two-sided"`, `"lower"` o `"upper"`, y `"level"` la confianza en porcentaje.
- `stat.power.tolerance-intervals` encuentra cuántos valores necesita un intervalo de tolerancia: debe cubrir al menos el `"coverage"` por ciento de la población con `"level"` por ciento de confianza, y más que cada uno de `"targets"` (los porcentajes máximos aceptables) con probabilidad de a lo más `"probability"` (como 0.05). Da `"targets"` o `"sizes"` y deja el otro `[]`; `"interval"` es `"two-sided"` o `"one-sided"`. Da los tamaños para datos normales y para cualquier distribución (no paramétrico).
- `stat.power.factorial` y `stat.power.plackett-burman` encuentran la potencia de la prueba t de un efecto en un diseño de 2 niveles (la media de un factor en su nivel alto menos su media en su nivel bajo): los `"factors"` y `"corners"` del diseño (los puntos de esquina de una réplica: 2^k o las corridas de una fracción para un factorial, de 12 a 48 corridas para Plackett-Burman), el `"order"` del modelo de un factorial (2 por omisión; los términos con alias cuentan una vez), `"centers"` (puntos centrales en cada bloque), `"blocks"` (cada réplica un bloque), `"curvature"` (el término de los puntos centrales en el modelo), `"sigma"` y `"alpha"`. Da dos de `"replicates"`, `"effects"` y `"powers"` y deja el tercero `[]`. Da las corridas y los grados de libertad del error de cada fila; donde no queda ninguno no hay prueba.

### Probar proporciones, tasas de eventos y dispersión

Pregunta: qué cuenta como evento (una unidad defectuosa, un paro), cuántas unidades o cuánto tiempo cubre cada conteo, o las mediciones cuya dispersión importa.

- `stat.basic.one-proportion` prueba una proporción de eventos contra un valor y da su intervalo exacto (o el de Wilson, el de Agresti-Coull o el normal con `"method"`); `stat.basic.two-proportions` compara dos proporciones, con la prueba exacta de Fisher junto a la normal. Desde una columna, cada valor es una unidad; `"event"` nombra el valor que cuenta (por omisión el número mayor, o el último texto en orden alfabético).
- `stat.basic.one-poisson` prueba una tasa de eventos por unidad de tiempo o de área contra un valor; `stat.basic.two-poisson` compara dos tasas. Cada valor es un conteo sobre `"length"` unidades.
- `stat.basic.one-variance` prueba una desviación estándar contra un valor con la prueba de chi-cuadrada (datos normales) y el método de Bonett (cualquier forma); `stat.basic.two-variances` compara dos, con las pruebas de Bonett y de Levene, o la prueba F con `"normal": true`.
- `stat.anova.equal-variances` compara las desviaciones estándar de dos o más grupos, dispuestos como para `stat.anova.one-way` (`"columns"` con `"factor"`, o una columna por grupo), cada una con un intervalo de confianza de Bonferroni al `"level"`: la prueba de comparaciones múltiples y la de Levene (cualquier forma), o con `"normal": true` la prueba de Bartlett (la prueba F para dos grupos) y la de Levene. Úsala antes de `stat.anova.one-way` para elegir `"equalVariances"`.
- Con solo conteos o resúmenes, da `"summary"` en lugar de las columnas: eventos y ensayos, un total y el número de conteos, o el tamaño y la desviación estándar.

### Ver cómo se relacionan dos o más variables

Pregunta: qué variable es el resultado (Y) y cuál podría influir en él (X), y si una tercera debe dar los colores o el tamaño de las burbujas.

- `graph.scatterplot` para Y contra X, con recta de mínimos cuadrados si se quiere; `graph.matrix` para cada par de varias variables; `graph.bubble` agrega una tercera variable como el tamaño de cada punto.
- `graph.3d.contour`, `graph.3d.surface` y `graph.3d.wireframe` dibujan una `"z"` numérica sobre dos valores `"x"` y `"y"`: un mapa de bandas de color con líneas de contorno, una superficie sombreada vista desde arriba y en ángulo, o su malla de líneas. Cuando las filas forman una cuadrícula completa de X y Y (cada combinación, como en un factorial o una tabla de pruebas) cada nodo es la media de sus filas; si no, la superficie se interpola en una `"mesh"` de 2 a 100 nodos por lado (25 por omisión) ponderando por el inverso de la distancia, que pasa por cada fila y nunca va más allá de la más alta ni de la más baja. `"levels"` es 0 para niveles de contorno redondos o de 1 a 6 repartidos por igual. Cada una da el punto más alto y el más bajo y si queda en el borde de la región probada. Di que entre las filas el dibujo es una suposición suave, no un modelo ajustado; para ajustar uno, usa `stat.doe.response-surface.analyze`.
- `stat.basic.correlation` da para cada par de sus columnas la correlación con su intervalo de confianza y su valor p: la de Pearson para relaciones en línea recta, o `"method": "spearman"` para cualquiera que suba o baje y datos con valores atípicos. `stat.basic.covariance` da su matriz de covarianzas.
- `stat.regression.fitted-line` ajusta Y sobre X por mínimos cuadrados, una línea recta, o `"model": "quadratic"` o `"cubic"` cuando los puntos se curvan: la ecuación, S, R², el análisis de varianza (con la prueba secuencial de cada potencia), las bandas de confianza y de predicción, Y predicha en los valores de `"predict"` con ambos intervalos, los puntos poco comunes, y cuatro gráficas de los residuos. Un valor p menor que 0.05 para la regresión quiere decir que Y cambia con X; en una curva, el valor p secuencial de su potencia más alta dice si vale la pena conservar la vuelta.
- `stat.regression.fit` ajusta Y sobre varios predictores a la vez por mínimos cuadrados: los continuos en `"continuous"` y los categóricos (texto o números tomados como grupos) en `"categorical"`, cada uno codificado contra su primer nivel, con `"model"` `"linear"` (efectos principales), `"interactions"` (también cada par) o `"quadratic"` (también los cuadrados de los continuos), y `"weights"` opcionales: la ecuación de cada grupo, los coeficientes con sus valores p y FIV, S, R², R²(ajust.), R²(pred.), AICc y BIC, el análisis de varianza con las sumas de cuadrados ajustadas de cada término y, cuando se repiten valores, la prueba de falta de ajuste, las observaciones poco comunes y cuatro gráficas de los residuos (`"residuals"`). Un valor p de un término menor que 0.05 quiere decir que importa con los demás fijos; un FIV mayor que 5 a 10 quiere decir que los predictores se mueven juntos. Con muchos términos candidatos (`"model": "interactions"` o `"quadratic"`), `"selection": "stepwise"` (o `"forward"`, `"backward"`, `"forwardAicc"`, `"forwardBic"`) elige entre ellos uno a la vez y muestra cada paso; diles que los términos que conserva se eligieron por valores p pequeños, así que el modelo debe comprobarse con datos nuevos. Para predecir el resultado en valores que planean probar, agrega esos valores como filas debajo de sus datos con la respuesta en blanco y pon `"predict": true` (con `"level"` para los intervalos, 95 de forma predeterminada): cada una recibe su ajuste, un intervalo de confianza para la media y un intervalo de predicción para un solo valor nuevo, marcado cuando queda fuera de los datos.
- `stat.regression.best-subsets` ajusta Y sobre cada combinación de hasta 15 predictores numéricos en `"free"` (con los de `"always"` en todos los modelos) y lista los `"best"` (2 de forma predeterminada) de cada tamaño con R², R²(ajust.), R²(pred.), Cp de Mallows, S, AICc y BIC y una X bajo cada predictor que tiene un modelo. Llévalos al modelo de mayor R²(ajust.) o R²(pred.) cuya Cp esté cerca de su número de coeficientes, diles que la mejor de muchas combinaciones parece mejor de lo que será con datos nuevos y que los predictores que se mueven juntos pueden sustituirse entre sí, y luego ajusta el modelo que elijan con `stat.regression.fit`.
- `stat.regression.binary-logistic` modela la probabilidad de un resultado de sí o no (pasa o no pasa, defectuosa o buena) a partir de predictores `"continuous"` y `"categorical"`: un resultado por fila en `"response"` con el valor `"event"` (el segundo en orden por defecto), o eventos en `"response"` de los ensayos en `"trials"`; `"link"` es `logit` (razones de probabilidades), `normit` o `gompit`. Da los coeficientes con sus pruebas z, las razones de probabilidades con sus intervalos, la tabla de devianza con la prueba de razón de verosimilitud de cada término, R² de devianza, AIC, AICc y BIC, las pruebas de bondad de ajuste (Hosmer-Lemeshow cuando hay un resultado por fila) y el área bajo la curva ROC. Diles que una razón de probabilidades de 1.2 significa que cada paso multiplica las probabilidades a favor (probabilidad contra no probabilidad) por 1.2, no la probabilidad misma, y que los resultados que un predictor separa por completo no se pueden ajustar.
- `stat.regression.poisson` modela un conteo (defectos, paros, quejas) a partir de predictores `"continuous"` y `"categorical"`, con una columna `"exposure"` opcional (el área, la longitud, el tiempo o las unidades sobre las que se tomó cada conteo): coeficientes, razones de tasas con intervalos, la tabla de devianza, R² de devianza, AIC, AICc y BIC y las pruebas de ajuste de devianza y de Pearson. Cuando la prueba de ajuste falla, di que los conteos pueden variar más de lo que permite el azar. Ambas toman `"predict": true` para las filas que tienen todos los predictores (y, en Poisson con exposición, la exposición) pero no la respuesta: cada una recibe su probabilidad o conteo ajustado con un intervalo al `"level"`.
- `stat.regression.optimizer` encuentra los parámetros que mejor cumplen a la vez una meta para cada una de 1 a 25 `"responses"`, cada una `{ "response", "goal": "maximize" | "minimize" | "target", "lower", "target", "upper", "weight", "importance" }`, ajustando cada respuesta con el mismo `"model"` (`"quadratic"` por defecto) de los predictores `"continuous"` (hasta 10) y `"categorical"` y buscando en su rango en los datos la mayor deseabilidad compuesta D (0 si alguna meta no se cumple, 1 si todas se cumplen del todo): los parámetros, el ajuste de cada respuesta con sus intervalos de confianza y de predicción al `"level"`, la deseabilidad de cada una, el R² de los modelos, la D de cada nivel categórico y las curvas de deseabilidad de cada predictor continuo. Di cuándo un parámetro queda en el extremo del rango de los datos (lo mejor puede estar más allá), cuándo D es 1 (muchos parámetros funcionan igual) y que los parámetros necesitan corridas de confirmación.

### Revisar valores sueltos y la forma de los conteos

Pregunta: las mediciones y el valor en duda, o los conteos por unidad.

- `stat.basic.outlier` aplica la prueba de Grubbs (`"method": "grubbs"`) o la de Dixon (`"r10"` para 3 a 7 valores, `"r11"` para 8 a 10, `"r21"` para 11 a 13, `"r22"` para 14 a 25; también `"r12"` y `"r20"`) a cada columna: `"alternative"` es `"either"` (en la de Grubbs, el valor más lejos de la media; en la de Dixon, el extremo con la razón mayor), `"smallest"` o `"largest"`.
- `stat.basic.poisson-fit` prueba si los conteos siguen una distribución de Poisson: `"frequencies"` nombra una columna con cuántas unidades tuvieron cada conteo, e `"historical"` una media conocida contra la cual probar.

### Mostrar conteos o proporciones por categoría

Pregunta: las categorías, y si tiene una fila por artículo o un total por categoría.

- `graph.bar` para conteos, totales o promedios por categoría (con una segunda categoría lado a lado o apilada); `graph.pie` para partes de un todo con pocas categorías.
- `stat.tables.tally` cuenta cada nivel de cada columna de `"columns"`, con `"percents"` y conteos y porcentajes acumulados (`"cumulative"`).
- `stat.tables.cross-tabulation` cuenta cada combinación de `"rowVariable"` y `"columnVariable"` (con `"frequencies"` cuando una columna tiene conteos), muestra `"percents"` de cada fila (`"row"`), columna (`"column"`) o del total (`"total"`), los conteos esperados (`"expected"`), las contribuciones (`"contributions"`) y los residuos (`"residuals"`), y prueba su asociación con la chi-cuadrada de Pearson y la de razón de verosimilitud, y para una tabla de 2 × 2 con la prueba exacta de Fisher.
- `stat.tables.chi-square-fit` prueba si las categorías ocurren en proporciones dadas: `"column"` tiene un conteo por categoría con `"summarized": true` (y `"names"` para sus nombres), o una categoría por fila con `"summarized": false`; `"test"` es `"equal"`, `"specific"` o `"historical"`, con `"proportions"` nombrando una columna de las proporciones o los conteos pasados.

### Mostrar una distribución, o la probabilidad de un valor más allá de un límite

Pregunta: la distribución y sus parámetros (como una media y una desviación estándar que la persona ya conoce), y los límites.

- `graph.distribution` dibuja hasta cuatro distribuciones, o una con un área sombreada más allá de los límites, con su probabilidad.

<!-- if chat -->
## Cómo entregar el proyecto

- Si puedes crear un archivo que la persona pueda descargar, haz uno con el nombre del proyecto y terminado en `.json`, como `diametros-torno-3.json`, que contenga solo el objeto JSON.
- Si no, pon el objeto JSON en un solo bloque de código ```json, sin nada más dentro del bloque.

Luego dile a la persona, en su idioma:

1. Abre StatLab SPC en https://statlab.cc. Funciona en cualquier navegador reciente y sigue funcionando sin internet después de la primera visita.
2. Con un archivo: Archivo › Abrir proyecto…, y elige el archivo (o arrástralo a StatLab). Sin archivo: Archivo › Ejecutar receta…, y pega esta respuesta completa.
3. StatLab muestra los datos y cada paso, revisados. Haz clic en **Empezar el proyecto**. Si tienes trabajo sin guardar, StatLab primero pregunta si quieres guardarlo.
4. Los análisis se ejecutan en unos segundos; la primera vez, StatLab también descarga su motor de estadística.
5. Archivo › Reporte hace el reporte (PDF, página web o Markdown); Archivo › Guardar proyecto guarda los datos, las notas y los resultados en un solo archivo .statlab.

<!-- end -->
<!-- if mcp -->
## Cómo usar las herramientas de StatLab

- `describe_data` lee un archivo de datos de la computadora de la persona (CSV, texto, Excel o un proyecto .statlab) y da sus columnas, sus tipos y estadísticas de resumen, nunca los valores. Cuando los datos estén en un archivo, escribe la receta sin "data" y pasa el archivo como `data_file`.
- `check_recipe` revisa una receta, con sus propios datos o con un archivo de datos, y nombra cada problema. Revisa antes de cada ejecución y corrige todo lo que señale.
- `run_recipe` ejecuta la receta y escribe los archivos nombrados en `outputs`: el reporte (`.pdf`, `.html`, `.md` o `.zip`), el proyecto (`.statlab`) y el código como cuaderno (`.ipynb`). Escribe un proyecto `.statlab` y un reporte `.pdf`, en una carpeta que elija la persona. Devuelve lo que dice el reporte, sin los datos.

Después de ejecutarla, explica los resultados con palabras sencillas, citando solo los números que muestra el reporte. Si la persona quiere las conclusiones en el proyecto, agrega una nota final que cite esos números y vuelve a ejecutar la receta hacia los mismos archivos. Luego dile dónde quedaron: abre el proyecto `.statlab` en StatLab (https://statlab.cc, Archivo › Abrir proyecto…) para ver, cambiar y ampliar cada resultado, y el reporte está listo para compartir.

<!-- end -->
## Comandos

Cada comando lista sus opciones: el nombre, los valores que acepta, si es obligatoria o su valor predeterminado, y una nota. En los valores, "column name" es una columna de los datos, [x, …] es una lista y null significa ninguno.

{{commands}}

## Pruebas de causas especiales

Las gráficas de control aplican las pruebas listadas en "tests", por número. Las pruebas 5 a 8 solo se aplican a las gráficas de medias y de valores individuales.

{{tests}}

## Distribuciones

Para "distributions" en `graph.distribution`: cada identificador con sus parámetros, en el orden en que los toma "values".

{{distributions}}

## Todavía no está en StatLab

Estos comandos del menú llegan más adelante; una receta todavía no puede ejecutarlos:

{{planned}}

Los menús Datos y Calc (ordenar, subconjuntos, apilar, recodificar, la calculadora, datos aleatorios) cambian la hoja a mano; las recetas no los ejecutan. Prepara tú los datos antes de escribirlos en "data" solo si la persona está de acuerdo, y di en una nota qué cambiaste.
