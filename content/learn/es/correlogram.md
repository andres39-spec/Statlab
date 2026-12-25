---
title: Correlograma: la matriz de correlación como cuadrícula de color
description: Qué muestra un correlograma, cómo se colorean y ordenan las correlaciones, cuáles son significativas y un ejemplo de pintura con seis variables.
slug: correlograma
category: graphs
tools: graph.advanced.correlogram
related: correlation, matrix-plot, heatmap, principal-components, autocorrelation, cluster-variables
updated: 2026-12-25
---

Un **correlograma** muestra una matriz de correlación como una cuadrícula de celdas de color: una fila y una columna por variable, y en cada celda un color para la correlación de ese par. Las correlaciones positivas fuertes toman un tono, las negativas fuertes otro, y los valores cercanos a cero quedan pálidos, así que una tabla de 15, 45 o 100 correlaciones se revisa de un vistazo. Es una herramienta de filtrado: te dice qué pares mirar en una [gráfica de dispersión](learn:scatterplot) y qué variables se mueven juntas. En series de tiempo, "correlograma" también nombra otra gráfica: la [autocorrelación](learn:autocorrelation) de una serie con su propio pasado, por retraso. Este artículo trata la versión de matriz de correlación.

## En palabras sencillas

Cuando tienes muchas mediciones, revisar cómo sube y baja cada par significa decenas de números. Un correlograma los muestra todos como una cuadrícula de cuadros de colores, una fila y una columna por medición: un cuadro es oscuro de un color cuando el par sube junto, oscuro de otro color cuando uno sube mientras el otro baja, y pálido cuando no están ligados. Puedes recorrer toda la cuadrícula de un vistazo y escoger los pocos pares que merecen verse de cerca.

## Cuándo usarlo

- Tienes cinco o más variables numéricas medidas en los mismos elementos y quieres un panorama de cómo se relacionan.
- Necesitas elegir candidatas para una [regresión](learn:regression-analysis) o una [gráfica de matriz](learn:matrix-plot) de una lista larga de variables del proceso.
- Quieres encontrar grupos de variables que se mueven juntas, que tal vez miden lo mismo de fondo, antes de un análisis de [componentes principales](learn:principal-components).
- Revisas la colinealidad entre entradas antes de un modelo.

## Cómo funciona

1. Calcula la [correlación](learn:correlation) de Pearson r de cada par de variables, con las filas donde ambas están presentes.
2. Acomódalas en una matriz cuadrada. La diagonal es 1 y la matriz es simétrica, así que muchos correlogramas muestran solo un triángulo.
3. Colorea cada celda con una escala divergente: por ejemplo, azul oscuro en −1, gris pálido en 0 y naranja oscuro en +1. Algunas versiones dibujan un círculo o una elipse en cada celda, con tamaño o forma según |r|.
4. Imprime r en cada celda y, si quieres, marca qué correlaciones difieren significativamente de cero.
5. Ordena las variables para que las relacionadas queden juntas, por tema o con un agrupamiento de las correlaciones.

Una correlación es significativamente distinta de cero al 5% (bilateral) cuando |r| supera un valor crítico que depende del número de filas n:

```formula
r_crít = t / √(t² + n − 2),   con t = t(0.975, n − 2)
```

Para n = 30, t(0.975, 28) = 2.048 y r_crít = 0.361.

**Toma en cuenta cuántos pares miraste.** Cada par de más es otra oportunidad de que el azar parezca un vínculo: con m pares probados al nivel α y nada relacionado, cerca de m·α de ellos pasan de todos modos. El método de Holm lo corrige. Ordena los valores p del menor al mayor, multiplica el menor por m, el siguiente por m − 1 y así sucesivamente, sin dejar que ninguno baje del anterior (ni pase de 1):

```formula
p̃₍ᵢ₎ = máx sobre j ≤ i de mín( (m − j + 1) · p₍ⱼ₎, 1 )
```

Un par cuyo valor p de Holm está por debajo de α es un hallazgo aun después de mirar los m pares; un par que pasa solo con su propio valor p es una pista por revisar con datos nuevos.

## Ejemplo

Una línea de pintura registra seis variables en cada una de 30 corridas: humedad del taller (%), temperatura del taller (°C), viscosidad de la pintura (cP), espesor del recubrimiento (µm), tiempo de curado (min) y adherencia (MPa). Las corridas, inventadas para esta lección, están al final del ejemplo. La matriz de correlación (triángulo inferior):

