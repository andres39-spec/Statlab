---
title: Generador de gráficas: explora datos arrastrando variables
description: Qué hace un generador de gráficas interactivo, cómo funcionan los papeles X, Y, grupo y panel, y una exploración de espesor por línea, turno y temperatura.
slug: generador-de-graficas
category: graphs
tools: graph.builder
related: boxplot, scatterplot, histogram, multi-vari-chart, heatmap, statistics-for-engineers
updated: 2026-12-25
---

Un **generador de gráficas** es una forma interactiva de hacer gráficas: en lugar de elegir primero un tipo de gráfica y llenar un cuadro de diálogo, asignas variables a papeles como X, Y, color y panel, y la gráfica se vuelve a dibujar al instante. Puedes cambiar la misma asignación entre una gráfica de caja, una de puntos, una de dispersión o una de barras, dividirla por un factor y añadir una tabla de estadísticas resumen. Está pensado para explorar, cuando todavía no sabes qué imagen contará la historia.

## En palabras sencillas

Un generador de gráficas te deja explorar los datos arrastrando columnas a papeles, como el eje vertical, el eje horizontal, el color o los paneles, y la gráfica se vuelve a dibujar al instante. Puedes cambiar la misma elección entre una gráfica de caja, una de puntos, una de dispersión o una de barras, y dividirla por un factor, en segundos. Es para explorar, cuando todavía no sabes qué imagen va a contar la historia.

## Cuándo usarlo

- Tienes un conjunto de datos nuevo con varias columnas y quieres verlo rápido desde muchos ángulos.
- Sospechas que uno o dos factores (línea, turno, proveedor, cavidad) explican gran parte de la variación, y quieres ver cuáles.
- Necesitas probar algunos tipos de gráfica con los mismos datos antes de elegir uno para un reporte.
- Quieres estadísticas resumen por grupo, como las medias por línea y turno, junto a la gráfica que las muestra.

Una vez que sabes qué gráfica necesitas, un comando dedicado como la [gráfica de caja](learn:boxplot) o la [gráfica de dispersión](learn:scatterplot) la da con todas sus opciones. En StatLab, **Abrir en** convierte la gráfica que armaste en el resultado propio de ese comando.

## Cómo funciona

Un generador de gráficas separa qué graficas de cómo lo dibujas:

1. **Papeles.** Cada variable va a un papel: Y (la respuesta), X (un factor o una segunda medición), grupo o color (un factor dibujado con colores o símbolos distintos) panel (un factor que divide la gráfica en gráficas pequeñas lado a lado con ejes comunes) y, en una dispersión, tamaño (un número que hace cada punto más grande o más chico).
2. **Tipo de gráfica.** Los mismos papeles se pueden dibujar como gráficas distintas. Una Y numérica con una X de categorías va bien con gráficas de caja, de valores individuales o de intervalos; dos variables numéricas, con una gráfica de dispersión; Y sola, con un histograma o una gráfica de puntos.
3. **Resúmenes.** Se pueden calcular conteos, medias, medianas o desviaciones estándar para cada combinación de factores y mostrarlos en una tabla, a menudo llamada estadísticas tabuladas.
4. **Actualización en vivo.** Cada cambio de papel, tipo o filtro redibuja la gráfica de inmediato, así que comparas vistas en segundos.

En StatLab, abre **Gráfica › Generador de gráficas**. Pon una columna en un papel arrastrándola ahí, oprimiéndola y eligiendo en su menú, o desde la lista del propio papel; las dos últimas funcionan solo con el teclado. Mientras no elijas un tipo de gráfica, StatLab dibuja la más sencilla que va con los papeles, y los tipos que no van dicen qué les falta. **Conservarla** pone la gráfica en los resultados como cualquier otro: se vuelve a dibujar cuando cambian los datos, entra en el proyecto y en sus reportes, y se explica sola.

Los papeles siguen la forma habitual de explorar la variación en calidad: empezar con la respuesta sola y luego dividirla por los factores uno a la vez, como hace una [gráfica multi-vari](learn:multi-vari-chart).

## Ejemplo

Una planta de recubrimientos tiene dos líneas, A y B, en tres turnos. Un ingeniero toma 4 paneles por línea y turno (24 en total) y registra el espesor del recubrimiento curado (µm) y la temperatura del horno (°C) en ese momento. En total, el espesor promedia 52.40 µm con una desviación estándar de 1.90 µm y va de 49.8 a 57.1 µm. El objetivo es 52 ± 3 µm, y tres paneles pasan de 55 µm.

