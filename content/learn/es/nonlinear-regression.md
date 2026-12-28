---
title: Regresión no lineal: qué es y cómo ajustarla, con ejemplo
description: Cómo la regresión no lineal ajusta curvas de crecimiento o decaimiento exponencial, por qué necesita valores iniciales y cómo leer sus parámetros e intervalos.
slug: regresion-no-lineal
category: regression
tools: stat.regression.nonlinear
related: fitted-line-plot, regression-analysis, response-optimizer, confidence-intervals-explained
updated: 2026-12-27
---

La **regresión no lineal** ajusta por mínimos cuadrados una ecuación cuyos parámetros entran de forma no lineal, como y = θ₁(1 − e^(−θ₂x)). Tú eliges la forma de la curva a partir de la física o de la experiencia; el ajuste encuentra los valores de los parámetros, sus errores estándar y la dispersión de los residuos. Los parámetros suelen tener un significado físico, como una resistencia final o una constante de velocidad, y esa es la razón principal para usarla en lugar de un polinomio.

## En palabras sencillas

Algunas relaciones siguen una curva cuya forma conoces por la física o la experiencia, como una resistencia que sube rápido al principio y luego se estabiliza hacia un techo. La regresión no lineal ajusta ese tipo de curva a tus datos y encuentra los números que la definen, como el techo y qué tan rápido se acerca a él. Esos números suelen tener un significado físico, y por eso son más útiles que una curva de uso general.

## Cuándo usarla

- La respuesta sube o baja hacia una meseta: resistencia de un adhesivo durante el curado, temperatura de una pieza que se enfría al aire, pérdida de humedad en un secador.
- Conoces una forma teórica (Arrhenius, Michaelis–Menten, una ley de potencia con desplazamiento) y quieres sus parámetros.
- Un polinomio ajusta los datos que tienes pero se porta mal fuera de ellos, o sus coeficientes no significan nada.
- Necesitas una cantidad derivada, como el tiempo para llegar al 90% de la resistencia total, con un intervalo.

Si el modelo es lineal en sus parámetros (una recta, un polinomio o una suma de funciones conocidas de x), usa el [análisis de regresión](learn:regression-analysis) o la [gráfica de línea ajustada](learn:fitted-line-plot): no necesitan valores iniciales y dan respuestas exactas.

## Cómo funciona

Un modelo es no lineal cuando al menos un parámetro no es solo un multiplicador de algo que puedes calcular a partir de x. En y = θ₁(1 − e^(−θ₂x)), θ₂ está dentro de la exponencial, así que no hay una fórmula para la solución de mínimos cuadrados. El ajuste trabaja por iteraciones:

1. Das **valores iniciales** para cada parámetro, sacados de una gráfica o de la física.
2. El método de **Gauss–Newton** sustituye la curva por una aproximación lineal alrededor de los valores actuales, con la matriz J de derivadas parciales del modelo respecto a cada parámetro, y resuelve ese problema lineal de mínimos cuadrados para obtener una corrección:

```formula
θ(nuevo) = θ + (JᵀJ)⁻¹ Jᵀ (y − f(x, θ))
```

3. Repite hasta que la suma de cuadrados del error (SCE) deja de cambiar. Los programas prácticos agregan una protección, como reducir el paso a la mitad o el método de Levenberg–Marquardt, para que un mal paso no empeore el ajuste.

Al converger, el método reporta, con n puntos y p parámetros:

```formula
S = √(SCE / (n − p))        EE(θⱼ) = S · √[(JᵀJ)⁻¹]ⱼⱼ
```

Los intervalos del 95% de costumbre, θ ± t · EE con n − p grados de libertad, se basan en la misma aproximación lineal, así que son **aproximados**. Funcionan bien cuando la curva es casi recta en la región donde pueden moverse los parámetros, y peor con pocos puntos o modelos muy curvos. En esos casos, los intervalos de verosimilitud perfilada son más exactos.

A diferencia de la regresión lineal, el R² no es confiable en modelos no lineales, porque no se cumple la división habitual de la suma de cuadrados total. Juzga el ajuste por S y por las gráficas de residuos.

## Cómo hacerlo en StatLab

Elige **Estadísticas › Regresión › Regresión no lineal**, la respuesta y su predictor, y luego la **Curva**: una subida hasta un nivel, un acercamiento a un nivel, decaimiento o crecimiento, dos decaimientos a la vez, Michaelis-Menten, potencias, curvas en S (logística, Gompertz, Weibull, Hill) o un pico. O elige **Mi propia fórmula** y escribe a qué es igual la respuesta, como `total*(1 - exp(-tasa*x))`: x es el predictor, y cualquier otro nombre es un número por encontrar. Con varios predictores, escribe en la fórmula los nombres de sus columnas.

