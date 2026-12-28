---
title: Regresión de Cox (riesgos proporcionales) con un ejemplo
description: Cómo la regresión de Cox compara el riesgo de falla entre condiciones sin suponer una distribución de vida, con un ejemplo de sellos de bomba.
slug: regresion-de-cox
category: reliability
tools: stat.reliability.cox
related: regression-with-life-data, reliability-distribution-analysis, binary-logistic-regression, repairable-systems
updated: 2026-12-27
---

La **regresión de Cox**, o modelo de riesgos proporcionales, relaciona el riesgo de falla con predictores como la condición de operación, el proveedor o una variable medida, usando tiempos a la falla que pueden estar censurados. No supone una distribución Weibull ni ninguna otra. En cambio, estima **razones de riesgo** (hazard ratios): cuántas veces más alta es la tasa de falla en una condición que en otra, en cualquier momento.

## En palabras sencillas

Algunas máquinas fallan antes que otras, y quieres saber qué sube el riesgo. La regresión de Cox compara qué tan seguido fallan las unidades en cualquier momento bajo distintas condiciones, como servicio limpio o sucio, o vibración alta o baja. Responde en múltiplos sencillos: las unidades en una condición fallan tantas veces más seguido que en otra. También aprovecha las unidades que no habían fallado cuando terminó el estudio, sin necesidad de saber cuándo fallarán.

## Cuándo usarla

- Tienes datos de campo o de prueba con tiempos de falla, algunos censurados, y varios factores que pueden afectar la vida.
- Te interesa saber qué factores aumentan el riesgo y cuánto, más que pronosticar una vida B10.
- Ninguna distribución de vida ajusta bien, o las unidades se observaron durante periodos muy distintos.
- Necesitas ajustar una comparación por otro factor, por ejemplo el tipo de servicio ajustado por la calidad de la instalación.

## Cómo funciona

El modelo dice que el riesgo de la unidad i en el tiempo t es un riesgo base común h₀(t) multiplicado por un factor que depende de sus predictores:

```formula
h(t | x) = h₀(t) · exp(β₁x₁ + β₂x₂ + …)
```

El riesgo base h₀(t) puede tener cualquier forma, porque los coeficientes no dependen de él. Los coeficientes se obtienen maximizando la **verosimilitud parcial**: en cada tiempo de falla, pregunta qué tan probable era que la unidad que falló, y no otra de las que seguían en riesgo, fuera la que fallara. Las unidades censuradas cuentan en los conjuntos de riesgo hasta que salen del estudio. Cuando varias unidades fallan al mismo tiempo, nadie sabe en qué orden lo hicieron, y comparten el conjunto de riesgo; este ejemplo usa el método de Efron para esos empates, el que StatLab trae por defecto. Una vez conocidos los coeficientes, el riesgo base sale de las fallas, y con él la proporción de unidades que siguen funcionando en cualquier condición.

Cada coeficiente se convierte en una razón de riesgo:

```formula
HR = exp(β)
```

Una HR de 2 para un factor sí/no significa que las unidades con el factor fallan al doble de tasa que las que no lo tienen, a cualquier edad. Para un predictor numérico, la HR aplica por cada unidad del predictor. Las pruebas usan el estadístico z = β / EE(β) para cada término y una prueba de razón de verosimilitud para el modelo completo.

El supuesto clave está en el nombre: los riesgos son **proporcionales**, así que la razón entre dos grupos se mantiene igual en el tiempo.

## Ejemplo

Una refinería da seguimiento durante dos años (730 días) a 20 bombas de proceso idénticas después de cambiar el diseño del sello. Diez bombas trabajan en servicio limpio y diez con lodo abrasivo. Al instalarlas, la cuadrilla de mantenimiento registra la vibración de cada bomba (mm/s). La respuesta son los días hasta la primera falla del sello; las bombas sin falla quedan censuradas (+) al final del estudio o cuando salieron de servicio.

