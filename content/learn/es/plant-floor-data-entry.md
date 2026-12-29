---
title: Captura en planta: una gráfica de control que lleva el operador
description: Cómo convertir una tableta en una estación donde el operador captura lecturas y una gráfica de control en vivo da la alarma, con un turno resuelto en un torno.
slug: captura-en-planta
category: data
tools: data.plant-floor
related: what-is-spc, i-mr-chart, special-cause-tests, pre-control, spc-implementation-guide, control-plan
updated: 2026-12-25
---

La **captura en planta** convierte una tableta, un teléfono o una laptop vieja junto a una máquina en una estación. El operador escribe o toca cada lectura, o la escribe el instrumento, y ve de inmediato una gráfica en vivo y, cuando algo cambió, una alarma en palabras. Lo que se encontró y lo que se hizo quedan en la hoja junto a la lectura. Un ingeniero configura la estación una sola vez; todo se queda en ese equipo, con o sin internet.

## En palabras sencillas

Una gráfica que se dibuja al final de la semana te dice qué salió mal el martes pasado. Una que crece con cada pieza te lo dice ahora, cuando la pieza, la herramienta y la persona que lo vio siguen ahí. Esta pantalla lleva esa gráfica por ti. El operador solo captura lo que marca el instrumento. La pantalla dice "Sin alarmas. Continúa." o dice qué se ve fuera de lo común, y entonces hace dos preguntas: ¿qué encontraste? y ¿qué hiciste? Es como el foco de advertencia del tablero de un coche, con una libreta al lado: el foco dice cuándo mirar, y la libreta recuerda qué fue.

## Cuándo usarla

- Alguien mide o cuenta piezas junto a la máquina, en papel o en una hoja de cálculo, y la gráfica llega después o nunca.
- El proceso se ha estudiado lo suficiente para saber qué hacer cuando cambia. Una alarma sin reacción enseña a ignorar las alarmas; escribe primero las reacciones en el [plan de control](learn:control-plan).
- El instrumento se lee en segundos, o envía su lectura como si fuera un teclado.

Una estación lleva una gráfica. Para varias características, lleva un proyecto para cada una, o captúralas en la hoja y grafícalas desde el menú Estadísticas.

## Cómo funciona

**La gráfica** es la de siempre: [I-MR](learn:i-mr-chart), [Xbar-R](learn:xbar-r-chart), [Xbar-S](learn:xbar-s-chart), [P](learn:p-chart), [NP](learn:np-chart), [C](learn:c-chart), [U](learn:u-chart) o [precontrol](learn:pre-control). El mismo motor que la dibuja desde el menú Estadísticas calcula aquí sus límites y sus pruebas.

**Los límites** pueden venir de tres lugares, y quedan fijos una vez puestos:

- **Los primeros puntos de la estación.** La estación espera los que tú digas (20 de forma predeterminada), calcula los límites una vez y compara con ellos todos los puntos siguientes. Unos límites recalculados con cada punto seguirían a un proceso que se desvía y nunca lo atraparían.
- **Lecturas que ya están en la hoja**, como el estudio del mes pasado.
- **Valores conocidos** de la media y la desviación estándar (o de la proporción o la tasa, para conteos).

**Las alarmas** son un punto fuera de un límite (prueba 1), nueve seguidos de un mismo lado (prueba 2), dos de tres puntos muy lejos (prueba 5) y cuatro de cinco cargados hacia un lado (prueba 6), a menos que elijas otras. Las cuatro juntas encuentran un salto, una desviación lenta y un cambio que se queda. Cada prueba que se agrega también detiene más seguido, sin motivo, a un proceso estable:

| Pruebas activas | Falsas alarmas en un proceso estable | Puntos para notar un cambio de 1 σ |
| --- | --- | --- |
| 1 | cerca de 1 en 370 puntos | cerca de 43 |
| 1 y 2 | cerca de 1 en 215 | cerca de 17 |
| 1, 2, 5 y 6 | cerca de 1 en 110 | cerca de 10 |

(Promedios simulados para lecturas individuales de una distribución normal.) Las pruebas 3, 4, 7 y 8 buscan patrones sobre los que un operador rara vez puede actuar en la máquina, así que empiezan apagadas. En el rango móvil de una gráfica I-MR solo la prueba 1 da alarma: dos rangos seguidos comparten una lectura, así que suben o bajan juntos aunque nada haya cambiado.

