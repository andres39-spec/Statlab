---
title: Análisis probit para datos de esfuerzo-respuesta (pasa/no pasa)
description: Cómo el análisis probit ajusta la probabilidad de falla contra el esfuerzo en pruebas pasa/no pasa, con un ejemplo de caída y los niveles para 5% y 10%.
slug: analisis-probit
category: reliability
tools: stat.reliability.probit
related: binary-logistic-regression, accelerated-life-testing, reliability-distribution-analysis, normal-distribution-explained
updated: 2026-12-27
---

El **análisis probit** modela la probabilidad de que una unidad falle en función del esfuerzo que se le aplica, cuando cada prueba solo da pasa o no pasa. No puedes ver el esfuerzo exacto al que habría fallado cada unidad, solo si sobrevivió al nivel que aplicaste. El análisis probit supone que esas resistencias ocultas siguen una distribución normal (u otra) y la estima, para que puedas leer el esfuerzo al que falla el 1%, el 10% o el 50% de las unidades.

## En palabras sencillas

Algunas pruebas solo te dicen pasa o no pasa: una carcasa que se deja caer se rompe o no. Nunca ves la altura exacta que habría roto cada unidad, solo si sobrevivió a la que elegiste. El análisis probit arma, a partir de muchos resultados de pasa o no pasa en varios niveles, cómo varía la resistencia de una unidad a otra, para que puedas decir a qué nivel fallarían 1, 10 o 50 unidades de cada 100.

## Cuándo usarlo

- Pruebas de caída, impacto, reventamiento o choque en las que cada unidad se prueba una vez a un nivel fijo y registras pasa o no pasa.
- Fusibles, iniciadores de bolsas de aire, detonadores o relevadores probados para "opera / no opera" a varios niveles de entrada.
- Pruebas dieléctricas o de aislamiento a voltajes fijos, registrando ruptura o no ruptura.
- Cualquier prueba pasa/no pasa en la que quieras un límite de esfuerzo con una probabilidad de falla declarada, no solo un porcentaje de aprobación.

## Cómo funciona

Imagina que cada unidad tiene una resistencia S. Una unidad probada al esfuerzo x falla si S ≤ x. Si la resistencia es normal con media μ y desviación estándar σ, la probabilidad de falla al esfuerzo x es:

```formula
P(x) = Φ( (x − μ) / σ )
```

donde Φ es la distribución acumulada normal estándar. Dicho de otro modo, Φ⁻¹(P) = β₀ + β₁x es una recta, con β₁ = 1/σ y β₀ = −μ/σ. Φ⁻¹ es el "probit" que da nombre al método.

En cada nivel de esfuerzo i pruebas nᵢ unidades y observas rᵢ fallas. Los parámetros se obtienen por máxima verosimilitud, a partir de la probabilidad binomial de cada conteo observado:

```formula
ln L = Σ [ rᵢ · ln P(xᵢ) + (nᵢ − rᵢ) · ln(1 − P(xᵢ)) ]
```

Una vez conocidos μ y σ, el esfuerzo al que falla una fracción p de las unidades es:

```formula
x_p = μ + z_p · σ
```

con z_p el cuantil normal estándar (z = −1.645 para 5%, −1.282 para 10%). Otras distribuciones dan modelos parecidos: la logística da el análisis logit ([regresión logística binaria](learn:binary-logistic-regression)), y usar ln(x) como esfuerzo da una resistencia lognormal. Una prueba de bondad de ajuste compara las fallas observadas y esperadas en cada nivel.

El intervalo de x_p es **fiducial**, por el método de Fieller: todos los x en los que la recta ajustada no se distingue de z_p a ese nivel. No está centrado en la estimación, y se ensancha más rápido del lado donde los datos escasean. Cuando la pendiente es demasiado incierta (g = z²·Var(b₁)/b₁² de 1 o más) no existe un intervalo finito, y StatLab lo dice.

## Cómo hacerlo en StatLab

