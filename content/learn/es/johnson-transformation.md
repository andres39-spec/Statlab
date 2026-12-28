---
title: Transformación de Johnson: SB, SL y SU explicadas con ejemplo
description: Cómo la transformación de Johnson elige una familia acotada, lognormal o no acotada para volver normales los datos, con un ejemplo de pureza y su capacidad.
slug: transformacion-de-johnson
category: capability
tools: stat.quality.johnson
related: box-cox-transformation, capability-analysis-nonnormal, individual-distribution-identification, normality-test, capability-automated
updated: 2026-12-27
---

La **transformación de Johnson** convierte datos no normales en datos aproximadamente normales eligiendo una de tres familias de curvas que propuso N. L. Johnson en 1949: SB para datos acotados por ambos lados, SL para datos tipo lognormal acotados por un lado y SU para datos no acotados con colas largas. Maneja formas que la transformación de Box-Cox no puede, como el sesgo a la izquierda, valores menores que cero y datos apretados contra un límite superior. Una vez que los datos son normales, puedes hacer un análisis de capacidad normal con los valores y los límites transformados.

## En palabras sencillas

Muchos métodos para juzgar un proceso suponen que los valores siguen la conocida curva de campana. Cuando no es así, por ejemplo cuando se amontonan contra un límite y se alargan hacia un lado, la transformación de Johnson los remodela con una curva bien elegida hasta que sí la siguen, como estirar un mapa arrugado hasta dejarlo plano. El límite se remodela de la misma manera, así que la proporción de valores más allá de él se calcula en la escala aplanada y vale también para los datos originales.

## Cuándo usarla

- Los datos no son normales y la [transformación de Box-Cox](learn:box-cox-transformation) no se puede usar (ceros, valores negativos) o no produce datos normales.
- Los datos están sesgados a la izquierda o acotados por arriba, como una pureza cercana a 100%, un rendimiento o una dimensión empujada contra un tope.
- Quieres índices de [capacidad](learn:capability-analysis-normal) basados en la normal y PPM sin tener que elegir tú una distribución con nombre.
- Tienes al menos 30 valores de un proceso estable, de preferencia muchos más, porque el ajuste se basa en percentiles de los datos.

## Cómo funciona

Cada familia transforma x en una variable normal estándar z, con parámetros de forma γ y η (η > 0), una ubicación ε y una escala λ (λ > 0):

```formula
SB:  z = γ + η ln((x − ε) / (λ + ε − x))     para ε < x < ε + λ
SL:  z = γ + η ln(x − ε)                     para x > ε
SU:  z = γ + η senh⁻¹((x − ε) / λ)
```

Una forma común de elegir la familia y sus parámetros es el método de percentiles de Slifker y Shapiro (1980):

1. Elige un valor z > 0 y encuentra los percentiles de los datos que corresponden a −3z, −z, z y 3z en la escala normal: x₋₃, x₋₁, x₁ y x₃.
2. Calcula las tres distancias m = x₃ − x₁, n = x₋₁ − x₋₃ y p = x₁ − x₋₁.
3. La razón mn/p² decide la familia: mayor que 1 indica SU (colas más largas que la normal), menor que 1 indica SB (colas más cortas y acotadas) e igual a 1 indica SL.
4. Despeja los cuatro parámetros para que los cuatro percentiles caigan exactamente en −3z, −z, z y 3z.

Como el resultado depende de z, StatLab prueba todas las z de 0.25 a 1.25 de 0.01 en 0.01, como proponen Chou, Polansky y Mason (1998), y conserva la curva cuyos valores transformados tienen el menor estadístico de Anderson-Darling, es decir, el valor p más alto en una prueba de normalidad. Ese valor p debe además ser mayor que un criterio, 0.10 de forma predeterminada; si ninguna curva lo alcanza, no se da ninguna transformación. Una z se pasa por alto cuando 3z queda más allá de los datos (con 30 valores, desde 0.71 más o menos) o cuando su curva no cubre todos los valores.

Transforma los límites de especificación con la misma fórmula. En un ajuste SB, un límite fuera del rango de ε a ε + λ significa que el modelo ajustado no pone producto más allá de ese límite, una afirmación fuerte que hay que contrastar con los datos.

## Cómo hacerlo en StatLab

