---
title: EMP cruzado: error probable y las cuatro clases de monitor
description: Cómo el método EMP de Wheeler califica un sistema de medición con el error probable, la correlación intraclase y cuatro clases de monitor, con un ejemplo.
slug: emp-cruzado
category: msa
tools: stat.quality.gage.emp
related: gage-rr-crossed, measurement-system-analysis-explained, chunky-data-check, xbar-r-chart, analysis-of-means, gage-run-chart
updated: 2026-12-02
---

**EMP**, siglas en inglés de Evaluating the Measurement Process (evaluar el proceso de medición), es el enfoque de Donald Wheeler para los estudios del sistema de medición. Usa los mismos datos cruzados que un [estudio R&R cruzado](learn:gage-rr-crossed), con cada operador midiendo cada pieza varias veces, pero los resume de otra manera. En lugar de porcentajes de desviaciones estándar, reporta el **error probable** de una sola lectura, revisa si las lecturas se registran en una unidad sensata y califica el sistema con la **correlación intraclase**: la fracción de la varianza de las lecturas que viene de las piezas. Esa fracción coloca al sistema en una de cuatro clases de monitor, que dicen qué tan bien pueden las lecturas seguir al proceso.

## En palabras sencillas

Antes de confiar en un instrumento, quieres saber cuánto de lo que muestra son las piezas y cuánto es el instrumento mismo. En este estudio cada inspector mide dos veces las mismas pocas piezas. El método responde luego tres preguntas sencillas: qué tanto puede desviarse una sola lectura, si las lecturas se registran en una unidad razonable y qué parte de la variación de las lecturas viene de diferencias reales entre las piezas. Esa parte califica al instrumento desde primera clase, donde ve con claridad los cambios del proceso, hasta cuarta clase, donde apenas los ve.

## Cuándo usarlo

- Quieres saber si un sistema de medición sirve para vigilar y mejorar el proceso, no solo para aceptar piezas contra una tolerancia.
- Un estudio R&R da un %VE alto y sospechas que el veredicto es más duro de lo que merece el instrumento.
- Necesitas revisar la unidad de registro: ¿las lecturas son demasiado burdas o están llenas de dígitos sin sentido?
- Tienes datos cruzados: varias piezas, dos o más operadores y dos o más lecturas por operador y pieza.

## Cómo funciona

**1. Repetibilidad con rangos.** Para cada combinación de pieza y operador, toma el rango de las lecturas repetidas. Revisa los rangos en una gráfica de rangos (límite superior D₄ × R̄; 3.267 × R̄ con dos lecturas). Si están en control, estima la desviación estándar de la repetibilidad y el error probable:

```formula
σ_pe = R̄ / d₂
EP = 0.675 × σ_pe
```

La mitad de todas las lecturas cae a menos de un error probable del promedio que darían muchas lecturas repetidas de la misma pieza. Es el tamaño natural de la incertidumbre de una sola lectura.

**2. Revisa el incremento de medición.** La regla práctica de Wheeler es que la unidad de registro quede entre 0.2 EP y 2 EP. Las unidades más pequeñas registran ruido; las más grandes tiran información (consulta la [revisión de resolución de datos](learn:chunky-data-check)).

**3. Revisa las diferencias entre operadores.** Grafica los promedios de las lecturas repetidas en una gráfica de promedios con límites X̿ ± A₂R̄, agrupados por operador, y compara los promedios de los operadores. Wheeler los prueba con un análisis de efectos principales, pariente cercano del [análisis de medias](learn:analysis-of-means). Los sesgos detectables entre operadores son algo que se corrige, no algo que se promedia.

**4. Estima la variación del producto y la correlación intraclase.** Con σ_p para las piezas y σ_e para el error de medición (repetibilidad más cualquier efecto de los operadores):

```formula
ρ = σ_p² / (σ_p² + σ_e²)
atenuación = 1 − √ρ
```

La **atenuación** es cuánto se encoge una señal del proceso, como un cambio en la media, cuando la ves a través de las mediciones, en la escala de una gráfica de control.

**5. Clasifica el sistema:**

