---
title: Capacidad automatizada: deja que los datos elijan el modelo
description: Cómo un análisis de capacidad automatizado compara modelos normales, no normales y transformados, elige uno por ajuste y dónde sigue importando tu criterio.
slug: capacidad-automatizada
category: capability
tools: stat.quality.capability.automated
related: individual-distribution-identification, capability-analysis-nonnormal, box-cox-transformation, johnson-transformation, capability-analysis-normal
updated: 2026-12-27
---

Un **análisis de capacidad automatizado** hace por ti el paso de elegir el modelo en un estudio de capacidad. Ajusta a tus datos la distribución normal, otras diez distribuciones y las transformaciones de Box-Cox y de Johnson, usa la primera que ajusta en un orden declarado y reporta con ella Ppk y las PPM esperadas fuera de especificación. Cuando nada ajusta, recurre a los percentiles de los propios datos. Ahorra tiempo, pero no sustituye una mirada a los datos y a lo que dicen las demás candidatas sobre la cola.

## En palabras sencillas

Antes de que un análisis de capacidad diga qué tan bien caben las piezas dentro de la especificación, necesita una curva que siga la forma de los datos, y elegirla a mano lleva tiempo. La versión automática prueba las curvas una tras otra en un orden fijo, primero la conocida en forma de campana, con la mayoría de los valores cerca del centro y pocos lejos, y se detiene en la primera que sigue los datos lo bastante bien. Luego reporta el resultado con esa curva y muestra lo que habría dicho cada una de las demás. Ahorra tiempo, pero aun así conviene mirar los datos y cuánto discrepan las curvas sobre los valores grandes poco comunes.

## Cuándo usarlo

- Haces muchos estudios de capacidad de características cuya forma no conoces de antemano, por ejemplo durante una aprobación de partes de producción con decenas de dimensiones.
- Los datos pueden ser o no normales, y quieres una regla consistente y documentada para elegir el modelo en lugar de decidir caso por caso.
- Quieres ver en una sola tabla cuánto depende la estimación de capacidad del modelo.
- Para una sola característica importante, es un buen primer paso; complétalo con la [identificación de distribución individual](learn:individual-distribution-identification) y las gráficas de probabilidad.

## Cómo funciona

1. **Revisa la estabilidad.** Los valores van a una gráfica de control en orden de tiempo: una [gráfica I-MR](learn:i-mr-chart) para valores individuales, una Xbar-R o Xbar-S para subgrupos. Los puntos fuera de los límites, o nueve seguidos del mismo lado del centro, se reportan antes que nada, porque ningún modelo ajusta un proceso que no deja de moverse. Cuando se elige un modelo sesgado, los valores individuales se grafican como sus puntuaciones normales, para que una cola larga por sí sola no dé alarmas. Una gráfica también da falsas alarmas propias: unos dos de cada tres procesos estables de 100 valores hacen saltar al menos una. Por eso StatLab lista todas las señales, pero solo llama inestable al proceso cuando hay más de las que daría uno estable, o cuando un punto queda a más de 4.5 desviaciones estándar del centro.
2. **Ajusta las candidatas.** Las distribuciones por máxima verosimilitud, Box-Cox con λ redondeada al 0.5 más cercano y Johnson con la familia elegida a partir de los datos.
3. **Prueba cada ajuste.** El estadístico de Anderson-Darling mide qué tan lejos quedan los datos del modelo, y su valor p dice con qué frecuencia unos datos que de verdad siguen el modelo quedarían así de lejos. Para una transformación, se prueba la normalidad de los valores transformados.
4. **Elige.** StatLab recorre esta lista y usa el primer modelo cuyo valor p es mayor que α, 0.05 de forma predeterminada: normal, Weibull, lognormal, valor extremo mínimo, valor extremo máximo, gamma, logística, loglogística, exponencial, Weibull de 3 parámetros, exponencial de 2 parámetros, Box-Cox, Johnson. Si ninguno pasa, usa el [método no paramétrico](learn:capability-analysis-nonparametric).
   Una excepción evita que un instrumento grueso descarte un buen modelo. Los valores registrados en pasos, como 0.01 mm, se repiten, y con muchas piezas esos empates bastan para que falle cualquier curva suave. Por eso, cuando la distribución normal falla, StatLab busca el paso en que están registrados los valores y prueba una normal redondeada a los mismos pasos, contra 999 muestras sacadas de ella. Si pasa, se usa la normal, y el resultado lo dice.
