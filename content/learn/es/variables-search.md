---
title: Búsqueda de variables: aísla la causa dominante entre muchas
description: Cómo la búsqueda de variables reduce de 5 a 20 sospechosas a las pocas que importan, intercambiando niveles mejor y peor por mitades, con límites de decisión.
slug: busqueda-de-variables
category: dominant-cause
tools: stat.dominant-cause.variables-search
related: components-search, b-vs-c-test, factorial-design, screening-design, dominant-cause-search-explained, realistic-tolerance-parallelogram
updated: 2026-12-24
---

La **búsqueda de variables** es un experimento compacto que encuentra cuáles de una lista de variables sospechosas (por lo general de 5 a 20) causan la mayor parte de la variación de una salida. Cada sospechosa recibe un nivel "mejor" y uno "peor". Primero demuestras que correr todo en el nivel mejor y todo en el peor da resultados claramente distintos; luego intercambias grupos de sospechosas entre los dos ajustes, dividiendo la lista por mitades, hasta aislar las pocas variables que mueven la salida. Una corrida final de confirmación comprueba que explican toda la diferencia. El método se describe en *World Class Quality* de Keki y Adi Bhote (2.ª ed., 2000).

## En palabras sencillas

Cuando una lista de 5 a 20 sospechosos podría estar causando un problema, probarlos uno por uno es lento. La búsqueda de variables le da a cada sospechoso un ajuste mejor y uno peor, primero muestra que todo en mejor y todo en peor dan resultados claramente distintos, y luego intercambia los sospechosos por grupos, partiendo la lista a la mitad cada vez, como encontrar un foco fundido en una serie de luces probando la mitad de la serie, luego la mitad de esa mitad. Una revisión final confirma que los pocos encontrados explican toda la diferencia.

## Cuándo usarla

- Las herramientas anteriores para generar pistas, como una [gráfica multi-vari](learn:multi-vari-chart) o las [comparaciones pareadas](learn:paired-comparisons), dejaron una lista de sospechosas demasiado larga para probarlas una por una.
- Cada sospechosa se puede fijar a propósito en dos niveles, y puedes decir cuál nivel probablemente es mejor.
- La salida se puede medir en una escala continua.
- Esperas que una o dos variables dominen. Si muchas variables aportan un poco cada una, un [diseño de cribado](learn:screening-design) o un [diseño factorial](learn:factorial-design) encajan mejor.

## Cómo funciona

**Etapa 1: todo mejor contra todo peor.** Corre el proceso tres veces con todas las sospechosas en su nivel mejor y tres veces con todas en su nivel peor, en orden aleatorio. Deben cumplirse dos condiciones: los tres resultados de todo mejor superan a los tres de todo peor, y la distancia D entre las dos medianas es grande comparada con d, el promedio de los dos rangos. Bhote pide un D/d de al menos 1.25. Si la etapa 1 falla, a la lista le falta la causa o los niveles están mal; revísalos antes de seguir.

**Límites de decisión.** Como en la [búsqueda de componentes](learn:components-search), estima el ruido de corrida a corrida como d / 1.81 (la constante d₂* para el promedio de dos rangos de tres) y fija una banda del 95% alrededor de cada mediana, con t = 2.776 con 2(3 − 1) = 4 grados de libertad:

```formula
Límites de decisión = mediana ± 2.776 × d / 1.81
```

**Etapa 2: intercambia por mitades.** Divide las sospechosas en dos grupos. Para un grupo, haz dos corridas: ese grupo en el peor nivel con todas las demás en el mejor, y ese grupo en el mejor con todas las demás en el peor. Lee el par contra los límites de decisión:

- **Las dos corridas se quedan dentro de los límites** de sus medianas de partida: nada en el grupo importa. Descarta todo el grupo de una vez.
- **Las dos corridas salen de los límites, acercándose en parte entre sí:** el grupo contiene algo importante. Divídelo otra vez.
- **Las dos corridas cambian de lugar por completo:** el grupo contiene toda la causa. Divídelo para hallar cuál miembro es.

Sigue dividiendo hasta que cada variable importante quede sola.

**Etapa 3: corrida de confirmación.** Fija las variables importantes en el nivel mejor y todas las demás en el peor, y luego al revés. Los resultados deben coincidir con las medianas de todo mejor y todo peor, lo que confirma que nada más importa.

