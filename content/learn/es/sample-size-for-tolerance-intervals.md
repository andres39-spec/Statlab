---
title: Tamaño de muestra para intervalos de tolerancia
description: Cuántas muestras necesita un intervalo de tolerancia según cobertura y confianza: factores k exactos con datos normales y la regla binomial de 59 y 93.
slug: tamano-de-muestra-intervalos-de-tolerancia
category: power
tools: stat.power.tolerance-intervals
related: tolerance-intervals, sample-size-for-estimation, how-many-samples, capability-analysis-normal, normality-test
updated: 2026-12-02
---

El **tamaño de muestra para intervalos de tolerancia** te dice cuántas unidades probar para que un intervalo construido con ellas contenga al menos una proporción declarada de todos los valores individuales (la cobertura, como 99%) con una confianza declarada (como 95%). Con datos normales, el intervalo es x̄ ± k·s y el tamaño de muestra controla el factor k. Sin suponer una distribución, el intervalo va del valor más chico al más grande, y un argumento binomial exacto da el tamaño de muestra; de ahí salen los conocidos números 59 y 93.

## En palabras sencillas

Un cliente puede pedir pruebas de que casi todas las piezas, digamos 99 de cada 100, caen dentro de la especificación. Un rango construido a partir de una muestra para cubrir esa proporción de todas las piezas necesita suficientes unidades para ser confiable. Este cálculo encuentra cuántas probar: decenas de unidades si los valores siguen la conocida curva de campana, cientos si no supones nada sobre su forma, así como un sastre necesita menos pruebas cuando el cliente tiene una talla estándar conocida.

## Cuándo usarlo

- Un cliente, una norma o un protocolo de validación te pide demostrar que, por ejemplo, 99% de las piezas cae dentro de la especificación con 95% de confianza.
- Estás fijando una especificación o un límite de aceptación a partir de datos y necesitas que cubra casi todos los valores futuros.
- Quieres una demostración libre de distribución y necesitas el número mínimo de muestras.

## Cómo funciona

**Datos normales.** Un [intervalo de tolerancia](learn:tolerance-intervals) bilateral es x̄ ± k s. El factor k depende de n, de la cobertura p y de la confianza γ. Siempre es mayor que el cuantil normal z₍₁₊p₎/₂, porque tanto x̄ como s son inciertos, y se acerca a ese cuantil conforme n crece. El k exacto se obtiene por integración numérica (método de Odeh y Owen); la aproximación de Howe, k ≈ z₍₁₊p₎/₂ √((n − 1)(1 + 1/n)/χ²₁₋γ,n−1), queda dentro de cerca de 0.5% para n ≥ 10. Un límite unilateral x̄ + k s usa k = t′γ(n − 1, z_p√n)/√n, un cuantil de la t no central.

| n | Bilateral 95%/95% | Bilateral 99%/95% | Unilateral 95%/95% |
| --- | --- | --- | --- |
| 10 | 3.393 | 4.437 | 2.911 |
| 15 | 2.965 | 3.885 | 2.566 |
| 20 | 2.760 | 3.621 | 2.396 |
| 30 | 2.555 | 3.355 | 2.220 |
| 50 | 2.382 | 3.129 | 2.065 |
| 100 | 2.234 | 2.936 | 1.927 |
| límite | 1.960 | 2.576 | 1.645 |

Los valores bilaterales se calcularon por integración numérica y se revisaron por simulación: con n = 20 y k = 2.760, 2,000,000 muestras simuladas (NumPy, semilla 7) dieron 95.00% de confianza.

**No paramétrico.** Toma el menor y el mayor de n valores. La probabilidad de que encierren al menos una fracción p de la población no depende de la distribución:

```formula
Bilateral [mín, máx]:    confianza = 1 − n pⁿ⁻¹ + (n − 1) pⁿ
Unilateral (solo máx):   confianza = 1 − pⁿ   →   n ≥ ln(1 − γ) / ln(p)
```

La fórmula bilateral es la probabilidad de que al menos dos de los n valores caigan fuera de la fracción central p, un conteo binomial con probabilidad de éxito 1 − p.

| Cobertura / confianza | n bilateral | n unilateral |
| --- | --- | --- |
| 90% / 90% | 38 | 22 |
| 95% / 95% | 93 | 59 |
| 95% / 99% | 130 | 90 |
| 99% / 95% | 473 | 299 |

## Ejemplo

Una flecha torneada tiene una especificación de diámetro de 12.00 ± 0.09 mm. El proceso está centrado, con σ ≈ 0.024 mm y distribución normal en estudios anteriores. El cliente quiere un intervalo de tolerancia bilateral 99%/95% dentro de la especificación.

**Método normal.** El intervalo x̄ ± k s cabe si k s ≤ 0.09 mm, así que k debe ser a lo más 0.09/0.024 = 3.75. Con los factores exactos, n = 17 da k = 3.761 (demasiado grande) y **n = 18 da k = 3.709**. Esa es la n más chica que puede funcionar.

Pero s y x̄ van a variar, así que el intervalo que obtengas puede no caber aunque el proceso esté exactamente como se planeó. Una simulación de 200,000 estudios de un proceso centrado con σ = 0.024 mm (NumPy, semilla 42) muestra con qué frecuencia el intervalo 99%/95% cae dentro de 11.91 a 12.09 mm:

