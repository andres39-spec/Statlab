---
title: Gráfica de oblea: mapa de mediciones en una oblea
description: Qué muestra una gráfica de oblea, cómo se ubican los sitios en la oblea, un ejemplo de espesor de película en 13 sitios y cómo leer sus patrones.
slug: grafica-de-oblea
category: graphs
tools: graph.advanced.wafer
related: concentration-chart, heatmap, contour-plot, multi-vari-chart, variability-chart
updated: 2026-12-02
---

Una **gráfica de oblea**, o mapa de oblea, dibuja las mediciones en su posición física sobre una oblea de semiconductor. Cada sitio de medición, o cada dado, aparece en su ubicación x-y dentro del contorno de la oblea, coloreado o rotulado por su valor o por pasa y no pasa. Como muchos problemas del proceso dejan una huella espacial, como un centro grueso, una orilla delgada, un lado más caliente que el otro o un rayón a través de la superficie, el mapa suele apuntar directo a la causa que una tabla de números esconde.

## En palabras sencillas

Una gráfica de oblea dibuja cada medición en su posición real sobre una oblea de silicio, dentro del contorno de la oblea, como un mapa del clima que colorea cada ciudad según su temperatura. Muchos problemas del proceso dejan un patrón en la superficie, como un centro grueso, una orilla delgada, un lado más caliente que el otro o un rayón, y el mapa lo muestra de inmediato donde una tabla de números lo esconde.

## Cuándo usarla

- Mides un espesor de película, una resistencia de hoja, un ancho de línea o una profundidad de grabado en varios sitios por oblea y quieres ver el patrón.
- Tienes resultados de prueba por dado (pasa/no pasa o códigos de clasificación) y quieres ver dónde se agrupan las fallas.
- Comparas un proceso antes y después de un cambio en el equipo, como una placa de distribución de gas nueva o un ajuste de calentadores.
- Superpones muchas obleas para encontrar un patrón común a todas, lo que apunta al equipo y no a una oblea en particular.

## Cómo funciona

1. Registra cada valor con las coordenadas de su sitio (x, y) respecto al centro de la oblea, por lo general en mm, con la muesca o el plano como referencia de orientación.
2. Dibuja el contorno de la oblea y coloca cada sitio en su posición.
3. Colorea cada sitio con una escala secuencial (de claro a oscuro) o divergente alrededor del objetivo, e imprime el valor si hay espacio. En mapas de dados, colorea cada dado por pasa/no pasa o por clasificación.
4. Si quieres, interpola entre sitios para dibujar un mapa de contorno suave. Con pocos sitios, mantén visibles los puntos originales: los colores entre ellos los inventa la interpolación.

Dos números resumen suelen acompañar al mapa. Las definiciones varían entre empresas, así que indica cuál usas:

```formula
No uniformidad (rango) = (máx − mín) / (2 × media) × 100%
No uniformidad (σ)     = s / media × 100%
```

Muchas plantas también excluyen un anillo de unos milímetros en la orilla de la oblea.

## Ejemplo

Un equipo de depósito crece una película de óxido de silicio con un objetivo de 100 nm en obleas de 200 mm. Un elipsómetro mide 13 sitios: el centro, un anillo interior de 4 sitios a 45 mm de radio y un anillo exterior de 8 sitios a 90 mm. Las coordenadas están en mm, con la muesca abajo (y negativa).

| Sitio | Anillo | x (mm) | y (mm) | Espesor (nm) |
| --- | --- | --- | --- | --- |
| 1 | Centro | 0 | 0 | 101.1 |
| 2 | Interior | 0 | 45 | 100.6 |
| 3 | Interior | 45 | 0 | 101.3 |
| 4 | Interior | 0 | −45 | 100.7 |
| 5 | Interior | −45 | 0 | 100.0 |
| 6 | Exterior | 0 | 90 | 98.9 |
| 7 | Exterior | 64 | 64 | 99.5 |
| 8 | Exterior | 90 | 0 | 99.8 |
| 9 | Exterior | 64 | −64 | 99.4 |
| 10 | Exterior | 0 | −90 | 99.0 |
| 11 | Exterior | −64 | −64 | 98.3 |
| 12 | Exterior | −90 | 0 | 98.2 |
| 13 | Exterior | −64 | 64 | 98.3 |

Resumen: media 99.62 nm, desviación estándar 1.07 nm, rango de 98.2 a 101.3 nm. La no uniformidad es (101.3 − 98.2) / (2 × 99.62) = 1.56% con la definición de rango, o 1.07 / 99.62 = 1.08% con la de σ.

En el mapa se superponen dos patrones:

- **Radial.** La película es más gruesa en el centro y se adelgaza hacia la orilla: 101.1 nm en el centro, un promedio de 100.65 nm en el anillo interior y 98.93 nm en el exterior. Esa forma de cúpula es típica cuando el flujo de gas o la temperatura son más intensos en el centro.
- **De lado a lado.** La mitad izquierda es más delgada que la derecha. En el anillo exterior, los tres sitios con x negativa promedian 98.27 nm, contra 99.57 nm de los tres con x positiva; en el anillo interior, el sitio 5 a la izquierda marca 100.0 contra 101.3 del sitio 3 a la derecha.

