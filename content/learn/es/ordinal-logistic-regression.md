---
title: Regresión logística ordinal para calificaciones, con ejemplo
description: Cómo la regresión logística ordinal modela resultados ordenados como bueno, regular y malo, cómo funciona el modelo de momios proporcionales y cómo leerlo.
slug: regresion-logistica-ordinal
category: regression
tools: stat.regression.ordinal-logistic
related: binary-logistic-regression, nominal-logistic-regression, attribute-agreement-analysis, regression-analysis
updated: 2026-12-27
---

La **regresión logística ordinal** modela una respuesta con tres o más categorías que tienen un orden natural, como una calificación visual de bueno, regular o malo, en función de uno o más predictores. La forma habitual, el **modelo de momios proporcionales**, ajusta una pendiente por predictor que desplaza toda la escala de calificación hacia arriba o hacia abajo, más un corte (umbral) entre cada par de categorías vecinas. Aprovecha el orden de los datos sin fingir que las categorías son números igualmente espaciados.

## En palabras sencillas

Algunos resultados son calificaciones con un orden natural, como bueno, regular o malo, sin ser números igualmente espaciados. La regresión logística ordinal muestra cómo un ajuste, como lo espeso de la pintura, mueve esas calificaciones hacia arriba o hacia abajo de la escala. Usa el orden sin suponer que el salto de bueno a regular es igual al de regular a malo, y da la probabilidad de cada calificación con cualquier ajuste.

## Cuándo usarla

- La respuesta es una calificación ordenada: clase de apariencia 1 a 3, severidad nula/menor/mayor, una escala de satisfacción del cliente.
- Quieres saber si una variable del proceso empuja las calificaciones hacia el extremo bueno o el malo, y cuánto.
- Tratar las calificaciones como números (1, 2, 3) y correr una regresión ordinaria supondría que el paso de bueno a regular es igual al de regular a malo, algo que no puedes defender.
- Reducir la escala a pasa/no pasa tiraría información.

Si solo hay dos resultados, usa la [regresión logística binaria](learn:binary-logistic-regression). Si las categorías no tienen orden (tipos de defecto, por ejemplo), usa la [regresión logística nominal](learn:nominal-logistic-regression). Antes de modelar calificaciones hechas por personas, revisa que los inspectores concuerden con un [análisis de concordancia de atributos](learn:attribute-agreement-analysis).

## Cómo funciona

Numera las categorías de 1 a J, de la mejor a la peor. En lugar de modelar cada categoría, el modelo mira las probabilidades **acumuladas** P(Y ≤ j), la probabilidad de quedar en la categoría j o mejor, y pone cada una en la escala logit:

```formula
ln[ P(Y ≤ j) / (1 − P(Y ≤ j)) ] = θⱼ + βx,    j = 1, …, J − 1
```

- Hay J − 1 **umbrales** θⱼ, uno por cada corte entre categorías. Siempre aumentan con j.
- Hay una **sola pendiente** β por predictor, compartida por todos los cortes. Este es el supuesto de momios proporcionales: el predictor desplaza todos los momios acumulados por el mismo factor, e^β por unidad.
- La probabilidad de cada categoría es una diferencia de probabilidades acumuladas: P(Y = j) = P(Y ≤ j) − P(Y ≤ j − 1).

Con esta convención de signos, una β negativa significa que una x más alta lleva las calificaciones hacia el extremo malo. Algunos programas escriben el modelo como θⱼ − βx, lo que invierte el signo de β, así que revisa siempre la convención antes de leer la dirección.

Los parámetros se ajustan por máxima verosimilitud (aquí, con el método de Newton sobre la log-verosimilitud). La salida se parece a la de la regresión logística binaria: coeficientes con errores estándar, Z y valores p; una razón de momios e^β con su intervalo; la log-verosimilitud; una prueba de razón de verosimilitud de todos los predictores contra un modelo con solo umbrales, y las pruebas de bondad de ajuste de Pearson y de devianza con datos agrupados.

## Ejemplo

Una línea de pintura califica los paneles como Bueno, Regular o Malo por piel de naranja. El ingeniero sospecha de la viscosidad de la pintura (tiempo de vaciado en copa, en segundos) y califica 30 paneles en cada uno de cinco niveles de viscosidad:

| Viscosidad (s) | Bueno | Regular | Malo |
| --- | --- | --- | --- |
| 18 | 29 | 1 | 0 |
| 20 | 23 | 7 | 0 |
| 22 | 19 | 8 | 3 |
| 24 | 10 | 18 | 2 |
| 26 | 6 | 13 | 11 |

El método de Newton converge en pocos pasos:

| Término | Coef | EE del coef. | Z | P | Razón de momios | IC del 95% |
| --- | --- | --- | --- | --- | --- | --- |
| Umbral 1 (Bueno) | 12.292 | 1.864 | 6.59 | < 0.001 | | |
| Umbral 2 (Bueno o Regular) | 14.696 | 1.997 | 7.36 | < 0.001 | | |
| Viscosidad | −0.5370 | 0.0817 | −6.57 | < 0.001 | 0.584 | 0.498 a 0.686 |

La log-verosimilitud es −107.72, contra −137.74 del modelo con solo umbrales, así que el estadístico de razón de verosimilitud es G = 60.05 con 1 grado de libertad (p < 0.001). Las pruebas de bondad de ajuste no muestran falta de ajuste: chi-cuadrada de Pearson 6.73 y devianza 7.43, ambas con 7 grados de libertad (10 celdas menos 3 parámetros), con p = 0.458 y 0.386. El modelo también ordena bien los paneles: de los 6,233 pares de paneles con calificaciones distintas, ordena 73.3% como salieron y 11.5% al revés, con 15.2% empatados, así que la D de Somers es 0.618, la gamma 0.728 y la tau-a de Kendall 0.345.

