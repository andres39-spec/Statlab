---
title: Estadísticas descriptivas: media, desviación estándar y cuartiles
description: Qué te dicen las estadísticas descriptivas de una columna de mediciones, cómo se calcula cada una y cómo leer N*, el error estándar y los cuartiles.
slug: estadisticas-descriptivas
category: basic-statistics
tools: stat.basic.descriptive
related: graphical-summary, normality-test, histogram, boxplot, what-is-spc
updated: 2026-12-02
---

Las **estadísticas descriptivas** resumen una columna de datos en pocos números: cuántos valores hay, dónde se centran (media y mediana), cuánto se dispersan (desviación estándar y cuartiles) y hasta dónde llegan (mínimo y máximo). Son lo primero que conviene revisar antes de cualquier prueba, gráfica o estudio de capacidad, porque muestran de un vistazo si los datos tienen sentido.

## En palabras sencillas

La estadística descriptiva resume una columna de números en unas cuantas cifras, como un reporte del clima resume un día. Te dice cuántos valores hay, dónde se ubican, cuánto se dispersan y hasta dónde llegan. Revísala antes que cualquier otra cosa: muestra de un vistazo si los datos tienen sentido y si algún valor se capturó mal o falta.

## Cuándo usarlas

- Acabas de capturar o importar mediciones y quieres revisarlas antes de seguir.
- Necesitas la media y la desviación estándar para un reporte, un cálculo de tamaño de muestra o una estimación rápida de capacidad.
- Quieres comparar algunas columnas lado a lado, como la misma dimensión de dos máquinas.
- Quieres detectar problemas a tiempo: valores faltantes, un error de captura que se volvió dato atípico o una columna registrada en otra unidad.

## Cómo funciona

Toma los valores presentes de una columna (los que no faltan). Llámalos x₁ a xₙ y ordénalos de menor a mayor.

- **N** es cuántos valores hay; **N\*** es cuántos faltan.
- **Media**: la suma dividida entre N.

```formula
x̄ = (x₁ + x₂ + … + xₙ) / n
```

- **Desv. est.**, la desviación estándar muestral, mide la distancia típica a la media. Divide entre n − 1 y no entre n, para no subestimar la dispersión del proceso del que salió la muestra.

```formula
s = √( Σ (xᵢ − x̄)² / (n − 1) )
```

