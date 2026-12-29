---
title: Gráfica de individuos (gráfica I): límites, reglas y ejemplo
description: Cómo la gráfica de control de individuos fija sus límites con el rango móvil promedio, qué pruebas aplican y un ejemplo de control de calidad de laboratorio.
slug: grafica-de-individuos
category: control-charts
tools: stat.control-charts.individuals.i
related: i-mr-chart, moving-range-chart, special-cause-tests, ewma-chart, normality-test
updated: 2026-12-02
---

Una **gráfica de individuos**, o gráfica I, muestra mediciones sueltas en orden de tiempo, con una línea central en su media y límites de control a tres desviaciones estándar. La desviación estándar sale del rango móvil promedio, la diferencia típica entre valores consecutivos, así que las derivas lentas y los corrimientos no la inflan. Es la mitad superior de la [gráfica I-MR](learn:i-mr-chart), mostrada sola cuando quieres una imagen simple y limpia.

## En palabras sencillas

Una gráfica de individuales muestra mediciones sueltas en orden de tiempo, con una línea central en su promedio y dos líneas que marcan hasta dónde llega la variación ordinaria de un punto a otro. Qué tan ancha es esa banda sale de la diferencia típica entre valores vecinos, así que un corrimiento lento no se esconde ensanchando las líneas. Los puntos más allá de una línea, o patrones como varios puntos de un mismo lado, señalan un cambio que vale la pena investigar.

## Cuándo usarla

- Obtienes un valor a la vez: un resultado por corrida, por lote o por día, y no hay un subgrupo natural.
- Necesitas seguir una muestra de control de calidad en un analizador, una lectura diaria de servicios o un indicador mensual.
- Quieres una presentación sencilla para un reporte o un tablero, con el rango móvil trabajando por detrás.

Mantén la [gráfica de rango móvil](learn:moving-range-chart) a un lado cuando fijes los límites, porque unos cuantos saltos muy grandes pueden inflar MR̄. Si necesitas detectar rápido corrimientos menores de unas 1.5σ, considera una [gráfica EWMA](learn:ewma-chart).

## Cómo funciona

Para n valores en orden de tiempo, calcula los rangos móviles MRᵢ = |xᵢ − xᵢ₋₁|, su promedio MR̄ y la media x̄. Luego

```formula
σ̂ = MR̄ / 1.128
LCS = x̄ + 3σ̂    LC = x̄    LCI = x̄ − 3σ̂
```

