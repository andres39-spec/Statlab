---
title: R&R ampliado: agrega instrumentos, dispositivos o laboratorios
description: Cómo un estudio R&R ampliado maneja más de dos factores, datos faltantes y efectos fijos o aleatorios, con un ejemplo de dos medidores y dos operadores.
slug: estudio-rr-ampliado
category: msa
tools: stat.quality.gage.expanded
related: gage-rr-crossed, gage-rr-nested, mixed-effects-model, measurement-system-analysis-explained, general-linear-model
updated: 2026-12-02
---

Un **estudio R&R ampliado del sistema de medición** extiende el estudio estándar de piezas y operadores a más fuentes de variación de la medición: varios instrumentos, dispositivos de sujeción, laboratorios, turnos o posiciones de prueba, en cualquier combinación de factores cruzados y anidados. Ajusta un modelo lineal general con componentes de varianza, así que también maneja datos desbalanceados y celdas faltantes. La pregunta es la misma que en un [estudio R&R cruzado](learn:gage-rr-crossed): qué parte de la variación observada es error de medición y de dónde viene.

## En palabras sencillas

Un estudio estándar del instrumento mira las piezas y los operadores. Medir en la práctica suele tener más fuentes de diferencia: dos instrumentos en dos líneas, varios dispositivos, laboratorios o turnos. El estudio ampliado incluye cualquiera de ellas y reparte la variación de las lecturas entre todas, para que veas qué fuente añade más ruido. También funciona con estudios a los que les faltan algunas combinaciones.

## Cuándo usarlo

- En producción se usa más de un instrumento o dispositivo del mismo tipo, y necesitas saber si coinciden.
- Las mediciones se hacen en varios laboratorios, turnos o estaciones, y eso podría agregar variación.
- A un estudio cruzado planeado le faltan algunas mediciones, o un operador no pudo medir todas las piezas.
- Algunos factores son aleatorios (operadores tomados de un grupo más grande) y otros fijos (los dos únicos dispositivos que existen), y quieres que el análisis lo respete.

## Cómo funciona

1. **Define los factores.** Las piezas siempre son un factor. Agrega operadores, instrumentos y cualquier otra fuente, e indica para cada uno si está cruzado con los demás o anidado dentro de uno, y si es aleatorio (una muestra de una población más grande, como los operadores) o fijo (todos los niveles que te interesan).
2. **Ajusta el modelo completo** con efectos principales e interacciones, y revisa primero las interacciones. Una interacción como pieza × instrumento significa que los instrumentos discrepan más en unas piezas que en otras, algo que vale la pena saber por sí mismo. Las interacciones claramente despreciables se juntan con el término de error y el modelo se vuelve a ajustar.
3. **Estima los componentes de varianza.** En un diseño balanceado con factores aleatorios y sin interacciones restantes, cada componente de efecto principal es

```formula
σ²_factor = (CM_factor − CM_error) / (número de observaciones por nivel)
```

y σ²_repetibilidad = CM_error. Con datos desbalanceados o con interacciones, los componentes salen de máxima verosimilitud restringida (REML), como en un [modelo de efectos mixtos](learn:mixed-effects-model).
4. **Resume.** El R&R es la repetibilidad más todos los componentes relacionados con la medición (operadores, instrumentos, sus interacciones). La variación de pieza a pieza es el componente de las piezas. El %Contribución, el %Variación del estudio, el %Tolerancia y el número de categorías distintas se calculan como en un estudio cruzado.

## Ejemplo

Una planta de moldeo mide el espesor de pared de una carcasa (3.00 ± 0.10 mm) con indicadores de carátula en dos líneas. ¿Son intercambiables los dos medidores? Cinco carcasas que cubren el proceso son medidas dos veces por cada uno de dos operadores en cada medidor: 5 × 2 × 2 × 2 = 40 mediciones, en orden aleatorio.