Probabilidades ajustadas:

| Viscosidad (s) | 18 | 20 | 22 | 24 | 26 |
| --- | --- | --- | --- | --- | --- |
| Bueno | 0.932 | 0.825 | 0.617 | 0.355 | 0.158 |
| Regular | 0.061 | 0.156 | 0.330 | 0.504 | 0.517 |
| Malo | 0.007 | 0.019 | 0.053 | 0.141 | 0.325 |

```chart
{"type": "lines", "title": "Probabilidad ajustada de cada calificación de piel de naranja por viscosidad", "x": ["18", "20", "22", "24", "26"], "series": [{"name": "Bueno", "y": [0.932, 0.825, 0.617, 0.355, 0.158]}, {"name": "Regular", "y": [0.061, 0.156, 0.33, 0.504, 0.517]}, {"name": "Malo", "y": [0.007, 0.019, 0.053, 0.141, 0.325]}], "xLabel": "Viscosidad (s)", "yLabel": "Probabilidad"}
```

Para hacerlo en StatLab, pon la tabla en tres columnas, una fila por viscosidad y calificación con su conteo, y abre Estadísticas › Regresión › Regresión logística ordinal: la calificación es la respuesta, los conteos son las frecuencias y el orden se escribe como Bueno; Regular; Malo. StatLab llama constantes a los umbrales ("Constante: Bueno o antes"), escribe el modelo con θⱼ + βx como aquí, y ofrece los enlaces normit y gompit además del logit. Sus errores estándar salen de la información esperada, como en la regresión logística binaria y en el software de calidad habitual; los programas que usan la información observada imprimen 0.0820 para la pendiente y −6.55 para su Z.

## Cómo interpretar los resultados

### En palabras sencillas

La pintura más espesa empuja los paneles hacia abajo de la escala: cada segundo extra de tiempo de copa hace que las mejores calificaciones sean cerca de 40% menos probables frente a las peores, un vínculo demasiado fuerte para ser azar. Mantener el tiempo de copa en 20 segundos o menos da cerca de 82% de paneles buenos y menos de 2% malos; con 24 segundos, los paneles malos suben a 14%. El modelo ajusta bien la tabla, y un solo efecto compartido describe los dos escalones de la escala, como supone. Fija el rango de trabajo de la pintura en 20 segundos o menos.

### Los detalles

- **La pendiente da la dirección y el tamaño.** β = −0.537 por segundo: la pintura más espesa empuja las calificaciones hacia Malo. Cada segundo adicional multiplica por 0.584 los momios de "Bueno" contra "Regular o Malo", e igualmente los de "Bueno o Regular" contra "Malo". Dos segundos los multiplican por 0.342.
- **Los umbrales fijan la línea base.** Por sí solos significan poco (son log-momios con una viscosidad de 0 s); úsalos a través de las probabilidades ajustadas.
- **Lee la tabla de ajustados para decidir.** Mantener la viscosidad en 20 s o menos da cerca de 82% de Bueno y menos de 2% de Malo; a 24 s, Malo sube a 14%.
- **Revisa el supuesto de momios proporcionales.** Ajusta dos modelos logísticos binarios, uno por corte. Aquí "Bueno contra el resto" da una pendiente de −0.516 (EE 0.085) y "Malo contra el resto" da −0.622 (EE 0.169). Coinciden dentro de sus errores estándar, así que una pendiente compartida es razonable. La prueba de puntajes del supuesto en StatLab dice lo mismo: chi-cuadrada 0.48 con 1 grado de libertad, p = 0.488.

## Errores comunes

- **Invertir la convención de signos.** Revisa si el programa escribe θⱼ + βx o θⱼ − βx, y si la categoría 1 es la mejor o la peor.
- **Tratar las calificaciones como mediciones.** Promediar 1, 2 y 3 y correr una regresión ordinaria supone el mismo espacio entre categorías.
- **Ignorar el desacuerdo entre inspectores.** Si dos inspectores calificarían distinto el mismo panel, el modelo ajusta su desacuerdo como ruido. Primero define bien el estándar de calificación.
- **Categorías escasas.** Una categoría con muy pocas observaciones (Malo con viscosidad baja, aquí) da conteos inestables por celda, y las pruebas de bondad de ajuste pierden confiabilidad. Junta las categorías poco usadas si tiene sentido.
- **Forzar los momios proporcionales.** Si las pendientes de los distintos cortes difieren claramente, un modelo nominal o modelos binarios por separado describen mejor los datos.

## Preguntas frecuentes

### ¿Qué significa "momios proporcionales"?

Que un cambio de una unidad en el predictor multiplica los momios de todos los cortes por el mismo factor. Aquí, 0.584 por segundo, ya sea que dividas la escala después de Bueno o después de Regular.

### ¿Por qué no usar regresión logística binaria con Bueno contra no Bueno?

Puedes, pero pierdes la diferencia entre Regular y Malo. El modelo ordinal usa las tres categorías y da una pendiente más precisa (EE 0.082 contra 0.085 del corte de Bueno solo).

### ¿Cómo interpreto los umbrales?

Son los log-momios de quedar en la categoría j o mejor cuando todos los predictores valen 0. Solo importan a través de las probabilidades ajustadas; por lo general no hay nada que probar sobre ellos.

### ¿Cuántas observaciones necesito?

Las suficientes para que cada categoría aparezca con cierta frecuencia en todo el rango del predictor. Como guía aproximada, busca al menos 10 observaciones en cada categoría por cada coeficiente que estimes.