5. **Reporta la capacidad** con el modelo elegido: Ppk a partir de sus percentiles, las PPM esperadas más allá de cada límite y, al lado, los mismos dos números de cada una de las demás candidatas.

El orden va de lo más simple y conocido a lo más flexible. Las distribuciones van antes que las transformaciones porque sus resultados quedan en las unidades que mediste, y Johnson va al final porque sus cuatro constantes pueden seguir casi cualquier forma, incluidos los accidentes de tu muestra.

## Cómo hacerlo en StatLab

1. Pon los valores en una columna, en el orden en que se hicieron las piezas.
2. Elige **Estadísticas › Herramientas de calidad › Análisis de capacidad › Automatizada…** y la columna. Si las piezas se midieron en subgrupos, da el tamaño del subgrupo o la columna que los marca; si no, deja el tamaño en 1.
3. Escribe el límite inferior de especificación, el superior o los dos. Deja vacío el límite que no exista; no escribas 0 para un límite natural que ninguna pieza puede cruzar.
4. Deja **α para elegir el método** en 0.05, salvo que tu procedimiento diga otra cosa.
5. StatLab da la tabla de métodos con la razón por la que se usó o se pasó por alto cada uno, la gráfica de control, el resultado completo de capacidad del método elegido y su gráfica de probabilidad.

## Ejemplo

Una prensa troquela los agujeros de montaje de unos soportes. La altura de la rebaba no debe pasar de 60 µm (LES = 60, límite natural inferior 0). Estos son 30 soportes, en µm:

39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5, 16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8, 23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1

```chart
{"type": "histogram", "title": "Altura de rebaba de los agujeros troquelados", "values": [39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5, 16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8, 23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1], "usl": 60, "xLabel": "Altura de rebaba (µm)"}
```

La media es 18.38 µm y la desviación estándar 11.26 µm. La tabla de métodos de StatLab, en el orden en que los prueba:

| Método | A² | P | Ppk | PPM esperadas por encima de 60 µm |
| --- | --- | --- | --- | --- |
| Normal | 0.803 | 0.033 | 1.23 | 109 |
| **Weibull (forma 1.74, escala 20.69)** | 0.283 | > 0.25 | **0.97** | **1,699** |
| Lognormal | 0.378 | 0.386 | 0.44 | 21,096 |
| Valor extremo mínimo | 1.598 | < 0.01 | 1.47 | 0 |
| Valor extremo máximo | 0.289 | > 0.25 | 0.82 | 4,122 |
| Gamma (forma 2.59, escala 7.09) | 0.238 | > 0.25 | 0.79 | 5,343 |
| Logística | 0.648 | 0.054 | 1.04 | 1,061 |
| Loglogística | 0.310 | > 0.25 | 0.24 | 30,306 |
| Exponencial | 2.147 | 0.006 | 0.43 | 38,197 |
| Weibull de 3 parámetros | 0.266 | > 0.5 | 0.83 | 4,746 |
| Exponencial de 2 parámetros | 1.093 | 0.059 | 0.49 | 27,330 |
| Box-Cox, λ = 0.5 | 0.275 | 0.637 | 0.93 | 2,714 |
| Johnson SB | 0.228 | 0.794 | 0.85 | 5,383 |

**Elección:** la distribución normal no pasa (p = 0.033). La siguiente en el orden, la Weibull, sí pasa, así que es la que se usa, y la búsqueda termina ahí. Su resultado: Ppk = (60 − 16.76)/(61.23 − 16.76) = 0.97, con unas 1,700 PPM de soportes por encima de 60 µm.

## Cómo interpretar los resultados

### En palabras sencillas

La curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él) habría dicho que unos 109 soportes por millón pasan del límite, pero no sigue las alturas de rebaba, que tienen una cola larga a la derecha. La primera curva que sí las sigue dice unos 1,700 por millón, unas 16 veces más. Las demás curvas que las siguen dicen desde unos 1,100 hasta 30,000. La cifra exacta es incierta porque las curvas discrepan más allá de la rebaba más alta medida, pero todas coinciden en que la prensa no mantiene sus soportes dentro de la especificación con suficiente margen. Revisa cómo crece la rebaba con el desgaste del punzón.

### Los detalles

