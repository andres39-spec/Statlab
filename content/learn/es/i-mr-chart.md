---
title: Gráfica I-MR: individuos y rango móvil explicados
description: Cómo hacer una gráfica I-MR para una medición a la vez, por qué σ es MR̄/1.128 y un ejemplo con lotes de pintura, límites calculados y un lote fuera de control.
slug: grafica-i-mr
category: control-charts
tools: stat.control-charts.individuals.i-mr
related: individuals-chart, moving-range-chart, xbar-r-chart, choosing-a-control-chart, special-cause-tests, capability-analysis-normal
updated: 2026-12-02
---

Una **gráfica I-MR** es un par de gráficas de control para datos que llegan de uno en uno: una medición por lote, por día o por turno. La gráfica I (de individuos) muestra cada valor contra límites a tres desviaciones estándar de la media. La gráfica MR (de rango móvil) muestra la diferencia entre valores consecutivos, lo que revela la variación a corto plazo y da la σ que usan ambas gráficas. Es la gráfica más usada para lotes químicos, resultados de laboratorio y cualquier proceso donde los subgrupos no tienen sentido.

## En palabras sencillas

Cuando un proceso da un valor a la vez, como una lectura por lote o por día, una gráfica I-MR lo vigila. La gráfica de arriba muestra cada valor con dos líneas que marcan hasta dónde llega la variación ordinaria de un lote a otro. La de abajo muestra cuánto saltó cada valor respecto al anterior. Un punto más allá de una línea, o un patrón sospechoso, dice que algo cambió y vale la pena investigarlo; todo lo demás es ruido ordinario que conviene dejar en paz.

## Cuándo usarla

- Cada dato es una sola medición: una viscosidad por lote, un análisis por lote, una lectura diaria de un medidor de servicios.
- Las mediciones son lentas o caras, así que tomar varias por muestra no es práctico.
- El proceso es homogéneo en un momento dado: lecturas repetidas del mismo lote solo diferirían por el error de medición, así que un subgrupo no aportaría nada.

Si puedes tomar varias piezas juntas, una [gráfica Xbarra-R](learn:xbar-r-chart) es más sensible a los corrimientos. Para conteos de defectos o de defectuosos, usa una gráfica por atributos como la [gráfica P](learn:p-chart) o la [gráfica C](learn:c-chart). Los artículos de la [gráfica de individuos](learn:individuals-chart) y de la [gráfica de rango móvil](learn:moving-range-chart) profundizan en cada mitad.

## Cómo funciona

Para los valores x₁ a xₙ, calcula los rangos móviles MRᵢ = |xᵢ − xᵢ₋₁| (hay n − 1), su promedio MR̄ y la media x̄.

La desviación estándar a corto plazo sale del rango móvil promedio, dividido entre d₂ para subgrupos de 2:

```formula
σ̂ = MR̄ / 1.128
```

La gráfica de individuos:

```formula
LCS = x̄ + 3σ̂ = x̄ + 2.66 MR̄    LC = x̄    LCI = x̄ − 3σ̂
```

La gráfica de rango móvil:

```formula
LCS = 3.267 MR̄    LC = MR̄    LCI = 0
```

El rango móvil se usa a propósito en lugar de la desviación estándar total. Los corrimientos y las tendencias inflan la desviación estándar total, lo que ensancha los límites y esconde justo los cambios que quieres ver. Las diferencias consecutivas se afectan mucho menos.

En la gráfica I aplica las ocho [pruebas de causas especiales](learn:special-cause-tests). En la gráfica MR usa solo la prueba 1: cada rango móvil comparte un valor con el siguiente, así que las rachas en la gráfica MR no son independientes.

## Ejemplo

Una planta de pinturas produce lotes de 2,000 L de pintura vinílica para interiores. La viscosidad de cada lote, en unidades Krebs (KU), se mide antes de envasar; el objetivo es 95 KU. Los últimos 25 lotes:

| Lotes 1–5 | 6–10 | 11–15 | 16–20 | 21–25 |
| --- | --- | --- | --- | --- |
| 94.1, 95.9, 96.6, 96.5, 97.7 | 94.4, 95.8, 94.5, 92.9, 93.9 | 95.2, 93.6, 94.7, 96.7, 95.9 | 95.9, 89.0, 94.7, 92.2, 96.5 | 92.7, 95.3, 94.8, 95.2, 95.4 |

La media es x̄ = 94.804 KU. Los 24 rangos móviles suman 46.1, así que MR̄ = 1.921 KU y σ̂ = 1.921 / 1.128 = 1.703 KU.

- Gráfica I: LCS = 94.804 + 3 × 1.703 = 99.91 KU; LCI = 89.70 KU.
- Gráfica MR: LCS = 3.267 × 1.921 = 6.28 KU (StatLab, que parte de MR̄ sin redondear, da 6.274).

```chart
{"type": "control", "title": "Gráfica de individuos de la viscosidad de la pintura", "y": [94.1, 95.9, 96.6, 96.5, 97.7, 94.4, 95.8, 94.5, 92.9, 93.9, 95.2, 93.6, 94.7, 96.7, 95.9, 95.9, 89.0, 94.7, 92.2, 96.5, 92.7, 95.3, 94.8, 95.2, 95.4], "center": 94.8, "ucl": 99.91, "lcl": 89.7, "xLabel": "Lote", "yLabel": "Viscosidad (KU)"}
```

