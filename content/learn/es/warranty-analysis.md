---
title: Análisis de garantía: pronóstico de devoluciones con embarques
description: Cómo convertir embarques mensuales y devoluciones de garantía en un modelo Weibull y un pronóstico de devoluciones, con una tabla Nevada resuelta.
slug: analisis-de-garantia
category: reliability
tools: stat.reliability.warranty
related: reliability-distribution-analysis, repairable-systems, reliability-test-plans, pareto-chart
updated: 2026-12-27
---

El **análisis de garantía** estima cómo depende de la edad la tasa de falla de un producto en campo, usando solo los conteos de embarques y las devoluciones de garantía, y pronostica cuántas devoluciones faltan por llegar. Trata cada lote embarcado como un grupo de unidades que lleva un número conocido de meses en servicio: las devoluciones son fallas y las unidades aún no devueltas están censuradas. El resultado es una distribución de vida, la fracción que se espera que falle dentro de la garantía y un pronóstico mensual de devoluciones para presupuestos y refacciones.

## En palabras sencillas

Las devoluciones de garantía llegan poco a poco durante meses, y los productos enviados la semana pasada apenas empiezan su vida. El análisis de garantía usa los conteos de envíos y las devoluciones hasta ahora, contando las unidades no devueltas de cada lote como "todavía funcionando a esta edad", para calcular cómo cambia la tasa de fallas con la edad y pronosticar cuántas devoluciones faltan por llegar, como un médico que lee el crecimiento de un niño a partir de unas cuantas consultas.

## Cuándo usarlo

- Embarcas producto cada mes y recibes reclamos de garantía con el mes de embarque o la edad a la falla.
- Finanzas necesita una reserva de garantía, o servicio necesita un plan de refacciones, para los próximos meses.
- Quieres una señal temprana de un problema de campo a partir de los primeros meses de devoluciones.
- Quieres comparar la confiabilidad en campo de dos diseños o dos periodos de producción.

## Cómo funciona

**Ordena los datos en una tabla Nevada.** Una fila por mes de embarque y una columna por mes en servicio. Cada celda tiene las devoluciones de ese lote a esa edad. La tabla es un triángulo: el lote más reciente solo lleva un mes en servicio.

**Cuenta quién estaba en riesgo.** Las unidades de un lote que no se han devuelto siguen en servicio, así que quedan censuradas en la edad actual del lote. Dividir las devoluciones de cada edad entre las unidades en riesgo a esa edad da una estimación sencilla del riesgo por mes en servicio, que muestra si las fallas son tempranas, constantes o crecen con la edad.

**Ajusta una distribución de vida.** Se ajusta un modelo Weibull por máxima verosimilitud, tratando las devoluciones del mes k como fallas entre las edades k − 1 y k, y las sobrevivientes como censuradas en su edad actual:

```formula
ln L = Σ rᵢₖ · ln[ F(k) − F(k − 1) ] + Σ Sᵢ · ln[ 1 − F(aᵢ) ]
```

donde rᵢₖ es el número de devoluciones del lote i a la edad k, Sᵢ las unidades del lote i que siguen en servicio, aᵢ su edad actual y F la distribución acumulada Weibull.

**Pronostica.** Para cada lote, las devoluciones esperadas el mes siguiente son las sobrevivientes por la probabilidad condicional de fallar en ese mes:

```formula
Devoluciones esperadas = Sᵢ · [ F(aᵢ + 1) − F(aᵢ) ] / [ 1 − F(aᵢ) ]
```

Sumar sobre los lotes, y agregar los embarques futuros si los conoces, da el total.

**Límites.** Si el modelo fuera exacto, el conteo de devoluciones futuras variaría como un conteo de Poisson, y sus límites salen de la distribución chi-cuadrada. Pero el modelo se ajusta a pocas devoluciones, así que el pronóstico mismo es incierto, y esa incertidumbre crece con cada periodo hacia adelante. StatLab da los dos: los límites de Poisson, y unos más anchos que también cuentan el error del ajuste.

## Cómo hacerlo en StatLab

