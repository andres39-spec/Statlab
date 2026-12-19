---
title: Capacidad de Poisson: defectos por unidad (DPU) explicados
description: Cómo medir la capacidad cuando cuentas defectos: DPU con intervalo de confianza exacto, gráfica U y rendimiento a la primera, con un ejemplo de soldadura.
slug: capacidad-de-poisson
category: capability
tools: stat.quality.capability.poisson
related: u-chart, c-chart, capability-binomial, sigma-level-ppm-dpmo, one-sample-poisson-rate-test, poisson-goodness-of-fit-test
updated: 2026-12-02
---

Un **análisis de capacidad de Poisson** mide la capacidad de un proceso cuando cuentas defectos en lugar de medir una dimensión. Una unidad puede tener cero, uno o varios defectos, y el análisis estima el promedio de defectos por unidad (DPU), le da un intervalo de confianza y revisa con una gráfica U y una gráfica acumulada que el proceso haya sido estable y que la estimación se haya asentado. Es el equivalente, para conteos, de un análisis de capacidad para mediciones.

## En palabras sencillas

Cuando cuentas fallas, como soldaduras malas en una tarjeta, una unidad puede tener ninguna, una o varias. Un análisis de capacidad de Poisson juzga qué tan bien cabe un proceso así en su meta: calcula el número promedio de fallas por unidad, con un rango para el promedio real, y lo convierte en cifras de piso, como cuántas unidades salen sin ninguna falla. Primero revisa que la tasa de fallas se mantuvo estable de un día a otro y que se juntaron suficientes datos para que el promedio acumulado se asiente.

## Cuándo usarlo

- Cuentas fallas en cada unidad o en cada área de inspección: defectos de soldadura por tarjeta, defectos de pintura por carrocería, nudos por metro cuadrado de tela, errores por factura.
- Una unidad con varios defectos cuenta más que una con uno, así que separar en defectuosa/buena perdería información.
- Los defectos ocurren de forma independiente entre sí a una tasa promedio constante, que es lo que supone la distribución de Poisson. Una [prueba de bondad de ajuste para Poisson](learn:poisson-goodness-of-fit-test) lo revisa.
- Si cada unidad solo es buena o mala, usa la [capacidad binomial](learn:capability-binomial).

## Cómo funciona

Para k muestras, donde la muestra i abarca nᵢ unidades (o área, o longitud) y contiene cᵢ defectos:

```formula
DPU = Σcᵢ / Σnᵢ
```

El intervalo de confianza exacto de la tasa usa la distribución chi-cuadrada. Con C = Σcᵢ defectos en total y N = Σnᵢ unidades, el intervalo del 95% es:

```formula
inferior = χ²₀.₀₂₅(2C) / (2N)
superior = χ²₀.₉₇₅(2C + 2) / (2N)
```

donde χ²ₚ(ν) es el cuantil p de la distribución chi-cuadrada con ν grados de libertad.

Del modelo de Poisson salen dos conversiones útiles:

- El **rendimiento a la primera**, la proporción de unidades sin defectos, es e^(−DPU).
- Los **DPMO**, defectos por millón de oportunidades, son el DPU dividido entre el número de oportunidades de defecto por unidad, por 10⁶. Contar oportunidades es una convención que debes definir y mantener fija; consulta [nivel sigma, PPM y DPMO](learn:sigma-level-ppm-dpmo).

Un reporte completo agrega una [gráfica U](learn:u-chart) de los defectos por unidad en cada muestra, para mostrar la estabilidad, y una gráfica de DPU acumulado, que debería nivelarse.

## Ejemplo

Una línea de soldadura por ola arma una tarjeta controladora con 120 uniones soldadas. Cada día, un inspector examina 40 tarjetas con aumento y cuenta todos los defectos de soldadura (puentes, llenado insuficiente, huecos). La meta del cliente es un DPU menor que 0.20. Veinte días:

| Día | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Defectos | 8 | 5 | 4 | 8 | 7 | 6 | 8 | 7 | 4 | 8 |

| Día | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Defectos | 6 | 5 | 5 | 5 | 9 | 5 | 9 | 3 | 10 | 5 |

Hay 127 defectos en 800 tarjetas, así que DPU = 127 / 800 = 0.159.

Los límites de la gráfica U son DPU ± 3√(DPU/40): LCS = 0.348 y LCI = 0. El día más alto es 10/40 = 0.250, así que todos los días están dentro de los límites.

```chart
{"type": "control", "title": "Gráfica U de defectos de soldadura por tarjeta", "y": [0.2, 0.125, 0.1, 0.2, 0.175, 0.15, 0.2, 0.175, 0.1, 0.2, 0.15, 0.125, 0.125, 0.125, 0.225, 0.125, 0.225, 0.075, 0.25, 0.125], "center": 0.159, "ucl": 0.348, "lcl": 0, "xLabel": "Día", "yLabel": "Defectos por tarjeta"}
```

