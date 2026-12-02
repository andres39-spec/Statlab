## Bienvenido a StatLab {#welcome}

StatLab es una aplicación de estadística gratuita y de código abierto para ingenieros de calidad, manufactura y pruebas. Funciona en tu navegador web: no hay nada que instalar ni cuenta que crear.

**Tus datos nunca salen de tu computadora.** Todo lo que escribes, pegas o importas se queda en este navegador, en esta computadora. No se sube nada, así que puedes usar datos de producción confidenciales con tranquilidad.

StatLab se construye por fases. Hoy puedes:

- capturar, pegar y editar datos en la hoja de trabajo;
- importar archivos CSV, de texto y de Excel, y exportar a CSV y Excel;
- guardar tu trabajo como archivo de proyecto de StatLab y abrirlo después.

La estadística en sí (gráficas, gráficas de control, capacidad, pruebas de hipótesis y más) llega fase por fase. Los menús **Estadísticas** y **Gráfica** ya muestran todo lo planeado; consulta [Lo que viene](#coming).

> **En una Mac**, presiona <kbd>⌘ Comando</kbd> donde esta guía dice <kbd>Ctrl</kbd>. En teclados en español, <kbd>Shift</kbd> también puede aparecer como <kbd>Mayús</kbd> o <kbd>⇧</kbd>.

## La pantalla {#screen}

De arriba abajo:

1. **La barra superior.** El logotipo de StatLab y los menús: **Archivo**, **Estadísticas**, **Gráfica** y **Ayuda**. A la derecha, el nombre del proyecto abierto (si guardaste o abriste uno) y el selector de idioma.
2. **Resultados.** Un registro de lo que haces: archivos abiertos, guardados, importados y exportados, y más adelante el resultado de cada análisis. **Limpiar** lo vacía. El registro sigue el idioma de la interfaz: si cambias de idioma, todo el registro cambia también.
3. **Hoja de trabajo.** Tus datos, en columnas C1, C2, C3… como en una hoja de cálculo. Los avisos sobre tus datos (por ejemplo, una columna que cambió de tipo) aparecen al final de su barra de título, a la derecha.
4. **La barra inferior.** Un recordatorio de que tus datos se quedan en esta computadora, y el número de versión que usas (por ejemplo *Versión 6d7a121*). Inclúyelo cuando reportes un problema.

### Idioma y formato de números {#language}

Elige **English** o **Español** en la esquina superior derecha. StatLab recuerda tu elección.

La forma de escribir números y fechas sigue el **idioma y la región de tu navegador**, no el idioma de la interfaz. Un ingeniero en España puede usar la interfaz en inglés y aun así escribir `10,25`:

| Región del navegador | Número decimal | Fecha |
| --- | --- | --- |
| México, Latinoamérica, EE. UU., Reino Unido | `10.25` | México y Reino Unido: `02/12/2026` es el 2 de diciembre. EE. UU.: `12/02/2026` es el 2 de diciembre |
| España, casi toda Europa | `10,25` | `02/12/2026` es el 2 de diciembre |

Para cambiarlo, elige tu idioma y región preferidos en la configuración del navegador (por ejemplo *Español (México)* o *Español (España)*) y vuelve a cargar StatLab.

### Modo oscuro {#dark-mode}

StatLab sigue la configuración de modo claro u oscuro de tu computadora. También funciona con los temas de alto contraste de Windows.

## La hoja de trabajo {#worksheet}

La hoja de trabajo guarda tus datos en columnas. Cada columna tiene:

- una **etiqueta**: C1, C2, C3… Termina en **-T** si es una columna de texto (C2-T) o en **-D** si es de fechas (C3-D); las columnas numéricas no tienen terminación;
- un **nombre** en la fila justo debajo de las etiquetas, como *Diámetro* o *Línea*. Los nombres son opcionales, pero hacen los resultados más fáciles de leer.

Las filas están numeradas a la izquierda. La hoja crece hasta donde lleguen tus datos; cientos de miles de filas no son problema.

### Capturar datos {#entering}

1. Haz clic en una celda (o llega a ella con las flechas).
2. Escribe el valor. Lo que escribes reemplaza lo que había en la celda.
3. Presiona <kbd>Enter</kbd> para confirmar y bajar, o <kbd>Tab</kbd> para confirmar e ir a la **derecha**. <kbd>Shift</kbd>+<kbd>Enter</kbd> y <kbd>Shift</kbd>+<kbd>Tab</kbd> suben y van a la izquierda.

Mientras escribes sobre una celda, una flecha también confirma el valor y se mueve en esa dirección, como en Excel.

Para **cambiar parte de un valor** en vez de reemplazarlo, presiona <kbd>F2</kbd> o haz doble clic en la celda. Ahora las flechas mueven el cursor dentro del valor. Presiona <kbd>Enter</kbd> para confirmar.

Presiona <kbd>Esc</kbd> para cancelar lo que escribes y dejar la celda como estaba.

### Tipos de columna {#types}

Una columna toma su tipo del **primer valor** que capturas en ella:

| Escribes | La columna queda como | Se muestra |
| --- | --- | --- |
| Un número: `10.25`, `-3`, `1.5e-3` | Numérica | alineada a la derecha |
| Una fecha: `2026-12-02`, `02/12/2026`, `02/12/2026 14:30` | Fecha (la etiqueta termina en -D) | en el orden de fecha de tu región |
| Cualquier otra cosa: `Línea A`, `OK`, `<0.5` | Texto (la etiqueta termina en -T) | alineada a la izquierda |

**Números.** Se entienden ambos estilos decimales cuando solo pueden significar una cosa: `1,5` y `1.234,5` (coma decimal), `1.5` y `1,234.5` (punto decimal). Un número que se puede leer de las dos formas, como `1,234`, sigue a tu región.

Las celdas muestran hasta 12 cifras significativas, así que un 10.2 − 10 calculado se ve como `0.2` y no como `0.199999999999999`. StatLab conserva el valor completo: lo ves al editar la celda (<kbd>F2</kbd>), y es el que se copia y se exporta.

**Fechas.** `2026-12-02` (año-mes-día) funciona en todas partes. Las fechas con diagonales, puntos o guiones siguen el orden de tu región (día/mes/año o mes/día/año). Los años de dos dígitos se leen como 1970–2069. Puedes agregar una hora: `14:30` o `14:30:15`.

**Valores faltantes.** Deja la celda vacía o escribe `*`. Los números y fechas faltantes se muestran como `*`. En una columna de texto solo falta el valor si la celda está vacía; `*` se guarda como texto.

**Cuando una columna cambia de tipo.** Si escribes texto en una columna numérica o de fechas (por ejemplo `n/a`), toda la columna pasa a ser de texto y un aviso lo indica sobre la hoja. Presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd> para deshacerlo. Los números escritos en una columna de texto se quedan como texto. Si borras todas las celdas de una columna, vuelve a tomar su tipo del siguiente valor que escribas.

### Nombrar columnas {#names}

Haz clic en la celda de la **fila de nombres**, justo debajo de la etiqueta de una columna (o presiona <kbd>↑</kbd> desde la fila 1). Escribe el nombre y presiona <kbd>Enter</kbd>.

Cada nombre debe ser único, sin distinguir mayúsculas y minúsculas: si otra columna ya se llama *Diámetro*, StatLab no te deja llamar *diámetro* a una segunda, y te dice por qué.

### Seleccionar celdas {#selecting}

- **Un rango:** mantén <kbd>Shift</kbd> y presiona las flechas, arrastra el ratón sobre las celdas, o haz clic en una esquina y <kbd>Shift</kbd>+clic en la otra.
- **Una columna completa:** haz clic en su etiqueta (C1, C2…).
- **Una fila completa:** haz clic en su número de fila.
- **Todos tus datos:** <kbd>Ctrl</kbd>+<kbd>A</kbd>.
- <kbd>Esc</kbd> reduce la selección a una sola celda.

### Moverse por la hoja {#moving}

| Teclas | Te lleva a |
| --- | --- |
| Flechas | la celda siguiente |
| <kbd>Ctrl</kbd>+<kbd>↓</kbd> / <kbd>Ctrl</kbd>+<kbd>↑</kbd> | el último valor de la columna / la fila 1 |
| <kbd>Ctrl</kbd>+<kbd>→</kbd> / <kbd>Ctrl</kbd>+<kbd>←</kbd> | la última columna en uso / C1 |
| <kbd>Inicio</kbd> / <kbd>Fin</kbd> | la primera / última columna en uso, en la misma fila |
| <kbd>Ctrl</kbd>+<kbd>Inicio</kbd> / <kbd>Ctrl</kbd>+<kbd>Fin</kbd> | la primera / la última celda de tus datos |
| <kbd>Re Pág</kbd> / <kbd>Av Pág</kbd> | una pantalla arriba / abajo |

Cuando no estás escribiendo, <kbd>Tab</kbd> sale de la hoja hacia la siguiente parte de la página.

### Copiar, cortar y pegar {#clipboard}

StatLab copia y pega en el mismo formato que Excel, Google Sheets y LibreOffice, así que puedes mover datos en ambos sentidos.

- <kbd>Ctrl</kbd>+<kbd>C</kbd> copia las celdas seleccionadas. Los valores faltantes se copian como celdas vacías. Si la selección incluye la fila de nombres, también se copian los nombres.
- <kbd>Ctrl</kbd>+<kbd>X</kbd> copia y luego borra las celdas.
- <kbd>Ctrl</kbd>+<kbd>V</kbd> pega a partir de la celda seleccionada. La hoja crece lo necesario.

Al pegar:

- **Una tabla con fila de encabezados** pegada en la fila 1 de columnas vacías: los encabezados se vuelven los nombres de columna, si su primera fila es texto sobre números o fechas.
- **En la fila de nombres:** la primera línea pegada siempre se vuelve los nombres de columna.
- **Un solo valor sobre una selección:** el valor llena todas las celdas seleccionadas.
- **Comas o puntos decimales:** los números pegados se leen como los escriben los datos pegados. Los datos copiados de un Excel en español con `2,5` se leen como 2.5, aunque tu región use punto decimal.

### Borrar, deshacer y rehacer {#undo}

- <kbd>Supr</kbd> o <kbd>Retroceso</kbd> borra las celdas seleccionadas. Los tipos y nombres de columna se conservan; selecciona también la fila de nombres para borrarlos.
- <kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace el último cambio, hasta 100 pasos atrás: capturas, pegados, borrados, importaciones, abrir un proyecto y empezar una hoja nueva.
- <kbd>Ctrl</kbd>+<kbd>Y</kbd> (o <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd>) lo rehace.

## Guardar tu trabajo {#saving}

StatLab conserva tu trabajo de dos formas.

### Guardado automático en este navegador {#autosave}

Cada cambio se guarda automáticamente en este navegador, en esta computadora, así que cerrar la pestaña o el navegador no pierde nada: la hoja estará ahí la próxima vez que abras StatLab.

Esta copia **no es un respaldo**:

- vive solo en este navegador de esta computadora (no se comparte con otros navegadores ni computadoras);
- se borra si limpias el historial o los datos de sitios del navegador;
- una ventana privada o de incógnito la olvida al cerrarse.

Para conservar tu trabajo de forma segura, guárdalo como archivo de proyecto.

### Archivos de proyecto (.statlab) {#projects}

Un archivo de proyecto guarda toda tu hoja de trabajo (datos, nombres y tipos de columna) en un solo archivo que guardas donde quieras: tus documentos, una unidad de red, una memoria USB, el correo.

- **Guardar:** **Archivo › Guardar proyecto** o <kbd>Ctrl</kbd>+<kbd>S</kbd>. La primera vez, elige dónde guardarlo.
- **Guardar una copia con otro nombre:** **Archivo › Guardar proyecto como…** o <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>.
- **Abrir:** **Archivo › Abrir proyecto…** o <kbd>Ctrl</kbd>+<kbd>O</kbd>. También puedes arrastrar un archivo `.statlab` a la hoja de trabajo. Abrir reemplaza la hoja; <kbd>Ctrl</kbd>+<kbd>Z</kbd> recupera la anterior.

El nombre del proyecto aparece en la esquina superior derecha y en la pestaña del navegador. Un punto (**•**) junto a él significa que hay cambios que aún no guardas.

**Cómo funciona Guardar depende de tu navegador:**

| Navegador | Qué hace Guardar |
| --- | --- |
| Chrome, Edge | Escribe sobre el mismo archivo cada vez, después de que lo eliges una vez. |
| Firefox, Safari y otros | Descarga una copia nueva a tu carpeta de Descargas cada vez. Se quitan los acentos del nombre del archivo (*Sin título* queda como *Sin titulo*) para que todos los navegadores conserven el nombre y la extensión. |

### Empezar de nuevo {#new}

**Archivo › Hoja de trabajo nueva** vacía la hoja y cierra el proyecto. Presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd> si cambias de opinión.

## Importar datos {#importing}

Trae datos de un archivo con **Archivo › Importar datos…**, o arrastra el archivo desde tu computadora y suéltalo sobre la hoja de trabajo.

StatLab lee:

- **archivos CSV y de texto** (`.csv`, `.tsv`, `.txt`, `.tab`, `.dat`) separados por comas, punto y coma, tabuladores o barras verticales;
- **libros de Excel** (`.xlsx`, `.xlsm`).

Los archivos antiguos de Excel (`.xls`) no se pueden leer: ábrelos en Excel, elige *Guardar como › Libro de Excel (.xlsx)* e importa ese archivo.

### El diálogo de importación {#import-dialog}

Antes de cambiar nada, StatLab muestra una vista previa de las primeras 10 filas, con los tipos que tendrá la hoja, y abajo el número de filas y columnas. StatLab deduce la configuración del propio archivo; revísala, cambia lo que se vea mal y la vista previa se actualiza.

| Opción | Qué significa |
| --- | --- |
| **Delimitador** | Qué separa las columnas: coma, punto y coma, tabulador o barra vertical. Los CSV de Excel en español usan punto y coma. |
| **Separador decimal** | Punto (`1.5`) o coma (`1,5`). |
| **Fechas** | Día/mes/año, mes/día/año o año-mes-día. |
| **La primera fila tiene los nombres de columna** | Desmárcala si la primera fila son datos. |
| **Hoja** | En un libro con varias hojas, cuál importar. |
| **Dónde poner los datos** | Cuando la hoja ya tiene datos: **Reemplazar la hoja de trabajo** o **Agregar después de las columnas actuales**. |

Presiona **Importar** para traer los datos, o **Cancelar** (o <kbd>Esc</kbd>) para dejar la hoja como estaba. El registro de Resultados anota lo que se importó. <kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace una importación.

Delimitador, separador decimal y fechas son opciones solo para archivos de texto; los archivos de Excel guardan números y fechas reales.

### Bueno saber {#import-tips}

- **Codificación del texto.** Los archivos que Excel guarda como *CSV* (Windows-1252) o *CSV UTF-8*, y el *Texto Unicode* de Excel, se leen bien, con acentos y todo.
- **Códigos con ceros a la izquierda.** En archivos de Excel, las celdas guardadas como texto conservan su texto: el lote `0012` sigue siendo `0012`. En un CSV no existe esa marca, así que una columna de `0012`, `0013`… se lee como números. Usa un archivo de Excel para conservar los ceros.
- **Nombres repetidos.** Si el nombre de una columna importada ya está en uso, StatLab le agrega un número: *Línea_2*.
- **Filas vacías al final** de un archivo se ignoran.
- Las celdas **VERDADERO/FALSO** de Excel se importan como texto.

## Exportar datos {#exporting}

**Archivo › Exportar datos** guarda la hoja de trabajo como:

- **Archivo CSV:** se puede leer en Excel y cualquier otro programa. StatLab lo escribe como lo espera Excel en tu región: comas y punto decimal donde se escribe `1.5`, punto y coma y coma decimal donde se escribe `1,5`. Las fechas se escriben como `2026-12-02`, que todos los programas leen igual. Los valores faltantes quedan vacíos.
- **Libro de Excel (.xlsx):** una hoja llamada *Data*, con los nombres de columna en negritas en una primera fila fija, y números y fechas reales.

La primera fila lleva los nombres de columna (o la etiqueta, como C3, si una columna no tiene nombre). El archivo se llama como el proyecto, o *Sin título*. Exportar guarda una copia: no cambia tu proyecto.

## Menús y teclado {#menus}

Usa los menús con el ratón o con el teclado:

1. Presiona <kbd>Tab</kbd> hasta seleccionar la barra de menús (está al principio de la página).
2. Usa <kbd>←</kbd> y <kbd>→</kbd> para elegir un menú, y <kbd>↓</kbd>, <kbd>Enter</kbd> o la barra espaciadora para abrirlo.
3. Usa <kbd>↑</kbd> y <kbd>↓</kbd> para elegir una opción, <kbd>→</kbd> para abrir un submenú y <kbd>Enter</kbd> para ejecutarla. Escribir una letra salta a la siguiente opción que empieza con ella.
4. <kbd>Esc</kbd> cierra un menú.

Las opciones que ya funcionan muestran su atajo de teclado. Las que tienen una etiqueta de fase (como **P1**) están planeadas: al elegir una, Resultados te dice qué fase la trae.

## Atajos de teclado {#shortcuts}

| Acción | Windows y Linux | Mac |
| --- | --- | --- |
| Guardar proyecto | <kbd>Ctrl</kbd>+<kbd>S</kbd> | <kbd>⌘</kbd>+<kbd>S</kbd> |
| Guardar proyecto como | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | <kbd>⌘</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> |
| Abrir proyecto | <kbd>Ctrl</kbd>+<kbd>O</kbd> | <kbd>⌘</kbd>+<kbd>O</kbd> |
| Deshacer | <kbd>Ctrl</kbd>+<kbd>Z</kbd> | <kbd>⌘</kbd>+<kbd>Z</kbd> |
| Rehacer | <kbd>Ctrl</kbd>+<kbd>Y</kbd> o <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | <kbd>⌘</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> |
| Copiar / cortar / pegar | <kbd>Ctrl</kbd>+<kbd>C</kbd> / <kbd>X</kbd> / <kbd>V</kbd> | <kbd>⌘</kbd>+<kbd>C</kbd> / <kbd>X</kbd> / <kbd>V</kbd> |
| Seleccionar todos los datos | <kbd>Ctrl</kbd>+<kbd>A</kbd> | <kbd>⌘</kbd>+<kbd>A</kbd> |
| Confirmar y bajar / subir | <kbd>Enter</kbd> / <kbd>Shift</kbd>+<kbd>Enter</kbd> | igual |
| Confirmar e ir a la derecha / izquierda (al escribir) | <kbd>Tab</kbd> / <kbd>Shift</kbd>+<kbd>Tab</kbd> | igual |
| Editar el valor de una celda | <kbd>F2</kbd> o doble clic | <kbd>F2</kbd> (o <kbd>fn</kbd>+<kbd>F2</kbd>) o doble clic |
| Cancelar lo que escribes | <kbd>Esc</kbd> | igual |
| Borrar celdas | <kbd>Supr</kbd> o <kbd>Retroceso</kbd> | <kbd>Delete</kbd> |
| Ampliar la selección | <kbd>Shift</kbd>+flechas | igual |
| Saltar al borde de los datos | <kbd>Ctrl</kbd>+flechas | <kbd>⌘</kbd>+flechas |
| Primera / última celda de los datos | <kbd>Ctrl</kbd>+<kbd>Inicio</kbd> / <kbd>Ctrl</kbd>+<kbd>Fin</kbd> | <kbd>⌘</kbd>+<kbd>Inicio</kbd> / <kbd>⌘</kbd>+<kbd>Fin</kbd> |

## Privacidad y uso sin conexión {#privacy}

- **No se sube nada.** Tus datos se procesan dentro de tu navegador. Los archivos que abres, importas, guardas y exportas van solo entre StatLab y tu propia computadora.
- **Sin cuenta ni rastreo.** StatLab no usa analítica ni publicidad. Como cualquier sitio web, el servidor que entrega la aplicación ve las solicitudes de los archivos de la propia aplicación, nunca tus datos.
- **Sin conexión.** Una vez abierto StatLab, la hoja de trabajo sigue funcionando sin internet. Abrir StatLab sin ninguna conexión, y el motor de estadística en Python, llegan más adelante en la fase P0.

## Accesibilidad {#accessibility}

StatLab está pensado para usarse por completo con el teclado y con lectores de pantalla:

- los menús y la hoja de trabajo siguen los patrones estándar que esperan los lectores de pantalla, y anuncian la celda actual, su columna y si está seleccionada;
- cada acción se puede hacer con el teclado (consulta [Atajos de teclado](#shortcuts));
- los diálogos mantienen el teclado dentro de ellos hasta que se cierran;
- StatLab sigue el modo oscuro de tu sistema y los temas de alto contraste de Windows.

Si algo no te funciona, avísanos (consulta [Ayuda y comentarios](#feedback)).

## Lo que viene {#coming}

StatLab sigue un plan de construcción público. Las etiquetas de fase de los menús se refieren a él:

| Fase | Qué trae |
| --- | --- |
| P0 (ahora) | Hoja de trabajo, archivos, menús Datos y Calc (ordenar, filtrar, apilar, recodificar, calculadora), el motor de estadística en Python, uso sin conexión |
| P1 | Gráficas básicas, estadística descriptiva y pruebas de normalidad, gráficas de control (I-MR, Xbarra-R, Xbarra-S, P, NP, C, U) con las pruebas de causas especiales, capacidad del proceso, diagramas de Pareto y de causa y efecto, gráficas de corridas, distribuciones de probabilidad y el inicio del centro de aprendizaje |
| P2 | Pruebas de hipótesis, ANOVA, tablas y chi-cuadrada, pruebas no paramétricas y de equivalencia, potencia y tamaño de muestra |
| P3 | Análisis del sistema de medición: R&R, linealidad y sesgo, concordancia de atributos |
| P4 | El espacio de proyectos para DMAIC, causa dominante y 8D |
| P5 | Herramientas de causa dominante (búsqueda de componentes, comparaciones pareadas, B vs C, Precontrol y más), gráficas multi-vari, OEE |
| P6 | Regresión y el modelo lineal general |
| P7 | Diseño de experimentos y gráficas 3D |
| P8 | Gráficas de control y capacidad avanzadas, intervalos de tolerancia, muestreo de aceptación |
| P9 | Confiabilidad, series de tiempo y análisis multivariado |
| P10 | Asistente, generador de gráficas, gráficas avanzadas y modo planta |

Cada análisis mostrará el código en Python detrás de su resultado, y cada herramienta traerá una lección y un ejemplo resuelto.

## Solución de problemas {#troubleshooting}

**Mis números se volvieron texto.** Alguna celda de la columna contiene texto (por ejemplo `n/a`, `<0.5` o un error de captura). Presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd> de inmediato para deshacer, o corrige o borra las celdas de texto. Convertir una columna de texto de vuelta a números llega con el menú Datos más adelante en P0.

**Al importar, los puntos o comas decimales se leen mal.** En el diálogo de importación, cambia **Separador decimal** y revisa la vista previa. Al escribir, StatLab sigue la región de tu navegador (consulta [Idioma y formato de números](#language)).

**Las fechas tienen el día y el mes invertidos.** En el diálogo de importación, cambia **Fechas**. Al escribir, usa la forma año-mes-día (`2026-12-02`), que nunca es ambigua.

**Guardar descarga una copia cada vez.** Tu navegador no puede escribir sobre archivos. Usa Chrome o Edge para guardar sobre el mismo archivo, o quédate con la descarga más reciente.

**Mi hoja de trabajo desapareció.** La copia automática vive en un navegador de una computadora y se borra al limpiar los datos de navegación o al cerrar una ventana privada. Abre tu archivo `.statlab` más reciente con **Archivo › Abrir proyecto…**.

**Un archivo no se importa.** Revisa que sea CSV, de texto o `.xlsx` (no `.xls`), y que no esté abierto y bloqueado en otro programa.

## Acerca de StatLab {#about}

StatLab es software libre y de código abierto bajo la licencia MIT. Su código, plan de construcción y avance son públicos en [github.com/andres39-spec/Statlab](https://github.com/andres39-spec/Statlab).

El número de versión en la esquina inferior derecha de la pantalla identifica exactamente qué versión usas.

### Ayuda y comentarios {#feedback}

¿Encontraste un problema o tienes una idea? Abre un reporte en [github.com/andres39-spec/Statlab/issues](https://github.com/andres39-spec/Statlab/issues). Incluye tu navegador, qué hiciste, qué esperabas y el número de versión. Por favor no adjuntes datos confidenciales.