- **EE de la media**, el error estándar de la media, indica cuánto variaría la media de una muestra a otra: s / √n. Se reduce al crecer la muestra; la desviación estándar no.
- **Mínimo** y **Máximo** son el valor más pequeño y el más grande.
- **Q1**, **Mediana** y **Q3** dividen los datos ordenados en cuartos. Cada uno está en el rango (n + 1)p de los datos ordenados, con p = 0.25, 0.5 y 0.75; si el rango cae entre dos valores, el resultado se interpola entre ellos. Es la definición que usa el [e-Handbook de NIST/SEMATECH](https://www.itl.nist.gov/div898/handbook/prc/section2/prc262.htm). Otros programas usan a veces otras definiciones, así que los cuartiles de muestras pequeñas pueden variar un poco de un programa a otro.

## Ejemplo

Una celda de maquinado tornea bujes con un diámetro interior nominal de 25.000 mm. Un inspector mide 15 bujes del primer turno. Una pieza cayó al contenedor de viruta antes de medirse, así que su valor se registra como faltante (\*).

| Diámetro (mm) | | | | |
| --- | --- | --- | --- | --- |
| 25.012 | 24.998 | 25.004 | 25.021 | 24.987 |
| 25.009 | 25.015 | 24.993 | 25.006 | 25.011 |
| 25.000 | 24.996 | 25.018 | 25.003 | \* |

Los resultados:

| N | N\* | Media | EE de la media | Desv. est. | Mínimo | Q1 | Mediana | Q3 | Máximo |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 14 | 1 | 25.00521 | 0.00263 | 0.00982 | 24.98700 | 24.99750 | 25.00500 | 25.01275 | 25.02100 |

Para los cuartiles: con 14 valores, Q1 está en el rango 15 × 0.25 = 3.75, a tres cuartas partes del camino entre el 3.er valor más pequeño (24.996) y el 4.º (24.998), lo que da 24.9975. La mediana está en el rango 7.5, a la mitad entre 25.004 y 25.006.

```chart
{"type": "histogram", "title": "Histograma del diámetro interior", "values": [25.012, 24.998, 25.004, 25.021, 24.987, 25.009, 25.015, 24.993, 25.006, 25.011, 25.000, 24.996, 25.018, 25.003], "target": 25, "xLabel": "Diámetro (mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Se midieron catorce bujes y falta uno, la pieza que cayó en la caja de virutas. El diámetro interior promedio es 25.0052 mm y la mediana, el valor de en medio al ordenar los diámetros, es 25.005 mm; los dos coinciden, así que no hay unas cuantas piezas extremas jalando el promedio. La desviación estándar, la distancia típica de un diámetro al promedio, es de unos 0.010 mm, así que la mayoría de los diámetros caen a unos 0.03 mm del promedio. Los diámetros van de 24.99 a 25.02 mm, sin nada lejos del resto. Si la tolerancia fuera de 0.02 mm hacia cada lado, esta dispersión sería demasiado ancha para cumplirla, estuviera donde estuviera el promedio.

### Los detalles

- **Revisa primero N y N\*.** Si N\* es mayor de lo que esperabas, averigua por qué faltan valores antes de confiar en lo demás. Las piezas que no se pudieron medir suelen ser las inusuales.
- **Compara la media y la mediana.** Aquí son 25.0052 y 25.005, casi iguales, lo que cuadra con una dispersión más o menos simétrica. Una media muy alejada de la mediana indica datos sesgados o algunos valores extremos.
- **Lee la desviación estándar contra la tolerancia.** Una desviación estándar de unos 0.010 mm significa que la mayoría de los diámetros caen a unos ±0.03 mm de la media (tres desviaciones estándar). Si la tolerancia fuera ±0.020 mm, este proceso no podría cumplirla, sin importar la media.
- **Mira los extremos.** Un mínimo o un máximo muy lejos de los cuartiles merece una segunda revisión: un error de captura, un problema de medición o una causa especial real.
- **Usa el EE de la media para la media, no para las piezas.** Indica con qué precisión la muestra ubica la media del proceso (unos ±2 × 0.0026 mm aquí), no cuánto varían las piezas individuales.

## Errores comunes

- **Usar el EE de la media como la dispersión del proceso.** Es mucho menor que la desviación estándar y hace que un proceso parezca mucho mejor de lo que es.
- **Ignorar los valores faltantes.** Una celda vacía o un \* no equivalen a cero; capturar 0 por una pieza faltante baja la media e infla la desviación estándar.
- **Confiar en la media de datos mezclados.** Diámetros de dos máquinas o dos turnos en una sola columna pueden dar una media razonable que no describe a ninguno. Describe cada grupo por separado.
- **Quedarse en los números.** Dos formas muy distintas pueden tener la misma media y desviación estándar. Mira siempre también un histograma o una [gráfica de caja](learn:boxplot).

## Preguntas frecuentes

### ¿Por qué la desviación estándar divide entre n − 1?

Porque las desviaciones se miden desde la media de la muestra, que se ajusta a los mismos datos, y en promedio salen un poco pequeñas. Dividir entre n − 1 en lugar de n lo corrige, de modo que la varianza muestral estima la del proceso sin sesgo.

### ¿Qué diferencia hay entre la desviación estándar y el EE de la media?

La desviación estándar describe cuánto varían los valores individuales. El EE de la media describe cuánto variaría el promedio de una muestra de este tamaño si tomaras otra muestra. El EE de la media es la desviación estándar dividida entre la raíz cuadrada de N.

### ¿Qué significa N\*?

N\* es la cantidad de valores faltantes de la columna, que la hoja de trabajo muestra como \*. Se dejan fuera de todas las demás estadísticas.

### ¿Por qué mis cuartiles salen distintos en una hoja de cálculo?

Las hojas de cálculo y los programas de estadística usan varias definiciones de cuartil. La regla (n + 1)p que se usa aquí es común en trabajos de calidad; las funciones de las hojas de cálculo suelen usar otra. La diferencia es pequeña y desaparece al crecer la muestra.