1. Pon una fila por lote enviado, el más viejo primero y a un periodo de distancia: las unidades enviadas y una columna de devoluciones por cada periodo. Las columnas pueden contar los periodos en servicio de cada lote, como en la tabla de abajo, o periodos de calendario, empezando por aquel en que se envió el primer lote. Las celdas a las que un lote aún no llega quedan vacías.
2. Elige **Estadísticas › Confiabilidad/Supervivencia › Análisis de garantía…**, la columna de unidades enviadas y las columnas de devoluciones. Si en cambio sabes entre qué edades volvieron grupos de unidades, elige **Una fila por grupo de unidades**.
3. Elige la distribución de vida (Weibull, exponencial, lognormal o loglogística). Antes de la primera devolución puedes dar sus parámetros.
4. Si quieres, escribe la duración de la garantía, otras edades, cuántos periodos pronosticar, las unidades que enviarás en cada uno y cuánto cuesta una devolución.

StatLab imprime las devoluciones hasta ahora contra las que espera el ajuste, los parámetros con sus intervalos, la proporción devuelta para cada edad, una tabla de tasas de devolución por edad y el pronóstico periodo a periodo, con el total acumulado y ambos juegos de límites, y el costo si lo diste. Dos gráficas muestran la proporción devuelta según la edad y el pronóstico. Para la bomba de abajo espera 36.01 devoluciones hasta ahora contra las 36 contadas, y 45.97 más en los próximos tres meses: de 33.65 a 61.32 por los límites de Poisson, de 23.55 a 80.79 por los más anchos.

## Ejemplo

Un fabricante de electrodomésticos lanzó en enero una nueva bomba de desagüe para lavavajillas. A fin de junio ha embarcado 16,350 bombas y ha recibido 36 devoluciones de garantía. Este ejemplo supone que cada bomba entra en servicio el mes en que se embarca.

| Embarque | Unidades | Mes 1 | Mes 2 | Mes 3 | Mes 4 | Mes 5 | Mes 6 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Ene | 2,400 | 1 | 4 | 1 | 5 | 2 | 2 |
| Feb | 2,650 | 2 | 1 | 2 | 0 | 4 | |
| Mar | 2,500 | 1 | 1 | 3 | 1 | | |
| Abr | 2,900 | 1 | 0 | 2 | | | |
| May | 3,100 | 0 | 1 | | | | |
| Jun | 2,800 | 2 | | | | | |

**Riesgo por edad.** En el mes 1 estaban en riesgo las 16,350 bombas y regresaron 7, 0.043%. En el mes 2 estaban en riesgo 13,545 (los lotes de enero a mayo, menos sus devoluciones del mes 1) y regresaron 7, 0.052%. Los meses 3, 4 y 5 dan 0.077%, 0.080% y 0.119%. La tasa crece con la edad, señal de desgaste y no de defectos tempranos.

**Ajuste Weibull** (máxima verosimilitud con la tabla anterior):

| Estimación | Valor |
| --- | --- |
| Forma β | 1.37 (IC aproximado de 95%: 1.00 a 1.87) |
| Escala η | 308 meses |
| Fracción fallada a 12 meses, F(12) | 1.17% |
| Fracción fallada a 24 meses, F(24) | 2.99% |

Las 36 devoluciones hasta ahora son solo el principio. Con una garantía de 12 meses, el modelo espera que regrese cerca del 1.17% de estas bombas, unas 191 unidades.

**Pronóstico para los próximos tres meses**, con las unidades ya embarcadas:

```chart
{"type": "bar", "title": "Devoluciones de garantía de la bomba de desagüe por mes calendario", "categories": ["Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul (pronóstico)", "Ago (pronóstico)", "Sep (pronóstico)"], "values": [1, 6, 3, 9, 5, 12, 14.0, 15.4, 16.6], "yLabel": "Devoluciones"}
```

Las 14.0 devoluciones de julio, por ejemplo, vienen sobre todo de los lotes más viejos y grandes: el lote de enero entra a su séptimo mes, donde el riesgo es más alto. Los embarques nuevos a partir de julio se suman a estas cifras.

## Cómo interpretar los resultados

