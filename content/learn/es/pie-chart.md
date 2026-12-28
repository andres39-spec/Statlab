---
title: Gráfica circular (de pastel): cuándo sirve y cuándo no
description: Cómo una gráfica circular convierte partes de un total en ángulos, un ejemplo de costo de desecho y por qué un pastel con muchas rebanadas engaña.
slug: grafica-circular
category: graphs
tools: graph.pie
related: bar-chart, pareto-chart, tally, cross-tabulation-chi-square, heatmap
updated: 2026-12-02
---

Una **gráfica circular**, o de pastel, muestra cómo se divide un total en partes: un círculo partido en rebanadas, cada una con un ángulo proporcional a su parte del total. Es buena para un mensaje, "esta parte es casi la mitad" o "estas dos suman dos tercios", y mala para casi todo lo demás. Con más de cinco o seis rebanadas, o cuando necesitas comparar partes parecidas, una [gráfica de barras](learn:bar-chart) muestra los mismos números con más claridad.

## En palabras sencillas

Una gráfica de pastel muestra cómo un todo se reparte en partes, como una pizza cortada en rebanadas de distintos tamaños. Es buena para un mensaje, como "esta parte es casi la mitad" o "estas dos suman dos tercios". Es mala para comparar rebanadas de tamaño parecido, porque el ojo juzga mal los ángulos, así que con más de cinco o seis rebanadas una gráfica de barras suele mostrar los mismos números con más claridad.

## Cuándo usarla

- Las partes suman un total con sentido: costo total de desecho, tiempo muerto total, todas las quejas de un trimestre.
- Tienes pocas categorías, idealmente de dos a cinco, después de agrupar las pequeñas en "Otros".
- El mensaje trata de una o dos partes grandes frente al total, no de diferencias finas entre partes.

Evita una gráfica circular cuando los valores no suman un total (como tasas o promedios), cuando las categorías se traslapan, cuando necesitas ordenar partes parecidas o cuando quieres comparar dos periodos lado a lado.

## Cómo funciona

1. Suma los valores para obtener el total.
2. La proporción de cada categoría es su valor dividido entre el total.
3. Cada rebanada recibe un ángulo de proporción × 360°, así que una proporción del 25% es un cuarto de 90°.
4. Empieza la primera rebanada en la posición de las 12 y avanza en el sentido del reloj, de mayor a menor, para que la parte más grande se juzgue fácilmente contra la vertical.
5. Rotula cada rebanada con su categoría y su porcentaje, sobre la rebanada o junto a ella, en lugar de una leyenda aparte.

```formula
proporción = valor / total
ángulo = proporción × 360°
```

El ojo juzga una rebanada por su ángulo y su área, lo cual es mucho más difícil que juzgar largos de barras sobre una escala común. Las proporciones cercanas al 25%, 50% y 75% se reconocen fácilmente porque son cuartos; proporciones del 13% y del 16% se ven casi iguales.

## Ejemplo

Una planta de moldeo suma el costo de desecho del trimestre por tipo de defecto:

| Tipo de defecto | Costo de desecho (USD) | Proporción | Ángulo de la rebanada |
| --- | --- | --- | --- |
| Piezas incompletas | 18,000 | 43.5% | 156.5° |
| Rebaba | 9,600 | 23.2% | 83.5° |
| Rechupes | 6,200 | 15.0% | 53.9° |
| Contaminación | 3,200 | 7.7% | 27.8° |
| Alabeo | 1,900 | 4.6% | 16.5° |
| Quemaduras | 1,500 | 3.6% | 13.0° |
| Vetas de color | 1,000 | 2.4% | 8.7° |
| **Total** | **41,400** | **100.0%** | **360°** |

Las proporciones se calculan como valor / total; para las piezas incompletas, 18,000 / 41,400 = 43.5%, y 0.435 × 360° = 156.5°. (Los ángulos de la tabla suman 359.9° porque cada uno está redondeado).