| Limpio: días | Vibración | Lodo: días | Vibración |
| --- | --- | --- | --- |
| 110 | 4.1 | 368 | 2.5 |
| 222 | 4.2 | 170 | 4.0 |
| 119 | 3.8 | 7 | 4.0 |
| 730+ | 1.6 | 140 | 1.7 |
| 41 | 1.7 | 5 | 4.4 |
| 632+ | 2.5 | 159 | 2.5 |
| 170 | 4.1 | 438 | 2.0 |
| 134 | 4.4 | 17 | 3.1 |
| 730+ | 3.1 | 24 | 3.4 |
| 521+ | 3.9 | 730+ | 1.6 |

Hay 15 fallas de sello. Las estimaciones de supervivencia de Kaplan-Meier ya muestran la diferencia entre servicios:

```chart
{"type": "lines", "title": "Fracción de bombas sin falla de sello", "x": ["0", "100", "200", "300", "400", "500", "600", "700"], "series": [{"name": "Servicio limpio", "y": [1, 0.9, 0.5, 0.4, 0.4, 0.4, 0.4, 0.4]}, {"name": "Servicio con lodo", "y": [1, 0.6, 0.3, 0.3, 0.2, 0.1, 0.1, 0.1]}], "xLabel": "Días en servicio", "yLabel": "Supervivencia"}
```

El modelo de Cox con ambos predictores:

| Término | Coeficiente | EE | z | p | Razón de riesgo | IC de 95% |
| --- | --- | --- | --- | --- | --- | --- |
| Servicio con lodo | 1.490 | 0.605 | 2.47 | 0.014 | 4.44 | 1.36 a 14.5 |
| Vibración (mm/s) | 0.880 | 0.338 | 2.60 | 0.009 | 2.41 | 1.24 a 4.67 |

La prueba de razón de verosimilitud del modelo da χ² = 9.39 con 2 grados de libertad, p = 0.009, y la prueba de riesgos proporcionales no halla nada contra el modelo (p = 0.99).

- Una bomba en servicio con lodo tiene unas 4.4 veces la tasa de falla de sello de una bomba en servicio limpio con la misma vibración de instalación.
- Cada 1 mm/s adicional de vibración al instalar multiplica la tasa de falla por cerca de 2.41. Una bomba instalada a 4 mm/s tiene 2.41² ≈ 5.8 veces el riesgo de una instalada a 2 mm/s.

Aquí el ajuste importa. Sola, la variable de servicio da una HR de apenas 2.04 con p = 0.18. Las bombas con lodo se instalaron, por casualidad, con menos vibración (media de 2.92 mm/s contra 3.34 mm/s), lo que ocultaba parte del efecto del lodo hasta que la vibración entró al modelo.

Dos bombas fallaron a los 170 días, una en cada servicio, así que el método para los empates importa un poco. Con el método de Breslow, que usan algunos programas, los mismos datos dan 4.28 (1.31 a 13.9) para el lodo y 2.35 (1.22 a 4.54) para la vibración, con χ² = 9.03; elígelo en el cuadro de diálogo cuando compares con un resultado así.

### Qué imprime StatLab

**Estadísticas › Confiabilidad/Supervivencia › Regresión de Cox** da la tabla de arriba con las razones de riesgo bajo el nombre de **riesgo relativo**, las pruebas de razón de verosimilitud, de Wald y de puntaje del modelo y de cada término, la concordancia (la proporción de pares de bombas que el modelo pone en el orden correcto) y la supervivencia en valores de referencia: cada predictor numérico en su media y cada grupo en su primer nivel. Revisa los riesgos proporcionales con la prueba de Grambsch y Therneau, con la información propia de cada tiempo de falla, donde el software de calidad habitual usa su promedio, así que el valor p de esa revisión puede diferir un poco. Las gráficas de residuos muestran si el modelo ajusta (Cox-Snell), si un predictor necesita una curva (martingala), qué bombas se salen de lo esperado (devianza) y si un efecto cambia con el tiempo (Schoenfeld).

