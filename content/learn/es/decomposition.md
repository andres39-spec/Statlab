---
title: Descomposición de series de tiempo: tendencia y estacionalidad
description: Cómo la descomposición clásica separa una serie estacional en tendencia, estacionalidad y parte irregular, aditiva o multiplicativa, y cómo pronosticar.
slug: descomposicion-de-series-de-tiempo
category: time-series
tools: stat.time-series.decomposition
related: trend-analysis, winters-method, autocorrelation, time-series-plot
updated: 2026-12-24
---

La **descomposición** separa una serie de tiempo en una tendencia, un patrón estacional que se repite cada periodo (cada 12 meses, cada 4 trimestres, cada 7 días) y una parte irregular que sobra. Responde preguntas como "¿cuánto más alto es el cuarto trimestre que el promedio?" y "¿la demanda de verdad crece si quitamos la temporada?". Al juntar de nuevo la tendencia y los índices estacionales se obtiene un pronóstico.

## En palabras sencillas

Muchas cifras de ventas o de producción mezclan tres cosas: una tendencia lenta hacia arriba o hacia abajo, un patrón que se repite cada año o cada semana, y ruido sobrante. La descomposición las separa, como distinguir la marea de las olas. Con la temporada aparte, puedes ver si la demanda de verdad está creciendo y cuánto más cargado está un trimestre que el promedio. Volver a juntar la tendencia y la temporada da un pronóstico.

## Cuándo usarla

- Una [gráfica de series de tiempo](learn:time-series-plot) muestra un patrón que se repite con un periodo conocido, además de una tendencia.
- Quieres índices estacionales para planear personal, inventario o ventanas de mantenimiento.
- Quieres una serie desestacionalizada para ver si el crecimiento es real o solo una temporada alta.
- Necesitas un pronóstico sencillo y fácil de explicar para una serie estacional.

Si la serie no tiene estaciones, basta con el [análisis de tendencia](learn:trend-analysis). Si la tendencia o el patrón estacional cambian con el tiempo, el [método de Winters](learn:winters-method) se adapta mejor, porque los actualiza periodo por periodo.

## Cómo funciona

Primero elige la forma. En el modelo **aditivo** el efecto estacional es una cantidad fija; en el **multiplicativo** es un porcentaje fijo, así que las oscilaciones crecen cuando crece el nivel:

```formula
Aditivo:         yₜ = Tendenciaₜ + Estacionalₜ + Irregularₜ
Multiplicativo:  yₜ = Tendenciaₜ × Estacionalₜ × Irregularₜ
```

StatLab usa el método clásico, en cinco pasos (versión multiplicativa, periodo L = 4):

1. **Promedio móvil centrado.** Promedia un periodo completo alrededor de cada punto para quitar la estacionalidad. Con un periodo par, un promedio de 2 × 4 lo centra:

```formula
PMCₜ = (0.5·yₜ₋₂ + yₜ₋₁ + yₜ + yₜ₊₁ + 0.5·yₜ₊₂) / 4
```

2. **Razones.** Divide cada valor entre su PMC (en el modelo aditivo, resta).
3. **Índices estacionales.** Toma la mediana de las razones de cada estación y reescálalas para que promedien exactamente 1 (en el modelo aditivo, para que sumen 0).
4. **Tendencia.** Divide los datos entre los índices para obtener la serie desestacionalizada y ajústale una recta por mínimos cuadrados.
5. **Ajustes y pronósticos.** Multiplica la recta de tendencia por el índice de cada estación.

La mediana impide que un año raro mueva un índice, como lo describen los métodos del software de calidad habitual; muchos libros de texto (Makridakis, Wheelwright y Hyndman, *Forecasting*, 1998, capítulo 4) promedian las razones, lo que da índices un poco distintos. Elegir **solo estacional** omite la recta de tendencia: los ajustes son la media de los datos desestacionalizados por cada índice, una elección propia de StatLab para una serie sin tendencia.

## Cómo hacerlo en StatLab

