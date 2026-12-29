## Bienvenido a StatLab {#welcome}

StatLab es una aplicación de estadística gratuita y de código abierto para ingenieros. Funciona en tu navegador web: no hay nada que instalar ni cuenta que crear. Está escrita en Rust de principio a fin, así que arranca rápido, funciona bien en teléfonos y sigue funcionando sin conexión después de la primera visita.

**Tus datos nunca salen de tu computadora.** Todo lo que escribes, pegas o importas se queda en este navegador, en esta computadora. StatLab nunca sube tus datos. Si puedes usar datos confidenciales lo siguen decidiendo las reglas de tu empresa.

Con StatLab puedes:

- capturar, pegar y editar datos en la hoja de trabajo; importar archivos CSV, de texto y de Excel y exportar a CSV y Excel; y guardar tu trabajo como archivo de proyecto de StatLab;
- ordenar, filtrar, apilar, recodificar y convertir tus datos con el menú **Datos**, y calcular columnas nuevas, crear datos con patrón o aleatorios y obtener respuestas rápidas en la supercalculadora con el menú **Calc**;
- capturar lecturas junto a la máquina con una gráfica de control en vivo y alarmas en la [captura en planta](#plant-floor);
- describir tus datos y probarlos con **Estadísticas › Estadística básica**: estadísticas descriptivas, resumen gráfico, pruebas de normalidad, pruebas de medias, proporciones, tasas de Poisson y varianzas, correlación, covarianza y pruebas de valores atípicos;
- comparar grupos con **Estadísticas › ANOVA** (ANOVA de un factor con las comparaciones de Tukey, Fisher, Dunnett, Hsu y Games-Howell, análisis de medias, la prueba de varianzas iguales, el modelo lineal general, los modelos de efectos mixtos, el MANOVA y las gráficas de efectos principales y de interacción), **Estadísticas › Tablas**, **Estadísticas › No paramétricas** y **Estadísticas › Pruebas de equivalencia**;
- planear un estudio con **Estadísticas › Potencia y tamaño de muestra**, y sacar conclusiones sin suponer una forma con **Estadísticas › Remuestreo**;
- revisar un sistema de medición con estudios R&R (cruzados, anidados o ampliados con más factores), de linealidad y sesgo, tipo 1, de atributos y de concordancia de atributos, el EMP de Wheeler y un estudio VDA 5 (**Estadísticas › Herramientas de calidad › Estudio del sistema de medición**);
- ajustar líneas y modelos con **Estadísticas › Regresión**: la gráfica de línea ajustada, la regresión con términos categóricos, la selección por pasos y los mejores subconjuntos, la regresión logística binaria, ordinal y nominal y la de Poisson, la regresión no lineal, la ortogonal y la de mínimos cuadrados parciales, la predicción y el optimizador de respuesta;
- diseñar y analizar experimentos con **Estadísticas › DOE**: diseños factoriales de dos niveles, de Plackett-Burman, factoriales generales, de superficie de respuesta, de mezclas, de Taguchi, de cribado definitivo, de parcelas divididas y óptimos, con gráficas de efectos y potencia para diseños;
- revisar si un proceso es estable con **Estadísticas › Gráficas de control**: las gráficas de Shewhart con las pruebas de causas especiales, y gráficas ponderadas en el tiempo, de Laney, Z-MR, de zonas, de eventos raros, multivariadas y de control de aceptación;
- medir qué tan bien cumple un proceso su especificación con **Estadísticas › Herramientas de calidad**: capacidad normal, no normal, no paramétrica, entre/dentro, por lotes, binomial, de Poisson y automatizada, la identificación de la distribución que se ajusta, las transformaciones de Box-Cox y de Johnson, intervalos de tolerancia, muestreo de aceptación y la calculadora de OEE, además de la gráfica de corridas, el diagrama de Pareto, el diagrama de causa y efecto y la revisión de resolución de datos;
- saber cuánto duran los productos con **Estadísticas › Confiabilidad/Supervivencia**: el análisis de distribución de vidas con unidades que siguen funcionando, las pruebas de vida aceleradas, la regresión con datos de vida, la regresión de Cox, el análisis probit, los sistemas reparables, los planes de prueba, el análisis de garantía y los estudios de estabilidad;
- encontrar la causa dominante de un problema con **Estadísticas › Herramientas de causa dominante**: búsqueda de componentes y de variables, la gráfica de concentración, la prueba de conteo de extremos de Tukey, la prueba B vs C, las comparaciones pareadas y la búsqueda de producto/proceso;
- llevar un proceso capaz con su especificación con **Estadísticas › Herramientas de causa dominante › Precontrol**;
- pronosticar una serie con **Estadísticas › Series de tiempo**: análisis de tendencia, descomposición, suavización exponencial, el método de Winters y ARIMA, con el mejor modelo encontrado por ti;
- encontrar lo que muchas mediciones tienen en común, o distinguir grupos, con **Estadísticas › Multivariado**: componentes principales, análisis factorial, discriminante, de conglomerados, de correspondencia y de ítems;
- dibujar histogramas, gráficas de caja y las demás gráficas del menú **Gráfica**, entre ellas las gráficas 3D;
- dejar que el menú **[Asistente](#assistant)** te haga unas cuantas preguntas de todos los días, elija el análisis y revise los datos que hay detrás con una boleta de revisión;
- leer cada resultado dos veces, **En palabras sencillas** y **Los detalles**, y ver el código de Python y de Rust detrás de él con **Mostrar código**;
- llevar un proyecto de mejora con el menú **Proyecto**: un [espacio de trabajo](#workspace) que sigue una hoja de ruta como DMAIC, con sus fases, revisiones de fase, herramientas como el acta del proyecto y el SIPOC, y los análisis de cada fase;
- juntar tus resultados en un reporte (PDF, página web o Markdown) con **Archivo › Reporte**, y guardar los análisis que hiciste como [receta](#recipes) para volver a ejecutarlos con datos nuevos, o pedirle a un asistente de IA que escriba una.

Todos los comandos de los menús funcionan; [Lo que viene](#coming) dice qué abarcan y qué sigue.

Para verlo todo en acción, abre [Ayuda › Ejemplos](#examples).

> **En una Mac**, presiona <kbd>⌘ Comando</kbd> donde esta guía dice <kbd>Ctrl</kbd>. En teclados en español, <kbd>Shift</kbd> también puede aparecer como <kbd>Mayús</kbd> o <kbd>⇧</kbd>.

## Ejemplos {#examples}

**Ayuda › Ejemplos** ofrece diez proyectos terminados que juntos usan todas las herramientas que StatLab tiene hoy:

- **Diámetros de ejes en un torno CNC:** estadística descriptiva, normalidad, pruebas de medias, gráficas de control para subgrupos y para individuos, una gráfica de corridas, la revisión de resolución de datos, estudios del sistema de medición (R&R, uno ampliado de tres micrómetros, gráfica de corridas del sistema de medición, tipo 1, linealidad y sesgo, de atributos, EMP y un presupuesto VDA 5), capacidad entre y dentro de subgrupos y más allá de la normal, la transformación de Box-Cox, una gráfica de control de aceptación y una búsqueda de la causa dominante (una gráfica de concordancia de mediciones, gráficas multi-vari y de variabilidad y un paralelogramo de tolerancia realista), y una regresión ortogonal de un calibrador contra el micrómetro, entre otros.
- **Defectos en una celda de moldeo por inyección:** gráficas de control de atributos y de Laney, gráficas de eventos raros, diagramas de Pareto, un diagrama de causa y efecto, pruebas de proporciones y de tasas de Poisson, tablas y pruebas de chi-cuadrada, concordancia de atributos, regresión logística binaria, ordinal y nominal y de Poisson, capacidad binomial y de Poisson, muestreo de aceptación y la OEE de una semana de turnos, entre otros.
- **Elegir proveedor de resina en el laboratorio:** gráficas de relaciones, una gráfica de coordenadas paralelas, una gráfica de probabilidad, ANOVA de un factor, análisis de medias, varianzas iguales, pruebas no paramétricas, regresión con selección por pasos y mejores subconjuntos, el optimizador de respuesta, una curva de secado, una sonda de infrarrojo cercano calibrada por mínimos cuadrados parciales, un diseño de mezclas, gráficas multivariadas y capacidad por lotes, entre otros.
- **Pesos de llenado en una llenadora de dos cabezales:** pruebas de medias y de varianzas, pruebas de valores atípicos, pruebas no paramétricas y de equivalencia, remuestreo, gráficas ponderadas en el tiempo, precontrol e intervalos de tolerancia, entre otros.
- **Ajustes de una soldadura por puntos:** gráficas de efectos principales y de interacción, un factorial de dos niveles y su respuesta binaria, un modelo lineal general, un diseño de superficie de respuesta con gráficas de contorno y 3D, un diseño de Taguchi, un diseño de cribado definitivo, uno de parcelas divididas, potencia para diseños, un modelo de efectos mixtos, un R&R anidado, una prueba de Friedman, un diseño cruzado 2×2 y una búsqueda de la causa dominante (comparaciones pareadas, búsqueda de producto/proceso, una prueba B vs C y una prueba de conteo de extremos), entre otros.
- **Bombas ruidosas, una búsqueda de la causa dominante:** una búsqueda de componentes en dos bombas, una búsqueda de variables de los ajustes del ensamble y una gráfica de concentración de dónde vienen las fugas del banco de pruebas.
- **Demanda y sabor en una tostaduría de café:** análisis de tendencia, descomposición, promedios móviles, suavización exponencial simple y doble, método de Winters, ARIMA y la prueba de Dickey-Fuller, autocorrelación, autocorrelación parcial y correlación cruzada de cinco años de ventas mensuales, un presupuesto de promoción y la temperatura de un tostador, y componentes principales, MANOVA, análisis factorial, discriminante y de correspondencia, conglomerados de observaciones y de variables y un análisis de ítems de un panel de cata, el laboratorio, las quejas y una encuesta de clientes.
- **Una película de óxido dispareja en obleas:** gráficas de oblea del espesor de una película, oblea por oblea y apiladas, un mapa de los dados que fallan y una gráfica de dispersión agrupada de un día del registro del horno.
- **¿Cuánto dura un controlador LED?** pruebas de vida de dos diseños de un controlador para alumbrado público, con controladores que seguían funcionando al terminar la prueba, qué falló en cada uno, una prueba en calor húmedo revisada solo de vez en cuando, una prueba sin una sola falla, una prueba en caliente llevada de vuelta a la calle, qué hace que los controladores fallen antes en servicio, una prueba de sobretensiones, las reparaciones de los gabinetes que los alimentan, cuántos controladores necesita la siguiente prueba, las devoluciones que faltan por llegar en garantía y la vida útil del gel sellador.
- **¿Qué piezas tendrán fuga?** 400 registros de una celda de fundición a presión: un árbol de decisión que encuentra qué ajustes y qué cavidades hacen que una carcasa tenga fuga, juzgado con carcasas que no había visto, uno de su porosidad juzgado con coladas nuevas completas, una comparación con un bosque, la potenciación del gradiente y regresiones que muestra si algo supera al árbol, y predicciones para ajustes que la planta aún no ha corrido.

Cada uno cuenta una historia de planta. Entre los resultados, unas notas explican cada análisis (por qué se hizo, qué muestra su resultado y qué decide el equipo), y la última nota resume los hallazgos y las acciones.

- **Abrir en StatLab** abre el proyecto con su hoja de trabajo y sus resultados, como si tú lo hubieras hecho: léelo desde el principio, abre **Mostrar código** bajo cualquier resultado, cambia un valor y mira cómo los resultados vuelven a correr, o agrega tus propios análisis. Si tienes trabajo sin guardar, StatLab primero pregunta si quieres guardarlo. Para conservar tus cambios, guarda el proyecto con un nombre tuyo.
- **Reporte (PDF)** descarga el reporte del proyecto, y **Reporte (página web)** lo abre en una pestaña nueva.

Los ejemplos se descargan de statlab.cc, así que necesitan conexión a internet; no se envía nada tuyo. Conforme lleguen herramientas nuevas, los ejemplos crecerán para mostrarlas.

## Simuladores {#simulators}

**Ayuda › Simuladores** abre un panel junto a tu hoja de trabajo con tres procesos para practicar. Cada uno esconde algo, escribe lecturas reales en la hoja conforme las tomas y te dice la verdad cuando la pides. Analizas las lecturas con los mismos comandos que usas con tus propios datos.

- **Línea de maquinado.** Un torno hace un eje por minuto durante dos turnos, y algo puede cambiar en el camino: un inserto se despostilla, una herramienta se desgasta, un lote nuevo de material se dispersa más. Elige un nivel, cuántos ejes lleva cada muestra y cada cuánto. **Siguiente muestra** y **Siguientes 5 muestras** las toman, **Parar y buscar una causa** cuesta 15 minutos, y puedes mover el ajuste tú o hacer que se corrija después de cada muestra, para ver qué causa eso. Grafica las muestras con una gráfica Xbarra-R: sigue a cada muestra nueva.
- **Instrumento de medición.** Pernos, personas y un instrumento que puede ser bueno, regular o malo. Elige un estudio R&R, con cuántos pernos, personas y repeticiones, o pernos patrón de tamaño conocido, y presiona **Medir**. Haz el estudio, decide qué harías y compara tu respuesta con la verdad.
- **Catapulta.** Seis ajustes, una pelota y un blanco. **Disparar una vez** hace un tiro libre. En **Disparar un diseño**, elige las columnas que tienen los ajustes de un diseño hecho con Estadísticas › DOE (las columnas con el nombre de los ajustes se eligen solas) y dispara sus corridas de una en una o todas juntas: las distancias entran en una columna nueva junto a ellas. Analízalo, encuentra los ajustes que llegan al blanco y presiona **Disparar 5 al blanco**.

**El número de proceso** decide todo lo que está escondido, así que el mismo número da a todos el mismo proceso: compártelo con un grupo, o córrelo dos veces y actúa distinto. **Terminar y mostrar la verdad** cierra la corrida y la cuenta dos veces, en palabras sencillas y en detalle, con tus propios números. **Otra corrida** empieza una nueva.

Cada botón que escribe lecturas es un paso que puedes deshacer. Tu navegador guarda cada simulador donde lo dejaste, solo en esta computadora; tu proyecto guarda las lecturas, no el simulador. Cada uno tiene un ejercicio guiado en Aprende: la [línea de maquinado](https://statlab.cc/es/aprende/simulador-linea-de-maquinado/), el [instrumento de medición](https://statlab.cc/es/aprende/simulador-instrumento-de-medicion/) y la [catapulta](https://statlab.cc/es/aprende/simulador-catapulta/).

## La pantalla {#screen}

Cada visita empieza con una página de bienvenida que dice qué es StatLab y enlaza a sus lecciones. Elige **OK**, siempre a la vista en la parte de abajo, y empieza a trabajar. Para entrar directo de ahí en adelante, desmarca antes **Mostrar esta página cada vez**; en [Preferencias](#preferences) puedes volver a mostrarla.

De arriba abajo:

1. **La barra superior.** El logotipo de StatLab y los menús: **Archivo**, **Datos**, **Calc**, **Estadísticas**, **Gráfica** y **Ayuda**. A la derecha, el nombre del proyecto abierto (si guardaste o abriste uno) y el selector de idioma.
2. **Resultados.** Un registro de tu trabajo: el resultado de cada análisis, tus [notas](#notes) y lo que hiciste con los datos. **Agregar nota** escribe un comentario en él; la **×** de cada elemento lo quita, y **Limpiar** quita todo (**Deshacer** lo devuelve). Con **Autoactualizar** activado, los resultados se vuelven a calcular solos cuando cambian sus datos (consulta [Resultados que siguen a sus datos](#live-results)). Los resultados se guardan con el proyecto. Siguen el idioma de la interfaz: si cambias de idioma, todo el registro cambia también, incluido el motivo por el que un análisis no se pudo hacer.
3. **Hoja de trabajo.** Tus datos, en columnas C1, C2, C3… como en una hoja de cálculo. Los avisos sobre tus datos (por ejemplo, una columna que cambió de tipo) aparecen al final de su barra de título, a la derecha.
4. **La barra inferior.** Un recordatorio de que tus datos se quedan en esta computadora, y el número de versión que usas (por ejemplo *Versión 6d7a121*), con **Buscar actualizaciones** al lado (consulta [Actualizaciones](#updates)). Incluye el número de versión cuando reportes un problema.

Un resultado nuevo se muestra desde su inicio: desplázate hacia abajo para ver el resto. Arrastra la barra que está entre **Resultados** y **Hoja de trabajo** para dar más espacio a cualquiera de los dos, o llega a ella con Tab y pulsa las flechas arriba y abajo; Inicio y Fin la llevan a sus extremos, y un doble clic (o Enter) la devuelve a su lugar. Este navegador recuerda dónde la dejaste. En un teléfono los dos van uno encima del otro y la página se desplaza, así que no hay barra.

Cuando la [supercalculadora](#super-calculator) o los [simuladores](#simulators) están abiertos, quedan a la derecha de Resultados y de la hoja de trabajo (arriba de ellas en un teléfono), uno de los dos a la vez.

En una ventana de menos de unos 1360 píxeles de ancho (1100 en inglés, cuyas palabras son más cortas) o de menos de 760 de alto, los submenús de un menú se abren dentro de él, con sangría, en lugar de a su lado, y un menú largo se desplaza, para que ningún comando quede fuera de la pantalla.

En un cuadro de diálogo, un campo que hay que llenar dice **(obligatorio)** después de su nombre, y uno que puedes dejar vacío dice (opcional); donde basta uno de varios, como cualquiera de los límites de especificación, lo dice la nota bajo ellos. Mientras falte algo, o haya que corregir un campo en rojo, **Aceptar** espera y el cuadro lo dice a su lado.

Cuando pulsas **Aceptar** en un cuadro de diálogo y su configuración no se puede usar con tus datos (por ejemplo, una columna de grupos con tres grupos cuando una t de 2 muestras necesita dos), el cuadro sigue abierto y dice por qué en rojo encima de sus botones, para que cambies lo que pide y lo intentes de nuevo.

### Idioma y formato de números {#language}

Elige **English** o **Español** en la esquina superior derecha. StatLab recuerda tu elección.

La forma de escribir números y fechas sigue el **idioma y la región de tu navegador**, no el idioma de la interfaz. Un ingeniero en España puede usar la interfaz en inglés y aun así escribir `10,25`:

| Región del navegador | Número decimal | Fecha |
| --- | --- | --- |
| México, Latinoamérica, EE. UU., Reino Unido | `10.25` | México y Reino Unido: `02/12/2026` es el 2 de diciembre. EE. UU.: `12/02/2026` es el 2 de diciembre |
| España, casi toda Europa | `10,25` | `02/12/2026` es el 2 de diciembre |

Para cambiarlo, elige el separador decimal y el orden de las fechas en [**Archivo › Preferencias…**](#preferences), o elige tu idioma y región preferidos en la configuración del navegador (por ejemplo *Español (México)* o *Español (España)*) y vuelve a cargar StatLab.

### Modo oscuro {#dark-mode}

StatLab sigue la configuración de modo claro u oscuro de tu computadora, salvo que elijas uno en [Preferencias](#preferences). También funciona con los temas de alto contraste de Windows.

### Preferencias {#preferences}

**Archivo › Preferencias…** reúne cómo te gusta que trabaje StatLab en este navegador:

- **Idioma y apariencia:** el idioma de la interfaz, el tema (como el sistema, claro u oscuro) y el tamaño del texto (100, 115 o 130%, en toda la app), y si la página de bienvenida se muestra cada vez que se abre StatLab.
- **Números y fechas:** el separador decimal y el orden de las fechas, cuando quieras otros que los de tu navegador.
- **Lo que ofrecen los diálogos:** si cada diálogo [recuerda sus últimos ajustes](#remember), el nivel de confianza con que empiezan y las [pruebas de causas especiales](#special-causes) marcadas en una gráfica de control nueva.
- **Reportes y notas:** el tamaño del papel de los reportes cuyo proyecto no elige el suyo, y tu nombre, que firma notas y resultados.

**Guardar** los aplica al instante, sin volver a cargar la página. Una preferencia solo cambia lo que un diálogo ofrece primero: un resultado, una receta o un proyecto que abras conserva los ajustes que tiene. **Restablecer** vuelve a lo que StatLab trae de inicio, salvo el idioma y tu nombre.

Las preferencias se quedan en este navegador y nunca forman parte del archivo del proyecto, así que cada computadora tiene las suyas.

## La hoja de trabajo {#worksheet}

La hoja de trabajo guarda tus datos en columnas. Cada columna tiene:

- una **etiqueta**: C1, C2, C3… Termina en **-T** si es una columna de texto (C2-T) o en **-D** si es de fechas (C3-D); las columnas numéricas no tienen terminación;
- un **nombre** en la fila justo debajo de las etiquetas, como *Diámetro* o *Línea*. Los nombres son opcionales, pero hacen los resultados más fáciles de leer.

Las filas están numeradas a la izquierda. La hoja crece hasta donde lleguen tus datos; cientos de miles de filas no son problema.

### Capturar datos {#entering}

1. Haz clic en una celda (o llega a ella con las flechas).
2. Escribe el valor. Lo que escribes reemplaza lo que había en la celda. También sirven los caracteres que se escriben con <kbd>AltGr</kbd>, como la @ en un teclado español.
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

Una columna termina en su último valor. Las celdas vacías debajo no forman parte de ella, así que no se cuentan en ningún lado. Para indicar que faltan las últimas filas de una columna, por ejemplo las piezas que no pudiste medir, escribe `*` en ellas: entonces cuentan como valores faltantes (N\*) y la columna las muestra como `*`. Al borrar las últimas celdas de una columna, esta vuelve a acortarse.

**Cuando una columna cambia de tipo.** Si escribes texto en una columna numérica o de fechas (por ejemplo `n/a`), toda la columna pasa a ser de texto y un aviso lo indica sobre la hoja. Presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd> para deshacerlo, o regrésala después con [Datos › Cambiar tipo de datos](#change-type). Los números escritos en una columna de texto se quedan como texto. Si borras todas las celdas de una columna, vuelve a tomar su tipo del siguiente valor que escribas.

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
- <kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace el último cambio, hasta 100 pasos atrás: capturas, pegados, borrados, importaciones, abrir un proyecto, empezar una hoja nueva y cada comando de Datos y Calc.
- <kbd>Ctrl</kbd>+<kbd>Y</kbd> (o <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd>) lo rehace.

Los dos funcionan justo después de un comando de menú, sin volver a hacer clic en la hoja. En un cuadro de texto, como la fórmula de la calculadora, deshacen lo que escribiste.

## Guardar tu trabajo {#saving}

StatLab conserva tu trabajo de dos formas.

### Guardado automático en este navegador {#autosave}

Cada cambio se guarda automáticamente en este navegador, en esta computadora, así que cerrar la pestaña o el navegador no pierde nada: la hoja, los resultados y los datos del proyecto estarán ahí la próxima vez que abras StatLab.

Esta copia **no es un respaldo**:

- vive solo en este navegador de esta computadora (no se comparte con otros navegadores ni computadoras);
- se borra si limpias el historial o los datos de sitios del navegador;
- una ventana privada o de incógnito la olvida al cerrarse.

Para conservar tu trabajo de forma segura, guárdalo como archivo de proyecto.

### Archivos de proyecto (.statlab) {#projects}

Un archivo de proyecto guarda todo en un solo archivo que guardas donde quieras (tus documentos, una unidad de red, una memoria USB, el correo):

- la hoja de trabajo: datos, nombres y tipos de columna;
- los resultados: cada análisis con su resultado y su código, tus notas y lo que se hizo con los datos (los avisos de abrir, guardar y exportar no se guardan);
- los [datos del proyecto](#project-details): título, descripción y quién lo guardó por última vez;
- la configuración del reporte.

- **Guardar:** **Archivo › Guardar proyecto** o <kbd>Ctrl</kbd>+<kbd>S</kbd>. La primera vez, elige dónde guardarlo.
- **Guardar una copia con otro nombre:** **Archivo › Guardar proyecto como…** o <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>.
- **Abrir:** **Archivo › Abrir proyecto…** o <kbd>Ctrl</kbd>+<kbd>O</kbd>. También puedes arrastrar un archivo `.statlab` a la hoja de trabajo. Abrir reemplaza la hoja, los resultados y los datos del proyecto. Si tienes trabajo sin guardar, StatLab primero pregunta si quieres guardarlo; después de abrir, <kbd>Ctrl</kbd>+<kbd>Z</kbd> todavía recupera la hoja anterior.

Los archivos guardados con versiones anteriores de StatLab se abren igual que antes, con los resultados vacíos.

El nombre del proyecto aparece en la esquina superior derecha y en la pestaña del navegador. Un punto (**•**) junto a él significa que hay cambios que aún no guardas.

**Cómo funciona Guardar depende de tu navegador:**

| Navegador | Qué hace Guardar |
| --- | --- |
| Chrome, Edge | Escribe sobre el mismo archivo cada vez, después de que lo eliges una vez. |
| Firefox, Safari y otros | Descarga una copia nueva a tu carpeta de Descargas cada vez. Se quitan los acentos del nombre del archivo (*Sin título* queda como *Sin titulo*) para que todos los navegadores conserven el nombre y la extensión. |

### Compartir un proyecto con un compañero {#sharing}

Un archivo de proyecto se abre igual en cualquier computadora con navegador, así que es la forma de compartir tu trabajo: tu compañero ve los mismos datos, resultados, notas e historial, agrega lo suyo y te devuelve el archivo.

1. Elige **Archivo › Descargar una copia para compartir**. El proyecto se descarga como archivo `.statlab`, sin cambiar dónde escribe **Guardar**.
2. Envía el archivo por correo, chat o una carpeta compartida.
3. Tu compañero abre [statlab.cc](https://statlab.cc), elige **Archivo › Abrir proyecto…** y escoge el archivo. Sin instalar nada y sin cuenta.
4. Revisa, hace más análisis, agrega notas y lo guarda (**Archivo › Guardar proyecto**). Luego te devuelve el archivo.
5. Abres el archivo que te envió: sus resultados y notas aparecen al final de los resultados, firmados con su nombre.

Los resultados y las notas muestran quién los agregó y cuándo, una vez que cada quien escribe su nombre en **Archivo › Datos del proyecto…** (se guarda en tu navegador y va en los archivos que guardas). Abrir un proyecto reemplaza lo que tienes abierto, así que guarda antes tu propia copia si quieres comparar.

El archivo contiene tus datos tal cual, como los scripts de Mostrar código: compártelo solo con personas que puedan ver esos datos.

### Notas {#notes}

**Agregar nota**, arriba de los resultados, escribe un comentario donde vas en el registro: lo que revisaste, lo que decidiste, una pregunta para un compañero. <kbd>Ctrl</kbd>+<kbd>Enter</kbd> (<kbd>⌘</kbd>+<kbd>Return</kbd> en Mac) la guarda y <kbd>Esc</kbd> la cancela. **Editar**, debajo de una nota, la cambia; la nota dice entonces *editada*. Las notas se guardan con el proyecto y van en el reporte.

### Datos del proyecto {#project-details}

**Archivo › Datos del proyecto…** contiene:

- El **título del proyecto**, que encabeza el reporte, y una **descripción**: el problema, la meta o lo que un compañero deba saber primero. Ambos se guardan con el proyecto.
- **Tu nombre**, que firma los resultados y notas que agregas y los proyectos que guardas. Se guarda en este navegador, no en el proyecto, hasta que guardas un archivo.

### Empezar de nuevo {#new}

**Archivo › Proyecto nuevo** empieza con la hoja de trabajo y los resultados vacíos, después de preguntar si quieres guardar el trabajo sin guardar. Presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd> para recuperar la hoja anterior.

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
| **Separador decimal** | Punto (`1.5`) o coma (`1,5`). Cuando todos los números del archivo tienen tres dígitos después del separador (`25.012`, `1,234`), los números solos no lo dicen: entonces un archivo separado por comas usa el punto, uno separado por punto y coma la coma, y con tabuladores o barras StatLab sigue el idioma de esta computadora y lo avisa arriba de la vista previa, porque una opción equivocada lee cada número mil veces mal. |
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
- **Valores faltantes escritos con palabras.** En una columna de números o fechas, `NA`, `N/A`, `#N/A`, `NaN`, `NULL` y un `-` solo se leen como valores faltantes. En una columna con otro texto se quedan como están.
- **Números guardados como texto.** Un número que Excel guarda como texto entre números reales (el triángulo verde) se lee como número. Una columna entera de ellos, o códigos como `0012`, `+5` o `1e5`, siguen siendo texto.
- **Las hojas de gráfico** de un libro se omiten; solo se listan las hojas de cálculo.

## Exportar datos {#exporting}

**Archivo › Exportar datos** guarda la hoja de trabajo como:

- **Archivo CSV:** se puede leer en Excel y cualquier otro programa. StatLab lo escribe como lo espera Excel en tu región: comas y punto decimal donde se escribe `1.5`, punto y coma y coma decimal donde se escribe `1,5`. Las fechas se escriben como `2026-12-02`, que todos los programas leen igual. Los valores faltantes quedan vacíos.
- **Libro de Excel (.xlsx):** una hoja llamada *Data*, con los nombres de columna en negritas en una primera fila fija, y números y fechas reales.

La primera fila lleva los nombres de columna (o la etiqueta, como C3, si una columna no tiene nombre). El archivo se llama como el proyecto, o *Sin título*. Exportar guarda una copia: no cambia tu proyecto.

## Reportes {#report}

**Archivo › Reporte…** redacta el proyecto para quien lo va a leer: el título y la descripción de Datos del proyecto, los datos y cada resultado con su tabla, su gráfica de resumen y su explicación, en el orden del panel Resultados. El cuadro lista lo que puede llevar el reporte, cada cosa con su casilla, y junto a la lista muestra el reporte como se va a imprimir.

- **Portada:** el título, la descripción, quién preparó el trabajo (los nombres que firmaron resultados y notas, y el tuyo), la fecha y el nombre del archivo de proyecto.
- **Datos:** la hoja de trabajo como tabla, a lo más sus primeras 500 filas. Empieza sin marcar cuando la hoja tiene más de 1,000 celdas.
- **Cada análisis,** con casillas para su tabla, su gráfica, **En palabras sencillas**, **Los detalles** y el código de Python (sin marcar al principio). Desmarca cualquiera de las dos explicaciones para dejarla fuera. Los análisis que fallaron o que siguen corriendo no aparecen.
- **Las notas** empiezan marcadas; **los mensajes**, como las importaciones, empiezan sin marcar.

Los botones pequeños junto a cada elemento descargan solo esa parte: los datos o una tabla en **CSV** o **Excel**, una gráfica en **SVG** (nítida a cualquier tamaño) o **PNG** (para presentaciones), y el código como script **.py** o como notebook **.ipynb**.

Los botones de abajo descargan el reporte completo:

- **Imprimir…** abre el cuadro de impresión del navegador, con páginas numeradas; la mayoría de los navegadores también pueden guardar un PDF desde ahí.
- **PDF** tiene páginas numeradas, marcadores para cada sección y enlaces que funcionan. Usa fuentes que tiene cualquier lector de PDF, que cubren el español, el inglés y los demás idiomas de Europa occidental; las letras de otros alfabetos aparecen como `?`, así que para esos usa la página web.
- **Página web (HTML)** es un solo archivo que se abre en cualquier navegador.
- **Markdown** es texto simple con tablas, para wikis y apps de notas, con las gráficas dentro del archivo.
- **Todo (ZIP)** trae el reporte en los tres formatos, cada gráfica en SVG y PNG, cada tabla en CSV, cada script como archivo `.py`, todos los scripts juntos en un notebook (`code/notebook.ipynb`), todos los datos en CSV y el archivo de proyecto.

El tamaño de papel sigue la región de tu navegador (Carta en América y Filipinas, A4 en el resto) a menos que elijas uno. Tus elecciones se guardan con el proyecto, así que un compañero que lo abra verá el mismo reporte; **Volver a lo predeterminado** las borra. Los reportes se hacen en tu navegador: no se sube nada.

## Recetas {#recipes}

Una receta es una lista de comandos de StatLab con sus opciones, con las columnas por nombre. Guardada a partir de tus resultados, no lleva valores de la hoja, así que puedes repetir los mismos análisis con los datos de la próxima semana o compartirlos con un compañero. Una receta también puede llevar un proyecto completo: sus datos, su título y descripción, y notas entre los análisis. Así es como un asistente de IA te entrega un proyecto terminado (ver [StatLab para asistentes de IA](#ai-assistants)). Las recetas ejecutan los comandos de **Estadísticas** y **Gráfica**, y los de **Datos** y **Calc** que les preparan los datos: ordenar, subconjunto, apilar, desapilar, recodificar, cambiar el tipo de datos, extraer de fechas, la calculadora, datos con patrón y aleatorios, y distribuciones de probabilidad.

### Guardar una receta {#save-recipe}

**Archivo › Guardar receta…** lista los resultados del panel Resultados, todos marcados. Desmarca los que no quieras, ponle nombre a la receta (al principio, el del proyecto) y revisa la vista previa, que muestra el archivo tal como se guardará. **Guardar** escribe `nombre.recipe.json` (en Chrome y Edge eliges dónde; los demás navegadores lo descargan) y **Copiar** pone el texto en el portapapeles. Cada resultado entra con todas las opciones con que se ejecutó, así que la receta da el mismo resultado con los mismos datos. Los resultados hechos antes de que StatLab guardara sus opciones no pueden ir en una receta y no aparecen. Lleva solo los análisis; para guardar también lo que hiciste con los datos, usa el [historial de comandos](#history).

### Ejecutar una receta {#run-recipe}

**Archivo › Ejecutar receta…** acepta una receta pegada en su cuadro, la respuesta completa de un asistente de IA (StatLab lee el primer bloque JSON que tenga) o un archivo con **Abrir un archivo de receta…**. **Archivo › Abrir proyecto…** también abre un archivo de receta (`.json`) directo en Ejecutar receta, igual que soltarlo sobre StatLab, o un archivo de texto con la respuesta de un asistente. Antes de ejecutar nada, StatLab revisa cada paso con la hoja tal como está y lista los pasos:

- **✓** el paso está listo; debajo aparecen las columnas que leerá.
- **✕** el paso no se puede ejecutar, con cada razón: una columna que la hoja no tiene, una opción que falta, está mal escrita o fuera de rango, opciones que el cuadro de diálogo no aceptaría (como subgrupos de 1 en una gráfica Xbarra-R) o un comando planeado para una fase posterior.
- **✎** una nota, que pasa tal cual al panel Resultados.

El botón dice qué se ejecutará, como **Ejecutar 3 pasos** o **Ejecutar 2 de 3 pasos**. Cada paso agrega un resultado o una nota al panel Resultados, o cambia la hoja, igual que su cuadro de diálogo; un paso que cambia la hoja se puede deshacer, y los pasos siguientes se revisan con la hoja como él la deja. Un mensaje dice qué receta se ejecutó y cuántos de sus pasos. Los resultados muestran su código, entran en los reportes y siguen a sus datos como cualquier otro. Si el proyecto todavía no tiene título, toma el nombre y la descripción de la receta.

Una receta que trae sus propios datos empieza un proyecto nuevo. Ejecutar receta muestra entonces una sección **Datos** con cada columna, su tipo y el número de filas, y los pasos se revisan con esos datos, no con tu hoja. Si los datos tienen un problema, como texto en una columna numérica o dos columnas con el mismo nombre, StatLab señala cada uno por columna y fila, y no se ejecuta nada hasta que quien escribió la receta lo corrija. **Empezar el proyecto** pregunta si quieres guardar tu trabajo actual (como Archivo › Abrir proyecto…), luego pone los datos en la hoja, toma el nombre y la descripción de la receta como detalles del proyecto, y agrega sus notas y resultados en orden, listos para **Archivo › Reporte…**.

Las columnas se buscan por nombre, sin importar mayúsculas; una columna sin nombre es `C1`, `C2`, etc., según su lugar. Una opción que el paso omite toma el valor con que empieza su cuadro de diálogo. El [artículo de Aprende sobre recetas](https://statlab.cc/es/aprende/recetas/) muestra el formato del archivo.

### Historial de comandos y guiones guardados {#history}

**Archivo › Historial de comandos…** lista, en orden, lo que ejecutaste desde que abriste este proyecto: cada comando de **Datos**, **Calc**, **Estadísticas** y **Gráfica** con lo que hizo o las columnas que leyó. Marca los que quieras (**Marcar todos** y **No marcar ninguno** ayudan) y luego:

- **Vuelve a ejecutarlos** en la hoja como está ahora, en el mismo orden. Si un comando ya no se puede ejecutar (falta una columna que nombra, por ejemplo), StatLab abre [Ejecutar receta](#run-recipe) con la lista, que dice por qué.
- **Guardar como receta…** los escribe como un archivo de receta: un guion que repite todo el trabajo, desde ordenar y calcular columnas hasta las gráficas, con los datos de la próxima semana. Ponle nombre antes.
- **Copiar** pone la misma receta en el portapapeles.

Un comando que deshiciste lleva la marca **deshecho** y empieza sin marcar, igual que los ajustes anteriores de un resultado que [editaste](#remember). Un guion no incluye lo que escribiste, pegaste o importaste, las filas y columnas que insertaste o eliminaste a mano, ni las hojas de corridas de experimentos y estudios del instrumento: la lista lo dice donde ocurrió. Si un comando posterior necesita esas columnas, la hoja debe tenerlas antes de que ejecutes el guion.

El historial es de esta sesión: abrir o empezar un proyecto comienza otro. Para conservar el trabajo, guárdalo como receta. Una receta con comandos de Datos o Calc se escribe como versión 3, que un StatLab anterior rechaza en lugar de ejecutarla a medias; una que solo tiene análisis sigue siendo versión 2.

### StatLab para asistentes de IA {#ai-assistants}

Con un asistente de IA no necesitas saber usar StatLab para tener un proyecto terminado. **Asistente › ¿No sabes por dónde empezar?** descarga un archivo Markdown para el asistente; cualquiera también puede descargarlo del sitio, sin abrir StatLab, en [statlab.cc/ai/statlab-para-asistentes-de-ia.md](https://statlab.cc/ai/statlab-para-asistentes-de-ia.md) ([en inglés](https://statlab.cc/ai/statlab-for-ai-assistants.md)).

1. Dale el archivo a tu asistente (adjúntalo en un chat o agrégalo a un proyecto) y dile qué quieres averiguar, como "¿El torno 3 es capaz de mantener 25.00 ± 0.05 mm?".
2. El asistente te entrevista, como le indica el archivo: tu pregunta, los datos que necesita (límites de especificación, cómo se tomaron las muestras) y luego tus datos, que pegas de una hoja de cálculo, adjuntas o escribes. Te confirma lo que leyó, pregunta por todo lo raro y propone un plan.
3. Escribe un proyecto: tus datos, un título y una descripción, notas que cuentan la historia y los análisis en orden. Te lo da como un archivo `.json` o como un bloque de texto.
4. Abre el archivo con **Archivo › Abrir proyecto…** (o suéltalo sobre StatLab), o pega la respuesta en **Archivo › Ejecutar receta…**. Revisa la lista y haz clic en **Empezar el proyecto**: se ejecuta cada análisis y el proyecto queda listo para **Archivo › Reporte…**. Si StatLab señala un problema, devuélvele el mensaje al asistente.

**Qué asistente usar.** Cinco asistentes lo hacen bien, cada uno en su modo de razonamiento: tarda un poco más, pero sigue las reglas del archivo y copia tus datos sin errores. Un modo rápido o "instantáneo" puede saltarse pasos u omitir valores.

| Asistente | Como mínimo | Esfuerzo |
| --- | --- | --- |
| ChatGPT | El modelo Thinking, en un plan de pago (la opción Pensar del plan gratuito basta para un proyecto pequeño) | Medio; Alto para muchos datos |
| Claude | Sonnet u Opus (no Haiku), con el razonamiento extendido activado | Activado; más para muchos datos |
| Gemini | Pro, o Flash con Thinking (no Rápido ni Flash-Lite) | Medio; Alto para muchos datos |
| Grok | Su modo de razonamiento, Think o Expert (no Fast) | Think; Expert para muchos datos |
| DeepSeek | Con DeepThink activado | Activado |

"Muchos datos" quiere decir más de unos 500 valores o más de cinco análisis. Los nombres de los modelos cambian seguido; elige el modelo más nuevo del nivel de la tabla. Con más datos de los que un asistente puede copiar sin errores, te pide importar el archivo a StatLab tú mismo y escribe los análisis para él.

No necesitas saber estadística: describe con tus palabras lo que está fallando ("subió el desperdicio en la línea 2", "el cliente dice que nuestras piezas salen grandes"). El archivo parte de unos 40 problemas comunes en planta y en la oficina, del desperdicio y las quejas a las dimensiones que se corren, el tiempo muerto y las entregas tarde, con las preguntas que hay que hacer sobre cada uno y los análisis que lo responden, para que el asistente elija los adecuados por ti y te explique cada uno con palabras sencillas.

El archivo tiene cada comando que StatLab puede ejecutar, con cada opción, sus valores y su valor predeterminado y las reglas entre opciones, qué pregunta responde cada comando, el formato del proyecto con un ejemplo completo y los comandos que todavía no existen, para que el asistente nunca invente uno. Le indica al asistente que nunca dé resultados: todos los números salen del código probado de StatLab. Si le pegas los resultados, te ayuda a interpretarlos y puede escribir una nota final con las conclusiones.

Hecho desde la app, el archivo también lista los nombres, tipos y conteos de las columnas de tu hoja, para que el asistente pueda escribir una receta para datos que ya tienes. Marca **Agregar las estadísticas de resumen de cada columna** para incluir la media, la desviación estándar, el mínimo y el máximo de cada columna (valores distintos para texto, primera y última fecha para fechas); si no, el archivo no lleva valores de tus datos.

Los datos que le das a un asistente de IA van a la empresa que lo opera, así que si puedes compartirlos, o aunque sea los nombres de las columnas, depende de las reglas de tu organización. StatLab no sube nada.

### La línea de comandos {#command-line}

Para ejecutar una receta sin abrir la app, por ejemplo con cada archivo nuevo que escribe un banco de pruebas, usa la línea de comandos de StatLab. Necesita [Node.js](https://nodejs.org/) 22 o posterior; npm, que viene con Node.js, la obtiene de statlab.cc:

```
npx -y https://statlab.cc/cli/statlab-2.8.0.tgz run semanal.recipe.json lote-12.csv -o lote-12.pdf
```

O instálala una vez con `npm install -g https://statlab.cc/cli/statlab.tgz` y escribe `statlab` (vuelve a instalarla para actualizarla).

Sin Node.js, descarga el programa para Windows, macOS (Apple silicon o Intel) o Linux de [las versiones de StatLab en GitHub](https://github.com/andres39-spec/Statlab/releases/latest), cada uno con un archivo `.sha256` para revisarlo, cámbiale el nombre a `statlab` (`statlab.exe` en Windows) y úsalo igual, `statlab mcp` incluido. En macOS y Linux, primero hazlo ejecutable con `chmod +x statlab`; los programas no están firmados, así que macOS pide permitirlo en **Ajustes del Sistema › Privacidad y seguridad** la primera vez. Los programas para Linux necesitan glibc 2.34 o posterior (Ubuntu 22.04, Debian 12, RHEL 9 y posteriores); en sistemas más antiguos usa npx.

- `statlab run <receta> [datos]` revisa cada paso como lo hace **Archivo › Ejecutar receta…** y, cuando todos están listos, los ejecuta y escribe los archivos que indiques con `-o`: el reporte (`.pdf`, `.html` o `.md`), el reporte con sus gráficas, tablas, código y datos en un ZIP (`.zip`), el proyecto (`.statlab`) o el código como cuaderno (`.ipynb`). Sin `-o` escribe un PDF con el nombre del archivo de datos. Una receta que trae sus propios datos, como un proyecto que escribió un asistente de IA, se ejecuta sin archivo de datos; su nombre y su descripción pasan a ser el título y la descripción del reporte.
- `statlab check <receta> [datos]` lista los pasos con ✓ o ✕ y las razones, y no ejecuta nada.
- `statlab ai-file [datos]` escribe el archivo para asistentes de IA con los nombres de columna de los datos; `--statistics` agrega las estadísticas de resumen de cada columna.
- `statlab mcp` ofrece las herramientas de StatLab a una app de IA de tu computadora (ver [Conectar una app de IA](#mcp)).

Los datos pueden ser un archivo CSV o de texto (el delimitador, el separador decimal, las fechas y los nombres de columna se detectan como en **Archivo › Importar datos…**), un libro de Excel (`--sheet` elige la hoja) o un proyecto `.statlab`, a cuyos resultados se agrega la ejecución. `--lang es` y `--locale es-MX` fijan el idioma y los formatos de número, que si no siguen los de la computadora; `--title` le da nombre al reporte. El estado de salida es 0 cuando todos los pasos se ejecutaron, 1 cuando un paso no estaba listo o un análisis falló, y 2 para cualquier otro problema, para que un script lo distinga. `statlab help --lang es` lista todas las opciones.

Los datos se quedan en tu computadora y no se descarga nada más: el paquete trae el código propio de StatLab en Rust, los mismos análisis, reportes y revisiones de recetas que la aplicación, compilado a WebAssembly, así que no necesita Python ni conexión a internet para funcionar.

### Conectar una app de IA (MCP) {#mcp}

Las apps de IA compatibles con el Model Context Protocol (MCP), como Claude, Codex y otras, pueden ejecutar StatLab en tu computadora por sí mismas: revisan y ejecutan el proyecto, escriben el reporte y el archivo `.statlab`, y leen el reporte para explicártelo. `statlab mcp` es esa conexión; la app la inicia cuando la necesita, y requiere Node.js 22 o posterior, igual que la línea de comandos, o en su lugar el programa de GitHub.

En Claude Code, lo más fácil es el plugin de StatLab. Escribe estos dos comandos en una terminal (o, dentro de Claude Code, lo mismo con `/plugin` en lugar de `claude plugin`):

```
claude plugin marketplace add andres39-spec/Statlab
claude plugin install statlab@statlab
```

Los plugins de este repositorio no se actualizan solos a menos que lo actives en `/plugin` › Marketplaces; para actualizar a mano, ejecuta `claude plugin marketplace update statlab` y luego `claude plugin update statlab@statlab`. Para reportes en español, pídeselo a Claude: cada herramienta acepta el idioma.

En otras apps, agrega el servidor tú mismo:

```
claude mcp add statlab -- npx -y https://statlab.cc/cli/statlab-2.8.0.tgz mcp --lang es
codex mcp add statlab -- npx -y https://statlab.cc/cli/statlab-2.8.0.tgz mcp --lang es
```

Otras apps aceptan el mismo comando en su configuración: `npx` con los argumentos `-y`, `https://statlab.cc/cli/statlab-2.8.0.tgz`, `mcp`, `--lang` y `es` (sin `--lang es`, los reportes salen en el idioma de la computadora). `npx` conserva la copia que descarga la primera vez de una dirección, así que la dirección lleva la versión: cuando salga una nueva, esta guía mostrará su dirección y tendrás que agregar el servidor de nuevo con ella. Para estar al día sin eso, instala la línea de comandos una vez con `npm install -g https://statlab.cc/cli/statlab.tgz` (vuelve a ejecutarlo para actualizar) y agrega `statlab mcp` como servidor, por ejemplo `claude mcp add statlab -- statlab mcp --lang es`.

Luego pide a la app que use StatLab con tu pregunta. Recibe cuatro herramientas:

- **get_guide** le da la misma guía que el archivo para asistentes de IA, así que te entrevista y planea los análisis de la misma forma.
- **describe_data** lee un archivo de datos de tu computadora (CSV, texto, Excel o un proyecto `.statlab`) y le dice las columnas, sus tipos y estadísticas de resumen, nunca los valores.
- **check_recipe** revisa una receta con un archivo de datos o con los datos que trae, y nombra cada problema.
- **run_recipe** la ejecuta y escribe los archivos que indica: el reporte (PDF, página web, Markdown o ZIP), el proyecto y el código como cuaderno. Responde con lo que dice el reporte, sin tus datos, para que la app explique los resultados citando los números de StatLab.

Las herramientas leen y escriben archivos donde la app les indica, a partir de la carpeta en la que la app las inició. De un archivo de datos, la app recibe solo los nombres de las columnas, sus tipos y estadísticas de resumen, y el texto del reporte sin la tabla de datos; pero todo lo que pegues en el chat va a la empresa de la app, como con cualquier asistente.

## Espacio de trabajo del proyecto {#workspace}

Un proyecto de mejora sigue una hoja de ruta: Definir, Medir, Analizar, Mejorar y Controlar de DMAIC, u otro conjunto de fases. El menú **Proyecto** guarda esa hoja de ruta en el archivo del proyecto, junto a los datos y los análisis, para que cada herramienta y cada resultado queden en la fase a la que sirven y cada fase termine con una revisión.

### Empezar un espacio de trabajo {#workspace-new}

Elige **Proyecto › Nuevo espacio de trabajo…** y escoge una hoja de ruta. Cada una nombra sus fases y para qué sirve: DMAIC para mejorar un proceso que ya existe, DMADV y CDOV para diseñar un producto o proceso nuevo, la búsqueda de la causa dominante, 8D para una queja de un cliente, A3, PDCA, un evento kaizen, QFD o Solo hazlo para un arreglo rápido. **Crear** abre el panel del espacio de trabajo junto a los resultados y la hoja de trabajo. Un proyecto tiene un solo espacio de trabajo; empezar otro pregunta antes, y reemplaza sus herramientas y revisiones pero deja los análisis del panel de resultados.

**Proyecto › Mostrar espacio de trabajo** oculta el panel y lo vuelve a mostrar. Se abre solo cuando abres un proyecto que tiene espacio de trabajo, y cuando StatLab recupera tu trabajo al recargar la página.

### Fases y revisiones {#workspace-phases}

Arriba del panel están las fases de la hoja de ruta, en orden: la fase actual va rellena, y una fase que aprobó su revisión muestra una ✓. Haz clic en una fase, o muévete entre ellas con las flechas, Inicio y Fin, para ver su trabajo. Para la fase que estás viendo, el panel muestra:

- **Revisión de fase**: lo que aprueba la revisión al final de la fase, como "un acta aprobada con una métrica de línea base y una meta".
- **Herramientas**: las herramientas que agregaste a esta fase. Haz clic en una para abrirla, o en × para quitarla (**Deshacer** la regresa). Escoge otra en **Herramienta para agregar**: primero van las habituales en esta fase, luego todas por familia.
- **Análisis**: los resultados que están en esta fase. Haz clic en uno para llevar el panel de resultados hasta él.
- **Análisis sugeridos**: los análisis que esta fase suele necesitar. Cada uno abre su cuadro de diálogo.

**Revisión de fase…** (en el panel, o **Proyecto › Revisión de fase…** para la fase actual) muestra las preguntas de la fase como casillas, con notas, el nombre del revisor (para empezar, tu nombre de Detalles del proyecto) y la fecha. **Guardar** conserva tus respuestas. **Aprobar la fase** la marca como aprobada con el revisor y la fecha y hace actual la siguiente fase abierta. Una fase aprobada se puede reabrir desde el mismo cuadro, y vuelve a ser la actual.

### Herramientas {#workspace-tools}

El menú **Proyecto** muestra las herramientas por familia: Definir y planear, Mapas, Ideas y causas, Riesgo y control, Decisiones, Lean, y Mejorar y entregar. Al elegir una, se agrega a la fase actual y se abre; sin espacio de trabajo, StatLab pide primero una hoja de ruta.

Una herramienta se abre en su propia ventana. Sus campos son casillas con nombre; una tabla tiene **Agregar fila**, y cada fila se puede subir, bajar o quitar con los botones al final. Los valores que se calculan a partir de los demás (como la diferencia entre la base y la meta de un acta) se muestran ya calculados y no se escriben, y los totales de una tabla van debajo de ella. El título de la herramienta, arriba, es su nombre en el panel y en los reportes. Debajo del título está para qué sirve y, bajo sus botones, un enlace a su lección en Aprende. Lo que escribes se guarda sobre la marcha, con el proyecto: **Listo** cierra la ventana.

Los valores codificados, como la prioridad de acción de un AMEF, una categoría de Kano o el cuadrante de una idea, se muestran como palabras. Muchas herramientas dibujan debajo de sus campos una imagen de lo que escribiste, como el panel de resultados dibuja las gráficas, y el reporte storyboard la lleva: la espina de pescado, el mapa mental, el árbol CT y el árbol CTQ como árboles; la matriz causa-efecto, la matriz de Pugh, la casa de la calidad, el análisis Kano y los AMEF como barras (las de un AMEF por NPR, coloreadas por prioridad de acción, con una marca en el NPR después de la acción); el análisis de partes interesadas e impacto vs. esfuerzo como cuadrículas; el FODA como sus cuatro cuadrantes; el plan del proyecto como diagrama de Gantt; el mapa de proceso y el mapa de flujo de valor como flujos; el balanceo de línea, el cambio rápido, la auditoría 5S, la tabla de trabajo combinado y la preparación por área de la certificación del proceso como barras; y la simulación Monte Carlo como histograma.

Una herramienta nueva empieza con lo que el proyecto ya tiene, donde una herramienta alimenta a otra:

- Una **matriz causa-efecto** empieza con cada causa de las espinas de pescado del proyecto como entrada, su categoría como paso, y tres salidas para ponderar.
- Un **AMEF de proceso** empieza con las entradas de la última matriz causa-efecto cuyo total llegó al total promedio o lo superó (el promedio sobre las entradas que tienen al menos una calificación), de mayor a menor, 15 como máximo.
- Un **plan de control** empieza con el proceso del último AMEF de proceso como su parte y un renglón por cada modo de falla con causa, con sus controles como método de control.
- Un **plan de bloqueo de ajustes clave** empieza con las características del último plan de control, cada una con su paso, su especificación como tolerancia, su responsable y su plan de reacción; sin plan de control, con las entradas de mayor puntaje de la última matriz causa-efecto. A lo más 15.
- Un **árbol CTQ** empieza con la necesidad y el CTQ de cada voz de la voz del cliente.
- Una **matriz de deseabilidad de soluciones** empieza con los conceptos de la última matriz de Pugh.
- Un **plan piloto** empieza con la métrica, la unidad, la línea base y la meta del acta.
- Una **lista de entrega** empieza con las acciones de los planes de acción todavía no hechas, con sus responsables y fechas.
- El **trabajo estandarizado** toma su takt del último balanceo de línea, y una **tabla de trabajo combinado** sus pasos y su takt del último trabajo estandarizado (o el takt del último balanceo de línea).
- Una **auditoría 5S** nueva de un área empieza con el área de la última auditoría, con sus calificaciones guardadas como una auditoría anterior.

La **prioridad de acción** de los AMEF (alta, media o baja, a partir de severidad, ocurrencia y detección) sigue criterios propios de StatLab, escritos en la [lección de AMEF](https://statlab.cc/es/aprende/amef-fmea/), no la tabla del manual AIAG-VDA; una planta con licencia de esa tabla puede usarla junto a las calificaciones.

El **plan de bloqueo de ajustes clave** y la **certificación del proceso** (**Proyecto › Riesgo y control**, en la fase Fijarlo de la ruta de causa dominante) cierran una búsqueda de causa dominante. El plan de bloqueo lista cada ajuste clave con su objetivo y tolerancia, quién puede cambiarlo, cómo se bloquea (un candado o sello físico, un dispositivo o tope fijo, un bloqueo de software o contraseña, un enclavamiento, un control visual u otro), dónde, con qué frecuencia se revisa y el plan de reacción, y calcula la parte de los ajustes con responsable, con método de bloqueo, con frecuencia de revisión y con los tres. La certificación del proceso es una lista de verificación por área (dirección, equipo, materiales, medición, método, entorno y personal), cada punto listo, no listo o no aplica con una nota; da la preparación, la parte de los puntos aplicables que están listos (un punto sin estado cuenta como no listo), en total y por área, y dice si se puede empezar a producir: sí solo cuando todos los puntos aplicables están listos. Consulta las lecciones del [plan de bloqueo](https://statlab.cc/learn/key-settings-lock-plan/) y de la [certificación del proceso](https://statlab.cc/learn/process-certification/).

La **simulación Monte Carlo** (**Proyecto › Riesgo y control**) toma cada entrada de su propia distribución (normal, uniforme, triangular o lognormal) y calcula la fórmula de la salida, escrita como en la calculadora (como `Carcasa - (A + B + C)`), corrida por corrida: de 10 a 1,000,000 de corridas (10,000 si queda en blanco) a partir de una semilla (1 si queda en blanco), así que la misma semilla da el mismo resultado. Da la media de la salida, su desviación estándar, percentiles, las partes por millón fuera de los límites de especificación, Pp y Ppk, y la parte de la variación de cada entrada, con el histograma de la salida contra los límites.

### Agregar análisis a una fase {#workspace-analyses}

Mientras hay un espacio de trabajo, cada análisis del panel de resultados tiene una lista **Fase** junto a su título. Elige la fase a la que pertenece el resultado, o **Sin fase**. Un análisis que corres mientras hay un espacio de trabajo va solo a la fase actual, así que la evidencia de cada revisión se junta mientras trabajas.

El espacio de trabajo se guarda en el archivo `.statlab` con todo lo demás, y se guarda solo en este navegador.

### Reporte storyboard {#workspace-storyboard}

Cuando el proyecto tiene espacio de trabajo, **Archivo › Reporte** lo escribe como storyboard, el proyecto contado fase por fase; **Proyecto › Reporte storyboard…** abre el mismo cuadro. Su elemento **Storyboard: el proyecto fase por fase, con sus herramientas** empieza marcado; desmárcalo para el reporte simple de los análisis. El storyboard abre con la hoja de ruta y una tabla de sus fases, y luego toma cada fase en orden: su estado (aprobada, por quién y cuándo, o abierta), su revisión, las respuestas y notas de la lista, cada herramienta de la fase con para qué sirve, sus campos y tablas (con los valores calculados, sin los campos y renglones vacíos) y su dibujo, y los análisis de la fase. Después va lo que no está en ninguna fase, y luego los datos. Viene en cada formato que escribe Archivo › Reporte: HTML, Markdown, PDF y los demás.

## Cambiar tus datos: el menú Datos {#data}

El menú **Datos** reorganiza y convierte los datos de la hoja de trabajo. Cada comando:

- abre un diálogo que parte de la columna seleccionada, así que primero selecciona una celda de la columna que te interesa;
- muestra lo que hará antes de que presiones **Aceptar**, cuando se puede (cuántas filas conserva un subconjunto, por ejemplo);
- cambia la hoja en **un solo paso** que <kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace;
- anota lo que hizo en **Resultados**.

Las columnas nuevas van después de la última columna en uso y reciben un nombre basado en la original (*Línea_recod*, *Medición_díasem*). Si ese nombre ya existe, se le agrega un número (*Línea_recod_2*).

### Ordenar {#sort}

**Datos › Ordenar…** pone las filas en orden.

1. En **Columnas a ordenar**, elige las columnas que se mueven. Al principio están todas, así cada fila se mantiene unida. Las columnas que dejes fuera no cambian.
2. Elige **Ordenar por** y su **Orden**. Agrega hasta dos columnas **Luego por** para desempatar: ordena por *Línea* y luego por *Diámetro* de mayor a menor.
3. Presiona **Aceptar**.

Los valores faltantes van al final, en orden ascendente o descendente. El texto se ordena como lo leemos: mayúsculas y minúsculas van juntas, y los números dentro del texto se comparan por su valor, así que *Línea 2* va antes que *Línea 10*. Las filas empatadas conservan su orden.

### Subconjunto de la hoja {#subset}

**Datos › Subconjunto de la hoja…** conserva o elimina filas.

- **Por una condición:** una fórmula que sea verdadera para las filas que quieres, escrita como en la [calculadora](#formulas). Por ejemplo `'Diámetro' > 10.5`, `Línea = "A"` o `Turno = "Noche" AND NOT ISMISSING(Diámetro)`.
- **Por números de fila:** una lista como `1:10, 15, 20:25`.

Luego elige **Conservar estas filas y eliminar el resto** o **Eliminar estas filas**. El diálogo te dice cuántas filas quedan antes de que presiones **Aceptar**. Las filas se conservan o eliminan en todas las columnas, así cada fila se mantiene unida.

> **Consejo.** El subconjunto cambia esta hoja. Para conservar los datos completos, guarda el proyecto antes (o deshaz después).

### Apilar y desapilar columnas {#stack}

Muchas veces los datos llegan con una columna por grupo (*Antes*, *Después*), mientras que la mayoría de los análisis piden una columna de valores y otra que diga a qué grupo pertenece cada valor. Apilar y desapilar cambian entre las dos formas.

**Datos › Apilar columnas…** pone las columnas elegidas una debajo de otra en una columna nueva (llamada *Apilada*, a menos que la cambies). Con **Guardar también de qué columna viene cada valor** marcado, una segunda columna nueva (*Origen*) guarda el nombre de la columna de cada valor. Si mezclas números y texto, el resultado es una columna de texto.

**Datos › Desapilar columna…** hace lo contrario. Elige la **Columna a desapilar** y la columna de **Grupos**: cada valor distinto del grupo se vuelve una columna nueva, en el orden en que aparecen los grupos, con nombres como *Diámetro_A*, *Diámetro_B*. Las filas sin grupo se omiten.

### Recodificar valores {#recode}

**Datos › Recodificar valores…** reemplaza valores según reglas, por ejemplo los códigos de turno `1`, `2`, `3` por *Mañana*, *Tarde*, *Noche*.

1. Elige la **Columna**.
2. Llena una regla por fila: un **Valor actual** y su **Valor nuevo**. **Agregar regla** da más filas. Un valor actual puede ser:
   - un valor: `3`, `Línea A` (el texto debe coincidir exactamente, incluidas las mayúsculas);
   - un rango de números: `1:5` abarca todos los valores de 1 a 5;
   - `*`: los valores faltantes.
3. Elige **En una columna nueva** (*Columna_recod*) o **Reemplazar la columna original**.

Los valores que ninguna regla abarca se quedan como están. La columna nueva es numérica si todos los resultados son números, y de texto si no.

### Cambiar tipo de datos {#change-type}

**Datos › Cambiar tipo de datos…** convierte una columna entre números, texto y fechas y horas. El diálogo muestra lo que contiene la columna ahora.

| De | A | Qué pasa |
| --- | --- | --- |
| Texto | Números | Cada valor se lee como si lo escribieras. Los valores que no son números quedan faltantes, y Resultados dice cuántos. |
| Texto | Fechas | Se leen en el orden de fecha de tu región. Los valores que no son fechas quedan faltantes. |
| Números o fechas | Texto | Cada valor se vuelve texto, escrito completo como lo capturarías. |
| Fechas | Números | Números de día, como en Excel: `46358.5` es el 2 de diciembre de 2026 a las 12:00. |
| Números | Fechas | Los números de día de Excel vuelven a ser fechas. |

Así se arregla una columna que se volvió texto por un valor equivocado: corrige o borra ese valor y luego regresa la columna a números.

### Extraer de fecha/hora {#extract-date}

**Datos › Extraer de fecha/hora…** toma una parte de cada fecha de una columna de fechas y la pone en una columna numérica nueva: el año, el trimestre, el mes, el día del mes, el día de la semana (lunes es 1), la semana del año (semanas ISO, que empiezan en lunes), la hora, el minuto o el segundo. **Fecha sin la hora** da una columna de fechas sin la hora, útil para agrupar lecturas por día.

### Insertar y eliminar filas y columnas {#rows-columns}

Estos cuatro comandos actúan sobre las celdas seleccionadas; no abren ningún diálogo.

- **Datos › Insertar filas** agrega tantas filas vacías como filas tengas seleccionadas, arriba de la selección. Todas las columnas bajan, así las filas se mantienen unidas.
- **Datos › Eliminar filas** elimina las filas seleccionadas de todas las columnas.
- **Datos › Insertar columnas** agrega tantas columnas vacías como columnas tengas seleccionadas, a la izquierda de la selección.
- **Datos › Eliminar columnas** elimina las columnas seleccionadas, con sus nombres. Las columnas de la derecha se recorren a la izquierda y cambian de etiqueta (C4 pasa a ser C3).

Por ejemplo, para eliminar las filas 5 a 9, haz clic en el número de fila 5, <kbd>Shift</kbd>+clic en el número de fila 9 y elige **Datos › Eliminar filas**.

### Captura en planta {#plant-floor}

**Datos › Captura en planta…** convierte una tableta o un teléfono junto a una máquina en una estación: el operador captura cada lectura y ve una gráfica de control en vivo, con una alarma en palabras cuando algo cambió. El artículo [Captura en planta](/es/aprende/captura-en-planta/) resuelve un turno completo.

**Configura la estación** (un ingeniero, una vez):

- **Qué se mide o se cuenta**, su unidad y la **Gráfica**: I-MR, Xbar-R, Xbar-S, P, NP, C, U o precontrol. Da los límites de especificación si los hay; el precontrol los necesita.
- **Los límites de la gráfica salen de**: los primeros puntos de la estación (20 si no dices otra cosa), que luego quedan fijos; lecturas que ya están en la hoja; o valores conocidos.
- **Pruebas que dan alarma**: 1, 2, 5 y 6 si no eliges otras; el rango móvil solo lleva la prueba 1. **Respuestas a una alarma** guarda las causas y las acciones que el operador puede elegir.
- **Otros datos que se anotan con cada lectura**, uno por línea: `Operador: Ana, Luis` da una lista para elegir, `Lote` un cuadro para escribir.
- **Las lecturas van a** columnas nuevas, una columna que ya existe o las columnas de la estación, después de su última lectura.

**Captura las lecturas** con el teclado de la pantalla, un teclado, un instrumento que escriba como uno, o pegando una columna; <kbd>Enter</kbd> registra cada una. La coma o el punto marcan los decimales, sea cual sea tu región. Los conteos tienen teclas **+** y **−**; un conteo de ninguno se escribe 0, así que un <kbd>Enter</kbd> vacío no registra nada. Cada lectura entra a la hoja de inmediato con su hora, como un solo paso, así que el guardado automático la conserva, y **Deshacer la última lectura** la quita. Una lectura muy lejos de lo esperado se pregunta primero; nunca se descarta sin avisar. Hasta que respondas, esa lectura y las siguientes se guardan con el proyecto, y la estación no se cierra sin ellas.

**Cuando llega una alarma**, dice qué lectura y por qué, y si viene de la **Gráfica** o de la **Especificación**. Espera, mientras se sigue capturando, hasta que se responde **Anotar lo encontrado y lo hecho**; la respuesta va a las columnas *Encontrado* y *Hecho* junto a la lectura, y la gráfica marca el punto con ✓. Después, las pruebas que cuentan puntos seguidos empiezan de nuevo. **Sonido de alarma** enciende o apaga un sonido (empieza apagado).

**Enviar la gráfica a Resultados** agrega la gráfica como un resultado común. **Salir** (o <kbd>Esc</kbd>) regresa a StatLab con las lecturas en la hoja. Si la página se cierra con la estación abierta, se abre ahí de nuevo. La estación se guarda con el proyecto; las versiones anteriores de StatLab no pueden abrir un proyecto que tiene una.

## Calcular: el menú Calc {#calc}

### La calculadora {#calculator}

**Calc › Calculadora…** calcula una columna nueva con una fórmula, fila por fila, como una fórmula de hoja de cálculo copiada hacia abajo.

1. En **Guardar el resultado en**, deja **Columna nueva** y, si quieres, ponle nombre; o elige una columna existente para sobrescribirla (conserva su nombre).
2. Escribe la **Fórmula**, por ejemplo `'Diámetro' - 10` o `ROUND(MEAN(Ancho), 2)`. Para agregar una columna o una función donde está el cursor, elígela en **Insertar una columna** o **Insertar una función** y presiona **Insertar**.
3. Revisa la **Vista previa**: muestra el tipo de resultado y sus primeros valores, o qué está mal y dónde.
4. Presiona **Aceptar** (o <kbd>Enter</kbd> en la fórmula; <kbd>Shift</kbd>+<kbd>Enter</kbd> empieza una línea nueva).

Resultados anota qué fórmula se guardó en qué columna, para que tu trabajo quede documentado.

### La supercalculadora {#super-calculator}

**Calc › Supercalculadora** (<kbd>Ctrl</kbd>+<kbd>K</kbd>) abre un panel de calculadora junto a la hoja de trabajo para respuestas rápidas: una probabilidad, un valor crítico, el promedio de una columna, una conversión de unidades. Usa las mismas [fórmulas](#formulas) que la calculadora, más variables, y nunca cambia la hoja de trabajo.

1. Escribe una expresión, por ejemplo `NORMINV(0.975)` o `MEAN(Diámetro) + 3 * STDEV(Diámetro)`. La respuesta aparece bajo el cuadro mientras escribes, o lo que está mal y dónde.
2. Presiona <kbd>Enter</kbd>. La línea y su respuesta se suman a la lista de arriba, y el cuadro se vacía para la siguiente.
3. Presiona <kbd>↑</kbd> y <kbd>↓</kbd> para recuperar líneas anteriores, para corregirlas o volver a usarlas.

**Variables.** Escribe `nombre = fórmula` para guardar una respuesta con un nombre y luego usa el nombre en las líneas siguientes. Por ejemplo, un Cp rápido:

```
lse = 10.1
lie = 9.9
s = STDEV(Diámetro)
(lse - lie) / (6 * s)
```

`ans` siempre guarda la última respuesta, así que `ans * 1000` la lleva más lejos. La lista **Variables** muestra lo que has guardado; haz clic en un nombre para ponerlo en el cuadro.

- Los nombres de variable siguen las reglas de los nombres de columna sin comillas (letras, dígitos y `_`) y no distinguen mayúsculas. No pueden ser el nombre de una función, `AND`, `OR`, `NOT` ni `ans`.
- Una variable oculta una columna con el mismo nombre sin comillas. Escribe la columna entre comillas (`'Diámetro'`) o como `C1` para llegar a la columna.
- `:=` y `LET x = …` también guardan una variable. Como `=` al inicio de una línea guarda una variable, compara con `==` ahí: `x == 5`.

**Columnas.** Una fórmula que trabaja fila por fila, como `Diámetro - 10`, da una columna completa; la lista muestra cuántos valores tiene y los primeros. Guárdala en una variable para usarla después con funciones de columna (`d = Diámetro - 10` y luego `MEAN(d)`). Para ponerla en la hoja de trabajo, presiona **Copiar** y pégala en una columna, o usa [Calc › Calculadora…](#calculator).

**Copiar** pone una respuesta en el portapapeles con toda su precisión (15 cifras significativas), y una columna como un valor por línea. La lista muestra hasta 12 cifras significativas.

La supercalculadora recuerda sus líneas y variables en este navegador hasta que presionas **Limpiar**. <kbd>Esc</kbd> o el botón × la cierran.

### Referencia de fórmulas {#formulas}

**Columnas.** Escribe `C1`, `C2`… o el nombre de la columna entre comillas simples: `'Espesor de pared'`. Un nombre hecho solo de letras, dígitos y `_` también funciona sin comillas: `Diámetro`, `Diameter`. No importan las mayúsculas y minúsculas. Para poner una comilla simple dentro de un nombre entre comillas, escríbela dos veces: `'Operator''s note'`. Una etiqueta más allá de la última columna de la hoja, como `C50` en una hoja de 8 columnas, es un error y no valores faltantes, así que un número mal escrito se detecta.

**Valores.** En las fórmulas los números siempre llevan punto decimal (`2.5`), sea cual sea tu región, porque la coma separa los valores de las funciones; también puedes separarlos con `;`. El texto va entre comillas dobles: `"Línea A"`. Un `*` solo representa un valor faltante.

Los nombres de las funciones están en inglés, como en Excel en inglés: `MEAN` es el promedio, `IF` es SI.

| Operadores | Significado |
| --- | --- |
| `+` `-` `*` `/` | sumar, restar, multiplicar, dividir |
| `^` o `**` | potencia: `C1 ^ 2` |
| `&` | unir como texto: `Línea & "-" & Turno` |
| `=` `<>` `<` `<=` `>` `>=` | comparar (también `==` y `!=`); verdadero se guarda como 1 y falso como 0 |
| `AND` `OR` `NOT` | combinar condiciones, es decir Y, O, NO (también `&&` `\|\|` `!`) |
| `( )` | agrupar: `(C1 + C2) / 2` |

Las potencias van antes que un signo menos y se calculan de derecha a izquierda, como en matemáticas: `-2^2` es −4 y `2^3^2` es 512. Excel da 4 y 64, así que escribe `(-x)^2` para elevar al cuadrado un número negativo. Una fórmula puede anidar hasta 100 paréntesis y tener unos 500 términos; para sumas más largas, usa `SUM` sobre una columna.

**Fila por fila.** La mayoría de las funciones trabajan en cada fila: `SQRT(Área)` saca la raíz cuadrada de cada valor.

| Tipo | Funciones |
| --- | --- |
| Matemáticas | `ABS`, `SQRT` (raíz), `EXP`, `LN`, `LOG10` (o `LOG`), `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`, `ATAN` (en radianes), `SIGN` (signo), `FLOOR` (hacia abajo), `CEILING` (hacia arriba), `ROUND(x, decimales)`, `MOD(x, y)` (residuo), `PI()` (o solo `PI`) |
| Lógica | `IF(condición, valor si verdadero, valor si falso)`, `ISMISSING(x)` (¿falta?) |
| Texto | `UPPER` (mayúsculas), `LOWER` (minúsculas), `TRIM` (quitar espacios), `LEN` (largo), `LEFT(texto, n)`, `RIGHT(texto, n)`, `MID(texto, inicio, n)`, `CONCATENATE(a, b, …)`, `TEXT(x)` (un número o fecha como texto), `VALUE(texto)` (texto a número) |
| Fechas | `YEAR` (año), `MONTH` (mes), `DAY` (día), `HOUR`, `MINUTE`, `SECOND`, `WEEKDAY` (día de la semana, lunes es 1), `DATE(año, mes, día)` |

**Probabilidad.** Estas también trabajan fila por fila, así que `NORMCDF(Diámetro, 10, 0.05)` da la probabilidad acumulada de cada valor.

| Función | Da |
| --- | --- |
| `NORMCDF(x, media, de)`, `NORMPDF(x, media, de)`, `NORMINV(p, media, de)` | la distribución normal. Omite la media y la desviación estándar para la normal estándar (0 y 1). También funcionan `NORMSDIST(z)` y `NORMSINV(p)`, los nombres de Excel en inglés |
| `TCDF(x, gl)`, `TPDF(x, gl)`, `TINV(p, gl)` | t de Student con gl grados de libertad |
| `CHISQCDF(x, gl)`, `CHISQPDF(x, gl)`, `CHISQINV(p, gl)` | ji cuadrada con gl grados de libertad |
| `FCDF(x, gl1, gl2)`, `FPDF(x, gl1, gl2)`, `FINV(p, gl1, gl2)` | F con grados de libertad del numerador y del denominador |
| `LOGNORMCDF(x, ubicación, escala, umbral)`, `LOGNORMPDF`, `LOGNORMINV(p, …)` | lognormal: la ubicación y la escala son la media y la desviación estándar de ln(x − umbral) |
| `EXPONCDF(x, escala, umbral)`, `EXPONPDF`, `EXPONINV(p, …)` | exponencial, con la escala como su media (1 / tasa) |
| `WEIBULLCDF(x, forma, escala, umbral)`, `WEIBULLPDF`, `WEIBULLINV(p, …)` | Weibull |
| `GAMMACDF(x, forma, escala, umbral)`, `GAMMAPDF`, `GAMMAINV(p, …)` | gamma, con media forma × escala |
| `BETACDF(x, a, b)`, `BETAPDF`, `BETAINV(p, a, b)` | beta, para valores entre 0 y 1 |
| `UNIFCDF(x, inferior, superior)`, `UNIFPDF`, `UNIFINV(p, inferior, superior)` | uniforme entre dos extremos |
| `BINOMPDF(k, n, p)`, `BINOMCDF(k, n, p)`, `BINOMINV(q, n, p)` | binomial: la probabilidad de exactamente k, o de a lo más k, en n ensayos con probabilidad p |
| `POISSONPDF(k, media)`, `POISSONCDF(k, media)`, `POISSONINV(q, media)` | Poisson: la probabilidad de exactamente k, o de a lo más k, eventos |
| `FACT(n)`, `COMBIN(n, k)` | el factorial de n, y las formas de elegir k elementos de n |

Las funciones `…CDF` dan la probabilidad de un valor menor o igual que x (la cola inferior), y las `…INV` convierten una probabilidad de cola inferior de vuelta en un valor (la probabilidad acumulada inversa). Así, el valor t bilateral al 95% con 10 grados de libertad es `TINV(0.975, 10)` (2.228), y la proporción de piezas arriba de un límite superior de 10.1 es `1 - NORMCDF(10.1, 10, 0.03)`. El umbral de la lognormal, la exponencial, la Weibull y la gamma, el valor más bajo posible, se puede omitir si es 0. Para conteos, `BINOMINV` y `POISSONINV` dan el menor k cuya probabilidad acumulada llega a q. Más allá de unos 9 × 10^15 (2^53), donde los enteros ya no se pueden distinguir, dan un valor faltante. Con parámetros muy grandes (conteos o grados de libertad de miles de millones, por ejemplo) una función da un valor faltante en lugar de un número equivocado dondequiera que su cálculo conservaría menos de unas 6 cifras significativas o no converge. Los conteos (k y n) se redondean hacia abajo a enteros, y los parámetros fuera de su rango, como una desviación estándar de 0 o una probabilidad mayor que 1, dan un valor faltante. Cada función se prueba contra valores de referencia y coincide con al menos 12 cifras significativas en los puntos probados.

> **¿Vienes de Excel?** Las funciones nuevas de Excel (INV.T, INV.CHICUAD e INV.F) coinciden con StatLab. Las antiguas no: DISTR.T.INV (`TINV`) es bilateral, y DISTR.F.INV (`FINV`) y PRUEBA.CHI.INV (`CHIINV`) usan la cola superior. Por eso `TINV(0.05, 10)` del Excel antiguo es `TINV(0.975, 10)` aquí, y `FINV(0.05, 3, 10)` es `FINV(0.95, 3, 10)`.

**Columnas completas.** Estas reducen una columna a un solo valor, que luego aplica a todas las filas. Los valores faltantes se omiten. Un resultado que no es un número, como `MOD` de un valor demasiado grande para guardarse, no tiene lugar en el orden, así que `MEDIAN` sobre él da un valor faltante.

| Función | Da |
| --- | --- |
| `MEAN`, `MEDIAN` | el promedio y el valor de en medio |
| `STDEV` | la desviación estándar muestral (divide entre n − 1, como DESVEST.M de Excel) |
| `SUM`, `MIN`, `MAX`, `RANGE` | la suma, el menor, el mayor, y el mayor menos el menor |
| `N`, `NMISS`, `COUNT` | cuántos valores hay, cuántos faltan y cuántos en total |

Así, `('Diámetro' - MEAN(Diámetro)) / STDEV(Diámetro)` estandariza una columna, e `IF(Diámetro > MEAN(Diámetro) + 3 * STDEV(Diámetro), 1, 0)` marca los valores a más de tres desviaciones estándar arriba del promedio.

**Fechas.** Sumar un número a una fecha suma días: `Medición + 7`. Restar dos fechas da días: `Envío - Fabricación`; multiplica por 24 para tener horas.

**Los valores faltantes** se arrastran: un valor faltante en una fila da un resultado faltante en esa fila. Los resultados indefinidos, como dividir entre cero o `SQRT(-1)`, también quedan faltantes, así una fila mala nunca detiene toda la columna.

### Crear datos con patrón {#patterned}

**Calc › Crear datos con patrón…** llena una columna nueva con una secuencia: **Desde** un primer valor **Hasta** un último **En pasos de** cualquier tamaño (negativo para contar hacia atrás). **Repetir cada valor** y **Repetir toda la lista** arman las columnas de factores de un estudio:

| Desde, Hasta, Paso | Cada valor | Toda la lista | Resultado |
| --- | --- | --- | --- |
| 1, 3, 1 | 2 | 1 | 1 1 2 2 3 3 |
| 1, 3, 1 | 1 | 2 | 1 2 3 1 2 3 |
| 0, 1, 0.25 | 1 | 1 | 0 0.25 0.5 0.75 1 |

Por ejemplo, 10 piezas medidas por 3 operadores dos veces: piezas de 1 a 10 repitiendo cada valor 2 veces y la lista 3 veces, y luego operadores de 1 a 3 repitiendo cada valor 20 veces.

### Datos aleatorios {#random-data}

**Calc › Datos aleatorios…** llena columnas nuevas con valores aleatorios de una distribución: para una simulación, un conjunto de datos de práctica o para ver cuánto varían las muestras.

1. Elige la **Distribución** y escribe sus parámetros. Las 13 distribuciones son las de [Distribuciones de probabilidad](#probability-distributions); la línea bajo la lista dice qué significan los parámetros.
2. Da el número de **Filas** (empieza con el largo de la hoja de trabajo) y de **Columnas**, hasta un millón de valores en total, y si quieres un nombre. Los parámetros demasiado grandes para generar valores fielmente, como una media de Poisson de mil millones, se rechazan con un mensaje en lugar de generar valores equivocados.
3. Revisa la **Semilla**. La misma semilla y los mismos ajustes dan siempre los mismos valores, en cualquier computadora, así que una simulación se puede repetir; cada vez que se abre el diálogo se elige una semilla nueva, y la salida guarda la que se usó.
4. La vista previa muestra los primeros valores; presiona **Aceptar** para agregar las columnas a la derecha de la hoja, como un solo paso de deshacer.

Los números vienen de xoshiro128\*\*, un generador bien probado, convertidos a cada distribución con métodos exactos estándar; las pruebas comparan los valores de cada distribución con sus propias probabilidades acumuladas.

### Distribuciones de probabilidad {#probability-distributions}

**Calc › Distribuciones de probabilidad…** responde preguntas como "¿qué proporción de piezas queda por debajo de 9.95?" o "¿qué valor deja arriba el 1%?" para 13 distribuciones: normal, lognormal, exponencial, Weibull, gamma, beta, uniforme, t, chi-cuadrada, F, binomial, Poisson y entera (cada entero de un mínimo a un máximo, como un dado).

1. Elige la **Distribución** y escribe sus parámetros.
2. En **Calcular**, elige la **Densidad de probabilidad** f(x) (para conteos, la **Probabilidad** P(X = x)), la **Probabilidad acumulada** P(X ≤ x) o la **Probabilidad acumulada inversa**, el x que tiene una probabilidad dada en él o por debajo.
3. En **Entrada**, escribe uno o más valores separados por espacios, o elige una columna para obtener los resultados en una columna nueva.
4. La vista previa muestra las respuestas; presiona **Aceptar** para escribirlas en la salida, o para guardar la columna.

Para conteos, la inversa da el menor x cuya probabilidad acumulada llega a la pedida, y dice la probabilidad que alcanza, porque un conteo rara vez la alcanza exactamente. Los mismos cálculos están disponibles como [funciones de fórmula](#formulas), como `WEIBULLINV(0.1, 2, 1000)`, para la calculadora y la supercalculadora.

## Análisis: el menú Estadísticas {#stat}

Los análisis leen columnas de la hoja de trabajo y escriben sus resultados en **Resultados**. Nunca cambian tus datos. Cada resultado muestra código de Python que lo reproduce (consulta [Ver el código](#show-code)).

### Estadísticas descriptivas {#descriptive}

**Estadísticas › Estadística básica › Estadísticas descriptivas…** resume columnas numéricas. Elige una o más columnas en **Variables** (el diálogo empieza con las columnas que tenías seleccionadas) y presiona **Aceptar**. Para cada columna obtienes:

| Estadística | Qué es |
| --- | --- |
| N | cuántos valores tiene la columna |
| N\* | cuántos faltan (`*`), incluidos los faltantes al final de la columna |
| Media | el promedio |
| EE de la media | el error estándar de la media: la desviación estándar entre la raíz cuadrada de N |
| Desv. est. | la desviación estándar muestral (divide entre N − 1) |
| Mínimo, Máximo | el valor más pequeño y el más grande |
| Q1, Mediana, Q3 | los cuartiles, en el rango (N + 1)p de los datos ordenados, interpolando entre vecinos (la definición del e-Handbook de NIST/SEMATECH) |

Los resultados muestran dos decimales más que tus datos; el código (abajo) da cada valor completo. Una estadística que no se puede calcular, como la desviación estándar de un solo valor, se muestra como `*`. Las medias y desviaciones estándar se verifican contra los valores certificados de los Statistical Reference Datasets de NIST.

### Leer los resultados {#reading-results}

Debajo de la tabla, cada resultado te ayuda a leerlo:

- **Gráficas.** Cada análisis y cada gráfica dibujan las suyas (ve cada uno más abajo); señala una barra o un punto para ver su valor, y lee la línea debajo de la gráfica para saber qué significan sus marcas. Estadísticas descriptivas dibuja una gráfica de resumen: para cada columna, una caja de Q1 a Q3 con una línea en la mediana, bigotes hasta el mínimo y el máximo, y un rombo (◆) en la media. Una caja cargada a un lado, o una media lejos de la mediana, muestra que los datos se cargan hacia ese lado.
- **En palabras sencillas.** El resultado contado para alguien que nunca ha estudiado estadística, con sus propios números: la pregunta que hiciste, la respuesta, qué tan segura es y por qué, en qué se apoya la respuesta y qué hacer después. Cada palabra estadística que necesita (como valor p o confianza) se explica en la oración donde aparece por primera vez, sin fórmulas ni símbolos. Se abre primero. Todos los análisis la tienen. Una prueba guardada antes de que existiera la tendrá cuando la vuelvas a ejecutar; las gráficas, los resúmenes, las gráficas de control y las herramientas de calidad escriben la suya con los números que guardaron, así que la tienen de inmediato.
- **Los detalles.** Para especialistas: la lectura en términos técnicos y luego el método y sus opciones, las fórmulas con los números de este resultado, los supuestos y si estos datos los cumplen, y la referencia que sigue el método. En estadísticas descriptivas da los mismos números en palabras: cuántos valores se usaron y cuántos se omitieron, dónde está el centro, si los datos se cargan a un lado (con 10 valores o más), qué tan dispersos están, si el mínimo o el máximo está inusualmente lejos (más de 1.5 × RIC de los cuartiles, la regla de Tukey) y un intervalo de 95% de confianza para la media, la media ± t × EE de la media. Toma en cuenta el intervalo solo si los valores son una muestra aleatoria de un proceso estable.
- **Qué significa cada estadística.** Una definición breve de cada columna de la tabla.
- **Aprende más.** Un enlace al artículo de Aprende sobre la herramienta, con un ejemplo resuelto y errores comunes, y, en los análisis con fórmulas propias, **Fórmulas**: la sección de la página de fórmulas que las da. Ambos se abren en una pestaña nueva.

Cierra la sección que no necesites y los resultados nuevos lo recordarán en este navegador.

### Resumen gráfico {#graphical-summary}

**Estadísticas › Estadística básica › Resumen gráfico…** describe columnas numéricas con una imagen para cada una y una tabla. Elige las columnas en **Variables** y un **Nivel de confianza** (90 %, 95 % o 99 %), y presiona **Aceptar**. Para cada columna obtienes:

- **Un histograma** con la curva normal de la media y la desviación estándar de la columna dibujada encima. Las barras se centran en números redondos y nunca son más angostas que la resolución de los datos, así que los números enteros tienen una barra cada uno en lugar de huecos vacíos entre ellos. Un valor justo en el borde entre dos barras cuenta en la de la derecha.
- **Una gráfica de caja** en la misma escala: una caja de Q1 a Q3 con una línea en la mediana, y bigotes hasta los últimos valores dentro de 1.5 × RIC de los cuartiles (la regla de Tukey). Los valores más allá de los bigotes se dibujan como círculos vacíos.
- **Intervalos de confianza** para la media y la mediana, dibujados debajo de la gráfica de caja.

La tabla tiene una columna por variable:

| Estadística | Qué es |
| --- | --- |
| A², Valor p | la prueba de normalidad de Anderson-Darling (ve [Prueba de normalidad](#normality)) |
| Media, DesvEst, Varianza | el promedio, la desviación estándar muestral (dividiendo entre N − 1) y su cuadrado |
| Asimetría, Curtosis | la forma, ajustada por el tamaño de muestra (como COEFICIENTE.ASIMETRIA y CURTOSIS de Excel): 0 para una distribución normal; una asimetría positiva indica una cola más larga a la derecha, una curtosis positiva colas más pesadas |
| N, N\* | valores usados y valores faltantes |
| Mínimo, Q1, Mediana, Q3, Máximo | los cuartiles como en [Estadísticas descriptivas](#descriptive) |
| Intervalos de confianza | para la media, la media ± t × EE de la media; para la mediana, a partir de los valores ordenados, interpolando entre los dos más cercanos (el método de Hettmansperger y Sheather), o `*` cuando la columna es demasiado corta para el nivel; para la desviación estándar, con la distribución chi-cuadrada |

Los archivos y los reportes reciben cada intervalo en dos filas, inferior y superior, con todos los valores a precisión completa. Las estadísticas se comprueban contra valores calculados por separado con aritmética de alta precisión.

### Prueba de normalidad {#normality}

**Estadísticas › Estadística básica › Prueba de normalidad…** revisa si una columna podría venir de una distribución normal, algo que muchas herramientas suponen, como el análisis de capacidad y las pruebas t. Elige la **Variable** y una **Prueba**:

- **Anderson-Darling**, la opción habitual: da más peso a las colas. El valor p sale de la fórmula de D'Agostino y Stephens para A² ajustada por el tamaño de muestra; los muy pequeños se muestran como <0.005.
- **Ryan-Joiner**: la correlación entre los datos ordenados y sus puntajes normales, cercana a la prueba de Shapiro-Wilk. El valor p se interpola entre valores críticos y se muestra como <0.010 o >0.100 fuera de ellos. Con más de 500 valores los valores críticos vienen de la aproximación de Royston para la prueba de Shapiro-Francia, porque las fórmulas usuales se desvían ahí y llamarían no normales a muy pocas muestras grandes.
- **Kolmogorov-Smirnov**: la mayor diferencia entre los porcentajes acumulados de los datos y los de la normal ajustada, en la versión de Lilliefors, porque la media y la desviación estándar salen de los datos. El valor p se interpola en la tabla de Stephens y se muestra como <0.010 o >0.150 fuera de ella.

El resultado es una **gráfica de probabilidad normal**: cada valor contra el porcentaje de los datos que quedan en él o por debajo ((i − 0.3)/(n + 0.4), la aproximación de Benard), en una escala donde los datos de una distribución normal caen sobre una línea recta. La línea es la normal con la media y la desviación estándar de los datos. La tabla da N, N\*, la media, la desviación estándar, el estadístico de la prueba y el valor p.

Un valor p menor que 0.05 dice que es poco probable que los datos vengan de una distribución normal. Uno mayor solo dice que la prueba no encontró evidencia en contra, no que los datos sean normales. Con menos de 20 valores una prueba casi nunca rechaza; con cientos rechaza diferencias demasiado pequeñas para importar, así que mira también la gráfica. La prueba necesita al menos 3 valores que no sean todos iguales.

### Pruebas de medias {#means-tests}

Cuatro comandos en **Estadísticas › Estadística básica** prueban una media, o la diferencia entre dos, y dan su intervalo de confianza:

- **t de 1 muestra…**: ¿la media de un proceso es igual a un objetivo? Elige una o más columnas (una prueba por columna). Deja vacía la **Media hipotética** para obtener solo el intervalo de confianza.
- **Z de 1 muestra…**: lo mismo, cuando la desviación estándar del proceso se conoce por larga experiencia en vez de estimarse con estos datos; escríbela en **Desviación estándar conocida (σ)**.
- **t de 2 muestras…**: ¿dos muestras independientes, como dos máquinas o dos proveedores, tienen la misma media? Elige una columna para cada una, o, con **Ambas muestras en una columna**, la columna de valores y una columna de grupos que tenga exactamente dos (StatLab los ordena como ordena cualquier grupo, y el primero es la primera muestra); la diferencia que se prueba, y se estima, es la media de la primera muestra menos la de la segunda. Por omisión es la prueba de Welch, que no supone varianzas iguales (sus grados de libertad no tienen que ser enteros); marca **Suponer varianzas iguales** para la prueba combinada.
- **t pareada…**: dos mediciones de las mismas piezas, antes y después o con dos instrumentos. Elige las dos columnas; la prueba es de sus diferencias, la primera columna menos la segunda, fila por fila, y se dejan fuera las filas a las que les falte uno de los dos valores.

Cada una toma sus datos de columnas o, con **Datos resumidos**, del tamaño, la media y la desviación estándar de una muestra (en la prueba pareada, los de las diferencias). La **Hipótesis alternativa** es bilateral (≠) o unilateral (< o >); una prueba unilateral da una cota de confianza en vez de un intervalo. Escribe el **Nivel de confianza** en porcentaje (95 por omisión).

El resultado tiene dos tablas: la N, N\*, media, desviación estándar y error estándar de la media de cada muestra, y luego la estimación con su intervalo o cota, el valor Z o T, los grados de libertad y el valor p. La lectura dice en palabras si el valor p es menor que α, 1 menos el nivel de confianza. Un valor p mayor que α quiere decir que los datos no dan suficiente evidencia a ese nivel; no prueba que las medias sean iguales: el intervalo, o la cota, contiene todos los valores que los datos permiten. Las pruebas suponen datos más o menos normales, o muestras lo bastante grandes para que sus medias sean casi normales: unos 20 valores en una muestra o 15 en cada una de dos, más si los datos son asimétricos. Se comparan con los ejemplos resueltos de NIST (los conjuntos ZARR13 y AUTO83B del e-Handbook), los datos de sueño de Student de 1908 y una prueba Z de libro de texto, y con SciPy.

### Pruebas de proporciones, tasas y varianzas {#basic-tests}

Otros seis comandos en **Estadísticas › Estadística básica** prueban una proporción, una tasa de eventos o una desviación estándar, o comparan dos:

- **1 proporción…**: ¿la parte de unidades defectuosas (o de cualquier evento) es igual a un valor? Desde columnas, cada fila es una unidad, y una columna tiene como máximo dos valores distintos; **Evento** nombra el que cuenta (vacío: el número mayor, o el último texto en orden). El **Método** es exacto por omisión: el intervalo de Blaker ajustado para una prueba bilateral y la cota de Clopper-Pearson para una unilateral, con la prueba binomial exacta. Los otros son la puntuación de Wilson, Agresti-Coull y la aproximación normal.
- **2 proporciones…**: ¿dos muestras tienen la misma proporción? La prueba es la aproximación normal, con la proporción de cada muestra o, marcada, la combinada (solo con una diferencia de 0); con una diferencia de 0, la prueba exacta de Fisher va al lado.
- **Tasa de Poisson de 1 muestra…**: ¿una tasa de eventos (paros por mes, fallas por metro cuadrado) es igual a un valor? Cada valor es un conteo; **Longitud de observación de cada conteo** dice cuánto tiempo o área cubre cada conteo, para que la tasa sea por una unidad. El método exacto da el intervalo de Garwood y la prueba exacta.
- **Tasa de Poisson de 2 muestras…**: ¿dos tasas difieren? La aproximación normal, con las tasas de cada muestra o la combinada, y con una diferencia de 0 la prueba exacta, que compara los eventos de la primera muestra con la distribución binomial que seguiría su total.
- **1 varianza…**: ¿una desviación estándar es igual a un valor? El intervalo y la prueba de Bonett, que no suponen una distribución normal, junto a los de chi-cuadrada, que sí.
- **2 varianzas…**: ¿dos muestras tienen la misma dispersión? Las pruebas de Bonett y de Levene (la de Levene sobre las distancias a la mediana de cada muestra) o, marcada, la prueba F para datos normales. La hipótesis es una razón de desviaciones estándar, σ₁/σ₂.

Con **Datos resumidos** toman conteos (eventos y ensayos; un total y el número de conteos) o el tamaño y la desviación estándar de cada muestra. La hipótesis alternativa y el nivel de confianza funcionan como en las [pruebas de medias](#means-tests), y la diferencia o razón de una prueba de dos muestras es la primera muestra frente a la segunda. Los resultados muestran las estadísticas de cada muestra, la estimación con su intervalo o cota por cada método, y el estadístico y el valor p de cada prueba, con una lectura en palabras. Se comparan con ejemplos resueltos publicados, el e-Handbook de NIST (los conjuntos GEAR y JAHANMI2) y SciPy, con cada caso calculado por mpmath a 30 dígitos.

### Correlación, covarianza, valores atípicos y ajuste de Poisson {#association-tests}

Otros cuatro comandos en **Estadísticas › Estadística básica** revisan cómo se relacionan las columnas y los valores sueltos:

- **Correlación…**: qué tan cerca sigue una línea recta cada par de las columnas elegidas, de −1 a 1. **Pearson** mide una línea recta; **Spearman** trabaja con rangos, así que mide cualquier subida o bajada constante y resiste los valores atípicos. Cada par tiene su correlación, un intervalo de confianza (z de Fisher) y el valor p de una prueba de que la correlación es 0. Una correlación no demuestra que una variable cause la otra; mira también una [gráfica de dispersión](#scatterplot).
- **Covarianza…**: la covarianza de cada par de columnas, en el producto de sus unidades, con la varianza de cada columna en la diagonal.
- **Prueba de valores atípicos…**: la prueba de Grubbs o la de Dixon (**Prueba**) del valor menor de cada columna, del mayor, o de cualquiera de los dos (**Valor a probar**: en la de Grubbs, el que esté más lejos de la media; en la de Dixon, el extremo con la razón mayor). Las razones de Dixon son para muestras pequeñas: r₁₀ para 3 a 7 valores, r₁₁ para 8 a 10, r₂₁ para 11 a 13 y r₂₂ para 14 a 25, con r₁₂ y r₂₀ junto a ellas; sus valores p se calculan exactamente en vez de leerse de una tabla (al probar cualquiera de los extremos se duplica el de la razón mayor, un poco por encima de la probabilidad exacta, del lado seguro). Ambas suponen que los demás valores son normales y prueban un valor a la vez; el resultado nombra el valor y su fila cuando los datos dan evidencia, al nivel elegido, de que es atípico. Un valor señalado es una pregunta que investigar, no una razón para borrarlo.
- **Prueba de bondad de ajuste para Poisson…**: si una columna de conteos (defectos por unidad, llamadas por hora) sigue una distribución de Poisson, como suponen las gráficas C y U. **Frecuencias**, opcional, dice cuántas veces se vio el conteo de cada fila. La media es la de los datos, o una **Media histórica** que escribes. Los conteos se agrupan en categorías que esperan cada una unos 2 o más, y la prueba de chi-cuadrada compara lo observado con lo que espera una distribución de Poisson; el resultado avisa cuando más de 20% de las categorías esperan menos de 5.

Cada par, o cada columna, usa las filas que tienen un valor. Los resultados se comparan con el e-Handbook de NIST (el conjunto ZARR13 para la prueba de Grubbs), una simulación de las razones de Dixon, las patadas de caballo de Bortkiewicz con SciPy y ejemplos resueltos publicados, con cada caso calculado por mpmath a 30 dígitos.

### ANOVA de un factor {#one-way-anova}

**Estadísticas › ANOVA › ANOVA de un factor…** prueba si las medias de dos o más grupos difieren, como la resistencia de probetas de tres proveedores. Pon las mediciones en **Respuesta** y la columna que nombra el grupo de cada fila en **Factor**; o deja **Factor** vacío y elige dos o más columnas, un grupo cada una. Admite hasta 30 grupos.

- **Suponer varianzas iguales**, activado, da la prueba F, con el intervalo de cada grupo a partir de la desviación estándar combinada S. Desactivado, da la prueba de Welch, que deja a cada grupo su propia dispersión.
- **Comparaciones de las medias** dicen qué grupos difieren. **Tukey** compara todos los pares a la vez, así que la probabilidad de alguna diferencia falsa se queda en 1 menos el nivel de confianza; **Fisher** prueba un par a la vez, y encuentra más diferencias y más falsas. Sin varianzas iguales, **Games-Howell** compara todos los pares con la dispersión y los grados de libertad propios de cada par.
- **Dunnett (cada nivel con un control)** compara cada grupo solo con uno que tú nombras, como el proveedor o el proceso actual: elígelo como **Nivel de control** y, en **Buscar niveles**, si cuenta cualquier diferencia o solo una media mayor o una menor (decídelo antes de ver los datos). Con menos comparaciones que Tukey, sus intervalos son más angostos, y la probabilidad de alguna diferencia falsa se sigue quedando en 1 menos el nivel de confianza.
- **MCB de Hsu (cada nivel con el mejor)** dice qué grupos pueden ser todavía el mejor y cuáles descartan los datos: cada media menos la mejor de las demás, con un intervalo que se detiene en 0. En **La mejor media es**, di si es la más grande o la más pequeña. Un grupo cuyo intervalo termina en 0 del lado del mejor (arriba cuando el mejor es el más grande) queda descartado; el único grupo cuyo intervalo empieza en 0 del otro lado es el mejor.

El resultado da la tabla de análisis de varianza (grados de libertad, sumas de cuadrados, cuadrados medios, F y su valor p), S, R², R² ajustado y R² predicho, la media de cada grupo con su intervalo de confianza y, para cada comparación, la diferencia de cada par con su intervalo y su valor p, y letras que agrupan las medias: las medias que no comparten ninguna letra difieren. Los resultados reproducen los valores certificados de NIST para sus conjuntos SiRstv, AtmWtAg y SmLs01 a SmLs09, y el ejemplo del grabado por plasma de Montgomery; el rango estudentizado detrás de los valores p de Tukey y de Games-Howell lo calcula la integración propia de StatLab, ajustada a mpmath dentro de alrededor de 1e-15. Los valores críticos y los valores p de Dunnett, que también usan las comparaciones de Hsu, son exactos con grupos de cualquier tamaño, mientras que las tablas impresas solo valen con tamaños iguales; con tamaños distintos, cada grupo tiene su propio valor crítico en las comparaciones de Hsu. [Ayuda › Ejemplos](#examples) compara los tres proveedores de la resina con el método de Tukey y, tomando al proveedor B como el actual, con los de Dunnett y Hsu. Los valores iguales en decimal que la computadora guarda con un redondeo de diferencia, como 0.1 + 0.2 y 0.3, cuentan como iguales: no dan una F infinita, sino ninguna prueba.

### Análisis de medias {#analysis-of-means}

**Estadísticas › ANOVA › Análisis de medias…** dibuja cada grupo contra límites de decisión alrededor de la media general, como una gráfica de control: un punto fuera de los límites difiere de la media general, y el riesgo de una falsa alarma, **Nivel de significancia (α)**, vale para la gráfica completa. Donde el ANOVA de un factor dice si los grupos difieren, el análisis de medias muestra cuáles y en qué dirección. Elige la **Distribución de los datos**:

- **Normal (mediciones)**: las mediciones en **Respuesta** y la columna que nombra el grupo de cada fila en **Factor**. La media de cada grupo tiene sus propios límites, a partir de la desviación estándar combinada. Un **Segundo factor** da una gráfica por factor y otra para su interacción, cuyos puntos son el efecto de cada combinación más allá del de los dos factores, centrados en 0; entonces cada combinación necesita el mismo número de valores.
- **Binomial (defectuosos en muestras de un tamaño)**: una fila por muestra con su número de defectuosos en **Conteos**, y el **Tamaño de muestra** que comparten todas. La gráfica muestra la proporción de cada muestra.
- **Poisson (defectos contados por muestra)**: una fila por muestra con su número de defectos en **Conteos**.

Admite hasta 100 grupos o muestras. El resultado da una tabla con el centro y el valor crítico h de cada gráfica y, para cada gráfica, sus puntos con sus límites y si cada uno queda fuera. Con grupos del mismo tamaño h es exacto, el valor que las tablas del análisis de medias imprimen con tres dígitos, y StatLab lo calcula para cualquier α con su propia integración, ajustada a mpmath; con tamaños desiguales, y en la gráfica de interacción, es la cota de Šidák, un poco más amplia. Los datos binomiales y de Poisson usan la aproximación normal, y el resultado avisa cuando n·p̄ o n(1 − p̄) es 5 o menos, o el conteo medio es menor que 5. El [artículo de Aprende sobre el análisis de medias](https://statlab.cc/es/aprende/analisis-de-medias/) desarrolla un ejemplo, y la [página de fórmulas](https://statlab.cc/es/aprende/formulas/) da los límites.

### Prueba de varianzas iguales {#test-for-equal-variances}

**Estadísticas › ANOVA › Prueba de varianzas iguales…** pregunta si dos o más grupos comparten una misma dispersión: máquinas, cabezales o proveedores comparados por su consistencia, o una revisión antes de que el ANOVA de un factor combine sus varianzas. Acomoda los datos como para el ANOVA de un factor: las mediciones en **Respuesta** con la columna que nombra el grupo de cada fila en **Factor**, o una columna por grupo sin factor. Admite hasta 30 grupos, cada uno con al menos dos valores.

La desviación estándar de cada grupo viene con un **intervalo de Bonferroni**, cada uno al 1 − α/k para que los k se cumplan juntos al **Nivel de confianza**. Además:

- Por omisión, para cualquier forma de los datos, la **prueba de comparaciones múltiples** compara cada par de grupos con la prueba de Bonett, manteniendo en α la probabilidad de cualquier diferencia falsa, y le da a cada grupo un segundo intervalo: dos grupos cuyos intervalos no se traslapan difieren. Junto a ella va la **prueba de Levene**, con desviaciones respecto a la mediana de cada grupo (la forma de Brown–Forsythe).
- **Suponer datos normales** da en su lugar la **prueba de Bartlett** (la prueba F con dos grupos), con intervalos de chi-cuadrada, y la de Levene. La prueba de Bartlett es más potente con datos normales, pero engaña con colas pesadas o un valor atípico.

El resultado dice qué pares difieren. Los intervalos y las pruebas reproducen el documento técnico de Banga y Fox (2013) con sus hornos y las pruebas de Bartlett y de Levene del e-Handbook con sus diámetros de engranes, y cada otro caso se calcula con mpmath a 40 dígitos. El [artículo de Aprende sobre la prueba de varianzas iguales](https://statlab.cc/es/aprende/prueba-de-varianzas-iguales/) desarrolla un ejemplo, y la [página de fórmulas](https://statlab.cc/es/aprende/formulas/) da las pruebas.

### Gráficas de efectos principales y de interacción {#factor-plots}

**Estadísticas › ANOVA › Gráfica de efectos principales…** y **Estadísticas › ANOVA › Gráfica de interacción…** muestran qué les hacen los ajustes de un experimento a un resultado, como la corriente, el tiempo de soldadura y la fuerza a la resistencia de una soldadura. Elige una o más **Respuestas** (una gráfica por cada una) y los **Factores**: columnas cuyos valores nombran el nivel de cada fila, números o texto, hasta 9 factores con 50 niveles como máximo cada uno. Una fila cuenta cuando su respuesta y cada factor tienen un valor.

- **La gráfica de efectos principales** dibuja, para cada factor, la respuesta media en cada uno de sus niveles, todos en una misma escala con la media general punteada: entre más inclinada la línea, más mueve ese factor el resultado. Las tablas dan el conteo y la media de cada nivel, y el rango de cada factor (la media más grande menos la más pequeña), del más grande al más pequeño.
- **La gráfica de interacción** dibuja, para cada par de factores, la media de cada combinación: el primer factor abajo y una línea por cada nivel del segundo. Las líneas paralelas indican que cada factor actúa por su cuenta; las líneas lejos de ser paralelas, o que se cruzan, indican que el efecto de uno depende del otro. **Dibujar cada par en ambos sentidos** agrega cada par con los factores intercambiados. Las tablas dan la media de cada combinación, y para factores de dos niveles en un experimento balanceado (cada combinación corrida las mismas veces) la lectura da el efecto de interacción de cada par.

Ninguna de las dos gráficas tiene prueba, y con datos desbalanceados la media de un nivel mezcla los efectos de los otros factores; la lectura lo dice. Las medias se comprueban contra fracciones exactas, y contra el experimento de soldadura que resuelve el [artículo de Aprende sobre la gráfica de efectos principales](https://statlab.cc/es/aprende/grafica-de-efectos-principales/), que [Ayuda › Ejemplos](#examples) también abre.

### Modelo lineal general {#general-linear-model}

Para comparar los niveles de varios factores a la vez, con datos desbalanceados (unas combinaciones corridas más veces que otras) o con una cantidad medida que también mueve el resultado: **Estadísticas › ANOVA › Modelo lineal general…** toma:

- **Respuesta**: la columna numérica que se compara.
- **Factores**: columnas cuyos valores son grupos, texto o números, como proveedor, horno o turno; al menos uno, con a lo sumo 50 niveles cada uno.
- **Covariables**: columnas numéricas opcionales que cambian de fila en fila, como el contenido de vidrio de un material; su efecto se quita antes de comparar los niveles (análisis de covarianza).
- **Términos**: **Efectos principales** (cada factor y covariable por sí solo), **Interacciones de dos factores** (también cada par de factores) o **Factorial completo** (todas las interacciones de hasta cuatro factores, por omisión).
- **Medias ajustadas** y **Comparaciones de Tukey**: las medias ajustadas de cada factor y cada interacción con sus intervalos, y los niveles de cada factor comparados por pares.
- **Comparar las medias de un factor con un control (Dunnett)**: opcionalmente uno de los factores, cuyas medias ajustadas se comparan cada una con la de su **Nivel de control**, como el proveedor o el ajuste actual; en **Buscar niveles**, di si cuenta cualquier diferencia o solo una media mayor o una menor, como en el [ANOVA de un factor](#one-way-anova).
- **Nivel de confianza**, **Gráficas de residuos** y **Predecir las filas que tienen todos los predictores pero no la respuesta**, como en [Ajustar modelo de regresión](#fit-regression).

Cada factor se codifica (1, 0, −1), así que un coeficiente es la desviación de un nivel respecto al promedio de los niveles de su factor. El análisis de varianza da la suma de cuadrados **ajustada** de cada término, lo que agrega después de todos los demás, con su prueba F: la prueba que hay que leer, porque no depende del orden de los términos. Una segunda tabla da las sumas de cuadrados **secuenciales**, en el orden covariables, factores, interacciones. Las **medias ajustadas** pesan igual todos los niveles de los demás factores y fijan cada covariable en su media, así que un diseño desbalanceado o una covariable dispareja no las inclinan: responden qué daría cada nivel si todo lo demás fuera igual. Las **comparaciones de Tukey** prueban cada par de medias ajustadas de un factor con intervalos que se cumplen todos juntos, y agrupan los niveles con letras: los niveles que no comparten letra difieren. Las **comparaciones de Dunnett** hacen la pregunta más estrecha de qué niveles difieren de uno, así que necesitan menos datos para responderla. Su valor crítico es exacto cuando las correlaciones de las diferencias tienen estructura de producto: siempre con dos o tres niveles comparados en ambos sentidos, con cualquier número en un diseño balanceado o con un solo factor, y por lo general con cuatro. Con cinco niveles o más y una covariable o combinaciones disparejas casi nunca la tienen; ahí, en vez de un valor aproximado, el resultado lo dice y no da ninguno, y las comparaciones de Tukey siguen valiendo. Cuando una combinación de niveles nunca se corrió, su interacción no se puede estimar, y el resultado no da ni las medias ajustadas ni las comparaciones. StatLab resuelve el ajuste en aritmética doble-doble y el rango estudentizado con su propia integral; sus números se comprueban contra los ejemplos resueltos de Montgomery y el [artículo de Aprende](https://statlab.cc/es/aprende/modelo-lineal-general/), y [Ayuda › Ejemplos](#examples) ajusta el factorial completo del experimento de soldadura por puntos.

### MANOVA {#manova}

Cuando las mismas piezas dan varias mediciones que se mueven juntas, probar cada una por separado puede pasar por alto una diferencia repartida entre todas, y probar muchas aumenta las falsas alarmas. **Estadísticas › ANOVA › MANOVA…** las compara a la vez. Toma:

- **Respuestas**: de 2 a 20 columnas numéricas medidas en las mismas piezas; las filas con un valor faltante en cualquiera se dejan fuera.
- **Factores**, **Covariables** y **Términos**, como en el [modelo lineal general](#general-linear-model).
- **Medias ajustadas, y los niveles de cada factor comparados por pares**, **El análisis de varianza de cada respuesta** y **Matrices de sumas de cuadrados y productos cruzados, y las correlaciones del error**: qué más mostrar; todas vienen marcadas.

Para cada término el resultado da los cuatro estadísticos habituales, la lambda de Wilks, la traza de Lawley y Hotelling, la traza de Pillai y la raíz mayor de Roy, con sus pruebas F, y dice cuáles son exactas y cuáles aproximadas, con s, m y n. Suelen coincidir; cuando no, la traza de Pillai es la más segura con dispersiones distintas, y la de Roy es una cota que hace ver un resultado más seguro de lo que es. Después vienen los valores y vectores propios, que muestran qué mezcla de las respuestas separa los niveles, las pruebas F de cada respuesta, los pares de niveles comparados en todas las respuestas a la vez con la T² de Hotelling, y las correlaciones entre las respuestas una vez quitados los factores. No todos los programas dan la prueba F de Roy ni las comparaciones por pares; los detalles dicen cómo se calcula cada una. El [artículo de Aprende](https://statlab.cc/es/aprende/manova/) trabaja un ejemplo, y los números se comprueban con los ejemplos de Johnson y Wichern, fracciones exactas y mpmath. [Ayuda › Ejemplos](#examples) compara los cafés claros, oscuros y descafeinados de una tostaduría en seis calificaciones de cata a la vez.

### Modelo de efectos mixtos {#mixed-model}

Cuando unos factores son ajustes que elegiste y otros solo una muestra de muchos (cinco lotes de todos los que vendrán, los días, los operadores), **Estadísticas › ANOVA › Modelo de efectos mixtos…** compara los ajustes de una forma que también vale para los lotes por venir, y mide cuánto da cada fuente de dispersión. Toma:

- **Respuesta**: la columna numérica que se quiere explicar.
- **Factores fijos** (hasta 50 niveles cada uno) y **Factores aleatorios** (al menos uno, hasta 600 niveles entre todos los términos aleatorios), y **Covariables** numéricas.
- **Factores anidados**: qué factor pertenece a cuál, cuando cada lote es de un solo proveedor, o cada probeta de un solo lote. **Agregar un factor anidado** agrega una fila.
- **Términos**: **Efectos principales**, **Interacciones de dos factores** (por omisión), **Factorial completo**, o **Elegir los términos uno por uno**, que lista todos los términos para marcarlos. Un término que contiene un factor aleatorio es aleatorio. Un término aleatorio con una sola fila en cada combinación no se distingue del error, y el cuadro de diálogo lo dice: déjalo fuera.
- **Estimar las varianzas por** máxima verosimilitud restringida (REML, por omisión) o máxima verosimilitud, y **Probar los términos fijos por** el método de Kenward y Roger (por omisión) o el de Satterthwaite.
- **Medias ajustadas de los términos fijos**, **Comparaciones de Tukey de las medias de cada factor fijo**, **Nivel de confianza**, **Gráficas de residuos** y **Predecir las filas que tienen todos los predictores pero no la respuesta**, donde un factor aleatorio puede tener un nivel que los datos no tienen: un lote nuevo.

El resultado da la varianza de cada término aleatorio con su parte del total, dibujada en barras, su error estándar, intervalo y prueba Z; las pruebas F de los términos fijos, cada una con los grados de libertad que los datos sostienen; los coeficientes; el efecto de cada nivel aleatorio; y las medias, comparaciones, predicciones y gráficas de residuos pedidas. Una varianza estimada en 0 no tiene prueba ni intervalo, y el resultado dice que eso no prueba que no haya. Con pocos niveles la prueba Z de una varianza casi nunca la muestra, así que lee su intervalo. Con datos balanceados y ninguna varianza en 0 los resultados son los del análisis de varianza clásico; sus números se comprueban contra estudios publicados, contra aritmética de 40 dígitos a partir de las definiciones y contra el [artículo de Aprende](https://statlab.cc/es/aprende/modelo-de-efectos-mixtos/).

### Tablas: recuento, tabulación cruzada y chi-cuadrada {#tables}

Los comandos de **Estadísticas › Tablas** cuentan categorías, tipos de defecto, motivos, turnos, proveedores o números enteros pequeños, y resumen mediciones según ellas. Cada columna de categorías puede tener números o texto; una celda vacía se deja fuera y se cuenta como faltante.

- **Recuento de variables individuales…** cuenta cada categoría de una o más **Variables**, en orden (los números por valor, el texto alfabéticamente), con **Mostrar porcentajes** y **Mostrar conteos y porcentajes acumulados**. No tiene prueba; es donde empiezan una [diagrama de Pareto](#pareto) o una prueba de bondad de ajuste.
- **Tabulación cruzada y chi-cuadrada…** cuenta las filas por dos columnas a la vez: las categorías **Para filas** al costado y **Para columnas** arriba, con totales. **Frecuencias** es una columna con cuántas veces se vio cada fila, para datos ya contados; sin ella, cada fila cuenta una vez. **Porcentajes** agrega una tabla con los porcentajes de cada fila, de cada columna o del total; **Mostrar conteos esperados**, **Mostrar la contribución de cada celda a chi-cuadrada** y **Mostrar residuos estandarizados y ajustados** agregan sus tablas. Las pruebas preguntan si las dos variables son independientes (cada fila tiene los mismos porcentajes por columna): la chi-cuadrada de Pearson y la de razón de verosimilitud, con (filas − 1)(columnas − 1) grados de libertad, y para una tabla de 2 × 2 también la prueba exacta de Fisher. Un residuo ajustado más allá de ±2, más o menos, marca una celda que tiene claramente más, o menos, de lo que espera la independencia. La lectura avisa cuando un conteo esperado es menor que 5, y de nuevo cuando uno es menor que 1, ya que entonces la aproximación de chi-cuadrada puede ser burda.
- **Prueba de bondad de ajuste de chi-cuadrada…** pregunta si unos conteos siguen proporciones fijadas de antemano. Sus datos son **Conteos observados, una categoría por fila**, con **Nombres de las categorías** de otra columna si quieres, o **Una columna de categorías, un artículo por fila**, que primero cuenta. Las **Proporciones de prueba** son **Iguales**, **Proporciones específicas (que suman 1)** o **En proporción a conteos históricos**, como los conteos de cada defecto del mes pasado, de una columna con un valor por categoría. Da el conteo esperado y la contribución de cada categoría, y chi-cuadrada con (categorías − 1) grados de libertad; la lectura avisa cuando más del 20% de los conteos esperados son menores que 5.
- **Estadísticas tabuladas…** da la cantidad, la media, la desviación estándar o cualquiera de 14 **Estadísticos** de las **Columnas por resumir**, hasta 20 columnas numéricas, para cada categoría **Para filas**, o para cada combinación con una segunda columna **Para columnas** y una tercera **Para capas**. Los márgenes (**Todos**) se calculan de las propias filas, no de las celdas, así que los grupos más grandes pesan más. Describe los grupos y no prueba nada: el [ANOVA de un factor](#one-way-anova) o el [modelo lineal general](#general-linear-model) dice si sus medias difieren. El [artículo de Aprende](https://statlab.cc/es/aprende/estadisticas-tabuladas/) resuelve un ejemplo por línea y turno.

Los estadísticos se calculan con números enteros exactos donde los conteos lo permiten, así que un conteo cercano a su esperado conserva sus dígitos, y las colas de Fisher se suman hacia afuera desde la tabla observada. Las referencias son los [artículos de Aprende sobre la tabulación cruzada](https://statlab.cc/es/aprende/tabulacion-cruzada-y-chi-cuadrada/) y [la prueba de bondad de ajuste](https://statlab.cc/es/aprende/prueba-de-bondad-de-ajuste-de-chi-cuadrada/), y mpmath a 30 dígitos. [Ayuda › Ejemplos](#examples) cuenta los rechazos de un turno, prueba los defectos de esta semana contra los del mes pasado, cruza los tipos de defecto con los turnos y tabula el peso de las tapas por cavidad en los defectos de moldeo.

### Pruebas no paramétricas {#nonparametrics}

Los comandos de **Estadísticas › No paramétricas** comparan medianas y revisan secuencias sin suponer que los datos siguen una distribución normal. Trabajan con el orden de los valores (sus rangos), así que una lectura disparatada o una forma sesgada casi no los mueven. Úsalos cuando una [prueba de normalidad](#normality) falla en una muestra pequeña, o cuando los datos ya son rangos o calificaciones; con datos normales, las [pruebas de medias](#means-tests) y el [ANOVA de un factor](#one-way-anova) ven una diferencia real con menos valores.

- **Prueba de los signos de 1 muestra…** cuenta los valores por encima y por debajo de una **Mediana hipotética** en cada una de las **Muestras**, y da el valor p binomial exacto sea cual sea el tamaño de la muestra. Su intervalo de confianza para la mediana toma dos de los valores ordenados, así que no puede dar el nivel exacto: muestra el intervalo justo por debajo del nivel, el que queda justo por encima y, entre ellos, un intervalo interpolado al nivel, cada uno con su confianza. Deja la mediana vacía para mostrar solo los intervalos.
- **Wilcoxon de 1 muestra…** también prueba una mediana, con los rangos de las distancias a ella, y supone que los valores se reparten de forma simétrica a su alrededor. La estimación es la mediana de los promedios de Walsh (cada par de valores promediado), y el intervalo viene con la confianza que alcanza: exacta, y al menos el nivel pedido (el software de calidad habitual toma el nivel más cercano con una aproximación normal, así que los dos pueden diferir en un promedio de Walsh).
- **Mann-Whitney…** compara dos muestras independientes, **Muestra 1** y **Muestra 2**: W es la suma de rangos de la primera muestra, la estimación es la mediana de todas las diferencias entre un valor de la muestra 1 y uno de la muestra 2, y el intervalo es para esa diferencia, con su confianza alcanzada exacta, como en Wilcoxon. Con empates da también el valor p ajustado por ellos.
- **Kruskal-Wallis…** compara las medianas de tres o más niveles, una **Respuesta** por una columna de **Factor**: la mediana, el rango medio y la z de cada nivel, y H con (niveles − 1) grados de libertad, ajustada por empates donde los hay.
- **Prueba de la mediana de Mood…** pregunta lo mismo con un conteo más simple: cuántos valores de cada nivel quedan en la mediana general o por debajo, y cuántos por encima, probado con chi-cuadrada. Resiste mejor los valores atípicos que Kruskal-Wallis, pero ve menos con datos limpios. Da la mediana de cada nivel con un intervalo de 95%.
- **Prueba de Friedman…** compara **Tratamientos** medidos en **Bloques**, como ajustes probados cada día o por cada operador: un valor por tratamiento y bloque, ordenados en rangos dentro de cada bloque, así que las diferencias entre bloques desaparecen. Da la suma de rangos y la mediana estimada de cada tratamiento, y S, ajustada por empates.
- **Prueba de corridas…** pregunta si una secuencia es al azar: cuenta las corridas de valores por encima y en o por debajo de un valor (la media de cada columna, salvo que des uno) contra el número que espera el azar. Pocas corridas sugieren agrupamiento o una tendencia; demasiadas, una alternancia, como dos flujos que se turnan.

Cada prueba da la aproximación que imprimen los paquetes comerciales, una normal con corrección por continuidad o chi-cuadrada, para poder comparar resultados; donde los tamaños lo permiten (cualquier tamaño en la prueba de los signos, hasta 400 valores en Wilcoxon, 100 en ambas muestras en Mann-Whitney, cualquier tamaño en la prueba de corridas) da también el valor p exacto, y la lectura toma ese. Los valores se ordenan exactamente, así que valores que solo difieren en su último dígito nunca empatan. Las referencias son los ejemplos resueltos de los artículos de Aprende ([prueba de los signos](https://statlab.cc/es/aprende/prueba-de-los-signos/), [Wilcoxon](https://statlab.cc/es/aprende/prueba-de-wilcoxon/), [Mann-Whitney](https://statlab.cc/es/aprende/prueba-de-mann-whitney/), [Kruskal-Wallis](https://statlab.cc/es/aprende/prueba-de-kruskal-wallis/), [mediana de Mood](https://statlab.cc/es/aprende/prueba-de-la-mediana-de-mood/), [Friedman](https://statlab.cc/es/aprende/prueba-de-friedman/) y [corridas](https://statlab.cc/es/aprende/prueba-de-corridas/)) y conteos exactos en números enteros. [Ayuda › Ejemplos](#examples) hace una prueba de los signos y una de corridas con los diámetros de flecha, Wilcoxon y Mann-Whitney con los pesos de llenado, Kruskal-Wallis y la mediana de Mood con los proveedores de resina, y la prueba de Friedman con las soldaduras por puntos.

### Pruebas de equivalencia {#equivalence}

Una prueba usual solo puede no encontrar una diferencia, y no encontrarla no es mostrar que no la hay: una muestra pequeña no encuentra casi nada. Los comandos de **Estadísticas › Pruebas de equivalencia** muestran lo contrario, que una diferencia es demasiado pequeña para importar. Antes de ver los datos, decide qué tan lejos aún cuenta como igual: el **Límite inferior** y el **Límite superior**, como ±1 g en un peso de llenado o de 0.8 a 1.25 para un cociente. Cada límite tiene su propia prueba t unilateral (TOST), y se muestra la equivalencia cuando ambas rechazan, que es cuando el intervalo de equivalencia queda dentro de los límites.

- **1 muestra…** compara la media de una **Muestra** con un **Objetivo**, desde una columna o desde su tamaño, media y desviación estándar; marca **Los límites son múltiplos del objetivo** para darlos como fracciones de él (0.05 para 5%).
- **2 muestras…** compara una **Muestra de prueba** con una **Muestra de referencia**, con los grados de libertad de Welch a menos que supongas varianzas iguales.
- **Pareada…** compara una medición de prueba y una de referencia de las mismas piezas, fila por fila, como un calibrador nuevo frente al de referencia.
- **Diseño cruzado 2×2…** compara dos tratamientos dados a cada **Sujeto** en dos **Periodo**s, la mitad en cada orden: la respuesta por columnas de sujeto, periodo y **Tratamiento**, y cuál tratamiento es el **Tratamiento de prueba**. Cada sujeto es su propio control, así que las diferencias entre sujetos se eliminan; también prueba el efecto del periodo y un arrastre del primer periodo.

**Qué comparar** es la diferencia (prueba − referencia) o, para 2 muestras y pareada, el cociente (prueba / referencia), por el método de Fieller o por transformación logarítmica, que compara medias geométricas; los límites de un cociente son mayores que 0. La **Hipótesis alternativa** es equivalencia (entre los límites), no inferioridad (arriba del límite inferior) o no superioridad (debajo del límite superior). El resultado da la estimación con su error estándar, el intervalo de equivalencia al nivel de confianza y, para la equivalencia, el intervalo al 100(1 − 2α)%, las dos pruebas unilaterales con sus valores p, y una lectura que dice si se muestra la equivalencia. Las referencias son los ejemplos resueltos de los artículos de Aprende ([1 muestra](https://statlab.cc/es/aprende/prueba-de-equivalencia-de-1-muestra/), [2 muestras](https://statlab.cc/es/aprende/prueba-de-equivalencia-de-2-muestras/), [pareada](https://statlab.cc/es/aprende/prueba-de-equivalencia-pareada/) y [diseño cruzado 2×2](https://statlab.cc/es/aprende/prueba-de-equivalencia-diseno-cruzado/)) y cada caso calculado con mpmath a 30 dígitos. [Ayuda › Ejemplos](#examples) muestra el cabezal 2 en su objetivo y los dos cabezales sin equivalencia mostrada en los pesos de llenado, el calibrador que coincide con el micrómetro en los diámetros de ejes, y capuchones de electrodo nuevos equivalentes a los actuales en un ensayo cruzado en las soldaduras.

### Potencia y tamaño de muestra {#power}

Antes de tomar datos, **Estadísticas › Potencia y tamaño de muestra** responde cuántas piezas necesita una prueba, o qué puede encontrar una muestra dada. Elige la prueba que harás: **Z de 1 muestra…**, **t de 1 muestra…**, **t de 2 muestras…**, **t pareada…**, **1 proporción…**, **2 proporciones…**, **1 varianza…**, **2 varianzas…** o **ANOVA de un factor…**. No hacen falta datos en la hoja. Llena dos de **Tamaños de muestra**, los efectos y **Valores de potencia**, cada uno una lista de números separados por espacios, y deja el tercero vacío: StatLab lo calcula para cada par de los valores que diste. La potencia es la probabilidad de encontrar el efecto si es real, como 0.9.

- **El efecto** es una **Diferencia** en las unidades de la medición para las pruebas t y Z, con la **Desviación estándar** que esperas de datos anteriores o de un piloto; las **Proporciones de comparación** frente a la **Proporción hipotética** (1 proporción) o la **Proporción del segundo grupo** (2 proporciones); **Cocientes** de desviaciones estándar o de varianzas para las pruebas de varianza (la prueba F para datos normales o la de Levene); y las **Mayores diferencias entre medias** con el **Número de niveles** para el ANOVA de un factor.
- **Los tamaños de muestra** son por grupo cuando hay dos o más.
- La **Hipótesis alternativa** y el **Nivel de significancia** (como 0.05) son los de la prueba que harás.

El resultado da una tabla de tamaños, efectos y potencias (con la potencia real junto al objetivo cuando calcula el tamaño, ya que el menor tamaño entero alcanza el objetivo o lo pasa apenas), una curva de potencia para cada tamaño de muestra con los valores que diste marcados, y una lectura. Las pruebas t usan la distribución t no central y el ANOVA de un factor la F no central, ambas calculadas por StatLab mismo para que las colas lejanas conserven sus dígitos; las proporciones usan la aproximación normal, y las varianzas las distribuciones chi-cuadrada y F o la aproximación normal de Levene. Las referencias son los ejemplos resueltos de los artículos de Aprende ([Z de 1 muestra](https://statlab.cc/es/aprende/tamano-de-muestra-z-1-muestra/), [t de 1 muestra](https://statlab.cc/es/aprende/tamano-de-muestra-t-1-muestra/), [t de 2 muestras](https://statlab.cc/es/aprende/tamano-de-muestra-t-2-muestras/), [t pareada](https://statlab.cc/es/aprende/tamano-de-muestra-t-pareada/), [1 proporción](https://statlab.cc/es/aprende/tamano-de-muestra-1-proporcion/), [2 proporciones](https://statlab.cc/es/aprende/tamano-de-muestra-2-proporciones/), [1 varianza](https://statlab.cc/es/aprende/tamano-de-muestra-1-varianza/), [2 varianzas](https://statlab.cc/es/aprende/tamano-de-muestra-2-varianzas/) y [ANOVA de un factor](https://statlab.cc/es/aprende/tamano-de-muestra-anova-un-factor/)), las tablas de Cohen, y cada caso calculado con mpmath a 30 dígitos. [Ayuda › Ejemplos](#examples) planea los siguientes estudios de cada proyecto: cuántos frascos pesar, ejes medir, piezas inspeccionar y lotes de resina probar.

Dos comandos más dimensionan un estudio que estima en lugar de probar:

- **Tamaño de muestra para estimación…** encuentra cuántas unidades necesita un intervalo para quedar dentro de un margen de error, o los márgenes que da un número de unidades. Elige **Qué estimar** (una media, una proporción, una tasa, una desviación estándar o una varianza), da su valor **de planeación** de datos anteriores o de un piloto, luego **Márgenes de error** o **Tamaños de muestra**, el **Intervalo** (bilateral, o un límite inferior o superior) y el nivel de confianza. Los intervalos son los que reporta StatLab: t para una media (z si **La desviación estándar es conocida**), el intervalo exacto (Clopper-Pearson) para una proporción, el intervalo exacto de Poisson para una tasa sobre unidades de una **Longitud de observación** dada, y ji cuadrada para una desviación estándar o una varianza, cuyos márgenes abajo y arriba difieren.
- **Tamaño de muestra para intervalos de tolerancia…** dimensiona un intervalo que debe contener al menos un **Porcentaje mínimo de la población en el intervalo** con la confianza que elijas, sin ser innecesariamente ancho: debe cubrir más que uno de los **Porcentajes máximos aceptables** solo con una pequeña **Probabilidad de cubrir más que el máximo** (0.05). Da el tamaño de muestra más chico para el método normal y para el no paramétrico (con estadísticos de orden, para cualquier distribución), o, con **Tamaños de muestra**, el máximo que permite cada uno y la confianza que alcanza el intervalo no paramétrico. La cobertura del método normal se calcula con la integral de Odeh, Chou y Owen (bilateral) o con la t no central (unilateral).

Sus referencias son ejemplos resueltos publicados, los artículos de Aprende de [estimación](https://statlab.cc/es/aprende/tamano-de-muestra-para-estimacion/) e [intervalos de tolerancia](https://statlab.cc/es/aprende/tamano-de-muestra-intervalos-de-tolerancia/), y cada caso calculado con mpmath a 30 dígitos. [Ayuda › Ejemplos](#examples) pregunta cuántos ejes fijarían su media más de cerca y qué podría prometer un intervalo de tolerancia de 30 o 100 frascos.

Dos más dimensionan un experimento:

- **Diseño factorial de 2 niveles…** y **Diseño de Plackett-Burman…** encuentran cuántas réplicas de un diseño muestran un efecto, el cambio en la media de un factor de su nivel bajo a su nivel alto, con la potencia que quieres. Da el **Número de factores**, las **Corridas** de una réplica (el factorial completo o una fracción, con su resolución, o de 12 a 48 corridas para Plackett-Burman) y, para un factorial, los **Términos del modelo** (la vista previa dice cuántos efectos estima una vez unidos los alias), y luego dos de **Réplicas**, **Efectos** y **Valores de potencia**. **Puntos centrales por bloque**, **Cada réplica es un bloque** e **Incluir un término de curvatura en el modelo** fijan los grados de libertad que quedan para el error, como los tendrá el análisis; la **Desviación estándar** es la de corridas con los mismos ajustes. La potencia es la de la prueba t bilateral, de la t no central; un diseño sin nada para el error no tiene.

Sus referencias son las tablas de los artículos de Aprende del [factorial](https://statlab.cc/learn/sample-size-2-level-factorial-design/) y de [Plackett-Burman](https://statlab.cc/learn/sample-size-plackett-burman-design/), cada valor que imprimen, y cada caso calculado con mpmath a 30 dígitos. [Ayuda › Ejemplos](#examples) pregunta cuántas copias del 2³ de las soldaduras mostrarían un efecto de 0.3 kN, y qué necesita un tamizado de siete ajustes de soldadura.

### Remuestreo {#resampling}

**Estadísticas › Remuestreo** se apoya en los propios datos en lugar de una fórmula o una curva normal:

- **Bootstrap de 1 muestra…** remuestrea con reemplazo cada una de las **Muestras**, tantos valores como tiene, el **Número de remuestras** de veces (10,000 de forma predeterminada), y calcula el **Estadístico** cada vez: la media, mediana, desviación estándar, varianza, suma, mínimo o máximo. La dispersión de esos resultados da el error estándar bootstrap del estadístico, y su parte central su intervalo percentil, bilateral o un límite inferior o superior, al nivel de confianza que elijas.
- **Bootstrap de 2 muestras…** hace lo mismo para la diferencia entre las medias o medianas de la **Muestra 1** y la **Muestra 2** (la primera menos la segunda), remuestreando cada muestra por su lado.
- **Prueba de aleatorización…** pregunta si las medias o medianas de dos muestras difieren más de lo que daría el azar: si no importara de qué muestra salió cada valor, cualquier división de los valores en grupos de los mismos tamaños sería igual de probable. De forma predeterminada prueba todas las divisiones cuando son a lo más un millón, más o menos, lo que da un valor p exacto; si no, o si eliges **Mezclas al azar**, mezcla los valores el número de remuestras de veces y da el valor p con su error estándar.

Cada resultado muestra el estadístico observado, un histograma de los estadísticos remuestreados con el valor observado y los extremos del intervalo marcados, y una lectura. La **Semilla** (2026 de forma predeterminada) fija los sorteos, así que la misma semilla da el mismo resultado cada vez, en la app, el reporte y Mostrar código, cuyo Python saca los mismos números con `default_rng` de NumPy. Las referencias son los ejemplos resueltos de los tres artículos de Aprende ([bootstrap de 1 muestra](https://statlab.cc/es/aprende/bootstrap-de-1-muestra/), [bootstrap de 2 muestras](https://statlab.cc/es/aprende/bootstrap-de-2-muestras/) y [prueba de aleatorización](https://statlab.cc/es/aprende/prueba-de-aleatorizacion/)), y las divisiones exactas contadas en fracciones exactas de Python. [Ayuda › Ejemplos](#examples) aplica el bootstrap a las medianas y dispersiones de los pesos de llenado, y prueba sus cabezales por aleatorización.

### Gráficas de control {#control-charts}

Una gráfica de control dibuja una medida del proceso en orden de tiempo, con una línea central y límites de control a 3 desviaciones estándar de cada lado. Los puntos dentro de los límites, sin ningún patrón, muestran solo variación por causas comunes: el proceso es estable ("está bajo control estadístico"), así que se puede predecir lo que producirá. Un punto fuera de un límite, o un patrón como una racha larga de un lado, señala una causa especial que vale la pena encontrar. Los límites de control salen de la propia variación del proceso, no de la especificación; si lo producido cumple la especificación lo responde un [análisis de capacidad](#capability).

Las gráficas están en **Estadísticas › Gráficas de control**:

| Submenú | Gráficas | Para |
| --- | --- | --- |
| Gráficas de variables para subgrupos | Xbarra-R, Xbarra-S, Xbarra, R, S | mediciones tomadas en subgrupos pequeños, como 5 piezas cada hora |
| Gráficas de variables para individuos | I-MR, de individuos, de rango móvil | una medición a la vez |
| Gráficas de atributos | P, NP, C, U | conteos de unidades defectuosas o de defectos |
| Gráficas ponderadas en el tiempo | Promedio móvil, EWMA, CUSUM | cambios pequeños y duraderos de la media, un valor a la vez o en subgrupos ([más](#time-weighted-charts)) |

Cada diálogo pide las columnas a graficar (una gráfica por columna), las [etapas y los valores conocidos](#stages) opcionales y las [pruebas de causas especiales](#special-causes) a aplicar; al principio está marcada la prueba 1. El resultado tiene:

- **La gráfica**: los puntos unidos por líneas, la línea central en verde y los límites en rojo, rotulados a la derecha (LCS, LC y LCI: límite de control superior, línea central, límite de control inferior). Un punto que falla una prueba es un cuadro rojo con el número de la prueba encima. Señala un punto para ver su valor, sus filas de la hoja y las pruebas que falla. Las gráficas de dos paneles (Xbarra-R, Xbarra-S, I-MR) los apilan sobre el mismo eje de tiempo.
- **Estimaciones**: para cada etapa, el número de puntos, la media (o la proporción o la tasa) y la desviación estándar, marcadas "(conocido)" cuando tú las diste.
- **Límites de control**: el LCI, la línea central y el LCS de cada panel por etapa. Cuando los tamaños de subgrupo varían, los límites también, y la tabla da su rango.
- **Pruebas de causas especiales**: los puntos que fallan cada prueba, numerados desde 1 (o nombrados por el identificador de su subgrupo).
- Una lectura en palabras, un glosario, **Mostrar código** y un lugar en los reportes, como todo análisis.

Los límites y las pruebas se revisan contra los ejemplos publicados del e-Handbook of Statistical Methods de NIST/SEMATECH y contra valores calculados por separado. StatLab calcula exactas las constantes d2, d3 y c4 en lugar de leerlas de las tablas usuales de 3 decimales, así que un límite puede diferir de un cálculo a mano en la quinta cifra significativa.

### Gráficas para subgrupos {#subgroup-charts}

**Gráfica Xbarra-R**, **Xbarra-S**, **Xbarra**, **R** y **S…** dibujan las medias (Xbarra), los rangos (R) o las desviaciones estándar (S) de los subgrupos. En **Cómo están los datos**, elige:

- **Todas las observaciones en una columna**, y luego un **Tamaño del subgrupo** (cada subgrupo son filas consecutivas de ese tamaño, y si el último queda más corto se conserva) o **Identificadores de subgrupo en una columna** (un subgrupo nuevo empieza donde cambia el identificador, como un número de lote o una fecha).
- **Un subgrupo por fila, en varias columnas**: elige 2 columnas o más, y cada fila es un subgrupo.

Los valores faltantes se quitan de su subgrupo, así que los subgrupos pueden ser de distinto tamaño. La media del proceso μ es la media de todas las observaciones. La desviación estándar σ dentro de los subgrupos sale del método elegido en **Estimar σ dentro de los subgrupos con**:

- **Rbarra**, el rango promedio (el predeterminado de las gráficas Xbarra-R y R): el rango de cada subgrupo dividido entre d2 para su tamaño, promediado con pesos d2²/d3², así que los subgrupos más grandes cuentan más.
- **Sbarra**, la desviación estándar promedio (el predeterminado de las gráficas Xbarra-S y S): la desviación estándar de cada subgrupo dividida entre c4, promediada con pesos c4²/(1 − c4²).
- **Desviación estándar combinada** (la predeterminada de la gráfica Xbarra): la raíz de la varianza combinada, dividida entre c4(d + 1), donde d son sus grados de libertad.

Solo los subgrupos de 2 valores o más cuentan para σ; un subgrupo de un valor tiene un punto en la gráfica Xbarra pero ninguno en la R o la S. Para un subgrupo de n valores:

| Gráfica | Línea central | Límites |
| --- | --- | --- |
| Xbarra | μ | μ ± 3σ/√n |
| R | d2·σ | d2·σ ± 3·d3·σ, no menos de 0 |
| S | c4·σ | c4·σ ± 3·σ·√(1 − c4²), no menos de 0 |

d2 y d3 son la media y la desviación estándar del rango de n valores de una distribución normal, en unidades de σ; c4 es la media de la desviación estándar muestral, en unidades de σ.

### Gráficas para individuos {#individuals-charts}

**Gráfica I-MR…**, **Gráfica de individuos…** y **Gráfica de rango móvil…** dibujan mediciones sueltas (I) y el rango móvil (MR), la diferencia absoluta entre cada valor y el anterior. μ es la media de los valores, y σ es el rango móvil promedio dividido entre d2 = 1.128 (el d2 para 2 valores). Los límites de la gráfica I son μ ± 3σ. La línea central de la gráfica MR es d2·σ y sus límites d2·σ ± 3·d3·σ, no menos de 0. Un rango móvil necesita sus dos valores, así que un valor faltante deja un hueco en la gráfica MR. Un rango móvil nunca abarca dos etapas, así que el primer punto de cada etapa no tiene.

### Gráficas de atributos {#attributes-charts}

Las gráficas de atributos dibujan conteos, una fila por subgrupo:

| Gráfica | Dibuja | Línea central | Límites |
| --- | --- | --- | --- |
| P | la proporción defectuosa, conteo/n | p̄ = total de defectuosos / total inspeccionado | p̄ ± 3·√(p̄(1 − p̄)/n), entre 0 y 1 |
| NP | el número de defectuosos | n·p̄ | n·p̄ ± 3·√(n·p̄(1 − p̄)), entre 0 y n |
| C | el número de defectos | c̄, el conteo medio | c̄ ± 3·√c̄, no menos de 0 |
| U | defectos por unidad, conteo/n | ū = total de defectos / total de unidades | ū ± 3·√(ū/n), no menos de 0 |

Para las gráficas P, NP y U, da los **Tamaños de subgrupo** n: **El mismo para todas las filas**, o **En una columna**. En una gráfica U el tamaño es el número de unidades inspeccionadas y puede tener decimales, como metros cuadrados de tela. Una fila con el conteo o el tamaño faltante, o con tamaño 0, se deja fuera. Cuando los tamaños varían, los límites se abren y se cierran: un subgrupo más chico tiene límites más amplios.

### Pruebas de causas especiales {#special-causes}

Las pruebas buscan patrones poco probables cuando solo actúan causas comunes. Su numeración sigue la convención del software de calidad común, con la prueba 2 en 9 puntos:

| Prueba | Un punto falla cuando completa |
| --- | --- |
| 1 | 1 punto a más de 3 desviaciones estándar de la línea central |
| 2 | 9 puntos seguidos del mismo lado de la línea central |
| 3 | 7 puntos seguidos, todos subiendo o todos bajando (6 pasos en el mismo sentido) |
| 4 | 15 puntos seguidos, alternando arriba y abajo (14 pasos) |
| 5 | 2 de 3 puntos a más de 2 desviaciones estándar de la línea central (del mismo lado) |
| 6 | 4 de 5 puntos a más de 1 desviación estándar de la línea central (del mismo lado) |
| 7 | 15 puntos seguidos a menos de 1 desviación estándar de la línea central (de cualquier lado) |
| 8 | 8 puntos seguidos a más de 1 desviación estándar de la línea central (de cualquier lado) |

Las 8 se aplican a las gráficas Xbarra e I; las gráficas R, S, MR, P, NP, C y U usan las pruebas 1 a 4. Aquí una desviación estándar es la de cada punto, como σ/√n en una gráfica Xbarra, así que las zonas siguen a los límites cuando los tamaños varían. Falla el punto que completa un patrón, y también cada punto siguiente mientras el patrón continúa: un décimo punto seguido de un lado también falla la prueba 2. El rótulo sobre un punto que falla lista todas las pruebas que falla.

Donde las descripciones de las pruebas dejan una elección, StatLab:

- cuenta un punto justo sobre la línea central en ningún lado, así que corta una racha para la prueba 2;
- trata dos valores iguales seguidos como ni subiendo ni bajando, así que cortan una racha para las pruebas 3 y 4; la prueba 3 cuenta 6 subidas o 6 bajadas, así que su racha abarca 7 puntos, y la prueba 4 cuenta 14 pasos alternados en 15 puntos, como lo hace el software de calidad habitual;
- marca un punto en las pruebas 5 y 6 solo cuando ese mismo punto está más allá de la zona;
- empieza cada prueba de nuevo en cada etapa, y se salta los puntos faltantes, así que una racha sigue a través de un hueco.

### Etapas y valores conocidos {#stages}

Elige una columna en **Etapas** para partir una gráfica donde el proceso cambió, como antes y después de una mejora. Una etapa nueva empieza donde cambia el valor de la columna; cada etapa tiene su propia línea central y sus límites, calculados con sus propios datos, una línea punteada donde empieza y su nombre arriba. En una gráfica para subgrupos, la etapa toma el valor de la primera fila de cada subgrupo.

En **Valores conocidos**, da valores para usar en lugar de las estimaciones, como límites fijados con un periodo estable (límites históricos): una media y una desviación estándar para las gráficas de variables, una proporción defectuosa (entre 0 y 1) para las gráficas P y NP, un conteo medio para las gráficas C y un conteo medio por unidad para las gráficas U. Deja un campo vacío para estimarlo con los datos. Escribe un valor para todas las etapas, o uno por etapa separados por espacios, con `*` para una etapa a estimar: con 2 etapas, `10 *` fija la media de la primera etapa en 10 y estima la de la segunda. Con coma decimal, separa los valores con espacios o con punto y coma.

### Gráficas ponderadas en el tiempo {#time-weighted-charts}

Una gráfica de siempre juzga cada punto por sí solo, así que puede no ver durante decenas de puntos un cambio de la media de alrededor de una desviación estándar. **Estadísticas › Gráficas de control › Gráficas ponderadas en el tiempo** junta cada punto con los anteriores y detecta ese cambio mucho antes:

- **Gráfica de promedio móvil…** dibuja la media de los últimos **Amplitud** puntos (3 al inicio); sus primeros límites son más anchos, porque promedian menos puntos.
- **Gráfica EWMA…** dibuja un promedio móvil ponderado exponencialmente: cada punto suma una parte **λ** (0.2 al inicio) de la media más nueva a 1 − λ del último promedio, empezando en el objetivo; sus límites se abren desde el primer punto hasta un ancho fijo.
- **Gráfica CUSUM…** lleva dos sumas acumuladas, de cuánto queda cada media arriba del objetivo menos una holgura **k**, y abajo de él, cada una volviendo a 0, en desviaciones estándar de una media; una suma que pasa **h** (4 al inicio) señala un cambio. Dibuja la suma superior y la inferior, debajo de cero, en dos gráficas, y nombra el punto donde cada suma pasó h por primera vez, el punto donde empezó su subida y la nueva media que indica.

Cada una toma una columna, con **Tamaño de subgrupo** (1 para un valor a la vez) o una columna de **ID de subgrupo**. Da el **Objetivo** μ₀ al que debe trabajar el proceso (vacío toma la media de los datos) y la **Desviación estándar** σ si la conoces (vacía la estima dentro de los subgrupos, por la desviación estándar combinada, Rbarra o Sbarra, o para valores individuales por el rango móvil promedio entre 1.128). **L** fija a cuántas desviaciones estándar están los límites del promedio móvil y de la EWMA (3 al inicio). Los puntos fuera de los límites van en rojo y se nombran en una tabla de todos los puntos. Las pruebas de causas especiales no se aplican: cada punto reutiliza los anteriores, así que las rachas y los patrones son de esperar. Las fórmulas están en la página de fórmulas de Aprende; los resultados se comprueban contra los ejemplos resueltos de Montgomery y la EWMA del e-Handbook.

### Gráficas para muestras grandes, corridas cortas y variación entre/dentro {#special-charts}

Algunos procesos rompen los supuestos de las gráficas ordinarias, que entonces marcan casi todos los puntos o no se pueden dibujar. **Estadísticas › Gráficas de control** tiene cinco gráficas para ellos:

- **Gráficas de atributos › Gráfica P′ de Laney…** y **Gráfica U′ de Laney…** toman los mismos conteos y **Tamaños de subgrupo** que las gráficas P y U. Con muestras de cientos o miles, los límites de las gráficas P y U son tan estrechos que la variación ordinaria de una muestra a otra parece un problema; estas miden cuánto varían de verdad las muestras, σ_z, el rango móvil promedio de los puntajes z de las muestras entre 1.128, y ensanchan (o estrechan) los límites según ella. σ_z = 1 da la gráfica ordinaria. Puedes dar la proporción o tasa y σ_z si los conoces.
- **Gráficas de variables para individuos › Gráfica Z-MR…** grafica corridas cortas de partes distintas en una línea: da la **Columna de partes** que nombra la parte de cada fila, y cada valor se convierte en cuántas desviaciones estándar queda de la media de su propia parte, así que todas las partes comparten una gráfica alrededor de 0 con límites en ±3, y una gráfica de rangos móviles de los puntajes z. La **Desviación estándar** es la misma para todas las partes, relativa al tamaño (sobre los logaritmos, para una dispersión que crece con el tamaño de la parte), por parte o por corrida; columnas de **Medias conocidas** y **Desviaciones estándar conocidas** pueden darlas parte por parte.
- **Gráficas de variables para subgrupos › Gráfica I-MR-R/S (entre/dentro)…** grafica las medias de los subgrupos en una gráfica I, con límites según cuánto se mueven de verdad las medias de un subgrupo al siguiente, sus rangos móviles en una gráfica MR, y los rangos o desviaciones estándar dentro de cada subgrupo en una gráfica R o S. Conviene a subgrupos que difieren un poco por naturaleza (lotes, cavidades, bobinas), donde una gráfica Xbarra marca casi todos los puntos, y reporta las desviaciones estándar dentro, entre y total.
- **Gráficas de variables para subgrupos › Gráfica de zonas…** da a cada punto (una media de subgrupo, o un valor individual) un puntaje según su zona, 0 dentro de una desviación estándar del centro, 2 dentro de dos, 4 dentro de tres y 8 más allá, suma los puntajes mientras los puntos siguen de un lado, y señala cuando el total llega a 8: una regla en lugar de las ocho pruebas. **Puntajes de las zonas** fija los cuatro puntajes, y **Volver a empezar el puntaje después de una señal** lo reinicia.

Las gráficas para subgrupos toman los datos como las de Shewhart (una columna con un **Tamaño del subgrupo** o **Identificadores de subgrupo en una columna**, o un subgrupo por fila) y estiman σ dentro de los subgrupos por Rbarra, Sbarra o la desviación estándar combinada. Las pruebas de causas especiales se aplican como en las gráficas ordinarias (las pruebas 1 a 4 a las de Laney y dentro de subgrupos, la prueba 1 a las de rangos móviles). Las fórmulas están en la página de fórmulas de Learn; los resultados se comprueban con el ejemplo resuelto de cada artículo de Learn.

### Gráficas para eventos poco frecuentes y para varias variables a la vez {#rare-multivariate-charts}

Dos clases de procesos necesitan gráficas propias. **Estadísticas › Gráficas de control › Gráficas de eventos poco frecuentes** grafica eventos demasiado raros para contarlos por muestra, por cuánto pasa entre uno y otro:

- **Gráfica G…** toma una columna con las oportunidades entre eventos (procedimientos, piezas, días sin ninguno), en orden. Los intervalos siguen una distribución geométrica con la probabilidad de un evento p = 1/(ḡ + 1), o la **Probabilidad de un evento por oportunidad** que des; la línea central es su mediana y los límites dejan Φ(−K) en cada cola, la cola de una gráfica normal más allá de **K** desviaciones estándar (3), así que el límite inferior suele ser 0. Los puntos bajos son la alerta: intervalos cortos significan eventos más frecuentes.
- **Gráfica T…** toma una columna con los tiempos entre eventos. Su **Distribución** es una Weibull ajustada por máxima verosimilitud (o con la **Forma de Weibull** y la **Escala de Weibull** que des), o exponencial, con el tiempo medio de los datos o dado.

Ambas toman **Puntos que fijan las líneas**, cuántos de los primeros puntos estiman los parámetros (todos si se deja vacío), y la prueba 1 (un punto más allá de un límite) y la prueba 2 (K puntos seguidos de un lado de la línea central, 9 por omisión).

**Estadísticas › Gráficas de control › Gráficas multivariadas** vigila de 2 a 10 mediciones relacionadas con un solo estadístico, así que un cambio en cómo se mueven juntas se ve aunque cada una por sí sola parezca bien. Cada una toma las **Variables**, un **Tamaño del subgrupo** (1 para observaciones individuales), cuántos de los primeros puntos estiman las medias y la covarianza, o las **Medias** y la **Matriz de covarianzas** si se conocen:

- **Gráfica T²…** grafica la T² de Hotelling, la distancia al cuadrado de cada punto a la media en unidades de la covarianza. Su límite superior deja por encima la **Tasa de falsas alarmas** α (0.00135): de la distribución beta para los puntos que fijan la media y la covarianza (fase I), de la F para los puntos posteriores (fase II), de la ji cuadrada cuando se conocen; da **Observaciones detrás de los valores dados** para juzgar puntos nuevos contra medias y una covarianza estimadas antes.
- **Gráfica de varianza generalizada…** grafica el determinante |S| de la matriz de covarianzas de cada subgrupo, que crece cuando las variables se dispersan más o dejan de moverse juntas, con límites a K desviaciones estándar de |S| alrededor de su media; los subgrupos necesitan al menos un valor más que las variables.
- **Gráfica MEWMA…** grafica el promedio ponderado exponencialmente de las desviaciones de la media, con peso **λ** (0.1), como una T² en unidades de su propia covarianza, contra un límite **h**, dado o hallado para que un proceso estable corra en promedio la **Longitud promedio de racha bajo control** (200) antes de una falsa alarma.

Cada resultado lista todos los puntos con su valor y los que pasan los límites, y en las gráficas multivariadas cuánto se movió cada variable en cada punto, para ver cuál causó una señal. Las fórmulas están en la página de fórmulas de Learn; los resultados se comprueban con el ejemplo resuelto de cada artículo de Learn.

### Gráfica de control de aceptación {#acceptance-chart}

Cuando un proceso se corre a propósito, como cuando se gasta una herramienta o envejece un baño, y solo importa la especificación, una gráfica común marca cada hora del corrimiento. **Estadísticas › Gráficas de control › Gráfica de control de aceptación…** fija sus líneas a partir del **Límite inferior de especificación** y el **Límite superior de especificación** (o solo uno): toma los datos como la gráfica Xbarra (una columna en subgrupos de un tamaño o por una columna de ID, o un subgrupo por fila) con la **Desviación estándar (σ)** dada o estimada dentro de los subgrupos (**Método**: desviación estándar combinada, Sbarra o Rbarra; el rango móvil promedio para valores individuales), la **Fracción aceptable fuera de un límite p₁ (%)** (0.1%) y el **Riesgo de falsa alarma α** (0.05).

Los niveles aceptables del proceso quedan z(p₁)σ dentro de cada límite, y los límites de control de aceptación z(α)σ/√n más afuera, así que un promedio justo en un nivel aceptable cruza una línea solo α de las veces. Da una **Fracción rechazable fuera de un límite p₂ (%)** y un **Riesgo de no detectarla β** (0.1) y el resultado también da el tamaño de subgrupo que cumple ambos riesgos. Lista la media de cada subgrupo, sus límites y las piezas por millón que su media dejaría fuera de la especificación, con las medias que cruzan una línea marcadas. Los números se comprueban con los remaches del [artículo de Learn](https://statlab.cc/learn/acceptance-control-chart/), y [Ayuda › Ejemplos](#examples) grafica los diámetros de los ejes.

### Precontrol {#pre-control}

El precontrol deja que un operador lleve un proceso capaz directamente con su especificación, con un instrumento y tres colores en lugar de una gráfica. **Estadísticas › Herramientas de causa dominante › Precontrol…** toma una columna de **Lecturas en orden de producción**: las piezas sueltas de cada calificación y luego las dos piezas consecutivas de cada muestra. Da el **Límite inferior de especificación** y el **Límite superior de especificación**; con un solo límite da también un **Objetivo** (con solo un límite superior puede quedar vacío para 0, como en planitud o cabeceo).

El verde es la mitad central de la tolerancia, entre las líneas de precontrol a un cuarto de ella de cada límite; el amarillo, los cuartos exteriores; el rojo, más allá de los límites (con un límite, la línea queda a medio camino entre el objetivo y el límite). La producción empieza tras cinco verdes seguidas; una amarilla reinicia la cuenta, y una segunda amarilla seguida o una roja piden un ajuste. Después cada par continúa cuando ambas son verdes o una es amarilla, ajusta cuando ambas son amarillas del mismo lado y para cuando son amarillas en lados opuestos (la dispersión creció) o alguna es roja; toda señal vuelve a la calificación. El resultado lista la zona de cada lectura y la decisión de cada paso con los conteos, grafica las lecturas sobre las bandas verde, amarilla y roja, compara los pares entre señales con los seis que busca el método, y da las probabilidades normales exactas de que un par continúe, ajuste o pare, y de que cinco verdes lleguen de inmediato, para un proceso centrado con Cpk de 1.00, 1.33, 1.67 y 2.00 y con la media y la desviación estándar de las propias lecturas. Las reglas siguen a Satterthwaite (1954) como las dan Bhote y Bhote en *World Class Quality*. Los números se verifican con los ejes del [artículo de Learn](https://statlab.cc/learn/pre-control/), y [Ayuda › Ejemplos](#examples) lleva el cabezal 1 de la llenadora contra los límites de la etiqueta.

### Capacidad del proceso {#capability}

Un análisis de capacidad compara la dispersión de un proceso con su especificación: cuánto de la tolerancia usa y cuántas partes por millón (PPM) caerían fuera. Supone un proceso estable y datos más o menos normales, así que revisa ambas cosas primero con una [gráfica de control](#control-charts) y una [prueba de normalidad](#normality), o usa el [resumen de capacidad](#capability-summary), que las muestra juntas.

**Estadísticas › Herramientas de calidad › Análisis de capacidad › Normal…** pide:

- **Cómo están los datos**: **Todas las observaciones en una columna**, con un **Tamaño del subgrupo** (1 para valores individuales en orden de tiempo) o **Identificadores de subgrupo en una columna**; o **Un subgrupo por fila, en varias columnas**, como en las [gráficas para subgrupos](#subgroup-charts).
- **Especificación**: el **Límite inferior de especificación** (LIE), el **Límite superior de especificación** (LSE) o ambos, y un **Objetivo** opcional, que debe quedar entre los límites. Con un solo límite, los índices miden la distancia a ese límite, y faltan Cp y Pp, que necesitan el ancho de la tolerancia.
- **Estimar σ dentro con**: para **Subgrupos de 2 o más valores**, la desviación estándar combinada (la predeterminada), Rbarra o Sbarra; para **Valores individuales**, el rango móvil promedio (el predeterminado), el rango móvil mediano o la raíz cuadrada de la MSSD. **Usar constantes de insesgamiento** divide la desviación estándar combinada y Sbarra entre c4, y la MSSD entre c4′.
- **Valores históricos** (opcional): una media, que reemplaza la media de la muestra en todos los índices, y una desviación estándar, que reemplaza σ dentro.
- **Dispersión del proceso, en desviaciones estándar**: 6 de forma predeterminada, así que Cp compara la tolerancia con 6σ.
- **Mostrar también**: **Intervalos de confianza de los índices** (bilaterales o cotas inferiores, con el nivel que elijas) y **Valores Z de referencia**.

El resultado tiene:

- **Datos del proceso**: los límites y el objetivo, la media de la muestra (y la media histórica si la diste), N, N*, el número de subgrupos y las desviaciones estándar general y dentro, marcadas "(histórico)" cuando diste σ.
- **Capacidad potencial (dentro)**: Cp, CPL, CPU y Cpk, con σ dentro, que mide la variación de corto plazo dentro de los subgrupos (o entre valores individuales vecinos).
- **Capacidad general**: Pp, PPL, PPU y Ppk con la desviación estándar general, que también incluye los cambios entre subgrupos, y Cpm cuando hay objetivo.
- **Desempeño**: partes por millón debajo del LIE, arriba del LSE y en total: observadas en los datos (un valor igual a un límite cuenta como dentro) y esperadas según la curva normal con cada desviación estándar.
- **El histograma de capacidad**: el histograma de los datos con las curvas normales de la desviación estándar general (continua) y dentro (punteada), y líneas punteadas en los límites (rojo) y el objetivo (verde).
- Una lectura en palabras, un glosario, **Mostrar código** y un lugar en los reportes, como en todo análisis.

Un Cpk menor que Cp indica que el proceso no está centrado; un Ppk bastante menor que Cpk indica que se mueve entre subgrupos más de lo que muestra su variación de corto plazo, así que lo siguiente es una gráfica de control. Un Ppk de 1.33 es un mínimo común, y los clientes suelen pedir 1.67 en características nuevas o críticas.

### Resumen de capacidad {#capability-summary}

**Estadísticas › Herramientas de calidad › Análisis de capacidad › Resumen de capacidad (normal)…** pide lo mismo, más las [pruebas de causas especiales](#special-causes) de sus gráficas de control, y muestra una sola figura con:

- **Gráficas de control**: Xbarra-R cuando el subgrupo más grande tiene hasta 8 valores, Xbarra-S arriba de eso, e I-MR para valores individuales. Su σ sale de Rbarra, Sbarra o el rango móvil promedio, como en Estadísticas › Gráficas de control, sin importar lo que elegiste para los índices; los valores históricos, si los diste, fijan también sus límites.
- **Los últimos 25 subgrupos** (u observaciones), cada valor sobre su subgrupo, para ver un cambio reciente.
- **El histograma de capacidad**.
- **Una gráfica de probabilidad normal** con la prueba de Anderson-Darling.
- **La gráfica de capacidad**: la dispersión del proceso (la media ± 3 desviaciones estándar, dentro y general) dibujada sobre la especificación.

Las tablas son las del análisis de capacidad normal, más la prueba de normalidad. Lee primero las gráficas de control: los índices solo predicen la producción futura si el proceso es estable.

### Cómo se calcula la capacidad {#capability-formulas}

Con la media μ (o la media histórica), σ dentro o general y la dispersión del proceso K (6 de forma predeterminada):

| Índice | Fórmula |
| --- | --- |
| Cp, Pp | (LSE − LIE) / (K·σ) |
| CPL, PPL | (μ − LIE) / (K/2·σ) |
| CPU, PPU | (LSE − μ) / (K/2·σ) |
| Cpk, Ppk | el menor de los dos |
| Cpm | min(T − LIE, LSE − T) / (K/2 · √(Σ(x − T)²/N)), con objetivo T |

La desviación estándar general es la desviación estándar muestral de siempre. σ dentro sale del método que elegiste:

- **Desviación estándar combinada**: la raíz cuadrada de la varianza combinada dentro de los subgrupos, dividida entre c4(d + 1), donde d son sus grados de libertad.
- **Rbarra** y **Sbarra**: el rango de cada subgrupo dividido entre d2 (o su desviación estándar dividida entre c4), promediados con los pesos de [Gráficas para subgrupos](#subgroup-charts).
- **Rango móvil promedio**: la media de los rangos móviles de 2 dividida entre d2 = 1.128. **Rango móvil mediano**: su mediana dividida entre 0.954. **Raíz cuadrada de la MSSD**: √(½·Σd²/m) sobre las m diferencias sucesivas d, dividida entre c4′. Un valor faltante corta un rango móvil.

Las PPM esperadas salen de las colas de la curva normal: 10⁶·Φ((LIE − μ)/σ) debajo y 10⁶·(1 − Φ((LSE − μ)/σ)) arriba. Z.LIE y Z.LSE son la distancia de cada límite a la media en desviaciones estándar, y Z.Bench es la proporción total esperada fuera de especificación escrita como un valor normal estándar (sin el corrimiento de 1.5). Los intervalos de confianza usan la distribución ji cuadrada para Cp, Pp y Cpm, y la aproximación normal de Bissell para Cpk y Ppk, con los grados de libertad de cada σ.

Estas elecciones coinciden con las predeterminadas del software de calidad común, y los resultados reproducen ejemplos publicados, como los anillos de pistón de Montgomery, y valores calculados de forma independiente. StatLab calcula c4′ de la MSSD de forma exacta, así que puede diferir del de una tabla en el tercer o cuarto decimal.

### Capacidad más allá de la normal {#capability-more}

El análisis normal supone un proceso en forma de campana medido en valores individuales o subgrupos. **Estadísticas › Herramientas de calidad › Análisis de capacidad** tiene seis más para otros casos; los de mediciones toman el mismo **Límite inferior de especificación** y **Límite superior de especificación** (basta uno):

- **No normal…** ajusta una **Distribución por ajustar** a una columna, lognormal (la predeterminada), Weibull, gamma, exponencial, de valor extremo mínimo o máximo, por máxima verosimilitud, y mide la variación con sus percentiles 0.135 y 99.865: Pp = (LSE − LIE)/(X₀.₉₉₈₆₅ − X₀.₀₀₁₃₅), y PPL y PPU desde la mediana, X₀.₅. Las PPM esperadas son la cola de la distribución ajustada más allá de cada límite. El estadístico de Anderson-Darling dice qué tan bien sigue cada ajuste a los datos; compáralo entre ajustes, mientras más bajo mejor.
- **No paramétrica…** no supone ninguna forma: los percentiles son los de los propios datos (interpolando entre los valores ordenados), y la parte fuera de los límites tiene una cota superior unilateral al **Nivel de confianza** que elijas (95%), de la distribución binomial. Necesita muchos valores: con menos de unos 1,000 los percentiles extremos son los propios valores extremos, así que los índices son aproximados.
- **Entre/dentro…** es para subgrupos que se desvían entre sí, como rollos o turnos: la σ entre subgrupos sale del rango móvil promedio de las medias de los subgrupos, menos la parte que explica la variación de dentro, la σ dentro de la desviación estándar combinada, Rbar o Sbar, y σ E/D = √(σ_entre² + σ_dentro²) da Cp y Cpk; Pp y Ppk usan la desviación estándar total, y los índices solo con la variación de dentro muestran lo que el proceso podría hacer sin la deriva.
- **Por lotes…** es para lotes que difieren de un modo que conviene quitar, como lotes de materia prima: un análisis de varianza de efectos aleatorios de un factor separa la varianza entre y dentro de los lotes, da el Ppk dentro de los lotes y en total, y la media, desviación estándar, Ppk y PPM esperadas de cada lote.
- **Binomial…** toma una columna de defectuosos y el tamaño de cada muestra (un número o una columna): el porcentaje defectuoso total con su intervalo exacto de Clopper-Pearson al **Nivel de confianza**, las PPM, la Z del proceso (el valor normal estándar del rendimiento) con su intervalo, una gráfica P, el porcentaje defectuoso acumulado, la tasa contra el tamaño de muestra y un histograma de los porcentajes de las muestras.
- **Poisson…** toma una columna de defectos y las unidades inspeccionadas en cada muestra: los defectos por unidad (DPU) con su intervalo exacto, el rendimiento e^(−DPU) y, si das las **Oportunidades de defecto en cada unidad**, los defectos por millón de oportunidades (DPMO), con una gráfica U y gráficas semejantes.

**Estadísticas › Herramientas de calidad › Transformación de Box-Cox…** busca la potencia λ que deja una columna lo más cerca posible de la normal, por la verosimilitud perfilada de (x^λ − 1)/λ (ln x en λ = 0), con su intervalo de 95%. **λ por usar** es **La mejor λ**, **La mejor λ redondeada a un valor sencillo** (la predeterminada: el múltiplo de 0.5 más cercano, siendo 0 el logaritmo) o **Una λ propia**, y los valores pasan a ser x^λ (ln x en 0). Con límites, los transforma también (intercambiándolos cuando λ es menor que 0) y da la capacidad normal de los valores transformados, con una prueba de normalidad de ellos. Los valores deben ser mayores que 0.

**Estadísticas › Herramientas de calidad › Identificación de distribución individual…** ajusta hasta 14 distribuciones (normal, lognormal, exponencial, Weibull, valor extremo mínimo y máximo, gamma, logística y loglogística, y las versiones de cinco de ellas con un umbral, un valor por debajo del cual no cae nada) y las transformaciones de Box-Cox y de Johnson a una columna, o a varias columnas tomadas juntas. De cada una da los parámetros, el estadístico de Anderson-Darling con su valor p, en las que tienen umbral la prueba de si ese umbral se justifica, los **Percentiles (%)** que pidas con sus intervalos y una gráfica de probabilidad, cuatro por panel. Úsala para elegir la distribución de un análisis de capacidad no normal: un valor p pequeño descarta una distribución y, entre las que quedan, elige la que además tenga sentido para lo que mides. Marca solo las que quieras comparar, o déjalas todas.

**Estadísticas › Herramientas de calidad › Transformación de Johnson…** busca una curva de Johnson (acotada, SB; lognormal, SL; o no acotada, SU) que convierta los valores en casi normales. Prueba 101 valores de z de 0.25 a 1.25 y conserva la curva con el mejor ajuste, si su valor p pasa el **Valor p que debe pasar una curva de Johnson** (0.1 de forma predeterminada); si ninguna lo pasa, o si los valores pasan como están, lo dice y no transforma nada. El resultado tiene la función con sus números, las gráficas de antes y después y el valor p contra z, y **Escribir los valores transformados en una columna nueva** los pone en la hoja cuando el análisis se ejecuta por primera vez. Los valores pueden ser negativos o 0.

**Estadísticas › Herramientas de calidad › Análisis de capacidad › Automatizada…** elige el método por ti y lo ejecuta. Prueba la normal, luego otras diez distribuciones, la transformación de Box-Cox y la de Johnson, siempre en el mismo orden, y usa la primera cuyo valor p sea mayor que la **α para elegir el método** (0.05 de forma predeterminada); si ninguna lo es, toma los percentiles de los propios datos. Cuando la normal falla, se juzga una vez más como valores registrados en los pasos de los propios datos, como 0.01 mm, pues un instrumento grueso repite valores y eso basta para que falle cualquier curva suave. La tabla de métodos muestra todos con su Ppk y por qué se pasó por alto o se dejó cada uno, para que veas cuánto depende la respuesta de la elección, y sigue la capacidad completa del método elegido. También dibuja la gráfica de control de los valores en orden de tiempo y dice si el proceso se ve estable, descontando las pocas falsas alarmas que da toda gráfica, porque ningún método describe un proceso que se mueve. Cuando el método usado pasa por poco y uno posterior ajusta mucho mejor, lo dice y da la calificación de los dos. Los valores van en una columna con un **Tamaño del subgrupo** (1 para valores sueltos) o una columna de identificadores, o un subgrupo por fila.

Cada resultado se explica en palabras sencillas y en detalle, como todo análisis, y se comprueba contra los ejemplos resueltos de los artículos de Aprende y valores calculados de forma independiente.

### Gráfica de corridas {#run-chart}

Una gráfica de corridas dibuja los valores en orden de tiempo alrededor de su mediana y prueba si el patrón parece aleatorio. No necesita límites de control ni datos normales, así que sirve para un primer vistazo a un proceso, o cuando hay muy pocos datos para una gráfica de control.

**Estadísticas › Herramientas de calidad › Gráfica de corridas…** toma los datos ordenados como en las [gráficas para subgrupos](#subgroup-charts): **Todas las observaciones en una columna**, con un **Tamaño del subgrupo** (1 para valores individuales en orden de tiempo) o **Identificadores de subgrupo en una columna**, o **Un subgrupo por fila, en varias columnas**. Con subgrupos, el **Punto de cada subgrupo** es **Su media** o **Su mediana**, y los valores del subgrupo aparecen detrás como puntos grises pequeños.

La línea central de la gráfica es la mediana de los puntos. Después vienen dos pruebas:

- **Corridas alrededor de la mediana**: una corrida es un tramo de puntos del mismo lado de la mediana. Muy pocas corridas sugieren **agrupamiento**, puntos juntos como cuando el proceso se desplaza; demasiadas sugieren **mezclas**, puntos que se alternan como cuando se juntan dos flujos. Un punto justo en la mediana cuenta como abajo de ella.
- **Corridas hacia arriba o hacia abajo**: una corrida es un tramo de pasos en la misma dirección. Muy pocas sugieren **tendencias**, una deriva; demasiadas sugieren **oscilación**, como cuando un proceso se ajusta demasiado seguido. Un paso a un valor igual cuenta como paso hacia abajo.

Cada prueba da el número de corridas, el número esperado si el orden fuera aleatorio, la corrida más larga (contada en puntos) y dos valores p, uno para cada tipo de desviación; un valor p menor que 0.05 merece investigarse. Los valores p usan la aproximación normal. Con m puntos arriba de la mediana y n en ella o abajo (N en total), el número esperado de corridas es 1 + 2mn/N, con varianza 2mn(2mn − N)/(N²(N − 1)); el número esperado de corridas hacia arriba o hacia abajo es (2N − 1)/3, con varianza (16N − 29)/90. La aproximación necesita unos 10 puntos o más, y la lectura avisa cuando hay menos.

### Diagrama de Pareto {#pareto}

Un diagrama de Pareto ordena los problemas por tamaño para que destaquen los pocos que más importan: barras de la categoría mayor a la menor y una línea del porcentaje acumulado, que se lee en el eje derecho.

**Estadísticas › Herramientas de calidad › Diagrama de Pareto…** pide:

- **Defectos o categorías**: una columna con una fila por defecto, cada una contada una vez, o una fila por categoría con su conteo en otra columna.
- **Frecuencias** (opcional): esa columna de conteos, o de costos para ordenar los problemas por dinero.
- **Variable de agrupación** (opcional): una gráfica por cada uno de sus valores, como cada turno o línea, en el orden en que los valores aparecen por primera vez en la hoja.
- **Juntar las categorías más pequeñas en Otros**: cuando el porcentaje acumulado pasa del porcentaje que indiques (95 de forma predeterminada), las categorías restantes comparten una barra, **Otros**, que va al final. Si sobra una sola categoría, conserva su nombre.

Las categorías con el mismo conteo conservan el orden en que aparecen por primera vez. Las filas sin categoría, o con una frecuencia faltante o negativa, se omiten, y la lectura dice cuántas son. Cada gráfica trae una tabla de conteos, porcentajes y porcentajes acumulados, y la lectura nombra las pocas categorías que suman el 80% del total, o dice cuando el problema está más repartido.

### Diagrama de causa y efecto {#cause-effect}

Un diagrama de causa y efecto (de espina de pescado) acomoda en grupos las causas posibles de un problema, para que un equipo las vea juntas y elija cuáles revisar con datos.

**Estadísticas › Herramientas de calidad › Diagrama de causa y efecto…** pide:

- **Efecto (el problema)**: se escribe en el cuadro de la cabeza del diagrama.
- **Ramas**: cada una con un nombre y una columna de la hoja que lista sus causas, una por fila. El diálogo empieza con los seis grupos habituales (Personal, Máquinas, Materiales, Métodos, Mediciones y Medio ambiente) o, si seleccionaste dos columnas o más, con esas columnas. Cambia el nombre de una rama, elige su columna o usa **Agregar una rama**, hasta 12. Una rama sin nombre toma el de su columna; una sin nombre ni columna se omite.
- **Omitir las ramas sin causas**: oculta las ramas cuya columna está vacía o no se eligió.

Las celdas vacías y las causas repetidas se omiten. En cada rama se dibujan hasta 12 causas; las demás se cuentan en el dibujo, y la tabla de abajo lista todas. El diagrama reúne ideas, no pruebas: revisa las causas probables con datos, por ejemplo con un [diagrama de Pareto](#pareto) o una [gráfica de corridas](#run-chart).

### Revisión de resolución de datos {#chunky-data}

Los datos registrados con muy poca resolución, como al 0.01 mm más cercano cuando el proceso varía unas milésimas, esconden la variación del proceso en el redondeo. Muchos rangos salen cero, los límites de control salen demasiado estrechos y las gráficas muestran señales que no son reales. Esta revisión, según Donald J. Wheeler, te dice si el incremento de medición es lo bastante fino para gráficas de control y capacidad.

**Estadísticas › Herramientas de calidad › Revisión de resolución de datos…** toma los datos ordenados como en la [gráfica de corridas](#run-chart), y un **Incremento de medición** opcional. Si lo dejas vacío, el incremento se encuentra en los datos como el máximo común divisor de las diferencias entre los valores (escritos con 12 cifras significativas, para que el ruido de punto flotante no lo reduzca); o escribe la resolución de tu instrumento, como 0.01. Escríbela también cuando las lecturas necesitan más de 12 cifras, como 1000000000.000001, porque esas cifras quedan fuera de la lectura.

Un rango es la diferencia de dos valores registrados, así que solo puede ser 0, 1, 2… veces el incremento. El resultado dibuja la gráfica de rangos (la de rangos móviles para valores individuales) con esos valores posibles como líneas punteadas, y cuenta cuántos quedan dentro de sus límites: desde cero, o desde el límite inferior para subgrupos de 7 o más, hasta el límite superior. Los límites son los de una gráfica R o MR a partir del rango promedio; cuando los subgrupos tienen tamaños distintos, cada tamaño tiene sus propios límites y su propio conteo. La regla de Wheeler lee el conteo:

| Rangos | Poca resolución | En el límite | Adecuada |
| --- | --- | --- | --- |
| Rangos móviles, y subgrupos de 2 | 3 o menos | 4 | 5 o más |
| Subgrupos de 3 o más | 4 o menos | 5 | 6 o más |

Un conteo menor que 3 (o 4) se reporta como muy poca resolución. Las tablas también dan el incremento, el número de valores distintos, σ dentro y el número de rangos cero. Si los datos tienen poca resolución, registra un decimal más o mide con un instrumento más fino antes de confiar en límites de control o índices de capacidad.

### Hoja de trabajo para estudio R&R {#gage-worksheet}

Planea el estudio del sistema de medición antes de que alguien tome el instrumento. **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Crear hoja de trabajo para estudio R&R…** escribe la hoja de corridas de un estudio cruzado en seis columnas nuevas después de tu última columna: **Orden de corrida**, **Orden estándar** (el lugar de la corrida en el orden estándar: ensayo por ensayo, cada operador a su turno, cada pieza a su turno), **Pieza** (numeradas 1, 2, 3…), **Operador**, **Ensayo** y una columna vacía para las lecturas. Elige:

- **Número de piezas**, **Número de operadores** y **Número de ensayos** (cuántas veces mide cada operador cada pieza): al menos 2 piezas, 1 operador y 1 ensayo, y como máximo 100,000 corridas.
- **Nombres de los operadores (opcional)**, separados por comas, uno por operador; si lo dejas vacío, son A, B, C y así.
- **Nombre de la columna de lecturas**.
- **Orden de las corridas**: barajar las piezas dentro de cada operador y ensayo (cada operador sigue midiendo todas las piezas a su turno, pero nadie puede saber qué pieza sigue; la opción habitual), barajar todas las corridas o mantener el orden estándar.
- **Semilla**: la misma semilla da de nuevo la misma hoja.

La vista previa muestra las primeras corridas. Toma las lecturas en el orden de corrida y escribe cada una en su fila; después ejecuta el [estudio cruzado](#gage-rr) o la [gráfica de corridas](#gage-run-chart) con las columnas Pieza, Operador y la de lecturas. Si puedes, oculta a los operadores el número de cada pieza. El [artículo de Aprende](https://statlab.cc/es/aprende/hoja-de-trabajo-estudio-rr/) dice cómo elegir las piezas y mantener el estudio ciego.

### R&R del sistema de medición (cruzado) {#gage-rr}

Antes de confiar en una gráfica o en un índice de capacidad, revisa que las mediciones mismas sean lo bastante buenas: un estudio R&R te dice cuánta de la variación que ves viene del sistema de medición (el instrumento y las personas que lo usan) y no de las piezas. En un estudio cruzado varios operadores miden las mismas piezas, por lo común 10 piezas, 3 operadores y 2 o 3 lecturas cada uno, en orden aleatorio.

**Estadísticas › Herramientas de calidad › Estudio del sistema de medición › R&R del sistema de medición (cruzado)…** toma los datos apilados, una lectura por fila:

- **Piezas**: la columna que nombra la pieza de cada lectura. Cada operador debe medir cada pieza el mismo número de veces.
- **Operadores (opcional)**: la columna que nombra quién tomó cada lectura; déjala vacía cuando una sola persona las tomó todas.
- **Datos de medición**: las lecturas.
- **Método**: **ANOVA**, que además estima la interacción pieza × operador y es el preferible, o **Xbarra y R**, el método manual a partir de los rangos. Con ANOVA, la interacción se quita y la tabla se ajusta de nuevo cuando su valor p es al menos el **nivel de significancia para quitar la interacción** (0.05).
- **Variación del estudio**: cuántas desviaciones estándar forman la variación del estudio, 6 por defecto (5.15 es una convención más antigua).
- **Especificación (opcional)**: los límites inferior y superior, uno de ellos o el ancho de la tolerancia, para el **%Tolerancia**.
- **Desviación estándar histórica (opcional)**: la desviación estándar del proceso según datos pasados. Cuando es al menos la del propio sistema, fija la variación total, así que el %Var. del estudio compara el sistema con todo el proceso y no con las piezas que te tocó elegir.

El resultado da las tablas de ANOVA, las componentes de varianza con su **%Contribución** y la evaluación del sistema: la desviación estándar de cada fuente, su variación del estudio, el **%Var. del estudio** y el %Tolerancia, con el **número de categorías distintas**, cuántos grupos de piezas puede distinguir el sistema. Las guías comunes consideran aceptable un R&R total menor que 10%, posiblemente aceptable de 10% a 30% según el uso, y no aceptable por encima de 30%, con 5 categorías distintas o más. Las gráficas muestran las componentes lado a lado, los rangos de cada operador (un punto sobre el límite es una pieza que ese operador no pudo leer de forma consistente) y sus promedios (aquí la mayoría de los puntos debería caer fuera de los límites, porque las piezas deberían diferir más que el error del sistema), las lecturas por pieza y por operador, y el promedio de cada operador para cada pieza. El [artículo de Aprende](https://statlab.cc/es/aprende/estudio-rr-cruzado/) resuelve un ejemplo paso a paso, y las fórmulas están en la [página de fórmulas](https://statlab.cc/es/aprende/formulas/).

### R&R del sistema de medición (anidado) {#gage-rr-nested}

Cuando medir destruye la pieza, como en una prueba de tensión, de jalón o de reventamiento, ningún operador puede medir una pieza que otro ya probó, así que el estudio cruzado de arriba no se puede hacer. En un estudio anidado cada operador prueba piezas propias, y cada "pieza" es un lote de especímenes hechos tan iguales como se pueda (lado a lado, de la misma barra o de la misma corrida), cuyos especímenes hacen las veces de las lecturas repetidas: por lo común 3 operadores, 5 piezas cada uno y 2 o 3 especímenes de cada una.

**Estadísticas › Herramientas de calidad › Estudio del sistema de medición › R&R del sistema de medición (anidado)…** toma los datos apilados, una lectura por fila:

- **Piezas**: la columna que nombra la pieza de cada lectura. Una pieza pertenece a un solo operador: numera las piezas de corrido (1 a 15) o de nuevo para cada operador (1 a 5); ambas se leen igual.
- **Operadores**: la columna que nombra quién probó cada espécimen. Cada operador debe probar el mismo número de piezas, cada una el mismo número de veces.
- **Datos de medición**: las lecturas.
- **Variación del estudio**, **Especificación (opcional)** y **Desviación estándar histórica (opcional)**: como en el [estudio cruzado](#gage-rr).

El resultado da la tabla de ANOVA anidado (los operadores probados sobre las piezas dentro de los operadores, las piezas sobre la repetibilidad, y sin interacción, porque ninguna pieza la prueban dos operadores), las componentes de varianza y la evaluación del sistema con el número de categorías distintas, que se leen como en el estudio cruzado, y las mismas gráficas, con las piezas etiquetadas con su operador. La repetibilidad incluye también cualquier diferencia real entre los especímenes de una pieza, así que hazlos tan iguales como puedas: el sistema mismo dispersa a lo sumo eso. El [artículo de Aprende](https://statlab.cc/es/aprende/estudio-rr-anidado/) resuelve un ejemplo paso a paso.

### R&R del sistema de medición ampliado {#gage-expanded}

Cuando en un estudio cambió algo más que las piezas y los operadores (dos instrumentos del mismo tipo, varias sujeciones, estaciones, laboratorios o días), o faltan algunas lecturas, los estudios cruzado y anidado de arriba no pueden con él. El estudio ampliado sí: reparte la variación entre todos sus factores.

**Estadísticas › Herramientas de calidad › Estudio del sistema de medición › R&R del sistema de medición ampliado…** toma los datos apilados, una lectura por fila:

- **Piezas**, **Operadores (opcional)** y **Datos de medición**: como en el [estudio cruzado](#gage-rr). Las piezas pueden leerse un número desigual de veces.
- **Otros factores**: hasta 8 columnas, de números o texto, para todo lo demás que haya cambiado.
- **Factores fijos**: marca aquellos cuyos niveles son todos los que hay, como las dos únicas estaciones de la planta. Los demás son aleatorios: una muestra de los muchos instrumentos, días o personas que la medición encontrará.
- **Factores del proceso**: marca aquellos cuyas diferencias son de las piezas, como las cavidades de un molde. Cuentan como variación de pieza a pieza y no en contra de la medición.
- **Factores anidados**: un factor y aquel en el que está anidado, cuando cada uno de sus niveles pertenece a un solo nivel del otro, como los operadores dentro de los laboratorios.
- **Modelo**: solo los factores, también sus interacciones de dos factores (lo predeterminado), todas las interacciones de hasta cuatro factores, o los términos que marques. Una interacción cuyo valor p sea al menos el **nivel de significancia para quitar la interacción** se deja fuera y el resto se ajusta otra vez; con 1 se quedan todas. Con una sola lectura de cada combinación, quita la interacción de todos los factores, porque no quedaría nada con que medir la repetibilidad.
- **Variación del estudio**, **Especificación (opcional)** y **Desviación estándar histórica (opcional)**: como en el estudio cruzado.

El resultado da el análisis de varianza con todos los términos y otra vez sin los que salen, lo que se espera de cada cuadrado medio, las componentes de varianza, la evaluación del sistema con una línea para cada término, el número de categorías distintas, las gráficas del estudio cruzado (cuando cada operador leyó cada una de sus piezas el mismo número de veces) y las medias de cada factor. Una prueba F marcada como aproximada no tenía un solo cuadrado medio contra el cual medirse, así que StatLab combina varios. La varianza de un factor que sale negativa cuenta como 0, y el resultado dice cuál fue. Con solo piezas y operadores y sin lecturas faltantes, los números son los del estudio cruzado o los del anidado. El [artículo de Aprende](https://statlab.cc/es/aprende/estudio-rr-ampliado/) resuelve un ejemplo paso a paso.

### EMP cruzado {#emp-crossed}

El método EMP de Wheeler (evaluación del proceso de medición) juzga los mismos datos cruzados por qué tan bien puede la medición seguir al proceso, sin especificación. **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › EMP cruzado…** toma:

- **Piezas**, **Operadores** y **Datos de medición**: como en el [estudio cruzado](#gage-rr); aquí la columna de operadores es obligatoria, con 2 o más operadores que miden cada uno cada pieza 2 o más veces.
- **Método**: ANOVA o Xbarra y R, para los componentes de varianza, y, con ANOVA, el **nivel de significancia** para quitar la interacción (0.05).
- **Probabilidad de una falsa alarma en las gráficas de decisión** (0.05): para el análisis de efectos principales (¿los operadores leen igual?) y de rangos medios (¿se repiten igual?).
- **Incremento de medición (opcional)**: el paso en que se registran las lecturas; vacío lo toma de los decimales de los datos.

El resultado da las tablas de ANOVA, los componentes de varianza y las estadísticas EMP: el error de prueba y reprueba (repetibilidad) y su error probable, el error típico de una lectura (la mitad de las lecturas caen dentro de él); la correlación intraclase, la parte de la variación de las lecturas que es de las piezas mismas, sin el sesgo de los operadores, con él y, cuando se conserva, con la interacción, cada una con su clase (primera desde 0.8, segunda desde 0.5, tercera desde 0.2, cuarta por debajo) y cuánto atenúa una señal en una gráfica de control; y la resolución efectiva, si el incremento está entre 0.22 y 2.2 errores probables, con el incremento recomendado. Cuatro gráficas revisan el estudio: la de repetibilidad (el rango de cada operador en cada pieza, o la desviación estándar desde 9 ensayos), la de señal a ruido (el promedio de cada pieza frente a límites dentro de los que lo mantendría solo el ruido de la medición), el análisis de efectos principales (el promedio de cada operador frente a límites de decisión; fuera indica que ese operador lee alto o bajo) y el análisis de rangos medios (la consistencia de cada operador). Una medición de primera o segunda clase sirve para vigilar el proceso; una de tercera clase todavía lo sigue pero no ve cambios pequeños; una de cuarta clase hay que arreglarla primero. El [artículo de Aprende](https://statlab.cc/es/aprende/emp-cruzado/) resuelve un ejemplo.

### Gráfica de corridas del sistema de medición {#gage-run-chart}

Antes de los números de un estudio del sistema de medición, mira sus lecturas. **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Gráfica de corridas del sistema de medición…** grafica cada lectura por pieza, las de cada operador en el orden en que se tomaron (el orden de las filas), una línea por operador, con un espacio entre piezas y una línea punteada en la media de todas las lecturas. Toma las mismas columnas que los estudios de arriba:

- **Piezas**: la columna que nombra la pieza de cada lectura.
- **Operadores (opcional)**: la columna que nombra quién tomó cada lectura; déjala vacía cuando una sola persona las tomó todas.
- **Datos de medición**: las lecturas.

El estudio no tiene que estar balanceado ni ser cruzado, así que los datos de un estudio anidado también se grafican. El resultado da el número de lecturas de cada pieza, su media y el rango de cada operador en ella (la mayor de sus lecturas de ella menos la menor), la media de cada operador y de cada ronda, y R̄, el rango promedio. Cuando cada operador leyó cada pieza el mismo número de veces, también da el límite superior D₄R̄ de la gráfica de rangos y nombra a cualquier operador y pieza cuyo rango esté sobre él: una repetición que difiere más de lo que explica el resto del estudio, así que revisa el registro de esa lectura. No tiene prueba: léela para ver piezas bien separadas frente a la dispersión de las repeticiones, operadores que se separan y una deriva entre la primera y la última ronda, y luego haz el estudio [cruzado](#gage-rr) o [anidado](#gage-rr-nested) para ponerles números. El [artículo de Aprende](https://statlab.cc/es/aprende/grafica-de-corridas-del-sistema-de-medicion/) lee un ejemplo.

### Linealidad y sesgo del sistema de medición {#gage-linearity}

Un instrumento puede repetir bien y aun así leer mal. **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Linealidad y sesgo del sistema de medición…** revisa un instrumento contra piezas de referencia cuyos valores verdaderos se conocen (patrones certificados, o piezas medidas en un laboratorio de calibración), por lo general cinco o más que cubran el rango en que se usa el instrumento, cada una leída varias veces en orden aleatorio. Una lectura por fila:

- **Valores de referencia**: el valor de referencia de cada lectura.
- **Lecturas**: lo que leyó el instrumento.
- **Variación del proceso (opcional)**: seis desviaciones estándar de tu proceso, para la linealidad, el %linealidad y el %sesgo.
- **Repetibilidad para las pruebas del sesgo**: **Rango muestral** (por defecto, como el manual MSA automotriz: el rango de cada referencia entre d₂*, y el rango promedio entre d₂* para el promedio cuando todas las referencias tienen el mismo número de lecturas) o **Desviación estándar muestral** (la desviación estándar de cada referencia, y la combinada para el promedio).

El sesgo de cada lectura es la lectura menos su referencia, calculado tal como están escritos los valores (así una lectura igual a su referencia tiene un sesgo de exactamente 0). El resultado ajusta una línea del sesgo contra el valor de referencia: una pendiente distinta de 0 significa que el sesgo cambia a lo largo del rango (la **linealidad** del instrumento), por lo general un error de escala o de ganancia; una ordenada con pendiente plana significa una diferencia constante, por lo general un error de cero. Prueba el sesgo promedio de cada referencia contra 0 con las lecturas de ese nivel, y el sesgo promedio de todas las lecturas con la repetibilidad de todos los niveles juntos. La gráfica muestra cada sesgo, el promedio de cada referencia, la línea ajustada con su banda de 95% y la línea sin sesgo: si esa línea queda dentro de la banda en todo el rango, el instrumento lee el valor verdadero. El [artículo de Aprende](https://statlab.cc/es/aprende/linealidad-y-sesgo-del-sistema-de-medicion/) desarrolla un ejemplo.

### Estudio tipo 1 del sistema de medición {#gage-type-1}

La revisión más sencilla de un instrumento, antes de un estudio R&R: un operador lee muchas veces una sola pieza de referencia de valor conocido, por lo general 25 o 50, sacándola y volviéndola a poner cada vez. **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Estudio tipo 1 del sistema de medición…** toma:

- **Lecturas de la pieza de referencia**: las lecturas, en el orden en que se tomaron.
- **Valor de referencia**: el valor verdadero de la pieza.
- **Tolerancia**: el ancho de la tolerancia, o ambos límites de especificación.
- **Parte de la tolerancia, porcentaje (K)**: 20 de forma predeterminada; algunas reglas de empresa toman 15.
- **Dispersión del instrumento (número de desviaciones estándar, L)**: 6 de forma predeterminada; algunas reglas de empresa toman 4.
- **Resolución (opcional)**: el paso más pequeño del instrumento.

El resultado da la media, la desviación estándar s, el sesgo (la media menos el valor de referencia) con una prueba t, **Cg** = (K% de la tolerancia)/(L·s), que compara la dispersión del instrumento con su parte de la tolerancia, y **Cgk**, que además le quita el sesgo a esa parte, con %Var = K/Cg y K/Cgk y la resolución como porcentaje de la tolerancia. Una regla común pide Cg y Cgk de al menos 1.33 y una resolución de no más del 5% de la tolerancia. La gráfica de corridas muestra las lecturas en orden entre las líneas referencia ± K/2 de la tolerancia, para ver derivas, saltos o atípicos durante el estudio. Un Cg que pasa con un Cgk que no pasa pide ajustar el instrumento contra su patrón, no un instrumento nuevo. El [artículo de Aprende](https://statlab.cc/es/aprende/estudio-tipo-1-del-sistema-de-medicion/) desarrolla un ejemplo.

### Estudio del sistema de medición por atributos {#gage-attribute}

Para un calibre que solo dice pasa o no pasa (un calibre de tapón, de herradura o de anillo pasa/no pasa, un probador de fugas con umbral fijo, una revisión visual contra un límite): piezas cuyos valores verdaderos se conocen por un instrumento mejor, alrededor del límite, cada una revisada muchas veces. El diseño del manual es de 8 piezas revisadas 20 veces cada una: una siempre rechazada, una siempre aceptada y 6 aceptadas algunas veces. **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Estudio del sistema de medición por atributos…** toma:

- **Piezas**: la columna que nombra cada pieza.
- **Valores de referencia**: el valor verdadero de cada pieza (el mismo en cada fila de una pieza).
- **Datos**: **Aceptaciones de cada pieza, una fila por pieza**, con la columna de **Aceptaciones** y las **Revisiones de cada pieza** (20 por omisión); o **La respuesta de cada revisión, una fila por revisión**, con la columna de **Respuestas** (dos respuestas, como Acepta y Rechaza) y la **Respuesta que significa aceptada**, como está escrita (las mayúsculas no importan).
- **El calibre revisa el**: **Límite inferior** (las piezas debajo de él deben fallar) o **Límite superior**.
- **Límite de especificación**: el valor del límite.
- **Prueba del sesgo**: **AIAG**, la prueba t del manual, que vale solo para su diseño, o **Regresión**, la prueba de la propia recta ajustada, para cualquier diseño.

La proporción de aceptaciones de cada pieza se mueve media cuenta hacia un medio y se convierte en una puntuación normal, y se ajusta una recta a las puntuaciones frente a los valores de referencia (sobre las piezas aceptadas algunas veces y la pieza nunca y la siempre aceptada más cercanas). El resultado da esa tabla, la recta con su R², el **sesgo** (el límite menos el valor que el calibre acepta la mitad de las veces; positivo quiere decir que el calibre cambia debajo del límite), el ancho entre 0.5% y 99.5% de aceptación y la **repetibilidad** (ese ancho dividido entre 1.08), la probabilidad de aceptar una pieza justo en el límite, y la prueba del sesgo: la t del manual = 31.3·|sesgo|/repetibilidad con 19 grados de libertad cuando el estudio tiene su diseño, o la prueba de regresión. La **curva de desempeño del calibre** dibuja la probabilidad de aceptación frente al valor de referencia, con la proporción de cada pieza y el límite, y una segunda gráfica las puntuaciones normales frente a la recta. Un sesgo con valor p menor que 0.05 pide ajustar el calibre; una repetibilidad ancha quiere decir que las piezas cerca del límite se miden mejor con un instrumento que dé un número. El [artículo de Aprende](https://statlab.cc/es/aprende/estudio-del-sistema-de-medicion-por-atributos/) trabaja un ejemplo.

### Análisis de concordancia de atributos {#attribute-agreement}

Para personas (o máquinas) que clasifican artículos en categorías a juicio: inspectores que dicen si una tapa pasa o se rechaza, calificadores que dan un grado de 1 a 5, auditores que clasifican un defecto. Cada evaluador califica cada muestra varias veces, en orden aleatorio y sin ver sus respuestas anteriores, y si se puede se conoce la calificación correcta de cada muestra por un experto o una prueba mejor. **Estadísticas › Herramientas de calidad › Análisis de concordancia de atributos…** toma, una calificación por fila:

- **Calificaciones**: cada calificación, texto o números, como Pasa y Rechaza o un grado.
- **Muestras**: la columna que nombra la muestra de cada calificación.
- **Evaluadores**: quién dio cada calificación. Cada evaluador debe calificar cada muestra el mismo número de veces.
- **Estándar conocido (opcional)**: la calificación correcta de cada muestra, la misma en cada fila de una muestra.
- **Las categorías tienen orden (grados)**: agrega los coeficientes de Kendall, que dan crédito por acercarse.
- **Nivel de confianza (%)**: para los intervalos (95 por omisión).

El resultado da, para cada evaluador, cuántas muestras calificó igual en todos sus intentos (**dentro de evaluadores**) y, con estándar, cuántas calificó bien en todos (**cada evaluador contra el estándar**); luego cuántas muestras calificaron igual todos los evaluadores (**entre evaluadores**) y en cuántas acertaron todas las calificaciones (**todos los evaluadores contra el estándar**). Cada porcentaje lleva su intervalo de confianza (unilateral cuando es 0% o 100%) y la kappa de Fleiss de cada categoría y global, con su error estándar, z y valor p; una kappa de 1 es concordancia perfecta, 0 no es más que el azar, y suele pedirse 0.9 o más; debajo de 0.7 hace falta capacitación o criterios más claros. Con categorías con orden agrega el coeficiente de concordancia de Kendall (dentro y entre) o la correlación de Kendall con el estándar. Con dos categorías y estándar, una tabla cuenta los errores de cada evaluador en ambos sentidos (piezas buenas dadas por malas y malas por buenas) y las muestras que calificó distinto en distintos intentos. Una gráfica muestra el porcentaje de cada evaluador dentro y contra el estándar con su intervalo. El [artículo de Aprende](https://statlab.cc/es/aprende/analisis-de-concordancia-de-atributos/) resuelve un ejemplo.

### Estudio VDA 5 {#vda-5}

Un cliente de la cadena automotriz puede pedir la capacidad de medición según VDA 5 o ISO 22514-7: todas las fuentes de duda de una medición sumadas en una sola incertidumbre y comparadas con la tolerancia. **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Estudio VDA 5…** toma un **Presupuesto de incertidumbre**, una fila por componente con su nombre, su **Etapa** (**Sistema de medición (MS)**, el instrumento en un patrón, o **Proceso de medición (MP)**, lo que agrega el uso real) y cómo se **Obtuvo**: una **Desviación estándar**, una **Incertidumbre expandida U** con su k (de un certificado de calibración), el **Semiancho de límites** hacia cada lado (sesgo, temperatura, forma), una **Resolución** o una **Repetibilidad**. **Agregar un componente** agrega filas. Opcionalmente, una columna de **Lecturas de un patrón** con su **Valor de referencia** agrega la repetibilidad y el sesgo del sistema. Da el **Límite inferior de especificación** y el **Límite superior de especificación**, o la **Tolerancia**, el **Factor de cobertura k** (2) y los Q_MS, Q_MP y resolución máximos permitidos (15%, 30% y 5%, valores comunes; tu cliente puede fijar otros).

Cada componente se vuelve una incertidumbre estándar (U/k, a/√3, RE/√12); de los componentes de resolución y repetibilidad solo cuenta el mayor. El resultado da el presupuesto con la parte de cada componente, u, U = k·u y Q = 2U/TOL del sistema y del proceso con sus veredictos, la parte de la tolerancia que ocupa la resolución, y la zona de conformidad, la especificación recortada por U_MP en cada extremo, donde una lectura demuestra que la pieza es buena. Los números se comprueban con el micrómetro del [artículo de Learn](https://statlab.cc/learn/vda-5-study/), y [Ayuda › Ejemplos](#examples) arma el presupuesto del micrómetro de los ejes.

### Intervalos de tolerancia {#tolerance-intervals}

Un intervalo de tolerancia es un rango que contiene por lo menos cierta parte de todos los valores que hace un proceso, como el 99% de sus piezas, con cierta confianza; un intervalo de confianza, en cambio, contiene solo la media. **Estadísticas › Herramientas de calidad › Intervalos de tolerancia…** toma **Muestras en columnas**, un intervalo para cada una, o **Datos resumidos** (el tamaño de la muestra, la media y la desviación estándar), con el **Porcentaje mínimo de la población en el intervalo** (95%), el **Nivel de confianza** (95%) y un **Intervalo bilateral**, **Límite inferior** o **Límite superior**.

El intervalo del método normal es la media ± k desviaciones estándar. Su k es exacto: para dos lados despeja la integral de Odeh, Chou y Owen, donde la mayoría de las tablas imprime la aproximación de Howe, un poco más angosta para muestras pequeñas; para un lado sale de la distribución t no central. El método no paramétrico no supone ninguna forma y toma los r-ésimos valores más pequeño y más grande, con la r más grande que aún alcanza la confianza; las muestras pequeñas no la alcanzan, y entonces el intervalo va del valor más pequeño al más grande con la confianza que sí alcanza. Con columnas el resultado agrega una prueba de normalidad de Anderson-Darling y un histograma con ambos intervalos, para saber en cuál confiar.

### Muestreo de aceptación {#acceptance-sampling}

Un plan de muestreo de aceptación decide con una muestra si se acepta un lote. **Estadísticas › Herramientas de calidad › Muestreo de aceptación…** trabaja **Por atributos**, contando defectuosos o defectos en n artículos y aceptando el lote con c o menos, o **Por variables**, midiendo n artículos contra un límite de especificación y aceptando el lote cuando la media queda por lo menos k desviaciones estándar dentro de él (**Desviación estándar** conocida o estimada con cada muestra).

Da el **Nivel de calidad aceptable, NCA (%)**, el porcentaje de defectuosos de un lote bueno, el **Nivel de calidad rechazable, NCR (%)**, uno que debe rechazarse, el **Riesgo del productor (α)** de rechazar un lote en el NCA (0.05) y el **Riesgo del consumidor (β)** de aceptar uno en el NCR (0.1). Por atributos la **Distribución** es **Binomial** (defectuosos en un lote grande), **Hipergeométrica** (defectuosos en un lote del **Tamaño del lote** que des) o **Poisson** (defectos por unidad, NCA y NCR en defectos por 100 unidades). **Crear un plan de muestreo** encuentra el plan más pequeño que cumple ambos riesgos; **Comparar planes propios** toma **Tamaños de muestra** y sus **Números de aceptación (c)** o **Distancias críticas (k)**.

El resultado da la probabilidad de cada plan de aceptar un lote en el NCA y en el NCR, los riesgos que de verdad corre y la curva característica de operación (OC). Con un tamaño de lote, los planes por atributos agregan la calidad promedio de salida (AOQ) cuando los lotes rechazados se seleccionan y se reemplazan sus defectuosos, la inspección total promedio (ATI) y el AOQL, la peor calidad de salida a largo plazo, con sus curvas.

### Calculadora de OEE {#oee}

La eficiencia general de los equipos (OEE) es la parte del tiempo planificado de una máquina que se convirtió en piezas buenas a su velocidad ideal: disponibilidad × rendimiento × calidad. **Estadísticas › Herramientas de calidad › Calculadora de OEE…** toma **Columnas, una fila por turno, día o línea**, o **Números de un periodo**: el **Tiempo de producción planificado**; las pérdidas de disponibilidad como **Tiempo de paro en una cifra** o **Averías y preparaciones por separado**; las **Paradas menores** si las registras; el **Tiempo de ciclo ideal**, una columna o un número para todas las filas; la **Cantidad total** y la **Cantidad buena**; y los **Rechazos de arranque** si los registras, con una columna opcional de **Nombres de las filas**. Di si los tiempos están en minutos, horas o segundos, y también el tiempo de ciclo ideal.

La disponibilidad es el tiempo de operación entre el tiempo planificado, el rendimiento el tiempo de ciclo ideal × la cantidad total entre el tiempo de operación, la calidad el tiempo ideal de las piezas buenas entre el del total (las buenas entre el total con un solo tiempo de ciclo), y la OEE su producto, el tiempo ideal de las piezas buenas entre el tiempo planificado. Las cifras globales salen de los tiempos y cantidades sumados, no de la media de las OEE de las filas. El resultado las da para todas las filas y para cada una, las pérdidas en unidades de tiempo y como parte del tiempo planificado (las seis grandes pérdidas, averías, preparaciones y ajustes, paradas menores, velocidad reducida, rechazos de arranque y rechazos de producción, cuando das sus partes), y barras desde el tiempo planificado hasta el tiempo plenamente productivo. Una fila más rápida que su tiempo de ciclo ideal se marca: un rendimiento mayor que 100% indica que el tiempo de ciclo dado es demasiado lento. Los números se verifican con la máquina empacadora del [artículo de Learn](https://statlab.cc/learn/oee-calculator/) y el ejemplo resuelto de Nakajima, y [Ayuda › Ejemplos](#examples) calcula una semana de turnos de la prensa de moldeo.

### Gráfica multi-vari {#multi-vari}

Antes de probar sospechosos uno por uno, un estudio multi-vari reduce la búsqueda a una familia de variación: ¿la salida cambia más a lo largo de una pieza, de pieza a pieza o de hora en hora? Toma unas cuantas piezas consecutivas en varios momentos, mide cada una en varios lugares, y **Estadísticas › Herramientas de calidad › Gráfica multi-vari…** toma:

- **Respuesta**: la columna numérica medida.
- **Factores, del más externo al más interno**: de 1 a 4 columnas, números o texto, cada una anidada en la anterior, como la hora, luego la pieza dentro de la hora, luego la posición en la pieza. Cada factor puede tener hasta 100 niveles.
- **Unir las**: **Medias** (lo habitual) o **Medianas**.

La gráfica dibuja cada valor en su lugar, con los niveles en filas bajo el eje, y une los centros de los niveles de cada factor dentro del factor de arriba, así que la familia que más se mueve resalta. El resultado da cada **familia** de variación con su rango promedio, la media de cada nivel y de cada celda y, cuando todas las celdas tienen el mismo número de valores, los **componentes de varianza** del modelo anidado de efectos aleatorios (un componente estimado por debajo de 0 se muestra como 0), cada uno con su parte del total. En palabras sencillas nombra la familia que domina y qué revisar después. El [artículo de Aprende](https://statlab.cc/learn/multi-vari-chart/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) pone la mayor parte de la variación de los diámetros de ejes en la hora.

### Gráfica de variabilidad {#variability-chart}

Una gráfica de variabilidad muestra cada valor bajo los niveles de 1 a 4 factores, como la gráfica multi-vari, para factores anidados o **cruzados** (cada nivel de cada factor con cada nivel de los demás, como cada hora con cada posición en la pieza). **Estadísticas › Herramientas de calidad › Gráfica de variabilidad…** toma la **Respuesta**, los **Factores, del más externo al más interno**, **Cómo se relacionan los factores** (**Anidados** o **Cruzados**) y **Graficar abajo la desviación estándar de cada combinación** (activado de forma predeterminada), un segundo panel que muestra qué combinaciones se dispersan más. El resultado da la media y la desviación estándar de cada nivel y de cada combinación, y los componentes de varianza del modelo anidado o cruzado de efectos aleatorios con sus partes, también las interacciones cuando son cruzados (un modelo cruzado necesita valores en cada combinación). El [artículo de Aprende](https://statlab.cc/learn/variability-chart/) trabaja un ejemplo.

### Gráfica de concordancia de mediciones {#measurement-agreement}

Antes de una búsqueda de la causa dominante, revisa que el instrumento distinga las piezas. Mide unas 30 piezas dos veces, en orden aleatorio, y **Estadísticas › Herramientas de causa dominante › Gráfica de concordancia de mediciones…** pone la **Segunda lectura** contra la **Primera lectura**, una pieza por fila. Los puntos sobre la línea de 45° indican que las lecturas coinciden. La banda alrededor de los puntos es larga a lo largo de la línea por la dispersión de las piezas (Δp) y ancha a lo ancho por la de la medición (Δm); siguiendo World Class Quality de Bhote, Δp/Δm debe ser 6 o más (**Cociente mínimo**, 6 de forma predeterminada). La **Dispersión a lo ancho y a lo largo de la línea** es la banda que encierra todos los puntos (método de Bhote) o seis desviaciones estándar; se dan las dos. El resultado también da las desviaciones estándar de las piezas y de la medición, y la diferencia media entre las lecturas con una prueba t pareada y su intervalo al **Nivel de confianza** (95%), que dice si la segunda lectura sale más alta o más baja que la primera. El [artículo de Aprende](https://statlab.cc/learn/measurement-agreement-plot/) trabaja un ejemplo.

### Paralelogramo de tolerancia realista {#tolerance-parallelogram}

Una vez encontrada una causa dominante, su tolerancia debe salir de cómo mueve la salida, no de la costumbre. Corre unas 25 unidades a lo largo del rango de la causa, mide la salida en cada una, y **Estadísticas › Herramientas de causa dominante › Paralelogramo de tolerancia realista…** toma la **Causa (X)**, la **Salida (Y)** y los **límites inferior** y **superior de especificación** de la salida (uno o los dos). Ajusta la recta de mínimos cuadrados de la salida sobre la causa y dibuja una banda paralela a ella: **Un múltiplo de la dispersión alrededor de la recta** (3 de forma predeterminada), **Que encierre todos los puntos** (método de Bhote) o **Un intervalo de predicción** a un nivel de confianza. Donde los bordes de la banda cruzan los límites de especificación, lee la **tolerancia realista** de la causa: el rango que mantiene la salida dentro de especificación aun en los bordes de la banda. Una recta descendente funciona igual, con sus límites intercambiados; una banda más ancha que la especificación, o una recta demasiado plana para mover la salida, no deja tolerancia, y el resultado dice por qué. El [artículo de Aprende](https://statlab.cc/learn/realistic-tolerance-parallelogram/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) fija la temperatura del husillo del torno de ejes.

### Gráfica de línea ajustada {#fitted-line}

Para ver cómo cambia una medición con otra y ponerle un número: la fuerza de sujeción contra el par de apriete, la dureza contra la temperatura de revenido, la resistencia contra la humedad. **Estadísticas › Regresión › Gráfica de línea ajustada…** pide:

- **Respuesta (Y)**: la columna numérica que predice la línea.
- **Predictor (X)**: la columna numérica a partir de la cual se predice. Se omiten las filas a las que les falta un valor.
- **Tipo de modelo de regresión**: **Lineal** (una recta), **Cuadrático** (una curva con una vuelta) o **Cúbico** (dos vueltas).
- **Nivel de confianza (%)**: para las bandas y las predicciones (95 de forma predeterminada).
- **Predecir en estos valores de X**: opcional, números separados por espacios.
- **Trazar el intervalo de confianza** y **Trazar el intervalo de predicción**: las bandas alrededor de la línea.
- **Gráficas de residuos**: la gráfica de probabilidad normal, los residuos contra los ajustes y contra el orden, y su histograma.

El resultado da la **ecuación**, cada coeficiente con su error estándar, t y valor p, **S** (la distancia típica de los puntos a la línea), **R²**, **R²(ajust.)** y **R²(pred.)** (a partir de PRESS, qué tan bien predice la línea puntos con los que no se ajustó), el análisis de varianza y, para un modelo cuadrático o cúbico, el análisis de varianza secuencial, cuyo último valor p dice si la potencia más alta se gana su lugar. La gráfica traza los puntos, la línea, la **banda de confianza** (dónde probablemente está la respuesta media) y la **banda de predicción**, más ancha (dónde probablemente cae un solo valor nuevo). Cada valor que pediste predecir recibe su ajuste con los dos intervalos, marcado cuando queda fuera de los datos. Se enumeran los puntos con un residuo estandarizado más allá de ±2 (R) o con una x poco común (X). StatLab resuelve el ajuste en aritmética doble-doble, así que reproduce los resultados certificados de regresión de NIST, incluidos los difíciles, con al menos 13 dígitos. El [artículo de Learn](https://statlab.cc/learn/fitted-line-plot/) desarrolla un ejemplo.

### Ajustar modelo de regresión {#fit-regression}

Para ver cómo depende un resultado de varios valores a la vez, medidos (temperatura, presión, humedad) y en grupos (proveedor, máquina, turno): **Estadísticas › Regresión › Ajustar modelo de regresión…** toma:

- **Respuesta (Y)**: la columna numérica que predice el modelo.
- **Predictores continuos**: columnas numéricas tomadas como se midieron.
- **Predictores categóricos**: columnas cuyos valores son grupos, texto o números; cada una se compara con su primer nivel. Elige al menos un predictor de cualquier tipo. Se omiten las filas a las que les falta algún valor.
- **Tipo de modelo de regresión**: **Lineal** (el efecto propio de cada predictor), **Con interacciones** (también cada par de predictores, donde el efecto de un valor depende de otro) o **Cuadrático** (esos y los cuadrados de los predictores continuos, para efectos que se curvan).
- **Pesos**: opcional, una columna numérica de pesos de al menos 0 para mínimos cuadrados ponderados.
- **Gráficas de residuos**: la gráfica de probabilidad normal, los residuos contra los ajustes y contra el orden, y su histograma.
- **Predecir las filas que tienen todos los predictores pero no la respuesta**: cada una de esas filas, un valor que planeas correr escrito debajo de los datos o una fila cuya respuesta sigue en blanco, recibe su **ajuste** con su error estándar, un **intervalo de confianza** (donde probablemente está la respuesta media en ese valor) y un **intervalo de predicción** (donde probablemente cae un solo valor nuevo), marcado cuando el valor queda más lejos del centro de los datos que cualquier fila ajustada, donde el modelo solo puede suponer. Las filas que se predicen no se ajustan.
- **Nivel de confianza**: para esos intervalos (95% de forma predeterminada).
- **Elegir los términos**: **Ninguna** ajusta todos los términos. **Por pasos** agrega y quita términos uno a la vez por sus valores p: en cada paso quita el término con el mayor valor p por encima de **Alfa para salir**, o si no agrega el de menor valor p en o por debajo de **Alfa para entrar** (0.15 cada uno de forma predeterminada). **Hacia adelante** solo agrega (0.25), **Hacia atrás** empieza con todos los términos y solo quita (0.1), y **Hacia adelante, conservando el menor AICc** o **BIC** agrega el mejor término en cada paso y se queda con el paso de menor criterio. **Mantener el modelo jerárquico**, activado de forma predeterminada, deja entrar un producto o cuadrado solo después de sus predictores y saca un predictor solo después de sus productos y cuadrados. Una tabla muestra el cambio de cada paso con su valor p, S, R², R²(ajust.), R²(pred.), Cp de Mallows, AICc y BIC, y marca el paso que se conservó. Los términos elegidos por valores p pequeños parecen más convincentes de lo que son, así que comprueba el modelo con datos nuevos.

El resultado da la **ecuación**, una por cada combinación de los grupos cuando hay predictores categóricos; cada coeficiente con su error estándar, t, valor p y **FIV** (arriba de 5 a 10, los predictores se mueven juntos y sus efectos son difíciles de separar); **S**, **R²**, **R²(ajust.)**, **R²(pred.)**, **AICc** y **BIC** (para comparar modelos de la misma respuesta: menor es mejor); el análisis de varianza con la suma de cuadrados ajustada de cada término y su prueba, dados los demás términos; y, cuando hay filas que repiten los valores de todos los predictores, la prueba de **falta de ajuste**, que dice si al modelo se le escapa una curva o una interacción. Un término que no se puede distinguir de los anteriores (un predictor que es la suma de otros dos, una combinación de grupos que nunca se corrió) aparece como alias y se excluye. Se listan las filas con un residuo estandarizado más allá de ±2 (R) o una mezcla poco común de valores (X). StatLab resuelve el ajuste en aritmética doble-doble, así que reproduce los resultados de regresión certificados por NIST con al menos 13 dígitos. El [artículo de Aprende](https://statlab.cc/es/aprende/analisis-de-regresion/) resuelve un ejemplo.

### Mejores subconjuntos {#best-subsets}

Para encontrar cuáles pocos de muchos valores medidos explican mejor un resultado: **Estadísticas › Regresión › Mejores subconjuntos…** toma:

- **Respuesta (Y)**: la columna numérica que se quiere explicar.
- **Predictores libres**: columnas numéricas de las que se ajusta cada combinación, como máximo 15 (2ᵏ − 1 modelos para k de ellas).
- **Predictores en todos los modelos**: columnas numéricas opcionales que tiene cada modelo.
- **Modelos de cada tamaño**: cuántos de los mejores modelos listar para cada cantidad de predictores libres, de 1 a 10 (2 de forma predeterminada).

Se omiten las filas a las que les falta algún valor. El resultado lista los mejores modelos de cada tamaño, los de mayor R², con **R²**, **R²(ajust.)**, **R²(pred.)**, **Cp de Mallows**, **S**, **AICc** y **BIC**, y una X bajo cada predictor que tiene un modelo. R² siempre sube con más predictores, así que compárala solo dentro de un tamaño; R²(ajust.) y R²(pred.) cobran por el tamaño, y un modelo que no deja fuera nada que importe tiene una Cp cerca de su número de coeficientes. Las lecturas nombran los modelos de mayor R²(ajust.) y R²(pred.). La mejor de muchas combinaciones parece mejor de lo que será con datos nuevos, y los predictores que se mueven juntos pueden sustituirse entre sí, así que ajusta el modelo que elijas con [Ajustar modelo de regresión](#fit-regression) para probar sus términos y revisar sus residuos. El [artículo de Aprende](https://statlab.cc/es/aprende/regresion-de-mejores-subconjuntos/) trabaja un ejemplo.

### Regresión logística binaria {#binary-logistic}

Para ver cómo depende la probabilidad de un resultado de sí o no (pasa o no pasa, defectuosa o buena) de algunos valores: **Estadísticas › Regresión › Regresión logística binaria…** toma:

- **Respuesta (Y)**: el resultado, ya sea uno por fila con dos valores (texto o números), o el conteo de eventos de cada fila de los ensayos de abajo.
- **Ensayos**: opcional, una columna numérica con el número de ensayos de cada fila, cuando cada fila es un lote y la respuesta cuenta sus eventos.
- **Evento**: con un resultado por fila, el valor que cuenta como evento; déjalo en blanco para el segundo en orden (el número mayor, o el texto posterior).
- **Predictores continuos**, **Predictores categóricos** y **Tipo de modelo de regresión**: como en [Ajustar modelo de regresión](#fit-regression).
- **Función de enlace**: **Logit**, la usual, cuyos coeficientes se vuelven razones de probabilidades; **Normit** (la distribución normal) o **Gompit** (para un evento cuya probabilidad sube despacio y luego rápido).
- **Nivel de confianza**: para los intervalos de las razones de probabilidades y de las predicciones (95% de forma predeterminada).
- **Gráficas de residuos**: la gráfica de probabilidad normal de los residuos de devianza, contra los ajustes y en orden, y su histograma.
- **Predecir las filas que tienen todos los predictores pero no la respuesta**: como en [Ajustar modelo de regresión](#fit-regression), cada una de esas filas recibe su probabilidad ajustada con su error estándar y un intervalo al nivel de confianza, calculado en la escala del enlace y devuelto, así que queda entre 0 y 1.

Se omiten las filas a las que les falta algún valor. El resultado da los eventos y no eventos de la respuesta; la **ecuación** en la escala del enlace, Y′, una por cada combinación de los grupos, y cómo se sigue de ella la probabilidad; cada coeficiente con su error estándar, **Z** y valor p y **FIV**; las **razones de probabilidades**, para un paso de una unidad de cada predictor continuo y entre cada par de niveles de cada categórico, con sus intervalos (una razón de 1.2 multiplica las probabilidades a favor, la probabilidad del evento contra la de que no ocurra, por 1.2); **R² de devianza**, AIC, AICc y BIC; la tabla de devianza con la prueba de razón de verosimilitud de cada término, dados los demás; las pruebas de bondad de ajuste de devianza y de Pearson, que necesitan varios ensayos en cada patrón de covariables, y con un resultado por fila la prueba de **Hosmer-Lemeshow** en su lugar; el **área bajo la curva ROC**, qué tan bien las probabilidades ajustadas separan los eventos de los no eventos (0.5 es echar una moneda, 1 una separación perfecta); y los patrones poco comunes. StatLab rechaza datos cuyos predictores separan por completo los eventos de los no eventos, porque entonces ningún modelo finito los ajusta. El [artículo de Aprende](https://statlab.cc/es/aprende/regresion-logistica-binaria/) trabaja un ejemplo.

### Regresión de Poisson {#poisson-regression}

Para ver cómo depende un conteo (defectos, paros, quejas) de algunos valores: **Estadísticas › Regresión › Regresión de Poisson…** toma:

- **Respuesta (Y)**: los conteos, números enteros de al menos 0.
- **Exposición**: opcional, una columna numérica con el área, la longitud, el tiempo o las unidades sobre las que se tomó cada conteo, para que una fila observada el doble de tiempo deba contar el doble.
- **Predictores continuos**, **Predictores categóricos**, **Tipo de modelo de regresión**, **Nivel de confianza**, **Gráficas de residuos** y **Predecir las filas que tienen todos los predictores pero no la respuesta**: como en la regresión logística binaria; con una exposición, una fila que se predice también necesita su exposición, y su conteo esperado es para esa exposición.

El resultado da la ecuación del logaritmo del conteo esperado, la prueba de cada coeficiente, las **razones de tasas** (cuántas veces multiplica cada paso de un valor el conteo esperado) con sus intervalos, R² de devianza, AIC, AICc y BIC, la tabla de devianza y las pruebas de bondad de ajuste de devianza y de Pearson. Cuando esas pruebas fallan, los conteos varían más de lo que permite el azar (sobredispersión) o al modelo le falta un valor, y los intervalos quedan demasiado angostos. El [artículo de Aprende](https://statlab.cc/es/aprende/regresion-de-poisson/) trabaja un ejemplo.

### Regresión logística ordinal {#ordinal-logistic}

Para ver qué mueve una calificación (bueno, regular, malo; una nota de 1 a 5) hacia arriba o hacia abajo de su escala: **Estadísticas › Regresión › Regresión logística ordinal…** toma:

- **Respuesta (Y)**: las calificaciones, una por fila, como texto o números: de 2 a 20 categorías.
- **Orden de las categorías, de la primera a la última**: escríbelas separadas por punto y coma, como Bueno; Regular; Malo. Si lo dejas en blanco, StatLab usa su orden natural, que el cuadro de diálogo muestra: los números por tamaño, el texto por el alfabeto.
- **Frecuencias**: opcional, una columna numérica con cuántas observaciones representa cada fila, cuando los datos son conteos de piezas por combinación de valores y calificación.
- **Predictores continuos**, **Predictores categóricos** y **Tipo de modelo de regresión**: como en [Ajustar modelo de regresión](#fit-regression).
- **Función de enlace**: **Logit**, la usual, el modelo de momios proporcionales, cuyos coeficientes se vuelven razones de probabilidades; **Normit** (la distribución normal) o **Gompit**.
- **Nivel de confianza**: para los intervalos de las razones de probabilidades y de las predicciones (95% de forma predeterminada).
- **Predecir las filas que tienen todos los predictores pero no la respuesta**: cada una de esas filas recibe la probabilidad de cada categoría con su error estándar y su intervalo.

El modelo le da a la probabilidad de cada categoría *o una anterior* su propia constante y un solo juego de pendientes para toda la escala, así que un **coeficiente positivo hace más probables las primeras categorías**, como en el software de calidad habitual; algunos programas lo escriben con el signo cambiado. El resultado da los coeficientes con su **Z** y su valor p; las razones de probabilidades con sus intervalos; la log-verosimilitud con la R² de McFadden, AIC, AICc y BIC; la prueba de que todas las pendientes son 0 y la de cada término, por la chi-cuadrada de Wald y por la razón de verosimilitud (G); las pruebas de bondad de ajuste de Pearson y de devianza, que necesitan varias observaciones en cada combinación de valores; la **prueba de momios proporcionales**, una prueba de puntajes de que una sola pendiente sirve para cada escalón de la escala (por debajo de 0.05, no sirve: prueba el modelo nominal); los **pares concordantes, discordantes y empatados** con la **D de Somers**, la **gamma de Goodman y Kruskal** y la **tau-a de Kendall**, que dicen qué tan bien ordena el modelo las calificaciones; los conteos observados junto a las probabilidades ajustadas donde los valores se repiten; y una gráfica de la probabilidad de cada categoría a lo largo de cada predictor. Los errores estándar salen de la información esperada; los programas que toman la observada difieren un poco. StatLab rechaza datos cuyos predictores separan por completo las categorías, porque entonces ningún modelo finito los ajusta, y dice qué hacer. El [artículo de Aprende](https://statlab.cc/es/aprende/regresion-logistica-ordinal/) trabaja un ejemplo.

### Regresión logística nominal {#nominal-logistic}

Para ver qué cambia la mezcla de resultados que no tienen orden, como la clase de defecto: **Estadísticas › Regresión › Regresión logística nominal…** toma las mismas opciones, con un **Evento de referencia** en lugar del orden y del enlace: la categoría con la que se compara cada una de las demás, la última en orden si no eliges otra. Le da a cada una de las demás categorías una ecuación propia, el logaritmo de sus momios contra el evento de referencia, así que un coeficiente positivo hace esa categoría más probable frente a la referencia; las probabilidades ajustadas salen iguales con cualquier categoría de referencia. El resultado da los coeficientes y las razones de probabilidades de cada ecuación, las pruebas de que las pendientes son 0, las de bondad de ajuste, los conteos observados junto a las probabilidades ajustadas donde los valores se repiten, las predicciones y las gráficas de las probabilidades. Con solo dos categorías, ambos comandos dan el ajuste de la [regresión logística binaria](#binary-logistic). El [artículo de Aprende](https://statlab.cc/es/aprende/regresion-logistica-nominal/) trabaja un ejemplo.

### Regresión no lineal {#nonlinear-regression}

Cuando la respuesta sigue una curva cuya forma conoces (una resistencia que se nivela, una humedad que se va apagando, un crecimiento en S, un pico), **Estadísticas › Regresión › Regresión no lineal…** la ajusta y encuentra los números que la definen, como el nivel al que tiende y con qué rapidez. Pide:

- **Respuesta (Y)** y **Predictores (X)**: un predictor numérico para las curvas de la lista, de 1 a 10 para una fórmula propia.
- **Curva**: una curva común, con su fórmula debajo del cuadro, o **Mi propia fórmula**.
- **A qué es igual la respuesta**, para tu propia fórmula: como `a*(1 - exp(-b*x))`, donde `x` es el predictor y cualquier otro nombre un número por encontrar. Con varios predictores, escribe los nombres de sus columnas, entre 'comillas' si tienen más de una palabra, o `C1`, `C2`… Conoce + − * / ^, `exp`, `ln`, `log10`, `sqrt`, `abs`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh` y `pi`.
- **Valores iniciales y límites (opcional)**: deja un inicio en blanco y StatLab lo encuentra en los datos (tu fórmula puede tener hasta tres números por encontrar además de aquellos en los que es lineal; si tiene más, da algunos). Un mínimo y un máximo mantienen un número dentro de lo que tiene sentido, y **Dejar fijo** lo mantiene en su inicio. **Método** es Gauss-Newton o Levenberg-Marquardt; cuando el elegido no llega a un mínimo, StatLab prueba el otro.
- **Predecir Y en estos valores de X**, o las filas que tienen todos los predictores pero no la respuesta, y el **Nivel de confianza** (95% por defecto).
- Qué dibujar: la banda de confianza, la banda de predicción y las gráficas de los residuos.

El resultado da cada número con su error estándar y su intervalo de verosimilitud perfilada, los intervalos de Wald, las correlaciones de las estimaciones, S junto a la S de una recta, la prueba de falta de ajuste cuando se repiten condiciones, las predicciones, las observaciones inusuales y la curva ajustada con sus bandas. Cuando los datos no distinguen dos números, o muestran muy poco de la curva para decidirse por uno, StatLab lo dice en vez de dar un ajuste que no puede sostener. El [artículo de Aprende](https://statlab.cc/es/aprende/regresion-no-lineal/) desarrolla una curva de curado.

### Regresión ortogonal {#orthogonal-regression}

Para comparar dos instrumentos que miden los dos con error (un medidor portátil contra el microscopio del laboratorio, un calibrador contra un micrómetro): **Estadísticas › Regresión › Regresión ortogonal…**, también llamada regresión de Deming. Los mínimos cuadrados ordinarios tomarían X como exacta e inclinarían la recta hacia lo plano. Pide:

- **Lecturas del instrumento por juzgar (Y)** y **de aquel con el que se compara (X)**: las mismas piezas en las mismas filas, una columna cada uno, o hasta 10, una por cada repetición.
- **Cuánto se equivoca cada uno**: la razón de varianzas del error, la de Y entre la de X (1 cuando los dos se equivocan igual, 4 cuando el error de Y es el doble del de X), o estimada con las lecturas repetidas.
- **Los dos miden lo mismo en las mismas unidades**: compara la recta con lecturas iguales, pendiente 1 y constante 0. Desmárcalo para dos magnitudes distintas.
- **Leer la recta en estos valores de X (opcional)**, como un límite de especificación, y el **nivel de confianza** (95% por defecto).
- Qué trazar: a su lado la recta de mínimos cuadrados y las gráficas de los residuos.

El resultado da la recta con sus intervalos y pruebas, lo mismo por el jackknife (la recta reajustada sin cada pieza), el error de cada instrumento, y la brecha entre los dos en la pieza más chica, en la media y en la más grande, cada una con su rango: esa brecha, y no la correlación, dice si uno puede sustituir al otro. El [artículo de Aprende](https://statlab.cc/es/aprende/regresion-ortogonal/) compara dos medidores de recubrimiento.

### Mínimos cuadrados parciales {#partial-least-squares}

Para predecir a partir de muchas columnas que se mueven juntas, como las zonas de una extrusora, los sensores de una máquina o las longitudes de onda de un espectro, incluso más columnas que filas: **Estadísticas › Regresión › Mínimos cuadrados parciales…**. La regresión común repartiría su efecto compartido casi al azar; los mínimos cuadrados parciales primero las combinan en unos cuantos componentes. Pide:

- **Respuestas (Y)**: de 1 a 10 columnas numéricas, que se predicen juntas con los mismos componentes.
- **Predictores continuos** y **Predictores categóricos**, 300 columnas como máximo una vez que cada grupo tiene la suya.
- **Para elegir el número de componentes, apartar**: una fila a la vez, tramos de filas, los grupos de una columna (cuando las filas vecinas se parecen, como las muestras de un mismo lote), o nada, con el número de componentes dado.
- **Máximo de componentes por probar (opcional)**: en blanco, 10 o los que permitan los datos.
- **Predecir las filas que tienen todos los predictores pero ninguna respuesta**, con rangos al **Nivel de confianza** (95% por defecto), **Listar las puntuaciones, los ajustes y los residuos de cada fila** y las gráficas de los residuos.

StatLab ajusta cada número de componentes, predice cada fila con un modelo que nunca la vio y se queda con el número que mejor predice. El resultado da la R-cuad. y la R-cuad.(pred.) de cada número, cuánto suele fallar una predicción, los coeficientes sin estandarizar y estandarizados con la importancia de cada término (VIP), los pesos y las cargas, las filas lejos del resto y las predicciones, con gráficas de la selección, de los valores predichos contra los medidos, de los coeficientes, de las puntuaciones y de las cargas. Júzgalo por la R-cuad.(pred.) y el error típico en filas apartadas, no por la R-cuad., que siempre sube. El [artículo de Aprende](https://statlab.cc/es/aprende/minimos-cuadrados-parciales/) predice la fluidez del fundido de una extrusora a partir de ocho señales.

### Optimizador de respuesta {#response-optimizer}

Para encontrar los valores que cumplen varias metas a la vez (resistente pero no frágil, en el objetivo pero barato): **Estadísticas › Regresión › Optimizador de respuesta…** toma:

- **Respuestas y metas**: para cada respuesta, su columna y su **Meta**: **Maximizar** (da el límite **Inferior**, bajo el cual no sirve, y el **Objetivo**, con el que es todo lo que necesitas), **Minimizar** (el **Objetivo** y el límite **Superior**) u **Objetivo** (los tres). El **Peso**, de 0.1 a 10, da forma a su puntuación entre el límite y el objetivo (1 una recta, más de 1 una puntuación que solo sube cerca del objetivo); la **Importancia**, de 0.1 a 10, es cuánto cuenta frente a las demás. **Agregar una respuesta** agrega otra, hasta 25.
- **Predictores continuos**: los valores numéricos que se buscan, en su rango en los datos, hasta 10.
- **Predictores categóricos**: valores en grupos (un proveedor, una máquina), cada uno probado en todos sus niveles.
- **Tipo de modelo de regresión**: como en [Ajustar modelo de regresión](#fit-regression); **Cuadrático**, el predeterminado, deja que el mejor valor quede dentro del rango.
- **Nivel de confianza**: para los intervalos en los mejores valores (95% por defecto).

Las filas a las que les falta algún valor se omiten. StatLab ajusta cada respuesta por mínimos cuadrados, puntúa cada ajuste de 0 (su meta no cumplida) a 1 (cumplida del todo), combina las puntuaciones en la **deseabilidad compuesta** D y busca los valores con la D más alta. El resultado da los mejores valores con el rango de cada predictor en los datos, o el mejor nivel de cada grupo; cada respuesta ahí con su meta, su ajuste y los intervalos para su promedio y para un solo valor nuevo, y su propia puntuación; D; la S y la R² de cada modelo; una tabla de los niveles de cada grupo con los demás en los mejores valores; y, para cada predictor continuo, una gráfica de las puntuaciones a lo largo de su rango. Las lecturas avisan cuando un valor queda en un extremo del rango que probaste, porque lo mejor puede estar más allá, y cuando ningún valor cumple todas las metas. Haz unas cuantas piezas con los valores que encuentra antes de cambiar el proceso. El [artículo de Aprende](https://statlab.cc/es/aprende/optimizador-de-respuesta/) trabaja un ejemplo.

### Crear un diseño factorial de 2 niveles {#doe-factorial}

Planea un experimento antes de hacerlo. **Estadísticas › DOE › Diseño factorial › Crear diseño factorial de 2 niveles…** escribe las corridas de un diseño factorial en columnas nuevas después de la última que usas: **Orden estándar** (el lugar de la corrida en el orden estándar, donde el primer factor cambia más rápido), **Orden de corrida** (el orden en que debes hacer las corridas), **Pto central** (1 para una corrida de esquina, 0 para un punto central), **Bloques** y una columna para cada factor en sus propias unidades. Elige:

- **Número de factores**: de 2 a 15.
- **Corridas**: el factorial completo, con cada combinación de los niveles, o una fracción. Cada fracción indica su **resolución**: la III mezcla los efectos principales con las interacciones de dos factores, la IV mezcla las interacciones de dos factores entre sí, y la V o más mantiene separados los efectos principales y las interacciones de dos factores. La primera opción es el diseño más pequeño de resolución IV o más.
- **Factores**: el nombre de cada factor y sus niveles bajo y alto, dos números (como 160 y 180) o dos palabras (como Proveedor A y Proveedor B).
- **Réplicas de las corridas de esquina**: cuántas veces se hace el conjunto completo de corridas de esquina.
- **Puntos centrales por bloque**: corridas con cada factor a la mitad de su rango, para revisar la curvatura y estimar el error puro; necesitan todos los factores en números.
- **Bloques**: un bloque, un bloque por réplica, o cada réplica dividida en 2, 4 u 8 bloques donde el diseño lo permite (hasta 128 corridas por réplica). Los bloques se confunden con las interacciones de mayor orden que el diseño puede ceder.
- **Aleatorizar las corridas dentro de cada bloque** y su **Semilla**: la misma semilla da de nuevo el mismo orden.

La vista previa da el número de corridas, los generadores del diseño y su relación definidora, sus alias hasta interacciones de tres factores y los efectos con los que se confunden los bloques. Haz las corridas en el orden de corrida, escribe cada respuesta en una columna nueva y deja las columnas del diseño como están. El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-factorial/) explica las fracciones y la resolución.

### Crear un diseño factorial completo general {#doe-general}

Cuando un factor tiene más de dos niveles (tres temperaturas, cuatro proveedores), **Estadísticas › DOE › Diseño factorial › Crear diseño factorial completo general…** escribe cada combinación de los niveles en las mismas columnas que un diseño factorial. Da el **Número de factores** (de 2 a 15) y, para cada uno, su nombre y sus **niveles** separados por punto y coma: números como `150; 175; 200`, o palabras como `Norte; Sur; Este` (de 2 a 100 niveles cada uno). En el orden estándar el primer factor cambia más despacio y el último más rápido. Elige las **Réplicas**, los **Bloques** (uno, o uno por réplica) y si quieres **Aleatorizar las corridas dentro de cada bloque** con su **Semilla**. El diseño no tiene puntos centrales, y cada efecto principal e interacción se puede estimar. Haz las corridas en el orden de corrida, escribe cada respuesta en una columna nueva y analízalas con [Modelo lineal general](#general-linear-model), con los factores como sus factores y cada interacción que quieras probar.

### Crear un diseño de parcelas divididas {#doe-split-plot}

Algunos factores son demasiado lentos o caros para volver a ajustarlos en cada corrida: la temperatura de un horno, un molde, un lote. **Estadísticas › DOE › Diseño factorial › Crear diseño de parcelas divididas…** planea el experimento para que se fijen una vez por **parcela completa**, un grupo de corridas hechas juntas, mientras los demás factores cambian de una corrida a otra dentro de ella. Da el **Número de factores** (de 2 a 10), cuántos son **difíciles de cambiar** (de 1 a 3, los primeros de la tabla) y el nombre y los niveles bajo y alto de cada factor, números o palabras. **Corridas del diseño base** es el factorial completo o una fracción en la que cada factor fácil todavía cambia dentro de las parcelas completas. **Veces que se prepara cada parcela completa** es lo que más importa: solo las preparaciones con los mismos ajustes, hechas de nuevo cada vez, muestran cuánto difieren dos parcelas completas por sí solas, que es lo que juzga a los factores difíciles; la vista previa dice cuántos grados de libertad dejan. **Veces que se repite cada corrida dentro de su parcela completa** repite en cambio las corridas de adentro. Cada repetición de las parcelas completas puede ser un bloque, como un día, y primero se aleatorizan las parcelas completas y luego las corridas dentro de cada una, a partir de la **Semilla**.

Las columnas nuevas son orden estándar, orden de corrida, bloques, parcela completa y cada factor en sus propias unidades. Fija de nuevo los factores difíciles en cada parcela completa, aunque la siguiente tenga los mismos ajustes. Después usa [Analizar diseño de parcelas divididas](#doe-split-plot-analyze). El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-parcelas-divididas/) trae un ejemplo.

### Crear un diseño de Plackett-Burman {#doe-plackett-burman}

**Estadísticas › DOE › Diseño de cribado › Crear diseño de Plackett-Burman…** escribe un diseño de cribado para 2 a 47 factores en 12, 20, 24, 28, 36, 40, 44 o 48 corridas, más corridas que factores, en las mismas columnas que un diseño factorial. Cada factor está en alto en la mitad de las corridas y cada par de factores está equilibrado, así que cada efecto principal se estima con todas las corridas; cada uno se mezcla en parte con las interacciones de dos factores, así que úsalo para encontrar los pocos factores que importan y estúdialos después en un diseño factorial. Las réplicas, los puntos centrales, los bloques (uno, o uno por réplica) y el orden de corrida funcionan como en el diseño factorial. El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-cribado/) dice cuándo conviene cribar.

### Crear un diseño de cribado definitivo {#doe-definitive}

**Estadísticas › DOE › Diseño de cribado › Crear diseño de cribado definitivo…** escribe un diseño de cribado en el que cada factor numérico se corre en tres niveles, bajo, medio y alto, con unas dos corridas por factor. Ningún efecto principal se mezcla con otro ni con ninguna interacción de dos factores o cuadrado, así que encuentra los pocos factores que importan y muestra también el mejor ajuste dentro de un rango, algo que un Plackett-Burman no puede. Da el **Número de factores** (de 3 a 24, al menos 3 de ellos números con un nivel medio) y el nombre y los niveles bajo y alto de cada uno; marca **solo sus dos niveles** en un factor sin nada intermedio, o escribe palabras, como dos proveedores. **Corridas extra para juzgar el error** construye el diseño para dos a seis factores más de los que tienes y deja esos fuera: cuatro corridas más por cada dos, que valen la pena porque sin ellas quedan pocos grados de libertad. Las **Corridas centrales en cada bloque** repiten los ajustes medios, y los **Bloques** dividen el diseño en grupos de pares opuestos, cada uno con su propia corrida central.

La vista previa cuenta las corridas y lo que dejan para el error. Hazlas en el orden de corrida y después usa [Analizar diseño de cribado](#doe-screening-analyze). Los diseños se construyen con matrices de conferencia, como describen Jones y Nachtsheim (2011) y Xiao, Lin y Bai (2012), y los factores de dos niveles como Jones y Nachtsheim (2013); el [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-cribado-definitivo/) trae un ejemplo.

### Crear un diseño óptimo {#doe-optimal}

Cuando ningún diseño estándar sirve, porque algunas combinaciones son imposibles, un factor tiene cinco categorías o quedan muy pocas corridas, **Estadísticas › DOE › Diseño óptimo…** busca las corridas que mejor ajustan tu modelo. Elige **De dónde salen las corridas**:

- **Factores que describo aquí**: el nombre de cada factor y los niveles que puede tomar, separados por punto y coma (`160; 180; 200`, una serie como `160:200/5`, o palabras como `Norte; Sur`); los números se pueden tomar como categorías.
- **Corridas que ya están en la hoja, y algunas más**: conserva las corridas hechas y elige las que más aportan, si quieres como un bloque aparte.
- **Filas de la hoja, eligiendo entre ellas**: elige de una lista de ajustes que puedes correr, con una columna opcional de las veces que cada fila debe estar en el diseño. Las columnas pueden ser los componentes de una mezcla.

**Solo ajustes donde** toma una condición con los nombres de los factores, como `'Temperatura' + 2 * 'Tiempo' <= 240`; los ajustes que no la cumplen nunca se usan. **El modelo que las corridas deben ajustar** es lineal, con las interacciones de dos factores, cuadrático, cúbico especial para mezclas, o los términos que enumeras (`A; B; A*B; A*A`). Después elige las corridas que **mejor fijen el modelo (D-óptimo)** o que **más se repartan entre los ajustes (por distancia)**, para cuando todavía no hay un modelo en el que confiar, el número de corridas y los **Inicios al azar** de la búsqueda.

Las corridas van a columnas nuevas, las que faltan por hacer mezcladas, y el panel de resultados dice qué tan bueno es el diseño: el determinante |X′X|, las eficiencias D, A y G, el número de condición, el apalancamiento medio y la varianza media de predicción, y cuántos de los inicios al azar llegaron al mismo determinante: cuando son muchos, es poco probable que haya un diseño mejor, y cuando son pocos, pide más inicios. Compara estos números entre diseños del mismo modelo y ajustes, por ejemplo con una corrida más o menos. Analiza los resultados con [Ajustar modelo de regresión](#fit-regression), o los de una mezcla con [Analizar diseño de mezclas](#doe-mixture-analyze). El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-optimo/) explica los criterios.

### Crear un diseño de superficie de respuesta {#doe-response-surface}

Una vez que un diseño factorial encontró los pocos factores que importan, un diseño de superficie de respuesta muestra cómo se curva la respuesta entre sus niveles, para encontrar los mejores ajustes. **Estadísticas › DOE › Diseño de superficie de respuesta › Crear diseño de superficie de respuesta…** escribe uno en columnas nuevas: Orden estándar, Orden de corrida, Tipo de pto (1 un punto del cubo, −1 un punto axial, 2 el medio de una arista, 0 un punto central), Bloques y cada factor en sus propias unidades. Elige el **Diseño**:

- **Central compuesto** (de 2 a 10 factores): un factorial de 2 niveles, el **Cubo** (el factorial completo o una fracción de resolución V o más), con dos puntos axiales sobre el eje de cada factor a una distancia **α** del centro y puntos centrales. **Rotable** fija α en las corridas del cubo a la potencia ¼ (1.682 para tres factores), para que cada punto a la misma distancia del centro se prediga con la misma precisión; **Bloques ortogonales** fija α para que los bloques queden fuera de los términos del modelo; **Centrado en las caras** pone los puntos axiales en las caras del cubo (α = 1), tres niveles por factor; o da **Otro valor**. Los **Bloques** dividen cada réplica: el cubo y los puntos axiales por separado, con el cubo en 2 o 4 bloques cuando es bastante grande. **Inscrito** encoge el diseño para que los puntos axiales caigan en los niveles que das en vez de más allá.
- **Box-Behnken** (de 3 a 7 factores): cada factor en tres niveles, las corridas en los puntos medios de las aristas del cubo y puntos centrales, nunca en una esquina donde todos los factores son extremos a la vez. **Poner cada réplica en un bloque propio** lo bloquea por réplica.

Da el nombre de cada factor y sus niveles **bajo** y **alto** en números (las esquinas del cubo), los **Puntos centrales** (se propone el número que se suele correr, como 6 para un diseño central compuesto de tres factores), las **Réplicas**, y si quieres **Aleatorizar las corridas dentro de cada bloque** con su **Semilla**. La vista previa cuenta las corridas, da α y, cuando los puntos axiales pasan de tus niveles, el rango por el que va entonces cada factor: revisa que el proceso pueda correr ahí. Los diseños siguen las tablas del e-Handbook de NIST/SEMATECH y las de Box y Behnken (1960). Analiza los resultados con [Analizar diseño de superficie de respuesta](#doe-response-surface-analyze); el [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-superficie-de-respuesta/) explica los diseños.

### Crear un diseño de mezclas {#doe-mixture}

Cuando pruebas mezclas, como grados de un polímero, las partes de un adhesivo o una receta, los componentes deben sumar un total fijo: más de uno significa menos de los otros, así que un diseño factorial no sirve. **Estadísticas › DOE › Diseño de mezclas › Crear diseño de mezclas…** escribe las mezclas por probar en columnas nuevas: Orden estándar, Orden de corrida, Tipo de pto (1 un vértice, 2 el punto medio de una arista, 3 el centro de una cara, 0 el centroide general, −1 una mezcla axial de control), Bloques y la cantidad de cada componente. Elige el **Diseño**:

- **Retícula simplex** (de 2 a 10 componentes): cada mezcla cuyas proporciones son múltiplos de 1 entre el **Grado de la retícula**; el grado 2 da los componentes puros y las mezclas mitad y mitad, el grado 3 las mezclas en tercios.
- **Centroide simplex**: los componentes puros, cada mezcla mitad y mitad, cada mezcla de tres en partes iguales, y así hasta la mezcla de todos en partes iguales.
- **Vértices extremos**: cuando cada componente debe quedar entre un **límite inferior** y un **límite superior**, las esquinas de la región que eso deja (el método de McLean y Anderson). **Grado del diseño** 1 corre solo las esquinas, 2 agrega el punto medio de cada arista, 3 también el centro de cada cara.

Da el **Total de los componentes** (1 para proporciones, 100 para porcentajes o la masa de un lote) y el nombre y el límite inferior de cada componente (0 si puede faltar); con límites inferiores, una retícula o un centroide llena la región más pequeña que dejan. **Agregar el centroide general** agrega la mezcla del medio, y **Agregar las mezclas axiales de control** una mezcla a medio camino entre ella y cada esquina, para que el modelo se compruebe dentro de la región y no solo en sus bordes. Luego las **Réplicas**, si **Poner cada réplica en un bloque propio**, y si **Aleatorizar las corridas dentro de cada bloque** con su **Semilla**. La vista previa cuenta las mezclas de cada tipo. El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-mezclas/) explica los diseños y el modelo que los ajusta.

### Crear un diseño de Taguchi {#doe-taguchi}

Un diseño de Taguchi busca ajustes que mantengan bueno un resultado mientras varían cosas que no puedes controlar, como los lotes de material, el desgaste de las herramientas o el clima. **Estadísticas › DOE › Diseño de Taguchi › Crear diseño de Taguchi…** escribe las corridas de un **Arreglo ortogonal** en columnas nuevas, una por factor: L4, L8, L12, L16 y L32 para factores de dos niveles, L9 y L27 para tres niveles, L16 (4⁵) para cuatro, L25 para cinco, y los mixtos L18 (una columna de dos niveles y siete de tres) y L36. Indica el **Número de factores** y luego el nombre de cada factor, sus niveles separados por punto y coma (números o palabras) y la **columna** del arreglo donde va; la columna decide cuántos niveles necesita el factor. La vista previa dice qué columnas tienen los factores y, en los arreglos de dos y tres niveles, qué columna contiene la interacción de dos factores, así que el efecto de un factor puesto ahí se mezcla con ella; L12, L18 y L36 reparten cada interacción en pequeñas partes entre sus columnas y sirven solo para efectos principales. Corre cada fila bajo cada condición de ruido y agrega una columna de resultados por cada una; luego usa [Analizar diseño de Taguchi](#doe-taguchi-analyze). Los arreglos siguen las tablas del e-Handbook de NIST/SEMATECH y de Phadke; el [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-taguchi/) los explica.

### Analizar un diseño factorial {#doe-analyze}

**Estadísticas › DOE › Diseño factorial › Analizar diseño factorial…** analiza los resultados de un diseño factorial de 2 niveles o de Plackett-Burman, lo haya escrito StatLab o lo hayas tecleado tú. Elige la **Respuesta (Y)**, los **Factores** (1 a 15 columnas, cada una con dos niveles, números o palabras; los números pueden agregar puntos centrales a medio camino) y, si las corridas se hicieron en bloques, la columna de **Bloques**. **Términos del modelo** fija la interacción más alta (las de dos factores por omisión), **Probar la curvatura con los puntos centrales** agrega un término que compara los puntos centrales con las corridas de las esquinas, y el **Nivel de significancia (α)** fija las pruebas y los márgenes de las gráficas de efectos. Obtienes el efecto de cada término (el cambio del nivel bajo al alto) y su coeficiente con su prueba, el análisis de varianza con los bloques, la curvatura y la falta de ajuste, los términos que una fracción mezcla (sus alias), la ecuación en tus propias unidades, y las gráficas de Pareto, normal y seminormal de los efectos. Cuando no queda ninguna corrida para estimar el error (un diseño sin réplicas con todos los términos), los efectos se juzgan por el método de Lenth, que toma los muchos efectos pequeños como ruido. Si algunas corridas no quedaron en sus ajustes (una corrida desviada, como una fuerza registrada en 3.42 kN donde se puso 3.5), escribe los niveles bajo y alto planeados de cada factor numérico en **Niveles planeados**, en el orden en que elegiste los factores y con punto y coma entre ellos (como `2.5 3.5` para un factor, o `150 170; ; 0.5 1.5` para dejar el segundo a los datos): cada corrida se codifica entonces como se puso de verdad, los efectos siguen siendo el cambio de bajo a alto, y En palabras sencillas dice cuántas corridas se desviaron. Sin niveles planeados, se rechaza un factor con más de dos valores además de su punto medio. El [artículo de Aprende](https://statlab.cc/es/aprende/graficas-de-efectos/) lee las gráficas.

### Analizar un diseño de parcelas divididas {#doe-split-plot-analyze}

**Estadísticas › DOE › Diseño factorial › Analizar diseño de parcelas divididas…** juzga los factores que se fijan una vez por parcela completa contra lo que difieren las parcelas completas, y los factores que cambian dentro de ellas contra lo que difieren las corridas. Tratar cada corrida como si se hubiera preparado de nuevo, como hace un análisis factorial común, hace ver a los factores difíciles más seguros de lo que son y esconde los fáciles. Elige la **Respuesta (Y)**, los **Factores difíciles de cambiar** (de 1 a 3) y los **Factores fáciles de cambiar**, hasta 10 factores en total, de 2 a 50 niveles cada uno, números o palabras, la columna de **Parcelas completas** y la de **Bloques** si la hay. La columna **Parcela completa** que escribe el diseño del propio StatLab viene ya elegida. Sin una columna de parcelas completas, las corridas que comparten bloque y ajustes de los factores difíciles son una parcela completa, lo que está mal cuando una se preparó dos veces igual; el resultado lo dice. Los **Términos del modelo** llegan hasta todas las interacciones.

Obtienes el análisis de varianza en dos partes, cada término probado contra el error de su propia parte; con factores de dos niveles, el efecto de cada término con su prueba, la ecuación en tus unidades y una gráfica de efectos para cada parte, porque las dos tienen distinta dispersión; la varianza entre parcelas completas y entre corridas; S, R² y la R² propia de cada parte; y las corridas inusuales. Cuando a una parte no le queda error, sus efectos se juzgan entre sí por el método de Lenth si hay tres o más. Todas las parcelas completas deben tener el mismo número de corridas, con los ajustes de los factores fáciles balanceados en ella: StatLab dice qué falta y rechaza lo demás. Las interacciones de las réplicas con los factores fáciles son parte del error de las corridas, donde algunos libros las dejan aparte. El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-parcelas-divididas/) trae un ejemplo.

### Analizar un diseño de cribado {#doe-screening-analyze}

**Estadísticas › DOE › Diseño de cribado › Analizar diseño de cribado…** encuentra los pocos términos que importan en un diseño de cribado definitivo o de Plackett-Burman, cuyas interacciones y cuadrados son más de los que sus corridas pueden estimar a la vez. Elige la **Respuesta (Y)**, los **Factores** (de 2 a 47) y los **Bloques** si los hay, y luego los **Términos entre los que elegir**: efectos principales, interacciones de dos factores y cuadrados (un cuadrado solo para un factor que también se corrió en su punto medio), hasta 255 términos en total. **Elegir los términos** los agrega de uno en uno y conserva el modelo con el menor AICc, por defecto; también están la selección por pasos, hacia adelante y hacia atrás por valores p y hacia adelante por BIC, como en [Ajustar modelo de regresión](#fit-regression). **Mantener el modelo jerárquico** deja entrar una interacción o un cuadrado solo con sus efectos principales. En diseños tan pequeños el BIC tiende a conservar demasiados términos.

Obtienes los pasos con la S, la R², el AICc y el BIC de cada modelo, los términos conservados con sus efectos, sus pruebas y sus gráficas de Pareto, normal y seminormal, la ecuación en tus unidades y, para cada término conservado, el efecto que quedó fuera y que más se le parece en estas corridas: los datos solos no siempre pueden distinguir uno del otro. Los valores p de los términos elegidos así se ven más seguros de lo que son, así que repite los mejores ajustes antes de cambiar el proceso. El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-cribado-definitivo/) trae un ejemplo.

### Analizar una respuesta binaria {#doe-binary}

**Estadísticas › DOE › Diseño factorial › Analizar respuesta binaria…** analiza un diseño factorial de 2 niveles o de Plackett-Burman cuyo resultado es un evento, como una pieza que pasa o falla. Elige la **Respuesta**: el conteo de eventos de cada corrida con una columna de **Ensayos** (las piezas que hizo cada corrida), o una fila por pieza con su resultado, una columna de dos valores, y el **Evento** que cuenta (el segundo valor en orden si lo dejas vacío). Luego elige los **Factores**, los **Niveles planeados** si los hay, los **Bloques**, los **Términos del modelo** y **Probar la curvatura con los puntos centrales** como en Analizar diseño factorial, la **Función de enlace** (logit, por omisión, que da la razón de probabilidades de cada factor; normit o gompit) y el **Nivel de significancia (α)**. StatLab ajusta la probabilidad del evento por regresión logística sobre los términos codificados: obtienes el efecto de cada término (el cambio en la escala del enlace del nivel bajo al alto) y su coeficiente con su prueba z, las razones de probabilidades con sus intervalos, la tabla de desviación con la prueba de chi-cuadrada de cada término, las pruebas de ajuste de desviación y de Pearson, la R² de desviación, AIC, AICc y BIC, los alias, la ecuación en tus propias unidades, las gráficas de efectos en z y las de residuos. Se rechazan los términos que separan por completo los eventos de los no eventos (un nivel donde fallaron todas las piezas, por ejemplo), pues sus efectos crecen sin límite. El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-factorial/) explica los diseños factoriales.

### Analizar un diseño de superficie de respuesta {#doe-response-surface-analyze}

**Estadísticas › DOE › Diseño de superficie de respuesta › Analizar diseño de superficie de respuesta…** ajusta una superficie curva a los resultados de un diseño central compuesto o de Box-Behnken, lo haya escrito StatLab o lo hayas tecleado tú. Elige la **Respuesta (Y)**, los **Factores** (de 2 a 10 columnas numéricas de valores) y, si las corridas se hicieron en bloques, la columna de **Bloques**. StatLab codifica cada factor −1 y +1 en sus niveles: un factor con cinco valores repartidos por igual alrededor del central (los de un diseño central compuesto) en su segundo y cuarto valores, cualquier otro en el menor y el mayor. Si hubo corridas que no quedaron en sus ajustes, lo que rompe ese patrón, escribe los niveles que se codifican −1 y +1 en **Niveles planeados**, como en un diseño factorial. **Términos** elige el modelo: el **Cuadrático completo** (cada factor, su cuadrado y la interacción de cada par, por omisión), o los términos lineales solos, con los cuadrados o con las interacciones. El **Nivel de significancia (α)** fija las pruebas. Obtienes el coeficiente de cada término en unidades codificadas con su prueba y su FIV, S, R², R²(ajust.) y R²(pred.), el análisis de varianza por bloques, términos lineales, cuadrados e interacciones con la prueba de falta de ajuste contra las corridas repetidas en el centro, la ecuación en tus propias unidades, las corridas inusuales y, con cada término lineal y cada cuadrado en el modelo, el punto estacionario: donde la superficie es plana, en unidades codificadas y en las tuyas, su respuesta predicha, y si es un máximo, un mínimo o una silla, por los valores propios; una cresta o un plano, donde una curvatura es demasiado pequeña para distinguirla del redondeo, no tiene ninguno, y cuando ningún término cuadrado destaca sobre el azar, En palabras sencillas dice que los datos no precisan la cima ni el fondo. Un punto estacionario fuera del rango que cubrieron las corridas es una conjetura; el siguiente experimento debe moverse hacia él. Para equilibrar varias respuestas, usa el [Optimizador de respuesta](#response-optimizer). El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-superficie-de-respuesta/) explica cómo leer la superficie.

### Analizar un diseño de mezclas {#doe-mixture-analyze}

**Estadísticas › DOE › Diseño de mezclas › Analizar diseño de mezclas…** ajusta el modelo de Scheffé a los resultados de un diseño de mezclas, lo haya escrito StatLab o lo hayas tecleado tú. Elige la **Respuesta (Y)**, los **Componentes** (de 2 a 10 columnas con la cantidad de cada ingrediente, en gramos, porcentaje o proporciones: StatLab divide las cantidades de cada corrida entre su total, que debe ser casi el mismo en todas) y, si los lotes se hicieron en bloques, la columna de **Bloques**. El **Modelo** es **Cuadrático** por omisión (cada componente y la mezcla de cada par), o **Lineal**, **Cúbico especial** (también la mezcla de cada trío) o **Cúbico completo** (también la mezcla dispareja de cada par). **Ajustar sobre pseudocomponentes** reescala cada componente desde lo mínimo que llevan las corridas, lo que mantiene legibles los coeficientes en un diseño con límites inferiores. El **Nivel de significancia (α)** fija las pruebas. Obtienes el coeficiente de cada término (uno lineal es la respuesta ajustada del componente puro, así que no se prueba contra 0), la desviación de cada par de la línea recta a partes iguales con su valor p, S, R², R²(ajust.) y R²(pred.), el análisis de varianza por términos lineales y grupos de mezcla con la prueba de falta de ajuste contra las mezclas repetidas, las corridas inusuales, las gráficas de residuos y la **Gráfica de trazas de respuesta**: desde la mezcla promedio corrida, una línea por componente a medida que más de él reemplaza a los demás en proporción, así que una línea que sube es de un ingrediente que aumenta la respuesta. El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-mezclas/) explica el modelo.

### Analizar un diseño de Taguchi {#doe-taguchi-analyze}

**Estadísticas › DOE › Diseño de Taguchi › Analizar diseño de Taguchi…** analiza los resultados de un diseño de Taguchi, lo haya escrito StatLab o lo hayas tecleado tú. Elige las **Respuestas** (una columna por cada condición de ruido, los resultados de una corrida lado a lado), los **Factores de control** (las columnas del arreglo, números o palabras) y la **Razón señal/ruido** que corresponde a tu meta: **Más grande es mejor** (resistencia), **Más pequeño es mejor** (desgaste, defectos), **Nominal es mejor: 10·log₁₀(media²/varianza)** (una medida en su objetivo, cuya dispersión crece con la media) o **Nominal es mejor: −10·log₁₀(varianza)** (solo la dispersión, cuando otro ajuste mueve la media); las razones nominales necesitan al menos dos respuestas. El **Nivel de significancia (α)** fija las pruebas. Obtienes la razón, la media y la desviación estándar de cada corrida; una tabla de respuesta de la razón, de las medias y de las desviaciones estándar, con la media de cada factor en cada nivel, su delta (la mayor menos la menor) y su rango; cuando el arreglo deja columnas libres, un modelo lineal de la razón y de las medias con la prueba de cada factor; las gráficas de efectos principales de la razón y de las medias; los mejores niveles, los de la razón más alta; y la razón y la media previstas ahí, que suman los efectos de los factores y por eso solo valen cuando los factores no interactúan: confirma los mejores niveles con corridas nuevas. El [artículo de Aprende](https://statlab.cc/es/aprende/diseno-de-taguchi/) trabaja un ejemplo.

### Búsqueda de componentes {#components-search}

Cuando una unidad buena y una mala del mismo ensamble difieren y nadie sabe por qué, la búsqueda de componentes intercambia piezas entre ellas hasta que el problema sigue a una pieza (el método de *World Class Quality* de Bhote). Escribe las corridas en cuatro columnas, una fila cada una: la **Etapa** (1 para la mejor y la peor unidad tal como se armaron y después de cada desarmado y rearmado, 2 para un intercambio, 3 para la corrida de confirmación que intercambia a la vez todas las piezas importantes), la **Pieza intercambiada** (vacía en la etapa 1; las piezas de un grupo separadas por comas o +), el **Resultado de la mejor unidad** (con la pieza de la peor, en un intercambio) y el **Resultado de la peor unidad** (con la pieza de la mejor). **Estadísticas › Herramientas de causa dominante › Búsqueda de componentes…** toma las cuatro columnas.

StatLab lee de la etapa 1 si es mejor más alto o más bajo y revisa que cada lectura de la mejor supere a cada una de la peor y que D, la distancia entre las medianas, sea al menos 1.25 veces d, el rango promedio de los rearmados, la regla de Bhote. Los límites de decisión de cada unidad son su mediana ± t·d/d₂*, con d₂* y t calculados para el número de lecturas. Cada intercambio se lee como sin importancia (las dos se quedan dentro de sus límites), importante (una o las dos salen de ellos) o la causa dominante (las unidades cambian de lugar), y cada pieza recibe su veredicto, con una gráfica de cada resultado contra ambas bandas. Con hasta cuatro piezas importantes, cada corrida también se lee como un factorial de ellas, con el efecto de cada pieza, sus interacciones y sus pruebas. El [artículo de Aprende](https://statlab.cc/es/aprende/busqueda-de-componentes/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) hace uno con dos bombas.

### Búsqueda de variables {#variables-search}

La búsqueda de variables hace lo mismo con los ajustes del proceso: de 5 a 20 sospechosas, cada una con un nivel mejor y uno marginal. Escribe las corridas en cuatro columnas: la **Etapa** (1 para todo mejor y todo marginal, 2 para un intercambio, 3 para la corrida de confirmación), el **Ajuste intercambiado** (vacío en la etapa 1; los nombres de un grupo separados por comas o +), el **Resultado de los ajustes mejores** (los ajustes intercambiados en su nivel marginal, los demás en el mejor) y el **Resultado de los ajustes marginales** (los ajustes intercambiados en el mejor, los demás en el marginal). **Estadísticas › Herramientas de causa dominante › Búsqueda de variables…** las toma.

La revisión de la etapa 1, los límites de decisión y los veredictos son los de la búsqueda de componentes; un ajuste cuyo grupo se quedó dentro de sus límites queda descartado, uno intercambiado solo que se movió es importante, y uno que solo se intercambió en grupos que se movieron queda sin resolver. Con dos a cuatro ajustes importantes, cada corrida se lee como un factorial de ellos, con las corridas de cada combinación promediadas, el efecto de cada ajuste, sus interacciones y sus pruebas t; con más de cuatro, o una combinación que ninguna corrida cubre, StatLab dice qué corridas agregar. El [artículo de Aprende](https://statlab.cc/es/aprende/busqueda-de-variables/) trabaja un ejemplo.

### Gráfica de concentración {#concentration-chart}

Una gráfica de concentración muestra en qué parte de la pieza caen los defectos. StatLab no toma una imagen de la pieza: marca los defectos en un dibujo como siempre y luego escribe lo que dicen las marcas. **Estadísticas › Herramientas de causa dominante › Gráfica de concentración…** trabaja **Por zona**, con una columna de **Zona** con una fila por defecto, o cada zona una vez con una columna de **Conteos**, y una columna de **Áreas de las zonas** opcional cuando las zonas son de distinto tamaño; o **Por posición en una cuadrícula**, con columnas de **Posición X** y **Posición Y**, **Conteos** opcionales, las **Columnas de la cuadrícula** y **Filas de la cuadrícula** (contadas desde la izquierda y desde abajo) y, si las posiciones no llegan a los bordes de la pieza, sus bordes izquierdo, derecho, inferior y superior.

El resultado da el conteo de cada zona o celda, su parte del área, su conteo esperado, su densidad (observados entre esperados) y su desviación estandarizada, los lugares más densos y cuántos defectos tienen, y la prueba chi-cuadrada de una distribución pareja por área. Cuando algunos lugares esperan menos de 5 defectos, agrega el valor p exacto, contando cada forma en que pueden caer los defectos, o, cuando son demasiadas formas, uno simulado con la **Semilla** y las **Simulaciones** que des. Por zona, los conteos se dibujan como barras; en una cuadrícula, como un mapa de calor sombreado de claro a oscuro. El [artículo de Aprende](https://statlab.cc/es/aprende/grafica-de-concentracion/) trabaja un ejemplo.
### Prueba de conteo de extremos de Tukey {#end-count}

**Estadísticas › Herramientas de causa dominante › Prueba de conteo de extremos de Tukey…** pregunta si dos grupos difieren en nivel mirando solo los extremos de su orden combinado: los valores de un grupo arriba de todos los del otro, más los valores del otro debajo de todos los del primero. Pon los grupos en **Cada grupo en su propia columna** (**Primer grupo** y **Segundo grupo**) o **Ambos grupos en una columna, con una columna que nombra el grupo de cada fila** (una columna de **Valores** y una columna de **Grupos** que nombre dos grupos). Un valor empatado con el último del otro grupo cuenta como medio. El resultado da el conteo de extremos, qué grupo tiene el extremo superior, la probabilidad exacta de un conteo al menos así de grande cuando los grupos no difieren (contada sobre todas las formas en que los valores pudieron repartirse entre los grupos, empates incluidos; pasados 500 valores, la fórmula de Tukey para grupos grandes, y lo dice), el conteo frente a los conteos críticos de Tukey 7, 10 y 13 (cerca de 5%, 1% y 0.1%, con su corrección para grupos de tamaño desigual, que resta uno o más al conteo; el veredicto mismo usa la probabilidad exacta), la confianza de Bhote para el conteo (6 para 90%, 7 para 95%, 10 para 99%, 13 para 99.9%), las medianas de ambos grupos y una gráfica en orden de rango. Un conteo de 0 no muestra que los grupos sean iguales: un grupo que se dispersa más puede tener ambos extremos. El [artículo de Aprende](https://statlab.cc/learn/tukey-end-count-test/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) compara dos programas de soldadura.

### Prueba B vs C {#b-vs-c}

**Estadísticas › Herramientas de causa dominante › Prueba B vs C…** confirma que una forma mejor (B) le gana a la actual (C) con pocas unidades de cada una, por lo común 3 y 3, hechas en orden aleatorio. Elige las columnas de **B: unidades hechas de la forma mejor** y **C: unidades hechas de la forma actual**, y si **Los valores mejores son** **Más altos** o **Más bajos**. StatLab ordena todas las unidades juntas: si cada B le gana a cada C, la probabilidad de eso por azar es 1/C(n_B + n_C, n_B), 1/20 = 0.05 para 3 y 3; si se traslapan, da la prueba exacta unilateral de Mann-Whitney de los rangos de B. También da la distancia entre la peor B y la mejor C, la diferencia de las medianas y una gráfica de las unidades en orden de rango. Hasta 100 unidades en total. El [artículo de Aprende](https://statlab.cc/learn/b-vs-c-test/) explica la prueba, y [Ayuda › Ejemplos](#examples) prueba capuchones de electrodo nuevos.

### Comparaciones pareadas {#paired-comparisons}

**Estadísticas › Herramientas de causa dominante › Comparaciones pareadas…** compara unidades buenas con malas, una característica medida a la vez, para encontrar qué distingue a las malas. Pon una fila por unidad: una columna por característica y una columna que diga si la unidad es buena o mala (dos valores). Elige las **Características**, la **Columna de bueno/malo** y escribe el **Valor que significa bueno**. StatLab calcula el conteo de extremos de Tukey de cada característica entre las unidades buenas y las malas con su probabilidad exacta, las ordena, el conteo mayor primero, y marca las que Bhote lee como 90% de confianza o más (un conteo de 6) y 95% (7); la tabla da las medianas de ambos grupos y qué grupo va más alto, y las gráficas en orden de rango muestran las primeras características. Con muchas características, una puede destacar por azar, y lo que difiere puede ser un efecto del problema y no su causa, así que confirma a un sospechoso con una prueba B vs C. El [artículo de Aprende](https://statlab.cc/learn/paired-comparisons/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) compara soldaduras por puntos que pasaron y que fallaron.

### Búsqueda de producto/proceso {#product-process-search}

**Estadísticas › Herramientas de causa dominante › Búsqueda de producto/proceso…** hace lo mismo con los registros del proceso de unidades buenas y malas: los ajustes y lecturas registrados al hacer cada unidad, como las presiones, temperaturas y tiempos de una máquina. Elige los **Parámetros del proceso**, la **Columna de bueno/malo** y el **Valor que significa bueno**. Cada parámetro recibe su conteo de extremos y su probabilidad exacta, ordenados, con sus medianas para las unidades buenas y las malas, así que la condición que distingue a las malas sube a la cima. Ajusta al principal sospechoso a propósito, alto y bajo, para confirmarlo. El [artículo de Aprende](https://statlab.cc/learn/product-process-search/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) busca en los registros de la soldadora.

### Análisis de tendencia {#trend-analysis}

**Estadísticas › Series de tiempo › Análisis de tendencia…** ajusta una sola curva suave del tiempo a una **Serie**, un valor por periodo en orden de tiempo, y la prolonga. Elige el **Tipo de modelo**: **Lineal** (el mismo cambio cada periodo), **Cuadrático** (un cambio que crece o se reduce de forma constante), **Crecimiento exponencial** (la misma proporción cada periodo) o **Curva S** (la logística de Pearl y Reed, que se nivela hacia un techo); los dos últimos necesitan todos los valores mayores que 0. Da el **Número de pronósticos** y, para ver cómo le habría ido al modelo con datos que no vio, un **Origen del pronóstico**, la última fila que se ajusta. Una celda vacía se deja fuera y conserva su periodo.

El resultado da la ecuación, MAPE (la media de los errores como porcentaje de los valores), MAD (la media del tamaño de los errores) y MSD (la media de sus cuadrados) para comparar modelos, los pronósticos (con los valores reales después de un origen), el ajuste y el error de cada periodo y una gráfica de los datos, los ajustes y los pronósticos. El exponencial y la curva S se ajustan por mínimos cuadrados no lineales en la escala de los propios datos; cuando el b₀ de la curva S sale en 0 o por debajo, los datos no muestran techo y el resultado lo dice, y cuando su b₂ sale por encima de 1 la curva baja, así que 10ᵃ/b₀ es el nivel del que parte y no uno al que se acerca. Valores que se dispersan alrededor de un nivel sin subir ni bajar no dan a la curva S un mejor ajuste, y el resultado dice que se pruebe otro modelo. El análisis de tendencia no tiene parte estacional ni intervalos alrededor de sus pronósticos: para una serie con estaciones usa la [Descomposición](#decomposition). Los números se comprueban con fracciones exactas y mpmath, la tornillería del [artículo de Aprende](https://statlab.cc/learn/trend-analysis/) y el censo de los Estados Unidos, y [Ayuda › Ejemplos](#examples) ajusta las bolsas vendidas de la tostadora de café.

### Descomposición {#decomposition}

**Estadísticas › Series de tiempo › Descomposición…** separa una **Serie** con estaciones en una tendencia, índices estacionales y lo que sobra, y pronostica con la tendencia y las estaciones juntas. Da la **Longitud estacional** (12 para meses, 4 para trimestres, 7 para días de la semana), el **Tipo de modelo**, **Multiplicativo** cuando las oscilaciones estacionales crecen con el nivel o **Aditivo** cuando mantienen su tamaño, los **Componentes del modelo**, **Tendencia más estacional** o **Solo estacional**, y el **Lugar del primer valor en la estación** cuando la serie no empieza al inicio de una estación (4 para una serie mensual que empieza en abril). La serie no debe tener celdas vacías dentro, al menos dos estaciones completas y, para el modelo multiplicativo, todos los valores mayores que 0. Da el **Número de pronósticos** y un **Origen del pronóstico** opcional.

StatLab usa el método clásico: un promedio móvil centrado de una estación, la razón de cada valor con él (o su diferencia), la mediana de las razones de cada estación reescalada para promediar 1 (o sumar 0) como su índice, y una recta de mínimos cuadrados por los datos sin las estaciones. El resultado da los índices, la recta de tendencia (o el nivel, con solo estacional), MAPE, MAD y MSD, los pronósticos, el promedio móvil, la razón, la tendencia, la estación, el ajuste, el error y los valores sin tendencia y desestacionalizados de cada periodo, y gráficas de los datos con los ajustes y pronósticos, de cada componente y de los índices. Los números se comprueban con fracciones exactas, las bombas circuladoras del [artículo de Aprende](https://statlab.cc/learn/decomposition/) y los pasajeros aéreos de Box y Jenkins, y [Ayuda › Ejemplos](#examples) separa las bolsas vendidas de la tostadora de café en tendencia y meses.
### Conglomerado de observaciones {#cluster-observations}

El análisis de conglomerados agrupa elementos (piezas, lotes, máquinas, proveedores) que se parecen en varias mediciones a la vez. **Estadísticas › Multivariado › Conglomerado de observaciones…** toma de 2 a 50 **Variables** numéricas, una fila por elemento, con una columna opcional de **Etiquetas de las observaciones**; marca **Estandarizar las variables** cuando están en unidades distintas, para que ninguna cuente más por su escala. Elige la **Distancia** (**Euclidiana**, la predeterminada, **Euclidiana al cuadrado**, **Manhattan**, o **Pearson** y **Pearson al cuadrado**, que dividen cada diferencia al cuadrado entre la varianza de su variable) y el **Enlace**, la regla para la distancia entre dos conglomerados (**Simple**, el predeterminado, **Completo**, **Promedio**, **Centroide**, **Mediana**, **McQuitty** o **Ward**). En **Partición final**, da el **Número de conglomerados** que conservar o un **Nivel de similitud**, que hace las uniones en orden mientras su similitud, 100 × (1 − d / d_máx), sea al menos ese nivel.

StatLab empieza con cada elemento solo y une los dos conglomerados más cercanos en cada paso, actualizando las distancias con las fórmulas de Lance y Williams. El resultado lista cada unión con sus niveles de similitud y de distancia, los conglomerados unidos, el número del conglomerado nuevo y su tamaño, y dibuja el dendrograma, con los conglomerados finales en color y el corte punteado. Para la partición final da el tamaño de cada conglomerado, su suma de cuadrados dentro del conglomerado y la distancia promedio y máxima a su centroide, los centroides (y, si se estandarizó, las medias de cada conglomerado en las unidades de los datos), las distancias entre centroides y el conglomerado de cada elemento. Las filas con un valor faltante se dejan fuera y se cuentan. Cuando dos distancias empatan (a no más de 10⁻¹² de la mayor distancia), se une primero el par con los números de fila más bajos; el software de calidad habitual no dice cómo rompe los empates, así que su orden puede diferir ahí. Los enlaces de Ward, centroide y mediana tienen su significado de libro con distancias euclidianas al cuadrado; con otras, una unión puede pasar la mayor distancia, una similitud menor que 0. Los números se comprueban con los ejemplos resueltos de Johnson y Wichern y los dados de extrusión del [artículo de Aprende](https://statlab.cc/es/aprende/conglomerado-de-observaciones/), y [Ayuda › Ejemplos](#examples) agrupa los 18 cafés de la tostaduría por sus calificaciones de cata.

### Conglomerado de variables {#cluster-variables}

**Estadísticas › Multivariado › Conglomerado de variables…** agrupa de 2 a 50 **Variables** numéricas según qué tan de cerca se mueven juntas, para hallar mediciones que llevan la misma información. La **Distancia** es **Correlación (1 − r)**, la predeterminada, o **Correlación absoluta (1 − |r|)**, que también pone cerca las variables que se mueven en direcciones opuestas; el **Enlace** y la **Partición final** son como en el conglomerado de observaciones, con la similitud dividida entre la mayor distancia posible (2 para 1 − r, 1 para 1 − |r|). El resultado da las correlaciones de Pearson entre las variables (sobre las filas en que todas tienen un valor), cada unión, el dendrograma y las variables de cada conglomerado final. El corte pone cada variable en algún lugar, así que En palabras sencillas nombra cualquier variable cuya correlación promedio con el resto de su conglomerado (en valor absoluto, con 1 − |r|) es menor que 0.3, como una que está ahí solo por el corte. El [artículo de Aprende](https://statlab.cc/es/aprende/conglomerado-de-variables/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) agrupa las seis calificaciones del panel de café.
### Autocorrelación {#autocorrelation}

**Estadísticas › Series de tiempo › Autocorrelación…** revisa si las lecturas tomadas en orden de tiempo se apoyan en las anteriores, como las de un baño, un horno o una herramienta que se desgasta poco a poco, antes de confiar en una gráfica de control o en una prueba que supone valores independientes. Elige la **Serie**: una columna de lecturas tomadas a intervalos regulares. Deja **Número de rezagos** en blanco para el de omisión (n/4 hasta 240 valores, √n + 45 por encima) o da uno de 1 a la mitad de los valores (a lo más 1000, porque más allá de la mitad menos de la mitad de los valores forman pares), y pon **Diferencias en el rezago** para tomar primero cada valor menos el de esos pasos antes (1 para una tendencia, 12 para una temporada mensual; 0 para ninguna). Las celdas vacías en los extremos de la columna se dejan fuera; un hueco dentro de la serie se rechaza, así que llénalo o acorta la serie. StatLab da la autocorrelación de cada rezago, el error estándar de Bartlett, t, el límite ±t(n − 1; 0.975)·EE, que se ensancha con el rezago como lo traza el software de calidad habitual, y la Q de Ljung y Box con sus grados de libertad y su valor p, con un correlograma cuyas barras fuera de los límites punteados son rojas. El [artículo de Aprende](https://statlab.cc/es/aprende/autocorrelacion/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) revisa la temperatura de salida de un tostador de café.

### Autocorrelación parcial {#partial-autocorrelation}

**Estadísticas › Series de tiempo › Autocorrelación parcial…** muestra cuántas lecturas atrás recuerda un proceso: el lazo entre una lectura y la de k pasos antes una vez descontadas las lecturas intermedias. Toma la misma **Serie**, el **Número de rezagos** y las **Diferencias en el rezago**, calcula los valores a partir de las autocorrelaciones con la recursión de Durbin–Levinson y da cada uno con su t y los límites ±t(n − 1; 0.975)/√n, con un correlograma. Un corte después del rezago p apunta a un proceso autorregresivo de orden p. El [artículo de Aprende](https://statlab.cc/es/aprende/autocorrelacion-parcial/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) encuentra que el tostador recuerda un minuto.

### Correlación cruzada {#cross-correlation}

**Estadísticas › Series de tiempo › Correlación cruzada…** encuentra si una serie se mueve con otra con algún retraso, como una promoción y las ventas del mes siguiente, o la humedad de una cabina y el peso del recubrimiento 20 minutos después. Elige la **Primera serie**, la que puede adelantarse, y la **Segunda serie**, ambas en orden de tiempo y del mismo largo. En el rezago k StatLab empareja la primera serie en el tiempo t + k con la segunda en el tiempo t, así que un pico en un rezago negativo indica que la primera serie se adelanta esos periodos, como lo leen R y el software de calidad habitual. Deja **Número de rezagos** en blanco para √n + 10 en cada sentido (a lo más la mitad de los valores y 1000), y usa **Diferencias en el rezago** cuando alguna serie sube o repite una temporada, porque eso hace parecer vinculado cada rezago. Da la correlación cruzada en cada rezago con los límites ±2/√n y un correlograma. El [artículo de Aprende](https://statlab.cc/es/aprende/correlacion-cruzada/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) muestra que la promoción se adelanta un mes a las ventas de la tostaduría una vez quitada la temporada.
### Componentes principales {#principal-components}

Cuando una pieza, lote o tanda tiene muchas mediciones que suben y bajan juntas, los componentes principales las reemplazan con unas pocas variables nuevas que llevan la mayor parte de su variación. **Estadísticas › Multivariado › Componentes principales…** toma de 2 a 50 **Columnas** numéricas (las filas con un valor faltante en cualquiera se dejan fuera, y el resultado dice cuántas), la **Matriz** (**Correlación**, la predeterminada, que pone en pie de igualdad columnas en unidades distintas, o **Covarianza**, para columnas en las mismas unidades), un **Número de componentes** opcional que describir, y **Listar las puntuaciones de cada fila**.

El resultado da el valor propio de cada componente, la parte de la variación que lleva y el total acumulado; los vectores propios, los coeficientes que forman cada componente a partir de las columnas, con el coeficiente más grande de cada uno hecho positivo, para que los signos no cambien de una corrida a otra (otro programa puede mostrar un componente con todos sus signos invertidos, y es el mismo componente); la media y la desviación estándar de cada columna y la matriz; una gráfica de sedimentación con una línea en el valor propio promedio (1 con la matriz de correlación), la línea usual para decidir cuántos componentes conservar; una gráfica de las puntuaciones de cada fila en los dos primeros componentes, calculadas con los valores centrados (estandarizados con la matriz de correlación) para que las puntuaciones de cada componente promedien 0; y una gráfica de cargas con los coeficientes de cada columna en ellos. Cuando dos valores propios son iguales, sus vectores propios no son únicos, y el resultado no da ninguno para ellos. Una columna sin dispersión se rechaza. Los valores propios se calculan en aritmética doble-doble y se comprueban contra el ejemplo de las obleas del e-Handbook y los lotes de resina del [artículo de Aprende](https://statlab.cc/es/aprende/componentes-principales/); [Ayuda › Ejemplos](#examples) encuentra lo que tienen en común las seis calificaciones de cata de la tostadora de café.

### Análisis factorial {#factor-analysis}

Cuando muchas respuestas o mediciones suben y bajan juntas porque unas pocas cosas ocultas las mueven, el análisis factorial busca esos factores ocultos y dice qué columnas pertenecen a cada uno. **Estadísticas › Multivariado › Análisis factorial…** toma de 3 a 50 **Columnas** numéricas, con **Filas de datos** o con una matriz de correlación o covarianza escrita en la hoja de trabajo (una fila por cada columna; basta la mitad), y después:

- **Matriz**: **Correlación** o **Covarianza**, como en [componentes principales](#principal-components).
- **Extracción**: **Componentes principales**, o **Máxima verosimilitud**, que además prueba si los factores bastan.
- **Número de factores**: vacío para uno por cada valor propio por encima del promedio.
- **Rotación**: **Varimax** (la predeterminada), **Quartimax**, **Equimax**, **Orthomax con gamma** o **Ninguna**. Una rotación gira los factores para que cada columna cargue sobre todo en uno, lo que hace más fácil nombrarlos y no cambia nada del ajuste.
- **Ordenar las columnas por el factor en el que más cargan**, y **La matriz, y lo que los factores dejan de ella**.

El resultado da las cargas antes y después de la rotación con la comunalidad de cada columna (la parte de ella que explican los factores), la varianza que explica cada factor, una gráfica de sedimentación, una gráfica de cargas, los coeficientes de las puntuaciones y una gráfica de las puntuaciones de cada fila. Cuando no hay señal de que las columnas se muevan juntas (la prueba de esfericidad de Bartlett), lo dice primero, porque entonces no hay nada que los factores puedan encontrar. Cuando la máxima verosimilitud deja a una columna sin varianza propia (un caso Heywood), el resultado lo dice, porque suele indicar demasiados factores o muy pocas filas. StatLab lista los factores desde el que más explica, con la carga más grande de cada uno positiva; otro programa puede darles otro orden o signo, y es la misma solución. El [artículo de Aprende](https://statlab.cc/es/aprende/analisis-factorial/) trabaja un ejemplo. [Ayuda › Ejemplos](#examples) encuentra los dos factores detrás de las seis calificaciones de un panel de cata.

### Análisis discriminante {#discriminant-analysis}

Cuando sabes en qué grupo cayeron lotes, piezas o clientes anteriores y tienes mediciones de cada uno, el análisis discriminante construye una regla que clasifica los nuevos. **Estadísticas › Multivariado › Análisis discriminante…** toma la columna de **Grupos conocidos** (de 2 a 20, números o texto), de 1 a 50 **Predictores** numéricos, y:

- **Regla**: **Lineal**, cuando los grupos tienen dispersiones parecidas, o **Cuadrática**, que da a cada grupo su propia dispersión y necesita más filas.
- **Qué tan común es cada grupo**: **Todos por igual**, **Como en estas filas** o **Como se indique**, una probabilidad por grupo.
- **Validación cruzada: juzgar cada fila con la regla de todas las demás**, marcada al empezar: el conteo más justo de los errores de la regla, porque una regla favorece a las filas con las que se construyó.
- **Listar todas las filas, no solo las puestas en otro grupo**, y **Las medias, desviaciones estándar y matrices de covarianza de los grupos**.

Una fila con sus predictores pero sin grupo se clasifica: deja vacío el grupo del lote nuevo, y el resultado da el grupo al que más se parece, la probabilidad de cada uno y un aviso cuando no se parece a ninguno. El resultado da también las tablas de los grupos verdaderos frente a los que da la regla, las distancias al cuadrado entre los grupos, las funciones lineales, las filas puestas en otro grupo con sus probabilidades, y un mapa de las filas en las direcciones que mejor separan los grupos. Las constantes de las funciones lineales incluyen el logaritmo de la probabilidad previa de cada grupo. El [artículo de Aprende](https://statlab.cc/es/aprende/analisis-discriminante/) trabaja un ejemplo; los números se comprueban con los lirios de Fisher contra fracciones exactas. [Ayuda › Ejemplos](#examples) dice cómo se tostó un café a partir de tres lecturas rápidas de laboratorio.

### Análisis de correspondencia {#correspondence-analysis}

Una tabla de conteos con muchas filas y columnas esconde su patrón. El análisis de correspondencia la dibuja como un mapa, donde las filas y columnas que van juntas quedan del mismo lado del centro. **Estadísticas › Multivariado › Análisis de correspondencia…** toma sus **Datos** de una de tres formas:

- **Dos columnas de categorías, una fila por elemento**, con **Frecuencias** opcionales.
- **Una tabla escrita en columnas de conteos**: las **Columnas de conteos**, con una columna opcional de **Nombres de las filas**.
- **Varias columnas de categorías (correspondencia múltiple)**: de 2 a 50 **Variables**, con 100 categorías como máximo en total.

Las filas, columnas o variables **suplementarias** se colocan en el mapa, pero no lo trazan. El **Número de ejes** es 2 para un mapa; desde 3, el tercer eje se dibuja contra los dos primeros. Para una tabla, el **Mapa** es **Simétrico**, **Filas entre las columnas** o **Columnas entre las filas**, y **La tabla, sus conteos esperados, residuos y perfiles** agrega esas tablas.

El resultado da la prueba chi-cuadrada de que las filas y las columnas son independientes, la inercia de cada eje (su parte del alejamiento de la tabla respecto a la independencia) y, para cada punto, su calidad (qué tan bien lo muestra el mapa), su masa y su parte de la inercia, con su coordenada, correlación al cuadrado y contribución en cada eje. Para varias variables da también las inercias ajustadas con el método de Greenacre, porque los porcentajes simples siempre parecen bajos. En el mapa simétrico, la distancia entre una fila y una columna no mide nada; lee la dirección. Revisa primero la prueba: sin evidencia de que filas y columnas estén relacionadas, el mapa dibuja ruido. El [artículo de Aprende](https://statlab.cc/es/aprende/analisis-de-correspondencia/) trabaja un ejemplo, y los números reproducen el ejemplo del tabaco de Greenacre. [Ayuda › Ejemplos](#examples) pone en un mapa las quejas de una tostaduría por canal de venta.

### Árbol de decisión {#decision-tree}

Un árbol de decisión convierte registros en reglas: "si la presión es de 61.5 MPa o menos, probablemente tendrá fuga". **Estadísticas › Análisis predictivo › Árbol de decisión…** toma la **Respuesta** (texto para clases, números para una medición, o números que representan clases si marcas **Estos números nombran clases**) y hasta 50 **Predictores continuos** y **categóricos**. Las filas por los predictores pueden llegar a unas 350,000 con 10 partes y 1,250,000 con 5, con 100,000 filas como máximo.

- **Cómo juzgar el árbol** decide si puedes creerle. **Por turnos** (10 partes, salvo que lo cambies), cada parte de las filas juzga un árbol que nunca la vio y cuyo tamaño se eligió sin ella; **Con una parte de las filas apartada** separa algunas una sola vez para juzgar, mientras las demás eligen el tamaño por turnos; juzgarlo con sus propias filas lo favorece, y el resultado lo dice. Da el lote o número de pieza en **Filas que van juntas** cuando varias filas vienen de uno mismo. La **Semilla** reparte las filas, así que la misma semilla da el mismo resultado.
- **Tamaño del árbol**: el menor cuyo error está a no más de un error estándar del mejor (recomendado), el de menor error, o como máximo el número de hojas que pidas. **Máximo de preguntas seguidas**, **Mínimo de filas para hacer una pregunta** (10) y **Mínimo de filas en una hoja** (3) lo limitan mientras crece.
- Para clases, **Qué tan común es cada clase** puede ser como en estas filas, todas por igual o como lo des: con un defecto raro, todas por igual evita que el árbol lo llame todo bueno. Entonces una hoja puede responder con una clase que pocas de sus filas eran, así que cada regla da las cuentas de las propias filas.

El resultado dibuja el árbol, que se lee desde arriba, con el **sí** de cada pregunta primero; un árbol de más de 20 hojas se dibuja plegado, con la regla de cada hoja en una lista debajo. En palabras sencillas empieza por si el árbol le gana por más que el azar a dar la misma respuesta a todas las filas; si no, lo dice primero y no ofrece reglas para usar. Luego vienen la exactitud con filas que no había visto junto a la de la respuesta más común y a la de las filas propias, la tabla de clases verdaderas contra predichas y la curva ROC (o R², el error típico y el ajuste contra los valores reales), el error de cada tamaño y la importancia de cada predictor. Una fila con predictores pero sin respuesta se predice, y se marca cuando un predictor queda fuera de los datos. Las filas con predictores faltantes se usan: cada pregunta aprende hacia dónde enviarlas, donde el software de calidad habitual suele usar divisiones sustitutas. Importancia no es causa, y un punto de corte no es una ley de la naturaleza: confirma una regla con una prueba planeada. El [artículo de Aprende](https://statlab.cc/es/aprende/arbol-de-decision/) resuelve un ejemplo a mano.

### Bosque aleatorio {#random-forest}

Un bosque aleatorio pregunta a cientos de árboles de decisión, cada uno crecido con su propio sorteo de las filas y con unos cuantos predictores para elegir en cada pregunta, y promedia sus respuestas: suele predecir mejor que un solo árbol, pero no da reglas para leer. **Estadísticas › Análisis predictivo › Bosque aleatorio…** toma la **Respuesta** (texto para clases, números para una medición, o números que representan clases si marcas **Estos números nombran clases**) y hasta 200 **Predictores continuos** y **categóricos**, con hasta 100,000 filas; los tres límites comparten uno de tiempo, así que 10 predictores y 300 árboles admiten unas 36,000 filas.

- **Cómo juzgar el bosque**: **Cada fila con los árboles que nunca la vieron** (recomendado) no cuesta nada, pues cada árbol deja fuera cerca de un tercio de las filas; **Por turnos** o **Con una parte de las filas apartada** hacen crecer más bosques para juzgarlo. Da el lote o número de pieza en **Filas que van juntas** cuando varias filas vienen de uno mismo: un árbol las sortea o las deja fuera todas.
- **Número de árboles** (300, hasta 3000): más nunca perjudican, y la gráfica del error según el número de árboles muestra cuándo parar. **Predictores que prueba cada división** (un tercio de ellos para un número, su raíz cuadrada para clases) y **Mínimo de filas en una hoja** (5 y 1) se dejan vacíos para los valores usuales. La **Semilla** fija todos los sorteos.
- Para clases, **Qué cuenta igual** puede ser cada fila o cada clase, lo que busca más una rara cuando el **Mínimo de filas en una hoja** es de cerca de una vigésima parte de las filas (con hojas de una sola fila no cambia casi nada) y da puntuaciones en vez de probabilidades, y con dos clases **Clase que se busca** es aquella cuya probabilidad muestran las gráficas.

El resultado compara la exactitud del bosque con filas que sus árboles no habían visto con la de sus propias filas y con la suposición más simple; cuando no lo hace mejor que suponer, En palabras sencillas lo dice primero. Luego vienen la tabla de clases verdaderas contra predichas y la curva ROC (o el ajuste contra los valores reales), el error según el número de árboles, cuánto vale cada predictor (cuánto peor lo hace el bosque cuando sus valores se barajan, y si eso se distingue del azar pesando todos los predictores juntos; "quizá" marca el que solo lo hace por su cuenta), cómo se mueve la predicción con los principales, los errores más grandes y una predicción para cada fila con predictores pero sin respuesta, marcada cuando queda más allá de los datos. El rango de los árboles junto a un número predicho muestra cuánto discrepan; no es un intervalo en el que deba caer una pieza nueva. Un bosque demasiado grande para terminar en un tiempo razonable (unas 10,000 filas de 20 predictores con 1,000 árboles) se rechaza con lo que hay que cambiar. El [artículo de Aprende](https://statlab.cc/es/aprende/bosque-aleatorio/) resuelve un ejemplo.

### Potenciación del gradiente {#gradient-boosting}

La potenciación del gradiente suma muchos árboles pequeños, cada uno corrigiendo un poco de lo que los anteriores aún fallan. Suele predecir mejor que un solo árbol, a cambio de reglas que nadie puede leer. **Estadísticas › Análisis predictivo › Potenciación del gradiente…** toma la **Respuesta** (números, o de 2 a 10 clases; números que representan clases si marcas **Estos números nombran clases**) y hasta 50 **Predictores continuos** y **categóricos**, con hasta 100,000 filas. No los dos al máximo: con los ajustes habituales, 100,000 filas de 23 predictores o 48,000 filas de 50, y con tres o más clases, esas cantidades divididas entre las clases. Las filas con predictores faltantes se usan.

- **Cómo juzgar el modelo.** Si lo dejas a StatLab, hasta 2,000 filas se juzgan **por turnos**, cada quinta parte con un modelo que nunca la vio; con más filas, se aparta el 30%. Da el lote o número de pieza en **Filas que van juntas** cuando varias filas vienen de uno mismo. Juzgar el modelo con las filas de las que aprendió lo favorece, y el resultado lo dice.
- **Máximo de árboles por añadir** (300) y **Detenerse en el número que mejor predice las filas apartadas.** La exactitud que se da nunca sale de las filas que eligieron el número de árboles, así que la elección no la favorece.
- **Tasa de aprendizaje** (0.1): la parte de la corrección de cada árbol que se añade. Redúcela a la mitad y permite el doble de árboles para un modelo más firme.
- **Tamaño de cada árbol**: 3 preguntas seguidas, salvo que lo cambies, o un número de hojas, con al menos 5 filas en cada hoja. Con 1 pregunta los predictores solo se suman; con 3, hasta tres pueden actuar juntos.
- **Parte de las filas de la que aprende cada árbol** (0.5), al azar, y **Predictores probados en cada pregunta** (todos). La **Semilla** inicia cada sorteo, así que la misma semilla da el mismo resultado.
- Para clases, **Cuánto cuenta cada clase**: según lo frecuente que es, o lo mismo para todas, lo que evita ignorar un defecto raro. Con dos clases puedes nombrar aquella cuya probabilidad se muestra.

El resultado empieza por decir si el modelo supera a la respuesta simple (la media, o la proporción de cada clase) en filas apartadas, contando grupos completos cuando los nombras; cuando hay filas que repiten exactamente todos sus predictores y no nombraste ninguno, pregunta si comparten un lote. Una probabilidad de casi 0 para lo que luego pasó cuenta como 1 entre el doble de las filas juzgadas, o la pérdida logarítmica no tendría fin: el resultado dice cuándo actúa eso, y nunca afirma que el modelo supere a la respuesta simple gracias a ello. Luego vienen el error según el número de árboles, con el que se conserva marcado; la importancia de cada predictor (por las divisiones de los árboles, y por cuánto crece el error en filas apartadas al barajar sus valores, con un **quizá** cuando no es más de lo que lograría el más afortunado entre tantos); la predicción media a lo largo de los cuatro más importantes; cuánto actúan juntos sus pares, con el más fuerte puesto a prueba contra árboles que solo pueden sumar efectos; las predicciones contra los valores reales o la tabla de clases con la curva ROC; y las filas en que más falla. Una fila con predictores pero sin respuesta se predice, y se marca cuando un predictor queda fuera de los datos, donde el modelo solo repite lo que aprendió en el borde. Aquello en que se apoya no es lo que causa el resultado: confírmalo con un ensayo planeado. Una petición demasiado grande se rechaza con qué cambiar. El [artículo de Aprende](https://statlab.cc/es/aprende/potenciacion-del-gradiente/) trabaja un ejemplo.

### Comparación automática de modelos {#model-comparison}

¿Qué tipo de modelo debe predecir este resultado? **Estadísticas › Análisis predictivo › Comparación automática de modelos…** prueba varios con las mismas filas y juzga cada uno con filas de las que no aprendió. Toma la **Respuesta** (números, o de 2 a 10 clases; números que representan clases si marcas **Estos números nombran clases**) y hasta 50 **Predictores continuos** y **categóricos**, con 10 a 100,000 filas. No los dos al máximo: con todos los modelos y 10 partes caben unas 12,000 filas de 5 predictores, 6,500 de 10 o 1,700 de 20 cuando la respuesta es un número, 11,000, 4,200 o 600 para dos clases, y menos para más clases. Con menos partes o modelos caben más filas: la primera regresión y el árbol de decisión admiten 100,000 filas de 20 predictores.

- **Modelos que se comparan con suponer**: regresión con el efecto propio de cada predictor, con la interacción de cada par, y también con los cuadrados; un árbol de decisión; un bosque aleatorio; y potenciación del gradiente, los tres últimos tal como empiezan sus propios comandos. Para clases las regresiones son logísticas. Suponer, la media o la proporción de cada clase, siempre participa. Las regresiones necesitan todos los predictores de una fila: desmárcalas para usar filas con huecos.
- **Número de partes (pliegues)** (10): las filas se reparten una sola vez en ese número de partes, las mismas para todos los modelos, y cada parte se predice con modelos que aprendieron de las demás. Da el lote o número de pieza en **Filas que van juntas** cuando varias filas vienen de uno mismo.
- **Ordenar los modelos por**, para clases: la pérdida logarítmica, que premia las probabilidades honestas, o la proporción de filas puestas en la clase equivocada.
- **Nivel de significancia para distinguir los modelos** (0.05), y la **Semilla** que inicia cada sorteo, así que la misma semilla da la misma comparación.

El resultado empieza con el modelo que StatLab sugiere: el más sencillo que acierta más que suponer y que los datos no distinguen del mejor. Si no se muestra que algún modelo supere a suponer, eso va primero y no se sugiere ninguno. Luego vienen la exactitud de cada modelo en sus propias filas y en filas apartadas, qué tan seguro es que supera a suponer y que queda detrás del mejor, un punto por cada parte, las predicciones del modelo sugerido contra lo que pasó (o su tabla de clases y la curva ROC), y qué comando abrir después, con sus ajustes. Las pruebas comparan los modelos fila por fila, o por grupos completos cuando los nombras. Al ordenar por la pérdida logarítmica, una probabilidad de casi 0 para lo que luego pasó cuenta como 1 entre el doble de las filas; el resultado dice en qué modelos actúa eso, y de ninguno se dice que supere a suponer gracias a ello. Una categoría cuyas filas caen todas en una parte no juzga a ningún modelo, y se nombra, siempre que esas filas sean como máximo la décima parte; una regresión que aun así no se puede ajustar en alguna parte se nombra con el motivo y no tiene lugar en el orden. Cuando hay filas que repiten exactamente todos sus predictores, el resultado pregunta si comparten un lote. No distinguirse del mejor no demuestra ser igual de bueno, y la cifra del ganador lo favorece un poco, pues se eligió por ser la mejor: StatLab da también la cifra de su propia sugerencia, hecha de nuevo sin cada parte. Una fila con predictores pero sin respuesta se predice con el modelo sugerido y con el mejor, y se marca cuando queda fuera de los datos. Una comparación que tomaría más de un minuto o dos se rechaza con qué cambiar; con 1,000 filas y 10 predictores, espera de 10 a 40 segundos. El [artículo de Aprende](https://statlab.cc/es/aprende/comparacion-automatica-de-modelos/) desarrolla un ejemplo.

### Análisis de ítems {#item-analysis}

Antes de sumar varias preguntas de una encuesta, puntos de una lista de verificación o calificaciones en una sola puntuación, comprueba que midan lo mismo. **Estadísticas › Multivariado › Análisis de ítems…** toma de 2 a 50 columnas de **Ítems**, una fila por persona o pieza (las filas con una respuesta faltante se dejan fuera), y **Estandarizar cada ítem primero**, para ítems en escalas distintas. Primero puntúa todos los ítems en el mismo sentido: recodifica un ítem redactado al revés con **Calc › Calculadora**.

El resultado da el alfa de Cronbach, el alfa estandarizado a partir de la correlación promedio entre los ítems, la media y la desviación estándar de cada ítem y del total, las matrices de correlación y de covarianza, y para cada ítem quitado a su vez la media y la desviación estándar del total sin él, su correlación con el total de los demás, su correlación múltiple al cuadrado con los demás y el alfa sin él; se marca el ítem cuya eliminación subiría el alfa. La lectura toma un ítem como puntuado al revés solo cuando su correlación con el total de los demás es −0.2 o menor y está al menos 2/√n por debajo de 0 (n las filas); una correlación algo menor que 0 es lo que da por azar un ítem sin relación con el resto, y la lectura dice que el ítem no sigue a los demás. Con los ítems estandarizados, el alfa se calcula con la matriz de correlación y es igual al alfa estandarizado. Los números se comprueban en fracciones exactas contra la encuesta de instrucciones de trabajo del [artículo de Aprende](https://statlab.cc/es/aprende/alfa-de-cronbach/), y [Ayuda › Ejemplos](#examples) revisa la encuesta de seis afirmaciones de la tostadora de café.
### Promedio móvil {#moving-average}

**Estadísticas › Series de tiempo › Promedio móvil…** pronostica una serie como el promedio de sus últimos periodos. Pon los valores en una columna en orden de tiempo, uno por periodo, sin celdas vacías entre ellos. Elige la **Serie**, la **Longitud** (cuántos periodos toma cada promedio; 12 en datos mensuales promedia las estaciones de un año) y, para mostrar cada promedio en medio de su ventana como imagen del nivel, marca **Centrar los promedios móviles**. Da el **Número de pronósticos**, y **Pronósticos desde el periodo** para pronosticar desde un periodo anterior al último. StatLab da el promedio móvil, el ajuste (el promedio de los periodos anteriores) y el residuo de cada periodo, MAPE, MAD y MSD sobre los periodos que pudo ajustar, los pronósticos con límites de predicción de 95% (el pronóstico más y menos 1.96 veces la raíz cuadrada de MSD) y una gráfica de los datos, los ajustes y los pronósticos. Todos los pronósticos son iguales: el método no tiene tendencia. El [artículo de Aprende](https://statlab.cc/es/aprende/pronostico-con-promedio-movil/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) promedia las ventas mensuales de una tostaduría de café a lo largo de un año.

### Suavización exponencial simple {#single-exponential}

**Estadísticas › Series de tiempo › Suavización exponencial simple…** pronostica una serie que se desplaza alrededor de un nivel, sin tendencia constante ni estaciones, a partir de un nivel suavizado que se mueve parte del camino hacia cada valor nuevo. Elige la **Serie**; en **Ponderaciones**, **Óptimas** deja que StatLab elija la ponderación α entre 0 y 1 que hace mínimos los cuadrados de los errores a un periodo, y **Dadas** toma la tuya, de 0 a 1, donde 0 deja el nivel en su inicio y 1 sigue cada valor de inmediato. El nivel empieza en la media de los primeros seis valores, así que cada periodo tiene ajuste. StatLab da α, el nivel inicial, MAPE, MAD y MSD, el nivel suavizado, el ajuste y el residuo de cada periodo, los pronósticos (todos iguales al último nivel) con límites de predicción de 95% del pronóstico más y menos 1.96 veces 1.25 veces MAD, y la gráfica. El software de calidad habitual elige α con un modelo ARIMA, así que su ponderación puede diferir un poco; Los detalles dicen cuál usó StatLab. El [artículo de Aprende](https://statlab.cc/es/aprende/suavizacion-exponencial-simple/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) sigue la temperatura de salida de un tostador.

### Suavización exponencial doble {#double-exponential}

**Estadísticas › Series de tiempo › Suavización exponencial doble…** (método de Holt) pronostica una serie que sube o baja, suavizando un nivel y una tendencia con ponderaciones α y γ. Elige la **Serie** y las **Ponderaciones**, **Óptimas** o **Dadas**, cada una de 0 a 1; con α en 0 el nivel y la tendencia nunca dejan la recta inicial, así que γ no hace diferencia. Las ponderaciones dadas parten de la recta de mínimos cuadrados por todos los periodos, como lo hace el software de calidad habitual; cuando StatLab las elige, parte de la recta por los primeros seis periodos, porque una recta por todos ya sabe dónde termina la serie. StatLab da α y γ, el nivel y la tendencia iniciales, MAPE, MAD y MSD, el nivel, la tendencia, el ajuste y el residuo de cada periodo, los pronósticos a lo largo de una recta con límites de predicción de 95% que se ensanchan con cada periodo por venir, y la gráfica. Una serie que tiene su pico en los mismos meses cada año necesita el método de Winters, que también sigue las estaciones. El [artículo de Aprende](https://statlab.cc/es/aprende/suavizacion-exponencial-doble/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) muestra por qué no le va mejor que a un promedio móvil en una serie estacional.
### Series de tiempo {#time-series}

**Estadísticas › Series de tiempo** analiza un valor por periodo, del más antiguo al más reciente, en una sola columna: ventas mensuales, demanda semanal, envíos trimestrales. Una serie no debe tener huecos; las celdas vacías después de su último valor se omiten, así que puedes dejar espacio debajo. Grafícala primero con [Gráfica › Gráfica de series de tiempo](#time-series-plot) para ver si sube o baja y repite un patrón.

### Método de Winters {#winters}

**Estadísticas › Series de tiempo › Método de Winters…** pronostica una serie que sube o baja y repite un patrón en cada ciclo, como unas ventas que crecen cada año y llegan a su máximo cada diciembre. Elige la **Serie en orden temporal** y la **Longitud estacional**, los periodos de un ciclo (12 para meses, 4 para trimestres, 7 para los días de la semana); la serie necesita al menos dos ciclos completos. **Multiplicativo** conviene a oscilaciones que crecen con el nivel, **Aditivo** a oscilaciones que conservan su tamaño. Los tres **Pesos**, 0.2 cada uno, fijan qué tan rápido siguen los valores nuevos el nivel, la tendencia y el patrón estacional, de 0 (nunca) a 1 (al instante); marca **Buscar los pesos que hacen menores los errores a un paso** para que StatLab los busque. Con el peso del nivel en 0 la tendencia nunca cambia, así que su peso no hace diferencia; la búsqueda lo da entonces como 0. Indica un **Número de pronósticos** y, si quieres, un **Origen**, la fila desde la que parten: un origen dentro de la serie deja que los valores posteriores pongan a prueba los pronósticos. El resultado da los pesos, la precisión de cada estimación un periodo adelante (MAPE, MAD y MSD), los valores iniciales, los pronósticos con sus límites de predicción al **Nivel de confianza**, y una tabla con el nivel, la tendencia, el índice estacional, el ajuste y el error de cada periodo, con una gráfica de los datos, los ajustes y los pronósticos. StatLab inicia el método como lo describe la ayuda del software de calidad habitual y da sus límites de predicción como esa ayuda; donde difiere, Los detalles lo dicen. El [artículo de Aprende](https://statlab.cc/es/aprende/metodo-de-winters/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) pronostica las bolsas del tostador de café para 2027.

### ARIMA {#arima}

**Estadísticas › Series de tiempo › ARIMA…** describe una serie por su propio pasado: cuánto se apoya cada valor en los valores anteriores (los términos autorregresivos, p) y en las sorpresas anteriores (los términos de promedio móvil, q), después de tomar diferencias (d) si la serie deambula. Elige la **Serie en orden temporal** y los tres **Términos**; para un patrón que se repite, da la **Longitud estacional** (12 para meses) y los tres **Términos estacionales**. **Incluir una constante** da su nivel a una serie sin diferencias, y una subida o bajada constante a una con una diferencia. Se rechaza un hueco dentro de la serie, porque el modelo necesita un valor en cada periodo.

**Máxima verosimilitud, exacta** es el método de StatLab; **Mínimos cuadrados, exactos** se acerca a lo que da el software de calidad habitual. StatLab busca las mejores estimaciones desde varios **Valores iniciales** propios; da los tuyos, uno por término, solo para probar otros. Los términos de promedio móvil se escriben con signo menos, como los escribe el software de calidad habitual; R y statsmodels los muestran con el signo opuesto. El resultado da cada término con su error estándar, t y valor p, la log-verosimilitud con AIC, AICc y BIC, la prueba de Ljung y Box de los residuos en los rezagos 12, 24, 36 y 48, las autocorrelaciones de los residuos con una gráfica de cada una, las correlaciones de los términos y los pronósticos después del **Origen** con sus límites al **Nivel de confianza**, dibujados después de los datos. Lo dice cuando un modelo pide más de lo que los datos pueden fijar: una parte de promedio móvil justo en su borde, que a menudo significa una diferencia de más, o dos términos que casi se cancelan. El [artículo de Aprende](https://statlab.cc/es/aprende/modelo-arima/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) modela la temperatura de escape de un tostador.

### Pronóstico con el mejor ARIMA {#best-arima}

**Estadísticas › Series de tiempo › Pronóstico con el mejor ARIMA…** ajusta todos los modelos ARIMA hasta los límites que pongas, conserva el de mejor equilibrio entre ajuste y tamaño, y pronostica con él. Elige primero las **Diferencias**, porque los modelos se comparan sobre las mismas: una para una serie que deambula (ayuda la [prueba de Dickey-Fuller aumentada](#dickey-fuller)), una estacional cuando se repite un patrón anual. Luego fija cuántos términos de cada tipo y en total probar, si los modelos llevan **Constante** (en todos, en ninguno, o cada uno de las dos formas; con dos diferencias o más ninguno la lleva) y con qué elegir: **AICc**, AIC o BIC. El resultado lista todos los modelos probados, primero el mejor, y nombra los que no se pudieron ajustar; luego da el modelo elegido como lo hace **ARIMA**. Cuando otros modelos quedan casi igual de cerca, lo dice: los datos no deciden cuál es el correcto. El [artículo de Aprende](https://statlab.cc/es/aprende/pronostico-con-el-mejor-arima/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) pronostica las ventas del tostador de café junto al método de Winters.

### Prueba de Dickey-Fuller aumentada {#dickey-fuller}

**Estadísticas › Series de tiempo › Prueba de Dickey-Fuller aumentada…** pregunta si una serie regresa siempre a un nivel (o a una tendencia) o deambula sin hogar, lo que decide si hay que tomar diferencias antes de un modelo ARIMA. Elige la **Serie en orden temporal** y lo que puede tener además de su deambular: nada, un nivel constante (lo habitual), una tendencia recta o una curva. La regresión conserva tantos cambios anteriores como elija el AIC, o el BIC, o una prueba t del último, hasta el límite de Schwert o el tuyo, o un número que tú des. **Diferencias que se toman primero** prueba los cambios en lugar de la serie. El resultado da τ, los valores críticos de MacKinnon para el largo de tu serie con su valor p aproximado, la regresión, cada número de cambios anteriores probado, y gráficas de la serie y de sus cambios. Una serie que no pasa no queda demostrada como errante: la prueba deja escapar muchos regresos lentos en series cortas, y el resultado lo dice. El [artículo de Aprende](https://statlab.cc/es/aprende/prueba-de-dickey-fuller-aumentada/) trabaja un ejemplo.

### Regresión de Cox {#cox-regression}

**Estadísticas › Confiabilidad/Supervivencia › Regresión de Cox…** dice qué condiciones hacen que las unidades fallen antes, y cuántas veces antes, sin suponer una vida Weibull ni ninguna otra. Elige el **Tiempo** que funcionó cada unidad y, en **Cómo terminó**, la columna que distingue las unidades que fallaron de las que seguían funcionando cuando se vieron por última vez; StatLab lee cuál de sus dos valores significa que seguía funcionando (el menor de dos números, o una palabra como *Funciona* o *Censurado*), y puedes escribirlo. Las unidades que se observan solo desde cierta edad llevan un **Tiempo de inicio**, y también las filas que cubren cada una un tramo en que un predictor no cambió, que es como entra una carga que cambia con el tiempo. Luego da los **Predictores continuos** y los **Predictores categóricos**, con sus interacciones o cuadrados si los quieres.

Lo demás es para casos especiales. Los **Estratos** son hasta dos columnas de grupos que pueden desgastarse cada uno a su paso: las unidades se comparan solo dentro de ellos. Los **Conglomerados** son filas que van juntas, como varias filas de una misma unidad, y dan errores estándar que lo toman en cuenta. Las **Fallas al mismo tiempo** se manejan con el método de Efron, el de Breslow o la verosimilitud exacta. **Dar la supervivencia en estos tiempos** recibe las edades que te importan, como el fin de una garantía. **Dar el riesgo relativo de las filas que tienen todos los predictores pero no el tiempo** responde por valores escritos debajo de los datos.

El resultado da cada riesgo relativo con su intervalo, los coeficientes con sus pruebas, las pruebas de razón de verosimilitud, de Wald y de puntaje del modelo y de cada término, la concordancia, la prueba de riesgos proporcionales, la supervivencia en los valores de referencia (cada predictor continuo en su media, cada categórico en su primer nivel) y las gráficas de residuos. Un riesgo relativo de 2 significa el doble de riesgo de fallar en cualquier momento. Cuando la prueba de riesgos proporcionales queda por debajo de 0.05, ese múltiplo cambia con la edad: mira la gráfica del coeficiente a lo largo del tiempo, o vuelve estrato al predictor. Si los predictores ponen las fallas en perfecto orden, ningún múltiplo les ajusta, y StatLab lo dice. El [artículo de Aprende](https://statlab.cc/es/learn/regresion-de-cox/) trabaja un ejemplo con sellos de bomba, y [Ayuda › Ejemplos](#examples) pregunta qué hace fallar antes a los controladores del alumbrado.

### Sistemas reparables {#repairable-systems}

**Estadísticas › Confiabilidad/Supervivencia › Sistemas reparables…** sigue máquinas que fallan, se reparan y continúan: si sus reparaciones se juntan con la edad, qué tan separadas esperarlas ahora y cuántas vienen. Da una fila por reparación con la **Edad en cada reparación**, el uso que la máquina tenía entonces contado desde nueva (horas, kilómetros, ciclos), no el tiempo desde su última reparación, y una fila más por máquina con su edad cuando se vio por última vez. En **Reparación o fin de la observación** elige la columna que distingue esas filas; StatLab lee cuál de sus dos valores significa el fin (el menor de dos números, o una palabra como *Fin* o *Funciona*), y puedes escribirlo. Una máquina sin esa fila se toma como seguida hasta su última reparación. **Sistema** nombra la máquina de cada fila, **Grupos a comparar** su fabricante, sitio o diseño (hasta 10; dos se prueban uno contra otro), y **Costo de cada reparación** suma dinero u horas perdidas en lugar de contar reparaciones.

**Paso de las reparaciones** deja que la tasa cambie con la edad (el proceso de ley de potencia, también llamado Crow-AMSAA) o la toma como constante. La ley de potencia se ajusta por máxima verosimilitud, por la estimación **condicional al número de reparaciones**, que deja que cada máquina tenga su propia tasa al calcular la forma, o por mínimos cuadrados, que no da límites. **Dar las estimaciones a estas edades** y **Esperar las reparaciones de los próximos** responden por las edades y el tramo de uso que planeas.

El resultado da el número medio de reparaciones que tuvo una máquina hasta cada edad con sus límites, que no necesita modelo; la forma del modelo (mayor que 1, las reparaciones se juntan con la edad; menor que 1, se separan) y su escala, o la tasa constante; las reparaciones esperadas, la tasa y el tiempo medio entre reparaciones a las edades pedidas; límites exactos donde se conocen; las pruebas de tendencia de MIL-HDBK-189, Laplace y Anderson-Darling; una prueba de que las máquinas se parecen; y, con dos grupos, su diferencia a cada edad con una prueba de que necesitan reparaciones por igual. Sus gráficas dibujan la media con el modelo, la diferencia, la vida de cada máquina con sus reparaciones cuando hay varias, y el tiempo total en prueba, que sigue su diagonal cuando el paso es constante. Los modelos toman una reparación como algo que devuelve la máquina al trabajo tan gastada como estaba; si la deja como nueva, analiza los tiempos entre reparaciones como tiempos de vida. El [artículo de Aprende](https://statlab.cc/es/learn/sistemas-reparables/) trabaja un ejemplo con un compresor de aire, y [Ayuda › Ejemplos](#examples) compara gabinetes de alumbrado con rejillas y sellados.

### Análisis de distribución de datos de vida {#life-distribution}

**Estadísticas › Confiabilidad/Supervivencia › Análisis de distribución…** dice cuánto duran las unidades a partir de una prueba de vida o de registros de campo en los que algunas no habían fallado. Esas también cuentan: una unidad que sigue funcionando después de 2,000 horas dice que la vida puede llegar a tanto, y dejarla fuera haría ver las vidas demasiado cortas. Primero elige **¿Qué quieres saber?**:

- **Cuánto duran las unidades** ajusta una distribución (una Weibull, salvo que elijas otra de las doce) y da el tiempo al que ha fallado 1 de cada 10 y la mitad, la vida media, la parte que sigue funcionando en los tiempos que pidas, como el fin de la garantía, y qué tan seguro es cada número, con gráficas de la parte que sigue funcionando, la gráfica de probabilidad y la tasa de falla conforme envejecen.
- **Qué distribución se ajusta mejor** pone varias lado a lado, por el AIC, la distancia Anderson-Darling ajustada y la correlación de sus gráficas de probabilidad, con la vida que da cada una, porque una distribución puede ajustar bien el centro y aun así discrepar en las primeras fallas.
- **La parte que sigue funcionando con el tiempo, sin suponer una distribución** dibuja la escalera de la estimación de Kaplan y Meier con sus límites, o una tabla actuarial por tramos de tiempo, y prueba si los grupos duran lo mismo (log-rank y Wilcoxon).
- **Cuánto acorta la vida cada forma de fallar** toma una columna de **Qué falló**, ajusta cada forma por separado y muestra la vida de la unidad completa y cuál sería sin cada forma: lo que se gana al corregirla.

Luego los datos, una unidad por fila. **Tiempo hasta la falla, o tiempo en prueba** tiene el tiempo en que falló cada unidad, o cuánto llevaba funcionando si no había fallado. **Qué unidades seguían funcionando** es una columna que lo dice en cada fila; StatLab reconoce palabras como Funciona, Censurado, Suspendido o 0 y dice cuál tomó, y tú eliges la palabra cuando no puede saberlo. Si la prueba simplemente se detuvo, da en cambio el tiempo en que **la prueba se detuvo**, o el número de fallas después del cual lo hizo. Si las unidades solo se revisaban de vez en cuando, elige **Se revisaron de vez en cuando** y da dos columnas: cuándo se vio cada una por última vez funcionando y cuándo se encontró por primera vez con falla, vacía para una que falló antes de la primera revisión o que seguía funcionando en la última. **Cuántas unidades representa cada fila** cuenta las filas de varias unidades iguales, y **Comparar grupos según** separa hasta 12 diseños, proveedores o temperaturas, cada uno con su propio ajuste, pruebas de si comparten la forma y la escala, e intervalos de cuántas veces más dura uno que otro.

**Forma supuesta** es para pruebas con pocas fallas, o ninguna: con una forma de Weibull conocida por pruebas anteriores de la misma falla, doce unidades que funcionaron 2,000 horas sin que fallara una sola dan de todos modos la vida que demuestran como mínimo, con tu nivel de confianza. El número vale lo que valga la forma, así que tómala de datos. **Ajustar por** usa máxima verosimilitud, la opción habitual, o mínimos cuadrados por los puntos de la gráfica de probabilidad, cuyo lugar fija **Puntos de la gráfica de probabilidad** (rangos medianos por omisión).

StatLab lee las columnas como el software de calidad habitual y usa sus estimaciones usuales, así que los resultados se pueden comparar. Puede apartarse en un punto, y Los detalles lo dice cuando importa: donde ningún umbral ajusta mejor, porque la verosimilitud sigue subiendo hacia la primera falla, StatLab toma el umbral que espera la primera falla cuando ocurrió. El [artículo de Aprender](https://statlab.cc/es/aprende/analisis-de-distribucion-de-confiabilidad/) desarrolla un ejemplo, y [Ayuda › Ejemplos](#examples) sigue a los controladores de luminarias LED desde su prueba de vida hasta un diseño sellado que todavía no ha fallado.

### Pruebas de vida acelerada {#accelerated-life}

**Estadísticas › Confiabilidad/Supervivencia › Pruebas de vida acelerada…** dice cuánto durarán las unidades en el uso normal a partir de una prueba que las hizo trabajar con más calor, más carga o más voltaje hasta que fallaron. Da los **Tiempos**, una unidad por fila, y la columna de **Estado** que distingue las unidades que fallaron de las que seguían funcionando, que también cuentan; StatLab lee qué valor significa que falló, y puedes escribirlo. Para unidades revisadas solo de vez en cuando, da como tiempo la última vez que cada una se vio funcionando y la primera vez que se vio fallada en **Vista fallada al llegar a**, en lugar de un estado. Las filas que representan varias unidades tienen un **Número de unidades**.

Después da el **Esfuerzo** al que trabajó cada unidad y cómo va la vida con él: **Arrhenius** para una temperatura en °C, **Temperatura inversa**, **Potencia** para un voltaje, una carga, una presión o una velocidad, o **Lineal**; un **Segundo esfuerzo** tiene su propia relación. El **Esfuerzo en el uso normal** es donde quieres la respuesta. Escoge la **Distribución** (Weibull, lognormal, exponencial, loglogística, normal, logística o de valor extremo mínimo o máximo), los **Porcentajes cuyo tiempo de falla se da** (10 para la vida B10) y, si tienes una meta, los **Tiempos cuya probabilidad de superarse se da**. Si pruebas anteriores de la misma falla dieron la forma, escríbela en **Forma, si se conoce**.

El resultado da los coeficientes (la energía de activación, con Arrhenius), la forma, la vida en el uso normal y en cada esfuerzo probado con sus intervalos, cuántas horas de uso normal vale una hora de cada prueba, la gráfica de la vida contra el esfuerzo, una gráfica de probabilidad de cada esfuerzo con su propia recta y la común, y dos comprobaciones cuando cada esfuerzo tiene alrededor de cinco fallas: si comparten una sola forma y si la vida sigue la relación. También dice qué tan lejos queda tu uso del esfuerzo probado más cercano: cuanto más lejos, más se apoya la respuesta en la relación y menos en la prueba. El [artículo de Aprende](https://statlab.cc/es/aprende/pruebas-de-vida-acelerada/) trabaja un ejemplo con capacitores, y [Ayuda › Ejemplos](#examples) lleva una prueba en caliente de controladores LED de vuelta a la calle.

### Regresión con datos de vida {#life-regression}

**Estadísticas › Confiabilidad/Supervivencia › Regresión con datos de vida…** dice qué condiciones alargan o acortan la vida, y cuántas veces, contando como lo que son las unidades que siguen funcionando. Da los **Tiempos**, el **Estado** y la **Distribución** como en las pruebas de vida acelerada, y luego los **Predictores continuos** y los **Predictores categóricos**, con sus interacciones o cuadrados si los quieres. Marca **Dar los tiempos de las filas que tienen todos los predictores pero no la vida** para pronosticar condiciones que escribas debajo de los datos.

El resultado da cuántas veces más duran las unidades con cada predictor y su intervalo, los coeficientes con sus pruebas, las pruebas de Wald y de razón de verosimilitudes de cada término, la forma, las vidas de las filas nuevas (marcadas cuando quedan más allá de los datos) y las gráficas de los residuos; cuando las condiciones se repiten con alrededor de cinco fallas cada una, también una prueba de falta de ajuste y otra de formas iguales. El [artículo de Aprende](https://statlab.cc/es/aprende/regresion-con-datos-de-vida/) compara las mangueras de dos proveedores a dos presiones, y [Ayuda › Ejemplos](#examples) pregunta qué agrieta las soldaduras de los controladores.

### Análisis probit {#probit}

**Estadísticas › Confiabilidad/Supervivencia › Análisis probit…** encuentra cuánto soportan las unidades cuando cada prueba solo dice si una cedió: caídas, sobretensiones, sobrecargas, dosis. Da el **Esfuerzo**, las **Unidades que cedieron** y las **Unidades probadas** en cada esfuerzo, o una unidad por fila con su resultado y sin unidades probadas. Los **Grupos** comparan tipos de unidad, como dos diseños. Escoge la **Distribución** de las resistencias: la normal es el probit clásico, la logística es logit, y la lognormal, la loglogística y la Weibull van con resistencias que no pueden ser negativas. Si algunas unidades ceden sin ningún esfuerzo, dilo en **Unidades que ceden sin ningún esfuerzo**, con la proporción que conoces o estimada con los datos.

El resultado da el esfuerzo al que cede cada porcentaje de las unidades, con su intervalo fiducial, la probabilidad de aguantar en los **Esfuerzos cuya probabilidad de aguantar se da**, cuántas veces más resistente es un grupo que otro, las pruebas de pendientes iguales y de grupos iguales, las pruebas de ajuste de Pearson y de la devianza, y la curva con las proporciones observadas. Si todas las unidades ceden por encima de un esfuerzo y ninguna por debajo, los datos dicen entre qué esfuerzos está el límite pero no cómo varía, y StatLab lo dice; también lo dice cuando, por encima de una proporción estimada que cede de todos modos, un salto repentino así ajusta mejor que cualquier curva. El [artículo de Aprende](https://statlab.cc/es/aprende/analisis-probit/) deja caer carcasas de escáner desde seis alturas, y [Ayuda › Ejemplos](#examples) golpea dos diseños de controlador con sobretensiones.


### Planes de prueba de confiabilidad {#reliability-test-plans}

**Estadísticas › Confiabilidad/Supervivencia › Planes de prueba…** calcula cuántas unidades necesita una prueba de vida, y por cuánto tiempo, antes de hacerla. Elige el **Tipo de plan**:

- **Demostrar un requisito** se aprueba cuando no fallan más unidades de las que permites. Indica la distribución de las vidas con la forma que esperas (Weibull) o su **Escala σ**, qué demostrar (una confiabilidad en un tiempo, el tiempo en que falla un porcentaje, la vida media o la escala), el **Nivel de confianza** y las **Fallas permitidas**, una o varias cantidades. Llena los **Tiempos de prueba de cada unidad** y StatLab da las unidades, o los **Tamaños de muestra** y da el tiempo. Cada plan trae la confianza que de verdad alcanza, y una gráfica muestra la probabilidad de que pase un producto cuyas vidas son tantas veces las requeridas.
- **Estimar una vida con cierta precisión** da las unidades que precisan un percentil o una confiabilidad. Indica qué vida esperas, por su escala y su forma, por dos puntos o por un punto y la forma; cuándo **La prueba termina** (cuando todas las unidades fallaron, en un tiempo, cuando ha fallado un porcentaje de las unidades, o en la última de varias inspecciones); y a qué distancia de la estimación puede quedar el límite inferior o superior, o cuántas unidades tienes.
- **Estimarla con esfuerzos más severos (acelerada)** hace lo mismo para la vida en el **Esfuerzo de diseño** con unidades probadas a esfuerzos mayores. Elige cómo sigue la vida al esfuerzo (Arrhenius o temperatura inversa en °C, una ley de potencia o una recta), los **Niveles de esfuerzo de la prueba**, y dos puntos a esfuerzos distintos o un punto y la pendiente (la **Energía de activación** en eV para Arrhenius). Las unidades van a los niveles en partes iguales, en partes que indicas o en las mejores, que StatLab calcula; también nombra el mejor plan con solo dos niveles.

Un plan descansa en lo que supusiste: prueba una forma menor antes de confiar en él. El [artículo de Aprende](https://statlab.cc/es/aprende/planes-de-prueba-de-confiabilidad/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) planea las siguientes pruebas de un controlador LED.

### Análisis de garantía {#warranty-analysis}

**Estadísticas › Confiabilidad/Supervivencia › Análisis de garantía…** convierte las unidades enviadas y las devueltas en la vida del producto y un pronóstico de las devoluciones por venir. Pon **Una fila por lote**, el más viejo primero y a un periodo de distancia, con las **Unidades enviadas** y una columna de **Devoluciones** por periodo; indica si la primera de esas columnas es el primer periodo en servicio de cada lote o el periodo en que se envió el primer lote, y deja vacías las celdas a las que un lote no ha llegado. O pon **Una fila por grupo de unidades** con las edades entre las que volvieron, y cuántas unidades representa cada fila. Las unidades no devueltas cuentan como aún en uso a la edad que han alcanzado. Elige la **Distribución de vida** (Weibull, exponencial, lognormal o loglogística), o marca que la das en vez de ajustarla, como cuando aún no vuelve nada.

Los demás campos pueden quedar vacíos: la **Duración de la garantía**, después de la cual ninguna unidad cuenta; otras edades; los **Periodos por pronosticar** (5); las unidades por enviar en cada uno; y el **Costo de una devolución**. StatLab da las devoluciones hasta ahora contra las que espera el ajuste, la distribución con sus intervalos, la proporción devuelta para cada edad, la tasa de devoluciones a cada edad y el pronóstico con dos juegos de límites. Los límites de Poisson toman el ajuste como exacto, como el software de calidad habitual; los más anchos también cuentan qué tan incierto es un ajuste con pocas devoluciones, y son los que conviene usar para planear. El [artículo de Aprende](https://statlab.cc/es/aprende/analisis-de-garantia/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) pronostica las devoluciones de un controlador LED.

### Estudio de estabilidad {#stability-study}

**Estadísticas › Confiabilidad/Supervivencia › Estudio de estabilidad…** encuentra una vida útil: cuánto tiempo se mantiene un producto dentro de sus límites en el almacén. Pon una fila por valor medido, con **Lo que se midió (la respuesta)**, el **Tiempo de almacenamiento** y el **Lote**, e indica un **Límite inferior**, un **Límite superior** o ambos; con ambos, indica si la respuesta solo puede bajar o solo puede subir.

- Con lotes que son **aquellos para los que es la vida útil**, StatLab ajusta una recta a cada uno y prueba si pueden compartir una pendiente, y luego una sola recta, con el **Nivel de significancia para agrupar los lotes**, 0.25 como propone la guía ICH Q1E. La vida útil de un lote es el tiempo hasta el cual el límite de confianza de su media sigue dentro de los límites, y la del estudio es la más corta. Escribe un **Porcentaje de las unidades que debe quedar dentro de los límites** para preguntar por esa proporción de las unidades y no por la media.
- Con lotes que son **una muestra de todos los lotes por venir**, al menos tres y mejor seis o más, estima cuánto difieren los lotes en nivel y en pendiente, y da el tiempo hasta el cual ese porcentaje de las unidades de cualquier lote sigue dentro de los límites.

**Crear hoja de estudio de estabilidad…**, en el mismo menú, escribe en columnas nuevas las filas de un estudio que estás planeando: el **Número de lotes** y sus nombres, los **Tiempos en que se miden**, cuántas mediciones de cada uno, barajados dentro de cada tiempo si quieres, con una columna vacía para la respuesta.

El resultado da las pruebas, la recta de cada lote, cuándo llega al límite y su vida útil, los valores con sus ajustes y residuos, y una gráfica. Una vida útil más allá del último tiempo medido es un pronóstico: confírmala con mediciones posteriores. El [artículo de Aprende](https://statlab.cc/es/aprende/estudio-de-estabilidad/) trabaja un ejemplo, y [Ayuda › Ejemplos](#examples) encuentra cuánto tiempo conserva su resistencia un gel de sellado.

### Ver el código {#show-code}

Debajo de cada resultado, **Mostrar código** abre código de Python que lo reproduce, con tus datos incluidos. **Copiar código** lo copia y **Descargar .py** lo guarda como archivo. **Descargar notebook** lo guarda como notebook de Jupyter (`.ipynb`) que se abre en Jupyter, VS Code o Google Colab: un encabezado con el nombre del resultado, el script y una celda que muestra `result`, los valores que StatLab lee de él. El código funciona tal cual con Python 3 y NumPy (y SciPy, en los análisis que lo usan), para revisar un resultado, reutilizar el cálculo o aprender cómo funciona. Archivo › Reporte descarga los scripts de varios resultados juntos en un notebook (consulta [Reportes](#report)).

**Rust**, junto a **Python** arriba del código, muestra en cambio el código de Rust que calculó el resultado. Primero viene un programa corto que corre el motor de StatLab (el crate `statlab-engine`, tomado del repositorio de StatLab en la versión que estás usando) con la misma entrada, tus datos incluidos: **Copiar código** lo copia y **Descargar main.rs** lo guarda, y los comentarios de arriba dicen cómo correrlo con Cargo. Debajo, en **El código fuente del motor**, están los archivos del propio motor para ese análisis y las funciones numéricas que usa; abre uno para leerlo. Vienen con la app, así que también se abren sin conexión. Si cambiaste los datos del resultado después de que corrió, StatLab no puede escribir su programa hasta que vuelvas a correr el análisis, pero los archivos se siguen mostrando.

### Resultados que siguen a sus datos {#live-results}

Un resultado recuerda las columnas que leyó, por su nombre, y lo que elegiste en su cuadro de diálogo. Cuando cambias esas columnas (escribes un valor, pegas, ordenas, recodificas, borras una fila), el resultado se vuelve a calcular solo un momento después de que dejas de editar, en el mismo lugar de **Resultados**. El resultado anterior sigue a la vista, marcado **Actualizando con los datos nuevos…**, hasta que llega el nuevo; entonces su línea dice cuándo se **actualizó** y **Mostrar código** muestra el nuevo script. Los resultados cuyas columnas no cambiaron se quedan igual.

**Autoactualizar**, arriba de **Resultados**, activa o desactiva esto en este navegador. Si está desactivado, un resultado cuyos datos cambiaron lo dice y ofrece **Actualizar**, que lo vuelve a calcular con los datos como están ahora.

Un resultado encuentra sus columnas por su nombre, así que mover una columna o insertar otras antes no cambia nada. Si una columna que lee cambia de nombre o se borra, el resultado sigue mostrando los datos como estaban y dice qué nombre le falta: vuelve a darle ese nombre a una columna o ejecuta el análisis de nuevo desde su menú. Las columnas sin nombre se encuentran por su posición (C1, C2…), así que ponles nombre a las columnas que analizas. Un resultado no puede seguir a sus datos si se guardó antes de que StatLab pudiera hacerlo, o si su configuración viene de un StatLab que este no puede leer.

Los reportes siempre usan cada resultado tal como está en **Resultados**.

### Diálogos que recuerdan y editar los ajustes de un resultado {#remember}

Un diálogo se abre con los ajustes con que su comando se ejecutó por última vez en este proyecto, mientras las columnas que usó sigan ahí y sean del tipo correcto; lo que ya no sirve vuelve a la opción habitual. Su botón **Restablecer** regresa los ajustes con que empieza normalmente. La memoria dura hasta que abras otro proyecto o cierres StatLab, y en [Preferencias](#preferences) la puedes desactivar. Los datos aleatorios y los órdenes de corrida al azar siempre empiezan con una semilla nueva, así que repetir el comando no repite los números.

**Editar ajustes…**, debajo de cada resultado, abre el diálogo de su comando con los ajustes de ese resultado: cambia el nivel de confianza o agrega una columna sin volver a elegir lo demás.

- **Actualizar resultado** lo vuelve a calcular en el mismo lugar de los resultados. **Deshacer**, en la línea que aparece después, regresa el resultado anterior.
- **Agregar como resultado nuevo** deja el primero como está y agrega otro debajo, para comparar los dos.

Si el resultado lee una columna que la hoja ya no tiene, el diálogo dice cuál y empieza con sus ajustes habituales.

### El motor de análisis {#engine}

Todos los análisis de Estadísticas y Gráfica corren en el motor propio de StatLab, escrito en Rust y compilado a WebAssembly. Reemplazó al motor de Python de las versiones anteriores un comando a la vez, y cada comando pasó solo cuando daba los mismos resultados que antes, con 12 cifras significativas, en datos de referencia publicados y en miles de conjuntos de datos aleatorios. El motor es parte de la aplicación misma (menos de 1 MB comprimido): arranca al instante, incluso en un teléfono, y funciona sin conexión desde tu primera visita, sin nada más que descargar. Las funciones de probabilidad y los números aleatorios detrás de [Distribuciones de probabilidad](#probability-distributions) y [Datos aleatorios](#random-data) también se reescribieron en Rust, se compararon con los anteriores en más de 150,000 puntos, y esos diálogos ya los usan.

**Mostrar código** sigue mostrando Python para cada resultado, y ese Python da los mismos números, así que puedes comprobar cualquier resultado con código que StatLab no escribió; su opción **Rust** muestra el código del propio motor. El motor viene de statlab.cc, como el resto de la aplicación: no se envía ningún dato a ningún lado.

## Gráficas: el menú Gráfica {#graph}

Las gráficas leen columnas de la hoja de trabajo y dibujan en el panel de **Resultados**, como los análisis: cada una viene con una tabla chica de los números detrás de ella, una lectura en palabras, **Mostrar código** y un lugar en los reportes. Señala una barra, una caja o un punto para ver su valor. Las gráficas se dibujan igual en pantalla, en los reportes y en los archivos SVG y PNG descargados.

Una gráfica de más de 5,000 puntos deja fuera los que caerían en el mismo medio píxel que otros ya dibujados, así que se ve igual y abre rápido; una serie de tiempo conserva el valor más bajo y el más alto en cada lugar del eje. La clave debajo de la gráfica dice cuántos valores representa y cuántos dibujó. Las estadísticas siempre usan todos los valores.

### Seleccionar puntos {#brushing}

Una gráfica cuyos puntos son filas de la hoja de trabajo tiene encima un botón **Seleccionar puntos**: las de dispersión, matriz y burbujas, las series de tiempo, los valores individuales, las gráficas de puntos, los valores atípicos de las cajas, las de probabilidad, las de residuos, las de control, las de coordenadas paralelas y las de obleas, entre otras. Púlsalo y luego:

- **Haz clic** en un punto para seleccionar su fila, o **arrastra** un recuadro alrededor de varios. Con Mayús o Ctrl, un clic agrega un punto o lo suelta y un recuadro agrega los suyos. Un clic en un lugar vacío quita la selección.
- **En una pantalla táctil**, toca los puntos para agregarlos o soltarlos, o arrastra un recuadro con el dedo.
- **Con el teclado**, llega a la gráfica con Tab. Las flechas van de punto en punto, RePág y AvPág avanzan más, e Inicio y Fin van al primero y al último; la barra espaciadora selecciona o suelta el punto, Enter lo selecciona solo, Mayús con una flecha selecciona al pasar y Ctrl+A los selecciona todos. La fila de cada punto y sus valores se leen en voz alta y se muestran debajo de la gráfica. Escape quita la selección y, si lo pulsas otra vez, sale de la gráfica.

Las filas que seleccionas se rodean con un anillo en todas las gráficas que están al día con la hoja de trabajo, y se marcan en la hoja, que se desplaza hasta la primera. Un panel al lado de los resultados (debajo, en una ventana angosta) dice cuántas son y muestra hasta 100; abre **Columnas que se muestran** para ver a su lado otras columnas, como una máquina o una cavidad, y pulsa el número de una fila para ir a ella. Desde el panel puedes:

- **Marcar** las filas con un 1 en una columna nueva, donde las demás llevan 0, o en una que ya marca filas, cuyas otras marcas se quedan.
- **Conservar solo estas filas**, que quita de la hoja todas las demás, como hace [Subconjunto de la hoja](#subset).
- **Quitar la selección.**

Marcar y conservar son un solo paso cada uno para [deshacer](#undo). Varias filas pueden compartir un lugar de la gráfica, y un punto de una gráfica de subgrupos representa a todo su subgrupo: al seleccionarlo se seleccionan todas.

La selección dura hasta que cierras la página y no se guarda con el proyecto. Cuando cambian los datos con los que se dibujó una gráfica, sus puntos quizá ya no correspondan a las filas, así que se quita la selección y el panel dice por qué; actualiza el resultado para volver a seleccionar sus puntos. El artículo de Aprende sobre [seleccionar puntos](https://statlab.cc/es/aprende/seleccionar-puntos-en-una-grafica/) llega de dos puntos raros a una cavidad del molde.

### Histograma {#histogram}

**Gráfica › Histograma…** dibuja un histograma por cada columna numérica elegida en **Variables**. Las barras son todas del mismo ancho, están centradas en números redondos y nunca son más angostas que la resolución de los datos, así que los datos registrados a 0.1 no dejan una barra vacía de por medio. Hay unas √N barras, de 5 a 25; menos solo cuando los datos son demasiado gruesos para 5, como números enteros del 1 al 3. Un valor justo en el borde entre dos barras cuenta en la de la derecha. Marca **Ajustar una distribución normal** para dibujar sobre las barras la curva normal con la media y la desviación estándar de la columna. La tabla da N, N\*, la media, la desviación estándar y la asimetría.

### Gráfica de puntos {#dotplot}

**Gráfica › Gráfica de puntos…** dibuja un punto por valor a lo largo de una recta numérica; los valores que caen en el mismo intervalo angosto se apilan, así que la altura de una pila muestra cuántos lo comparten. Elige una o más columnas en **Variables**: sin grupos, cada una tiene su fila de puntos, todas en la misma escala. Elige una columna en **Grupos** para darle a cada grupo su propia fila, con una gráfica por variable (como máximo 50 grupos).

- Los intervalos son tan anchos como la resolución de los datos, el paso más fino con que se registraron, cuando el rango abarca como máximo 60 de esos pasos, así que cada valor posible tiene su propia columna. Si no, toman el ancho redondo más pequeño (1, 2 o 5 por una potencia de 10) que deja unas 60 columnas. Todas las filas usan el mismo ancho, y un valor justo en el borde entre dos intervalos cuenta en el de arriba.
- Cuando la pila más alta no cabe, cada punto representa varios valores, y la clave bajo la gráfica dice cuántos.
- Columnas regulares con huecos entre ellas vienen del redondeo o de un instrumento burdo, no del proceso: mira la [revisión de resolución de datos](#chunky-data).
- La tabla da, para cada fila, N, N\*, la media, la desviación estándar, el mínimo, la mediana y el máximo.

### Gráfica de caja {#boxplot}

**Gráfica › Gráfica de caja…** dibuja una caja de Q1 a Q3 con una línea en la mediana, bigotes hasta los últimos valores dentro de 1.5 × RIC de la caja (la regla de Tukey) y círculos para los valores más allá. Los cuartiles son los de [Estadísticas descriptivas](#descriptive). Elige una o más columnas en **Variables**: sin grupos, quedan lado a lado en una gráfica. Elige una columna en **Grupos** para dividir cada variable según sus valores, con una gráfica por variable y una caja por grupo; los grupos van de menor a mayor (el texto en orden alfabético) y las filas sin grupo se omiten. Una gráfica muestra como máximo 50 grupos. Marca **Marcar las medias** para agregar un rombo en cada media. La tabla da, para cada caja, N, N\*, el mínimo, los cuartiles, el máximo, el RIC y el número de valores atípicos.

### Gráfica de valores individuales {#individual-value-plot}

**Gráfica › Gráfica de valores individuales…** dibuja cada valor como un punto, por variable o por grupo, con las mismas opciones que la gráfica de caja. Los puntos con el mismo valor, o casi, se ponen lado a lado, centrados, para que ninguno tape a otro. Sirve para muestras chicas, donde una caja dice poco. La tabla da, para cada grupo, N, N\*, la media, la desviación estándar, el mínimo, la mediana y el máximo.

### Gráfica de intervalos {#interval-plot}

**Gráfica › Gráfica de intervalos…** dibuja cada media como un punto con una barra que muestra con qué precisión se conoce, por variable o por grupo, con las mismas **Variables** y **Grupos** que la gráfica de caja.

- **Las barras muestran** un intervalo de confianza para la media, x̄ ± t × s/√n con t de la distribución t de Student con n − 1 grados de libertad (95 % si no cambias el nivel), o la media ± 1 error estándar, s/√n.
- Con grupos, marca **Usar la desviación estándar combinada de los grupos** para darles a todos los grupos de una variable una sola desviación estándar, √(Σ(n − 1)s² / Σ(n − 1)) con Σ(n − 1) grados de libertad, como lo hace el ANOVA de un factor. Así los grupos del mismo tamaño tienen barras del mismo ancho, y un grupo con un solo valor también tiene barra.
- Marca **Mostrar los datos** para dibujar los valores como puntos claros junto a cada barra.
- La tabla da, para cada barra, N, N\*, la media, la desviación estándar, el error estándar de la media y sus dos extremos; con la combinada, una segunda tabla da la desviación estándar combinada de cada variable y sus grados de libertad.

Las barras muestran con qué precisión se conoce cada media, no cuánto varían los valores individuales. Los intervalos de confianza que no se traslapan indican una diferencia real, pero los que se traslapan no prueban que las medias sean iguales; el [ANOVA de un factor](#one-way-anova) las compara como se debe. La desviación estándar combinada reproduce los valores certificados por el NIST para sus conjuntos de datos de ANOVA de un factor SiRstv y AtmWtAg.

### Gráfica de dispersión {#scatterplot}

**Gráfica › Gráfica de dispersión…** grafica cada columna elegida en **Variables Y** contra la **Variable X**, una gráfica por cada Y, con un punto por cada fila que tiene ambos valores; las filas a las que les falta alguno se omiten y se cuentan. El diálogo empieza con las columnas seleccionadas: la primera como X y la siguiente como Y.

- Elige una columna en **Grupos** para marcar sus grupos con colores y símbolos (hasta 16), nombrados en una clave.
- **Línea**: ninguna; la **recta de mínimos cuadrados**, una por grupo sobre los valores de x de ese grupo; o **Unir los puntos** de la x más pequeña a la más grande, como para una respuesta medida en ajustes crecientes.
- La tabla da N y la correlación de Pearson r de cada gráfica o grupo; con la recta de mínimos cuadrados, también su intersección y su pendiente, la desviación estándar residual S = √(SCE / (n − 2)) y R-cuad. La lectura pone r en palabras: 0.9 o más (en tamaño) es muy fuerte, 0.7 fuerte, 0.4 moderada, y menos de 0.2 poca o ninguna relación lineal.

Una correlación y una recta describen solo patrones lineales, así que busca en los puntos curvas, grupos y valores inusuales. La recta reproduce el ajuste certificado por el NIST para los datos de Norris.

### Gráfica de matriz {#matrix-plot}

**Gráfica › Gráfica de matriz…** dibuja en una cuadrícula una pequeña gráfica de dispersión de cada par de entre 2 y 10 columnas, para revisar muchas relaciones a la vez. El panel de la fila i y la columna j grafica la variable de la fila i en el eje vertical contra la de la columna j en el horizontal; los paneles de una fila comparten la escala vertical y los de una columna la horizontal, así que un punto se puede seguir por la cuadrícula.

- **Paneles**: **Cada par, en ambos sentidos**, o **Cada par una vez**, debajo de la diagonal.
- Elige una columna en **Grupos** para colorear los puntos por grupo, y marca **Agregar rectas de mínimos cuadrados** para dibujar una recta en cada panel (una por grupo).
- Cada par usa las filas que tienen sus dos valores, así que un valor faltante quita un punto solo de los paneles de su columna. La tabla da la r de Pearson de cada par, y una segunda tabla el número de filas detrás de ella cuando no es el mismo para todos.

### Gráfica de burbujas {#bubble-plot}

**Gráfica › Gráfica de burbujas…** grafica la **Variable Y** contra la **Variable X** con un círculo por fila cuya área, no su radio, es proporcional a la columna **Tamaño de burbuja**: una burbuja con el doble de área representa el doble del valor. Una clave a la derecha muestra tamaños de referencia.

- Se omiten las filas con un valor faltante, y también las de tamaño negativo, porque un área no puede ser negativa; la lectura cuenta ambas.
- Elige una columna en **Grupos** para colorear las burbujas por grupo (hasta 4, porque las burbujas distinguen los grupos solo por el color), y una columna en **Etiquetas de burbuja** para escribir su valor junto a cada burbuja, como una máquina o un proveedor.
- Las burbujas más grandes se dibujan primero, para que las chicas queden visibles encima. La tabla da N, la media, la desviación estándar, el mínimo y el máximo de X, de Y y del tamaño sobre las burbujas graficadas.

Lee primero las posiciones y después los tamaños: el ojo compara áreas solo a grandes rasgos, así que usa la tabla o la hoja de trabajo para los valores exactos.

### Gráfica de barras {#bar-chart}

**Gráfica › Gráfica de barras…** compara un número entre categorías, una barra por categoría sobre un eje que siempre empieza en cero. **Las barras muestran**:

- **Conteos de cada categoría**: el número de filas con cada valor de la columna en **Categorías a lo largo del eje**, como tipos de defecto.
- **Una función de una variable**: un estadístico de cada columna en **Variables**, por categoría: la suma, la media, la mediana, el mínimo, el máximo, la desviación estándar, el conteo de valores (N) o el conteo de valores faltantes (N\*). Sin categoría, cada variable tiene una barra.
- **Valores de una tabla**: los valores tal cual, cuando la hoja ya tiene los totales, con la columna de categoría nombrando cada fila; una categoría con varias filas recibe su suma. Sin categoría, cada fila tiene una barra, numerada.

Para dividir cada barra, elige una columna en **Grupos dentro de cada categoría**, o elige varias variables (hasta 7), que entonces forman los grupos. **Grupos dentro de una categoría** los pone **Lado a lado**, para comparar dentro de cada categoría, o **Apilados**, para mostrar el total de cada categoría y su composición. Cada grupo conserva un color en todas las barras, nombrado en una clave bajo la gráfica. Una gráfica distingue por color a lo más 7 grupos, así que una columna con más valores va mejor a lo largo del eje.

- **Mostrar** los valores, el **Porcentaje de todas las barras** o el **Porcentaje dentro de cada categoría**, donde las barras de cada categoría suman 100%. Los porcentajes solo se ofrecen para valores que se suman: conteos, sumas, N, N\* y tablas.
- **Orden de las categorías**: alfabético (números y fechas de menor a mayor, y "Línea 2" antes de "Línea 10"), como aparecen primero en la hoja, o de menor a mayor o de mayor a menor tamaño, según el total de las barras de cada categoría.
- Marca **Escribir el valor de cada barra sobre ella** para etiquetar las barras.
- Se omiten y se cuentan las filas sin categoría. La tabla muestra cada barra con su valor, su porcentaje cuando se muestra y, para una función, el número de valores detrás de ella.

Una barra de una media o mediana oculta cuánto se dispersan los valores y cuántos hay; la lectura lo dice, y la [gráfica de intervalos](#interval-plot) o la [de valores individuales](#individual-value-plot) muestran ambas cosas. Las medias o medianas apiladas suman un total que rara vez significa algo. Los conteos, sumas, medias y porcentajes reproducen la tabla de admisiones de Berkeley de Freedman, Pisani y Purves y los totales y promedios de la velocidad de grabado de Montgomery.

### Gráfica circular {#pie-chart}

**Gráfica › Gráfica circular…** muestra cómo se divide un todo en partes: el ángulo de cada rebanada es su parte del total. Las rebanadas empiezan a las 12 y siguen en el sentido del reloj, cada una con su nombre y porcentaje al lado.

- **Las rebanadas muestran** **Conteos de cada categoría**, una gráfica por cada columna en **Variables de categoría**, contando sus filas; o **Valores de una tabla**, una gráfica por cada columna en **Valores**, sumando los valores de cada categoría de la columna **Categorías**. Se omiten y se cuentan las filas con un valor faltante o negativo. Hasta 10 columnas.
- Elige una **Variable de agrupación** para tener una gráfica por valor, como cada turno (hasta 24). Una categoría tiene el mismo color en todas las gráficas.
- **Orden de las categorías**: de mayor a menor tamaño (al inicio, para que la rebanada más grande vaya primero), de menor a mayor, alfabético o como en la hoja.
- Marca **Juntar las rebanadas pequeñas en Otros** para poner las categorías por debajo de un porcentaje (5% al inicio) en una sola rebanada gris, Otros, que siempre junta al menos dos. A lo más 7 rebanadas conservan su nombre y color: más allá de eso, las más pequeñas van a Otros, lo marques o no.
- **Etiquetas de las rebanadas** muestran el nombre con el porcentaje, el valor o ambos.
- La tabla muestra cada categoría con su valor y porcentaje, incluidas las de Otros.

Una gráfica circular sirve para pocas partes grandes de un todo con sentido. Para comparar partes parecidas, ordenar muchas categorías o comparar periodos, una [gráfica de barras](#bar-chart) o un [diagrama de Pareto](#pareto) se leen con más precisión, y la lectura sugiere uno cuando la gráfica tiene más de seis rebanadas.

### Gráficas de contorno, de superficie y de malla {#3d-plots}

**Gráfica › Gráficas 3D** dibuja una respuesta sobre dos ajustes, como un rendimiento sobre la temperatura y el tiempo. Elige la **Variable Z (la altura)**, la **Variable Y** y la **Variable X**, tres columnas numéricas; se omiten y se cuentan las filas a las que les falte alguna de las tres.

- **Gráfica de contorno…** muestra Z desde arriba, como un mapa de excursión: las líneas unen los puntos donde Z es igual, y cada banda de color entre ellas cubre el rango de Z que nombra su clave, del color más bajo de la clave al más alto.
- **Gráfica de superficie 3D…** muestra Z como un paisaje visto desde arriba y en ángulo, sombreado con las mismas bandas.
- **Gráfica de malla 3D…** muestra el mismo paisaje como una red de líneas, para que se vea a través de ella hasta el fondo.

Cuando las filas cubren cada combinación de los valores de X y de Y, como lo hace un factorial o una tabla de pruebas, cada punto de la gráfica es la media de sus filas, sin adivinar nada. Si no, StatLab llena una malla entre las filas (**Nodos de la malla en cada eje**, 25 para empezar, de 2 a 100), cada nodo un promedio de las filas ponderado hacia las más cercanas; la superficie pasa por cada fila y nunca sube más que la más alta ni baja más que la más baja, y la gráfica de contorno marca las filas con puntos. **Niveles de contorno** en 0 elige niveles redondos por sí solo; de 1 a 6 reparte esa cantidad por igual entre la Z más baja y la más alta. Las tablas dan cómo se dibujó la gráfica, los puntos más alto y más bajo con si cada uno queda en el borde de la región probada, y los niveles de contorno. Entre las filas el dibujo es una suposición suave, no un modelo ajustado: para ajustar uno y encontrar su máximo, usa [Analizar diseño de superficie de respuesta](#doe-response-surface-analyze). El [artículo de Aprende](https://statlab.cc/es/aprende/grafica-de-contorno/) explica cómo leerlas.

### Mapa de calor y correlograma {#advanced-plots}

**Gráfica › Gráficas avanzadas** convierte una tabla grande en colores.

- **Mapa de calor…** colorea cada combinación de las categorías **Para filas** y **Para columnas**, como prensa y día de la semana, según un **Estadístico de cada celda** (la media para empezar, o la mediana, la suma, la cantidad, el mínimo, el máximo o la desviación estándar) de la columna **Valor**; sin valor, colorea por cuántas filas caen en cada celda. **Un color** sirve para cantidades; **Dos colores, arriba y abajo de un centro** sirve para valores con un centro que signifique algo, como un objetivo. Un color **más bajo** o **más alto** pone un tope a la escala, para que una celda extrema no opaque al resto. Las filas y columnas van en el orden de los datos, ordenadas, por media, o agrupadas para que las parecidas queden juntas. Una celda sin datos queda vacía, y cuando algunas celdas descansan en menos de 5 valores, un punto las marca. Las tablas dan las celdas, la media de cada fila y columna, y las celdas más alta y más baja, y la lectura dice si la más alta está sola o pertenece a una fila o columna alta. Muestra dónde mirar y no prueba nada.
- **Correlograma…** hace un mapa de la correlación de cada par de 2 a 50 columnas, con el método de Pearson o el de Spearman, naranja para los pares que suben juntos y azul para los que se mueven en sentidos opuestos. Dibuja cada par una vez o el cuadrado completo, en el orden de la hoja o agrupado. Muchos pares traen falsas alarmas: el resultado dice cuántos pares pasarían el nivel por puro azar, y junto al valor p propio de cada par da el de Holm, que toma en cuenta todos los pares probados. Las negritas marcan un par que pasa por sí solo, y un punto uno que sigue pasando con el método de Holm; toma los demás como pistas por revisar con datos nuevos.

Los artículos de Aprende sobre el [mapa de calor](https://statlab.cc/es/aprende/mapa-de-calor/) y el [correlograma](https://statlab.cc/es/aprende/correlograma/) resuelven un ejemplo de cada uno, y [Ayuda › Ejemplos](#examples) dibuja los defectos por tipo y turno en los defectos de moldeo y las correlaciones de las mediciones de las probetas en la resina.

### Gráfica de coordenadas paralelas {#parallel-coordinates-plot}

**Gráfica › Gráficas avanzadas › Gráfica de coordenadas paralelas…** dibuja cada fila de los datos como una línea que recorre un eje vertical por columna, para comparar de una vez lotes o piezas enteras.

- Elige de 2 a 20 columnas numéricas en **Columnas (un eje cada una)**. **Orden de los ejes** las lista de izquierda a derecha: los botones de flecha mueven un eje, y **Al revés** lo voltea. Solo los ejes vecinos muestran cómo van juntas dos columnas, así que pon lado a lado las que quieras comparar.
- **Escala de los ejes:** cada columna de su valor más chico al más grande, en desviaciones estándar desde su media, o todas en una misma escala, para columnas en las mismas unidades.
- **Grupos** colorea las líneas según una columna de hasta 7 grupos, y **Grupo encima** dibuja uno de ellos al final, más grueso, y lo compara con todos los demás.
- Una fila con un valor faltante se dibuja en los tramos que existen, y la lectura dice cuántas hay.

Las tablas dan el rango de cada eje, la correlación de cada par de vecinos y, para el grupo de encima, si sus valores quedan separados del resto en cada eje y la proporción de pares en que su valor es el mayor. Entre más columnas mires, más fácil es que el puro azar separe a un grupo chico en alguna; la lectura da esa probabilidad, así que toma una separación como una pista por confirmar. El [artículo de Aprende](https://statlab.cc/es/aprende/grafica-de-coordenadas-paralelas/) trabaja un ejemplo.

### Gráfica de dispersión agrupada {#binned-scatterplot}

**Gráfica › Gráficas avanzadas › Gráfica de dispersión agrupada…** es una gráfica de dispersión para miles o millones de filas: divide la imagen en celdas pequeñas y colorea cada una según cuántos puntos caen en ella, dejando en blanco las vacías.

- Elige la **Variable Y** y la **Variable X**, y la **Forma de las celdas**, rectángulos o hexágonos.
- **Tamaño de las celdas** es automático (la regla de Scott, redondeada a un número redondo), un número de celdas en cada eje, o un ancho en cada uno, con un borde de inicio si lo quieres.
- **Color de los conteos** va en pasos iguales, o en pasos logarítmicos para que las celdas con pocos puntos se vean junto a las muy llenas.
- Encima se puede dibujar la media de Y en cada franja de X, con su error estándar.

Las tablas dan las celdas más llenas con su proporción de los puntos, la correlación, la recta de mínimos cuadrados y, si se piden, las medias de las franjas, todo calculado con los puntos mismos y no con las celdas. El [artículo de Aprende](https://statlab.cc/es/aprende/grafica-de-dispersion-agrupada/) trabaja un ejemplo.

### Gráfica de oblea {#wafer-plot}

**Gráfica › Gráficas avanzadas › Gráfica de oblea…** pone cada medición, o cada dado, en su lugar de una oblea redonda de silicio.

- Elige la **Posición X** y la **Posición Y**, en mm desde el centro de la oblea, y **Qué dibujar**: una medición en cada sitio, o una columna de pasa y falla o de códigos, con los códigos que pasan.
- Con una columna de **Oblea**, dibuja un mapa para cada una (hasta 25, todos con una misma escala de color) o apílalas, con cada sitio mostrando su media entre las obleas.
- Deja **Diámetro** en blanco para el menor de 100, 125, 150, 200 y 300 mm en que caben todos los sitios. **Muesca** dice dónde está la muesca, **Exclusión del borde** deja fuera los sitios cercanos al borde, que quedan dibujados como contornos, y **Anillos** fija cuántos anillos se comparan.
- Los **Colores** van de bajo a alto, o por debajo y por encima de un objetivo. **Sombrear entre los sitios** llena la oblea con una suposición suave a partir de los sitios alrededor de cada lugar; los sitios quedan dibujados, porque solo ellos se midieron.

Para mediciones, las tablas dan la media, las dos medidas usuales de no uniformidad, por el rango y por la desviación estándar, la media de cada anillo, y dos patrones: el centro contra el borde, y la inclinación de un lado al otro. Para códigos dan el rendimiento, por anillo y por cuadrante. La lectura nombra un patrón, un anillo o un cuadrante solo cuando el azar difícilmente lo daría. El [artículo de Aprende](https://statlab.cc/es/aprende/grafica-de-oblea/) trabaja un ejemplo.

### Generador de gráficas {#graph-builder}

**Gráfica › Generador de gráficas…** es para ver los datos antes de saber qué gráfica quieres. Pon columnas en papeles y la gráfica se dibuja sola mientras avanzas, con una tabla del conteo, la media, la mediana y la desviación estándar de cada grupo debajo.

- **Papeles.** **Y** lleva los números por dibujar, hasta 12 columnas, cada una en sus propios paneles; **X** va a lo ancho, como grupos o, en una dispersión, números; **Color** da un color a cada uno de sus valores; **Panel** da una gráfica pequeña a cada uno de sus valores, 24 como máximo en total, y dice cuáles no cupieron; **Tamaño**, en una dispersión, hace más grandes los puntos de los números más grandes. Una columna tiene un solo papel a la vez.
- **Para poner una columna en un papel,** arrástrala ahí (en pantalla táctil, por los puntos de su izquierda), u oprímela y elige en su menú, o elígela en la lista del propio papel; la **×** junto a la lista vacía el papel. Con el teclado, <kbd>Tab</kbd> hasta una columna, <kbd>Enter</kbd> abre su menú, las flechas se mueven en él y <kbd>Enter</kbd> elige. <kbd>Ctrl</kbd>+<kbd>Z</kbd> y <kbd>Ctrl</kbd>+<kbd>Y</kbd>, o los botones, deshacen y rehacen cada paso.
- **Tipo de gráfica.** Histograma, gráfica de puntos, gráfica de caja, valores individuales, intervalos (medias con sus intervalos de confianza del 95%), barras, línea de medias, dispersión, serie de tiempo y mapa de calor (X a lo ancho y Color hacia abajo). Mientras no elijas uno, StatLab dibuja el más sencillo que va. Un tipo que no va se ve atenuado; oprímelo para leer qué le falta. Las barras, la línea de medias y el mapa de calor cuentan filas cuando Y está vacío.
- **Opciones** según la gráfica: qué estadístico mostrar de cada grupo, varias columnas Y en los mismos ejes, una línea que une los grupos o los puntos, marcas de las medias, una línea ajustada para cada grupo, las mismas escalas en todos los paneles (activado al empezar, para que las alturas se comparen) y un título. **Filtrar las filas por** una columna conserva solo los valores elegidos o un rango.
- **Conservarla** pone la gráfica en los resultados, donde funciona como cualquier otro: se vuelve a dibujar cuando cambian los datos, se guarda con el proyecto y entra en los reportes, las recetas y Mostrar código. **Abrir en** la convierte en el resultado del comando hecho para esa gráfica, cuando uno dibuja la misma imagen, con más opciones.

Las explicaciones de una gráfica conservada dicen que los grupos difieren, o que dos columnas suben juntas, solo donde una comprobación lo respalda, y toman en cuenta cuántas comparaciones hace la gráfica; todo lo demás que sugiera es una pista por confirmar con datos nuevos. El [artículo de Aprende](https://statlab.cc/es/aprende/generador-de-graficas/) sigue a un ingeniero por el espesor de un recubrimiento por línea, turno y temperatura del horno.

### Gráfica de series de tiempo {#time-series-plot}

**Gráfica › Gráfica de series de tiempo…** dibuja los valores de cada columna en el orden de la hoja de trabajo, unidos por líneas, con un hueco donde falta un valor. Elige las columnas en **Series**. El eje del tiempo numera los puntos 1, 2, 3…, o muestra los valores de una columna de **Marca de tiempo**, como fechas (el diálogo empieza con la primera columna de fechas). Con varias series, marca **Todas las series en una gráfica** para encimarlas en colores distintos con una clave, punteadas de la octava serie en adelante; si no, cada una tiene su propia gráfica. Se marcan los puntos hasta 150 por serie; las series más largas se dibujan solo como líneas. La tabla da, para cada serie, N, N\*, la media, la desviación estándar, el mínimo y el máximo.

### Gráfica de probabilidad {#probability-plot}

**Gráfica › Gráfica de probabilidad…** muestra si los datos siguen una distribución, y la ajusta. Cada valor se grafica en su posición de graficación, el porcentaje de valores que se espera en él o por debajo ((i − 0.3) / (n + 0.4) para el i-ésimo menor de n, los rangos medianos); los ejes se estiran para que una muestra de la distribución quede en línea recta.

- Elige una o más columnas en **Variables**, y la **Distribución**: normal, lognormal, exponencial o Weibull. Las tres últimas necesitan valores mayores que 0 y los dibujan en escala logarítmica.
- La línea es la distribución ajustada: la normal con la media y la desviación estándar de los datos; la lognormal con la media y la desviación estándar de los logaritmos; la exponencial y la Weibull por máxima verosimilitud.
- Con **Intervalos de confianza para los percentiles** marcado (al 95% si no lo cambias), unas líneas punteadas muestran el intervalo de cada percentil ajustado; vale la pena revisar los puntos que se salen de ellas.
- La tabla da los parámetros ajustados y el estadístico de Anderson-Darling (AD), más pequeño cuanto mejor es el ajuste; para la normal y la lognormal da también un valor p (menos de 0.05 indica que es poco probable que los datos vengan de esa distribución). Para la exponencial y la Weibull, compara el AD entre distribuciones ajustadas a los mismos datos. Una segunda tabla da los percentiles ajustados (1%, 5%, 10%, 50%, 90%, 95%, 99%) con sus intervalos, como la vida B10 de una pieza.

Los intervalos usan la aproximación normal de cada estimación: para la Weibull, el método delta en escala logarítmica con la covarianza asintótica de los estimadores de máxima verosimilitud. Los ajustes reproducen el ajuste de Weibull que publicó Lawless para los rodamientos de Lieblein y Zelen, y cada número se compara con un cálculo independiente.

### Gráfica de distribución {#distribution-plot}

**Gráfica › Gráfica de distribución…** dibuja la densidad de una distribución, o para conteos la probabilidad de cada valor como barras, para ver su forma o un área bajo ella.

- Elige la **Distribución** y sus parámetros. **Agregar una distribución para comparar** superpone hasta cuatro, cada una en su color con una clave.
- Con una sola distribución, **Sombrear un área**: la cola derecha, la cola izquierda, ambas colas o el centro. Defínela por **Su probabilidad**, y la gráfica encuentra dónde empieza y termina el área (ambas colas reparten la probabilidad por igual; el centro queda centrado), o por **Valores de x**, y la gráfica da la probabilidad del área.
- Para conteos, el área incluye los valores escritos (P(X ≥ x), P(X ≤ x), o del valor inferior al superior); por probabilidad, cada cola es la más grande que no pasa de su parte, porque los conteos van en pasos enteros.
- La tabla da la media y la desviación estándar de cada distribución (\* donde no existen, como en la t con 2 grados de libertad o menos) y la probabilidad del área sombreada.

Por ejemplo, la normal con ambas colas a una probabilidad de 0.05 marca ±1.96, y la t con 10 grados de libertad y una cola derecha de 0.025 marca 2.228, el valor que da una tabla t.

## El menú Asistente {#assistant}

Si solo sabes que algo anda mal, empieza con **¿No sabes por dónde empezar?**, la primera opción del menú: te da un archivo con el que una IA como ChatGPT o Claude te entrevista y te prepara un proyecto completo (ver [StatLab para asistentes de IA](#ai-assistants)). Lo demás del menú es de StatLab: no usa IA, y tus datos se quedan en tu dispositivo.

Esas opciones son para cuando sabes qué quieres averiguar, pero no qué análisis lo contesta. Elige lo que quieres hacer: **Comprobar un sistema de medición…**, **Comprobar si un proceso cumple sus límites…**, **Elegir una gráfica…**, **Comparar con un objetivo, dos grupos o más…**, **Relacionar una cosa con otra…**, **Planear y analizar un experimento…** o **Elegir una gráfica de control…**. Un diálogo hace unas cuantas preguntas con palabras de todos los días, una por una; cada respuesta dice qué significa, y donde quizá no sepas está **No estoy seguro**, con una forma segura de seguir. **Siguiente** avanza, **Atrás** regresa a la pregunta anterior con tu respuesta todavía marcada, y la línea de arriba dice en qué pregunta vas.

El último paso dice qué análisis sugiere StatLab y por qué va bien, guarda **Tus respuestas** para repasarlas y ofrece las columnas que le sirven. Lo que está mal en una elección (texto donde van números, la misma columna dos veces, muy pocos valores) aparece en **Corrige esto primero** antes de que puedas ejecutarlo. Para algunas respuestas, como planear un experimento, el botón es **Abrirlo** y abre el diálogo propio de ese comando.

Todo funciona con el teclado: las flechas eligen una respuesta, <kbd>Enter</kbd> avanza y cada paso nuevo recibe el foco.

### Boletas de revisión {#report-cards}

**Ejecutar con boleta de revisión** agrega dos resultados a la Salida: el análisis, igual que desde su propio menú, y una **boleta de revisión** de los datos que hay detrás. La boleta enumera sus revisiones, como datos suficientes, valores raros, la forma de los datos o si el proceso se mantuvo estable, cada una con un veredicto en una palabra y un símbolo: **• Bien**, **! Cuidado** (usa el resultado, pero lee antes la nota), **× Alto** (no actúes con el resultado hasta atender la nota) o **– Sin revisar** (estos datos no pueden contestarla, o no dijiste lo que la revisión necesita). Junto a cada veredicto están qué se encontró, qué significa y qué hacer, y debajo **Los números detrás de las revisiones**.

- **La diferencia más chica que te importaría** le permite decir si tenías datos suficientes para notarla, y cuántos valores bastarían. Déjala vacía si no sabes.
- **Las filas están en el orden en que se tomaron los valores** le permite revisar que nada se haya movido en el camino.

Un Cuidado es una razón para mirar, no un veredicto: hasta los datos perfectos reciben uno de vez en cuando. Los umbrales son propios de StatLab; el [artículo de Aprende](https://statlab.cc/es/aprende/boletas-de-revision-del-asistente/) da cada uno con su razón, y qué tan seguido se advierte sobre datos buenos. Una boleta se vuelve a ejecutar cuando cambian sus datos o cuando **Editar ajustes…** cambia el análisis que revisa, entra en los reportes, tiene su **Mostrar código** y funciona en [recetas](#recipes) como un paso cuyo comando es `assistant.tests` (u otra área) y cuyos ajustes contienen el análisis que revisa. [Ayuda › Ejemplos](#examples) tiene una en los diámetros de ejes y otra en los pesos de llenado.

## Menús y teclado {#menus}

Usa los menús con el ratón o con el teclado. Con el ratón (o con el dedo), haz clic en un menú o un submenú para abrirlo, y otra vez para cerrarlo; un clic en cualquier otro lugar cierra todos los menús. Con el teclado:

1. Presiona <kbd>Tab</kbd> hasta seleccionar la barra de menús (está al principio de la página).
2. Usa <kbd>←</kbd> y <kbd>→</kbd> para elegir un menú, y <kbd>↓</kbd>, <kbd>Enter</kbd> o la barra espaciadora para abrirlo.
3. Usa <kbd>↑</kbd> y <kbd>↓</kbd> para elegir una opción, <kbd>→</kbd> para abrir un submenú y <kbd>Enter</kbd> para ejecutarla. Escribir una letra salta a la siguiente opción que empieza con ella.
4. <kbd>Esc</kbd> cierra un menú.

Las opciones que tienen un atajo de teclado lo muestran.

## Atajos de teclado {#shortcuts}

| Acción | Windows y Linux | Mac |
| --- | --- | --- |
| Guardar proyecto | <kbd>Ctrl</kbd>+<kbd>S</kbd> | <kbd>⌘</kbd>+<kbd>S</kbd> |
| Guardar proyecto como | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | <kbd>⌘</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> |
| Abrir proyecto | <kbd>Ctrl</kbd>+<kbd>O</kbd> | <kbd>⌘</kbd>+<kbd>O</kbd> |
| Abrir la supercalculadora | <kbd>Ctrl</kbd>+<kbd>K</kbd> | <kbd>⌘</kbd>+<kbd>K</kbd> |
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

- **Responsable.** StatLab y statlab.cc los opera Jose Andres Ledezma Sanchez, responsable de este aviso. Para preguntas sobre privacidad, abre un issue en [github.com/andres39-spec/Statlab/issues](https://github.com/andres39-spec/Statlab/issues); por favor no incluyas datos confidenciales.
- **No se sube nada.** Tus datos se procesan dentro de tu navegador. Los archivos que abres, importas, guardas y exportas van solo entre StatLab y tu propia computadora.
- **Sin cuenta ni rastreo.** StatLab no tiene cuentas, no agrega analítica ni publicidad propias y no usa cookies. StatLab se sirve desde Cloudflare, que trata tu dirección IP, tu tipo de navegador y los archivos que se solicitan para entregar y proteger el sitio, como cualquier servicio de alojamiento. Nunca recibe tus datos.
- **Lo que guarda tu navegador.** Para guardar tu trabajo automáticamente, recordar tu idioma, tu nombre, el historial de la calculadora y tu avance en las rutas de aprendizaje, y funcionar sin conexión, StatLab guarda datos en este navegador (IndexedDB, localStorage y la caché del service worker). Nadie más puede verlos. Si borras los datos de este sitio en tu navegador, se eliminan.
- **Sin conexión.** Después de tu primera visita, StatLab abre y funciona sin conexión a internet: tu navegador guarda una copia de la aplicación, con su motor de análisis. Los [ejemplos](#examples) de **Ayuda › Ejemplos** se descargan cuando pides uno, y los artículos de Aprende detrás de cada enlace **Aprende más** son páginas web, así que ambos necesitan conexión.

### Actualizaciones {#updates}

StatLab busca una versión nueva al abrirse, cada vez que vuelves a él y cada hora mientras sigue abierto. Cuando encuentra una, tu navegador la descarga en segundo plano, y la barra inferior dice entonces **Hay una versión nueva de StatLab**, con un botón **Recargar**. Recargar conserva tu hoja de trabajo y tus resultados. Si no recargas, la versión nueva empieza sola la próxima vez que abras StatLab, salvo que haya otra ventana o pestaña de StatLab abierta; entonces la barra inferior vuelve a ofrecer **Recargar**. Una [aplicación instalada](#install) se actualiza igual.

Para buscar en ese momento, haz clic en **Buscar actualizaciones** en la barra inferior, junto al número de versión. La barra dice **Buscando actualizaciones…** y luego **StatLab está al día** o **Descargando la versión nueva…**, seguido del botón **Recargar**. Buscar necesita conexión a internet; sin conexión, avisa que no se pudo conectar con statlab.cc.

### Instalar StatLab como aplicación {#install}

Instalarlo pone StatLab en tu pantalla de inicio, en el Dock o en el menú Inicio, con su propio ícono y ventana y sin las barras del navegador. Es el mismo StatLab: funciona sin conexión una vez que cargó, se actualiza solo y tus datos siguen sin salir de tu dispositivo. No pasa por ninguna tienda de aplicaciones.

**iPhone y iPad**

1. Abre **statlab.cc** en Safari.
2. Toca el botón **Compartir** (un cuadro con una flecha). En iOS 26, si no lo ves, toca primero **•••**.
3. Desliza hacia abajo y toca **Agregar a inicio**.
4. Deja activada la opción **Abrir como app web**, si aparece, y toca **Agregar**.

Chrome y Edge en iPhone o iPad también ofrecen **Agregar a inicio** en su menú Compartir (iOS 16.4 y posteriores).

**Android**

1. Abre **statlab.cc** en Chrome.
2. Toca el menú **⋮** arriba a la derecha.
3. Toca **Instalar app** (en algunas versiones, **Agregar a la pantalla principal** y luego **Instalar**).

Samsung Internet, Edge y Firefox tienen la misma opción en sus menús.

**Computadora**

- **Chrome o Edge** (Windows, macOS, Linux y ChromeOS): haz clic en el ícono de instalar al final de la barra de direcciones, o abre el menú del navegador y elige **Instalar StatLab SPC** (en Chrome está dentro de **Transmitir, guardar y compartir**; en Edge, dentro de **Aplicaciones**).
- **Safari en una Mac** (macOS Sonoma y posteriores): elige **Archivo › Agregar al Dock**.

**Ten en cuenta**

- En iPhone y iPad, la app de la pantalla de inicio guarda sus datos aparte de Safari: una hoja de trabajo guardada automáticamente en Safari no aparece en la app, ni al revés. Para pasar tu trabajo, guarda un [archivo de proyecto](#projects) en uno y ábrelo en el otro.
- Quitar la app también borra lo que guardó automáticamente, así que antes guarda un archivo de proyecto de lo que quieras conservar.

## Accesibilidad {#accessibility}

StatLab está pensado para usarse por completo con el teclado y con lectores de pantalla:

- los menús y la hoja de trabajo siguen los patrones estándar que esperan los lectores de pantalla, y anuncian la celda actual, su columna y si está seleccionada;
- cada acción se puede hacer con el teclado (consulta [Atajos de teclado](#shortcuts));
- los diálogos mantienen el teclado dentro de ellos hasta que se cierran;
- StatLab sigue el modo oscuro de tu sistema y los temas de alto contraste de Windows.

Si algo no te funciona, avísanos (consulta [Ayuda y comentarios](#feedback)).

## Lo que viene {#coming}

StatLab siguió un plan de construcción público, y todos los comandos de sus menús ya funcionan. Esto es lo que abarca hoy:

| Área | Qué puedes hacer |
| --- | --- |
| Datos | La hoja de trabajo, los archivos CSV y de Excel, los proyectos, los menús Datos y Calc, la supercalculadora, los datos aleatorios y las distribuciones de probabilidad, y la captura en planta |
| Gráficas | Todas las gráficas del menú Gráfica, las gráficas 3D, el generador de gráficas y los puntos que se seleccionan en las gráficas |
| Estadística básica | Las estadísticas descriptivas, el resumen gráfico, las pruebas de normalidad, las pruebas de hipótesis, las tablas y chi-cuadrada, las pruebas no paramétricas y de equivalencia, la potencia y el tamaño de muestra, y el remuestreo |
| ANOVA y regresión | El ANOVA de un factor con sus comparaciones, el modelo lineal general, los modelos de efectos mixtos, MANOVA, la regresión lineal, logística, de Poisson, no lineal, ortogonal y de mínimos cuadrados parciales, y el optimizador de respuesta |
| Diseño de experimentos | Los diseños factoriales, de Plackett-Burman, de superficie de respuesta, de mezclas, de Taguchi, óptimos, de cribado definitivo y de parcelas divididas, y su análisis |
| Calidad | Las gráficas de control, desde las de Shewhart hasta las multivariadas, la capacidad, el análisis del sistema de medición, los intervalos de tolerancia, el muestreo de aceptación, las herramientas de causa dominante, el Precontrol y el OEE |
| Series de tiempo, multivariado y confiabilidad | Las tendencias, la suavización, ARIMA, los componentes principales, los conglomerados, el análisis factorial y discriminante, los datos de vida, la garantía y los estudios de estabilidad |
| Análisis predictivo | Los árboles de decisión, los modelos de bosque aleatorio, la potenciación del gradiente y la comparación automática de modelos |
| Proyectos y aprendizaje | El espacio de trabajo de proyectos con sus rutas, el asistente, los simuladores, las lecciones, los cuestionarios, los ejercicios de práctica y las rutas de aprendizaje |

Cada análisis explica su resultado dos veces (**En palabras sencillas** y **Los detalles**), muestra el código en Python y en Rust que hay detrás, y tiene una lección con un ejemplo resuelto.

StatLab está en beta. Lo que sigue es lo que pida el uso real: corregir lo que la gente encuentre, cargar más rápido y las mejoras que sugieras (consulta [Ayuda y comentarios](#feedback)).

## Solución de problemas {#troubleshooting}

**La app de la pantalla de inicio no muestra la versión más reciente.** Un teléfono suele reanudar una app donde la dejaste en lugar de abrirla de nuevo. Desplázate al final de la página, toca **Buscar actualizaciones** y luego **Recargar** cuando ofrezca la versión nueva. Si el botón todavía no aparece, tu app es anterior a él: ciérrala (deslízala hacia arriba en el selector de apps), ábrela otra vez, espera unos segundos y toca **Recargar** cuando la barra inferior ofrezca una versión nueva.

**La parte de arriba de la app de la pantalla de inicio se ve borrosa en un iPhone.** Obtén la versión más reciente, como en la respuesta anterior.

**Mis números se volvieron texto.** Alguna celda de la columna contiene texto (por ejemplo `n/a`, `<0.5` o un error de captura). Presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd> de inmediato para deshacer. Si no, corrige o borra las celdas de texto y luego usa [Datos › Cambiar tipo de datos](#change-type) para regresar la columna a números.

**La calculadora dice que una columna no existe.** Revisa cómo está escrita, y pon los nombres con espacios o símbolos entre comillas simples: `'Espesor de pared (mm)'`. Elegir la columna en **Insertar una columna** la escribe bien por ti.

**TINV o FINV dan una respuesta distinta a la de Excel.** Las funciones inversas de StatLab reciben la probabilidad de cola inferior, como las funciones nuevas INV.T e INV.F de Excel. Consulta la nota en [Probabilidad](#formulas).

**Un resultado tiene menos decimales de los que esperaba.** Las celdas muestran hasta 12 cifras significativas. Edita la celda (<kbd>F2</kbd>) para ver el valor completo; las copias y exportaciones siempre lo llevan. Para redondear a propósito, usa `ROUND(x, decimales)` en la calculadora.

**Al importar, los puntos o comas decimales se leen mal.** En el diálogo de importación, cambia **Separador decimal** y revisa la vista previa. Al escribir, StatLab sigue la región de tu navegador (consulta [Idioma y formato de números](#language)).

**Un análisis dice que los valores son demasiado grandes o demasiado cercanos.** Las gráficas de control, la capacidad, la prueba de normalidad y las gráficas de probabilidad normal y exponencial trabajan con los cuadrados de los valores, que una computadora no puede guardar más allá de 1e300. Rechazan valores de más de 1e150 en tamaño, o valores que difieren en menos de 1e-150, en lugar de dar números equivocados. Registra los valores en otras unidades (divide o multiplica todos por la misma potencia de diez) y vuelve a correr el análisis.

**Las fechas tienen el día y el mes invertidos.** En el diálogo de importación, cambia **Fechas**. Al escribir, usa la forma año-mes-día (`2026-12-02`), que nunca es ambigua.

**Guardar descarga una copia cada vez.** Tu navegador no puede escribir sobre archivos. Usa Chrome o Edge para guardar sobre el mismo archivo, o quédate con la descarga más reciente.

**"El motor de análisis no pudo iniciar".** El motor llega con la aplicación la primera vez que abres StatLab. Si esa visita se interrumpió, revisa tu conexión a internet y vuelve a cargar la página.

**"StatLab no pudo iniciar".** La página no pudo cargar la parte de StatLab que dibuja sus menús y ventanas. Vuelve a cargar la página; si el mensaje sigue, actualiza tu navegador o prueba con una versión reciente de Chrome, Edge, Firefox o Safari.

**Mi hoja de trabajo desapareció.** La copia automática vive en un navegador de una computadora y se borra al limpiar los datos de navegación o al cerrar una ventana privada. Abre tu archivo `.statlab` más reciente con **Archivo › Abrir proyecto…**.

**Un archivo no se importa.** Revisa que sea CSV, de texto o `.xlsx` (no `.xls`), y que no esté abierto y bloqueado en otro programa.

## Acerca de StatLab {#about}

StatLab es software libre y de código abierto bajo la Licencia Pública General Affero de GNU (AGPL), versión 3, creado y operado por Jose Andres Ledezma Sanchez. Puedes usarlo para lo que quieras, también en el trabajo de tu empresa, sin costo. Tus datos, resultados y reportes, y el código en Python que StatLab escribe para ti, son tuyos y puedes usarlos como quieras. Solo quien comparte StatLab mismo, u opera para otros una copia modificada, tiene que compartir también su código fuente. Está escrita en Rust, compilada a WebAssembly para el navegador. Su código, plan de construcción y avance son públicos en [github.com/andres39-spec/Statlab](https://github.com/andres39-spec/Statlab).

El número de versión en la esquina inferior derecha de la pantalla identifica exactamente qué versión usas.

### Sin garantía {#warranty}

StatLab es software gratuito que se ofrece "tal cual", sin garantía de ningún tipo, expresa o implícita, incluida la de idoneidad para un fin determinado. Los resultados pueden ser incorrectos por errores del software, métodos o datos inadecuados, o mal uso. Verifica de forma independiente los resultados importantes ([Ver el código](#show-code) ayuda) y haz que una persona calificada los revise antes de basar en ellos decisiones de liberación de producto, seguridad, salud o cumplimiento. StatLab no está validado para usos regulados como GxP, 21 CFR Parte 11 de la FDA, dispositivos médicos o laboratorios clínicos; si tu trabajo exige software validado, validarlo para tu uso previsto es tu responsabilidad. Los artículos de Aprende son material educativo general, no asesoría profesional. En la medida en que la ley lo permita, los autores y colaboradores no son responsables de daños derivados del uso de StatLab, sus resultados o sus artículos. Los términos completos están en la [licencia AGPL de GNU](/licenses/).

### Marcas {#trademarks}

StatLab es un proyecto independiente de código abierto, sin afiliación, patrocinio ni respaldo de ninguna empresa de software, organismo de normalización o consultora. Excel, Windows y Edge (Microsoft); Google Sheets y Chrome (Google); Safari, iPhone, iPad y Mac (Apple); Firefox (Mozilla); LibreOffice (The Document Foundation); NumPy; SciPy; GitHub; Cloudflare; Six Sigma (Motorola); ISO, AIAG y VDA son marcas de sus respectivos titulares y se mencionan solo para identificar esos productos y normas. Python es una marca registrada de la Python Software Foundation. Los métodos se atribuyen a los autores y libros que los describen, solo como referencia. El uso de datos de referencia del NIST no implica su respaldo.

### Licencias de código abierto {#licenses}

StatLab está hecho con software de código abierto de otras personas, como Leptos, serde y wasm-bindgen en su código de Rust, y la fuente Sora de su logotipo. Sus licencias y avisos de copyright están en [statlab.cc/licenses](/licenses/).

### Aprende estadística {#learn}

**Ayuda › Aprende estadística (artículos)** abre los artículos de StatLab en una pestaña nueva, en [statlab.cc/es/aprende](https://statlab.cc/es/aprende/) (en inglés, [statlab.cc/learn](https://statlab.cc/learn/)). Hay uno por cada herramienta de los menús, más guías como "CEP explicado": cuándo usar cada método, cómo funciona, un ejemplo resuelto, cómo interpretar los resultados y los errores que hay que evitar. Cada uno abre, después de su primer párrafo, con **En palabras sencillas**: para qué sirve la herramienta y cómo leer su respuesta, con una situación de todos los días, sin fórmulas ni símbolos, para alguien que nunca ha estudiado estadística. Donde un artículo resuelve un ejemplo, lee sus resultados dos veces, primero en palabras sencillas y luego en **Los detalles**, para especialistas.

Cada cuadro de diálogo enlaza con ellos abajo a la izquierda: **Aprende sobre esta herramienta** abre el artículo de la herramienta y **Fórmulas**, en los análisis que tienen las suyas, abre las fórmulas que usa. Ambos se abren en una pestaña nueva, así que el cuadro de diálogo se queda como lo dejaste.

Junto a los artículos hay tres páginas de referencia:

- **Fórmulas**: las fórmulas detrás de los resultados de StatLab, desde las estadísticas descriptivas hasta los límites de control, los índices de capacidad, las pruebas de la gráfica de corridas, la revisión de resolución de los datos y las gráficas de probabilidad.
- **Constantes de las gráficas de control**: A₂, A₃, c₄, B₃, B₄, d₂, d₃, D₃, D₄ y E₂ para subgrupos de 2 a 25, con cuatro decimales, a partir de los valores exactos que usa StatLab, y cómo se calcula cada una.
- **Glosario**: los términos que usan los resultados, en orden alfabético, cada uno con su nombre en el otro idioma (español e inglés) y un enlace al artículo que lo explica.

### Rutas de aprendizaje, cuestionarios y ejercicios {#learning-paths}

**Ayuda › Rutas de aprendizaje** abre [statlab.cc/es/aprende/rutas](https://statlab.cc/es/aprende/rutas/) en una pestaña nueva: los artículos en un orden donde cada uno se apoya en el anterior, con algo que hacer en el camino.

- **Rutas.** Son siete: los temas de los cursos típicos de Yellow, Green y Black Belt, control estadístico de procesos, sistemas de medición, diseño de experimentos y búsqueda de la causa dominante. Cada una muestra sus módulos, por qué importa cada uno y más o menos cuántas horas toma, y termina con una revisión final. Una ruta de Belt cubre los temas de un curso típico; no es una certificación.
- **Cuestionarios.** Cada artículo de una ruta termina con unas preguntas. Elige una respuesta y presiona **Revisar respuesta**: la página dice por qué es correcta o incorrecta, y puedes volver a intentarlo cuantas veces quieras.
- **Ejercicios de práctica.** Situaciones cortas de una planta, cada una con sus datos, en [statlab.cc/es/aprende/ejercicios](https://statlab.cc/es/aprende/ejercicios/). **Abrir los datos en StatLab** los abre en la hoja, en una pestaña nueva; si hay trabajo sin guardar, StatLab pregunta antes de reemplazarlo. Corre el análisis, escribe lo que encontraste (con punto o con coma decimal) y la página lo revisa. La solución paso a paso está ahí cuando la quieras.

Las rutas recuerdan lo que leíste, contestaste y practicaste, y muestran el paso siguiente. Ese avance se queda en este navegador, en esta computadora: no se envía a ningún lado, no te sigue a otra computadora, y puedes empezar una ruta de nuevo o borrarlo todo desde las páginas de las rutas.

### Ayuda y comentarios {#feedback}

**Ayuda › Reportar un problema…** dice qué significa beta y te ayuda a contarnos qué salió mal; la etiqueta **Beta** junto al nombre y **Reportar un problema** en la barra de estado también lo abren. Escribe qué hiciste, qué esperabas y qué pasó, y elige **Continuar en GitHub**, que abre un reporte con tus palabras ya puestas, o **Copiar** para enviarlo de otra forma. Tu versión, tu navegador y tu idioma acompañan el reporte, y los ves antes; no se incluye nada de tu hoja de trabajo, y nada se envía hasta que tú lo envíes. Los reportes en GitHub son públicos y piden una cuenta gratuita, así que no pongas datos confidenciales. También puedes escribir uno por tu cuenta en [github.com/andres39-spec/Statlab/issues](https://github.com/andres39-spec/Statlab/issues).

StatLab está en **beta**: funciona y sus números se comprueban con respuestas publicadas, pero todavía puedes encontrar errores. Antes de una decisión importante, comprueba el resultado por otro medio.