**Paso 1: Y = espesor, X = línea, dibujado como gráfica de caja,** que es lo que StatLab elige para estos papeles. La línea B es más gruesa y más variable: media de 53.73 µm y desviación estándar de 1.77 µm, contra 51.08 µm y 0.77 µm de la línea A.

```chart
{"type": "boxplot", "title": "Espesor del recubrimiento por línea", "groups": [{"name": "Línea A", "values": [51.7, 49.8, 50.2, 52.1, 52.2, 51.0, 51.9, 50.7, 50.4, 51.2, 50.8, 50.9]}, {"name": "Línea B", "values": [52.0, 53.1, 54.5, 51.2, 53.6, 53.3, 53.2, 51.3, 55.4, 55.5, 57.1, 54.5]}], "yLabel": "Espesor (µm)"}
```

**Paso 2: añadir el turno como segundo factor.** Pasa Línea a Color, pon Turno en X y elige **Línea de medias**: una línea por línea de recubrimiento, un punto por turno. La tabla bajo la gráfica da el conteo, la media, la mediana y la desviación estándar de cada combinación; sus medias son:

| Línea | Turno 1 | Turno 2 | Turno 3 | Todos los turnos |
| --- | --- | --- | --- | --- |
| A | 50.95 | 51.45 | 50.83 | 51.08 |
| B | 52.70 | 52.85 | 55.63 | 53.73 |

La línea A es pareja entre turnos. En la línea B destaca el turno 3, con 55.63 µm, unos 2.8 µm arriba de los otros turnos de B, y sus cuatro paneles (54.5 a 57.1 µm) incluyen los tres que pasan de 55 µm. Con 4 paneles por celda, el ingeniero cambia la vista a **Valores individuales** en lugar de cajas, con Línea en Panel, para ver cada uno.

**Paso 3: Y = espesor, X = temperatura del horno, color = línea, como gráfica de dispersión,** con **Dibujar una línea ajustada para cada grupo** marcado. La gráfica de aquí muestra la única recta por los 24 puntos, para compararla con las de cada grupo.

```chart
{"type": "scatter", "title": "Espesor del recubrimiento contra temperatura del horno", "x": [182.8, 181.9, 182.6, 183.4, 183.2, 182.4, 181.5, 181.1, 180.9, 181.5, 181.6, 181.1, 184.0, 188.0, 185.9, 184.5, 185.4, 189.1, 186.9, 185.1, 187.5, 186.4, 188.8, 184.3], "y": [51.7, 49.8, 50.2, 52.1, 52.2, 51.0, 51.9, 50.7, 50.4, 51.2, 50.8, 50.9, 52.0, 53.1, 54.5, 51.2, 53.6, 53.3, 53.2, 51.3, 55.4, 55.5, 57.1, 54.5], "fit": true, "xLabel": "Temperatura del horno (°C)", "yLabel": "Espesor (µm)"}
```

El horno de la línea B trabaja más caliente, 186.3 °C en promedio contra 182.0 °C, y los recubrimientos más gruesos van con temperaturas más altas. Dentro de cada línea, el espesor sube unos 0.5 µm por °C (0.46 en A, 0.53 en B). La recta de mínimos cuadrados con los 24 puntos es más empinada, 0.59 µm por °C, porque también absorbe la diferencia entre líneas. Así que la temperatura explica buena parte del espesor extra de B. No explica el turno 3: el turno 3 de B trabajó a 186.8 °C en promedio, casi lo mismo que el turno 2 (186.6 °C), y aun así salió casi 2.8 µm más grueso.

¿Qué dice StatLab de estas gráficas al conservarlas? Distingue una diferencia del azar solo donde una comprobación lo respalda. El espesor por línea es una que sí sostiene (p = 0.0003): promedios tan separados saldrían unas 3 veces en diez mil si las líneas fueran iguales. También la subida con la temperatura dentro de las líneas (p = 0.011, leída contra 0.025 porque esa gráfica hace dos comparaciones). Los tres turnos por sí solos, con las dos líneas juntas, no (p = 0.47), y StatLab dice que no hay que leer nada en ellos. Que el tercer turno de la línea B se separe de los otros es algo que aquí solo ve el ojo: una pista por seguir, no un hallazgo.

