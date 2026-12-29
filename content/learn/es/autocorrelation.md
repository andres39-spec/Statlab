---
title: Función de autocorrelación (ACF): cómo leerla, con ejemplo
description: Qué mide la función de autocorrelación, cómo leer los límites ±2/√n y la prueba de Ljung–Box, y por qué la autocorrelación importa en gráficas de control.
slug: autocorrelacion
category: time-series
tools: stat.time-series.autocorrelation
related: partial-autocorrelation, arima, cross-correlation, i-mr-chart, runs-test
updated: 2026-12-24
---

La **autocorrelación** es la correlación de una serie de tiempo consigo misma desplazada k periodos (el rezago). La **función de autocorrelación (ACF)** la reporta para los rezagos 1, 2, 3 y así sucesivamente. Una autocorrelación grande en el rezago 1 significa que cada valor se parece al anterior, como en un baño químico, la temperatura de un horno o una herramienta que se desgasta poco a poco. La ACF responde dos preguntas: ¿las observaciones consecutivas son independientes, como suponen la mayoría de las gráficas de control y de las pruebas?, y si no lo son, ¿qué tipo de modelo de series de tiempo las describe?

## En palabras sencillas

Las lecturas tomadas cerca en el tiempo suelen parecerse: si un baño está un poco alto esta hora, es probable que también esté un poco alto la siguiente. La autocorrelación mide qué tanto cada lectura se mueve con la anterior, o con la de dos pasos antes, y así. Importa porque la mayoría de las gráficas de control, que grafican los valores en orden, y de las pruebas suponen que cada lectura es nueva e independiente. Cuando las lecturas se apoyan unas en otras, esas herramientas pueden dar falsas alarmas, y necesitas saberlo antes de confiar en ellas.

## Cuándo usarla

- Antes de construir una gráfica de control o correr una prueba que supone observaciones independientes, sobre todo en procesos continuos que se muestrean seguido.
- Para revisar si un modelo de pronóstico o de regresión dejó un patrón en sus residuos.
- Para identificar un modelo [ARIMA](learn:arima): la forma de la ACF, junto con la [autocorrelación parcial](learn:partial-autocorrelation), sugiere el orden del modelo.
- Para encontrar estacionalidad: un pico en el rezago 12 en datos mensuales, o en el 7 en datos diarios, apunta a un ciclo que se repite.

## Cómo funciona

Para una serie y₁, …, yₙ con media ȳ, la autocorrelación en el rezago k es:

```formula
rₖ = Σₜ₌₁ⁿ⁻ᵏ (yₜ − ȳ)(yₜ₊ₖ − ȳ) / Σₜ₌₁ⁿ (yₜ − ȳ)²
```

Va de −1 a 1, como una correlación común. En una serie puramente aleatoria, cada rₖ está cerca de 0, y cerca del 95% de ellas caen dentro de los límites aproximados:

```formula
± 2 / √n
```

Una versión más cuidadosa, la fórmula de Bartlett, ensancha el límite en el rezago k para tomar en cuenta las autocorrelaciones de rezagos menores: SEₖ = √[(1 + 2·(r₁² + … + rₖ₋₁²)) / n], y el límite es ±2·SEₖ. StatLab, como el software de calidad habitual, pone la t de Student con n − 1 grados de libertad en lugar del 2 (2.0096 para 50 valores, 1.9801 para 120), así que sus límites en el rezago k son ±t(n − 1; 0.975)·SEₖ.

Para probar muchos rezagos a la vez, el **estadístico de Ljung–Box** combina las primeras K autocorrelaciones:

```formula
Q = n(n + 2) · Σₖ₌₁ᴷ rₖ² / (n − k)
```

Si la serie es aleatoria, Q sigue aproximadamente una distribución chi-cuadrada con K grados de libertad. Cuando Q se calcula sobre los residuos de un modelo ARMA ajustado, resta de K el número de coeficientes estimados.

## Cómo hacerlo en StatLab

Escribe las lecturas en una columna en orden de tiempo, tomadas a intervalos regulares. Elige **Estadísticas › Series de tiempo › Autocorrelación** y escoge la columna. Deja **Número de rezagos** en blanco para el de omisión, n/4 hasta 240 valores y √n + 45 por encima, o da un número de 1 a la mitad de los valores, a lo más 1000. **Diferencias en el rezago** toma primero cada valor menos el de esos pasos antes: 1 quita una tendencia, 12 una temporada mensual; 0, el de omisión, deja la serie como está. Las celdas vacías en los extremos de la columna se dejan fuera; un hueco dentro de la serie se rechaza, porque los rezagos cuentan con lecturas igualmente espaciadas, así que llénalo o acorta la serie. StatLab da la autocorrelación de cada rezago con el error estándar de Bartlett, su t, su límite y la Q de Ljung y Box con sus grados de libertad y su valor p, un correlograma con los límites como líneas punteadas que se ensanchan con el rezago, y las dos explicaciones. Con las lecturas de abajo reproduce cada autocorrelación y cada Q del artículo.

## Ejemplo

Una línea de galvanoplastia mide cada hora el aditivo abrillantador de su baño de níquel. Cincuenta lecturas (g/L), en orden:

4.16, 3.94, 3.98, 4.13, 4.10, 4.19, 4.42, 4.33, 4.19, 4.04, 4.11, 4.05, 4.02, 4.00, 4.08, 3.93, 3.76, 3.54, 3.82, 3.89, 4.10, 4.07, 3.96, 4.03, 4.01, 3.86, 3.79, 4.07, 4.09, 4.11, 4.05, 3.95, 4.07, 4.04, 3.94, 3.94, 3.85, 3.92, 4.08, 3.95, 4.14, 4.02, 4.03, 3.92, 3.92, 3.95, 3.91, 3.85, 3.82, 3.77

