---
title: Capacidad entre/dentro: Cpk cuando los subgrupos se desplazan
description: Cómo la capacidad entre/dentro suma la variación entre subgrupos (rollos, lotes, ajustes) a σ dentro, con un ejemplo de espesor de recubrimiento.
slug: capacidad-entre-dentro
category: capability
tools: stat.quality.capability.between-within
related: i-mr-r-s-chart, capability-analysis-normal, capability-batch, cp-cpk-pp-ppk, xbar-r-chart
updated: 2026-12-02
---

Un **análisis de capacidad entre/dentro** es un estudio de capacidad para procesos en los que las medias de los subgrupos varían más de lo que explica la variación dentro de un subgrupo, y esa variación adicional es parte permanente del proceso. Estima una desviación estándar entre subgrupos y otra dentro de subgrupos, las combina en σ_E/D y calcula Cp y Cpk con esa σ combinada. Sin él, el Cpk de siempre contaría solo la parte dentro y exageraría la capacidad.

## En palabras sencillas

En algunos procesos cada lote o rollo sale un poco distinto, y esa diferencia es una parte permanente y normal del proceso, no un problema que vaya a desaparecer. Un análisis de capacidad entre/dentro cuenta los dos tipos de variación, dentro de un rollo y de un rollo a otro, al juzgar qué tan bien cabe el producto dentro de la especificación. Contar solo la variación dentro de un rollo haría que el proceso se viera mejor de lo que reciben los clientes.

## Cuándo usarlo

- Cada subgrupo viene de un rollo, lote, ajuste de molde, lote de materia prima o bobina diferente, y estos difieren un poco entre sí de forma natural.
- Una [gráfica Xbarra](learn:xbar-r-chart) muestra muchos puntos fuera de sus límites, pero las medias de los subgrupos son estables en el tiempo en una gráfica de individuos. La [gráfica I-MR-R/S](learn:i-mr-r-s-chart) es la gráfica de control que corresponde a este análisis.
- El Cpk dentro de subgrupos se ve excelente y, aun así, fallan piezas con el cliente.
- Si las medias de los subgrupos derivan o saltan de forma impredecible, corrige primero la estabilidad; este análisis supone que la variación entre subgrupos también es estable.

## Cómo funciona

El análisis separa la variación en dos partes y luego las vuelve a sumar:

1. **σ dentro** (σ_D), a partir de la variación dentro de cada subgrupo: la desviación estándar combinada, o R̄/d₂ o S̄/c₄.
2. **Variación de las medias de los subgrupos.** Toma los rangos móviles de medias consecutivas; su promedio dividido entre 1.128 estima σ_x̄, la desviación estándar de una media de subgrupo.
3. **σ entre** (σ_E). Una media de subgrupo varía por las diferencias entre subgrupos y porque promedia solo n valores, lo que aporta σ_D²/n. Al quitar esa parte:

```formula
σ_E² = máx(0, σ_x̄² − σ_D² / n)
σ_E/D = √(σ_E² + σ_D²)
```

4. **Índices.** Cp y Cpk usan σ_E/D en las fórmulas de siempre: Cp = (LES − LEI)/(6σ_E/D), Cpk = mín(LES − x̄, x̄ − LEI)/(3σ_E/D). Pp y Ppk siguen usando la desviación estándar muestral general.

## Ejemplo

Una línea de recubrimiento continuo pinta acero galvanizado. La película de pintura debe medir de 22 a 28 µm de espesor. De cada uno de 10 rollos consecutivos, un técnico corta una muestra de la cola y toma tres lecturas (µm):

| Rollo | Lectura 1 | Lectura 2 | Lectura 3 | Media |
| --- | --- | --- | --- | --- |
| 1 | 25.6 | 25.9 | 25.2 | 25.567 |
| 2 | 26.0 | 25.8 | 26.3 | 26.033 |
| 3 | 25.6 | 25.5 | 25.2 | 25.433 |
| 4 | 24.0 | 24.1 | 24.0 | 24.033 |
| 5 | 26.8 | 26.6 | 24.8 | 26.067 |
| 6 | 24.8 | 25.6 | 25.5 | 25.300 |
| 7 | 24.9 | 24.9 | 25.9 | 25.233 |
| 8 | 25.3 | 25.6 | 26.8 | 25.900 |
| 9 | 26.0 | 26.0 | 25.4 | 25.800 |
| 10 | 24.7 | 25.6 | 25.6 | 25.300 |

La media general es 25.467 µm. La desviación estándar combinada dentro de los rollos es σ_D = 0.547. Con límites calculados a partir de esa variación dentro (x̄ ± 3σ_D/√3, de 24.52 a 26.41), la gráfica de medias por rollo ya muestra que los rollos difieren más que las lecturas dentro de un rollo: el rollo 4 cae debajo del límite inferior.