Tres vistas, unos minutos y dos pistas concretas: bajar el horno de la línea B hacia el ajuste de la línea A, y averiguar qué hace distinto el turno 3 en la línea B, como los ajustes de aspersión o la preparación de la pintura.

## Cómo interpretar los resultados

### En palabras sencillas

Tres vistas rápidas dieron dos pistas. Primero, la línea B recubre más grueso y menos parejo que la línea A. Segundo, dividida por turno, la línea A es estable mientras que el tercer turno de la línea B va unos 2.8 micrómetros más grueso que sus otros turnos y tiene los tres paneles arriba de 55. Tercero, los recubrimientos más gruesos van con un horno más caliente, unos 0.5 micrómetros más por grado, y el horno de la línea B trabaja unos 4 grados más caliente, lo que explica buena parte del grosor extra de B pero no su tercer turno. La primera y la tercera son más de lo que el azar haría fácilmente; la segunda es una pista por comprobar. Así que lleva el horno de la línea B hacia el ajuste de la línea A, y averigua qué hace distinto el tercer turno, como los ajustes del rociado o la mezcla de la pintura.

### Los detalles

- **Empieza con Y sola,** luego añade un factor a la vez y observa cuánta dispersión explica cada uno.
- **Compara la variación dentro de los grupos y entre ellos.** Un factor importa cuando sus grupos difieren más que la dispersión dentro de cada uno.
- **Lo que StatLab comprueba:** las medias de cada factor de la gráfica con la [prueba de Welch](learn:one-way-anova), un factor a la vez; la subida con una X numérica con una sola pendiente para todos los grupos; los conteos con la prueba chi-cuadrada. Con varias comprobaciones en una gráfica, cada una se lee contra 0.05 entre cuántas son. No se comprueba nada en una serie de tiempo, ni en una mediana, una desviación estándar u otro estadístico.
- **Un factor a la vez no puede separar dos.** Aquí la línea y la temperatura del horno van juntas; un [modelo lineal general](learn:general-linear-model) pesa las dos a la vez.
- **Revisa los conteos** en la tabla; una media llamativa de 2 valores es evidencia débil.
- **Busca factores que se mueven juntos,** como aquí la línea y la temperatura del horno. Una gráfica no puede separar sus efectos si siempre van juntos.

## Errores comunes

- **Pescar patrones.** Si pruebas suficientes combinaciones, algún patrón aparecerá por azar. Trata lo que encuentres como una pista y confírmalo con datos nuevos o una prueba.
- **Demasiados papeles a la vez.** Color, símbolo, panel y tamaño en una gráfica la saturan. Dos factores a la vez suele ser el límite.
- **Conservar un tipo de gráfica que no encaja.** Cajas de 4 valores, barras de medias y efectos 3D esconden los datos. Cambia a valores individuales o intervalos.
- **Olvidar los rangos de los ejes entre paneles.** Los paneles deben compartir escalas, o la comparación engaña. StatLab las comparte mientras no lo desmarques.

## Preguntas frecuentes

### ¿Qué es un generador de gráficas?

Una herramienta interactiva en la que asignas variables a papeles (X, Y, color, panel) y eliges un tipo de gráfica, que se actualiza conforme avanzas. Acelera la exploración de los datos antes de decidir la gráfica final.

### ¿Qué son las estadísticas tabuladas?

Una tabla de resúmenes (conteos, medias, desviaciones estándar, etc.) para cada combinación de uno o más factores, como el espesor medio por línea y turno.

### ¿Un generador de gráficas reemplaza a las pruebas estadísticas?

No. Te ayuda a encontrar qué probar. Usa pruebas como el [ANOVA de un factor](learn:one-way-anova) para juzgar si una diferencia que ves supera al azar.

### ¿Puedo usar el generador de gráficas sin ratón?

Sí. Oprime <kbd>Enter</kbd> sobre una columna para abrir su menú y elegir a dónde va, o elige una columna en la lista de un papel. Cada cambio se le dice al lector de pantalla, y <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

### ¿Cuántos paneles puede tener una gráfica?

Hasta 24. Con más, StatLab dibuja los primeros 24 y nombra los que deja fuera; un filtro los trae.

### ¿En qué se distingue de una gráfica multi-vari?

Una [gráfica multi-vari](learn:multi-vari-chart) es una gráfica específica que muestra la variación entre factores anidados. Un generador de gráficas te deja armar ese tipo de vista, y muchas otras, de forma interactiva.