**Fuera de especificación es otra cosa** y se dice aparte. Una pieza fuera del plano debe separarse, haya cambiado el proceso o no; y un proceso puede cambiar mientras todas las piezas siguen siendo buenas. La pantalla marca cada alarma como **Gráfica** o **Especificación**.

**Una alarma espera su respuesta.** Mientras tanto se puede seguir capturando. Una vez escrita la respuesta, las pruebas que cuentan puntos seguidos empiezan de nuevo después de ese punto, así que un mismo cambio no repite la alarma en cada lectura siguiente.

**Una lectura que nadie esperaría** se pregunta antes de escribirla: una a más de 8 desviaciones estándar del centro, o más allá de la especificación por una tolerancia entera. Cuando mover el signo decimal da una lectura común, la estación la ofrece. Nunca descarta una lectura sin preguntar: hasta que alguien responde, esa lectura y las siguientes se guardan con el proyecto, y la estación sigue abierta.

## Cómo hacerlo en StatLab

1. Elige **Datos › Captura en planta…**. Di qué se mide y en qué unidad, elige la gráfica y da la especificación si la hay.
2. Di de dónde vienen los límites. En **Pruebas que dan alarma** y **Respuestas a una alarma**, cambia las listas habituales si hace falta: las causas y las acciones son las que el operador va a elegir.
3. Agrega otras cosas que quieras registrar, una por línea, como `Operador: Ana, Luis, Marta` o `Lote`.
4. Presiona **Abrir la estación** y entrega la tableta.

En la pantalla de la estación, el operador captura una lectura con el teclado de la pantalla, un teclado o un instrumento, y **Registrar**. La coma y el punto marcan decimales los dos. Para conteos, **+** y **−** cuentan los defectos uno por uno, y una muestra sin ninguno se escribe 0. **Deshacer la última lectura** quita un error. **Sonido de alarma** se enciende y se apaga con un botón, y la pantalla no se apaga mientras la estación está abierta, donde el navegador lo permite.

Cada lectura entra a la hoja de inmediato con su hora, así que nada se pierde si se acaba la batería: la estación vuelve a donde estaba cuando la página se abre de nuevo. **Enviar la gráfica a Resultados** la convierte en un resultado común, con sus explicaciones, para el reporte del turno. **Salir** regresa a StatLab con todos los datos.

## Ejemplo

Un torno CNC hace pernos con un diámetro de 8.00 ± 0.05 mm. El operador mide uno cada 15 minutos con un micrómetro digital que escribe en la tableta. La estación es una gráfica I-MR cuyos límites vienen de sus primeras 20 lecturas:

8.002, 7.996, 8.005, 7.999, 8.008, 7.994, 8.001, 8.004, 7.997, 8.000, 8.006, 7.993, 8.003, 7.998, 8.007, 8.001, 7.995, 8.002, 7.999, 8.004 mm

En la vigésima, la estación calcula una media de 8.0007 mm y una desviación estándar de 0.00625 mm, así que los límites son 7.982 y 8.019 mm, y los deja fijos. Luego sigue el turno:

| Lectura | Diámetro (mm) | Qué dijo la estación | Qué escribió el operador |
| --- | --- | --- | --- |
| 21, 22 | 8.003, 7.999 | Sin alarmas | |
| 23 | 8.024 | La lectura 23 es inusualmente alta; las lecturas 22 y 23 están inusualmente separadas | Rebabas en el mandril; se limpió |
| 24 | 80.02, luego 8.002 | ¿Es correcto 80.02? Era 8.002 | |
| 25 a 29 | 7.998, 8.005, 8.008, 8.010, 8.012 | Sin alarmas | |
| 30 | 8.011 | 4 de los últimos 5 puntos (lecturas) se inclinan hacia la línea superior | Herramienta gastada; se cambió el inserto |
| 31, 32 | 8.001, 7.997 | Sin alarmas | |