- **El modelo normal favorecía al proceso.** Con Ppk 1.23 y 109 PPM parece casi capaz. No pasa la prueba de ajuste, y todos los modelos que la pasan dan un Ppk menor.
- **La conclusión es sólida; los decimales, no.** Los diez modelos que pasan dan Ppk de 0.24 a 1.04 y PPM de unas 1,100 a 30,300. Todos dicen que el proceso no es capaz a 1.33. Ese es el hallazgo; 0.97 es una estimación entre varias, y no la más prudente.
- **Los modelos discrepan en la cola.** Siguen los 30 valores más o menos igual de bien y difieren más allá de la observación más grande (44.5 µm), donde está el límite. Más datos, o un argumento físico a favor de una familia, acotan la elección.
- **El valor p más alto no decidió.** La curva de Johnson y la Weibull de 3 parámetros siguen estos 30 valores un poco más de cerca. Con 30 valores esas diferencias son sobre todo azar, así que la regla no ordena por ellas.
- **Siguiente paso.** La altura de rebaba crece con el desgaste del punzón y el juego de la matriz. Grafícala contra los golpes desde el último afilado antes de cambiar el modelo o el límite.

## Errores comunes

- **Tomar el modelo elegido como demostrado.** "El primero que ajusta" quiere decir que los datos no hablan en su contra, no que sea el correcto. Mira la gráfica de probabilidad del modelo elegido.
- **Dejar que las transformaciones ganen con demasiada facilidad.** Box-Cox y Johnson se ajustan para que los datos parezcan normales, así que sus valores p de normalidad son optimistas comparados con los de una distribución fija.
- **Usarlo con datos inestables.** Ningún modelo ajusta un proceso que cambió a la mitad. Revisa primero una [gráfica de control](learn:i-mr-chart).
- **Esconder la tabla de comparación.** Un reporte que solo muestra el modelo elegido oculta qué tan sensible es la respuesta. Incluye la tabla, aunque sea en un anexo.

## Preguntas frecuentes

### ¿Por qué preferir la normal cuando ajusta?

Porque el modelo normal es el más conocido, tiene los estimadores mejor entendidos y coincide con la forma en que la mayoría de los clientes espera ver reportada la capacidad. Si ajusta, se gana poco con un modelo más complejo.

### ¿Por qué no elegir simplemente el modelo con el valor p más alto?

Un valor p más alto solo significa menos evidencia contra el modelo. Entre varios modelos que ajustan, las diferencias pequeñas de p son ruido, y el modelo más flexible gana casi siempre solo por ser flexible. Un orden fijo, decidido antes de ver los datos, da a todos la misma respuesta. Cuando la física señale una familia, úsala: elígela por su nombre en el [análisis de capacidad no normal](learn:capability-analysis-nonnormal).

### ¿El método de percentiles es distinto del método Z?

Sí, un poco. El Ppk que se muestra aquí usa la mediana y el percentil 99.865 de la distribución ajustada; el método Z convierte en cambio las PPM esperadas en un Ppk. Para el ajuste Weibull, el método de percentiles da (60 − 16.76)/(61.23 − 16.76) = 0.97 y el método Z 0.98. Para Box-Cox y Johnson los dos coinciden, siempre que los dos límites queden donde la curva alcanza; más allá del extremo de una curva de Johnson acotada, StatLab toma el método de percentiles y el método Z no tiene valor que dar. Consulta el [análisis de capacidad no normal](learn:capability-analysis-nonnormal).

### ¿Cuántos datos necesito para que la elección automática sea confiable?

Treinta valores descartan los modelos claramente equivocados, como aquí. Distinguir modelos parecidos en la cola requiere 100 o más.

### ¿En qué difiere StatLab del software de calidad habitual?

Prueba los mismos métodos en el mismo orden, así que por lo general eligen igual. Difieren cuatro detalles. StatLab juzga una normal registrada en pasos gruesos como datos redondeados, donde la prueba habitual la rechaza por sus empates. StatLab muestra la capacidad que daría cada método, no solo la del elegido. Grafica los valores individuales como puntuaciones normales cuando elige un modelo sesgado. Y deja fuera la lognormal, la gamma y la loglogística de 3 parámetros, porque su ajuste no tiene un valor p publicado que la regla pueda usar; la [identificación de distribución individual](learn:individual-distribution-identification) sí las ajusta.
