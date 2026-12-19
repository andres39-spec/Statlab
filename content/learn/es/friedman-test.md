---
title: Prueba de Friedman: prueba no paramétrica con bloques, explicada
description: Cómo la prueba de Friedman compara tres o más tratamientos medidos en los mismos bloques, con la suma de rangos, la corrección por empates y un ejemplo.
slug: prueba-de-friedman
category: hypothesis-tests
tools: stat.nonparametrics.friedman
related: kruskal-wallis, paired-t-test, wilcoxon-signed-rank-test, general-linear-model, one-way-anova, doe-explained
updated: 2026-12-02
---

La **prueba de Friedman** compara tres o más tratamientos cuando cada tratamiento se aplica al mismo conjunto de bloques: las mismas máquinas, operadores, lotes de material o paneles de prueba. Asigna rangos a los tratamientos dentro de cada bloque, así que las diferencias entre bloques desaparecen, y luego pregunta si algún tratamiento queda de forma constante más alto que los demás. Es la versión por rangos de un ANOVA de dos factores sin réplicas, y extiende la comparación pareada de la [prueba de rangos con signo de Wilcoxon](learn:wilcoxon-signed-rank-test) a más de dos tratamientos.

## En palabras sencillas

Cuando pruebas varios tratamientos en las mismas máquinas, las máquinas mismas pueden diferir tanto que esconden las diferencias entre los tratamientos. La prueba de Friedman compara los tratamientos dentro de cada máquina: en cada máquina ordena los tratamientos del peor al mejor, y luego pregunta si algún tratamiento sigue quedando arriba en todas las máquinas más de lo que explicaría el azar. Como cada máquina solo se compara consigo misma, las grandes diferencias entre máquinas se eliminan.

## Cuándo usarla

- Cada uno de varios tratamientos (fluidos, herramientas, recetas, métodos) se prueba en cada uno de varios bloques, y los bloques difieren mucho entre sí.
- Los datos son asimétricos, tienen atípicos o son ordinales (por ejemplo, calificaciones de un panel donde cada juez califica todas las muestras).
- Quieres una revisión sencilla y robusta antes de un ANOVA de dos factores o un [modelo lineal general](learn:general-linear-model), o en lugar de ellos.
- Si los grupos son independientes (unidades distintas en cada grupo), usa [Kruskal–Wallis](learn:kruskal-wallis).

## Cómo funciona

Con k tratamientos y b bloques, una observación por tratamiento en cada bloque:

- H₀: los tratamientos tienen el mismo efecto (dentro de cada bloque, cualquier orden de los tratamientos es igual de probable).
- H₁: al menos un tratamiento tiende a dar valores mayores o menores que los demás.

Pasos:

1. Dentro de cada bloque, asigna rangos de 1 a k a los k valores. Los valores empatados en un bloque comparten el rango promedio.
2. Suma los rangos de cada tratamiento en todos los bloques: R₁ … Rₖ. Bajo H₀, cada una debería estar cerca de b(k + 1)/2.
3. Calcula el estadístico de Friedman:

```formula
S = 12 / (b · k · (k + 1)) · Σ Rⱼ² − 3b(k + 1)
```

4. Si hay empates dentro de los bloques, divide entre una corrección, donde t es el tamaño de cada grupo de empates dentro de un bloque:

```formula
S_ajust = S / ( 1 − Σ(t³ − t) / (b · k · (k² − 1)) )
```

Bajo H₀, S se acerca a una distribución chi-cuadrada con k − 1 grados de libertad. El valor p es la cola superior. La aproximación es razonable cuando b × k pasa de unos 30, o b pasa de unos 10; en diseños más pequeños es aproximada.

Un complemento útil es el **coeficiente de concordancia de Kendall**, W = S/(b(k − 1)), que va de 0 (los bloques no coinciden en nada sobre el orden) a 1 (todos los bloques ordenan igual los tratamientos).

Supuestos: los bloques son independientes entre sí; dentro de un bloque, los tratamientos se miden en condiciones comparables; no hay una interacción que invierta el orden de los tratamientos de un bloque a otro.

## Ejemplo

Una planta de maquinado quiere elegir entre cuatro fluidos de corte (A, B, C y D) para una operación de torneado. La vida de la herramienta varía mucho de un torno a otro por el estado del husillo y la mezcla de piezas, así que el ingeniero prueba cada fluido en cada uno de seis tornos, en orden aleatorio en cada torno. La respuesta es la vida de la herramienta en piezas por filo del inserto:

| Torno | Fluido A | Fluido B | Fluido C | Fluido D |
| --- | --- | --- | --- | --- |
| 1 | 212 | 236 | 205 | 248 |
| 2 | 318 | 341 | 322 | 352 |
| 3 | 265 | 270 | 251 | 290 |
| 4 | 190 | 214 | 188 | 207 |
| 5 | 402 | 420 | 395 | 431 |
| 6 | 288 | 301 | 301 | 316 |

```chart
{"type": "lines", "title": "Vida de la herramienta por fluido de corte en cada torno", "x": ["Fluido A", "Fluido B", "Fluido C", "Fluido D"], "series": [{"name": "Torno 1", "y": [212, 236, 205, 248]}, {"name": "Torno 2", "y": [318, 341, 322, 352]}, {"name": "Torno 3", "y": [265, 270, 251, 290]}, {"name": "Torno 4", "y": [190, 214, 188, 207]}, {"name": "Torno 5", "y": [402, 420, 395, 431]}, {"name": "Torno 6", "y": [288, 301, 301, 316]}], "xLabel": "Fluido de corte", "yLabel": "Vida de la herramienta (piezas por filo)"}
```

