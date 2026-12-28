---
title: Estudio R&R cruzado del sistema de medición: método ANOVA
description: Cómo un estudio R&R cruzado separa la variación en repetibilidad, reproducibilidad y piezas, con %VE, %Tolerancia y ndc calculados por ANOVA.
slug: estudio-rr-cruzado
category: msa
tools: stat.quality.gage.crossed
related: measurement-system-analysis-explained, gage-study-worksheet, gage-run-chart, gage-rr-nested, emp-crossed, gage-rr-expanded
updated: 2026-12-02
---

Un **estudio R&R cruzado del sistema de medición** mide qué parte de la variación que ves viene del sistema de medición y no de las piezas. Varios operadores miden cada uno las mismas piezas varias veces, en orden aleatorio. El análisis separa la variación en **repetibilidad** (el instrumento midiendo otra vez la misma pieza), **reproducibilidad** (diferencias entre operadores) y variación **de pieza a pieza**, y compara el error de medición con la variación total y con la tolerancia. "Cruzado" significa que cada operador mide cada pieza.

## En palabras sencillas

Cuando las piezas se ven distintas, quieres saber si de verdad lo son o si la medición está añadiendo ruido. En este estudio varios operadores miden cada uno las mismas piezas varias veces, en orden aleatorio. El análisis reparte la variación que ves en tres partes: el instrumento que no se repite a sí mismo, los operadores que leen distinto entre sí, y las diferencias reales entre piezas. Un buen sistema de medición deja casi toda la variación a las piezas.

## Cuándo usarlo

- Antes de un estudio de capacidad, una gráfica de control o un experimento, para asegurarte de que el instrumento puede ver las diferencias que te importan.
- Cuando entra en uso un instrumento, dispositivo, método o grupo de operadores nuevo, y después de forma periódica.
- Cuando la medición no es destructiva, así que cada pieza se puede volver a medir. Para pruebas destructivas, usa un [estudio R&R anidado](learn:gage-rr-nested).
- Un estudio típico usa 10 piezas, 3 operadores y 2 o 3 ensayos, organizados con una [hoja de trabajo para estudio R&R](learn:gage-study-worksheet).

## Cómo funciona

**Método ANOVA.** Ajusta un análisis de varianza de dos factores con piezas, operadores y su interacción. Con p piezas, o operadores y r ensayos, los cuadrados medios dan los componentes de varianza:

```formula
σ²_repetibilidad = CM_error
σ²_pieza×operador = (CM_PO − CM_error) / r
σ²_operador = (CM_operador − CM_PO) / (p·r)
σ²_pieza = (CM_pieza − CM_PO) / (o·r)
```

Las estimaciones negativas se fijan en 0. Si la interacción no es significativa, es común juntarla con el término de error y volver a ajustar el modelo sin ella (un corte común es α = 0.05). La reproducibilidad es σ²_operador + σ²_pieza×operador, y el R&R total es la repetibilidad más la reproducibilidad.

**Método Xbarra-R.** El método manual más antiguo estima la repetibilidad como R̄/d₂* con los rangos de los ensayos de cada operador en cada pieza, la reproducibilidad con el rango de los promedios por operador y la variación de las piezas con el rango de los promedios por pieza. d₂* es la constante que tabula el manual de referencia de MSA automotriz para un número dado de rangos, un poco mayor que d₂ cuando son pocos. No puede estimar la interacción, así que se prefiere el método ANOVA.

**Las medidas de resumen:**

- **%Contribución**: cada componente de varianza como porcentaje de la varianza total. Suman 100%.
- **%Variación del estudio (%VE)**: cada desviación estándar como porcentaje de la desviación estándar total (equivale a 6σ entre 6σ_total). No suman 100%.
- **%Tolerancia**: 6σ_R&R como porcentaje de LES − LEI. Las referencias más antiguas usan 5.15σ en lugar de 6σ.
- **Número de categorías distintas**: cuántos grupos de piezas puede distinguir el instrumento de forma confiable.