| Clase | Correlación intraclase ρ | Atenuación de las señales del proceso |
| --- | --- | --- |
| Monitor de primera clase | 0.8 a 1.0 | menos de 11%, aproximadamente |
| Monitor de segunda clase | 0.5 a 0.8 | de 11% a 29%, aproximadamente |
| Monitor de tercera clase | 0.2 a 0.5 | de 29% a 55%, aproximadamente |
| Monitor de cuarta clase | menos de 0.2 | más de 55% |

La postura de Wheeler es que los monitores de primera, segunda y tercera clase sirven para seguir un proceso en una gráfica de control, con señales más débiles conforme baja la clase; un monitor de cuarta clase sirve de poco para eso.

## Ejemplo

Una planta de sellos revisa un durómetro Shore A que se usa en anillos O moldeados. Tres inspectores miden dos veces cada uno de cinco sellos, en orden aleatorio. El durómetro lee en unidades Shore A enteras.

| Sello | A, 1 | A, 2 | B, 1 | B, 2 | C, 1 | C, 2 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 70 | 66 | 69 | 68 | 67 | 68 |
| 2 | 70 | 71 | 71 | 75 | 71 | 71 |
| 3 | 69 | 69 | 69 | 70 | 70 | 69 |
| 4 | 72 | 71 | 71 | 73 | 71 | 70 |
| 5 | 72 | 73 | 74 | 72 | 72 | 73 |

**Repetibilidad.** Los 15 rangos promedian R̄ = 1.4. El rango mayor, 4, queda abajo del límite de la gráfica de rangos, 3.267 × 1.4 = 4.57, así que la repetibilidad es consistente. Entonces σ_pe = 1.4/1.128 = 1.241 y EP = 0.675 × 1.241 = 0.84 Shore A.

**Incremento.** 0.2 EP = 0.17 y 2 EP = 1.68. La unidad de registro de 1 Shore A queda dentro de ese rango, así que las unidades enteras son adecuadas.

**Operadores.** Los promedios por inspector son A 70.3, B 71.2 y C 70.2. Su rango, 1.0, dividido entre 1.91 (la corrección de sesgo para un solo rango de tres valores) da 0.523; al quitar la repetibilidad que cargan esos promedios queda σ_o² = 0.523² − 1.241²/10 = 0.120. En un ANOVA de dos factores con la interacción juntada con el error, el efecto del operador no es significativo (p = 0.12).

**Piezas y ρ.** Los promedios por sello van de 68.0 a 72.67. Ese rango, 4.67, dividido entre 2.48 (el factor para un solo rango de cinco valores) da 1.881; al quitar la repetibilidad queda σ_p² = 1.881² − 1.241²/6 = 3.281. Con σ_e² = 1.540 + 0.120 = 1.660:

- ρ = 3.281/(3.281 + 1.660) = **0.66**, un **monitor de segunda clase**.
- Atenuación = 1 − √0.66 = 18.5%.
- Sin el efecto del operador, ρ sería 3.281/(3.281 + 1.540) = 0.68.

```chart
{"type": "control", "title": "Gráfica de promedios de la dureza de los sellos por inspector y sello", "y": [68.0, 70.5, 69.0, 71.5, 72.5, 68.5, 73.0, 69.5, 72.0, 73.0, 67.5, 71.0, 69.5, 70.5, 72.5], "x": ["A1", "A2", "A3", "A4", "A5", "B1", "B2", "B3", "B4", "B5", "C1", "C2", "C3", "C4", "C5"], "center": 70.57, "ucl": 73.2, "lcl": 67.93, "xLabel": "Inspector y sello", "yLabel": "Dureza promedio (Shore A)"}
```