1. Pon un esfuerzo por fila, con cuántas unidades se probaron ahí y cuántas cedieron; o una unidad por fila, con su esfuerzo y su resultado.
2. Elige **Estadísticas › Confiabilidad/Supervivencia › Análisis probit…**. Escoge el **Esfuerzo**, las **Unidades que cedieron** y las **Unidades probadas** (ninguna cuando cada fila es una unidad).
3. Escoge la **Distribución**: normal para el probit clásico, logística para logit, o lognormal, loglogística o Weibull para resistencias que no pueden ser negativas.
4. Para comparar tipos de unidad, como dos proveedores, da los **Grupos**. Si algunas unidades ceden sin ningún esfuerzo, da la proporción que conoces o pide que se estime.

StatLab da los coeficientes, la media o localización y la dispersión, el esfuerzo de cada porcentaje con su intervalo fiducial, la probabilidad de aguantar en los esfuerzos que pidas, la resistencia de cada grupo contra los demás, las pruebas de pendientes iguales y de grupos iguales, las pruebas de ajuste de Pearson y de la devianza, y dos gráficas: la proporción que cedió en cada esfuerzo, y la misma en papel de probabilidad.

## Ejemplo

Un fabricante de escáneres portátiles prueba la carcasa dejando caer unidades sobre concreto. Deja caer una vez quince unidades nuevas desde cada una de seis alturas, y el inspector registra si la carcasa se agrieta:

| Altura (m) | 0.6 | 0.8 | 1.0 | 1.2 | 1.4 | 1.6 |
| --- | --- | --- | --- | --- | --- | --- |
| Unidades | 15 | 15 | 15 | 15 | 15 | 15 |
| Agrietadas | 0 | 2 | 3 | 9 | 11 | 14 |

El ajuste probit normal por máxima verosimilitud:

| Estimación | Valor | EE |
| --- | --- | --- |
| Resistencia media μ (altura al 50%) | 1.184 m | 0.047 |
| Desviación estándar σ | 0.283 m | 0.049 |

En forma de regresión, probit(P) = −4.185 + 3.535 × altura. La curva ajustada contra las fracciones observadas:

```chart
{"type": "lines", "title": "Fracción de carcasas agrietadas por altura de caída", "x": ["0.6", "0.8", "1.0", "1.2", "1.4", "1.6"], "series": [{"name": "Observado", "y": [0, 0.133, 0.2, 0.6, 0.733, 0.933]}, {"name": "Ajuste probit", "y": [0.02, 0.087, 0.258, 0.523, 0.778, 0.929]}], "xLabel": "Altura de caída (m)", "yLabel": "Fracción agrietada"}
```

Las grietas esperadas en cada altura (15 × P ajustada) son 0.29, 1.31, 3.87, 7.84, 11.67 y 13.94. El estadístico de bondad de ajuste de Pearson es 1.49 con 6 − 2 = 4 grados de libertad, p = 0.83, así que nada aquí contradice el modelo normal. (En cinco de las seis alturas se esperan menos de 5 grietas o menos de 5 carcasas intactas, así que la prueba es aproximada.)

Las alturas a las que se agrietan las fracciones elegidas, con intervalos fiduciales de 95%:

| Fracción agrietada | Altura | Intervalo fiducial de 95% |
| --- | --- | --- |
| 50% | 1.184 m | 1.088 a 1.285 m |
| 10% | 0.821 m | 0.613 a 0.940 m |
| 5% | 0.718 m | 0.463 a 0.857 m |
| 1% | 0.526 m | 0.178 a 0.706 m |

Para 10%: 1.184 − 1.282 × 0.283 = 0.821 m. Si el requisito es que no más del 5% de las carcasas se agriete en una caída de 0.75 m desde un mostrador, la estimación (0.718 m) se queda corta, y el extremo inferior del intervalo (0.46 m) muestra qué tan lejos del requisito podría estar el diseño. A 0.8 m el modelo espera que aguante el 91.3% de las carcasas (79.2% a 97.1%).

