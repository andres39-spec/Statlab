---
title: Regresión de Poisson para conteos de defectos, con ejemplo
description: Cómo la regresión de Poisson modela conteos como defectos por rollo, con un desplazamiento de exposición, y cómo leer razones de tasas y la sobredispersión.
slug: regresion-de-poisson
category: regression
tools: stat.regression.poisson
related: binary-logistic-regression, u-chart, c-chart, two-sample-poisson-rate-test, regression-analysis
updated: 2026-12-02
---

La **regresión de Poisson** modela un conteo, como el número de defectos en un rollo, de fallas por mes o de llamadas por turno, en función de uno o más predictores. Ajusta el logaritmo del conteo esperado como una recta en los predictores, así que los conteos predichos nunca son negativos y cada coeficiente se convierte en una **razón de tasas**: el factor por el que se multiplica la tasa de defectos cuando el predictor sube una unidad.

## En palabras sencillas

Cuando el resultado que te importa es un conteo, como defectos en un rollo o fallas por mes, este método lo liga con los ajustes que podrían moverlo. En lugar de sumar un número fijo de defectos por paso, multiplica la tasa, como el interés de un préstamo: cada paso hacia arriba en un ajuste multiplica el conteo esperado por el mismo factor. Su respuesta es ese factor para cada ajuste, y nunca predice un conteo negativo.

## Cuándo usarla

- La respuesta es un conteo de eventos: poros, huecos, rayones, paros, quejas.
- La cantidad de oportunidad cambia de una fila a otra (metros cuadrados inspeccionados, horas de operación, unidades fabricadas) y quieres tasas, no conteos crudos.
- Quieres saber qué ajustes del proceso cambian la tasa, y cuánto.
- Los conteos son lo bastante pequeños para que una regresión ordinaria sobre los números crudos se porte mal (muchos ceros, dispersión que crece con la media).

Para vigilar una tasa de defectos en el tiempo, usa una [gráfica U](learn:u-chart) o una [gráfica C](learn:c-chart). Para comparar la tasa de dos grupos, basta una [prueba de tasa de Poisson de 2 muestras](learn:two-sample-poisson-rate-test). Para pasa/no pasa por unidad, usa la [regresión logística binaria](learn:binary-logistic-regression).

## Cómo funciona

Se supone que el conteo yᵢ sigue una distribución de Poisson con media μᵢ, ligada a los predictores mediante el logaritmo:

```formula
ln(μᵢ) = ln(tᵢ) + β₀ + β₁x₁ᵢ + … + βₖxₖᵢ
```

El término ln(tᵢ) es el **desplazamiento** (offset): el logaritmo de la exposición (área, tiempo o unidades) de la fila i, con un coeficiente fijo de 1. Con él, el modelo describe la tasa por unidad de exposición, μᵢ/tᵢ. Si la exposición no varía, omítelo.

Los coeficientes se estiman por máxima verosimilitud con **mínimos cuadrados reponderados iterativamente**: en cada paso, los pesos son las medias ajustadas actuales y la respuesta de trabajo es zᵢ = ηᵢ − ln(tᵢ) + (yᵢ − μᵢ)/μᵢ, hasta que los coeficientes dejan de cambiar. Luego:

- **Razón de tasas** = e^(β·Δx): cuánto se multiplica la tasa con un cambio Δx.
- **Devianza**: compara el modelo con un ajuste perfecto. La caída de la devianza respecto al modelo con solo la constante da una prueba de razón de verosimilitud de todos los predictores.
- **Bondad de ajuste**: la devianza y la chi-cuadrada de Pearson, cada una comparada con chi-cuadrada con n − p grados de libertad. Su cociente entre los grados de libertad debe andar cerca de 1. Un cociente muy por encima de 1 indica **sobredispersión**: más dispersión de la que permite la Poisson, lo que deja los errores estándar demasiado pequeños.

## Ejemplo

Una línea de recubrimiento inspecciona rollos de película recubierta en busca de poros. El ingeniero sospecha de la velocidad de la línea (m/min) y de la temperatura del secador (°C). En dos semanas se corren 16 rollos con combinaciones planeadas, y una cámara automática inspecciona un tramo de cada rollo, de área variable:

| Rollo | Velocidad | Secador (°C) | Área (m²) | Poros | Rollo | Velocidad | Secador (°C) | Área (m²) | Poros |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 40 | 110 | 50 | 9 | 9 | 40 | 120 | 60 | 7 |
| 2 | 40 | 130 | 60 | 9 | 10 | 40 | 140 | 50 | 1 |
| 3 | 50 | 120 | 55 | 10 | 11 | 50 | 110 | 45 | 10 |
| 4 | 50 | 140 | 45 | 7 | 12 | 50 | 130 | 55 | 2 |
| 5 | 60 | 110 | 50 | 9 | 13 | 60 | 120 | 50 | 10 |
| 6 | 60 | 130 | 60 | 10 | 14 | 60 | 140 | 60 | 8 |
| 7 | 70 | 120 | 40 | 16 | 15 | 70 | 110 | 45 | 14 |
| 8 | 70 | 140 | 55 | 12 | 16 | 70 | 130 | 50 | 12 |

Con ln(área) como desplazamiento, IRLS converge en cinco iteraciones:

| Término | Coef | EE del coef. | Z | P | Razón de tasas por 10 unidades | IC del 95% |
| --- | --- | --- | --- | --- | --- | --- |
| Constante | −0.997 | 1.019 | −0.98 | 0.328 | | |
| Velocidad | 0.03016 | 0.00768 | 3.93 | < 0.001 | 1.352 | 1.163 a 1.572 |
| Temperatura del secador | −0.01963 | 0.00751 | −2.61 | 0.009 | 0.822 | 0.709 a 0.952 |

```formula
Poros por m² = exp(−0.997 + 0.03016·Velocidad − 0.01963·Secador)
```

| Prueba | Chi-cuadrada | GL | P |
| --- | --- | --- | --- |
| Razón de verosimilitud (ambos términos) | 22.10 | 2 | < 0.001 |
| Bondad de ajuste por devianza | 15.01 | 13 | 0.307 |
| Bondad de ajuste de Pearson | 13.05 | 13 | 0.444 |

```chart
{"type": "lines", "title": "Poros ajustados por 100 m² según la velocidad, con dos temperaturas de secador", "x": ["40", "50", "60", "70"], "series": [{"name": "Secador 110 °C", "y": [14.2, 19.2, 26.0, 35.2]}, {"name": "Secador 140 °C", "y": [7.9, 10.7, 14.4, 19.5]}], "xLabel": "Velocidad de la línea (m/min)", "yLabel": "Poros por 100 m²"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La velocidad de línea sube la tasa de poros: cada 10 m/min extra la multiplica por 1.35, 35% más. Un secador más caliente la baja: cada 10 grados extra la multiplica por 0.82, 18% menos. Ambos vínculos son demasiado fuertes para ser azar. Los efectos se multiplican, así que la peor esquina probada, rápido y frío, da unas 4.5 veces más poros que la mejor, lento y caliente. Los conteos se dispersan más o menos lo que el modelo espera, así que sus rangos son confiables. Lo siguiente es probar si un secador a 150 grados es seguro para la película, para que la línea pueda correr más rápido.

### Los detalles

- **Las razones de tasas son lo principal.** Cada 10 m/min adicionales multiplican la tasa de poros por 1.35 (35% más), y cada 10 °C adicionales en el secador la multiplican por 0.82 (18% menos).
- **Los efectos se multiplican.** El modelo predice unos 7.9 poros por 100 m² a 40 m/min y 140 °C, y unos 35.2 a 70 m/min y 110 °C, un factor de 4.5 entre la mejor y la peor esquina probadas.
- **Revisa primero la dispersión.** La chi-cuadrada de Pearson entre sus grados de libertad es 13.05 / 13 = 1.00, así que la dispersión de Poisson ajusta y los errores estándar son confiables. Si hubiera sido 2 o 3, los intervalos serían demasiado angostos; entonces sería más seguro un modelo cuasi-Poisson o binomial negativo.
- **La prueba de cada término.** Quitar la velocidad del modelo sube la devianza en 15.93 (p < 0.001); quitar la temperatura del secador la sube en 6.89 (p = 0.009). Estas pruebas de razón de verosimilitud coinciden con las pruebas Z de la tabla y son más confiables con conteos pequeños.
- **Pesa el compromiso.** Correr más rápido cuesta poros; un secador más caliente recupera parte. Un experimento de seguimiento puede averiguar si 150 °C es seguro para la película.

## Errores comunes

- **Omitir el desplazamiento.** Los rollos inspeccionados en más área muestran más poros sin ninguna otra razón. Sin ln(área), el modelo confunde la longitud inspeccionada con efectos del proceso.
- **Modelar la tasa como respuesta.** Dividir los conteos entre el área y correr una regresión ordinaria ignora que una tasa de 40 m² es más ruidosa que una de 60 m².
- **Ignorar la sobredispersión.** Los defectos suelen agruparse (un empalme malo causa diez poros). Revisa el cociente de Pearson; si está muy por encima de 1, amplía los intervalos.
- **Leer los coeficientes como conteos.** Un coeficiente es un cambio en el logaritmo de la tasa. Conviértelo en razón de tasas.
- **Usarla para proporciones.** Si cada unidad tiene o no tiene el defecto, el conteo de unidades defectuosas de n es binomial. Usa regresión logística.

## Preguntas frecuentes

### ¿Qué es el desplazamiento (offset) en la regresión de Poisson?

Un término con su coeficiente fijo en 1, por lo general el logaritmo de la exposición. Convierte el modelo de conteos en un modelo de tasas, de modo que las filas con más área, tiempo o unidades tengan proporcionalmente más eventos esperados.

### ¿Cómo sé si mis datos tienen sobredispersión?

Divide la chi-cuadrada de Pearson (o la devianza) entre sus grados de libertad. Valores cercanos a 1 están bien. Valores de 1.5 o más, sobre todo con muestras grandes, apuntan a sobredispersión, a menudo por agrupamiento o por un predictor que falta.

### ¿Qué diferencia hay entre la regresión de Poisson y una gráfica U?

Una gráfica U sigue la tasa de defectos en el tiempo y señala periodos inusuales. La regresión de Poisson explica la tasa con predictores como la velocidad y la temperatura. Usa la gráfica para encontrar cuándo cambió algo y la regresión para encontrar qué mueve la tasa.

### ¿Puedo usar la regresión de Poisson con conteos de cero?

Sí. Los ceros son resultados normales de una Poisson. Si hay muchos más ceros de los que predice el modelo, quizá necesites un modelo inflado en ceros.