```formula
ndc = piso(1.41 × σ_pieza / σ_R&R)
```

Las guías comunes, del manual de referencia de MSA automotriz, dicen que un R&R menor que 10% de la variación del estudio o de la tolerancia es aceptable, de 10% a 30% puede ser aceptable según la aplicación y el costo, y más de 30% no es aceptable; el ndc debería ser 5 o más. Son guías, no leyes.

## Ejemplo

Una celda de maquinado tornea flechas de 25.00 ± 0.15 mm, que se miden con un micrómetro digital (resolución 0.001 mm). Seis flechas que cubren el rango del proceso son medidas dos veces por cada uno de tres operadores, en orden aleatorio. (Un estudio completo usaría 10 flechas; seis mantienen corta la tabla.)

| Flecha | A, ensayo 1 | A, ensayo 2 | B, ensayo 1 | B, ensayo 2 | C, ensayo 1 | C, ensayo 2 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 24.929 | 24.934 | 24.952 | 24.951 | 24.945 | 24.945 |
| 2 | 24.992 | 24.972 | 24.982 | 24.997 | 24.980 | 24.980 |
| 3 | 24.997 | 24.990 | 25.008 | 25.008 | 24.990 | 24.993 |
| 4 | 25.011 | 25.005 | 25.015 | 25.016 | 25.006 | 25.003 |
| 5 | 25.041 | 25.042 | 25.046 | 25.039 | 25.040 | 25.033 |
| 6 | 25.067 | 25.055 | 25.076 | 25.070 | 25.053 | 25.059 |

Los promedios por operador son A 25.0029, B 25.0133 y C 25.0023 mm. El ANOVA de dos factores con interacción:

| Fuente | GL | SC | CM | F | P |
| --- | --- | --- | --- | --- | --- |
| Flecha | 5 | 0.054224 | 0.0108448 | 280.35 | < 0.001 |
| Operador | 2 | 0.000927 | 0.0004636 | 11.98 | 0.002 |
| Flecha × Operador | 10 | 0.000387 | 0.0000387 | 1.30 | 0.301 |
| Repetibilidad | 18 | 0.000535 | 0.0000297 | | |
| Total | 35 | 0.056073 | | | |

La interacción (p = 0.301) no es significativa, así que se junta con la repetibilidad: 28 grados de libertad y CM = 0.0000329. Entonces σ²_operador = (0.0004636 − 0.0000329)/(6 × 2) = 0.0000359 y σ²_flecha = (0.0108448 − 0.0000329)/(3 × 2) = 0.0018020.

| Fuente | Varianza | %Contribución | Desv. est. | %VE | %Tolerancia |
| --- | --- | --- | --- | --- | --- |
| R&R total | 0.0000688 | 3.68 | 0.00830 | 19.18 | 16.59 |
| Repetibilidad | 0.0000329 | 1.76 | 0.00574 | 13.27 | 11.48 |
| Reproducibilidad | 0.0000359 | 1.92 | 0.00599 | 13.85 | 11.98 |
| Pieza a pieza | 0.0018020 | 96.32 | 0.04245 | 98.14 | 84.90 |
| Variación total | 0.0018708 | 100.00 | 0.04325 | 100.00 | 86.51 |

ndc = piso(1.41 × 0.04245 / 0.00830) = piso(7.22) = 7.

```chart
{"type": "bar", "title": "Componentes de variación, % de la variación del estudio", "categories": ["R&R total", "Repetibilidad", "Reproducibilidad", "Pieza a pieza"], "values": [19.18, 13.27, 13.85, 98.14], "yLabel": "% VE"}
```

Para comparar, el método Xbarra-R con los mismos datos da R̄ = 0.00556, una σ de repetibilidad de 0.00556/1.146 = 0.00485 (d₂* para 18 rangos de 2 lecturas), un R&R de 16.2% de la variación del estudio y de 14.9% de la tolerancia, y ndc = 8. Difiere del resultado ANOVA sobre todo porque el ANOVA también suma al error la pequeña interacción.

