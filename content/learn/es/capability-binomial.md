---
title: Capacidad binomial: porcentaje defectuoso y Z del proceso
description: Cómo medir la capacidad con datos pasa/no pasa: porcentaje defectuoso con intervalo de confianza, PPM y Z del proceso, con un ejemplo de 20 días de inspección.
slug: capacidad-binomial
category: capability
tools: stat.quality.capability.binomial
related: p-chart, capability-poisson, sigma-level-ppm-dpmo, one-proportion-test, np-chart
updated: 2026-12-02
---

Un **análisis de capacidad binomial** mide la capacidad de un proceso cuya producción se juzga como pasa o no pasa. Cada unidad es defectuosa o no lo es, y el análisis estima la proporción defectuosa, le da un intervalo de confianza y la convierte en partes por millón y en un valor Z del proceso. También revisa, con una gráfica P y una gráfica acumulada, que el proceso haya sido estable y que hayas juntado suficientes datos para que la estimación se asiente.

## En palabras sencillas

Cuando cada pieza se juzga simplemente buena o mala, la capacidad es qué tan pequeña es la parte de piezas malas que hace el proceso, qué tan seguido mantiene las piezas dentro de la especificación. Un análisis de capacidad binomial suma las piezas malas de muchos días y da la proporción de piezas malas con un rango para la proporción real. Antes revisa dos cosas: que la proporción se mantuvo estable de un día a otro y que se juntaron suficientes días para que el total acumulado se asiente.

## Cuándo usarlo

- La inspección registra las unidades como buenas o defectuosas: revisiones visuales, calibradores pasa/no pasa, pruebas de fuga, pruebas funcionales.
- Quieres una tasa de defectuosos de línea base para un proyecto, o compararla con una meta como "menos de 1% defectuoso".
- Cada muestra tiene un número conocido de unidades inspeccionadas, y las unidades son independientes (una defectuosa no hace más probable la siguiente).
- Si cuentas defectos por unidad en lugar de unidades defectuosas (un panel puede tener varios rayones), usa la [capacidad de Poisson](learn:capability-poisson).

## Cómo funciona

Para k muestras con nᵢ unidades inspeccionadas y dᵢ defectuosas en la muestra i:

```formula
p̄ = Σdᵢ / Σnᵢ
PPM defectuosas = p̄ × 1,000,000
Z del proceso = Φ⁻¹(1 − p̄)
```

La Z del proceso (a veces llamada Z de referencia) es la distancia, en desviaciones estándar, entre la media de un proceso normal y un solo límite de especificación que produciría la misma fracción defectuosa. Al dividirla entre 3 se obtiene un Ppk equivalente, que algunos reportes usan para poner características por atributos y por variables en la misma escala.

El intervalo de confianza de p̄ sale de la distribución binomial. Este artículo usa el intervalo exacto (Clopper-Pearson) sobre el conteo total. Los límites del intervalo se traducen directamente en límites para las PPM y para Z.

Un buen reporte de capacidad binomial también muestra:

- una [gráfica P](learn:p-chart) de la proporción defectuosa por muestra, porque la estimación solo predice el futuro si el proceso es estable;
- una gráfica de **% defectuoso acumulado**, que debería aplanarse conforme se juntan muestras; si todavía se mueve, necesitas más datos;
- una gráfica del % defectuoso contra el tamaño de muestra, para revisar que las muestras grandes y pequeñas se comporten igual.

## Ejemplo

Una línea de moldeo fabrica tapas de plástico. Cada día un inspector revisa 250 tapas de la línea en busca de piezas incompletas, rebaba y vetas de color, y cuenta las defectuosas. Veinte días:

| Día | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Defectuosas | 3 | 6 | 1 | 6 | 2 | 3 | 5 | 2 | 3 | 0 |

| Día | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Defectuosas | 4 | 3 | 2 | 4 | 2 | 3 | 1 | 2 | 2 | 2 |

En total, 56 de 5,000 tapas fueron defectuosas: p̄ = 56 / 5,000 = 0.0112, o 1.12%.

Los límites de la gráfica P son p̄ ± 3√(p̄(1 − p̄)/250): LCS = 3.12% y LCI = 0 (el valor inferior sería negativo). El día más alto es 2.4%, así que todos los días están dentro de los límites.

```chart
{"type": "control", "title": "Gráfica P de tapas, porcentaje defectuoso", "y": [1.2, 2.4, 0.4, 2.4, 0.8, 1.2, 2.0, 0.8, 1.2, 0.0, 1.6, 1.2, 0.8, 1.6, 0.8, 1.2, 0.4, 0.8, 0.8, 0.8], "center": 1.12, "ucl": 3.12, "lcl": 0, "xLabel": "Día", "yLabel": "Defectuosas (%)"}
```

