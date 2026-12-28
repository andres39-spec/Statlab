---
title: Regresión con datos de vida: regresión Weibull con censura
description: Cómo modelar tiempos de falla según factores como proveedor y carga cuando algunas unidades sobreviven, con un ejemplo de regresión Weibull y razones de tiempo.
slug: regresion-con-datos-de-vida
category: reliability
tools: stat.reliability.life-regression
related: accelerated-life-testing, cox-regression, reliability-distribution-analysis, regression-analysis
updated: 2026-12-27
---

La **regresión con datos de vida** modela cómo depende la vida de un producto de predictores como el proveedor, el material, la carga o la temperatura, cuando la respuesta es un tiempo a la falla y algunas unidades todavía no fallan. Funciona como la [regresión](learn:regression-analysis) ordinaria, pero los errores siguen una distribución de vida (Weibull, lognormal, exponencial) y las unidades censuradas entran al ajuste como "sobrevivió por lo menos este tiempo". El resultado te dice cuánto alarga o acorta la vida cada factor.

## En palabras sencillas

Cuando pruebas cuánto duran los productos, unos fallan durante la prueba y otros siguen funcionando cuando la detienes; esos sobrevivientes también dicen algo, que duraron por lo menos ese tiempo. La regresión con datos de vida liga la vida con las condiciones que podrían acortarla o alargarla, como el proveedor o la carga, y usa juntas las fallas y los sobrevivientes. Su respuesta es un multiplicador de vida para cada condición, como decir que una llanta dura el doble cuando está bien inflada.

## Cuándo usarla

- Probaste unidades en varias condiciones y quieres un solo modelo que las cubra todas.
- Quieres saber si un cambio de diseño o un segundo proveedor cambia de verdad la vida, tomando en cuenta otro factor como la carga.
- Algunas unidades seguían funcionando al terminar la prueba, así que una regresión ordinaria sobre los tiempos de falla estaría sesgada.
- Necesitas la vida pronosticada (B10, mediana) en una combinación de condiciones que no probaste.

## Cómo funciona

El modelo se escribe en escala logarítmica del tiempo:

```formula
ln(T) = β₀ + β₁x₁ + β₂x₂ + … + σ · ε
```

Las x son predictores: números (presión, temperatura) o columnas indicadoras para categorías (0 para el proveedor A, 1 para el B). ε es un término de error estándar cuya distribución define el modelo de vida: la distribución de valor extremo mínimo da un modelo Weibull para T; la normal da un modelo lognormal. En el caso Weibull, la forma es β = 1/σ, y la escala Weibull para un conjunto de predictores es η = exp(β₀ + β₁x₁ + …).

Los coeficientes se estiman por máxima verosimilitud. Cada falla aporta su densidad y cada unidad censurada su probabilidad de supervivencia, igual que en el [análisis de distribución](learn:reliability-distribution-analysis). Los errores estándar salen de la curvatura de la verosimilitud, y cada coeficiente recibe una prueba z (estimación / error estándar).

Como el modelo está en log del tiempo, los coeficientes se leen como **razones de tiempo**: un coeficiente b multiplica la vida por eᵇ por cada unidad que aumenta ese predictor, en todos los percentiles. Las [pruebas de vida acelerada](learn:accelerated-life-testing) son el caso particular con una sola variable de esfuerzo, a menudo transformada (1/kT para Arrhenius, ln V para la ley de potencia inversa).

## Cómo hacerlo en StatLab

1. Pon una unidad por fila: su tiempo, si falló o seguía funcionando, y una columna para cada predictor.
2. Elige **Estadísticas › Confiabilidad/Supervivencia › Regresión con datos de vida…**. Escoge los **Tiempos**, el **Estado** y la **Distribución**, y luego los **Predictores continuos** y los **Predictores categóricos**, con sus interacciones o cuadrados si los quieres.
3. Para pronosticar la vida en condiciones que no probaste, escríbelas debajo de los datos sin tiempo y marca **Dar los tiempos de las filas que tienen todos los predictores pero no la vida**.

StatLab da los coeficientes con sus pruebas z, las pruebas de Wald y de razón de verosimilitudes de cada término, cuántas veces dura la vida con cada predictor, la forma o la escala, las vidas y probabilidades de cada fila nueva, una gráfica de los residuos estandarizados y otra de los de Cox-Snell y, cuando las condiciones se repiten con alrededor de cinco fallas cada una, una prueba de falta de ajuste y otra de formas iguales. Los predictores que se repiten entre sí se dejan fuera y se nombran.

## Ejemplo

Una planta de hidráulica compara ensambles de manguera de su proveedor actual (A) y de uno nuevo (B) en un banco de prueba de impulsos, a dos presiones pico, con cinco ensambles por celda. La vida está en miles de ciclos de impulso; la prueba se detiene a los 400 mil ciclos (+ = sigue intacto).

| Proveedor | Presión | Vida (miles de ciclos) |
| --- | --- | --- |
| A | 21 MPa | 54, 195, 228, 293, 354 |
| A | 28 MPa | 38, 52, 95, 113, 139 |
| B | 21 MPa | 210, 400+, 400+, 400+, 400+ |
| B | 28 MPa | 71, 150, 162, 169, 298 |

La regresión Weibull, ln(T) = β₀ + β₁·ProveedorB + β₂·Presión + σε, ajustada por máxima verosimilitud:

