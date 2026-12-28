---
title: Conglomerado de variables: agrupar variables correlacionadas
description: Cómo el conglomerado de variables agrupa mediciones que llevan la misma información, con distancia de correlación y un ejemplo de sensores de extrusora.
slug: conglomerado-de-variables
category: multivariate
tools: stat.multivariate.cluster-variables
related: cluster-observations, principal-components, factor-analysis, correlation
updated: 2026-12-02
---

El **conglomerado de variables** agrupa variables, no observaciones, de modo que las variables de un mismo grupo estén muy correlacionadas entre sí y poco correlacionadas con las de otros grupos. Funciona como el [conglomerado de observaciones](learn:cluster-observations), pero la distancia entre dos variables sale de su correlación. El resultado muestra qué mediciones llevan la misma información, para que puedas elegir una representante de cada grupo para monitoreo, modelado o un plan de pruebas reducido.

## En palabras sencillas

Cuando una línea registra muchas señales, varias suelen decir lo mismo: cuando una sube, las otras también. El agrupamiento de variables junta las señales de modo que las del mismo grupo suben y bajan juntas y las de grupos distintos no. Así puedes vigilar una señal de cada grupo en lugar de todas, sin perder mucha información.

## Cuándo usarlo

- Una máquina registra decenas de señales y quieres saber cuáles son redundantes.
- Planeas una regresión o un experimento diseñado y quieres evitar predictores que se dupliquen.
- Quieres reducir una lista larga de pruebas de entrada a unas pocas que cubran lo mismo.
- Quieres una alternativa rápida y fácil de leer a los [componentes principales](learn:principal-components) que conserve las variables originales.

## Cómo funciona

**1. Calcula la matriz de correlación** de todas las variables, con las filas en que todas se registraron juntas.

**2. Convierte la correlación en distancia.** Hay dos opciones comunes:

```formula
d = 1 − |r|    (sin signo)
d = 1 − r      (con signo)
```

Con 1 − |r|, dos variables que se mueven en direcciones opuestas (r = −0.9) cuentan como cercanas, porque una predice a la otra. Eso sirve para preguntas de redundancia. Con 1 − r cuentan como lejanas, lo que sirve para preguntas sobre variables que suben juntas. Este ejemplo usa 1 − |r|.

**3. Une paso a paso.** Empieza con cada variable sola. En cada paso, une los dos grupos más cercanos con una regla de enlace (simple, completo, promedio, o las reglas centroide, mediana, McQuitty y Ward del [conglomerado de observaciones](learn:cluster-observations)) y registra la distancia. Este ejemplo usa enlace promedio. Junto con la distancia se suele reportar un nivel de similitud, 100 × (1 − d/d_máx), donde d_máx es la mayor distancia posible: 1 para 1 − |r|, así que la similitud es 100 × (1 − d), y 2 para 1 − r.

**4. Elige los grupos.** Busca un salto grande en la distancia de unión y comprueba que cada grupo tenga sentido físico.

## Cómo hacerlo en StatLab

1. Pon cada variable en su propia columna numérica, una fila por observación (una hora, una pieza, un lote), con las variables registradas juntas en cada fila.
2. Elige **Estadísticas › Multivariado › Conglomerado de variables…** y escoge de 2 a 50 **Variables**.
3. Escoge la **Distancia**, **Correlación (1 − r)** o **Correlación absoluta (1 − |r|)**, y el **Enlace** (simple, completo, promedio, centroide, mediana, McQuitty o Ward).
4. En **Partición final**, da el **Número de conglomerados** que conservar, o un **Nivel de similitud**: StatLab hace entonces las uniones en orden mientras su similitud sea al menos ese nivel.
5. Presiona **Aceptar**. StatLab da las correlaciones entre las variables (la r de Pearson, sobre las filas en que cada variable elegida tiene un valor; una fila con un valor faltante se deja fuera, y el resultado dice cuántas), cada unión con sus niveles de similitud y de distancia, el dendrograma con los conglomerados finales en color y las variables de cada conglomerado final.

StatLab parte del enlace simple y de 1 − r, y su similitud divide entre la mayor distancia posible (2 para 1 − r, 1 para 1 − |r|), como el software de calidad habitual. Cuando dos uniones empatan, StatLab une primero el par de variables con el orden de columna más bajo; el software de calidad habitual no dice cómo rompe los empates, así que con correlaciones empatadas sus uniones pueden llegar en otro orden. StatLab trabaja con las columnas de los datos, no con una matriz de correlación: el ejemplo de abajo da las correlaciones que produjeron las 60 filas por hora del equipo.

## Ejemplo

Una línea de extrusión registra ocho señales cada hora. En 60 horas, sus correlaciones son:

| | Zona 1 | Zona 2 | T fundido | Velocidad | Carga | Producción | P dado | Edad malla |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Temp. zona 1 | 1 | 0.81 | 0.65 | −0.03 | −0.23 | 0.01 | 0.12 | −0.02 |
| Temp. zona 2 | 0.81 | 1 | 0.65 | −0.05 | −0.24 | 0.08 | 0.16 | −0.14 |
| Temp. de fundido | 0.65 | 0.65 | 1 | 0.15 | 0.02 | 0.21 | 0.05 | −0.11 |
| Velocidad del husillo | −0.03 | −0.05 | 0.15 | 1 | 0.84 | 0.86 | 0.35 | −0.17 |
| Carga del motor | −0.23 | −0.24 | 0.02 | 0.84 | 1 | 0.79 | 0.26 | −0.07 |
| Producción | 0.01 | 0.08 | 0.21 | 0.86 | 0.79 | 1 | 0.38 | −0.19 |
| Presión en el dado | 0.12 | 0.16 | 0.05 | 0.35 | 0.26 | 0.38 | 1 | −0.69 |
| Edad de la malla | −0.02 | −0.14 | −0.11 | −0.17 | −0.07 | −0.19 | −0.69 | 1 |