```chart
{"type": "control", "title": "Diámetro del perno durante el turno", "y": [8.002, 7.996, 8.005, 7.999, 8.008, 7.994, 8.001, 8.004, 7.997, 8.0, 8.006, 7.993, 8.003, 7.998, 8.007, 8.001, 7.995, 8.002, 7.999, 8.004, 8.003, 7.999, 8.024, 8.002, 7.998, 8.005, 8.008, 8.01, 8.012, 8.011, 8.001, 7.997], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "1", null, null, null, null, null, null, "6", null, null], "center": 8.0007, "ucl": 8.0195, "lcl": 7.9819, "xLabel": "Lectura", "yLabel": "Diámetro (mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Las dos alarmas llegaron cuando todos los pernos seguían siendo buenos: el mayor, de 8.024 mm, está muy dentro de los 8.05 mm que permite el plano. Para eso es la gráfica. La primera alarma fue un salto repentino, y el operador encontró rebabas en el mandril. La segunda fue un aumento lento: ninguna lectura se veía rara por sí sola, pero cuatro de las últimas cinco estaban altas, y la herramienta estaba gastada. Sin la gráfica, el aumento habría seguido hasta que salieran pernos demasiado grandes. La pregunta sobre 80.02 evitó que se registrara una lectura equivocada: el signo decimal se había recorrido.

### Los detalles

- **La lectura 23 falla la prueba 1 en las dos gráficas.** 8.024 está por encima del límite superior de 8.0195, y su rango móvil de 0.025 pasa el límite del rango, 0.0230. La pantalla da ambas como una sola alarma, porque una misma causa las explica.
- **La lectura 30 falla la prueba 6.** Las lecturas 27 a 30 están a más de 1 σ por encima del centro (8.0007 + 0.00625 = 8.0070 mm), cuatro de las últimas cinco. La prueba 1 sola no habría dicho nada.
- **Los límites no se movieron.** Recalculados con las lecturas altas incluidas, se habrían ensanchado y el siguiente aumento sería más difícil de ver.
- **Las respuestas son datos.** Las columnas Encontrado y Hecho están junto a las lecturas. Un [diagrama de Pareto](learn:pareto-chart) de Encontrado al final del mes dice qué corregir de fondo.

## Errores comunes

- **Usar los límites de especificación como límites de la gráfica.** La gráfica calla hasta que las piezas ya son malas. La especificación tiene su propia alarma.
- **Tomar las primeras 20 lecturas de un proceso que no se ha asentado.** Los límites de una máquina que aún se estaba calentando son demasiado anchos. Cuando uno de los primeros puntos se sale de los límites que él mismo ayudó a poner, la estación lo dice: averigua por qué, y vuelve a poner los límites con un tramo estable.
- **Activar las ocho pruebas.** La gente deja de mirar una alarma que casi siempre es falsa.
- **Responder siempre "nada que hacer".** Una vez es una respuesta honesta. Si es la habitual, hay que revisar las pruebas, los límites o las reacciones.
- **Dejar la única copia en la tableta.** El guardado automático vive en ese navegador. Guarda el archivo del proyecto al final del turno.

## Preguntas frecuentes

### ¿Funciona sin internet?

Sí. Después de abrir StatLab una vez en ese navegador, la estación, la gráfica y las alarmas funcionan sin conexión, y nada se envía a ningún lado.

### ¿Qué instrumentos pueden enviar lecturas?

Cualquiera que actúe como teclado: la mayoría de las interfaces inalámbricas y USB para instrumentos tienen ese modo, que escribe el número y luego Enter. Se entiende una unidad después del número, o un canal antes de un número con signo.

### ¿Por qué el mismo cambio no volvió a dar la alarma?

Una racha que continúa después de su alarma no dice nada nuevo hasta que la alarma se responde. Después de la respuesta, las pruebas que cuentan puntos seguidos empiezan otra vez, así que un cambio que no se corrigió da una nueva a los pocos puntos.

### ¿Puedo cambiar la configuración después?

Sí. **Configuración…** la abre con todo lleno. La estación sigue con las mismas columnas y conserva sus límites, a menos que elijas otros. Las lecturas capturadas antes de cambiar las pruebas o los límites no se vuelven a juzgar.

### ¿Pueden varias estaciones compartir una gráfica?

No. Cada equipo lleva su propio proyecto. Junta los datos exportando cada hoja, o envía los archivos de proyecto a quien lleva los registros.
