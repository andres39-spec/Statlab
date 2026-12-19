---
title: Gráfica de efectos principales: cómo hacerla e interpretarla
description: Qué muestra una gráfica de efectos principales, cómo se calculan las medias y los efectos, y cómo leerla junto con una gráfica de interacción, con un ejemplo.
slug: grafica-de-efectos-principales
category: anova
tools: stat.anova.main-effects
related: interaction-plot, factorial-design, effects-plots, one-way-anova, doe-explained
updated: 2026-12-02
---

Una **gráfica de efectos principales** muestra la respuesta media en cada nivel de cada factor, unida por líneas, con todos los factores en la misma escala vertical. Una línea empinada significa que cambiar el factor mueve mucho la respuesta; una línea plana, que el factor hace poco por sí solo. Suele ser la primera imagen que miras después de un experimento diseñado, porque ordena los factores de un vistazo.

## En palabras sencillas

Después de un experimento, una gráfica de efectos principales muestra el resultado promedio en cada nivel de cada ajuste, unido por líneas, todo en la misma escala. Una línea empinada significa que cambiar ese ajuste mueve mucho el resultado; una línea plana significa que hace poco por sí solo. Ordena los ajustes de un vistazo, y por eso es la primera imagen usual después de un experimento planeado.

## Cuándo usarla

- Corriste un [diseño factorial](learn:factorial-design) u otro experimento y quieres ver qué factores mueven la respuesta, y en qué dirección.
- Necesitas una imagen para un reporte o una junta que se entienda sin una tabla ANOVA.
- Tienes datos observacionales con unos cuantos factores categóricos (proveedor, turno, máquina) y quieres un primer vistazo a sus efectos.
- Quieres elegir qué nivel de cada factor correr, siempre que los factores no interactúen.

Mira siempre también la [gráfica de interacción](learn:interaction-plot): cuando dos factores interactúan, la gráfica de efectos principales puede engañar.

## Cómo funciona

Para cada factor, toma todas las observaciones corridas en cada nivel y promédialas. Con factores de dos niveles:

```formula
Efecto principal = ȳ(nivel alto) − ȳ(nivel bajo)
```

La gráfica dibuja un panel por factor, con las medias de los niveles unidas por una línea, y una línea horizontal de referencia en la media general. Como todos los paneles comparten el mismo eje y, comparas los efectos comparando pendientes.

En un experimento balanceado, como un factorial completo con el mismo número de corridas por combinación, la media de cada nivel promedia por igual todos los niveles de los otros factores, así que cada efecto se estima libre de los demás. Con datos desbalanceados u observacionales eso ya no se cumple: un factor puede parecer importante porque su nivel alto coincidió con el nivel alto de otro. En ese caso grafica medias ajustadas de un [modelo lineal general](learn:general-linear-model) en lugar de medias crudas.

La gráfica en sí no tiene prueba. Para saber si un efecto es mayor que el ruido, compáralo con su error estándar del ANOVA o del análisis de efectos, o mira una gráfica normal de los efectos (consulta [gráficas de efectos](learn:effects-plots)).

## Ejemplo

Un taller de carrocería pone a punto la soldadura por puntos de resistencia para un acero nuevo. El ingeniero de soldadura corre un factorial completo 2³ con dos réplicas (16 soldaduras en orden aleatorio) y mide la resistencia al corte por tensión (kN):

| Corriente (kA) | Tiempo de soldadura (ciclos) | Fuerza del electrodo (kN) | Resistencia, réplica 1 | Resistencia, réplica 2 |
| --- | --- | --- | --- | --- |
| 8 | 10 | 2.5 | 5.58 | 5.60 |
| 8 | 10 | 3.5 | 5.06 | 5.05 |
| 8 | 16 | 2.5 | 5.58 | 5.83 |
| 8 | 16 | 3.5 | 4.81 | 5.19 |
| 10 | 10 | 2.5 | 6.57 | 6.19 |
| 10 | 10 | 3.5 | 6.06 | 5.71 |
| 10 | 16 | 2.5 | 7.29 | 7.43 |
| 10 | 16 | 3.5 | 7.09 | 6.93 |

Cada media de nivel promedia ocho soldaduras. La media general es 5.998 kN.

| Factor | Media del nivel bajo | Media del nivel alto | Efecto |
| --- | --- | --- | --- |
| Corriente (8 → 10 kA) | 5.338 | 6.659 | 1.321 |
| Tiempo de soldadura (10 → 16 ciclos) | 5.728 | 6.269 | 0.541 |
| Fuerza del electrodo (2.5 → 3.5 kN) | 6.259 | 5.738 | −0.521 |