| Carcasa | Op 1, medidor 1 | Op 1, medidor 1 | Op 1, medidor 2 | Op 1, medidor 2 | Op 2, medidor 1 | Op 2, medidor 1 | Op 2, medidor 2 | Op 2, medidor 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 2.964 | 2.960 | 2.972 | 2.972 | 2.965 | 2.964 | 2.974 | 2.969 |
| 2 | 2.984 | 2.983 | 2.995 | 2.993 | 2.986 | 2.984 | 2.994 | 2.995 |
| 3 | 3.001 | 3.007 | 3.014 | 2.999 | 2.996 | 3.003 | 3.010 | 3.013 |
| 4 | 3.013 | 3.021 | 3.016 | 3.019 | 3.022 | 3.017 | 3.025 | 3.020 |
| 5 | 3.039 | 3.046 | 3.054 | 3.049 | 3.045 | 3.047 | 3.052 | 3.055 |

El ANOVA completo de tres factores, con cada término probado contra la repetibilidad:

| Fuente | GL | SC | CM | F | P |
| --- | --- | --- | --- | --- | --- |
| Carcasa | 4 | 0.029849 | 0.0074622 | 513.75 | < 0.001 |
| Operador | 1 | 0.000031 | 0.0000306 | 2.11 | 0.162 |
| Medidor | 1 | 0.000511 | 0.0005112 | 35.20 | < 0.001 |
| Carcasa × Operador | 4 | 0.000017 | 0.0000042 | 0.29 | 0.882 |
| Carcasa × Medidor | 4 | 0.000081 | 0.0000202 | 1.39 | 0.274 |
| Operador × Medidor | 1 | 0.000004 | 0.0000042 | 0.29 | 0.596 |
| Triple | 4 | 0.000050 | 0.0000125 | 0.86 | 0.503 |
| Repetibilidad | 20 | 0.000290 | 0.0000145 | | |
| Total | 39 | 0.030833 | | | |

Ninguna interacción se acerca a la significancia, así que las cuatro se juntan con la repetibilidad: 33 grados de libertad y CM = 0.0000134. Cada nivel de efecto principal tiene 8 (carcasa) o 20 (operador, medidor) observaciones:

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
| Variación total | 0.0009703 | 100.00 | 0.03115 | 100.00 | 93.45 |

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
- **¿Fijo o aleatorio?** Con solo dos medidores, la varianza de medidores se basa en 1 grado de libertad y es muy incierta. Si estos dos son los únicos medidores, tratar el medidor como factor fijo y reportar directamente la diferencia (0.007 mm) suele ser más claro que un componente de varianza.

## Errores comunes

- **Agregar factores sin suficientes niveles.** Un factor con dos niveles aporta un grado de libertad; su componente de varianza puede estar muy lejos. Usa tres niveles o más en los factores que quieras como componentes de varianza.
- **Juntar las interacciones de forma automática.** Revísalas. Una interacción pieza × medidor significa que un medidor no es lineal o está desalineado en ciertos tamaños, un hallazgo por sí mismo.
- **Ignorar el desbalance.** Con celdas faltantes, las fórmulas simples con cuadrados medios ya no valen; usa estimaciones basadas en REML.
- **Olvidar la tolerancia.** Una diferencia entre medidores estadísticamente significativa puede ser pequeña comparada con la tolerancia. Aquí es 15% de la tolerancia, suficiente para importar.

## Preguntas frecuentes

### ¿En qué se diferencia un estudio ampliado de un R&R cruzado?

Un R&R cruzado tiene exactamente dos factores, piezas y operadores, totalmente cruzados y balanceados. Un estudio ampliado admite más factores, anidamiento, factores fijos y datos faltantes.

### ¿Puedo incluir un factor anidado?

Sí. Por ejemplo, bancos de prueba anidados dentro de laboratorios: cada banco pertenece a un laboratorio. El modelo estima entonces un componente de laboratorio y uno de banco dentro del laboratorio, como hace un [estudio R&R anidado](learn:gage-rr-nested) con las piezas dentro de los operadores.

### ¿Y si un componente de varianza sale negativo?

Con las fórmulas de cuadrados medios, una estimación negativa se fija en cero, lo que significa que ese factor no mostró un efecto detectable. Las estimaciones REML están restringidas desde el principio a ser cero o positivas.

### ¿Necesito más mediciones que en un estudio estándar?

Por lo general sí. Cada factor agregado multiplica las corridas de un cruce completo. Un plan fraccionado o parcialmente anidado puede reducir la carga, a cambio de no estimar algunas interacciones.
