---
title: Descomposición de series de tiempo: tendencia y estacionalidad
description: Cómo la descomposición clásica separa una serie estacional en tendencia, estacionalidad y parte irregular, aditiva o multiplicativa, y cómo pronosticar.
slug: descomposicion-de-series-de-tiempo
category: time-series
tools: stat.time-series.decomposition
related: trend-analysis, winters-method, autocorrelation, time-series-plot
updated: 2026-12-02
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

Este artículo usa el método clásico, en cinco pasos (versión multiplicativa, periodo L = 4):

1. **Promedio móvil centrado.** Promedia un periodo completo alrededor de cada punto para quitar la estacionalidad. Con un periodo par, un promedio de 2 × 4 lo centra:

```formula
PMCₜ = (0.5·yₜ₋₂ + yₜ₋₁ + yₜ + yₜ₊₁ + 0.5·yₜ₊₂) / 4
```

2. **Razones.** Divide cada valor entre su PMC (en el modelo aditivo, resta).
3. **Índices estacionales.** Promedia las razones de cada estación y reescálalas para que promedien exactamente 1 (en el modelo aditivo, para que sumen 0).
4. **Tendencia.** Divide los datos entre los índices para obtener la serie desestacionalizada y ajústale una recta.
5. **Ajustes y pronósticos.** Multiplica la recta de tendencia por el índice de cada estación.

Otras variantes usan la mediana de las razones o ajustan la tendencia antes del promedio móvil; dan índices un poco distintos.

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

El primer promedio móvil centrado está en el T3 del año 1: (0.5·833 + 978 + 1101 + 1399 + 0.5·945) / 4 = 1091.75, y la razón es 1101 / 1091.75 = 1.008. Las razones del T1 a lo largo de los años son 0.828, 0.804, 0.785 y 0.803, con promedio 0.805. Después de reescalar, los índices estacionales son:

```chart
{"type": "bar", "title": "Índices estacionales de los envíos trimestrales de bombas", "categories": ["T1", "T2", "T3", "T4"], "values": [0.8054, 0.901, 0.9901, 1.3035], "yLabel": "Índice estacional"}
```

El T4 va 30% arriba de la tendencia y el T1 va 19% abajo. Al dividir entre los índices y ajustar una recta se obtiene la tendencia:

```formula
Tendenciaₜ = 1013.82 + 28.716·t
```

La serie desestacionalizada sube de forma constante, unas 29 bombas por trimestre:

```chart
{"type": "lines", "title": "Envíos de bombas y serie desestacionalizada", "x": ["A1 T1", "A1 T2", "A1 T3", "A1 T4", "A2 T1", "A2 T2", "A2 T3", "A2 T4", "A3 T1", "A3 T2", "A3 T3", "A3 T4", "A4 T1", "A4 T2", "A4 T3", "A4 T4", "A5 T1", "A5 T2", "A5 T3", "A5 T4"], "series": [{"name": "Envíos", "y": [833, 978, 1101, 1399, 945, 1076, 1191, 1640, 1027, 1180, 1331, 1797, 1087, 1272, 1429, 1959, 1209, 1374, 1533, 2064]}, {"name": "Desestacionalizada", "y": [1034.2, 1085.5, 1112.0, 1073.3, 1173.3, 1194.2, 1202.9, 1258.2, 1275.1, 1309.6, 1344.3, 1378.6, 1349.6, 1411.8, 1443.3, 1502.9, 1501.0, 1525.0, 1548.4, 1583.4]}], "xLabel": "Trimestre", "yLabel": "Bombas enviadas"}
```

El ajuste multiplicativo tiene MAPE de 1.13%, MAD de 15.1 y MSD de 493. La versión aditiva, con efectos estacionales de −257.0, −132.7, −11.0 y +400.7 bombas, queda claramente peor: MAPE de 2.61%, MAD de 34.1 y MSD de 2087, porque un aumento fijo en el T4 es demasiado chico para los años recientes y demasiado grande para los primeros.

Los pronósticos del año 6 son la tendencia en t = 21 a 24 por cada índice: 1302.3, 1482.7, 1657.7 y 2219.8 bombas. Para el T1: (1013.82 + 28.716 × 21) × 0.8054 = 1302.3.

## Cómo interpretar los resultados

### En palabras sencillas

El cuarto trimestre va 30% arriba de la tendencia y el primero 19% abajo, porque las bombas se envían antes del invierno. Sin la temporada, los envíos suben de forma constante, unas 29 bombas por trimestre. El modelo que deja crecer el vaivén de la temporada con el nivel ajusta mucho mejor que uno con un vaivén fijo: sus pronósticos fallaron 1.1% en promedio, contra 2.6%. Los pronósticos del próximo año son unas 1,302, 1,483, 1,658 y 2,220 bombas para los cuatro trimestres, una base para planear personal y materiales.

### Los detalles

- **Los índices estacionales** se leen como porcentajes de la tendencia: 1.3035 significa 30% arriba del nivel de tendencia en ese trimestre.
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

Para que las estaciones solo muevan volumen entre trimestres y no cambien el total anual. Sin reescalar, los promedios originales de este ejemplo (0.8051, 0.9006, 0.9897 y 1.3029) promedian un poco menos de 1 y bajarían ligeramente todos los pronósticos.

### ¿Por qué el promedio móvil pierde puntos en cada extremo?

Un promedio centrado necesita medio periodo de cada lado, así que aquí los dos primeros y los dos últimos trimestres no tienen PMC. Sus razones estacionales salen de los otros años.

### ¿En qué se diferencia la descomposición del método de Winters?

La descomposición ajusta una sola tendencia y un solo juego fijo de índices a toda la historia. El método de Winters actualiza el nivel, la tendencia y los factores estacionales cada periodo, así que sigue los cambios, pero necesita pesos de suavización.