## Cómo interpretar los resultados

### En palabras sencillas

La medición representa cerca del 19% de la dispersión vista en este estudio y consume cerca del 17% de la tolerancia, una zona intermedia en la que el micrómetro se puede usar pero vale la pena mejorarlo. La mitad del problema de medición son los operadores: el operador B lee unos 0.01 mm más alto que A y C, así que revisa la técnica de B, como el uso del trinquete y en qué parte de la flecha toma la lectura. El micrómetro todavía separa las flechas en unos 7 grupos distintos, arriba del mínimo usual de 5. Un par de lecturas en la flecha 2 difiere más de lo esperado, así que revisa esa medición antes de confiar en el estudio.

### Los detalles

- **El veredicto es "marginal".** El R&R es 19.2% de la variación del estudio y 16.6% de la tolerancia, en la franja de 10% a 30%. El instrumento se puede usar para esta tolerancia, y vale la pena considerar mejorarlo si se usará para SPC en un proceso capaz.
- **La reproducibilidad es la mitad del problema.** El operador B lee unos 0.01 mm más que A y C (p del operador < 0.001 en el modelo reducido). Revisa la técnica de B: uso del trinquete, en qué parte de la flecha toma la lectura, temperatura de las manos. Corregirlo dejaría sobre todo la repetibilidad, alrededor de 13% de la variación del estudio.
- **Un ndc de 7 es aceptable.** El instrumento separa las flechas en unos siete grupos, por encima del mínimo de 5.
- **Revisa también los rangos.** Las dos lecturas de un operador en la flecha 2 difieren 0.020 mm, por encima del límite de la gráfica de rangos de 3.267 × R̄ = 0.018. Revisa esa medición antes de confiar en el estudio.

## Errores comunes

- **Elegir piezas demasiado parecidas.** Si todas las piezas salen de una hora de producción, la variación entre piezas es pequeña y el %VE se ve mal aun con un buen instrumento. Elige piezas que cubran el rango del proceso, o juzga el instrumento por %Tolerancia.
- **Medir en orden fijo.** Los operadores que recuerdan su última lectura no miden de forma independiente. Aleatoriza el orden y oculta los números de pieza.
- **Sumar valores de %VE.** La repetibilidad de 13.27% y la reproducibilidad de 13.85% no suman 19.18%; las desviaciones estándar se suman como cuadrados. Usa %Contribución para ver proporciones.
- **Tomar 30% como aprobado para cualquier uso.** Un instrumento adecuado para seleccionar piezas puede ser demasiado burdo para SPC o para un experimento.

## Preguntas frecuentes

### ¿Qué diferencia hay entre %VE y %Tolerancia?

El %VE compara el instrumento con la variación de las piezas del estudio. El %Tolerancia lo compara con el ancho de la especificación. Usa %Tolerancia cuando el instrumento sirve para aceptar o rechazar piezas, y %VE cuando sirve para vigilar o mejorar el proceso.

### ¿Por qué 1.41 en la fórmula del ndc?

Es √2 redondeado. La fórmula estima cuántos intervalos de confianza del 97% del error de medición, sin traslaparse, caben en la dispersión de las piezas. Es una regla práctica del manual de referencia de MSA automotriz.

### ¿Uso el método ANOVA o el Xbarra-R?

Usa ANOVA. Aprovecha mejor los datos, da la interacción operador por pieza y ofrece pruebas. El método Xbarra-R sigue siendo útil para calcular a mano.

### ¿Cuántas piezas, operadores y ensayos necesito?

Diez piezas, tres operadores y dos o tres ensayos (de 60 a 90 mediciones) es el diseño común. Más piezas mejoran sobre todo las estimaciones de la variación entre piezas y del ndc.
