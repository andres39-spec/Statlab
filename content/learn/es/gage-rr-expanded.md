---
title: R&R ampliado: agrega instrumentos, dispositivos o laboratorios
description: Cómo un estudio R&R ampliado maneja más de dos factores, datos faltantes y efectos fijos o aleatorios, con un ejemplo de dos medidores y dos operadores.
slug: estudio-rr-ampliado
category: msa
tools: stat.quality.gage.expanded
related: gage-rr-crossed, gage-rr-nested, mixed-effects-model, measurement-system-analysis-explained, general-linear-model
updated: 2026-12-27
---

Un **estudio R&R ampliado del sistema de medición** extiende el estudio estándar de piezas y operadores a más fuentes de variación de la medición: varios instrumentos, dispositivos de sujeción, laboratorios, turnos o posiciones de prueba, en cualquier combinación de factores cruzados y anidados. Ajusta un modelo lineal general y reparte la variación a partir de su análisis de varianza, así que también maneja datos desbalanceados y celdas faltantes. La pregunta es la misma que en un [estudio R&R cruzado](learn:gage-rr-crossed): qué parte de la variación observada es error de medición y de dónde viene.

## En palabras sencillas

Un estudio estándar del instrumento mira las piezas y los operadores. Medir en la práctica suele tener más fuentes de diferencia: dos instrumentos en dos líneas, varios dispositivos, laboratorios o turnos. El estudio ampliado incluye cualquiera de ellas y reparte la variación de las lecturas entre todas, para que veas qué fuente añade más ruido. También funciona con estudios a los que les faltan algunas combinaciones.

## Cuándo usarlo

- En producción se usa más de un instrumento o dispositivo del mismo tipo, y necesitas saber si coinciden.
- Las mediciones se hacen en varios laboratorios, turnos o estaciones, y eso podría agregar variación.
- A un estudio cruzado planeado le faltan algunas mediciones, o un operador no pudo medir todas las piezas.
- Algunos factores son aleatorios (operadores tomados de un grupo más grande) y otros fijos (los dos únicos dispositivos que existen), y quieres que el análisis lo respete.

## Cómo funciona

1. **Define los factores.** Las piezas siempre son un factor. Agrega operadores, instrumentos y cualquier otra fuente, e indica para cada uno si está cruzado con los demás o anidado dentro de uno, y si es aleatorio (una muestra de una población más grande, como los operadores) o fijo (todos los niveles que te interesan).
2. **Ajusta el modelo completo** con efectos principales e interacciones, y revisa primero las interacciones. Una interacción como pieza × instrumento significa que los instrumentos discrepan más en unas piezas que en otras, algo que vale la pena saber por sí mismo. Las interacciones cuyo valor p es de al menos α (0.05 de forma predeterminada) se juntan con el término de error y el modelo se vuelve a ajustar; la que está contenida en una interacción que se queda, se queda también.
3. **Estima los componentes de varianza.** Se espera que el cuadrado medio de cada término valga la repetibilidad más un múltiplo de la varianza de cada término aleatorio que lo contiene: su **cuadrado medio esperado**. Igualar los cuadrados medios a lo que se espera de ellos y resolver da las varianzas. En un diseño balanceado con factores aleatorios y sin interacciones restantes, cada componente de efecto principal es

```formula
σ²_factor = (CM_factor − CM_error) / (número de observaciones por nivel)
```

y σ²_repetibilidad = CM_error. Si quedan interacciones, un efecto principal se mide contra sus interacciones y no contra la repetibilidad, y con lecturas faltantes los múltiplos ya no son conteos enteros: se calculan con el estudio tal como se corrió. Un factor fijo no tiene varianza; en su lugar va la media de los efectos al cuadrado de sus niveles.
4. **Resume.** El R&R es la repetibilidad más todos los componentes relacionados con la medición (operadores, instrumentos, sus interacciones). La variación de pieza a pieza es el componente de las piezas. El %Contribución, el %Variación del estudio, el %Tolerancia y el número de categorías distintas se calculan como en un estudio cruzado.

## Cómo hacerlo en StatLab

1. Pon las lecturas en una columna, y la pieza, el operador y cada uno de los otros factores en columnas propias, una fila por lectura, en el orden en que se tomaron.
2. Elige **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › R&R del sistema de medición ampliado…**, las piezas, los operadores si los hay, los datos de medición y hasta 8 **otros factores**.
3. En **Factores fijos**, marca aquellos cuyos niveles son todos los que hay, como los dos únicos medidores; los demás cuentan como aleatorios. En **Factores del proceso**, marca aquellos cuyas diferencias son de las piezas, como las cavidades de un molde: cuentan como variación de pieza a pieza y no como error de medición. Si cada nivel de un factor pertenece a un solo nivel de otro, indícalo en **Factores anidados**.
4. Elige los términos: solo los factores, también sus interacciones de dos factores (lo predeterminado), todas las interacciones, o los que marques. Quita la interacción de todos los factores cuando cada combinación se leyó una sola vez.
5. Da la especificación o el ancho de la tolerancia para el %Tolerancia.