1. Pon los valores en una columna. Pueden ser negativos o 0, y una celda vacía se deja fuera.
2. Elige **Estadísticas › Herramientas de calidad › Transformación de Johnson…** y la columna. Deja en 0.1 el valor p que debe pasar una curva, salvo que tengas una razón para ser más estricto.
3. Marca **Escribir los valores transformados en una columna nueva** si quieres seguir trabajando con ellos, por ejemplo en una gráfica de control.
4. StatLab da la función con sus números, la prueba de normalidad antes y después, una gráfica de probabilidad de cada una y el valor p de cada z que probó.

Cuando los datos ya pasan la prueba de normalidad, StatLab dice que no hace falta transformar. Para la capacidad misma, **Estadísticas › Herramientas de calidad › Análisis de capacidad › [Automatizada…](learn:capability-automated)** transforma los límites por ti y muestra el Ppk de Johnson junto al de los demás métodos.

## Ejemplo

Una planta de solventes debe entregar una pureza de al menos 99.0% (LEI = 99.0, sin límite superior). Los resultados de valoración pueden pasar un poco de 100% por el error de medición. Treinta lotes consecutivos, en %:

99.66, 99.77, 99.99, 99.91, 99.38, 99.80, 99.66, 99.83, 99.39, 99.85, 99.85, 99.99, 99.86, 99.89, 99.42, 100.02, 99.30, 99.95, 99.73, 99.59, 99.65, 99.65, 99.87, 99.78, 99.98, 99.33, 99.80, 99.59, 99.92, 99.25

```chart
{"type": "histogram", "title": "Pureza del solvente por lote", "values": [99.66, 99.77, 99.99, 99.91, 99.38, 99.8, 99.66, 99.83, 99.39, 99.85, 99.85, 99.99, 99.86, 99.89, 99.42, 100.02, 99.3, 99.95, 99.73, 99.59, 99.65, 99.65, 99.87, 99.78, 99.98, 99.33, 99.8, 99.59, 99.92, 99.25], "lsl": 99.0, "xLabel": "Pureza (%)"}
```

Los datos están sesgados a la izquierda, hacia el límite. La media es 99.722 y la desviación estándar 0.2261; la prueba de Anderson-Darling rechaza la normalidad (A² = 0.907, p = 0.018). Un análisis de capacidad normal daría PPL = (99.722 − 99.0)/(3 × 0.2261) = 1.06 y unas 700 PPM por debajo de 99.0%.

La mejor curva de StatLab sale en z = 0.36. El valor para un punto ζ de la escala normal es el de rango nΦ(ζ) + ½, así que x₋₃ = 99.387, x₋₁ = 99.660, x₁ = 99.850 y x₃ = 99.959. Entonces m = 0.109, n = 0.273, p = 0.190 y mn/p² = 0.824, así que la familia es SB. Los parámetros ajustados son γ = −1.311, η = 0.913, ε = 98.515 y λ = 1.549, que acotan los datos entre 98.515% y 100.064%; la cota superior queda cerca del 100% físico.

Los datos transformados pasan la prueba de normalidad (A² = 0.222, p = 0.811). El límite transformado es LEI* = −1.311 + 0.913 × ln((99.0 − 98.515)/(100.064 − 99.0)) = −2.029. Los valores transformados tienen media 0.048 y desviación estándar 0.873, así que:

```formula
PPL = (0.048 − (−2.029)) / (3 × 0.873) = 0.79
```

La fracción esperada por debajo de 99.0% es de unas 8,700 PPM (0.87%).

