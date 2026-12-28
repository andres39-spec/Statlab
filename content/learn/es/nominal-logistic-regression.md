---
title: Regresión logística nominal (multinomial), con ejemplo
description: Cómo la regresión logística nominal modela un resultado con categorías sin orden, como el tipo de defecto, y cómo usar la categoría de referencia y los momios.
slug: regresion-logistica-nominal
category: regression
tools: stat.regression.nominal-logistic
related: binary-logistic-regression, ordinal-logistic-regression, cross-tabulation-chi-square, pareto-chart, poisson-regression
updated: 2026-12-27
---

La **regresión logística nominal**, también llamada regresión logística multinomial, modela una respuesta con tres o más categorías sin un orden natural, como el tipo de defecto de una pieza, en función de uno o más predictores. Elige una categoría como referencia y ajusta una ecuación logística separada para cada una de las demás contra ella. El resultado te dice cómo un predictor cambia la mezcla de categorías.

## En palabras sencillas

A veces el resultado que te importa es una categoría sin un orden natural, como el tipo de defecto de una pieza: rayón, abolladura o fractura. La regresión logística nominal muestra cómo un ajuste, como la velocidad de la prensa, cambia la mezcla de esas categorías. Elige una categoría como base y describe cómo cambia la probabilidad de cada una de las otras categorías, comparada con esa base, conforme cambia el ajuste.

## Cuándo usarla

- La respuesta es una categoría sin orden: tipo de defecto (rayón, abolladura, fractura), modo de falla, proveedor elegido, máquina que marcó una falla.
- Quieres saber si una variable del proceso cambia qué tipo de resultado ocurre, no solo si ocurre algo.
- Una [tabulación cruzada con chi-cuadrada](learn:cross-tabulation-chi-square) te dice que la mezcla difiere entre unos cuantos grupos, pero tu predictor es continuo, o tienes varios predictores a la vez.

Si las categorías tienen orden (bueno, regular, malo), la [regresión logística ordinal](learn:ordinal-logistic-regression) aprovecha ese orden y necesita menos parámetros. Con solo dos categorías, el modelo es igual a la [regresión logística binaria](learn:binary-logistic-regression).

## Cómo funciona

Elige una **categoría de referencia**, r. Para cada otra categoría j, el modelo ajusta el logaritmo de los momios de j contra r:

```formula
ln[ P(Y = j) / P(Y = r) ] = β₀ⱼ + β₁ⱼx,    j ≠ r
```

Con J categorías hay J − 1 ecuaciones, cada una con su propia constante y su propia pendiente. Las probabilidades salen de todas las ecuaciones juntas, así que siempre suman 1:

```formula
P(Y = j) = e^(β₀ⱼ + β₁ⱼx) / (1 + Σₖ e^(β₀ₖ + β₁ₖx))        P(Y = r) = 1 / (1 + Σₖ e^(β₀ₖ + β₁ₖx))
```

Todos los coeficientes se estiman juntos por máxima verosimilitud, aquí con el método de Newton sobre la log-verosimilitud. Para cada ecuación, la salida muestra coeficientes, errores estándar, Z y valores p, y una **razón de momios** e^(β₁ⱼ·Δx): cuánto se multiplican los momios de la categoría j contra la referencia cuando x sube Δx. Una prueba de razón de verosimilitud compara el modelo con uno que solo tiene constantes, con (J − 1) × (número de predictores) grados de libertad, y los estadísticos de Pearson y de devianza revisan el ajuste con datos agrupados.

La elección de la referencia cambia las ecuaciones que ves, no las probabilidades ajustadas. Elige la categoría más común o la que haga más fácil explicar las comparaciones.

## Ejemplo

Una prensa de estampado fabrica un soporte de acero. A velocidades altas, la mezcla de defectos parece cambiar. El ingeniero de calidad corre la prensa a cuatro velocidades y clasifica los primeros 40 soportes defectuosos de cada velocidad:

| Velocidad (golpes/min) | Rayón | Abolladura | Fractura |
| --- | --- | --- | --- |
| 20 | 24 | 14 | 2 |
| 25 | 22 | 15 | 3 |
| 30 | 17 | 11 | 12 |
| 35 | 9 | 7 | 24 |

El rayón, el tipo más común en total, es la referencia. El método de Newton converge en pocos pasos:

| Logit | Término | Coef | EE del coef. | Z | P | Razón de momios por 5 golpes/min | IC del 95% |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Abolladura vs Rayón | Constante | −0.819 | 0.958 | −0.85 | 0.393 | | |
| | Velocidad | 0.0151 | 0.0361 | 0.42 | 0.676 | 1.08 | 0.76 a 1.54 |
| Fractura vs Rayón | Constante | −8.109 | 1.521 | −5.33 | < 0.001 | | |
| | Velocidad | 0.2586 | 0.0497 | 5.21 | < 0.001 | 3.64 | 2.24 a 5.93 |

La log-verosimilitud es −150.10 contra −170.89 del modelo con solo constantes: G = 41.60 con 2 grados de libertad, p < 0.001. Los estadísticos de Pearson (0.88) y de devianza (0.86) con 4 grados de libertad tienen valores p de 0.93, así que el modelo reproduce muy bien la tabla.

Proporción ajustada de cada tipo de defecto:

