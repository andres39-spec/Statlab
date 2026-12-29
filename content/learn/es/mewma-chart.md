---
title: Gráfica MEWMA: EWMA multivariada para corrimientos pequeños
description: Cómo la gráfica MEWMA suaviza varias variables correlacionadas con λ, por qué su límite h sale de tablas de longitud de corrida y un ejemplo de secador.
slug: grafica-mewma
category: control-charts
tools: stat.control-charts.multivariate.mewma
related: ewma-chart, t-squared-chart, generalized-variance-chart, cusum-chart, correlation
updated: 2026-12-02
---

Una **gráfica MEWMA** (promedio móvil ponderado exponencialmente multivariado) hace con varias variables correlacionadas lo que la [gráfica EWMA](learn:ewma-chart) hace con una. Suaviza el vector de mediciones en el tiempo con un peso λ y luego reduce el vector suavizado a un solo número, una distancia T² al objetivo. Como el suavizado junta evidencia de muchas observaciones, detecta corrimientos pequeños y sostenidos del vector de medias mucho antes que la [gráfica T²](learn:t-squared-chart), que mira una observación a la vez.

## En palabras sencillas

Cuando dos o más mediciones de un producto normalmente se mueven juntas, una gráfica MEWMA las vigila como conjunto. Lleva un promedio móvil de cada medición en el que las muestras recientes pesan más y las viejas se desvanecen, y luego convierte en un solo número qué tanto se ha alejado ese conjunto de promedios de sus objetivos. Como el promedio móvil acumula evidencia de muchas muestras, detecta un corrimiento pequeño y duradero mucho antes que mirar una muestra a la vez.

## Cuándo usarla

- Mides dos o más características correlacionadas en cada unidad o muestra, y los corrimientos que importan son pequeños: de unas 0.5 a 1.5 en la distancia multivariada que se define abajo.
- Los cambios suelen ser graduales o persistir una vez que ocurren: una alimentación que se desvía, un intercambiador que se ensucia, una herramienta que se desgasta despacio.
- Tienes una base estable que da el vector objetivo μ₀ y la matriz de covarianzas Σ.

Para sobresaltos grandes y repentinos, la [gráfica T²](learn:t-squared-chart) reacciona al menos igual de rápido y es más fácil de leer; muchas plantas usan las dos. Para la dispersión en lugar de la ubicación, usa la [gráfica de varianza generalizada](learn:generalized-variance-chart). Si las variables son casi independientes, una [gráfica EWMA](learn:ewma-chart) o [CUSUM](learn:cusum-chart) por variable es más sencilla.

## Cómo funciona

Con xᵢ el vector de mediciones en el tiempo i, y a partir de Z₀ = 0:

```formula
Zᵢ = λ(xᵢ − μ₀) + (1 − λ)Zᵢ₋₁
Σ_Zᵢ = λ/(2 − λ) · [1 − (1 − λ)²ⁱ] · Σ
T²ᵢ = Zᵢ′ Σ_Zᵢ⁻¹ Zᵢ
```

La gráfica muestra T²ᵢ y da señal cuando supera un límite h. No hay LCI. Usar la covarianza exacta, que cambia con el tiempo, Σ_Zᵢ, hace que los primeros puntos sean tan sensibles como los siguientes; en i = 1 el estadístico es igual a la T² ordinaria de la primera observación. Con λ = 1, la gráfica es la gráfica T².

El tamaño de un corrimiento del vector de medias se mide con la distancia multivariada

```formula
δ = √( (μ₁ − μ₀)′ Σ⁻¹ (μ₁ − μ₀) )
```

y las longitudes de corrida de la gráfica dependen solo de δ, no de la dirección del corrimiento. A diferencia de la EWMA univariada, h no es un simple múltiplo de σ: depende de p y de λ, y se elige con tablas publicadas de longitud de corrida o por simulación para una longitud promedio de corrida (ARL) en control objetivo. Para p = 2 y λ = 0.1, una simulación de 80,000 corridas para este artículo ubicó h = 8.8 en una ARL en control de unas 200 muestras. Con esos valores, un corrimiento de δ = 1 que empieza después de 20 muestras en control se detectó en promedio tras unas 10 muestras; una gráfica T² con la misma ARL en control (límite 10.60) necesita unas 42.

Usa solo la prueba 1, un punto arriba de h. Los valores MEWMA consecutivos están muy correlacionados, así que las pruebas de rachas y zonas de las [pruebas de causas especiales](learn:special-cause-tests) no aplican. Cuando el proceso está en control, cada T²ᵢ sigue una distribución chi-cuadrada con p grados de libertad, así que la línea central de la gráfica de abajo es su mediana, 1.39 para p = 2, solo como referencia.

## Ejemplo

Un secador por aspersión de una planta lechera produce leche descremada en polvo. Cada hora se analiza una muestra de humedad y densidad aparente. Con un mes estable, μ₀ = (3.50 %, 0.600 g/mL), con desviaciones estándar de 0.10 % y 0.010 g/mL y una correlación de 0.5, porque las dos responden a la temperatura de salida del secador. El equipo usa λ = 0.1 y h = 8.8.

| Muestra | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Humedad (%) | 3.50 | 3.43 | 3.34 | 3.56 | 3.51 | 3.50 | 3.69 | 3.59 |
| Densidad aparente (g/mL) | 0.609 | 0.603 | 0.581 | 0.592 | 0.609 | 0.604 | 0.611 | 0.620 |
| T² MEWMA | 1.08 | 1.84 | 2.04 | 1.03 | 0.40 | 0.36 | 0.32 | 2.01 |

