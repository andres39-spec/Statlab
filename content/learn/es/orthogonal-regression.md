---
title: Regresión ortogonal (Deming) para comparar dos instrumentos
description: Cómo la regresión ortogonal o de Deming compara dos métodos de medición con error, cómo fijar la razón de varianzas y cómo leer la pendiente y la ordenada.
slug: regresion-ortogonal
category: regression
tools: stat.regression.orthogonal
related: fitted-line-plot, measurement-agreement-plot, gage-linearity-and-bias, measurement-system-analysis-explained, paired-t-test
updated: 2026-12-02
---

La **regresión ortogonal**, también llamada **regresión de Deming**, ajusta una recta cuando las dos variables se miden con error. Su uso habitual en planta o laboratorio es la comparación de métodos: mides las mismas piezas con dos instrumentos y preguntas si el nuevo concuerda con el de referencia, si tiene un desplazamiento constante o si lee proporcionalmente alto o bajo. Los mínimos cuadrados ordinarios no sirven para eso, porque suponen que los valores de x son exactos.

## En palabras sencillas

Cuando comparas dos instrumentos midiendo las mismas piezas con ambos, ninguna lectura es exacta. La regresión ortogonal ajusta la línea recta que mejor une las dos lecturas tomando en cuenta el error de medición de cada una, en lugar de fingir que una de ellas es perfecta. Su línea te dice si el instrumento nuevo concuerda con el de referencia, lee una cantidad fija de más o de menos, o lee alto o bajo en proporción al tamaño de la pieza, como una báscula de baño que le suma 2% a todos.

## Cuándo usarla

- Quieres sustituir un instrumento de referencia por uno más rápido o barato y necesitas demostrar que concuerdan.
- Dos laboratorios, dos instrumentos o dos métodos miden las mismas muestras y quieres describir la relación entre ellos.
- Las dos lecturas tienen un error de medición de un tamaño que puedes estimar, por ejemplo con estudios de repetibilidad.

Si la variable x se fija sin error (una perilla, un patrón conocido), usa una [gráfica de línea ajustada](learn:fitted-line-plot) normal. Para juzgar la concordancia pieza por pieza, acompaña este análisis con una [gráfica de concordancia de mediciones](learn:measurement-agreement-plot). Para revisar un instrumento contra patrones de referencia, consulta [linealidad y sesgo del sistema de medición](learn:gage-linearity-and-bias).

## Cómo funciona

Los mínimos cuadrados ordinarios minimizan las distancias verticales de los puntos a la recta. Cuando x también tiene error, eso jala la pendiente hacia cero, un efecto llamado atenuación o dilución de la regresión. La regresión de Deming minimiza en cambio distancias medidas con un ángulo que fija la **razón de varianzas del error**:

```formula
λ = σ²(error de Y) / σ²(error de X)
```

Algunos programas definen la razón al revés, así que revisa qué variable va arriba. Con λ = 1 las distancias son perpendiculares a la recta, que es la regresión ortogonal en sentido estricto. Al crecer λ, el ajuste se acerca a los mínimos cuadrados ordinarios de Y sobre X.

Con Sxx = Σ(xᵢ − x̄)², Syy = Σ(yᵢ − ȳ)² y Sxy = Σ(xᵢ − x̄)(yᵢ − ȳ):

```formula
b₁ = [Syy − λSxx + √((Syy − λSxx)² + 4λSxy²)] / (2Sxy)        b₀ = ȳ − b₁x̄
```

Obtén λ de datos, no de una suposición: corre un estudio de repetibilidad con cada instrumento (varias lecturas de las mismas piezas) y toma la razón de sus varianzas.

Para los intervalos de confianza, este artículo usa el **jackknife**: reajusta la recta n veces, dejando fuera una pieza cada vez, calcula el error estándar a partir de la dispersión de esas n estimaciones y usa t con n − 1 grados de libertad. Es una elección común en la comparación de métodos porque no depende de que los errores sean exactamente normales. También existen fórmulas aproximadas de teoría normal que dan resultados parecidos con suficientes datos.

Dos preguntas deciden la concordancia:

- ¿El intervalo de la **ordenada al origen** contiene el 0? Si no, hay un sesgo constante.
- ¿El intervalo de la **pendiente** contiene el 1? Si no, hay un sesgo proporcional: la diferencia entre métodos crece con el tamaño de la lectura.

## Ejemplo

Un taller de pintura quiere liberar paneles con un medidor portátil de inducción magnética en lugar de cortar secciones para el microscopio. El laboratorio elige 20 paneles que cubren todo el rango de trabajo y mide cada uno con ambos métodos. Los estudios de repetibilidad dieron desviaciones estándar de 1.0 µm para el microscopio y 2.0 µm para el medidor portátil, así que λ = 2.0² / 1.0² = 4.

| Panel | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Microscopio (µm) | 67.6 | 69.0 | 50.9 | 36.6 | 23.6 | 43.8 | 42.9 | 22.5 | 21.9 | 79.8 |
| Portátil (µm) | 73.1 | 72.3 | 48.5 | 38.5 | 21.2 | 44.2 | 45.8 | 18.9 | 22.6 | 82.4 |
| **Panel** | **11** | **12** | **13** | **14** | **15** | **16** | **17** | **18** | **19** | **20** |
| Microscopio (µm) | 57.9 | 34.1 | 46.1 | 78.1 | 72.8 | 70.3 | 42.5 | 48.2 | 60.8 | 22.5 |
| Portátil (µm) | 63.0 | 32.4 | 48.9 | 79.2 | 75.9 | 71.5 | 47.6 | 52.2 | 67.5 | 25.1 |