La "edad de la malla" son las horas desde que se cambió la malla del filtro de fundido; a medida que la malla se tapa, la presión en el dado baja, de ahí r = −0.69.

Con d = 1 − |r| y enlace promedio:

| Paso | Se unen | Distancia | Similitud |
| --- | --- | --- | --- |
| 1 | Velocidad del husillo + Producción | 0.140 | 86.0 |
| 2 | + Carga del motor | 0.185 | 81.5 |
| 3 | Temp. zona 1 + Temp. zona 2 | 0.190 | 81.0 |
| 4 | Presión en el dado + Edad de la malla | 0.310 | 69.0 |
| 5 | (Zona 1, Zona 2) + Temp. de fundido | 0.350 | 65.0 |
| 6 | (Velocidad, Carga, Producción) + (Presión, Edad de la malla) | 0.763 | 23.7 |
| 7 | todas | 0.892 | 10.8 |

Por ejemplo, en el paso 2 la distancia de la carga del motor al grupo (velocidad, producción) es el promedio de 1 − 0.84 y 1 − 0.79, es decir, 0.185.

```chart
{"type": "lines", "title": "Distancia de unión en cada paso del conglomerado de variables", "x": ["1", "2", "3", "4", "5", "6", "7"], "series": [{"name": "Distancia 1 − |r|", "y": [0.14, 0.185, 0.19, 0.31, 0.35, 0.763, 0.892]}], "xLabel": "Paso", "yLabel": "Distancia"}
```

La distancia salta de 0.35 a 0.763 después del paso 5, así que la respuesta natural son tres grupos:

- **Temperaturas:** zona 1, zona 2 y temperatura de fundido.
- **Accionamiento:** velocidad del husillo, carga del motor y producción.
- **Filtro:** presión en el dado y edad de la malla.

Para un tablero diario, el equipo conserva una señal por grupo: la temperatura de fundido (la más cercana al producto), la producción y la presión en el dado. Las otras cinco se siguen registrando para diagnosticar problemas.

Si el equipo hubiera usado d = 1 − r, la presión en el dado y la edad de la malla habrían quedado a 1.69 de distancia, el par más lejano de la tabla, y la edad de la malla se habría unido al final, sola: la fuerte relación inversa habría quedado oculta.

## Cómo interpretar los resultados

### En palabras sencillas

Las ocho señales forman tres grupos: las tres temperaturas; las señales del accionamiento, velocidad del husillo, carga del motor y producción; y las señales del filtro, presión en el dado y edad de la malla. La presión en el dado baja conforme la malla envejece, así que esas dos van en direcciones opuestas, pero van juntas porque cada una informa sobre la otra. Para un tablero diario el equipo vigila una señal por grupo, la temperatura de fusión, la producción y la presión en el dado, y guarda las demás para buscar fallas.

### Los detalles

- **Lee los grupos y luego el orden.** Las variables que se unen temprano son casi duplicados; los grupos que se unen tarde llevan información distinta.
- **Elige representantes con un motivo.** Escoge la variable más fácil de medir, la más cercana al requisito del cliente o la más confiable.
- **Revisa el signo dentro de cada grupo.** Un grupo formado con 1 − |r| puede tener variables de signo opuesto, como el grupo del filtro.
- **Confirma con el conocimiento del proceso.** Un grupo sin sentido físico suele reflejar un problema compartido de datos, como dos sensores registrados por el mismo canal defectuoso.
- **Cuidado con una variable forzada a entrar en un grupo.** El corte pone cada variable en algún grupo, así que una que no se mueve con ninguna otra igual cae en uno, y agrupar encuentra grupos incluso en datos que no los tienen. StatLab nombra cualquier variable cuya correlación promedio con el resto de su grupo (en valor absoluto, con 1 − |r|) es menor que 0.3, y no ofrece quitar ninguna cuando ningún grupo se mueve junto.

## Errores comunes

- **Mezclar datos de modos de operación distintos.** Un arranque y la operación estable en los mismos datos pueden crear correlaciones que solo existen entre modos.
- **Usar muy pocas filas.** Las correlaciones con 10 o 15 observaciones son ruidosas y el árbol puede cambiar con unos cuantos puntos más.
- **Eliminar variables solo por su correlación.** Dos sensores correlacionados pueden ser necesarios si uno sirve para verificar al otro.
- **Olvidar las relaciones no lineales.** La correlación mide asociación en línea recta; dos variables unidas por una curva pueden parecer no relacionadas.

## Preguntas frecuentes

### ¿En qué se diferencia el conglomerado de variables del PCA?

El PCA construye variables nuevas como combinaciones ponderadas de todas las originales. El conglomerado de variables conserva las variables originales y solo las agrupa, lo que es más fácil de explicar y de usar, pero no comprime los datos con tanta eficiencia.

### ¿Uso 1 − |r| o 1 − r?

Usa 1 − |r| cuando la pregunta es de redundancia: ¿una variable predice a otra? Usa 1 − r cuando te importa la dirección, por ejemplo para encontrar variables que suben juntas.

### ¿Qué enlace uso para variables?

El enlace promedio es una buena opción por omisión. El enlace simple puede encadenar variables que solo se relacionan de forma indirecta; el completo exige que cada par del grupo esté bien correlacionado.

### ¿Cuántas variables puedo agrupar?

Funcionan bien desde decenas hasta unos cientos. Con muchísimas variables, las correlaciones necesitan muchas filas para ser estables, y conviene leer el árbol grupo por grupo.