| | Humedad | Temp. del taller | Viscosidad | Espesor | Curado |
| --- | --- | --- | --- | --- | --- |
| Temp. del taller | 0.11 | | | | |
| Viscosidad | −0.20 | **−0.58** | | | |
| Espesor | 0.05 | **−0.45** | **0.84** | | |
| Curado | 0.15 | 0.03 | 0.21 | 0.15 | |
| Adherencia | **−0.70** | −0.25 | **0.53** | **0.38** | 0.00 |

Los valores en negritas superan 0.361 en valor absoluto, así que son significativos al 5%. Como correlograma, la cuadrícula muestra dos celdas naranjas (viscosidad con espesor, 0.84, la más oscura, y viscosidad con adherencia, 0.53), tres azules (humedad con adherencia, −0.70, y temperatura del taller con viscosidad, −0.58, y con espesor, −0.45) y una fila y columna de curado casi pálidas.

El patrón sugiere dos historias separadas:

- **Una cadena de temperatura.** Un taller más caliente adelgaza la pintura (−0.58), la pintura más delgada da una capa más delgada (0.84) y la capa más delgada va con menor adherencia (0.38). La correlación directa de la temperatura del taller con la adherencia (−0.25) es más débil, como es de esperar en el extremo lejano de una cadena.
- **La humedad por su cuenta.** La humedad tiene el vínculo más fuerte con la adherencia (−0.70), pero casi no se relaciona con las otras entradas, así que es una causa separada que hay que investigar.
- **El tiempo de curado** no muestra relación con nada, dentro del rango en que operó la línea.

Con 15 pares probados al 5%, cabe esperar unas 0.75 falsas alarmas solo por azar. El método de Holm dice qué vínculos se sostienen aun así: viscosidad con espesor, humedad con adherencia, temperatura del taller con viscosidad, y viscosidad con adherencia (p = 0.003, p de Holm = 0.032). Dos pasan solo por sí mismos: temperatura del taller con espesor (p = 0.012, 0.135 con Holm) y espesor con adherencia (0.38: p = 0.037, 0.37 con Holm). El último es un paso de la cadena de temperatura de arriba, así que ese paso es una pista por revisar con corridas nuevas, no un hallazgo. Las correlaciones fuertes también merecen una gráfica de dispersión: una sola corrida rara puede crear o esconder una correlación.

| Corrida | Humedad | Temp. del taller | Viscosidad | Espesor | Curado | Adherencia |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 49.1 | 21.7 | 90.0 | 43.7 | 21.7 | 6.70 |
| 2 | 53.6 | 23.0 | 78.4 | 36.4 | 19.9 | 5.18 |
| 3 | 50.3 | 24.3 | 86.7 | 41.5 | 20.4 | 6.47 |
| 4 | 42.1 | 25.0 | 76.7 | 35.7 | 19.0 | 6.59 |
| 5 | 50.4 | 22.1 | 91.6 | 41.2 | 21.6 | 5.81 |
| 6 | 54.0 | 21.5 | 92.7 | 44.7 | 18.2 | 6.41 |
| 7 | 54.1 | 23.6 | 91.0 | 43.7 | 21.0 | 6.56 |
| 8 | 53.2 | 22.2 | 90.8 | 42.8 | 20.8 | 7.26 |
| 9 | 55.0 | 21.7 | 87.6 | 42.2 | 19.7 | 5.29 |
| 10 | 45.5 | 23.5 | 83.9 | 38.7 | 20.6 | 6.15 |
| 11 | 62.1 | 22.2 | 84.9 | 43.2 | 18.9 | 5.34 |
| 12 | 49.9 | 20.0 | 87.7 | 41.5 | 19.9 | 6.51 |
| 13 | 57.6 | 27.7 | 86.1 | 38.8 | 22.4 | 6.16 |
| 14 | 51.5 | 21.8 | 87.7 | 40.1 | 18.6 | 6.89 |
| 15 | 57.9 | 21.9 | 79.8 | 40.0 | 19.9 | 6.07 |
| 16 | 48.4 | 27.6 | 82.2 | 40.6 | 17.8 | 6.70 |
| 17 | 47.1 | 18.9 | 91.6 | 40.0 | 18.9 | 6.35 |
| 18 | 42.8 | 23.1 | 90.8 | 41.7 | 19.3 | 7.05 |
| 19 | 60.5 | 22.6 | 84.6 | 39.9 | 20.7 | 5.90 |
| 20 | 54.6 | 23.3 | 88.2 | 41.6 | 21.1 | 5.74 |
| 21 | 52.2 | 24.1 | 78.2 | 38.3 | 19.9 | 5.32 |
| 22 | 41.9 | 18.7 | 86.6 | 39.8 | 19.3 | 7.60 |
| 23 | 60.8 | 25.3 | 75.5 | 34.2 | 18.3 | 4.43 |
| 24 | 49.1 | 26.4 | 74.5 | 34.9 | 19.3 | 5.77 |
| 25 | 49.9 | 27.1 | 78.7 | 37.5 | 20.5 | 6.21 |
| 26 | 59.8 | 21.0 | 86.9 | 40.6 | 20.1 | 6.03 |
| 27 | 46.2 | 18.6 | 92.2 | 41.0 | 20.6 | 7.01 |
| 28 | 64.3 | 23.9 | 76.8 | 38.4 | 20.8 | 4.89 |
| 29 | 51.8 | 22.4 | 82.9 | 38.1 | 21.0 | 6.22 |
| 30 | 44.4 | 24.7 | 84.5 | 39.3 | 19.8 | 7.39 |