1. Pon la serie en una columna, un valor por periodo en orden de tiempo, sin celdas vacías dentro de ella; al menos dos estaciones completas, y todos los valores mayores que 0 para el modelo multiplicativo.
2. Elige **Estadísticas › Series de tiempo › Descomposición…**, la columna y la **longitud estacional** (4 para trimestres, 12 para meses, 7 para días de la semana).
3. Elige **multiplicativo** o **aditivo**, y **tendencia más estacional** o **solo estacional**. Si la serie no empieza al inicio de una estación, da el **lugar del primer valor en la estación** (4 para una serie mensual que empieza en abril).
4. Da el **número de pronósticos** y, si quieres probar el modelo con datos que no ha visto, un **origen del pronóstico**: la última fila que se ajusta.
5. StatLab da los índices estacionales, la recta de tendencia, MAPE, MAD y MSD, los pronósticos y, para cada periodo, el promedio móvil centrado, la razón, la tendencia, la estación, el ajuste, el error y los valores sin tendencia y desestacionalizados; y gráficas de los datos con los ajustes y pronósticos, de cada componente y de los índices.

## Ejemplo

Un fabricante de bombas circuladoras para sistemas de calefacción envía la mayoría de sus unidades antes del invierno. Envíos trimestrales durante cinco años:

| Año | T1 | T2 | T3 | T4 |
| --- | --- | --- | --- | --- |
| 1 | 833 | 978 | 1101 | 1399 |
| 2 | 945 | 1076 | 1191 | 1640 |
| 3 | 1027 | 1180 | 1331 | 1797 |
| 4 | 1087 | 1272 | 1429 | 1959 |
| 5 | 1209 | 1374 | 1533 | 2064 |

La diferencia entre T4 y T1 crece de 566 unidades en el año 1 a 855 en el año 5, así que el efecto estacional crece con el nivel: conviene un modelo multiplicativo.

El primer promedio móvil centrado está en el T3 del año 1: (0.5·833 + 978 + 1101 + 1399 + 0.5·945) / 4 = 1091.75, y la razón es 1101 / 1091.75 = 1.008. Las razones del T1 a lo largo de los años son 0.828, 0.804, 0.785 y 0.803, con mediana 0.8036. Las cuatro medianas, 0.8036, 0.8980, 0.9883 y 1.3184, suman 4.0082, así que cada una se multiplica por 4/4.0082, y los índices estacionales son:

```chart
{"type": "bar", "title": "Índices estacionales de los envíos trimestrales de bombas", "categories": ["T1", "T2", "T3", "T4"], "values": [0.8019, 0.8961, 0.9862, 1.3157], "yLabel": "Índice estacional"}
```

El T4 va 32% arriba de la tendencia y el T1 va 20% abajo. Al dividir entre los índices y ajustar una recta se obtiene la tendencia:

```formula
Tendenciaₜ = 1017.13 + 28.524·t
```

La serie desestacionalizada sube de forma constante, unas 29 bombas por trimestre:

```chart
{"type": "lines", "title": "Envíos de bombas y serie desestacionalizada", "x": ["A1 T1", "A1 T2", "A1 T3", "A1 T4", "A2 T1", "A2 T2", "A2 T3", "A2 T4", "A3 T1", "A3 T2", "A3 T3", "A3 T4", "A4 T1", "A4 T2", "A4 T3", "A4 T4", "A5 T1", "A5 T2", "A5 T3", "A5 T4"], "series": [{"name": "Envíos", "y": [833, 978, 1101, 1399, 945, 1076, 1191, 1640, 1027, 1180, 1331, 1797, 1087, 1272, 1429, 1959, 1209, 1374, 1533, 2064]}, {"name": "Desestacionalizada", "y": [1038.7, 1091.4, 1116.4, 1063.3, 1178.4, 1200.7, 1207.6, 1246.5, 1280.7, 1316.8, 1349.6, 1365.8, 1355.5, 1419.4, 1448.9, 1489.0, 1507.6, 1533.3, 1554.4, 1568.8]}], "xLabel": "Trimestre", "yLabel": "Bombas enviadas"}
```