StatLab muestra el análisis de varianza con todos los términos y otra vez sin las interacciones que salen, el cuadrado medio esperado de cada línea, los componentes de varianza con su %Contribución, la evaluación del sistema, las medias de cada factor y las gráficas de un estudio cruzado. Un estudio balanceado con solo piezas y operadores da los números del estudio [cruzado](learn:gage-rr-crossed) o del [anidado](learn:gage-rr-nested).

## Ejemplo

Una planta de moldeo mide el espesor de pared de una carcasa (3.00 ± 0.10 mm) con indicadores de carátula en dos líneas. ¿Son intercambiables los dos medidores? Cinco carcasas que cubren el proceso son medidas dos veces por cada uno de dos operadores en cada medidor: 5 × 2 × 2 × 2 = 40 mediciones, en orden aleatorio.

| Carcasa | Op 1, medidor 1 | Op 1, medidor 1 | Op 1, medidor 2 | Op 1, medidor 2 | Op 2, medidor 1 | Op 2, medidor 1 | Op 2, medidor 2 | Op 2, medidor 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 2.964 | 2.960 | 2.972 | 2.972 | 2.965 | 2.964 | 2.974 | 2.969 |
| 2 | 2.984 | 2.983 | 2.995 | 2.993 | 2.986 | 2.984 | 2.994 | 2.995 |
| 3 | 3.001 | 3.007 | 3.014 | 2.999 | 2.996 | 3.003 | 3.010 | 3.013 |
| 4 | 3.013 | 3.021 | 3.016 | 3.019 | 3.022 | 3.017 | 3.025 | 3.020 |
| 5 | 3.039 | 3.046 | 3.054 | 3.049 | 3.045 | 3.047 | 3.052 | 3.055 |

El ANOVA completo de tres factores, con todas las interacciones (**Factorial completo**) y cada término probado contra los cuadrados medios que se esperan iguales cuando el término no hace nada:

| Fuente | GL | SC | CM | F | P |
| --- | --- | --- | --- | --- | --- |
| Carcasa | 4 | 0.029849 | 0.0074622 | 631.72 | 0.034 |
| Operador | 1 | 0.000031 | 0.0000306 | | |
| Medidor | 1 | 0.000511 | 0.0005112 | 43.14 | 0.118 |
| Carcasa × Operador | 4 | 0.000017 | 0.0000042 | 0.33 | 0.843 |
| Carcasa × Medidor | 4 | 0.000081 | 0.0000202 | 1.61 | 0.328 |
| Operador × Medidor | 1 | 0.000004 | 0.0000042 | 0.34 | 0.593 |
| Triple | 4 | 0.000050 | 0.0000125 | 0.86 | 0.503 |
| Repetibilidad | 20 | 0.000290 | 0.0000145 | | |
| Total | 39 | 0.030833 | | | |

Las interacciones de dos factores se prueban contra la triple, y los efectos principales contra una combinación de interacciones con más o menos un grado de libertad, así que aquí sus pruebas dicen poco; para los operadores esa combinación sale menor que cero y no hay prueba. Es lo habitual en una tabla completa: lee en ella las interacciones, y los efectos principales cuando las interacciones ociosas ya salieron.

Ninguna interacción se acerca a la significancia, así que las cuatro se juntan con la repetibilidad y el modelo se ajusta otra vez:

| Fuente | GL | SC | CM | F | P |
| --- | --- | --- | --- | --- | --- |
| Carcasa | 4 | 0.029849 | 0.0074622 | 556.78 | < 0.001 |
| Operador | 1 | 0.000031 | 0.0000306 | 2.29 | 0.140 |
| Medidor | 1 | 0.000511 | 0.0005112 | 38.14 | < 0.001 |
| Repetibilidad | 33 | 0.000442 | 0.0000134 | | |
| Total | 39 | 0.030833 | | | |

Cada nivel de efecto principal tiene 8 (carcasa) o 20 (operador, medidor) observaciones:

- σ²_medidor = (0.0005112 − 0.0000134)/20 = 0.0000249
- σ²_operador = (0.0000306 − 0.0000134)/20 = 0.0000009
- σ²_carcasa = (0.0074622 − 0.0000134)/8 = 0.0009311

| Fuente | Varianza | %Contribución | Desv. est. | %VE | %Tolerancia |
| --- | --- | --- | --- | --- | --- |
| R&R total | 0.0000392 | 4.04 | 0.00626 | 20.09 | 18.77 |
| Repetibilidad | 0.0000134 | 1.38 | 0.00366 | 11.75 | 10.98 |
| Operador | 0.0000009 | 0.09 | 0.00093 | 2.98 | 2.78 |
| Medidor | 0.0000249 | 2.57 | 0.00499 | 16.02 | 14.97 |
| Carcasa a carcasa | 0.0009311 | 95.96 | 0.03051 | 97.96 | 91.54 |
| Variación total | 0.0009702 | 100.00 | 0.03115 | 100.00 | 93.45 |