## Cómo interpretar los resultados

### En palabras sencillas

Aparecen dos historias separadas. Un taller más caliente adelgaza la pintura, la pintura más delgada da una capa más delgada, y las capas delgadas van con menor adherencia. La humedad, por su lado, tiene el vínculo más fuerte con la adherencia baja y casi no se liga con nada más, así que es una causa aparte que hay que investigar. El tiempo de curado no se liga con nada, al menos en el rango en que trabajó la línea. Con tantos pares, uno o dos vínculos pueden salir por suerte. Tomando eso en cuenta, el vínculo entre una capa más delgada y menor adherencia es solo una pista por revisar con corridas nuevas, mientras que los demás de la historia se sostienen. Mira una gráfica de dispersión de cada uno antes de actuar.

### Los detalles

- **La intensidad del color** muestra la fuerza; **el tono**, la dirección. Las celdas pálidas indican poca relación lineal.
- **Bloques de color fuerte** entre variables vecinas marcan grupos que se mueven juntos.
- **La fila de la salida** muestra qué entradas se relacionan con ella; las celdas entre entradas muestran la colinealidad.
- **La significancia** depende de n. Con 300 corridas, r = 0.12 es significativo pero mínimo en la práctica; con 10 corridas, r = 0.6 puede no serlo.

## Errores comunes

- **Saltarse las gráficas de dispersión.** r mide solo relaciones en línea recta y es sensible a los valores atípicos. Una curva puede dar r cercano a 0.
- **Tomar cada celda significativa como un hallazgo.** Con muchos pares, algunos pasarán por azar. Confirma los importantes.
- **Leer causas en una correlación.** La cadena de temperatura de arriba es una hipótesis, no una prueba.
- **Usar una escala de arcoíris.** Una escala divergente con un centro neutro hace legibles el signo y la fuerza.
- **Mezclar tamaños de muestra muy distintos.** Si los valores faltantes varían por variable, cada celda puede basarse en un número distinto de filas.

## Preguntas frecuentes

### ¿Qué da StatLab?

Gráfica › Gráficas avanzadas › Correlograma toma de 2 a 50 columnas y dibuja un triángulo o el cuadrado completo, con la r de Pearson o la ρ de Spearman, en el orden de la hoja o agrupado. Las negritas marcan un par cuyo propio valor p está por debajo del nivel de significancia, y un punto uno que sigue por debajo con el método de Holm. Las tablas dan el número de pares por debajo del nivel junto al número esperado por puro azar, el |r| crítico, y la correlación, el intervalo, el valor p y el valor p de Holm de cada par, primero el más fuerte.

### ¿Qué es un correlograma?

Una matriz de correlación gráfica: una cuadrícula de celdas de color, una por par de variables, donde el color muestra el signo y la fuerza de la correlación. En el análisis de series de tiempo, la misma palabra nombra también la gráfica de las autocorrelaciones de una serie por retraso.

### ¿Cómo sé qué correlaciones son significativas?

Compara |r| con el valor crítico para tu tamaño de muestra, r_crít = t / √(t² + n − 2), o usa los valores p de un análisis de [correlación](learn:correlation). Con 30 filas, |r| mayor que 0.361 es significativo al 5%.

### ¿Qué diferencia hay entre un correlograma y una gráfica de matriz?

Un correlograma da un número y un color por par, así que sirve para muchas variables. Una [gráfica de matriz](learn:matrix-plot) muestra la gráfica de dispersión completa de cada par, lo que revela curvas y valores atípicos, pero solo funciona con pocas variables. Usa el correlograma para elegir qué pares graficar.

### ¿Por qué se reordenan las variables?

Poner juntas las variables correlacionadas convierte celdas dispersas en bloques visibles. Ordenar con un agrupamiento lo hace de forma automática.
