---
title: Gráfica de interacción: cómo leer interacciones entre factores
description: Qué muestra una gráfica de interacción, cómo distinguir líneas paralelas de líneas que se cruzan, cómo se calcula el efecto de interacción y por qué importa.
slug: grafica-de-interaccion
category: anova
tools: stat.anova.interaction
related: main-effects-plot, factorial-design, general-linear-model, effects-plots, doe-explained
updated: 2026-12-14
---

Una **gráfica de interacción** muestra cómo el efecto de un factor depende del nivel de otro. Pone un factor en el eje x, dibuja una línea separada para cada nivel del segundo factor y grafica la respuesta media en cada combinación. **Líneas paralelas** significan que no hay interacción: cada factor tiene el mismo efecto sin importar lo que haga el otro. **Líneas que se separan o se cruzan** significan una interacción: no puedes describir el efecto de un factor sin decir dónde está el otro.

## En palabras sencillas

Una gráfica de interacción muestra si el efecto de un ajuste depende de otro. Pone un ajuste abajo, dibuja una línea distinta para cada nivel del segundo ajuste y grafica el resultado promedio en cada combinación. Las líneas paralelas significan que cada ajuste actúa igual sin importar lo que haga el otro. Las líneas que se separan o se cruzan significan que trabajan juntos, como la sal que importa más en unas recetas que en otras: no puedes decir qué hace un ajuste sin decir dónde está el otro.

## Cuándo usarla

- Después de un experimento diseñado, antes de confiar en la [gráfica de efectos principales](learn:main-effects-plot).
- Cuando el ANOVA o el análisis de efectos marca una interacción significativa de dos factores y necesitas ver cómo es.
- Cuando tienes que elegir juntos los ajustes de dos factores, como corriente y tiempo de soldadura, temperatura y presión, o velocidad y avance.
- Cuando un resultado "funciona en una línea pero no en la otra" y sospechas de un factor que se comporta distinto según la línea, el turno o el material.

## Cómo funciona

Para dos factores A y B, calcula la media de la respuesta en cada celda A × B y dibuja una línea por cada nivel de B a lo largo de los niveles de A. Con dos niveles cada uno hay cuatro medias de celda, y el efecto de interacción es la mitad de la diferencia entre el efecto de A con B alto y el efecto de A con B bajo:

```formula
AB = [ (ȳ₊₊ − ȳ₋₊) − (ȳ₊₋ − ȳ₋₋) ] / 2
```

Aquí ȳ₊₋ significa A en su nivel alto y B en su nivel bajo. Si el efecto de A es el mismo en los dos niveles de B, AB = 0 y las líneas son paralelas.

Hay tres patrones comunes:

- **Líneas paralelas:** no hay interacción. Lee los efectos principales.
- **Líneas que se abren (misma dirección, pendientes distintas):** una interacción sinérgica. Un factor amplifica al otro.
- **Líneas que se cruzan:** el mejor nivel de un factor depende del otro. Los efectos principales pueden quedar cerca de cero aunque los dos factores importen mucho.

Igual que la gráfica de efectos principales, la gráfica de interacción no trae una prueba. Juzga si la diferencia entre pendientes supera el ruido con el valor p de la interacción en el ANOVA, o con su error estándar. Con datos desbalanceados u observacionales, grafica medias ajustadas de un [modelo lineal general](learn:general-linear-model) en lugar de medias crudas de celda.

## Ejemplo

Se usa el experimento de soldadura por puntos del artículo de la [gráfica de efectos principales](learn:main-effects-plot): un factorial completo 2³ con dos réplicas en corriente (8 o 10 kA), tiempo de soldadura (10 o 16 ciclos) y fuerza del electrodo (2.5 o 3.5 kN), midiendo la resistencia al corte por tensión (kN). Cada media de celda de abajo promedia cuatro soldaduras.

**Corriente × tiempo de soldadura:**

| | 10 ciclos | 16 ciclos | Efecto del tiempo |
| --- | --- | --- | --- |
| 8 kA | 5.323 | 5.353 | 0.030 |
| 10 kA | 6.133 | 7.185 | 1.053 |

```chart
{"type": "lines", "title": "Gráfica de interacción de la resistencia, corriente por tiempo de soldadura", "x": ["8 kA", "10 kA"], "series": [{"name": "10 ciclos", "y": [5.3225, 6.1325]}, {"name": "16 ciclos", "y": [5.3525, 7.185]}], "xLabel": "Corriente de soldadura", "yLabel": "Resistencia media (kN)"}
```

```formula
AB = (1.053 − 0.030) / 2 = 0.511 kN
```