El DPU acumulado empieza en 0.200, baja a 0.142 en el día 3 y se queda entre 0.15 y 0.17 desde el día 4:

```chart
{"type": "lines", "title": "Defectos por tarjeta acumulados", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "series": [{"name": "DPU acumulado", "y": [0.2, 0.1625, 0.1417, 0.1562, 0.16, 0.1583, 0.1643, 0.1656, 0.1583, 0.1625, 0.1614, 0.1583, 0.1558, 0.1536, 0.1583, 0.1562, 0.1603, 0.1556, 0.1605, 0.1588]}], "xLabel": "Día", "yLabel": "Defectos por tarjeta"}
```

Con C = 127 y N = 800, los cuantiles chi-cuadrada dan un intervalo del 95% de 0.132 a 0.189 defectos por tarjeta.

| Estadístico | Estimación | Intervalo de confianza del 95% |
| --- | --- | --- |
| DPU | 0.159 | 0.132 a 0.189 |
| Rendimiento a la primera, e^(−DPU) | 85.3% | 82.8% a 87.6% |
| DPMO (120 uniones por tarjeta) | 1,323 | 1,103 a 1,574 |

## Cómo interpretar los resultados

### En palabras sencillas

Las tarjetas promediaron 0.159 defectos cada una, 127 defectos en 800 tarjetas, y ningún día fue anormal. Incluso el extremo alto del rango para el promedio real, 0.189, está abajo de la meta del cliente de 0.20, así que la línea cumple la meta. En términos de piso, unas 85 tarjetas de cada 100 salen sin defectos de soldadura y unas 15 necesitan retoque. Para mejorar, separa los defectos por tipo y por ubicación; casi siempre unas cuantas soldaduras causan la mayoría.

### Los detalles

- **Proceso estable.** Ningún día cae fuera de los límites de la gráfica U, así que el DPU describe la línea tal como trabaja, no una mezcla de días buenos y malos.
- **Se cumple la meta.** Todo el intervalo de confianza (hasta 0.189) queda por debajo de la meta de 0.20, así que estos datos respaldan la afirmación, no solo la estimación puntual.
- **El rendimiento le dice al piso qué significa.** Unas 85 de cada 100 tarjetas pasan sin ningún defecto de soldadura; unas 15 van a retoque.
- **Los DPMO dependen del conteo de oportunidades.** Contar 120 uniones por tarjeta da 1,323 DPMO. Contar cada unión como dos oportunidades (puente y llenado) lo reduciría a la mitad sin ningún cambio en la línea, así que siempre indica la definición.
- **Siguiente paso.** Separa los defectos por tipo y por ubicación en la tarjeta; un [diagrama de Pareto](learn:pareto-chart) o una [gráfica de concentración](learn:concentration-chart) suelen mostrar que unas pocas uniones causan la mayoría.

## Errores comunes

- **Tratar las defectuosas como defectos.** Si solo registras si una tarjeta necesitó retrabajo, tienes datos binomiales y la tasa de Poisson saldrá mal.
- **Ignorar la sobredispersión.** Cuando los defectos se agrupan (un mal ajuste del crisol afecta un día entero), los conteos varían más de lo que predice Poisson, muchos días quedan fuera de los límites de la gráfica U y el intervalo de confianza sale demasiado angosto. Una [gráfica U′ de Laney](learn:laney-u-chart) y una prueba de bondad de ajuste ayudan a diagnosticarlo.
- **Comparar DPMO entre plantas con distintos conteos de oportunidades.** Mejor compara el DPU del mismo producto.
- **Cambiar el tamaño de la unidad sin decirlo.** Si unos días se inspeccionan 40 tarjetas y otros 20, los límites de la gráfica U deben variar con el tamaño de muestra; usar un solo límite fijo juzga mal las muestras pequeñas.

## Preguntas frecuentes

### ¿Qué diferencia hay entre DPU y PPM?

El DPU cuenta defectos por unidad, y una unidad puede tener varios. Las PPM cuentan unidades defectuosas por millón. Un DPU de 0.159 corresponde a una proporción de tarjetas con al menos un defecto de 1 − e^(−0.159) = 14.7%, o 147,000 PPM defectuosas.

### ¿Puede cambiar el área de cada muestra?

Sí. Usa el área o la longitud como nᵢ (por ejemplo, metros cuadrados de tela). El DPU se vuelve defectos por metro cuadrado, y los límites de la gráfica U varían con el área de cada muestra.

### ¿Cuántos defectos necesito para una buena estimación?

La precisión depende del conteo total C, no del número de unidades. Con 127 defectos el intervalo va de un 17% por debajo a un 19% por encima de la estimación; con 30 defectos iría de un 33% por debajo a un 43% por encima.

### ¿Por qué se usa la distribución chi-cuadrada para un intervalo de Poisson?

Porque las probabilidades acumuladas de Poisson se pueden escribir de forma exacta en términos de la distribución chi-cuadrada. La fórmula de arriba da el intervalo exacto sin aproximación normal, lo que importa cuando el conteo total es pequeño.