El porcentaje defectuoso acumulado oscila al principio (1.8% después de dos días) y luego se asienta entre 1.1% y 1.3% aproximadamente a partir del día 10:

```chart
{"type": "lines", "title": "Porcentaje defectuoso acumulado", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "series": [{"name": "% defectuoso acumulado", "y": [1.2, 1.8, 1.333, 1.6, 1.44, 1.4, 1.486, 1.4, 1.378, 1.24, 1.273, 1.267, 1.231, 1.257, 1.227, 1.225, 1.176, 1.156, 1.137, 1.12]}], "xLabel": "Día", "yLabel": "Defectuosas (%)"}
```

| Estadístico | Estimación | Intervalo de confianza del 95% |
| --- | --- | --- |
| % defectuoso | 1.12% | 0.85% a 1.45% |
| PPM defectuosas | 11,200 | 8,471 a 14,520 |
| Z del proceso | 2.28 | 2.18 a 2.39 |

## Cómo interpretar los resultados

### En palabras sencillas

En 20 días, 56 de 5,000 tapas salieron malas, una tasa de 1.12%. Ningún día fue anormalmente malo, y el total acumulado se asentó después de unos diez días, así que 1.12% describe bien la línea. La tasa real todavía podría estar entre cerca de 0.85% y 1.45%, así que estos datos no pueden mostrar que la línea cumple una meta de menos de 1%. Para bajar la tasa, ordena los defectos por tipo y empieza por el más común.

### Los detalles

- **Primero, estabilidad.** La gráfica P no muestra puntos fuera de los límites, así que 1.12% describe bien lo que hace esta línea día con día, no un promedio de periodos buenos y malos.
- **Suficientes datos.** La curva acumulada ya se niveló, así que más días afinarían la estimación pero probablemente no la cambiarían mucho.
- **El intervalo importa.** Con 5,000 unidades, la tasa real podría estar entre 0.85% y 1.45%. Si la meta es "menos de 1%", estos datos no pueden confirmarlo, aunque algunos días se vean bien.
- **Z lo pone en una escala conocida.** Una Z del proceso de 2.28 corresponde a un Ppk equivalente de 0.76. Un proceso por variables capaz con Ppk 1.33 tiene una Z de 4 y unas 32 PPM más allá de un límite. Consulta [nivel sigma, PPM y DPMO](learn:sigma-level-ppm-dpmo) para las conversiones, incluida la convención del desplazamiento de 1.5σ.
- **Siguiente paso.** Un [diagrama de Pareto](learn:pareto-chart) de los tipos de defecto (pieza incompleta, rebaba, vetas) muestra por dónde empezar a bajar la tasa.

## Errores comunes

- **Usarlo para defectos en lugar de defectuosas.** Si cuentas cada rayón, un panel puede tener varios; esos son datos de Poisson.
- **Ignorar el tamaño de muestra.** Veinte muestras de 250 dan un intervalo de unos ±0.3 puntos porcentuales. Las tasas bajas de defectos requieren totales grandes: para ver una tasa de 0.1% con algo de confianza necesitas decenas de miles de unidades.
- **Reportar Z sin revisar la estabilidad.** Una Z del proceso calculada sobre un periodo con causas especiales no describe ninguna parte de él.
- **Mezclar métodos de inspección.** Un cambio de inspector, de iluminación o de criterio de aceptación cambia la tasa medida. Revisa primero la concordancia con un [análisis de concordancia de atributos](learn:attribute-agreement-analysis).

## Preguntas frecuentes

### ¿Qué diferencia hay entre la capacidad binomial y la de Poisson?

La capacidad binomial cuenta unidades defectuosas, cada una buena o mala, de un número conocido de inspeccionadas. La capacidad de Poisson cuenta defectos, que pueden ocurrir varias veces en una unidad o a lo largo de una longitud o un área.

### ¿Por qué el límite de control inferior es cero?

Porque p̄ − 3√(p̄(1 − p̄)/n) es negativo con esta p̄ y esta n, y una proporción no puede ser negativa. Con un límite inferior de cero, un día inusualmente bueno no puede aparecer como señal.

### ¿Cómo comparo el resultado con una meta?

Mira el intervalo de confianza. Si todo el intervalo está por debajo de la meta, los datos muestran que se cumple. Para una prueba formal, usa la [prueba de 1 proporción](learn:one-proportion-test).

### ¿Puedo calcular un Cpk con datos por atributos?

No directamente, porque no hay mediciones ni límites de especificación. El Ppk equivalente, la Z del proceso entre 3, es la comparación más cercana, y supone que un proceso normal con esa fracción defectuosa es una comparación justa.
