---
title: Gráfica R (gráfica de rangos): cómo vigilar la dispersión
description: Qué muestra una gráfica de rangos, cómo D₃ y D₄ fijan sus límites, cómo R̄/d₂ estima σ y un ejemplo con pasta de soldar donde un rango señala un problema.
slug: grafica-r
category: control-charts
tools: stat.control-charts.subgroups.r
related: xbar-r-chart, s-chart, moving-range-chart, special-cause-tests, gage-rr-crossed
updated: 2026-12-02
---

Una **gráfica R**, o gráfica de rangos, muestra el rango de cada subgrupo (su valor más grande menos el más pequeño) a lo largo del tiempo. Vigila la dispersión a corto plazo de un proceso: si las piezas hechas al mismo tiempo se mantienen tan parecidas como de costumbre. Es la mitad inferior de la [gráfica Xbarra-R](learn:xbar-r-chart), y se lee primero, porque los límites de Xbarra dependen de ella.

## En palabras sencillas

Mide unas cuantas piezas hechas en el mismo momento y diferirán un poco; la distancia entre la más grande y la más chica es su rango. Esta gráfica traza ese rango para cada grupo pequeño a lo largo del tiempo, con líneas que marcan qué tan grande suele ser de forma ordinaria. Vigila la uniformidad, no el promedio: si las piezas hechas juntas siguen tan parecidas como de costumbre. Léela antes de la gráfica de promedios, porque las líneas de esa gráfica se construyen con estos rangos.

## Cuándo usarla

- Mides una característica continua en subgrupos racionales pequeños (2 a 9 valores hechos juntos) y quieres saber si la variación dentro de los subgrupos es estable.
- La media se ajusta de forma rutinaria (un objetivo de llenado, un desplazamiento de impresión) y lo que debes vigilar es la consistencia.
- Necesitas una estimación estable de σ para una gráfica Xbarra o un estudio de capacidad, y quieres comprobar que la dispersión no cambió durante la toma de datos.
- Revisas las mediciones repetidas de un evaluador en un [estudio R&R](learn:gage-rr-crossed): la gráfica de rangos muestra si el instrumento y la persona miden de forma consistente.

Para subgrupos de 10 o más, usa la [gráfica S](learn:s-chart). Para un valor a la vez, la [gráfica de rango móvil](learn:moving-range-chart) cumple el mismo papel.

## Cómo funciona

Para cada uno de los m subgrupos, calcula Rᵢ = máx − mín. El rango promedio R̄ es la línea central, y los límites son

```formula
LCS = D₄R̄    LC = R̄    LCI = D₃R̄
```

Las constantes vienen de la distribución del rango de n valores normales: d₂ es su media y d₃ su desviación estándar, ambas para σ = 1. Así, R̄/d₂ estima σ, y los límites quedan en R̄ ± 3d₃(R̄/d₂), lo que da D₃ = 1 − 3d₃/d₂ (se fija en 0 si sale negativo) y D₄ = 1 + 3d₃/d₂.

| n | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| d₂ | 1.128 | 1.693 | 2.059 | 2.326 | 2.534 | 2.704 | 2.847 | 2.970 | 3.078 |
| D₃ | 0 | 0 | 0 | 0 | 0 | 0.076 | 0.136 | 0.184 | 0.223 |
| D₄ | 3.267 | 2.574 | 2.282 | 2.114 | 2.004 | 1.924 | 1.864 | 1.816 | 1.777 |

```formula
σ̂ = R̄ / d₂
```

Aplica las pruebas 1 a 4 de las [pruebas de causas especiales](learn:special-cause-tests): un punto fuera de los límites, 9 seguidos de un lado, 6 seguidos en aumento o en descenso, y 14 alternados. Las pruebas de zonas (5 a 8) suponen una distribución simétrica, y los rangos son asimétricos hacia la derecha.

## Ejemplo

Una máquina de inspección de pasta de soldar mide la altura de la pasta en una almohadilla de referencia de una tarjeta electrónica. El esténcil tiene 120 µm de espesor. Cada 15 minutos el ingeniero registra las alturas de 5 tarjetas consecutivas. Los 20 rangos de los subgrupos (µm) fueron:

| 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 9, 4, 5, 5, 16 | 9, 12, 10, 5, 6 | 7, 9, 5, 10, 8 | 32, 11, 6, 5, 10 |

R̄ = 184 / 20 = 9.2 µm. Con n = 5, D₄ = 2.114 y D₃ = 0:

- LCS = 2.114 × 9.2 = 19.45 µm.
- LCI = 0.
- σ̂ = 9.2 / 2.326 = 3.96 µm.

```chart
{"type": "control", "title": "Gráfica R de la altura de la pasta de soldar", "y": [9.0, 4.0, 5.0, 5.0, 16.0, 9.0, 12.0, 10.0, 5.0, 6.0, 7.0, 9.0, 5.0, 10.0, 8.0, 32.0, 11.0, 6.0, 5.0, 10.0], "center": 9.2, "ucl": 19.45, "lcl": 0, "xLabel": "Subgrupo", "yLabel": "Rango (µm)"}
```

El subgrupo 16 tiene un rango de 32 µm, muy por encima del límite. Sus cinco alturas fueron 124, 119, 92, 120 y 118 µm: una tarjeta recibió muy poca pasta. La limpieza inferior del esténcil se había saltado dos ciclos y la abertura estaba parcialmente tapada. Después de corregir el intervalo de limpieza, el subgrupo 16 sale de la base: R̄ = 8.0 µm, LCS = 16.91 µm y σ̂ = 8.0 / 2.326 = 3.44 µm. Un solo subgrupo malo había inflado σ̂ un 15%.

## Cómo interpretar los resultados

### En palabras sencillas

El rango típico de altura de pasta entre cinco tarjetas es de 9.2 micrómetros, y un grupo, el número 16, salta a 32, muy por encima de su línea superior. Sus valores crudos muestran por qué: una tarjeta recibió muy poca pasta, porque se saltó una limpieza del esténcil y una abertura estaba tapada. Una vez corregido el programa de limpieza, ese grupo se deja fuera y las líneas se vuelven a calcular: el rango típico es de 8.0 micrómetros. Un solo grupo malo había hecho que el proceso pareciera 15% más disperso de lo que es. Si siguen apareciendo rangos de cero, revisa que el medidor lea con suficiente detalle.

### Los detalles

- **Un punto arriba del LCS** significa que al menos un valor de ese subgrupo quedó lejos de los demás. Revisa los valores originales: muchas veces el culpable es una sola pieza, como aquí.
- **Una racha de 9 arriba de la línea central** indica que la dispersión creció de forma sostenida: desgaste, un sujetador flojo, una nueva fuente de material.
- **Una racha de 9 abajo de la línea central** indica que la dispersión bajó. Es buena noticia si cambiaste algo a propósito; confírmalo y recalcula los límites.
- **Rangos de 0** que se repiten suelen indicar que la resolución del instrumento es demasiado gruesa para el proceso. Una [revisión de resolución de datos](learn:chunky-data-check) te dice si las mediciones tienen resolución suficiente.

## Errores comunes

- **Leer la gráfica Xbarra antes que la gráfica R.** Si la gráfica R está fuera de control, los límites de Xbarra calculados con R̄ están mal.
- **Esperar un límite inferior con subgrupos pequeños.** Con n ≤ 6 el LCI es 0, así que un solo punto no puede mostrar menos dispersión; solo una racha puede.
- **Subgrupos racionales que no lo son.** Si los 5 valores vienen de cabezales, boquillas o cavidades distintas, R mide las diferencias entre ellos, no el ruido a corto plazo.
- **Usar el rango con subgrupos de 10 o más.** El rango ignora los valores intermedios y pierde eficiencia; ahí es mejor la gráfica S.

## Preguntas frecuentes

### ¿Por qué se usa el rango y no la desviación estándar?

Es fácil de calcular a mano en planta, y con subgrupos de hasta unos 9 valores estima σ casi tan bien como la desviación estándar. Antes de que las calculadoras fueran comunes, eso importaba mucho.

### ¿Se puede usar la gráfica R sola?

Sí, cuando la media se controla por separado o cuando la consistencia es lo principal. Aun así, casi siempre se usa junto con una gráfica Xbarra para ver tanto el centro como la dispersión.

### ¿Qué significa d₂?

d₂ es el rango promedio de n valores tomados de una distribución normal con desviación estándar 1. Dividir R̄ entre d₂ convierte el rango promedio en una estimación de la desviación estándar del proceso.

### ¿Por qué no debo usar las pruebas de zonas de 1σ y 2σ en una gráfica R?

Esas pruebas suponen que los puntos tienen la misma probabilidad de caer en zonas equivalentes arriba y abajo de la línea central. Los rangos están acotados en cero y son asimétricos hacia la derecha, así que las zonas no tienen esas probabilidades y las pruebas darían alarmas engañosas.
