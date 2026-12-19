---
title: Regresión logística binaria y razón de momios, con ejemplo
description: Cómo la regresión logística binaria modela un resultado pasa/no pasa y cómo leer coeficientes, razones de momios, devianza y pruebas de bondad de ajuste.
slug: regresion-logistica-binaria
category: regression
tools: stat.regression.binary-logistic
related: ordinal-logistic-regression, nominal-logistic-regression, poisson-regression, regression-analysis, two-proportions-test
updated: 2026-12-02
---

La **regresión logística binaria** modela la probabilidad de un resultado de sí o no, como defectuosa o buena, pasa o no pasa, en función de uno o más predictores. Ajusta una recta en la escala del logaritmo de los momios, lo que mantiene cada probabilidad predicha entre 0 y 1. Cada coeficiente se convierte en una **razón de momios** (odds ratio): cuántas veces se multiplican los momios del evento cuando el predictor sube una unidad.

## En palabras sencillas

Algunos resultados son sí o no: una tarjeta tiene un defecto o no lo tiene. La regresión logística binaria encuentra cómo cambia la probabilidad de un sí con un ajuste, por ejemplo cómo baja la probabilidad de una tarjeta defectuosa cuando el horno trabaja más caliente. Dibuja una curva en forma de S que siempre queda entre nunca y siempre, y te dice con cuánta fuerza cada ajuste empuja esa probabilidad hacia arriba o hacia abajo.

## Cuándo usarla

- La respuesta es binaria: una pieza pasa o no pasa una prueba, una unión tiene un hueco o no, un cliente devuelve una unidad o no.
- Quieres saber qué ajustes del proceso cambian la probabilidad de defecto, y cuánto.
- Quieres predecir la probabilidad de defecto con un ajuste, o encontrar el ajuste que la baja de una meta.
- Tus datos tienen una fila por unidad (0 o 1) o una fila por ajuste con el número de eventos y el número de ensayos.

Para un resultado con más de dos niveles ordenados (bueno, marginal, malo), usa la [regresión logística ordinal](learn:ordinal-logistic-regression); para categorías sin orden, la [regresión logística nominal](learn:nominal-logistic-regression). Para conteos de defectos por unidad, usa la [regresión de Poisson](learn:poisson-regression). Para comparar solo dos grupos, basta una [prueba de dos proporciones](learn:two-proportions-test).

## Cómo funciona

El modelo liga la probabilidad p del evento con los predictores mediante el logit, el logaritmo de los momios:

```formula
ln( p / (1 − p) ) = β₀ + β₁x₁ + … + βₖxₖ        p = 1 / (1 + e^−(β₀ + β₁x₁ + … + βₖxₖ))
```

Los coeficientes se estiman por máxima verosimilitud. No hay una fórmula cerrada, así que el ajuste usa **mínimos cuadrados reponderados iterativamente** (IRLS): empezando con b = 0, repite un paso de mínimos cuadrados ponderados hasta que los coeficientes dejan de cambiar. Con mᵢ ensayos, yᵢ eventos y los valores actuales pᵢ y ηᵢ (el predictor lineal) en la fila i:

```formula
wᵢ = mᵢpᵢ(1 − pᵢ)    zᵢ = ηᵢ + (yᵢ − mᵢpᵢ) / wᵢ    b(nuevo) = (XᵀWX)⁻¹ XᵀWz
```

Los errores estándar salen de (XᵀWX)⁻¹ al converger. La salida que puedes esperar:

- **Coeficientes, EE y Z** (Coef / EE), con valores p de la distribución normal (pruebas de Wald).
- **Razón de momios** = e^(b·Δx) para un cambio Δx del predictor, con un intervalo de confianza a partir de e^((b ± 1.96·EE)·Δx).
- **Devianza**: el doble de la diferencia de log-verosimilitud entre tu modelo y un ajuste perfecto. La caída de la devianza respecto al modelo con solo la constante da una **prueba de razón de verosimilitud** de todos los predictores, que se compara con una distribución chi-cuadrada.
- **Bondad de ajuste**: con datos agrupados, los estadísticos de devianza y de Pearson comparados con chi-cuadrada con (grupos − coeficientes) grados de libertad. Un valor p pequeño significa que el modelo no describe bien los datos. Con una fila por unidad, usa en su lugar la prueba de Hosmer–Lemeshow.

## Ejemplo

Una línea SMT tiene defectos de falta de mojado en un conector después del reflujo. El ingeniero de proceso corre 40 tarjetas con cada una de seis temperaturas pico y cuenta las tarjetas con al menos un defecto:

| Temperatura pico (°C) | 232 | 236 | 240 | 244 | 248 | 252 |
| --- | --- | --- | --- | --- | --- | --- |
| Tarjetas | 40 | 40 | 40 | 40 | 40 | 40 |
| Tarjetas defectuosas | 18 | 10 | 12 | 2 | 3 | 1 |
| Proporción | 0.450 | 0.250 | 0.300 | 0.050 | 0.075 | 0.025 |

IRLS converge en seis iteraciones:

| Término | Coef | EE del coef. | Z | P | Razón de momios | IC del 95% |
| --- | --- | --- | --- | --- | --- | --- |
| Constante | 36.54 | 7.38 | 4.95 | < 0.001 | | |
| Temperatura pico | −0.15833 | 0.03099 | −5.11 | < 0.001 | 0.854 | 0.803 a 0.907 |

