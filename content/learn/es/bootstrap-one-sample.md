---
title: Bootstrap de 1 muestra: intervalos de confianza por remuestreo
description: Cómo el bootstrap de 1 muestra construye un intervalo de confianza para una mediana, una media u otro estadístico remuestreando tus datos, con un ejemplo.
slug: bootstrap-de-1-muestra
category: hypothesis-tests
tools: stat.resampling.bootstrap-one
related: bootstrap-two-sample, randomization-test, one-sample-t-test, sign-test, confidence-intervals-explained
updated: 2026-12-02
---

El **bootstrap de 1 muestra** estima cuánto variaría un estadístico de muestra a muestra remuestreando la única muestra que tienes. Saca muchas muestras nuevas del mismo tamaño de tus datos, con reemplazo, calcula el estadístico en cada una y usa la dispersión de esos resultados como su distribución muestral. El **intervalo de percentiles** toma el 95% central de los valores remuestreados como intervalo de confianza de 95%. Sirve para estadísticos que no tienen una fórmula sencilla, como una mediana, un percentil o una media recortada, y no supone una distribución normal.

## En palabras sencillas

Tienes una muestra, digamos 20 tiempos de reparación, y quieres saber qué tan distinto pudo salir su resultado. El bootstrap responde reutilizando lo que tienes: saca una muestra nueva de 20 de tus propios valores, al azar y permitiendo repetidos, vuelve a calcular el resultado y hace esto miles de veces. La dispersión de esas miles de respuestas muestra qué tan incierto es tu resultado, sin suponer que los datos siguen alguna forma en particular.

## Cuándo usarlo

- Quieres un intervalo de confianza para una mediana, un percentil, un cociente u otro estadístico sin fórmula estándar.
- Los datos están sesgados, como tiempos de reparación, tiempos de ciclo o conteos de partículas, y dudas de un intervalo basado en la normal.
- Quieres revisar un intervalo por fórmula: si el bootstrap y la fórmula coinciden, puedes reportar cualquiera.

Para una media de datos más o menos normales, el intervalo de la [t de 1 muestra](learn:one-sample-t-test) es más simple y exacto. Para una mediana, la [prueba de los signos de 1 muestra](learn:sign-test) da un intervalo exacto a partir de estadísticos de orden. Para comparar dos grupos, usa el [bootstrap de 2 muestras](learn:bootstrap-two-sample).

## Cómo funciona

Con una muestra x₁, …, xₙ y un estadístico θ̂ (por ejemplo, la mediana):

1. Saca n valores de la muestra al azar con reemplazo. Algunos valores aparecen dos veces o más y otros ninguna.
2. Calcula el estadístico en esa remuestra, θ̂*.
3. Repite B veces; B = 10,000 es una elección común.
4. Ordena los B valores. Los percentiles 2.5 y 97.5 forman el **intervalo de percentiles** de 95%:

```formula
IC de 95% = [ θ̂*(2.5%), θ̂*(97.5%) ]     EE bootstrap = DE de los B valores de θ̂*
```

El remuestreo es aleatorio, así que el resultado depende un poco de los números aleatorios. Fijar y reportar la **semilla** del generador de números aleatorios hace que el resultado se pueda reproducir; repetir la corrida con otras semillas muestra cuánto se mueve el intervalo.

El bootstrap supone que la muestra representa al proceso: observaciones independientes, tomadas como lo requiere la afirmación. No puede agregar información. Con muestras muy pequeñas (menos de unas 15) o con estadísticos que dependen de los extremos, como el máximo, los intervalos de percentiles pueden salir demasiado angostos.

## Ejemplo

Una línea de empaque registra cuánto dura cada paro no planeado. El equipo de mantenimiento quiere un tiempo típico de reparación para su planeación, con un intervalo de confianza. Los últimos 20 paros (minutos), en orden:

| | | | | | | | | | |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 8 | 11 | 38 | 19 | 4 | 12 | 8 | 13 | 4 | 14 |
| 14 | 36 | 15 | 17 | 4 | 58 | 3 | 26 | 10 | 6 |

```chart
{"type": "histogram", "title": "Duración de 20 paros no planeados", "values": [8, 11, 38, 19, 4, 12, 8, 13, 4, 14, 14, 36, 15, 17, 4, 58, 3, 26, 10, 6], "xLabel": "Duración del paro (min)"}
```

Los datos tienen sesgo a la derecha: mediana de 12.5 minutos, media de 16.0 minutos, desviación estándar de 13.9 minutos, con un paro de 58 minutos. El equipo aplica bootstrap a la mediana con B = 10,000 remuestras, usando el generador por defecto de NumPy con semilla 2026 (`numpy.random.default_rng(2026)`).

```chart
{"type": "bar", "title": "Distribución bootstrap de la mediana, 10,000 remuestras", "categories": ["4–6", "6–8", "8–10", "10–12", "12–14", "14–16", "16–18", "18–20", "20+"], "values": [15, 106, 983, 2606, 3777, 2165, 256, 66, 26], "yLabel": "Número de remuestras"}
```

