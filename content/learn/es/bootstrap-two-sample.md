---
title: Bootstrap de 2 muestras: intervalo de confianza de una diferencia
description: Cómo el bootstrap de 2 muestras da un intervalo de confianza para la diferencia de medianas o medias entre dos grupos remuestreando cada grupo, con un ejemplo.
slug: bootstrap-de-2-muestras
category: hypothesis-tests
tools: stat.resampling.bootstrap-two
related: bootstrap-one-sample, randomization-test, two-sample-t-test, mann-whitney-test, confidence-intervals-explained
updated: 2026-12-02
---

El **bootstrap de 2 muestras** estima la incertidumbre de una diferencia entre dos grupos independientes, como la diferencia en el tiempo mediano de reparación entre dos cuadrillas o en la resistencia media entre dos proveedores, remuestreando cada grupo por separado. Repite la comparación en miles de conjuntos de datos remuestreados y usa el 95% central de las diferencias resultantes como **intervalo de percentiles** de 95%. No necesita datos normales ni una fórmula para el error estándar, así que sirve para medianas, percentiles y cocientes además de medias.

## En palabras sencillas

Dos grupos, como cambios de herramental con un método anterior y uno nuevo, difieren en tus datos, pero ¿qué tan seguro puedes estar del tamaño de la diferencia? El bootstrap de dos muestras vuelve a sacar cada grupo de sus propios valores, al azar y permitiendo repetidos, calcula otra vez la diferencia y repite esto miles de veces. El rango que contiene el 95% central de esas diferencias muestra qué tan grande podría ser la diferencia real, sin suponer ninguna forma en particular para los datos.

## Cuándo usarlo

- Quieres saber cuánto difieren dos grupos, no solo si difieren, y el estadístico es una mediana, un percentil o un cociente.
- Los datos están sesgados o tienen unos cuantos valores largos, como tiempos de cambio, tiempos de entrega o conteos de defectos, y el intervalo de la [t de 2 muestras](learn:two-sample-t-test) está en duda.
- Los grupos tienen dispersiones o tamaños distintos; el bootstrap remuestrea cada grupo por su cuenta y maneja las dos cosas.

Para probar si los grupos difieren en algo, la opción habitual es una [prueba de aleatorización](learn:randomization-test) o la [prueba de Mann-Whitney](learn:mann-whitney-test). Para un solo grupo, consulta el [bootstrap de 1 muestra](learn:bootstrap-one-sample).

## Cómo funciona

Con un grupo A (n_A valores), un grupo B (n_B valores) y un estadístico como la mediana:

1. Saca n_A valores del grupo A con reemplazo y, por separado, n_B valores del grupo B con reemplazo.
2. Calcula la diferencia del estadístico, θ̂*_B − θ̂*_A.
3. Repite B veces (10,000 es una elección común) y ordena las diferencias.

```formula
IC de 95% para θ_B − θ_A = [ percentil 2.5, percentil 97.5 ] de las B diferencias remuestreadas
```

Cada grupo se remuestrea solo de sí mismo, lo que conserva los tamaños de grupo y deja que cada grupo mantenga su propia forma y dispersión. Si el intervalo excluye el cero, la diferencia es significativa más o menos al nivel de 5%.

Como en todo método aleatorio, registra la **semilla** del generador de números aleatorios y el número de remuestras, para que otros puedan reproducir el resultado, y repite con otra semilla para ver cuánto se mueven los extremos del intervalo.

## Ejemplo

Una planta de estampado introduce un método de cambio rápido para los cambios de dado en una prensa. Para dimensionar la ganancia, el equipo compara los últimos 15 cambios de dado con el método anterior y los primeros 12 con el nuevo (minutos):

| Método | Tiempo de cambio (min) |
| --- | --- |
| Anterior | 32, 26, 39, 49, 63, 44, 35, 32, 55, 74, 46, 27, 30, 74, 45 |
| Nuevo | 17, 31, 21, 26, 27, 25, 39, 31, 26, 37, 43, 18 |

```chart
{"type": "boxplot", "title": "Tiempo de cambio de dado por método", "groups": [{"name": "Anterior", "values": [32, 26, 39, 49, 63, 44, 35, 32, 55, 74, 46, 27, 30, 74, 45]}, {"name": "Nuevo", "values": [17, 31, 21, 26, 27, 25, 39, 31, 26, 37, 43, 18]}], "yLabel": "Tiempo de cambio (min)"}
```

El método anterior tiene mediana de 44.0 y media de 44.7 minutos (desviación estándar 15.8); el nuevo, mediana de 26.5 y media de 28.4 minutos (desviación estándar 8.2). Los tiempos anteriores están sesgados por unos cuantos cambios largos. El equipo aplica bootstrap a la diferencia nuevo − anterior con B = 10,000, usando el generador por defecto de NumPy con semilla 2026 (`numpy.random.default_rng(2026)`).