```formula
ln( p / (1 − p) ) = 36.54 − 0.15833 · Temperatura
```

| Prueba | Chi-cuadrada | GL | P |
| --- | --- | --- | --- |
| Razón de verosimilitud (todos los términos) | 33.62 | 1 | < 0.001 |
| Bondad de ajuste por devianza | 5.47 | 4 | 0.243 |
| Bondad de ajuste de Pearson | 5.49 | 4 | 0.241 |

La devianza baja de 39.09 en el modelo con solo la constante a 5.47.

| Temperatura pico (°C) | 232 | 236 | 240 | 244 | 248 | 252 |
| --- | --- | --- | --- | --- | --- | --- |
| Probabilidad ajustada | 0.452 | 0.305 | 0.189 | 0.110 | 0.062 | 0.034 |

```chart
{"type": "lines", "title": "Proporción de tarjetas defectuosas por temperatura pico, observada y ajustada", "x": ["232", "236", "240", "244", "248", "252"], "series": [{"name": "Observada", "y": [0.45, 0.25, 0.3, 0.05, 0.075, 0.025]}, {"name": "Ajustada", "y": [0.452, 0.3045, 0.1886, 0.1098, 0.0615, 0.0336]}], "xLabel": "Temperatura pico (°C)", "yLabel": "Proporción defectuosa"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Los hornos más calientes dan menos tarjetas defectuosas. A 232 °C cerca de 45 tarjetas de cada 100 tienen un defecto; a 252 °C, cerca de 3 de cada 100. Cada grado adicional baja los momios de un defecto, las tarjetas defectuosas por cada buena, cerca de 15%, y cada 5 grados los reduce más o menos a la mitad. La curva se ajusta bien a las seis temperaturas. Bajar a 1 tarjeta de cada 100 requeriría unos 260 °C, más caliente que todo lo probado y cerca de lo que aguantan las piezas, así que pruébalo con corridas de confirmación antes de cambiar el perfil.

### Los detalles

- **El signo indica la dirección.** El coeficiente negativo significa que los perfiles más calientes dan menos defectos.
- **La razón de momios indica el tamaño.** Cada 1 °C adicional multiplica los momios de una tarjeta defectuosa por 0.854, un recorte de 15% en los momios. En 5 °C el factor es e^(5 × −0.15833) = 0.453 (IC del 95% de 0.334 a 0.614): los momios bajan más o menos a la mitad.
- **Los momios no son probabilidades.** El mismo paso de 5 °C lleva la probabilidad ajustada de 0.452 a 0.272 si empiezas en 232 °C, pero de 0.061 a 0.029 si empiezas en 248 °C. Para decisiones prácticas, lee las probabilidades ajustadas.
- **Los valores p de bondad de ajuste (0.24) son grandes,** así que la curva logística describe bien los seis grupos. El grupo de 240 °C (0.300 observado contra 0.189 ajustado) es la mayor diferencia, todavía dentro de lo que da el azar.
- **Cuida el rango.** El modelo predice 4.6% de defectuosas a 250 °C. Llegar a 1% requeriría unos 260 °C, fuera del rango probado y cerca de lo que pueden tolerar los componentes, así que hacen falta corridas de confirmación antes de cambiar el perfil.

## Errores comunes

- **Leer el coeficiente como un cambio de probabilidad.** Es un cambio en el logaritmo de los momios. Conviértelo en razón de momios y luego revisa las probabilidades ajustadas.
- **Usar regresión ordinaria con proporciones.** Puede predecir probabilidades menores que 0 o mayores que 1 y da errores estándar equivocados.
- **Muy pocos eventos.** Con solo unos cuantos defectos, las estimaciones son inestables. Una guía común es al menos 10 eventos (y 10 no eventos) por coeficiente.
- **Separación completa.** Si todas las tarjetas arriba de cierta temperatura salen buenas y todas las de abajo malas, el coeficiente se va al infinito y el ajuste no converge. Reporta la separación misma.
- **Ignorar la sobredispersión.** Si las tarjetas vienen en paneles que comparten una causa, la dispersión puede superar lo que permite la binomial. Un valor p de bondad de ajuste cercano a 0 es la señal de alerta.

## Preguntas frecuentes

### ¿Qué diferencia hay entre momios y probabilidad?

La probabilidad es eventos entre ensayos; los momios son eventos entre no eventos. Una probabilidad de 0.2 equivale a momios de 0.25 (1 a 4). Para eventos raros, momios y probabilidad son casi iguales.

### ¿Cómo interpreto una razón de momios menor que 1?

El evento se vuelve menos probable al subir el predictor. Una razón de momios de 0.854 por °C significa que los momios bajan cerca de 15% por cada grado.

### ¿Puedo usar regresión logística con una fila por pieza?

Sí. Codifica la respuesta como 0 y 1 (o con dos etiquetas). Los coeficientes salen iguales que con datos agrupados; solo cambian las pruebas de bondad de ajuste, porque la devianza no tiene sentido con filas individuales de 0 y 1.

### ¿Qué me dice la prueba de razón de verosimilitud?

Si los predictores, en conjunto, explican el resultado mejor que una probabilidad constante. Aquí, chi-cuadrada = 33.62 con 1 grado de libertad, p < 0.001.