## Cómo interpretar los resultados

### En palabras sencillas

Las bombas en lodo abrasivo fallan cerca de 4.4 veces más seguido que las de servicio limpio con la misma vibración al instalarse, y cada 1 mm/s adicional de vibración al instalarse multiplica la tasa de fallas por cerca de 2.4. Con solo 15 fallas, el múltiplo del lodo es aproximado: podría estar entre cerca de 1.4 y 14.5, así que su dirección es clara pero su tamaño no. Mirar solo el tipo de servicio escondía parte del efecto del lodo, porque las bombas en lodo se instalaron, por casualidad, con menos vibración. Instalar las bombas con poca vibración conviene en cualquier servicio.

### Los detalles

- **Lee razones de riesgo, no coeficientes.** Una HR mayor que 1 aumenta el riesgo; menor que 1 lo reduce. Un intervalo que no incluye el 1 indica un efecto estadísticamente claro.
- **Mira el ancho del intervalo.** Con 15 fallas, la HR del lodo podría estar entre 1.4 y 14.5. La dirección es clara; el tamaño no.
- **Revisa los riesgos proporcionales.** Grafica ln(−ln S(t)) contra ln(t) para cada grupo: curvas más o menos paralelas apoyan el modelo. La revisión formal usa los residuos de Schoenfeld escalados: un valor p menor que 0.05 dice que un efecto cambia con el tiempo, y su gráfica muestra cuándo es más fuerte.
- **Recuerda lo que el modelo no da.** La supervivencia que estima termina en la última falla vista, porque nada le da forma al riesgo base más allá; para percentiles de vida y tiempos de misión más allá de los datos usa la [regresión Weibull](learn:regression-with-life-data).

## Errores comunes

- **Comparar grupos sin ajustar.** Como muestra el ejemplo, un segundo factor desbalanceado puede ocultar o exagerar un efecto.
- **Ignorar curvas de supervivencia que se cruzan.** Si un grupo falla temprano y el otro tarde, los riesgos no son proporcionales y una sola HR engaña.
- **Tratar las unidades censuradas como fallas o eliminarlas.** Las bombas retiradas por otras razones cuentan en los conjuntos de riesgo hasta que salen.
- **Ajustar muchos predictores con pocas fallas.** Una guía común es al menos diez fallas por predictor; este ejemplo, con 15 fallas y dos predictores, ya está por debajo, y por eso sus intervalos son tan anchos.
- **Confiar en un predictor que pone las fallas en perfecto orden.** Si cada unidad que falló tenía la carga más alta de las que seguían funcionando, ninguna razón finita les ajusta, y StatLab lo dice en vez de imprimir una enorme.

## Preguntas frecuentes

### ¿Qué diferencia hay entre razón de riesgo y riesgo relativo?

La razón de riesgo compara tasas de falla instantáneas entre las unidades que siguen funcionando. El riesgo relativo compara la probabilidad de fallar antes de un tiempo fijo. Son parecidos cuando las fallas son raras y se separan a medida que se acumulan.

### ¿Por qué se dice que la regresión de Cox es semiparamétrica?

El efecto de los predictores es paramétrico (el factor exp(βx)), pero el riesgo base queda totalmente libre. Por eso es robusta a la forma de la distribución de vida.

### ¿Puede la regresión de Cox manejar predictores que cambian con el tiempo?

Sí, con covariables dependientes del tiempo, como la carga de una bomba cada mes. Divide la vida de cada unidad en tramos en los que nada cambió, una fila por tramo: su inicio, su fin, los valores de los predictores en él y si terminó en una falla. En StatLab el inicio va en **Tiempo de inicio**, el fin en **Tiempo** y la unidad en **Conglomerados**.

### ¿Cuándo conviene más un modelo Weibull?

Cuando los datos siguen bien una Weibull y necesitas pronósticos como la vida B10 o la confiabilidad a un tiempo de misión, o cuando tienes que extrapolar más allá de los tiempos observados.