| Muestra | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Humedad (%) | 3.49 | 3.59 | 3.51 | 3.63 | 3.64 | 3.61 | 3.50 |
| Densidad aparente (g/mL) | 0.600 | 0.602 | 0.590 | 0.598 | 0.594 | 0.591 | 0.578 |
| T² MEWMA | 1.55 | 1.68 | 0.96 | 2.22 | 4.66 | 7.53 | 10.60 |

- Muestra 1: Z₁ = 0.1 × (0.00, 0.009) = (0, 0.0009). Aquí Σ_Z = 0.01 Σ, así que T²₁ es igual a la T² ordinaria de la primera muestra: desviaciones estandarizadas de 0 y 0.9 dan (0.9²)/(1 − 0.5²) = 1.08.
- Muestra 2: Z₂ = 0.1 × (−0.07, 0.003) + 0.9 × (0, 0.0009) = (−0.0070, 0.00111). El factor de Σ_Z es 0.1/1.9 × (1 − 0.9⁴) = 0.0181, lo que da T²₂ = 1.84.

```chart
{"type": "control", "title": "Gráfica MEWMA de humedad y densidad aparente del polvo", "y": [1.08, 1.84, 2.04, 1.03, 0.4, 0.36, 0.32, 2.01, 1.55, 1.68, 0.96, 2.22, 4.66, 7.53, 10.6], "center": 1.39, "ucl": 8.8, "limitNames": ["h", "h"], "xLabel": "Muestra", "yLabel": "T² MEWMA"}
```

La MEWMA cruza h en la muestra 15. Ninguna de las 15 muestras es inusual por sí sola: la mayor T² ordinaria es 6.45, muy abajo del límite de 11.83 de la gráfica T² con parámetros conocidos, y las gráficas de individuos de humedad y de densidad no muestran señal en ninguna de las ocho pruebas. Pero las muestras 9 a 15 promedian 3.567 % de humedad y 0.593 g/mL de densidad, más húmedas y más ligeras que el objetivo al mismo tiempo, un corrimiento de alrededor de δ = 1.2. Una limpieza del evaporador antes de la muestra 9 había dejado el concentrado con menos sólidos, así que el secador producía un polvo más húmedo y esponjoso. Se corrigieron los ajustes del evaporador.

## Cómo interpretar los resultados

### En palabras sencillas

La gráfica da la señal en la muestra 15. Ninguna muestra se veía rara por sí sola, y las gráficas de humedad y de densidad por separado no mostraban nada. Pero desde la muestra 9, el polvo salió más húmedo y más ligero que el objetivo al mismo tiempo, un patrón que las dos mediciones rara vez muestran juntas por casualidad. La causa fue una limpieza del evaporador antes de la muestra 9 que dejó el concentrado con menos sólidos. Para ver qué medición se movió, mira el promedio móvil de cada una; aquí la humedad subió mientras la densidad bajó. Después de corregir una causa, reinicia la gráfica desde el objetivo.

### Los detalles

- **Un punto arriba de h** indica que el vector de medias suavizado se movió. El corrimiento pudo empezar varias muestras antes; busca hacia atrás dónde empezó a subir T².
- **Para ver qué variable se movió**, revisa los componentes de Zᵢ, o las EWMA individuales, divididos entre sus desviaciones estándar. En el ejemplo, el componente de humedad subió mientras el de densidad bajó.
- **Los valores atípicos aislados se amortiguan.** Una muestra extrema mueve Z solo λ veces su desviación, así que mantén una gráfica T² para los sobresaltos grandes.
- **Después de una señal y una corrección**, reinicia Z en cero.

## Errores comunes

- **Usar el límite de la EWMA univariada.** h depende de p y de λ; las fórmulas L·σ de la gráfica de una variable no aplican.
- **Estimar Σ con datos que tienen corrimientos.** Una Σ inflada hace lenta la gráfica. Arma la base con un periodo estable, como en la fase I de una [gráfica T²](learn:t-squared-chart).
- **Aplicar reglas de rachas.** El estadístico suavizado se queda por diseño largos tramos del mismo lado de su mediana.
- **Elegir λ después de ver los datos.** Elige λ para el corrimiento más pequeño que vale la pena detectar (λ más pequeña para corrimientos más pequeños) y h para la tasa de falsas alarmas que puedes tolerar, antes de graficar.

## Preguntas frecuentes

### ¿Cómo elijo λ y h?

Elige λ entre 0.05 y 0.2 para corrimientos pequeños, más pequeña cuanto menor sea δ. Luego toma h de una tabla de longitud de corrida o de una simulación para tus valores de p y λ y la ARL en control que quieres. Para p = 2 y λ = 0.1, h = 8.8 da una ARL en control cercana a 200.

### ¿Qué significa δ?

δ es la distancia del vector de medias corrido respecto a μ₀, en unidades que toman en cuenta la dispersión de cada variable y su correlación. Un corrimiento contra la correlación, como el del ejemplo, da una δ mayor que el mismo cambio en bruto a favor de ella.

### ¿Es mejor la MEWMA que varias gráficas EWMA separadas?

Cuando las variables están correlacionadas, sí: usa la correlación y tiene una sola tasa de falsas alarmas para todo el conjunto. Con p gráficas EWMA separadas, la tasa total de falsas alarmas crece con p, y los corrimientos que van contra la correlación son más difíciles de ver.

### ¿Puedo usar medias de subgrupos?

Sí. Usa los vectores de medias de los subgrupos como xᵢ y Σ/n en lugar de Σ.