**Etapa 4: análisis factorial.** Las corridas ya hechas contienen todas las combinaciones de niveles de las variables importantes, así que puedes estimar sus efectos principales y su interacción como en un [diseño factorial](learn:factorial-design) 2².

## Cómo hacerlo en StatLab

1. Pon las corridas en cuatro columnas, una fila cada una: la **etapa** (1 para todo mejor y todo marginal, 2 para un intercambio, 3 para la corrida de confirmación), los **ajustes intercambiados** (vacía en la etapa 1; los nombres de un grupo separados por comas o +), y los dos resultados: el de los **ajustes mejores** (en un intercambio, los ajustes intercambiados en su nivel marginal y los demás en el mejor) y el de los **ajustes marginales** (los ajustes intercambiados en su nivel mejor y los demás en el marginal). StatLab llama *marginal* al nivel peor.
2. Elige **Estadísticas › Herramientas de causa dominante › Búsqueda de variables…** y escoge las cuatro columnas.
3. Presiona **Aceptar**. StatLab revisa la etapa 1, fija los límites de decisión, da su veredicto a cada intercambio y a cada ajuste el suyo (importante, causa dominante, descartado con un grupo que quedó dentro, o sin resolver cuando solo se intercambió en grupos que movieron) y grafica cada resultado contra ambas bandas. Con dos a cuatro ajustes importantes lee cada corrida como un factorial de ellos, con el efecto de cada uno, sus interacciones y sus pruebas; con más de cuatro, o una combinación que ninguna corrida cubre, dice qué corridas faltan.

## Ejemplo

Una planta de dispositivos médicos sella bolsas estériles. La resistencia del sello (N por 15 mm, más es mejor) varía, y algunos lotes no cumplen el mínimo. El equipo enlista ocho sospechosas, cada una con un nivel mejor y uno peor: A temperatura de mordazas, B tiempo de sellado, C presión de sellado, D lote de película, E paralelismo de mordazas (con calzas o como se encontró), F barra de enfriamiento (encendida o apagada), G velocidad de la línea, H hule de la barra selladora (nuevo o gastado).

**Etapa 1.** Todo mejor: 18.2, 17.8, 18.4 (mediana 18.2, rango 0.6). Todo peor: 9.6, 10.3, 10.0 (mediana 10.0, rango 0.7). D = 8.2, d = 0.65, D/d = 12.6. Los límites de decisión son ± 2.776 × 0.65 / 1.81 = ± 1.0: de 17.2 a 19.2 alrededor de la mediana de todo mejor y de 9.0 a 11.0 alrededor de la de todo peor.

**Etapas 2 y 3.**

| Grupo intercambiado | Grupo en peor, demás en mejor | Grupo en mejor, demás en peor | Veredicto |
| --- | --- | --- | --- |
| A B C D | 15.6 | 12.0 | Algo importante |
| E F G H | 12.1 | 15.5 | Algo importante |
| A B | 18.0 | 10.2 | No importante |
| C D | 15.5 | 12.1 | Algo importante |
| C | 15.7 | 11.9 | Importante; D descartada |
| E F | 12.0 | 15.4 | Algo importante |
| E | 11.9 | 15.7 | Importante; F descartada |
| Confirmación: todas menos C y E | 18.0 | 10.1 | C y E lo explican todo |

```chart
{"type": "lines", "title": "Búsqueda de variables en la resistencia del sello de bolsas", "x": ["Ninguno (etapa 1)", "A B C D", "E F G H", "A B", "C D", "C", "E F", "E", "Todas menos C, E"], "series": [{"name": "Grupo en peor, demás en mejor", "y": [18.2, 15.6, 12.1, 18.0, 15.5, 15.7, 12.0, 11.9, 18.0]}, {"name": "Grupo en mejor, demás en peor", "y": [10.0, 12.0, 15.5, 10.2, 12.1, 11.9, 15.4, 15.7, 10.1]}], "xLabel": "Grupo intercambiado", "yLabel": "Resistencia del sello (N/15 mm)"}
```