```chart
{"type": "bar", "title": "Distribución bootstrap de la diferencia de medianas, nuevo − anterior", "categories": ["< −30", "−30 a −25", "−25 a −20", "−20 a −15", "−15 a −10", "−10 a −5", "−5 a 0", "0 a 5", "≥ 5"], "values": [61, 214, 773, 3825, 2391, 1987, 677, 60, 12], "yLabel": "Número de remuestras"}
```

| Diferencia, nuevo − anterior | Estimación | EE bootstrap | Intervalo de percentiles de 95% |
| --- | --- | --- | --- |
| Mediana | −17.5 min | 6.2 | −26.0 a −3.0 min |
| Media | −16.3 min | 4.5 | −25.4 a −7.7 min |

Solo 0.7% de las diferencias de medianas remuestreadas son cero o positivas. Las semillas 7 y 99 dan intervalos para la mediana de −25.5 a −1.0 y de −25.0 a −2.0 minutos; los intervalos para la media cambian menos de 0.2 minutos.

## Cómo interpretar los resultados

### En palabras sencillas

El método nuevo es más rápido: su cambio típico es cerca de 17.5 minutos más corto. En 95 de cada 100 comparaciones sacadas de nuevo, la diferencia cayó entre unos 3 y 26 minutos, así que la ganancia es real pero su tamaño es incierto. Para ir a lo seguro, planea la producción con el extremo bajo, unos 3 minutos. Estos fueron los primeros 12 cambios después de la capacitación, así que sigue midiendo para ver si la ganancia se mantiene.

### Los detalles

- **El método nuevo es más rápido.** El cambio típico es unos 17.5 minutos más corto, y el intervalo de 95%, de unos 3 a 26 minutos menos, excluye el cero.
- **El tamaño de la ganancia es incierto.** Con 12 y 15 cambios, los datos admiten desde una ganancia pequeña hasta una grande. Planear la capacidad con los 17.5 minutos completos es optimista; el extremo inferior del intervalo es la cifra conservadora.
- **El intervalo de la mediana se mueve más entre semillas.** Las medianas de muestras pequeñas solo toman unos pocos valores, así que la distribución bootstrap sale dispareja y el percentil 2.5 puede caer de cualquier lado de un hueco. El extremo superior va de −3.0 a −1.0 minutos según la semilla; la conclusión no cambia.
- **El intervalo de la media se parece al de Welch.** El intervalo de Welch de 95% para la diferencia de medias va de −26.1 a −6.5 minutos, parecido al −25.4 a −7.7 del bootstrap; con estos tamaños de muestra el método t funciona bien para medias.
- **Revisa que los grupos sean comparables.** Los cambios con el método nuevo son los primeros 12 después de la capacitación. Si los dados cambiados eran más fáciles, o el equipo se sabía observado, parte de la ganancia puede no durar; sigue registrando con una gráfica de corridas.
- **Lo que imprime StatLab.** Estadísticas › Remuestreo › Bootstrap de 2 muestras reporta la primera muestra menos la segunda. Con Anterior como primera muestra y Nuevo como segunda, la semilla 2026 da anterior − nuevo, la tabla de arriba con los signos cambiados: 17.5 minutos para las medianas, entre 3 y 26 minutos, y entre 7.7 y 25.4 minutos para las medias. Elige Nuevo como primera muestra para leer nuevo − anterior.

## Errores comunes

- **Juntar los dos grupos antes de remuestrear.** Eso construye la distribución bajo "no hay diferencia", que es una prueba de aleatorización, no un intervalo de confianza para la diferencia.
- **No reportar la semilla ni el número de remuestras.** Sin ellos el intervalo no se puede reproducir.
- **Ignorar el pareo.** Si las mismas unidades se miden en las dos condiciones, remuestrea los pares (o las diferencias), no los dos grupos por separado.
- **Esperar precisión de grupos diminutos.** Con cinco valores por grupo, el intervalo bootstrap es inestable y demasiado angosto.
- **Ver como problema una distribución de medianas dispareja.** Es normal en muestras pequeñas; mejor mira cuánto se mueve el intervalo con la semilla.

## Preguntas frecuentes

### ¿Qué diferencia hay entre el bootstrap de 2 muestras y una prueba de aleatorización?

El bootstrap remuestrea cada grupo de sí mismo para estimar qué tan grande es la diferencia, con un intervalo de confianza. La prueba de aleatorización revuelve las etiquetas de grupo para preguntar si una diferencia así de grande podría salir solo por azar, con un valor p.

### ¿Puedo aplicar bootstrap a un cociente, como tiempo nuevo / tiempo anterior?

Sí. Calcula el cociente de las medianas o medias en cada remuestra y toma los percentiles de los cocientes. El intervalo no tiene por qué ser simétrico.

### ¿Cuántas remuestras debo usar?

10,000 es un buen valor por defecto para intervalos de 95%. Revisa la estabilidad repitiendo con otra semilla; si los extremos se mueven más de lo aceptable, usa más remuestras.

### ¿El bootstrap funciona con grupos de distinto tamaño y dispersión?

Sí. Cada grupo se remuestrea de sí mismo a su propio tamaño, así que los tamaños y dispersiones desiguales se manejan sin supuestos adicionales.