### En palabras sencillas

Las devoluciones por unidad suben con la edad, de cerca de 0.04% en el primer mes de una bomba a cerca de 0.12% en el quinto, señal de que las bombas se desgastan en lugar de fallar temprano. Las 36 devoluciones hasta ahora son solo el principio: el modelo espera que cerca de 1.2% de estas bombas, unas 191, regresen dentro de la garantía de 12 meses, con unas 14 devoluciones solo en julio, sobre todo de los lotes más viejos. Los datos cubren solo seis meses de edad, así que el pronóstico de largo plazo es incierto. Actualiza la tabla cada mes, y vigila el primer mes de cada lote nuevo en busca de señales de un problema de producción.

### Los detalles

- **Mira primero la forma.** Un β mayor que 1 significa que las devoluciones por unidad seguirán subiendo a medida que la población envejezca, así que la tasa de este mes subestima la del próximo año.
- **Vigila las primeras columnas de cada lote nuevo.** Un lote con muchas devoluciones en el mes 1 apunta a un problema de producción en ese mes.
- **Toma con cuidado el pronóstico de largo plazo.** Los datos cubren seis meses de edad; la estimación a 24 meses extrapola mucho más allá.
- **Actualiza cada mes.** Cada mes nuevo agrega una diagonal a la tabla y afina la estimación de la forma.

## Errores comunes

- **Dividir el total de devoluciones entre el total embarcado.** 36 / 16,350 = 0.22% mezcla unidades viejas y nuevas y subestima mucho la tasa de falla en garantía.
- **Ignorar el retraso entre embarque y uso.** Los productos pasan tiempo en almacenes y tiendas. Si conoces las fechas de venta o instalación, úsalas; si no, estima el retraso y desplaza las edades.
- **Olvidar el retraso en los reportes.** Los reclamos por fallas del mes pasado quizá todavía no llegan, y eso hace que las celdas más recientes se vean demasiado bien.
- **Contar como fallas las devoluciones "sin falla encontrada".** Sepáralas, o el modelo describirá el comportamiento de los clientes y no la vida del producto.

## Preguntas frecuentes

### ¿Qué límites uso para el pronóstico?

Los más anchos. Los límites de Poisson, los que imprime el software de calidad habitual, toman el modelo ajustado como exacto. En 1,000 flotas simuladas de seis lotes y unas 36 devoluciones, como la de arriba, los límites de Poisson de 95% contuvieron las devoluciones de los siguientes tres meses en solo cerca del 70% de las flotas, y los más anchos de StatLab en cerca del 96%. Los dos coinciden cuando hay muchas devoluciones y el pronóstico es corto.

### ¿Qué pasa con las unidades que ya pasaron la garantía?

Si escribes la duración de la garantía, StatLab no cuenta ninguna unidad más allá: las más viejas se toman como funcionando a su término, las devoluciones posteriores se listan pero quedan fuera del ajuste, y no se pronostica nada después, porque nadie lo reporta. El software de calidad habitual ajusta las edades como se le dan, así que ahí tienes que quitar esas celdas tú mismo.

### ¿Por qué se llama tabla Nevada?

Porque el triángulo de celdas llenas, dibujado con los meses de embarque hacia abajo, se parece al contorno del estado de Nevada. También se le llama tabla de embarques por mes de devolución.

### ¿Y si las unidades se venden mucho después de embarcarse?

Entonces la edad desde el embarque sobrestima el tiempo de uso, y el modelo hace ver el producto mejor de lo que es. Usa fechas de venta o de registro cuando las tengas, o modela explícitamente el retraso de venta.

### ¿Puedo usar meses de uso en lugar de meses calendario?

Sí, si conoces el uso, como ciclos o kilometraje. La vida en unidades de uso suele tener más sentido, pero entonces el pronóstico también necesita un modelo de qué tan rápido acumulan uso los clientes.

### ¿En qué se diferencia del análisis de sistemas reparables?

El análisis de garantía mira la primera falla de cada unidad en una población. El [análisis de sistemas reparables](learn:repairable-systems) sigue las reparaciones repetidas de las mismas máquinas.
