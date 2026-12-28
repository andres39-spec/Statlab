---
title: Resumen de capacidad: gráficas de control, histograma y Cpk
description: Qué revisa cada gráfica de un resumen de capacidad (estabilidad, normalidad, dispersión contra la especificación), con un ejemplo de 30 volúmenes de llenado.
slug: resumen-de-capacidad
category: capability
tools: stat.quality.capability.summary
related: capability-analysis-normal, i-mr-chart, normality-test, cp-cpk-pp-ppk, process-capability-explained
updated: 2026-12-03
---

Un **resumen de capacidad** reúne en una página todo lo que necesitas para juzgar un estudio de capacidad: gráficas de control de los datos, una gráfica de los subgrupos o valores más recientes, un histograma contra los límites de especificación, una gráfica de probabilidad normal, una gráfica de capacidad que compara la dispersión del proceso con la tolerancia y los índices de capacidad. Los índices solo son confiables si el proceso es estable y más o menos normal, y el resumen te permite revisar ambas cosas antes de leer los números.

## En palabras sencillas

Un resumen de capacidad pone en una página todos los dibujos que necesitas antes de confiar en un índice de capacidad, que dice qué tan bien caben las piezas dentro de la especificación. Las gráficas muestran si el proceso fue estable, el histograma y una prueba de línea recta muestran si los valores se reúnen en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él), y una barra compara la dispersión del proceso con el ancho permitido. Léelos en orden: el índice significa algo solo si el proceso es estable y la forma de campana se cumple.

## Cuándo usarlo

- Vas a reportar Cpk o Ppk y quieres confirmar, en la misma vista, que se cumplen los supuestos detrás de ellos.
- Presentas un estudio de capacidad a un cliente, a un proveedor o a un comité de revisión, y esperan ver la evidencia, no solo un índice.
- Comparas un proceso antes y después de un cambio y quieres el mismo conjunto de gráficas para ambos.
- Si solo necesitas un índice rápido, un [análisis de capacidad normal](learn:capability-analysis-normal) da los mismos números con un solo histograma.

## Cómo funciona

Un buen resumen de capacidad muestra seis paneles. Para datos en subgrupos:

1. **Gráfica Xbarra** de las medias de los subgrupos, para revisar que el centro del proceso sea estable.
2. **Gráfica R** o **gráfica S** de la dispersión de los subgrupos, para revisar que la variación de corto plazo sea estable.
3. **Gráfica de los últimos subgrupos**: los valores individuales de los subgrupos más recientes (con frecuencia los últimos 25), para ver un cambio reciente o un valor raro que los promedios esconden.
4. **Histograma de capacidad** con el LIE, el LSE y el objetivo, y las curvas normales ajustadas con σ dentro y σ general.
5. **Gráfica de probabilidad normal** con una prueba de Anderson-Darling, para revisar el supuesto de normalidad.
6. **Gráfica de capacidad**: barras horizontales para el intervalo dentro (x̄ ± 3σ_dentro), el intervalo general (x̄ ± 3σ_general) y la especificación, junto a Cp, Cpk, Pp y Ppk.

Con datos individuales, los dos primeros paneles son una [gráfica I-MR](learn:i-mr-chart) y el tercero muestra los últimos 25 valores. σ dentro es entonces el rango móvil promedio dividido entre d₂ = 1.128:

```formula
σ_dentro = MR̄ / 1.128
```

Con subgrupos es, de forma predeterminada, la desviación estándar combinada dividida entre la constante de insesgamiento c₄, mientras que las gráficas de control conservan su R̄/d₂ o S̄/c₄ de siempre. σ general es siempre la desviación estándar muestral. Los índices siguen las fórmulas de siempre, explicadas en [Cp vs Cpk vs Pp vs Ppk](learn:cp-cpk-pp-ppk).

## Ejemplo

Una línea de llenado pone 500 mL de líquido limpiador en cada botella. La especificación del volumen neto es de 497 a 505 mL. Cada hora, un técnico pesa una botella y convierte el peso a volumen. Estas son 30 horas consecutivas, en orden:

499.9, 499.4, 500.4, 501.0, 501.6, 500.7, 500.1, 499.9, 501.3, 502.1, 500.8, 499.5, 499.7, 502.0, 500.8, 499.0, 500.5, 499.6, 500.0, 500.2, 500.0, 501.1, 500.5, 500.1, 501.0, 501.3, 499.1, 500.4, 499.7, 500.4

**Estabilidad.** La media es 500.40 mL y el rango móvil promedio es 0.900 mL, así que σ_dentro = 0.900 / 1.128 = 0.798 mL. Los límites de la gráfica de individuos son 500.40 ± 3 × 0.798, de 498.01 a 502.80 mL. La gráfica de rango móvil tiene un límite superior de 3.267 × 0.900 = 2.94 mL; el rango móvil más grande es 2.3. Ningún punto cae fuera de los límites y ninguna de las ocho [pruebas de causas especiales](learn:special-cause-tests) se activa (la racha más larga de un lado de la línea central es de 4 puntos).