```chart
{"type": "lines", "title": "Gráfica de efectos principales de la resistencia al corte por tensión", "x": ["Bajo", "Alto"], "series": [{"name": "Corriente", "y": [5.338, 6.659]}, {"name": "Tiempo de soldadura", "y": [5.728, 6.269]}, {"name": "Fuerza del electrodo", "y": [6.259, 5.738]}], "xLabel": "Nivel del factor", "yLabel": "Resistencia media (kN)"}
```

El modelo factorial completo da una desviación estándar residual de 0.180 kN con 8 grados de libertad, así que cada efecto tiene un error estándar de 0.090 kN. Los tres efectos principales son claramente mayores (p ≤ 0.0004). También lo es una interacción, corriente × tiempo de soldadura, con un efecto de 0.511 kN (p = 0.0005).

## Cómo interpretar los resultados

### En palabras sencillas

La corriente es lo que más importa: pasar de 8 a 10 kA añade en promedio unos 1.3 kN de resistencia de la soldadura. Un tiempo de soldadura más largo añade unos 0.5 kN, y más fuerza del electrodo quita unos 0.5 kN, porque una fuerza mayor baja el calor en la soldadura. La gráfica apunta a corriente alta, tiempo largo y fuerza baja, y la mejor combinación probada, con 7.36 kN, coincide. Pero el efecto del tiempo de soldadura depende de la corriente: a 8 kA casi no añade nada, a 10 kA cerca de 1 kN, así que mira la gráfica de interacción antes de decidir. Estos efectos valen solo dentro del rango probado; arriba de 10 kA, el metal fundido puede empezar a salpicar fuera de la soldadura.

### Los detalles

- **La corriente domina.** Su línea es la más empinada: pasar de 8 a 10 kA agrega 1.32 kN en promedio.
- **El tiempo de soldadura y la fuerza del electrodo pesan casi lo mismo, en sentidos opuestos.** Más tiempo agrega 0.54 kN; más fuerza quita 0.52 kN, porque una fuerza mayor baja la resistencia de contacto y con ella el calor en la soldadura.
- **La gráfica sugiere un ajuste:** corriente alta, tiempo largo, fuerza baja. La mejor celda de la tabla, 10 kA, 16 ciclos y 2.5 kN, promedia 7.36 kN, lo que coincide.
- **Pero revisa la interacción.** El efecto del tiempo de soldadura depende de la corriente: a 8 kA, más tiempo casi no agrega nada (de 5.323 a 5.353 kN); a 10 kA agrega 1.05 kN (de 6.133 a 7.185 kN). El efecto principal de 0.54 kN es el promedio de esas dos respuestas tan distintas. La [gráfica de interacción](learn:interaction-plot) lo muestra directamente.
- **Los efectos solo valen dentro del rango probado.** Arriba de 10 kA puede aparecer expulsión (metal fundido que sale de la soldadura) y la resistencia puede caer.

## Errores comunes

- **Leer la gráfica de efectos principales sola.** Cuando una interacción es significativa, el efecto principal de cada factor involucrado es un promedio que quizá no describe ningún ajuste real.
- **Usar medias crudas de datos desbalanceados.** Las medias de nivel mezclan entonces los efectos de otros factores. Usa medias ajustadas.
- **Juzgar la importancia sin una referencia de ruido.** Una línea que parece empinada puede estar dentro del ruido. Compara los efectos con su error estándar.
- **Comparar paneles dibujados en escalas distintas.** Mantén un eje y común, o un efecto pequeño se verá tan grande como uno grande.
- **Unir las medias de un factor categórico y leer la pendiente como tendencia.** Para un factor como el proveedor, la línea solo conecta niveles; su orden no significa nada.

## Preguntas frecuentes

### ¿Qué es un efecto principal?

El cambio promedio de la respuesta cuando un factor pasa de un nivel a otro, promediado sobre los niveles de todos los demás factores. Aquí, la corriente tiene un efecto principal de 1.32 kN.

### ¿Qué diferencia hay entre una gráfica de efectos principales y una de interacción?

La de efectos principales muestra cada factor por sí solo, promediado sobre los demás. La de interacción muestra cómo cambia el efecto de un factor según el nivel de otro.

### ¿Una línea plana significa que el factor no importa?

Significa que el factor tiene poco efecto en promedio. Aún puede importar a través de una interacción, o en la dispersión de la respuesta en lugar de su media.

### ¿Puedo usar una gráfica de efectos principales sin un experimento diseñado?

Sí, como primer vistazo a las medias de los grupos. Con datos desbalanceados u observacionales, los factores están mezclados entre sí, así que confirma cualquier conclusión con un modelo que ajuste por los otros factores.