No necesitas valores iniciales para las curvas de la lista, ni para una fórmula propia con hasta tres parámetros en los que no es lineal: StatLab prueba una cuadrícula de ellos en tus datos y se queda con los mejores. En **Valores iniciales y límites** puedes dar los tuyos, mantener un parámetro dentro de límites o dejarlo fijo en un valor que conoces. Gauss–Newton es el método por defecto y Levenberg–Marquardt la otra opción; cuando el elegido no llega a un mínimo, StatLab prueba el otro antes de rendirse, y acepta un ajuste solo donde la pendiente de la SCE es 0 salvo redondeo y toda dirección va hacia arriba.

StatLab da cada estimación con su error estándar y su **intervalo de verosimilitud perfilada**, los intervalos de Wald y las correlaciones de las estimaciones en tablas aparte, S junto a la S de una recta, la prueba de falta de ajuste cuando se repiten condiciones, predicciones con sus dos intervalos, la curva con sus bandas y cuatro gráficas de los residuos. Ajusta por mínimos cuadrados simples: las ponderaciones, que el software de calidad habitual ofrece, todavía no están.

## Ejemplo

Un laboratorio califica un adhesivo estructural. Se pegan probetas de corte por traslape, se curan a temperatura ambiente y se jalan cada 2 horas. Resistencia al corte (MPa):

| Tiempo de curado (h) | 2 | 4 | 6 | 8 | 10 | 12 | 14 | 16 | 18 | 20 | 22 | 24 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Resistencia (MPa) | 4.4 | 8.2 | 9.2 | 12.7 | 13.4 | 14.3 | 15.1 | 15.7 | 16.6 | 17.5 | 17.7 | 18.0 |

La resistencia debería acercarse a una meseta, así que el ingeniero ajusta el modelo:

```formula
Resistencia = θ₁ · (1 − e^(−θ₂ · tiempo))
```

θ₁ es la resistencia con curado completo y θ₂ la velocidad de curado por hora. Valores iniciales: θ₁ = 18 (la lectura más alta) y θ₂ = 0.1. Gauss–Newton converge en seis iteraciones:

| Parámetro | Estimación | EE | IC del 95% aproximado (Wald) | IC del 95% de verosimilitud perfilada |
| --- | --- | --- | --- | --- |
| θ₁ (MPa) | 18.579 | 0.423 | 17.636 a 19.523 | 17.691 a 19.632 |
| θ₂ (1/h) | 0.12856 | 0.00803 | 0.11066 a 0.14646 | 0.11114 a 0.14788 |

S = 0.505 MPa con 10 grados de libertad (t = 2.228). Una recta por los mismos puntos tiene S = 1.485 MPa, el triple.

| Tiempo de curado (h) | 2 | 4 | 6 | 8 | 10 | 12 | 14 | 16 | 18 | 20 | 22 | 24 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Ajustado (MPa) | 4.21 | 7.47 | 9.99 | 11.94 | 13.44 | 14.61 | 15.51 | 16.20 | 16.74 | 17.16 | 17.48 | 17.73 |
| Residuo | 0.19 | 0.73 | −0.79 | 0.76 | −0.04 | −0.31 | −0.41 | −0.50 | −0.14 | 0.34 | 0.22 | 0.27 |

```chart
{"type": "lines", "title": "Resistencia al corte durante el curado, medida y ajustada", "x": ["2", "4", "6", "8", "10", "12", "14", "16", "18", "20", "22", "24"], "series": [{"name": "Medida", "y": [4.4, 8.2, 9.2, 12.7, 13.4, 14.3, 15.1, 15.7, 16.6, 17.5, 17.7, 18.0]}, {"name": "Ajustada", "y": [4.21, 7.47, 9.99, 11.94, 13.44, 14.61, 15.51, 16.2, 16.74, 17.16, 17.48, 17.73]}], "xLabel": "Tiempo de curado (h)", "yLabel": "Resistencia al corte (MPa)"}
```

La pregunta de producción es cuándo se pueden manipular las piezas, al 90% de la resistencia total. Según el modelo, t₉₀ = ln(10)/θ₂ = 17.9 h. Al propagar la incertidumbre de los parámetros (el método delta) se obtiene un error estándar de 1.12 h y un intervalo aproximado del 95% de 15.4 a 20.4 h. Escribir la curva con t₉₀ como parámetro, `total*(1 - exp(-ln(10)*x/t90))`, da directamente la misma estimación y el mismo error estándar, con un intervalo de verosimilitud perfilada de 15.6 a 20.7 h, un poco más largo del lado tardío. La planta fija el tiempo de manipulación en 21 h.

## Cómo interpretar los resultados

### En palabras sencillas

