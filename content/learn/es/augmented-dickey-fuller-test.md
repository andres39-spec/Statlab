---
title: Prueba de Dickey-Fuller aumentada: buscar una raíz unitaria
description: Cómo la prueba de Dickey-Fuller aumentada revisa si una serie de tiempo tiene raíz unitaria, cómo elegir rezagos y términos deterministas, y cómo leer tau.
slug: prueba-de-dickey-fuller-aumentada
category: time-series
tools: stat.time-series.dickey-fuller
related: arima, forecast-with-best-arima, autocorrelation, trend-analysis
updated: 2026-12-02
---

La **prueba de Dickey-Fuller aumentada (ADF)** revisa si una serie de tiempo tiene una **raíz unitaria**, es decir, si los choques nunca se desvanecen: la serie deambula como una caminata aleatoria en lugar de regresar a una media fija o a una recta de tendencia fija. La respuesta decide si hay que diferenciar la serie antes de ajustar un modelo [ARIMA](learn:arima), y advierte contra regresiones entre series que deambulan, que pueden mostrar relaciones fuertes pero sin sentido.

## En palabras sencillas

Algunos procesos tienen un hogar: si los empujas, regresan, como una pelota dentro de un tazón. Otros no tienen hogar: cada empujón se queda, y las lecturas vagan como alguien que camina sin rumbo. La prueba de Dickey-Fuller aumentada mira lecturas tomadas en el tiempo y pregunta de qué tipo son. La respuesta importa antes de pronosticar, porque una serie que vaga se estudia por sus cambios de un periodo al siguiente y no por sus niveles.

## Cuándo usarla

- Estás eligiendo d, el número de diferencias, para un modelo ARIMA.
- Una gráfica muestra una serie que se aleja por largos tramos y quieres saber si regresa a su media pero despacio, o si de verdad deambula.
- La [función de autocorrelación](learn:autocorrelation) decae muy lentamente.
- Planeas hacer una regresión de una serie de tiempo sobre otra y quieres evitar una regresión espuria.

## Cómo funciona

La prueba ajusta una regresión del cambio de la serie sobre su nivel anterior y sobre k cambios rezagados:

```formula
Δyₜ = α + γ·yₜ₋₁ + δ₁·Δyₜ₋₁ + … + δₖ·Δyₜ₋ₖ + eₜ
τ = γ̂ / EE(γ̂)
```

- **Hipótesis nula:** γ = 0, una raíz unitaria. El nivel no tiene ninguna fuerza que lo regrese a una media.
- **Alternativa:** γ < 0, la serie es estacionaria y regresa a su media (o a su tendencia).
- **Los cambios rezagados** absorben la autocorrelación de corto plazo para que los errores sean casi independientes; esa es la parte "aumentada". Este artículo elige k con AIC sobre una muestra común.
- **Términos deterministas:** sin constante, con constante (la serie varía alrededor de una media distinta de cero) o con constante y tendencia (la serie regresa a una recta de tendencia). Cada caso tiene sus propios valores críticos.

El estadístico τ no sigue una distribución t bajo la hipótesis nula, aunque se calcula como un estadístico t. Sus valores críticos salen de las tablas de Dickey–Fuller, refinadas por las tablas de superficie de respuesta de MacKinnon. Valores aproximados para muestras grandes:

| Términos deterministas | 1% | 5% | 10% |
| --- | --- | --- | --- |
| Ninguno | −2.57 | −1.94 | −1.62 |
| Constante | −3.43 | −2.86 | −2.57 |
| Constante + tendencia | −3.96 | −3.41 | −3.13 |

Estos valores son aproximados; en series cortas son algo más negativos. Para n = 60 con constante y un cambio rezagado, una simulación de caminatas aleatorias de 60 puntos da unos −3.54, −2.93 y −2.60. Rechaza la raíz unitaria cuando τ queda **por debajo** (es más negativo) del valor crítico.

## Ejemplo

Las temperaturas del tanque de temple del [pronóstico con el mejor ARIMA](learn:forecast-with-best-arima): promedios diarios (°C) durante 60 días, listados ahí.

```chart
{"type": "lines", "title": "Temperatura diaria del tanque de temple", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31", "32", "33", "34", "35", "36", "37", "38", "39", "40", "41", "42", "43", "44", "45", "46", "47", "48", "49", "50", "51", "52", "53", "54", "55", "56", "57", "58", "59", "60"], "series": [{"name": "Temperatura", "y": [30.8, 30.5, 30.5, 30.7, 30.7, 31.1, 31.2, 31.6, 32.5, 32.6, 32.7, 32.5, 32.5, 31.9, 31.3, 31.0, 31.3, 32.0, 31.6, 31.1, 31.2, 30.2, 29.5, 29.2, 29.7, 30.2, 30.3, 30.2, 30.0, 30.6, 30.7, 30.6, 30.7, 30.7, 30.6, 30.0, 29.8, 29.4, 29.8, 30.4, 30.6, 31.0, 31.0, 31.6, 31.8, 32.2, 31.8, 31.7, 30.9, 29.5, 28.7, 27.9, 27.6, 28.6, 28.6, 28.3, 28.3, 28.5, 28.5, 28.4]}], "xLabel": "Día", "yLabel": "Temperatura (°C)"}
```