El ajuste multiplicativo tiene MAPE de 1.14%, MAD de 14.7 y MSD de 562. La versión aditiva, con efectos estacionales de −269.83, −135.77, −13.08 y +418.67 bombas y la tendencia 1020.44 + 28.648·t, queda claramente peor: MAPE de 2.62%, MAD de 33.1 y MSD de 2142, porque un aumento fijo en el T4 es demasiado chico para los años recientes y demasiado grande para los primeros.

Los pronósticos del año 6 son la tendencia en t = 21 a 24 por cada índice: 1296.0, 1473.8, 1650.2 y 2238.9 bombas. Para el T1: (1017.13 + 28.524 × 21) × 0.8019 = 1296.0.

## Cómo interpretar los resultados

### En palabras sencillas

El cuarto trimestre va 32% arriba de la tendencia y el primero 20% abajo, porque las bombas se envían antes del invierno. Sin la temporada, los envíos suben de forma constante, unas 29 bombas por trimestre. El modelo que deja crecer el vaivén de la temporada con el nivel ajusta mucho mejor que uno con un vaivén fijo: sus pronósticos fallaron 1.1% en promedio, contra 2.6%. Los pronósticos del próximo año son unas 1,296, 1,474, 1,650 y 2,239 bombas para los cuatro trimestres, una base para planear personal y materiales.

### Los detalles

- **Los índices estacionales** se leen como porcentajes de la tendencia: 1.3157 significa 32% arriba del nivel de tendencia en ese trimestre. Cada uno es la mediana de las razones de su trimestre, reescalada.
- **La serie desestacionalizada** muestra la dirección de fondo. Una caída en los datos originales que desaparece después del ajuste es solo la temporada.
- **La pendiente de la tendencia** es el crecimiento por periodo sin la estacionalidad.
- **La parte irregular** (los datos entre tendencia × estacionalidad) debe parecer ruido aleatorio. Un patrón en ella, o [autocorrelación](learn:autocorrelation), indica algo que el modelo no capta.

## Errores comunes

- **Elegir aditivo cuando las oscilaciones crecen.** Compara el rango estacional al inicio y al final de la serie; si crece con el nivel, usa multiplicativo.
- **Muy pocos ciclos.** Dos años de datos mensuales dan solo una o dos razones por mes, así que cada índice se apoya en muy poco.
- **Usar el periodo equivocado.** El periodo debe coincidir con el ciclo real: 4 para trimestres, 12 para meses, 7 para días de la semana.
- **Extrapolar demasiado la tendencia recta.** El pronóstico supone que la recta de tendencia y el patrón estacional no cambian.

## Preguntas frecuentes

### ¿Aditivo o multiplicativo? ¿Cómo decido?

Mira la gráfica. Si los picos y valles mantienen el mismo tamaño mientras el nivel sube, usa aditivo; si crecen en proporción, usa multiplicativo. Si dudas, ajusta los dos y compara MAPE, MAD y MSD, como en el ejemplo.

### ¿Por qué los índices estacionales deben promediar 1?

Para que las estaciones solo muevan volumen entre trimestres y no cambien el total anual. Sin reescalar, las medianas de este ejemplo (0.8036, 0.8980, 0.9883 y 1.3184) promedian un poco más de 1 y subirían ligeramente todos los pronósticos.

### ¿Por qué medianas y no promedios?

Una mediana no se deja jalar por un año raro, como un trimestre con una huelga o un gran pedido único, así que los índices describen un año típico. Con datos limpios las dos se parecen: promediar las razones de las bombas daría para el T4 1.3035 en lugar de 1.3157. StatLab toma la mediana, como los métodos del software de calidad habitual; muchos libros de texto promedian.

### ¿Por qué el promedio móvil pierde puntos en cada extremo?

Un promedio centrado necesita medio periodo de cada lado, así que aquí los dos primeros y los dos últimos trimestres no tienen PMC. Sus razones estacionales salen de los otros años.

### ¿En qué se diferencia la descomposición del método de Winters?

La descomposición ajusta una sola tendencia y un solo juego fijo de índices a toda la historia. El método de Winters actualiza el nivel, la tendencia y los factores estacionales cada periodo, así que sigue los cambios, pero necesita pesos de suavización.