| Término | Coeficiente | EE | z | p |
| --- | --- | --- | --- | --- |
| Constante | 8.757 | 0.772 | 11.34 | < 0.001 |
| Proveedor B | 0.773 | 0.214 | 3.61 | < 0.001 |
| Presión (MPa) | −0.1506 | 0.0308 | −4.89 | < 0.001 |

La escala σ es 0.400, así que la forma Weibull es 1/0.400 = 2.50 (IC aproximado de 95%: 1.68 a 3.72), un patrón claro de desgaste.

Leyendo los coeficientes como razones de tiempo:

- **Proveedor B:** e^0.773 = 2.17. A la misma presión, las mangueras de B duran unas 2.2 veces lo que las de A (IC de 95%: 1.42 a 3.29 veces).
- **Presión:** e^−0.1506 = 0.860. Cada MPa adicional reduce la vida cerca de 14%; pasar de 21 a 28 MPa la reduce a 0.860⁷ = 0.35 de su valor.

Vida B10 pronosticada (miles de ciclos) con el modelo, B10 = η · (−ln 0.9)^σ:

```chart
{"type": "lines", "title": "Vida B10 pronosticada de los ensambles de manguera por presión", "x": ["21 MPa", "24 MPa", "28 MPa"], "series": [{"name": "Proveedor A", "y": [109.2, 69.5, 38.1]}, {"name": "Proveedor B", "y": [236.5, 150.5, 82.4]}], "xLabel": "Presión pico", "yLabel": "Vida B10 (miles de ciclos)"}
```

A 24 MPa, una presión que no se probó, el modelo pronostica una B10 de 69.5 mil ciclos para A y de 150.5 mil para B.

## Cómo interpretar los resultados

### En palabras sencillas

Las mangueras del proveedor B duran unas 2.2 veces lo que las del proveedor A a la misma presión, y el rango de valores probables, de 1.4 a 3.3 veces, queda bien arriba de uno. La presión acorta la vida: cada MPa extra la reduce cerca de 14%, así que pasar de 21 a 28 MPa deja como un tercio de la vida. Ambos efectos son demasiado fuertes para ser azar. Las fallas se vuelven más frecuentes con la edad, un patrón de desgaste. El pronóstico del modelo para una presión intermedia no probada, 24 MPa, es que 1 de cada 10 mangueras de B fallaría hacia los 150,000 ciclos. Antes de confiar en él, revisa que las fallas de cada grupo sigan el mismo patrón.

### Los detalles

- **Empieza por los valores p de los términos.** Aquí importan tanto el proveedor como la presión. Un término con valor p grande casi siempre se puede quitar y volver a ajustar el modelo.
- **Traduce los coeficientes a razones de tiempo.** Una razón de 2.17 es más fácil de usar que un coeficiente de 0.773, y vale para la B10, la mediana y cualquier otro percentil.
- **Revisa el supuesto de forma.** El modelo supone la misma forma Weibull en todas las celdas. Grafica cada celda en una gráfica de probabilidad; rectas paralelas apoyan el modelo.
- **Revisa los residuos.** Los residuos estandarizados (con los censurados marcados) deben parecer una muestra de la distribución de error elegida.

## Errores comunes

- **Aplicar mínimos cuadrados ordinarios a los tiempos de falla.** Tratar los valores 400+ como 400 subestima la vida del proveedor B; borrarlos es peor.
- **Pronosticar muy fuera del rango probado.** El efecto de la presión se estimó entre 21 y 28 MPa; a 10 MPa puede dominar otro modo de falla.
- **Leer los coeficientes como horas o ciclos.** Actúan sobre el log del tiempo; un coeficiente de 0.773 es una razón, no 0.773 miles de ciclos.
- **Ignorar las interacciones.** Si la ventaja del proveedor B se reduce a alta presión, el modelo necesita un término proveedor × presión.

## Preguntas frecuentes

### ¿En qué se diferencia de la regresión de Cox?

La [regresión de Cox](learn:cox-regression) no supone una distribución de vida y reporta razones de riesgo. La regresión Weibull sí supone una distribución, lo que le permite pronosticar percentiles de vida como la B10 y extrapolar, pero la hace depender de ese supuesto.

### ¿Puedo usar lognormal en lugar de Weibull?

Sí; cambia la distribución del error a normal. Compara las log-verosimilitudes y las gráficas de residuos de ambos ajustes y usa el que describa mejor los datos.

### ¿Qué me dice la escala σ?

σ es la dispersión del log de la vida alrededor del modelo. En el modelo Weibull, 1/σ es la forma: un σ pequeño indica una distribución empinada, de desgaste, con vidas parecidas entre sí.

### ¿En qué se diferencia StatLab del software de calidad habitual?

Las estimaciones, las pruebas z y los intervalos son los usuales. StatLab agrega la prueba de razón de verosimilitudes de cada término junto a la de Wald, que es en la que hay que confiar cuando no coinciden, las razones de tiempo con sus intervalos (la de un número, para un paso redondo que quepa en su rango, como 10 o 100, que la tabla nombra), la prueba de falta de ajuste cuando se repiten condiciones y un aviso cuando una fila pronosticada queda más allá de los datos. No imprime un estadístico de Anderson-Darling ajustado; compara las distribuciones por la log-verosimilitud, el AIC y las gráficas de residuos.

### ¿Cuántas fallas necesito?

Como en cualquier regresión, necesitas varias fallas por coeficiente. Si algunas celdas tienen mucha censura, sus estimaciones descansan en pocas fallas y sus intervalos son amplios.