## Cómo interpretar los resultados

### En palabras sencillas

La mitad de las carcasas se agrietaría en una caída de unos 1.18 m, y una de cada diez a unos 0.82 m. El modelo se ajusta bien a las grietas vistas en cada altura. El requisito, no más de 5 grietas de cada 100 desde 0.75 m, no se cumple: 5 de cada 100 se agrietarían desde unos 0.72 m, y tomando en cuenta la incertidumbre podría ser tan bajo como 0.46 m. Las alturas para proporciones pequeñas descansan en el extremo del modelo, así que llevan la mayor incertidumbre. Refuerza la carcasa y vuelve a probar con más caídas en las alturas bajas, donde importa la respuesta.

### Los detalles

- **Revisa primero la prueba de bondad de ajuste.** Un valor p pequeño indica que la curva normal no describe los datos; prueba con ln(esfuerzo) o con un modelo logístico.
- **Reporta los percentiles con intervalos.** La altura al 1% depende de la cola del modelo, muy por debajo de la mayoría de los datos, y su intervalo es amplio.
- **Interpreta σ como la dispersión de la resistencia.** Un σ pequeño indica unidades consistentes que fallan en una banda estrecha de esfuerzo; un σ grande apunta a variación en el material o el ensamble.
- **Fíjate en los niveles que probaste.** La mayor parte de la información viene de niveles donde unas unidades pasan y otras fallan. Los niveles donde todo pasa o todo falla aportan poco.

## Errores comunes

- **Volver a probar la misma unidad a niveles crecientes.** El daño se acumula, así que la resistencia ya no es la de una unidad nueva. Cada unidad debe recibir una sola prueba, salvo que el método esté diseñado para pruebas escalonadas.
- **Usar muy pocas unidades por nivel.** Con 3 unidades por nivel, las fracciones observadas saltan de 33% en 33% y el ajuste es muy incierto.
- **Extrapolar a 0.1% o a 1 ppm.** La cola normal es un supuesto; datos con 15 unidades por nivel no pueden confirmarla ahí.
- **Poner todos los niveles en un extremo.** Si casi todo se agrieta en todas las alturas probadas, no se pueden separar μ y σ.

## Preguntas frecuentes

### ¿Qué diferencia hay entre el análisis probit y el logit?

Usan curvas distintas para P(x): la normal en probit y la logística en logit. Ambas son muy parecidas entre 10% y 90% y se diferencian sobre todo en las colas, donde la logística es más pesada.

### ¿Uso el esfuerzo o el logaritmo del esfuerzo?

Usa el que ajuste mejor y tenga sentido físico. Las resistencias que no pueden ser negativas y son asimétricas, como la presión de reventamiento, suelen ajustar mejor con ln(esfuerzo).

### ¿Qué son los límites fiduciales?

Son los límites que StatLab pone a un percentil de esfuerzo, por el método de Fieller, como suele hacerlo el software de probit. La aproximación normal simple, estimación ± z × error estándar, daría 0.672 a 0.970 m para la altura del 10%; el intervalo fiducial, 0.613 a 0.940 m, llega más abajo, donde los datos dicen menos, y es el más honesto de los dos en las colas.

### ¿En qué se diferencia StatLab del software de calidad habitual?

Los errores estándar de StatLab salen de la información esperada y no se ensanchan cuando el ajuste es malo (el software de calidad habitual puede multiplicarlos por un factor de heterogeneidad); en su lugar dice que el ajuste es malo. Los intervalos fiduciales y las pruebas son los usuales. Los modelos normit y logit coinciden con la [regresión logística binaria](learn:binary-logistic-regression) con los mismos datos.

### ¿Cómo elijo los niveles de esfuerzo?

Repártelos en el rango donde la falla pasa de rara a común, idealmente de cerca de 10% a 90%. Una corrida piloto corta, o el método de subir y bajar (escalera), ayuda a encontrar primero ese rango.