| n | k | Probabilidad de que el intervalo quepa |
| --- | --- | --- |
| 18 | 3.709 | 46% |
| 20 | 3.621 | 51% |
| 30 | 3.355 | 74% |
| 50 | 3.129 | 94% |

Con 18 flechas el estudio es casi un volado. Si quieres 90% o más de probabilidad de pasar, planea unas 50.

**Método no paramétrico.** Sin suponer normalidad, la cobertura 99%/95% necesita 473 flechas, todas dentro de la especificación.

```chart
{"type": "lines", "title": "Factor de tolerancia k contra tamaño de muestra", "x": ["10", "15", "20", "30", "50", "100"], "series": [{"name": "Bilateral 99%/95%", "y": [4.437, 3.885, 3.621, 3.355, 3.129, 2.936]}, {"name": "Bilateral 95%/95%", "y": [3.393, 2.965, 2.76, 2.555, 2.382, 2.234]}, {"name": "Unilateral 95%/95%", "y": [2.911, 2.566, 2.396, 2.22, 2.065, 1.927]}], "xLabel": "Tamaño de muestra n", "yLabel": "Factor k"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Dieciocho flechas son las mínimas que alguna vez podrían mostrar 99 de cada 100 flechas dentro de la especificación de 12.00 más o menos 0.09 mm, pero con 18 el rango cabrá solo cerca de la mitad de las veces, aun con un proceso exactamente como se planeó, porque el promedio y la dispersión de la muestra varían. Para tener 90% de probabilidad de éxito, planea unas 50 flechas. Sin suponer una curva de campana, la misma afirmación requiere 473 flechas, cada una dentro de la especificación. Revisa la forma de los datos antes de confiar en los números más pequeños.

### Los detalles

- **Lo que imprime StatLab.** Estadísticas › Potencia y tamaño de muestra › Tamaño de muestra para intervalos de tolerancia plantea la pregunta como Faulkenberry y Weeks: el intervalo debe cubrir al menos la cobertura con la confianza que elijas y, además, no ser innecesariamente ancho, cubriendo más de un porcentaje máximo solo con una probabilidad pequeña (5% por omisión). Dale ese máximo y encuentra la n más chica para los dos métodos; dale tamaños de muestra y muestra el máximo que permite cada uno y la confianza que alcanza el intervalo no paramétrico: para 95% de cobertura, 95.00% con 93 valores bilateral y 95.15% con 59 unilateral (94.79% y 94.90% con un valor menos); para 99% de cobertura, 95.02% con 473.
- **k baja rápido hasta unos 30 y despacio después.** La mayor parte de la ganancia por más muestras llega al principio.
- **"La n más chica que puede funcionar" no es "la n que va a funcionar".** Dimensiona para la probabilidad de éxito que necesitas, por simulación, como en la tabla de arriba.
- **La normalidad vale mucho.** El método normal necesita decenas de unidades donde el no paramétrico necesita cientos. Revisa la distribución con una [prueba de normalidad](learn:normality-test) y una gráfica de probabilidad, y no la supongas sin evidencia.
- **El plan no paramétrico es un plan pasa/no pasa.** Prueba 59 unidades para un límite unilateral 95%/95%; si todas quedan dentro del límite, la afirmación se sostiene. Con una falla, el plan necesita más unidades.

## Errores comunes

- **Confundir intervalos de tolerancia y de confianza.** Un intervalo de confianza para la media se encoge hasta un punto conforme n crece; un intervalo de tolerancia se acerca al rango de la población x̄ ± z σ.
- **Usar factores bilaterales para un límite unilateral,** o al revés. Difieren mucho: 2.760 contra 2.396 con n = 20.
- **Probar solo piezas consecutivas.** Las afirmaciones de cobertura son sobre toda la población, así que muestrea a través de lotes, turnos y herramientas.
- **Aplicar la regla de 59 o 93 con una falla en la muestra.** Las fórmulas suponen que el intervalo va del mínimo al máximo; con estadísticos de orden más adentro, la n necesaria crece.

## Preguntas frecuentes

### ¿Por qué 59 y 93 son tamaños de muestra tan comunes?

Son la n más chica para 95% de cobertura con 95% de confianza: 59 para un límite unilateral (1 − 0.95⁵⁹ = 0.952) y 93 para el rango bilateral de la muestra. No necesitan suponer una distribución.

### ¿59 es lo mismo que una demostración de confiabilidad con cero fallas?

Sí, matemáticamente. Probar 59 unidades sin fallas demuestra al menos 95% de confiabilidad con 95% de confianza, que es el mismo enunciado binomial unilateral.

### ¿Puedo usar el método normal con una transformación?

Sí. Si los datos son normales después de una transformación logarítmica o de Box-Cox, calcula el intervalo en la escala transformada y regresa sus extremos a la escala original.

### ¿Qué pasa si el proceso no está centrado?

Entonces el intervalo debe caber del lado más cercano al límite, lo que exige un k menor y más unidades. Una simulación con el desplazamiento esperado es la forma más sencilla de dimensionarlo.