```chart
{"type": "scatter", "title": "Espesor de recubrimiento, medidor portátil contra microscopio", "x": [67.6, 69.0, 50.9, 36.6, 23.6, 43.8, 42.9, 22.5, 21.9, 79.8, 57.9, 34.1, 46.1, 78.1, 72.8, 70.3, 42.5, 48.2, 60.8, 22.5], "y": [73.1, 72.3, 48.5, 38.5, 21.2, 44.2, 45.8, 18.9, 22.6, 82.4, 63.0, 32.4, 48.9, 79.2, 75.9, 71.5, 47.6, 52.2, 67.5, 25.1], "xLabel": "Microscopio (µm)", "yLabel": "Medidor portátil (µm)"}
```

El ajuste de Deming con λ = 4:

| Término | Estimación | EE jackknife | IC del 95% |
| --- | --- | --- | --- |
| Ordenada al origen | −1.623 | 1.713 | −5.208 a 1.963 |
| Pendiente | 1.0719 | 0.0312 | 1.0066 a 1.1372 |

El intervalo de la ordenada al origen contiene el 0, así que no hay evidencia de un desplazamiento constante. El intervalo de la pendiente queda arriba de 1: el medidor portátil lee cerca de 7% alto, de forma proporcional. Según la recta ajustada, la diferencia esperada (portátil menos microscopio) es de 0.54 µm a 30 µm, 1.97 µm a 50 µm y 3.41 µm a 70 µm.

Para comparar, los mínimos cuadrados ordinarios del portátil sobre el microscopio dan una pendiente de 1.0684, y el ajuste ortogonal estricto (λ = 1) da 1.0769. Las diferencias son pequeñas aquí porque los paneles cubren un rango (desviación estándar de 19 µm) mucho más amplio que el error de medición. Con paneles de un rango estrecho de producción, la pendiente de mínimos cuadrados quedaría todavía más abajo de la verdadera.

## Cómo interpretar los resultados

### En palabras sencillas

El punto de inicio de la línea está cerca de cero, y el rango de valores probables incluye el cero, así que el medidor portátil no tiene un desfase fijo. Su pendiente es 1.072, y el rango de valores probables para ella, de 1.007 a 1.137, queda arriba de 1, así que el medidor lee cerca de 7% alto, más en recubrimientos gruesos que en delgados. En el límite superior de 60 micrómetros eso es cerca de 2.7 micrómetros de más, suficiente para rechazar paneles que el microscopio aprobaría. Recalibra el medidor, o divide sus lecturas entre 1.072, y luego revisa qué tan cerca concuerdan las lecturas individuales, no solo la línea.

### Los detalles

- **Ordenada cerca de 0 y pendiente cerca de 1** significa que los métodos concuerdan en el rango probado.
- **Pendiente distinta de 1** significa un sesgo proporcional. Aquí, en el límite superior de especificación de 60 µm, el medidor lee unos 2.7 µm alto, así que rechazaría paneles cerca de ese límite que el microscopio aprobaría. Una corrección (restar la ordenada y dividir entre 1.072) o una nueva calibración lo resuelve.
- **Ordenada distinta de 0** significa un desplazamiento constante, a menudo un problema de ajuste a cero o un efecto del sustrato.
- **Intervalos anchos** significan muy pocas piezas o un rango muy estrecho. Amplía el rango antes de concluir que los métodos concuerdan.
- **Revisa también la dispersión de los puntos.** La recta describe la concordancia promedio. Si las lecturas individuales concuerdan lo suficiente depende de la dispersión alrededor de la recta, que una gráfica de concordancia de mediciones muestra directamente.

## Errores comunes

- **Usar mínimos cuadrados ordinarios.** Suponen que la referencia es exacta y sesgan la pendiente hacia cero.
- **Adivinar λ.** La pendiente depende de ella. Mide las dos repetibilidades con el mismo tipo de piezas.
- **Leer una correlación alta como concordancia.** Dos métodos pueden correlacionar a 0.99 (aquí 0.993) y aun así diferir en 7%. La correlación mide asociación, no concordancia.
- **Elegir piezas solo de la producción normal.** Un rango estrecho deja la pendiente incierta. Selecciona a propósito piezas de todo el rango.
- **Probar la pendiente contra 0.** La pregunta es si es igual a 1, no si difiere de 0.

## Preguntas frecuentes

### ¿Qué diferencia hay entre la regresión de Deming y la ortogonal?

La regresión ortogonal es el caso especial λ = 1, en el que las dos variables tienen la misma varianza del error y las distancias se miden perpendiculares a la recta. La regresión de Deming admite cualquier razón. Muchos programas usan los dos nombres para la misma herramienta.

### ¿Y si no conozco la razón de varianzas del error?

Corre un estudio corto de repetibilidad con cada método. Si no es posible, λ = 1 es un valor común cuando los dos métodos son de calidad parecida, pero reporta el supuesto y revisa cuánto cambia la pendiente con otros valores plausibles.

### ¿Puedo usar una prueba t pareada?

Una [prueba t pareada](learn:paired-t-test) sobre las diferencias solo prueba un desplazamiento constante. No detecta un sesgo proporcional, en el que las diferencias crecen con la lectura, como en este ejemplo.

### ¿Cuántas piezas necesito?

Al menos de 20 a 40, repartidas de forma pareja en todo el rango en que se usarán los instrumentos. Más piezas angostan los intervalos; un rango más amplio los angosta más rápido.