1.128 es la constante d₂ para el rango de dos valores. Usarla es el método estándar para datos individuales, descrito por ejemplo en el [e-Handbook de NIST/SEMATECH](https://www.itl.nist.gov/div898/handbook/pmc/section3/pmc322.htm).

Aplican las ocho [pruebas de causas especiales](learn:special-cause-tests), con zonas de 1σ̂ de ancho:

| Prueba | Patrón |
| --- | --- |
| 1 | 1 punto más allá de 3σ |
| 2 | 9 puntos seguidos del mismo lado de la línea central |
| 3 | 7 puntos seguidos, todos subiendo o todos bajando (6 pasos en el mismo sentido) |
| 4 | 15 puntos seguidos, alternando arriba y abajo (14 pasos) |
| 5 | 2 de 3 puntos más allá de 2σ del mismo lado |
| 6 | 4 de 5 puntos más allá de 1σ del mismo lado |
| 7 | 15 puntos seguidos dentro de 1σ |
| 8 | 8 puntos seguidos más allá de 1σ de cualquier lado |

Cada prueba adicional suma sensibilidad y algunas falsas alarmas más; muchas plantas empiezan con las pruebas 1, 2, 5 y 6.

## Ejemplo

Un laboratorio de hospital corre cada mañana una muestra de control de glucosa en su analizador de química clínica. Los primeros 20 días forman la base:

| Días 1–6 | 7–12 | 13–18 | 19–20 |
| --- | --- | --- | --- |
| 100.7, 100.0, 98.9, 95.4, 100.0, 101.9 | 102.1, 98.9, 104.5, 103.9, 99.5, 99.7 | 101.9, 99.5, 100.4, 102.4, 102.4, 98.9 | 99.1, 98.9 |

Todos los valores en mg/dL. La media es x̄ = 100.45 mg/dL. Los 19 rangos móviles suman 37.4, así que MR̄ = 1.968 mg/dL y σ̂ = 1.968 / 1.128 = 1.745 mg/dL.

- LCS = 100.45 + 3 × 1.745 = 105.69 mg/dL; LCI = 95.21 mg/dL (StatLab, que parte de la media y σ sin redondear, da 105.683 y 95.217).
- La zona de 1σ va de 98.70 a 102.20 mg/dL; la de 2σ, de 96.96 a 103.94 mg/dL.

El día 21 se carga un lote nuevo de reactivo. Los cuatro resultados siguientes son 103.4, 103.5, 102.6 y 104.9 mg/dL.

```chart
{"type": "control", "title": "Gráfica de individuos del control de glucosa", "y": [100.7, 100.0, 98.9, 95.4, 100.0, 101.9, 102.1, 98.9, 104.5, 103.9, 99.5, 99.7, 101.9, 99.5, 100.4, 102.4, 102.4, 98.9, 99.1, 98.9, 103.4, 103.5, 102.6, 104.9], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "6"], "center": 100.45, "ucl": 105.69, "lcl": 95.21, "xLabel": "Día", "yLabel": "Glucosa (mg/dL)"}
```

Ninguno de los cuatro puntos cruza un límite de control, pero los cuatro están arriba de 102.20 mg/dL, más allá de 1σ del mismo lado. La prueba 6 (4 de 5 puntos más allá de 1σ) da una señal el día 24. El promedio de los días 21 a 24 es 103.6 mg/dL, unos 3 mg/dL arriba de la base. El laboratorio recalibra el método con el lote nuevo de reactivo y vuelve a correr las muestras de pacientes de esos días que estaban cerca de un nivel de decisión clínica.

## Cómo interpretar los resultados

### En palabras sencillas

Ningún resultado después del nuevo lote de reactivo cruzó una línea, pero los cuatro quedaron arriba de la banda donde caen la mayoría de los resultados ordinarios, del mismo lado. Ese patrón rara vez ocurre por casualidad y disparó un aviso el día 24. Los cuatro resultados promedian 103.6 mg/dL, unos 3 mg/dL arriba de la referencia: el nuevo lote de reactivo corrió los resultados. El laboratorio recalibró la prueba con el nuevo lote y repitió las muestras de pacientes cercanas a una decisión de tratamiento. Después de un cambio de lote, vigila corrimientos pequeños como este, que ningún punto aislado revela.

### Los detalles

- **Un punto fuera de los límites** es un cambio grande y repentino, o un error en esa medición. Repítela o revísala antes de actuar sobre el proceso.
- **La prueba 2 o la prueba 6** suelen indicar un cambio de nivel, típico después de un lote nuevo, una recalibración o un mantenimiento.
- **La prueba 3** (6 subidas o 6 bajadas seguidas) apunta a una deriva: un reactivo que envejece, una herramienta que se desgasta, una temperatura que sube poco a poco.
- **La prueba 7** (15 seguidos pegados a la línea central) suele indicar que σ̂ es demasiado grande, por ejemplo porque la base incluyó una causa especial.

En los laboratorios que hacen control de calidad, este formato se conoce como gráfica de Levey-Jennings. Esa gráfica suele tomar σ de la desviación estándar de los valores de la base; aquí esa desviación estándar es 2.09 mg/dL, mayor que σ̂ porque también contiene cualquier deriva de los 20 días.

## Errores comunes

- **Calcular σ con la desviación estándar ordinaria.** Mezcla los cambios de largo plazo en σ y ensancha los límites.
- **Usar la gráfica I con datos muy asimétricos.** Los valores sueltos no se promedian, así que una cola larga produce falsas alarmas. Revisa los datos con una [prueba de normalidad](learn:normality-test) y transfórmalos si hace falta.
- **Aplicar las ocho pruebas a una serie corta.** Con pocos puntos, las pruebas de rachas tienen poco con qué trabajar, y cada prueba adicional sube la tasa de falsas alarmas.
- **Cambiar los límites con cada punto nuevo.** Fíjalos con una base estable, como en este ejemplo, y juzga los datos nuevos contra ellos.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de individuos y una gráfica I-MR?

Los límites son los mismos. La [gráfica I-MR](learn:i-mr-chart) también muestra los rangos móviles, lo que ayuda a ver saltos repentinos y a comprobar que MR̄ no esté inflado. La gráfica de individuos muestra solo los valores.

### ¿Por qué no usar simplemente ±3 desviaciones estándar de los datos?

Porque la desviación estándar ordinaria incluye corrimientos y tendencias. Los límites calculados con ella son más anchos, y la gráfica detecta peor justo esos corrimientos. El rango móvil mide la variación de punto a punto, que es lo que muestra un proceso estable.

### ¿Una gráfica de individuos detecta corrimientos pequeños?

Solo con lentitud. Un corrimiento de 1σ a menudo tarda decenas de puntos en aparecer con la prueba 1 sola; las pruebas 2, 5 y 6 ayudan. Para corrimientos pequeños y persistentes, una [gráfica EWMA](learn:ewma-chart) o una [gráfica CUSUM](learn:cusum-chart) es más rápida.