ndc = piso(1.41 × 0.03051 / 0.00626) = 6.

```chart
{"type": "lines", "title": "Lectura promedio por carcasa en cada medidor", "x": ["1", "2", "3", "4", "5"], "series": [{"name": "Medidor 1", "y": [2.9632, 2.9843, 3.0018, 3.0182, 3.0442]}, {"name": "Medidor 2", "y": [2.9717, 2.9942, 3.009, 3.02, 3.0525]}], "xLabel": "Carcasa", "yLabel": "Espesor de pared (mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

El mayor problema de medición son los instrumentos: el medidor 2 lee unos 0.007 mm más que el medidor 1, en cada una de las cinco carcasas, lo que es más que la dispersión de repetición de los propios medidores y mucho más que las diferencias entre operadores. Un estudio con un solo medidor habría calificado bien este sistema y se habría perdido la desviación por completo. Una desviación constante así suele significar que el medidor se ajustó con el patrón equivocado, no que esté gastado. Reajusta el medidor 2 contra su patrón y vuelve a revisarlo con un estudio corto.

### Los detalles

- **Los medidores son el mayor problema de medición.** El medidor 2 lee en promedio 0.007 mm más (3.0095 contra 3.0024), y más en las cinco carcasas. El componente de medidores (16% de la variación del estudio) es mayor que la repetibilidad (12%) y supera por mucho a los operadores (3%).
- **Un estudio de dos factores no lo habría visto.** Con un solo medidor, este sistema se vería bien: repetibilidad más operadores suman alrededor de 12% de la variación del estudio. La diferencia entre medidores solo aparece cuando ambos están en el estudio.
- **La corrección es sencilla.** Una diferencia constante, sin interacción carcasa × medidor, apunta al ajuste con el patrón o a la puesta en cero, no a un mecanismo desgastado. Vuelve a ajustar el medidor 2 con el patrón y confírmalo con un estudio corto.
- **¿Fijo o aleatorio?** Con solo dos medidores, la varianza de medidores se basa en 1 grado de libertad y es muy incierta. Si estos dos son los únicos medidores, marca el medidor como factor fijo y reporta directamente la diferencia (0.007 mm). Su línea contiene entonces la media de los efectos al cuadrado de los dos medidores, 0.0000128, o 11.55% de la variación del estudio, y el R&R total baja a 16.80%, porque no se suma nada por medidores que nadie ha visto.

## Errores comunes

- **Agregar factores sin suficientes niveles.** Un factor con dos niveles aporta un grado de libertad; su componente de varianza puede estar muy lejos. Usa tres niveles o más en los factores que quieras como componentes de varianza.
- **Juntar las interacciones de forma automática.** Revísalas. Una interacción pieza × medidor significa que un medidor no es lineal o está desalineado en ciertos tamaños, un hallazgo por sí mismo.
- **Ignorar el desbalance.** Con celdas faltantes, la fórmula simple de arriba ya no vale: dividir entre el número de lecturas por nivel da varianzas equivocadas. StatLab calcula los múltiplos con las lecturas que hay.
- **Olvidar la tolerancia.** Una diferencia entre medidores estadísticamente significativa puede ser pequeña comparada con la tolerancia. Aquí es 15% de la tolerancia, suficiente para importar.

## Preguntas frecuentes

### ¿En qué se diferencia un estudio ampliado de un R&R cruzado?

Un R&R cruzado tiene exactamente dos factores, piezas y operadores, totalmente cruzados y balanceados. Un estudio ampliado admite más factores, anidamiento, factores fijos y datos faltantes.

### ¿Puedo incluir un factor anidado?

Sí. Por ejemplo, bancos de prueba anidados dentro de laboratorios: cada banco pertenece a un laboratorio. El modelo estima entonces un componente de laboratorio y uno de banco dentro del laboratorio, como hace un [estudio R&R anidado](learn:gage-rr-nested) con las piezas dentro de los operadores.

### ¿Y si un componente de varianza sale negativo?

Cuenta como cero, igual que en el estudio cruzado, y StatLab dice cuál fue. Significa que los niveles del factor no difirieron más de lo que la repetibilidad sola los haría diferir, no que el factor esté demostrado inofensivo. Un [modelo de efectos mixtos](learn:mixed-effects-model) con los mismos datos estima las varianzas por verosimilitud, que nunca bajan de cero; los dos coinciden en datos balanceados cuando ninguna estimación es negativa.

### ¿Necesito más mediciones que en un estudio estándar?

Por lo general sí. Cada factor agregado multiplica las corridas de un cruce completo. Un plan fraccionado o parcialmente anidado puede reducir la carga, a cambio de no estimar algunas interacciones.