La media es 3.998 g/L y la desviación estándar 0.148. Para el rezago 1, la suma de productos de desviaciones vecinas es 0.6714 y la suma de desviaciones al cuadrado es 1.0703, así que r₁ = 0.6714 / 1.0703 = 0.627.

```chart
{"type": "bar", "title": "Autocorrelación de las lecturas horarias de abrillantador", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"], "values": [0.627, 0.343, 0.14, 0.046, 0.015, 0.003, -0.006, 0.041, -0.067, -0.186, -0.292, -0.224], "lines": [{"value": 0.283, "label": "+0.283"}, {"value": -0.283, "label": "−0.283"}], "yLabel": "Autocorrelación"}
```

El límite simple es ±2/√50 = ±0.283, que los rezagos 1 y 2 rebasan. El límite de StatLab en el rezago 1 es 2.0096/√50 = ±0.284, que r₁ = 0.627 rebasa con claridad; en el rezago 2 la fórmula de Bartlett lo ensancha a ±0.380, que r₂ = 0.343 no alcanza, porque buena parte del parecido a dos horas pasa por la hora intermedia. La ACF se apaga poco a poco (0.627, 0.343, 0.140), el patrón de un proceso autorregresivo de primer orden. El rezago 11, con −0.292, pasa de ±0.283 pero queda muy dentro de su propio límite de ±0.417, así que es compatible con el azar. La prueba de Ljung–Box confirma que la serie no es aleatoria:

| Rezagos K | Q | gl | Valor p |
| --- | --- | --- | --- |
| 6 | 28.49 | 6 | 0.00008 |
| 12 | 40.26 | 12 | 0.00007 |

**Por qué importa.** Una [gráfica I-MR](learn:i-mr-chart) estima sigma con el rango móvil promedio: aquí 0.0973 / 1.128 = 0.086 g/L, mucho menor que la desviación estándar general de 0.148, porque las lecturas vecinas se parecen. Unos límites basados en 0.086 serían demasiado estrechos para el lento vaivén del baño, y la gráfica daría señales seguido sin una causa asignable. El equipo puede muestrear con menos frecuencia, graficar los residuos de un modelo de series de tiempo o usar una gráfica diseñada para datos autocorrelacionados. El artículo de [ARIMA](learn:arima) ajusta un modelo a esta misma serie.

## Cómo interpretar los resultados

### En palabras sencillas

Cada lectura se parece mucho a la anterior: las vecinas se mueven juntas con fuerza, y el parecido se desvanece en dos o tres horas, que es como se comporta un baño que vaga despacio. Eso es un problema para una gráfica común de lecturas individuales, que juzga la variación por los saltos entre vecinas. Aquí esos saltos son pequeños, así que las líneas de la gráfica quedarían demasiado cerradas y daría muchas falsas alarmas. Toma lecturas con menos frecuencia, o grafica lo que un modelo de series de tiempo deja sin explicar.

### Los detalles

- **Un decaimiento lento y geométrico** sugiere un proceso autorregresivo, o una tendencia o un cambio de nivel si el decaimiento es muy lento.
- **Un corte brusco después del rezago q** sugiere un proceso de promedio móvil de orden q.
- **Picos en el rezago estacional** (4, 12, 7) indican un patrón estacional.
- **Signos que se alternan** sugieren sobrecorrección, como un operador que ajusta después de cada lectura.
- **Una barra apenas fuera de su límite entre muchos rezagos** es de esperarse por azar: con 20 rezagos, más o menos una lo cruzará.

## Errores comunes

- **Calcular la ACF de una serie con tendencia.** Una tendencia vuelve positivos todos los rezagos y oculta la estructura; diferencia o quita la tendencia primero.
- **Usar muy pocas observaciones.** Con n menor a unas 50, los límites son anchos y la ACF no es confiable más allá de unos pocos rezagos.
- **Ver demasiados rezagos.** Una guía común es llegar hasta unos n/4 rezagos.
- **Tratar la autocorrelación como causa especial.** Es una propiedad del proceso. Ignorarla en una gráfica de control produce falsas alarmas; una [prueba de corridas](learn:runs-test) con los mismos datos también señalaría falta de aleatoriedad.

## Preguntas frecuentes

### ¿Qué es una autocorrelación "significativa"?

Una que rebasa el límite ±2/√n, o el límite más ancho de Bartlett en rezagos mayores. Toma con cautela un solo rezago en el límite y mira el patrón general y la prueba de Ljung–Box.

### ¿Por qué r₁ no es exactamente la correlación de Pearson entre yₜ y yₜ₊₁?

La ACF usa la media general y la suma de cuadrados general en el denominador, en lugar de medias separadas para las dos partes desplazadas. En series largas los dos números son muy parecidos.

### ¿Qué diferencia hay entre la ACF y la PACF?

La ACF en el rezago k incluye los vínculos indirectos a través de los rezagos intermedios; la autocorrelación parcial los elimina. Un proceso AR(1) tiene una ACF que decae lentamente y una PACF que se corta después del rezago 1.

### ¿Puedo usar la ACF para revisar los residuos de una regresión?

Sí. Si los residuos en orden de tiempo muestran autocorrelación, los errores estándar y los valores p de la regresión son demasiado pequeños, y puede hacer falta un modelo de series de tiempo o un término rezagado.