```chart
{"type": "histogram", "title": "Pureza después de la transformación de Johnson SB", "values": [-0.36, 0.014, 1.418, 0.7, -1.097, 0.134, -0.36, 0.265, -1.073, 0.36, 0.36, 1.418, 0.41, 0.576, -1.0, 1.909, -1.286, 1.0, -0.132, -0.563, -0.39, -0.39, 0.463, 0.053, 1.297, -1.216, 0.134, -0.563, 0.768, -1.404], "lsl": -2.029, "xLabel": "Pureza transformada"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Los valores de pureza se amontonan cerca del 100% y se alargan hacia el mínimo de 99.0%. Tratarlos como si tuvieran forma de campana (la mayoría de los valores cerca del centro, menos lejos de él) habría predicho unos 700 lotes por millón debajo de 99.0%. Después de remodelarlos, la estimación es de unos 8,700 por millón, cerca de 1 lote de cada 115, porque la cola baja es más pesada de lo que permite una campana. Otras curvas de remodelado se ajustan casi igual de bien a estos 30 lotes y dan desde ninguno hasta unos 14,000 por millón, así que no des la cifra como si fuera exacta: el mensaje honesto es que los lotes bajos importan, y que 30 lotes no pueden decir cuántos caerán debajo del mínimo. El siguiente paso útil es encontrar qué tienen en común los cinco lotes debajo de 99.4%.

### Los detalles

- **La respuesta normal era demasiado amable.** En la escala original, PPL era 1.06, con unas 700 PPM. Después de la transformación, PPL es 0.79, con unas 8,700 PPM: la cola izquierda, donde está el límite, es más pesada de lo que permite una curva normal.
- **La estimación de la cola es incierta.** Todas las z de 0.35 a 0.70 dan una curva que pasa la prueba, con valores p de 0.547 a 0.811, y las PPM esperadas van de unas 14,200 en z = 0.57 a 0 desde z = 0.67, donde la cota inferior de la curva sube por encima de 99.0%. Los datos respaldan la forma del centro, no una cifra para la cola: junta más lotes antes de dar las PPM.
- **Las cotas ajustadas tienen sentido físico.** Un ajuste SB con cota superior cerca de 100% da confianza. Una cota ajustada en un lugar imposible sería una señal de alerta.
- **Actúa sobre los lotes bajos.** Cinco lotes están por debajo de 99.4%. Encontrar qué tienen en común (lote de materia prima, regeneración de la columna, operador) aporta más que cualquier transformación.

## Errores comunes

- **Olvidar transformar los límites.** Los índices de capacidad comparan datos transformados con límites transformados, nunca con los originales.
- **Confiar en un límite fuera del rango SB.** Si el LEI cae por debajo de ε, el modelo SB predice 0 PPM, solo porque la curva ajustada termina ahí. En el ejemplo eso pasa desde z = 0.67.
- **Usarla como caja negra con pocos datos.** Con 30 valores, varias transformaciones ajustan casi igual de bien y dan colas bastante distintas. Reporta el rango o junta más datos.
- **Transformar un proceso inestable.** Un salto a la mitad de los datos crea un sesgo que ninguna transformación debería esconder. Revisa primero una gráfica de control.

## Preguntas frecuentes

### ¿Cuándo elijo Johnson en lugar de Box-Cox?

Prueba primero Box-Cox con datos positivos sesgados a la derecha; es más fácil de explicar. Usa Johnson cuando Box-Cox no produce datos normales, cuando los datos están sesgados a la izquierda o acotados por arriba, o cuando incluyen ceros o valores negativos.

### ¿Qué significan SB, SL y SU?

La S es de sistema, y B, L y U son de acotada (bounded), lognormal y no acotada (unbounded). Las curvas SB tienen cota inferior y superior, las SL solo cota inferior y las SU se extienden sin límite en ambas direcciones.

### ¿Puedo usar la transformación en una gráfica de control?

Sí. Aplica la misma fórmula ajustada a los datos nuevos y grafica los valores transformados. Mantén fijos los parámetros; volver a ajustarlos con cada lote nuevo movería la escala de la gráfica.

### ¿Por qué el valor de z elegido cambia tanto el resultado?

El método iguala cuatro percentiles de forma exacta. Con pocos datos esos percentiles son ruidosos, y percentiles un poco distintos producen colas notablemente diferentes. Es un límite de los datos, no de la fórmula.

### ¿En qué difiere StatLab del software de calidad habitual?

Las curvas, el rango de z y la elección por el valor p de la prueba de normalidad son los mismos. El método publicado deja abierto cómo leer un valor entre dos datos; StatLab toma el rango nΦ(ζ) + ½, como Slifker y Shapiro, así que con pocos valores la z elegida y los parámetros pueden diferir un poco de los de otro programa. Cuando difieran, compara los valores p y las estimaciones en la cola: una diferencia grande ahí dice que los datos son pocos, no que un programa esté mal.