Rangos dentro de cada torno (1 = vida más corta):

| Torno | A | B | C | D |
| --- | --- | --- | --- | --- |
| 1 | 2 | 3 | 1 | 4 |
| 2 | 1 | 3 | 2 | 4 |
| 3 | 2 | 3 | 1 | 4 |
| 4 | 2 | 4 | 1 | 3 |
| 5 | 2 | 3 | 1 | 4 |
| 6 | 1 | 2.5 | 2.5 | 4 |
| Suma de rangos | 10 | 18.5 | 8.5 | 23 |

- Con b = 6 y k = 4, la suma de rangos esperada bajo H₀ es 6 × 5/2 = 15.
- S = 12/(6 × 4 × 5) × (10² + 18.5² + 8.5² + 23²) − 3 × 6 × 5 = 14.35.
- Un empate (torno 6), así que S_ajust = 14.35/(1 − 6/360) = 14.59.
- gl = 4 − 1 = 3, valor p = 0.0022.
- W de Kendall = 14.59/(6 × 3) = 0.81: los tornos coinciden mucho en el orden de los fluidos.

Como comparación, una prueba de Kruskal–Wallis que ignora los tornos da p = 0.84. La dispersión entre tornos (de unas 190 a 430 piezas) esconde por completo el efecto del fluido, a menos que cada torno se compare consigo mismo.

## Cómo interpretar los resultados

### En palabras sencillas

Los fluidos no dan todos la misma vida de herramienta: el valor p, la probabilidad de órdenes así de constantes si todos los fluidos fueran igual de buenos, es 0.0022. El fluido D queda primero en cinco de los seis tornos y el B segundo, mientras A y C van atrás. Los tornos coinciden mucho en ese orden. Con D, la mediana de la vida de herramienta, el valor de en medio entre los tornos, es de 303 piezas por filo contra unas 276 de A y C, una ganancia de cerca del 10%. Ignorar los tornos habría escondido todo esto, porque difieren en más de 200 piezas. Pondera la ganancia contra el costo del fluido D, y compara D con el fluido actual torno por torno para medir la ganancia.

### Los detalles

- **El valor p** de 0.0022 dice que los fluidos no dan todos la misma vida de herramienta.
- **Las sumas de rangos muestran el orden.** El fluido D queda primero en cinco de seis tornos, y el B segundo; los fluidos A y C quedan abajo.
- **En términos del taller**, la vida mediana de la herramienta con el fluido D es de 303 piezas contra unas 276 con A y C, alrededor de 10% más piezas por filo. Que convenga depende del costo del fluido y del control de su concentración. Una comparación pareada de D contra el fluido actual, torno por torno, da el tamaño de la ganancia con un intervalo.
- **La prueba no dice qué pares difieren.** Para eso, haz después comparaciones por pares de las sumas de rangos (con ajuste por comparaciones múltiples) o pruebas de rangos con signo de Wilcoxon sobre las diferencias pareadas.

## Errores comunes

- **Ignorar los bloques.** Tratar los 24 resultados como cuatro grupos independientes, como en la comparación con Kruskal–Wallis, entierra el efecto del tratamiento bajo la variación entre bloques.
- **Correr los tratamientos en el mismo orden en todos los bloques.** El desgaste de la herramienta, el calentamiento o el aprendizaje del operador viajan entonces junto con el tratamiento. Aleatoriza el orden dentro de cada bloque.
- **Usarla con celdas faltantes.** La prueba de Friedman básica necesita todos los tratamientos en todos los bloques. Con datos faltantes, usa un método que maneje bloques desbalanceados.
- **Leer de más en diseños pequeños.** Con pocos bloques, el valor p chi-cuadrada solo es aproximado; las tablas exactas o un estudio más grande dan una respuesta más firme.

## Preguntas frecuentes

### ¿Qué diferencia hay entre la prueba de Friedman y Kruskal–Wallis?

Kruskal–Wallis compara grupos independientes y asigna rangos a todos los valores juntos. Friedman compara tratamientos medidos en los mismos bloques y asigna rangos dentro de cada bloque, lo que elimina las diferencias entre bloques.

### ¿La prueba de Friedman es la versión no paramétrica del ANOVA de medidas repetidas?

Sí, para un diseño con un factor de tratamiento y un factor de bloque (a menudo sujetos o unidades medidos en todas las condiciones). También es la contraparte no paramétrica de un ANOVA de dos factores con una observación por celda.

### ¿Qué es la W de Kendall?

Una medida del acuerdo entre bloques sobre el orden de los tratamientos, de 0 a 1. Es un estadístico de Friedman reescalado, que se reporta a menudo cuando los bloques son jueces que ordenan productos.

### ¿Cuántos bloques necesito?

La aproximación chi-cuadrada se vuelve razonable con unos 10 bloques, o unas 30 observaciones en total. Con menos bloques todavía se puede detectar un efecto fuerte y constante, como en el ejemplo, pero el valor p es menos exacto.