Toda la búsqueda tomó 20 corridas. Un factorial completo con ocho variables a dos niveles tomaría 256. En StatLab la corrida de confirmación es una fila de la etapa 3 que nombra los ajustes que intercambia, `C + E`, con 10.1 del lado mejor (C y E en marginal, los demás en mejor) y 18.0 del lado marginal.

**Etapa 4.** Las corridas dan cuatro combinaciones de C y E: ambas en mejor 18.08 (cinco corridas: la etapa 1 y los intercambios de los grupos descartados), ambas en peor 10.04 (cinco corridas), C en peor con E en mejor 15.57 (seis corridas) y C en mejor con E en peor 12.0 (seis corridas). El paralelismo de mordazas (E) tiene un efecto de 5.80 N/15 mm, la presión de sellado (C) de 2.24, y su interacción de 0.28 (p = 0.147), que queda dentro del ruido.

## Cómo interpretar los resultados

### En palabras sencillas

Todo en mejor dio sellos fuertes alrededor de 18.2 y todo en peor sellos débiles alrededor de 10.0, mucho más separados que la dispersión entre repeticiones, así que la búsqueda pudo empezar. Intercambiar grupos descartó seis sospechosos y dejó dos: el paralelismo de las mordazas, que por sí solo explica cerca de 70% de la diferencia, y la presión de sellado, una segunda causa más pequeña; no dependen una de la otra. La revisión final confirmó que estas dos lo explican todo. Tomó 20 corridas donde un experimento completo con ocho sospechosos tomaría 256. Calza y revisa las mordazas como mantenimiento rutinario, fija una tolerancia de trabajo para la separación de las mordazas y confirma en lotes de producción.

### Los detalles

- **El paralelismo de mordazas es la causa dominante.** Su efecto (5.80) es cerca del 70% de la distancia entre todo mejor y todo peor. Las mordazas disparejas dejan una zona débil a lo ancho del sello.
- **La presión de sellado es una segunda causa, menor.** Su efecto (2.24) es real pero secundario: más presión compensa en parte las mordazas disparejas.
- **Seis sospechosas quedan descartadas.** La temperatura, el tiempo de sellado, el lote de película, la barra de enfriamiento, la velocidad de la línea y el estado del hule pueden quedarse en sus niveles más convenientes, dentro de lo razonable.
- **Siguientes pasos.** Calza y revisa las mordazas como tarea de mantenimiento, y luego fija una tolerancia de trabajo para la separación de mordazas con un [paralelogramo de tolerancia realista](learn:realistic-tolerance-parallelogram). Confirma la mejora en lotes de producción con una [prueba B vs C](learn:b-vs-c-test).

## Errores comunes

- **Adivinar mal los niveles mejor y peor.** Si el nivel "mejor" de una sospechosa en realidad es peor, su intercambio mueve la salida al revés. Eso también informa, pero revisa los niveles con los expertos del proceso primero.
- **Niveles demasiado cercanos.** Si los dos niveles casi no difieren, una variable importante puede parecer sin importancia. Usa los extremos del rango normal de operación, o un poco más allá.
- **Saltarse la corrida de confirmación.** Dividir por mitades descarta grupos por deducción. La corrida de confirmación es lo que demuestra que las variables restantes cargan todo el efecto.
- **No aleatorizar la etapa 1.** Correr primero los tres resultados de todo mejor y después los tres de todo peor deja que una tendencia en el tiempo finja la diferencia.

## Preguntas frecuentes

### ¿En qué se distingue la búsqueda de variables de un diseño factorial fraccionado?

Las dos prueban muchas variables en pocas corridas. Un factorial fraccionado corre un plan fijo y estima todos los efectos principales, con cierta confusión de interacciones. La búsqueda de variables es secuencial: cada resultado decide la siguiente corrida, así que gasta corridas solo donde está el efecto. Funciona mejor cuando una o dos variables dominan.

### ¿Cuántas sospechosas puede manejar la búsqueda de variables?

Por lo general de 5 a 20. Al dividir por mitades, cada vez que la lista se duplica solo se agrega más o menos un par de corridas por cada variable importante, así que las listas largas son prácticas.

### ¿Y si falla la etapa 1?

O la causa real no está en la lista, o los niveles mejor y peor no están lo bastante separados. Regresa a las herramientas para generar pistas, agrega sospechosas o amplía los niveles.