Un pastel con estas siete rebanadas transmite bien un mensaje: las piezas incompletas y la rebaba juntas cubren dos tercios del círculo (66.7% del costo), así que ahí debe empezar el trabajo de mejora. Más allá de eso, el pastel batalla. Las rebanadas de alabeo, quemaduras y vetas de color son cuñas delgadas de 16.5°, 13.0° y 8.7°; pocos lectores podrían ordenarlas, o decir que el alabeo cuesta casi el doble que las vetas de color, sin los rótulos.

Dos cambios hacen honesta la gráfica:

- **Agrupar las rebanadas pequeñas.** Alabeo, quemaduras y vetas de color se vuelven "Otros" con 10.6%, lo que deja cinco rebanadas que se pueden leer.
- **O cambiar a barras.** Un [diagrama de Pareto](learn:pareto-chart) de los mismos siete costos, ordenados de mayor a menor con una línea acumulada, muestra a la vez la jerarquía, las diferencias exactas y el punto de los dos tercios. Para un análisis de defectos, es la mejor herramienta.

Si la planta quisiera comparar este trimestre con el anterior, dos pasteles lado a lado serían la peor opción: las rebanadas se mueven alrededor del círculo y sus ángulos no se pueden comparar directamente. Barras agrupadas o una tabla pequeña con ambos trimestres funcionan mucho mejor.

## Cómo interpretar los resultados

### En palabras sencillas

El mensaje principal del pastel es claro: las piezas incompletas y la rebaba juntas se llevan dos tercios del costo de desperdicio del trimestre, así que ahí debe empezar el trabajo de mejora. Las tres rebanadas delgadas de alabeo, quemaduras y vetas de color son difíciles de ordenar a simple vista, así que lee sus porcentajes impresos, o agrúpalas como "Otros" con 10.6%. Revisa que las proporciones sumen 100%, salvo por redondeo, y que una rebanada grande de "Otros" no esconda nada importante. Para ordenar los defectos o comparar trimestres, dibuja los mismos números como barras ordenadas.

### Los detalles

- **Lee los rótulos, no los ángulos.** Usa el tamaño de las rebanadas para la idea general y los porcentajes impresos para los números.
- **Busca la parte dominante.** Una rebanada cercana a la mitad del círculo, o dos rebanadas que llenan casi todo, son el mensaje principal.
- **Revisa que las rebanadas sumen un total real.** Los porcentajes deben sumar 100%, salvo por redondeo.
- **Revisa qué esconde "Otros".** Una rebanada "Otros" grande puede contener una categoría que merece su propio lugar.

## Errores comunes

- **Demasiadas rebanadas.** Después de cinco o seis, las rebanadas delgadas se vuelven ilegibles. Agrúpalas o usa una gráfica de barras.
- **Pasteles 3D o separados.** Inclinar el círculo hace que las rebanadas del frente parezcan más grandes que las del fondo con la misma proporción. Separar rebanadas las distorsiona todavía más.
- **Pasteles de cosas que no son partes de un total.** Las tasas de defectos por línea, o las calificaciones promedio, no se pueden sumar en un total; un pastel con ellas no tiene sentido.
- **Categorías que se traslapan.** Si una queja puede contar en dos causas, las rebanadas suman más del 100%.
- **Comparar pasteles.** Pasteles lado a lado de dos periodos o plantas esconden los cambios que quieres mostrar.

## Preguntas frecuentes

### ¿Cuándo es mejor una gráfica circular que una de barras?

Cuando hay pocas partes, forman un total real y el mensaje es una gran proporción de ese total, como "dos tercios del costo de desecho viene de dos defectos". Para casi todo lo demás, las barras se leen más fácil.

### ¿Cuántas rebanadas debe tener una gráfica circular?

Idealmente no más de cinco. Agrupa las categorías más pequeñas en "Otros" y di qué contiene.

### ¿Cómo calculo el ángulo de cada rebanada?

Divide el valor de la categoría entre el total y multiplica por 360°. Una proporción del 15% es 0.15 × 360° = 54°.

### ¿Qué diferencia hay entre una gráfica circular y una de dona?

Una gráfica de dona es un pastel sin el centro. Las rebanadas se leen por la longitud del arco en lugar del ángulo, lo cual es igual de difícil. Aplican los mismos consejos.