Los dos patrones piden soluciones distintas. La cúpula tiene que ver con el balance centro-orilla del equipo; la inclinación izquierda-derecha sugiere una zona de calentamiento dispareja o una entrada de gas parcialmente tapada de un lado. Ninguno se ve en la media de 99.62 nm ni en el número de no uniformidad, que solo dicen "qué tan disparejo", no "dónde".

## Cómo interpretar los resultados

### En palabras sencillas

La película promedia 99.62 nm, cerca de su objetivo de 100 nm, pero el mapa muestra dos patrones. Es más gruesa en el centro y se adelgaza hacia la orilla, un domo típico de un flujo de gas o un calor más fuerte en el centro. Y el lado izquierdo es más delgado que el derecho, por unos 1.3 nm en el anillo exterior, lo que sugiere una zona de calentador dispareja o una entrada de gas parcialmente tapada de un lado. Los dos piden arreglos distintos, y ninguno se ve en el promedio ni en un solo número de disparejo. Revisa si los mismos patrones se repiten en otras obleas, lo que apuntaría al equipo.

### Los detalles

- **Centro contra orilla:** una cúpula (centro grueso) o un plato (centro delgado) apuntan a efectos radiales de flujo de gas, temperatura o rotación.
- **Un lado contra el otro:** un gradiente a través de la oblea sugiere un calentador, una entrada de gas o una cámara desnivelados. Anota su dirección respecto a la muesca.
- **Anillos:** las bandas concéntricas suelen venir de la rotación o del anillo de orilla del equipo.
- **Líneas o arcos de dados que fallan:** a menudo, un rayón por manejo.
- **Grupos:** una partícula o una fuente local de defectos.
- **Patrones que se repiten en varias obleas** apuntan al equipo; patrones que cambian de oblea a oblea apuntan al material de entrada o al manejo.

## Cómo dibujarla en StatLab

Elige **Gráfica › Gráficas avanzadas › Gráfica de oblea** y da las columnas x e y, en mm desde el centro de la oblea, y una columna de valores medidos o una de pasa y falla o códigos. El diámetro de la oblea es el que des, o el menor de 100, 125, 150, 200 y 300 mm en que caben todos los sitios. Con una columna de oblea, StatLab dibuja un mapa por oblea, hasta 25 con una misma escala de color, o las apila, con cada sitio mostrando su media entre las obleas.

Para los 13 sitios de arriba da las dos no uniformidades, 1.56% y 1.08%, la media de cada anillo y dos patrones ajustados juntos por mínimos cuadrados, un tazón y una inclinación: el borde queda 2.77 nm por debajo del centro, y la película sube 1.91 nm de un lado al otro, hacia la derecha. Cada uno se nombra solo cuando la dispersión de los sitios difícilmente lo daría por azar (aquí los dos valores p son menores que 0.001). El sombreado suave, si lo activas, es una media de los sitios ponderada por la inversa de la distancia, y los sitios quedan dibujados encima.

```formula
valor = b₀ + b₁(x/R) + b₂(y/R) + b₃(r/R)²
```

Para dados da el rendimiento, por anillo y por cuadrante, y dice si el anillo y el cuadrante más bajos caen más por debajo del resto de lo que el azar daría fácilmente.

## Errores comunes

- **Perder la orientación.** Grafica siempre con la muesca o el plano en una posición fija; si no, los patrones giran de un mapa a otro y no se pueden comparar.
- **Confiar demasiado en la interpolación.** Con 13 sitios, un mapa de color suave entre ellos es casi pura invención. Muestra los sitios.
- **Comparar números de no uniformidad con definiciones distintas** o con distinta exclusión de orilla.
- **Basarse en una sola oblea.** Un solo mapa puede mostrar un accidente propio de esa oblea. Revisa varias obleas, o el mapa promedio de un lote.
- **Cambiar la escala de color entre mapas.** Usa una sola escala cuando compares mapas.

## Preguntas frecuentes

### ¿Para qué sirve un mapa de oblea?

Para mostrar en qué parte de la oblea un valor medido es alto o bajo, o dónde fallan los dados, de modo que los patrones espaciales se puedan rastrear hasta su causa en el equipo o en el manejo.

### ¿Cómo se calcula la no uniformidad de una oblea?

Las definiciones comunes son (máx − mín) / (2 × media) y la desviación estándar dividida entre la media, ambas en porcentaje. Las empresas difieren, y algunas excluyen un anillo de orilla, así que indica siempre la definición.

### ¿Puedo usar una gráfica de oblea para piezas que no son obleas?

La misma idea sirve para cualquier pieza: dibuja las ubicaciones de defectos o mediciones sobre un dibujo de la pieza. Para ubicaciones de defectos en piezas en general, consulta la [gráfica de concentración](learn:concentration-chart).

### ¿Cuántos sitios de medición necesito?

Los suficientes para distinguir el patrón que te importa. Cinco sitios muestran centro contra orilla; de 9 a 13 también muestran una inclinación lateral; para ver anillos o manchas locales se necesitan decenas o más.