Con la desviación estándar residual de 0.180 kN del modelo factorial completo (8 grados de libertad), el error estándar de cualquier efecto es 0.090 kN, así que t = 5.67 y p = 0.0005: una interacción real.

**Corriente × fuerza del electrodo:**

| | 2.5 kN | 3.5 kN | Efecto de la fuerza |
| --- | --- | --- | --- |
| 8 kA | 5.648 | 5.028 | −0.620 |
| 10 kA | 6.870 | 6.448 | −0.423 |

```chart
{"type": "lines", "title": "Gráfica de interacción de la resistencia, corriente por fuerza del electrodo", "x": ["8 kA", "10 kA"], "series": [{"name": "2.5 kN", "y": [5.6475, 6.87]}, {"name": "3.5 kN", "y": [5.0275, 6.4475]}], "xLabel": "Corriente de soldadura", "yLabel": "Resistencia media (kN)"}
```

Aquí el efecto de interacción es 0.099 kN (p = 0.305): las líneas son casi paralelas y el efecto de la fuerza se puede leer por sí solo.

## Cómo interpretar los resultados

### En palabras sencillas

La corriente y el tiempo de soldadura trabajan juntos: a 8 kA, un tiempo más largo casi no añade nada, porque no hay suficiente calor para hacer crecer la soldadura, mientras que a 10 kA seis ciclos más añaden unos 1.05 kN de resistencia. La diferencia entre esas dos líneas es demasiado grande para ser azar. Así que la mejor combinación es corriente alta con un tiempo largo, y el efecto promedio del tiempo por sí solo no describe ninguno de los dos casos. La fuerza del electrodo es distinta: sus líneas son casi paralelas, así que una fuerza menor ayuda más o menos lo mismo con cualquier corriente y se puede fijar por separado.

### Los detalles

- **La corriente y el tiempo de soldadura trabajan juntos.** A 8 kA, más tiempo de soldadura no sirve: la lenteja no crece porque no hay suficiente calor. A 10 kA, seis ciclos más agregan unos 1.05 kN. El efecto principal del tiempo, 0.54 kN, es un promedio que no describe ninguno de los dos casos.
- **El mejor ajuste sale de las celdas, no de los efectos principales.** Corriente alta con tiempo largo es la mejor pareja. Si estuvieras limitado a 8 kA, alargar el tiempo de soldadura solo costaría tiempo de ciclo.
- **La fuerza actúa por su cuenta.** Menos fuerza ayuda más o menos lo mismo con las dos corrientes, así que se puede fijar de forma independiente.
- **Cambia los ejes si ayuda.** La misma interacción dibujada con el tiempo en el eje x y una línea por corriente da la misma conclusión; elige la vista que cuente mejor la historia. En StatLab, **Dibujar cada par en ambos sentidos** dibuja las dos vistas.
- **Revisa las interacciones de tres factores en el ANOVA.** Aquí la interacción triple es pequeña (p = 0.408), así que las gráficas de dos factores cuentan toda la historia.

## Errores comunes

- **Declarar líneas no paralelas a ojo.** Pequeñas diferencias entre pendientes suelen ser ruido. Mira el valor p o el error estándar de la interacción.
- **Reportar efectos principales cuando una interacción es significativa.** Mejor di qué hace cada factor en cada nivel del otro.
- **No ver una interacción cruzada.** Si dos factores se cruzan, los dos efectos principales pueden parecer despreciables. La gráfica de interacción es la única imagen que lo muestra.
- **Usar medias crudas de celda con datos desbalanceados.** Celdas con pocas observaciones, o con otros factores sin balancear, dan líneas engañosas. Usa medias ajustadas.
- **Leer curvatura con dos niveles.** Con solo dos niveles por factor, las líneas son rectas por construcción. Usa más niveles o puntos centrales para ver la curvatura.

## Preguntas frecuentes

### ¿Qué significa una interacción en palabras simples?

Que el efecto de un factor depende del nivel de otro. Aquí, más tiempo de soldadura solo ayuda cuando la corriente es lo bastante alta.

### ¿Qué significan las líneas que se cruzan en una gráfica de interacción?

Que el mejor nivel de un factor cambia con el nivel del otro. Es la forma más fuerte de interacción y hace que los efectos principales solos engañen.

### ¿La gráfica de interacción muestra si la interacción es significativa?

No. Muestra el patrón. La significancia sale del ANOVA o del análisis de efectos.

### ¿Puedo usar gráficas de interacción con más de dos factores?

Sí, dibujando una gráfica por cada par de factores, por lo general como una matriz de paneles. Una interacción de tres factores aparece como un patrón de dos factores que cambia con el nivel del tercero.