```chart
{"type": "control", "title": "Gráfica de rango móvil de la viscosidad de la pintura", "y": [1.8, 0.7, 0.1, 1.2, 3.3, 1.4, 1.3, 1.6, 1.0, 1.3, 1.6, 1.1, 2.0, 0.8, 0.0, 6.9, 5.7, 2.5, 4.3, 3.8, 2.6, 0.5, 0.4, 0.2], "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25"], "center": 1.921, "ucl": 6.28, "lcl": 0, "xLabel": "Lote", "yLabel": "Rango móvil (KU)"}
```

El lote 17 (89.0 KU) queda bajo el límite inferior, y el rango móvil que llega a él (6.9 KU) supera el límite de la gráfica MR. El registro del lote muestra que se omitió un saco de espesante durante la carga. Después de corregir el lote y cambiar la lista de verificación de carga, el lote 17 se quita y los límites se recalculan con los otros 24 lotes: x̄ = 95.046 KU, MR̄ = 1.509 KU, σ̂ = 1.337 KU, límites de la gráfica I de 91.03 a 99.06 KU y LCS de la gráfica MR de 4.93 KU.

## Cómo interpretar los resultados

### En palabras sencillas

El lote 17, con 89.0 unidades Krebs, cae debajo de la línea inferior, y el salto hacia él también es más grande de lo ordinario. El registro del lote mostró que faltó una bolsa de espesante. Una vez corregido el lote y cambiada la lista de verificación de carga, el lote 17 se dejó fuera y las líneas se calcularon de nuevo con los otros 24 lotes: los lotes ordinarios ahora van de unas 91.0 a 99.1 unidades Krebs alrededor de un promedio de 95.0, justo en el objetivo de 95. Usa estas nuevas líneas para los próximos lotes, e investiga cualquier punto fuera de ellas o cualquier racha larga de un lado.

### Los detalles

- **Lee primero la gráfica MR.** Un rango móvil arriba de su límite marca un salto repentino. Un valor inusual crea dos rangos móviles grandes, el de entrada y el de salida, como en los lotes 17 y 18 de este ejemplo.
- **Un punto fuera de los límites de la gráfica I** es un resultado inusual aislado. Revisa el registro de ese lote o de ese día.
- **Rachas y tendencias en la gráfica I** (pruebas 2, 3, 5 y 6) muestran cambios graduales: una materia prima que se desvía, un instrumento que envejece, un efecto de temporada.
- **σ̂ es la desviación estándar a corto plazo.** Es la que usas para Cp y Cpk en un [análisis de capacidad](learn:capability-analysis-normal) de valores individuales. Aquí era 1.70 KU antes de la limpieza, mientras que la desviación estándar total de los 25 lotes era 1.80 KU.

Pruébalo: mueve los controles para desplazar la media del proceso, ampliar su dispersión o agregar una deriva lenta, y observa qué puntos marca la gráfica.

```demo
{"type": "control-shift", "title": "Desgaste de la herramienta: una deriva lenta en una gráfica de individuales", "mean": 12.5, "sigma": 0.02, "drift": 0.1, "unit": "mm", "xLabel": "Pieza", "yLabel": "Diámetro del barreno (mm)"}
```

## Errores comunes

- **Usar la desviación estándar total para los límites.** Trata los corrimientos como ruido y ensancha los límites.
- **Graficar los datos fuera del orden en el tiempo.** Los rangos móviles solo tienen sentido entre valores consecutivos. Ordenar los datos destruye la gráfica.
- **Ignorar una fuerte falta de normalidad.** La gráfica I es más sensible a la asimetría que una gráfica Xbarra, porque no promedia. Con datos asimétricos, como tiempos o niveles de impurezas, revisa primero la forma y considera una transformación.
- **Datos autocorrelacionados.** Las lecturas tomadas cada pocos segundos de un proceso continuo suelen parecerse mucho entre sí. Entonces MR̄ queda demasiado pequeño y la gráfica muestra falsas alarmas. Muestrea con menos frecuencia o usa un modelo de series de tiempo.

## Preguntas frecuentes

### ¿Por qué se divide el rango móvil entre 1.128?

1.128 es d₂ para subgrupos de dos: el rango esperado de dos valores de una distribución normal con σ = 1. Dividir MR̄ entre ese número convierte el rango móvil promedio en una estimación de σ.

### ¿De dónde sale 2.66?

Es 3 / 1.128. Multiplicar MR̄ por 2.66 da en un solo paso la distancia de la línea central a cada límite.

### ¿Cuántos valores necesito?

Al menos 20 a 25 para tener límites confiables. Puedes empezar con menos y recalcular conforme llegan datos, pero trata los primeros límites como provisionales.

### ¿Qué diferencia hay entre una gráfica I-MR y una gráfica de corridas?

Una [gráfica de corridas](learn:run-chart) muestra los datos con una línea en la mediana y busca rachas; no tiene límites de control. La gráfica I-MR agrega límites basados en la variación a corto plazo, así que puede decir cuándo un solo punto es inusual.