**Nivel, con constante.** La serie no tiene una tendencia clara, así que la prueba usa una constante. AIC elige un cambio rezagado (k = 1). Con 58 observaciones útiles:

| Término | Coeficiente | EE |
| --- | --- | --- |
| Constante | 2.7021 | 1.3826 |
| yₜ₋₁ (γ) | −0.0891 | 0.0452 |
| Δyₜ₋₁ | 0.4823 | 0.1214 |

τ = −0.0891 / 0.0452 = −1.97. Queda muy por arriba del valor crítico al 10% (unos −2.60 para este tamaño de muestra), así que no se rechaza la raíz unitaria. Un valor p simulado es de alrededor de 0.30. El resultado no depende de la elección de rezagos:

```chart
{"type": "bar", "title": "Tau de la prueba ADF para el nivel de temperatura según los cambios rezagados", "categories": ["k = 0", "k = 1", "k = 2", "k = 3", "k = 4"], "values": [-0.932, -1.97, -1.902, -1.836, -1.544], "yLabel": "tau"}
```

Con constante y tendencia, τ = −3.13, que tampoco alcanza el valor al 5% de unos −3.41.

**Diferencias.** Al probar los cambios diarios Δyₜ de la misma forma, AIC elige k = 0 y γ̂ = −0.577, τ = −4.78 (58 observaciones), muy por debajo del valor al 1%. Los cambios son estacionarios.

**Conclusión.** El nivel de temperatura se comporta como una serie con raíz unitaria, y sus primeras diferencias son estacionarias, así que d = 1. Esto coincide con el modelo ARIMA(1,1,0) elegido en el artículo del mejor ARIMA. En la práctica, la temperatura del tanque no regresa sola a un nivel fijo; se mueve con las condiciones ambientales y la carga, así que el taller la trata como algo que hay que controlar y no como algo que se corrige solo.

## Cómo interpretar los resultados

### En palabras sencillas

La temperatura diaria del tanque parece de las que vagan: cada día se corrige cuando mucho cerca del 9% de cualquier distancia a su promedio, un jalón tan débil que no se distingue de no tener jalón. En cambio, sus cambios de un día a otro sí se asientan alrededor de un nivel estable. Así que los pronósticos deben trabajar con los cambios diarios, y en la práctica la temperatura hay que controlarla, porque no regresa sola a un valor fijo.

### Los detalles

- **τ por debajo del valor crítico:** rechaza la raíz unitaria; modela la serie en niveles (d = 0).
- **τ por arriba:** no puedes rechazar la raíz unitaria; diferencia la serie y vuelve a probar.
- **El coeficiente γ̂** muestra qué tan fuerte es la fuerza hacia la media: −0.089 significa que, si acaso, solo se corrige cerca del 9% de una desviación por día.
- **Resultados que cambian con el número de rezagos** piden cautela; compáralos con la gráfica y la ACF.

## Errores comunes

- **Usar valores críticos de la tabla t.** Los valores comunes −1.96 o −1.67 rechazarían demasiado seguido.
- **Elegir mal los términos deterministas.** Omitir una tendencia que sí existe hace que una serie estacionaria alrededor de una tendencia parezca tener raíz unitaria.
- **Muy pocos rezagos.** La autocorrelación que queda en los errores distorsiona el tamaño de la prueba.
- **Leer "no se rechaza" como prueba de raíz unitaria.** La prueba tiene poca potencia en series cortas; una serie de 60 puntos que regresa lentamente a su media a menudo no rechaza.

## Preguntas frecuentes

### ¿Por qué la prueba es "aumentada"?

La prueba original de Dickey–Fuller no tiene cambios rezagados y supone errores independientes. Agregar cambios rezagados resuelve los errores autocorrelacionados.

### ¿Qué hago si la prueba ADF y la gráfica no coinciden?

No confíes en ninguna por sí sola. Un cambio de nivel puede imitar una raíz unitaria, y una serie que regresa lentamente puede no rechazar. Una prueba complementaria cuya hipótesis nula es la estacionariedad, como la prueba KPSS, puede ayudar.

### ¿Cómo obtengo un valor p?

Con las aproximaciones de MacKinnon o por simulación, como aquí. Como la distribución no es estándar, los valores p son aproximados.

### ¿Necesito la prueba si la serie tiene una tendencia clara?

Una tendencia clara deja abierta la pregunta de si es una recta fija o una caminata aleatoria con deriva. Usa la versión con constante y tendencia, que admite una recta de tendencia fija en la alternativa. Si la serie resulta estacionaria alrededor de una tendencia, un [análisis de tendencia](learn:trend-analysis) es un modelo razonable.