El adhesivo va hacia una resistencia de curado completo de unos 18.6 MPa, y cada hora cierra cerca del 12% de lo que le falta. La curva ajusta bien: los puntos quedan a unos 0.8 MPa de ella, tres veces más cerca que con una línea recta. La pregunta de producción era cuándo llegan las piezas al 90% de su resistencia completa: a unas 17.9 horas, posiblemente entre 15.6 y 20.7 horas, así que la planta fijó el tiempo de manejo en 21 horas. Los datos llegan hasta 18.0 MPa, así que el techo se asoma un poco más allá de ellos; tiempos de curado más largos en la prueba lo fijarían mejor.

### Los detalles

- **Lee los parámetros como física.** θ₁ = 18.6 MPa es la resistencia a la que se dirige el adhesivo; los datos llegan hasta 18.0 MPa, así que el ajuste extrapola un poco, y su intervalo (±0.94 MPa) muestra cuánto.
- **Revisa los residuos.** Se quedan dentro de unos ±0.8 MPa sin una tendencia clara. Hay un tramo de cinco residuos negativos de 10 a 18 h, pero una [prueba de corridas](learn:runs-test) sobre los signos encuentra 5 corridas donde se esperan 7 (p ≈ 0.23), algo común por azar. Una corrida larga de positivos al principio y negativos al final indicaría que la curva verdadera tiene otra forma, como una curva en S con un arranque lento.
- **Vigila la correlación entre parámetros.** Aquí θ₁ y θ₂ tienen una correlación de −0.89: una meseta un poco más alta con una velocidad un poco menor ajusta casi igual de bien. Tiempos de curado más largos en la prueba los separarían.
- **Prefiere los intervalos de verosimilitud perfilada.** Los de Wald toman la curva como recta alrededor de la estimación, así que siempre son parejos a ambos lados. Los perfilados siguen la curva: θ₁ podría ser más alta con más facilidad que más baja, de 17.691 a 19.632 contra 17.636 a 19.523 de Wald. Con 12 puntos y una curva suave casi coinciden; con cinco puntos quizá no. Cuando los datos no fijan ningún límite superior o inferior, StatLab lo dice en lugar de dar un número.

## Errores comunes

- **Malos valores iniciales.** Lejos de la respuesta, Gauss–Newton puede divergir o quedarse en un mínimo local. Grafica los datos y lee valores aproximados en la gráfica.
- **Elegir una forma con demasiados parámetros.** Una curva de cuatro parámetros ajustada a ocho puntos puede converger a valores sin sentido con errores estándar enormes.
- **Reportar R².** Puede verse alto en un mal ajuste no lineal. Reporta S y muestra los residuos.
- **Ignorar una dispersión que cambia.** Si la dispersión crece con la respuesta, los mínimos cuadrados dan demasiado peso a los puntos ruidosos; considera ponderaciones o una transformación.
- **Extrapolar la meseta.** Si la prueba termina mucho antes de que la curva se aplane, la estimación de la meseta depende casi por completo de la forma supuesta.

## Preguntas frecuentes

### ¿Qué diferencia hay entre regresión lineal y no lineal?

La linealidad se refiere a los parámetros, no a la forma de la curva. y = b₀ + b₁x + b₂x² es curva pero lineal en b₀, b₁ y b₂, así que los mínimos cuadrados ordinarios la resuelven directamente. y = θ₁(1 − e^(−θ₂x)) es no lineal en θ₂ y necesita iteraciones.

### ¿Por qué no converge mi regresión no lineal?

Por lo general por valores iniciales lejanos a la solución, un modelo que los datos no pueden sostener (demasiados parámetros o ningún dato donde la curva se dobla) o parámetros en escalas muy distintas. Prueba mejores valores iniciales, un modelo más simple o unidades reescaladas. StatLab escala los parámetros por su cuenta y busca los inicios en los datos, así que ahí la razón habitual es la segunda: deja fijo un parámetro que conozcas, o mide donde la curva se dobla.

### ¿Puedo linealizar el modelo?

A veces: sacar logaritmos convierte y = a·e^(bx) en una recta. Pero el logaritmo también cambia cómo se comportan los errores, así que las estimaciones difieren de un ajuste no lineal. Usa la transformación solo si la dispersión es multiplicativa.

### ¿Cómo obtengo un intervalo de confianza para una cantidad derivada?

Usa el método delta, como en el ejemplo, o reajusta el modelo con esa cantidad como parámetro (aquí, escribir el modelo en términos de t₉₀ en lugar de θ₂) para que el ajuste reporte directamente su error estándar.

### ¿En qué se diferencia StatLab del software de calidad habitual?

Las estimaciones, los errores estándar, S y los dos tipos de intervalo siguen las mismas fórmulas. StatLab itera hasta que el redondeo lo detiene, donde el software de calidad habitual se detiene cuando un desplazamiento relativo baja de una tolerancia, así que los últimos dígitos pueden diferir; encuentra los valores iniciales por ti; y no toma ponderaciones. Su búsqueda reproduce cada dígito certificado de las 27 regresiones no lineales de los conjuntos de datos de referencia estadística del NIST, desde los dos puntos iniciales que da el NIST.