| Estadístico | Estimación | EE bootstrap | Intervalo de percentiles de 95% |
| --- | --- | --- | --- |
| Mediana | 12.5 min | 2.12 | 8.0 a 16.0 min |
| Media | 16.0 min | 3.03 | 10.7 a 22.5 min |

Repetir la corrida con las semillas 7 y 99 da el mismo intervalo para la mediana, de 8.0 a 16.0 minutos, e intervalos para la media que solo difieren en el primer decimal (10.7 a 22.5 y 10.7 a 22.6).

## Cómo interpretar los resultados

### En palabras sencillas

El tiempo de paro del medio probablemente está entre 8 y 16 minutos: en 95 de cada 100 de las 10,000 muestras sacadas de nuevo, la mediana, el tiempo de paro del medio, cayó en ese rango. Planea con eso un paro ordinario. El paro promedio es más largo, 16.0 minutos, porque unos cuantos paros largos, como uno de 58 minutos, lo jalan hacia arriba; su rango, de cerca de 10.7 a 22.5 minutos, llega más lejos hacia arriba que hacia abajo por la misma razón. Usa el promedio para el tiempo muerto total por turno y el tiempo del medio para un paro típico.

### Los detalles

- **Un paro típico dura entre 8 y 16 minutos.** Es el intervalo de 95% para la mediana, la cifra con la que el equipo debe planear un paro ordinario.
- **La media responde otra pregunta.** La media, 16.0 minutos, sube por los paros largos. Importa para el tiempo muerto total por turno; la mediana importa para un paro típico.
- **El intervalo no es simétrico.** Para la media llega unos 6.5 minutos arriba de la estimación y 5.3 abajo, porque una remuestra que toma varias veces el paro de 58 minutos jala la media hacia arriba. El intervalo t, de 9.5 a 22.5 minutos, es simétrico por construcción.
- **El bootstrap coincide con el método exacto.** El intervalo por estadísticos de orden para la mediana, del 6.º al 15.º valor ordenado, va de 8 a 17 minutos con 95.9% de confianza, cerca del resultado bootstrap.
- **La gráfica de barras sale dispareja** porque la mediana de 20 valores solo puede tomar unos pocos valores distintos. Es normal en medianas de muestras pequeñas.
- **Lo que imprime StatLab.** Estadísticas › Remuestreo › Bootstrap de 1 muestra toma las mismas remuestras que `numpy.random.default_rng(2026)`, así que con la semilla 2026 da los intervalos de arriba: de 8 a 16 minutos para la mediana (EE bootstrap 2.12) y de 10.65 a 22.45 minutos para la media. Su intervalo percentil toma los estadísticos remuestreados, ordenados, en las posiciones B·α/2 y B(1 − α/2), interpolando entre vecinos, y su histograma marca el estadístico observado y los extremos del intervalo.

## Errores comunes

- **No reportar la semilla ni B.** Sin ellos, nadie puede reproducir el intervalo.
- **Tratar el bootstrap como cura para muestras pequeñas.** Solo reutiliza los datos que tienes. Diez valores dan un intervalo burdo por más remuestras que saques.
- **Remuestrear datos dependientes como si fueran independientes.** Lecturas consecutivas de un proceso que deriva no son independientes; remuestrearlas una por una subestima la incertidumbre.
- **Aplicar bootstrap al máximo o al mínimo.** El bootstrap funciona mal con estadísticos fijados por un solo valor extremo.
- **Usar muy pocas remuestras.** Con B = 1,000, cada extremo de un intervalo de 95% se apoya en unos 25 valores; 10,000 es un valor por defecto más seguro.

## Preguntas frecuentes

### ¿Cuántas remuestras bootstrap necesito?

Para un error estándar, 1,000 suelen bastar. Para los extremos de un intervalo de percentiles de 95%, usa 10,000 o más y revisa que otra semilla dé casi el mismo intervalo.

### ¿Por qué el bootstrap remuestrea con reemplazo?

Muestrear con reemplazo imita sacar unidades nuevas del proceso, usando la muestra en su lugar. Sin reemplazo, cada remuestra sería la muestra original en otro orden.

### ¿Qué es el intervalo de percentiles y hay mejores?

Toma directamente los percentiles de la distribución bootstrap. Refinamientos como el intervalo corregido por sesgo y acelerado (BCa), descrito por Efron y Tibshirani en An Introduction to the Bootstrap, ajustan por sesgo y asimetría y son más precisos en muestras pequeñas.

### ¿Puedo usar el bootstrap para una prueba de hipótesis?

Sí, de forma indirecta: si el intervalo de 95% excluye un valor, una prueba de ese valor rechazaría más o menos al nivel de 5%. Para comparar grupos, una [prueba de aleatorización](learn:randomization-test) suele ser la opción más limpia.