```chart
{"type": "control", "title": "Medias por rollo con límites de la variación dentro del rollo", "y": [25.567, 26.033, 25.433, 24.033, 26.067, 25.3, 25.233, 25.9, 25.8, 25.3], "center": 25.467, "ucl": 26.414, "lcl": 24.52, "xLabel": "Rollo", "yLabel": "Espesor medio (µm)"}
```

Los nueve rangos móviles de las medias promedian 0.733, así que σ_x̄ = 0.733 / 1.12838 = 0.650. Entonces σ_E² = 0.650² − 0.547²/3 = 0.323, σ_E = 0.568 y σ_E/D = √(0.568² + 0.547²) = 0.788. La desviación estándar general de las 30 lecturas es 0.730.

| Base | σ | Cp o Pp | Cpk o Ppk | PPM esperadas |
| --- | --- | --- | --- | --- |
| Solo dentro | 0.547 | 1.83 | 1.54 | 2 |
| Entre/dentro | 0.788 | 1.27 | 1.07 | 662 |
| General | 0.730 | 1.37 | 1.16 | 260 |

Una gráfica de individuos de las medias por rollo (límites de 23.52 a 27.42) y una gráfica de rango móvil (límite superior 2.40, rango móvil más grande 2.03) no muestran causas especiales, y la gráfica de rangos de las lecturas dentro de cada rollo también está bajo control. Las diferencias de rollo a rollo son estables, así que pertenecen a la estimación de capacidad.

## Cómo interpretar los resultados

### En palabras sencillas

Dentro de un rollo la pintura es muy pareja, pero los rollos difieren entre sí más o menos otro tanto. Contando solo la variación dentro de un rollo, el índice es 1.54; contando los dos tipos, es 1.07, abajo de la meta usual de 1.33, con unas 662 piezas por millón esperadas fuera de la especificación. Esa segunda cifra es la que ve el cliente. Trabaja en lo que hace diferentes a los rollos, como la velocidad de la línea o la viscosidad de la pintura, y centra el espesor, que va 0.47 micrómetros arriba del centro de la tolerancia.

### Los detalles

- **El Cpk solo dentro engaña.** Con 1.54 describe un proceso que nunca cambia de rollo. La producción real sí cambia, y el Cpk entre/dentro de 1.07 es lo que verá el cliente.
- **La mitad de la varianza está entre rollos.** σ_E² (0.323) es un poco mayor que σ_D² (0.299). Reducir las diferencias de rollo a rollo (capa de zinc de entrada, velocidad de la línea, viscosidad de la pintura por lote) vale tanto como reducir la variación dentro de un rollo.
- **Entre/dentro contra general.** Ambas estiman la dispersión total del proceso y deberían ser parecidas; aquí son 0.788 y 0.730. La estimación entre/dentro se apoya en solo nueve rangos móviles, así que se esperan diferencias de este tamaño.
- **Decide sobre el objetivo.** La media (25.47) está 0.47 µm por encima de la mitad de la tolerancia; centrarla subiría Cpk de 1.07 a Cp = 1.27, todavía por debajo de 1.33.

## Errores comunes

- **Reportar el Cpk dentro porque es el predeterminado.** Si los subgrupos son rollos o lotes, la variación entre subgrupos es parte de lo que embarcas.
- **Usarlo para justificar la inestabilidad.** Entre/dentro supone que la variación de rollo a rollo es aleatoria y estable. Una tendencia o un escalón repentino en las medias es una causa especial, no "variación entre".
- **Muy pocos subgrupos.** σ_E se basa en los rangos móviles de las medias. Con 10 subgrupos es aproximada; 25 o más dan una estimación mucho mejor.
- **Subgrupos que mezclan fuentes.** Si un subgrupo tiene lecturas de dos rollos, σ dentro crece, σ entre se reduce y la separación pierde sentido.

## Preguntas frecuentes

### ¿En qué se diferencia de Ppk?

Ppk usa la desviación estándar general de todos los valores, que también incluye la variación entre y dentro. El Cpk entre/dentro construye ese mismo total a partir de sus partes, con los rangos móviles de las medias, así que le afectan menos las derivas lentas y muestra cuánto aporta cada parte.

### ¿Y si σ_x̄² es menor que σ_D²/n?

Entonces las medias de los subgrupos no varían más de lo que predice el simple promedio, el componente entre se fija en 0 y σ_E/D es igual a σ_D. Aplica la capacidad dentro de siempre.

### ¿Qué gráfica de control va con este análisis?

La gráfica I-MR-R/S: una gráfica de individuos y una de rango móvil de las medias de los subgrupos, más una gráfica R o S de la variación dentro de los subgrupos.

### ¿Puedo usarlo con lotes medidos al mismo tiempo, no en secuencia?

El método de rangos móviles supone que los subgrupos están en orden de tiempo. Para lotes sin un orden natural, un enfoque de componentes de varianza, como en la [capacidad por lotes](learn:capability-batch), se ajusta mejor.