| Velocidad (golpes/min) | 20 | 25 | 30 | 35 |
| --- | --- | --- | --- | --- |
| Rayón | 0.606 | 0.545 | 0.417 | 0.232 |
| Abolladura | 0.362 | 0.350 | 0.289 | 0.174 |
| Fractura | 0.032 | 0.105 | 0.293 | 0.594 |

```chart
{"type": "lines", "title": "Proporción ajustada de cada tipo de defecto por velocidad de la prensa", "x": ["20", "25", "30", "35"], "series": [{"name": "Rayón", "y": [0.606, 0.545, 0.417, 0.232]}, {"name": "Abolladura", "y": [0.362, 0.35, 0.289, 0.174]}, {"name": "Fractura", "y": [0.032, 0.105, 0.293, 0.594]}], "xLabel": "Velocidad (golpes/min)", "yLabel": "Proporción de defectos"}
```

Para hacerlo en StatLab, pon la tabla en tres columnas, una fila por velocidad y tipo de defecto con su conteo, y abre Estadísticas › Regresión › Regresión logística nominal: el tipo de defecto es la respuesta, los conteos son las frecuencias y Rayón es el evento de referencia (si no eliges uno, StatLab toma la última categoría en orden). StatLab imprime las razones de momios para un paso de una unidad: 1.295 por golpe para una fractura frente a un rayón, con un intervalo de 1.175 a 1.427; eleva cada una a la quinta potencia para tener la razón por 5 golpes de la tabla de arriba.

## Cómo interpretar los resultados

### En palabras sencillas

La velocidad de la prensa cambia la mezcla de defectos solo a través de las fracturas. Cada 5 golpes más por minuto hacen una fractura unas 3.6 veces más probable, comparada con un rayón, mientras que abolladuras y rayones mantienen el mismo equilibrio entre sí. Las fracturas pasan de cerca del 3% de los defectos a 20 golpes por minuto a cerca del 59% a 35; los rayones y las abolladuras bajan como proporción solo porque las fracturas los desplazan. Estos son solo piezas defectuosas, así que esto describe la mezcla, no si fallan más piezas en total. Las fracturas son desperdicio y pueden dañar el troquel, así que revisa la profundidad de embutido, la lubricación y la fuerza de sujeción a alta velocidad.

### Los detalles

- **Lee cada ecuación contra la referencia.** "Fractura vs Rayón" tiene una pendiente positiva fuerte: cada 5 golpes/min multiplican por 3.64 los momios de una fractura frente a un rayón. "Abolladura vs Rayón" es plana (p = 0.676): abolladuras y rayones mantienen la misma proporción entre sí al cambiar la velocidad.
- **Usa las probabilidades ajustadas para contar la historia.** Las fracturas pasan de cerca de 3% de los defectos a 20 golpes/min a cerca de 59% a 35. Rayones y abolladuras bajan su proporción, pero solo porque las fracturas los desplazan.
- **Las proporciones no son tasas.** Estos datos son solo piezas defectuosas, así que el modelo describe la mezcla. Si el número total de defectos sube con la velocidad es otra pregunta, para la [regresión de Poisson](learn:poisson-regression) o una regresión logística binaria sobre todas las piezas producidas.
- **Actúa sobre la categoría que importa.** Las fracturas son desperdicio y pueden dañar el troquel; el resultado lleva al ingeniero a revisar la profundidad de embutido, la lubricación y la fuerza del pisador a alta velocidad.

## Errores comunes

- **Comparar coeficientes entre ecuaciones como si compartieran una base que no existe.** Cada pendiente es relativa a la categoría de referencia. Para comparar Abolladura con Fractura directamente, reajusta con una de ellas como referencia o compara las probabilidades ajustadas.
- **Elegir una referencia rara.** Si la categoría de referencia tiene pocas observaciones, todas las ecuaciones tienen errores estándar grandes.
- **Usarla con categorías ordenadas.** Pierdes potencia y agregas parámetros. Usa el modelo ordinal cuando el orden es real.
- **Demasiadas categorías para los datos.** Cada categoría adicional agrega un juego completo de coeficientes. Junta los tipos raros en "Otro" si no te interesan.
- **Ignorar el supuesto de independencia.** El modelo supone que cada observación es independiente. Varios defectos en la misma pieza, todos contados, rompen ese supuesto.

## Preguntas frecuentes

### ¿Para qué sirve la categoría de referencia?

Es la base contra la que se compara cada otra categoría. No cambia las probabilidades ajustadas, solo la forma en que se escriben los coeficientes.

### ¿Qué diferencia hay entre la regresión logística nominal y la ordinal?

El modelo ordinal usa una sola pendiente por predictor para toda la escala ordenada. El nominal usa una pendiente distinta para cada categoría que no es la referencia, así que puede describir cualquier cambio en la mezcla, pero necesita más datos.

### ¿Puedo usar una prueba de chi-cuadrada?

Para un predictor categórico con pocos niveles, una [tabulación cruzada con chi-cuadrada](learn:cross-tabulation-chi-square) prueba si la mezcla difiere. Aquí trataría las cuatro velocidades como grupos sin relación; la regresión aprovecha que la velocidad es numérica y da una sola pendiente interpretable para cada tipo de defecto.

### ¿Cómo reporto el resultado?

Da la razón de momios de las comparaciones que importan, con sus intervalos de confianza, y una tabla o gráfica de las proporciones ajustadas en el rango del predictor.