```chart
{"type": "control", "title": "Gráfica de individuos del volumen de llenado", "y": [499.9, 499.4, 500.4, 501.0, 501.6, 500.7, 500.1, 499.9, 501.3, 502.1, 500.8, 499.5, 499.7, 502.0, 500.8, 499.0, 500.5, 499.6, 500.0, 500.2, 500.0, 501.1, 500.5, 500.1, 501.0, 501.3, 499.1, 500.4, 499.7, 500.4], "center": 500.40, "ucl": 502.80, "lcl": 498.01, "xLabel": "Hora", "yLabel": "Volumen (mL)"}
```

**Normalidad.** El estadístico de Anderson-Darling es 0.186, con un valor p de 0.90, así que no hay evidencia contra una distribución normal, y la gráfica de probabilidad sigue una línea recta.

```chart
{"type": "histogram", "title": "Volumen de llenado contra la especificación", "values": [499.9, 499.4, 500.4, 501.0, 501.6, 500.7, 500.1, 499.9, 501.3, 502.1, 500.8, 499.5, 499.7, 502.0, 500.8, 499.0, 500.5, 499.6, 500.0, 500.2, 500.0, 501.1, 500.5, 500.1, 501.0, 501.3, 499.1, 500.4, 499.7, 500.4], "lsl": 497, "usl": 505, "xLabel": "Volumen (mL)"}
```

**Capacidad.** La desviación estándar general es 0.794 mL.

| | σ | Intervalo (x̄ ± 3σ) | Cp / Pp | Cpk / Ppk | PPM esperadas |
| --- | --- | --- | --- | --- | --- |
| Dentro | 0.798 | 498.01 a 502.80 | 1.67 | 1.42 | 10 |
| General | 0.794 | 498.02 a 502.78 | 1.68 | 1.43 | 9 |
| Especificación | | 497 a 505 | | | |

## Cómo interpretar los resultados

### En palabras sencillas

La línea de llenado es estable: ninguna hora queda fuera de las líneas de las gráficas, que marcan el rango de la variación ordinaria, y los valores se reúnen en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él). Su dispersión cabría en la especificación con espacio de sobra, un índice de 1.67, pero el promedio, 500.4 mL, está 0.6 mL abajo del centro del rango de 497 a 505 mL, lo que baja el índice a 1.42 y deja menos espacio abajo. Subir un poco el ajuste de llenado acercaría el índice a 1.67. Unas 10 botellas por millón quedarían fuera de la especificación.

### Los detalles

Lee los paneles en orden y detente en el primero que falle.

- **Primero las gráficas de control.** Aquí ambas están bajo control, así que el proceso es predecible y los índices describen su futuro, no solo su pasado.
- **Últimos valores.** Las horas más recientes se dispersan igual que las anteriores; no hay señal de un cambio reciente.
- **Gráfica de probabilidad normal.** Un valor p de 0.90 respalda el modelo normal, así que las PPM estimadas con las colas normales son razonables.
- **Gráfica de capacidad.** Ambos intervalos quedan dentro de la especificación, con más espacio arriba (2.2 mL hasta el LSE) que abajo (1.0 mL hasta el LIE). Cp es 1.67 pero Cpk es 1.42 porque la media está 0.6 mL debajo de la mitad de la tolerancia (501 mL). Subir un poco el punto de ajuste del llenado acercaría Cpk a Cp.
- **Dentro contra general.** Cpk (1.42) y Ppk (1.43) son casi iguales, que es como se ve un proceso estable: no hay cambios de hora a hora más allá del ruido de corto plazo. Una diferencia clara entre ellos te mandaría de regreso a las gráficas de control.

## Errores comunes

- **Leer los índices antes que las gráficas.** Un Cpk calculado en un proceso inestable o muy poco normal puede verse bien y aun así estar mal.
- **Muy pocos datos.** Treinta valores bastan para ver el método, pero dan un intervalo de confianza ancho para Cpk; busca 100 valores o más de producción normal.
- **Tomar un valor p alto como prueba de normalidad.** Solo significa que los datos no contradicen el modelo normal. Las muestras pequeñas casi nunca rechazan nada.
- **Usar la gráfica equivocada para los datos.** Los subgrupos de 2 a 8 suelen ir con una gráfica R, los más grandes con una gráfica S y los valores individuales con una gráfica I-MR. σ dentro debe salir de la misma estructura.

## Preguntas frecuentes

### ¿Qué diferencia hay entre un resumen de capacidad y un análisis de capacidad?

El análisis de capacidad da los índices y un histograma. El resumen de capacidad agrega las gráficas de control, los valores recientes, la gráfica de probabilidad y la gráfica de capacidad, para que revises la estabilidad y la normalidad en la misma página.

### ¿Qué hago si la gráfica de control muestra causas especiales?

Encuentra y elimina las causas, y luego junta datos nuevos. Si una causa no se puede eliminar (el desgaste de herramienta, por ejemplo), estudia la capacidad en un periodo que la represente y dilo en el reporte.

### ¿Y si la gráfica de probabilidad sale curva?

No confíes en las PPM normales. Busca una razón (un límite físico como el cero, o la mezcla de dos flujos) y después usa un [análisis de capacidad no normal](learn:capability-analysis-nonnormal) o una [transformación de Box-Cox](learn:box-cox-transformation).

### ¿Por qué Ppk sale un poco mayor que Cpk en el ejemplo?

Porque σ_general (0.794) salió un poco menor que σ_dentro (0.798). Ambas son estimaciones con 30 valores, y en un proceso estable se espera que sean parecidas; una diferencia pequeña en cualquier sentido es solo ruido de muestreo.