En StatLab, **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › EMP cruzado** toma las columnas de pieza, operador y lectura. Estima las varianzas con el ANOVA de dos factores (con la interacción, p = 0.916 aquí, combinada), como un R&R cruzado, en lugar de con los rangos de los promedios, así que sus números difieren un poco del cálculo a mano de arriba: σ de prueba y reprueba = 1.131 y EP = 0.763 Shore A, ρ = 0.693 con el sesgo de los inspectores (0.719 sin él), un monitor de segunda clase con una atenuación de 16.8%. El método **Xbarra y R**, solo con los rangos, da EP = 0.821 y ρ = 0.687. Sus incrementos efectivos van de 0.22 EP a 2.2 EP (de 0.168 a 1.68 aquí), así que las unidades enteras siguen siendo correctas, y su análisis de efectos principales deja los promedios de los inspectores, 70.3, 71.2 y 70.2, dentro de los límites de decisión de 69.84 a 71.30. Imprime el ANOVA, los componentes, las correlaciones intraclase con sus clases, la resolución efectiva y las cuatro gráficas: repetibilidad, señal a ruido, efectos principales y rangos medios.

## Cómo interpretar los resultados

### En palabras sencillas

Una sola lectura del durómetro vale con unas 0.8 unidades Shore A: la mitad de todas las lecturas caen a 0.84 del valor que darían en promedio muchas repeticiones. Registrar unidades enteras está bien para un instrumento así. Los tres inspectores leen casi igual. Cerca de dos tercios de la variación de las lecturas viene de los sellos mismos, lo que lo hace un instrumento de segunda clase: un cambio real del proceso se vería en una gráfica a cerca del 81% de su tamaño verdadero. Eso basta para seguir el proceso, así que conserva el instrumento, y repite el estudio con sellos que abarquen la producción si necesitas una respuesta más precisa.

### Los detalles

- **Una sola lectura vale aproximadamente ±0.8 Shore A.** Eso dice el error probable: la mitad de las lecturas cae a menos de 0.84 del promedio que darían muchas repeticiones.
- **El durómetro es un monitor de segunda clase.** Alrededor de dos tercios de la variación de las lecturas vienen de los sellos. Un cambio en el proceso se vería en una gráfica de control a cerca de 81% de su tamaño real.
- **La gráfica de promedios coincide.** Solo un promedio (el inspector C en el sello 1) queda fuera de los límites: estos sellos difieren en cantidades cercanas a lo que el durómetro puede distinguir. Los patrones son parecidos para los tres inspectores, lo que concuerda con la ausencia de interacción.
- **Compara con el veredicto del estudio R&R.** Los mismos datos dan una fracción de desviación estándar de la medición de √(1.660/4.941) = 58%, que una guía de 30% llamaría inaceptable. El punto de EMP es que las razones de desviaciones estándar exageran el problema, porque las desviaciones estándar no se suman; las varianzas sí.
- **Usa piezas que representen la producción.** Cinco sellos dan una estimación burda de σ_p. Si los datos de producción dan una mejor, úsala para ρ.

## Errores comunes

- **Usar una gráfica de rangos fuera de control.** Un rango fuera de control significa que la repetibilidad todavía no es un solo número. Encuentra primero la causa.
- **Promediar el sesgo de los operadores.** Si un operador lee alto, capacítalo o corrige el método; después, la repetibilidad sola decide la clase.
- **Leer ρ con piezas elegidas para ser extremas.** Las piezas extremas escogidas a mano inflan σ_p y ρ. Las piezas deben reflejar la dispersión de la producción.
- **Registrar más dígitos de los que respalda el error probable.** Los dígitos extra parecen precisos pero no aportan nada.

## Preguntas frecuentes

### ¿En qué se diferencia EMP de un estudio R&R?

Los datos son los mismos. EMP usa rangos y gráficas para revisar la consistencia, reporta el error probable y califica el sistema por la fracción de varianza que viene de las piezas. Un estudio R&R reporta razones de desviaciones estándar contra la variación del estudio y contra la tolerancia.

### ¿Qué es la correlación intraclase en palabras sencillas?

Es la correlación que esperarías entre dos lecturas de la misma pieza. Si ρ = 0.66, dos lecturas del mismo sello tienen una correlación de 0.66; con ρ = 1 siempre coincidirían.

### ¿Por qué 0.675 en el error probable?

En una distribución normal, la mitad de los valores queda a menos de 0.675 desviaciones estándar de la media. Así que el error probable es el tamaño mediano de un error de medición.

### ¿Sirve de algo un monitor de cuarta clase?

Todavía puede separar piezas muy distintas, pero es malo para seguir un proceso: la mayor parte de lo que muestra es ruido de medición.
