---
title: Prueba de bondad de ajuste de chi-cuadrada: fórmula y ejemplo
description: Cómo la prueba de bondad de ajuste de chi-cuadrada compara conteos por categoría con proporciones iguales o declaradas, con la fórmula y un ejemplo.
slug: prueba-de-bondad-de-ajuste-de-chi-cuadrada
category: hypothesis-tests
tools: stat.tables.chi-square-fit
related: tally, cross-tabulation-chi-square, poisson-goodness-of-fit-test, one-proportion-test, pareto-chart, p-value-explained
updated: 2026-12-02
---

La **prueba de bondad de ajuste de chi-cuadrada** revisa si los conteos en las categorías de una variable coinciden con un conjunto de proporciones que defines de antemano: partes iguales, proporciones históricas o proporciones de un modelo. Compara cada conteo observado con su conteo esperado y suma las diferencias al cuadrado. Un valor p pequeño dice que los conteos no siguen las proporciones declaradas.

## En palabras sencillas

Imagina un molde con cuatro cavidades que hacen el mismo número de piezas. Si los tiros cortos no tuvieran nada que ver con la cavidad, a cada una le tocaría más o menos una cuarta parte. La prueba de bondad de ajuste compara las cuentas que obtuviste en cada categoría con las que esperabas según proporciones fijadas de antemano, y te dice si la diferencia es más grande de lo que el azar explicaría.

## Cuándo usarla

- Revisar si los defectos se reparten de forma pareja entre cavidades, boquillas, husillos, cabezales de llenado o turnos.
- Revisar si la mezcla de tipos de defecto o de motivos de devolución de este mes coincide con la del año pasado.
- Revisar si unos conteos se ajustan a una distribución, como la de Poisson (consulta la [prueba de bondad de ajuste para Poisson](learn:poisson-goodness-of-fit-test)).
- Para dos variables categóricas a la vez, usa la [tabulación cruzada y chi-cuadrada](learn:cross-tabulation-chi-square).

## Cómo funciona

Supón que una variable tiene k categorías, que los conteos observados son O₁ … Oₖ con total N y que las proporciones a probar son p₁ … pₖ (deben sumar 1).

- H₀: las proporciones reales son p₁ … pₖ.
- H₁: al menos una proporción es distinta.

Los conteos esperados son Eᵢ = N × pᵢ. El estadístico de prueba es:

```formula
χ² = Σ (Oᵢ − Eᵢ)² / Eᵢ,   gl = k − 1
```

El valor p es la cola superior de la distribución chi-cuadrada con k − 1 grados de libertad. Si estimas algún parámetro de las proporciones con los mismos datos (como la media de Poisson), resta un grado de libertad más por cada uno.

Cada término (Oᵢ − Eᵢ)²/Eᵢ es la **contribución** de esa categoría a χ². La categoría con la mayor contribución es donde los datos más se alejan de las proporciones declaradas. La versión con signo, (Oᵢ − Eᵢ)/√Eᵢ, muestra la dirección.

Supuestos: cada unidad cae en exactamente una categoría, las unidades son independientes y los conteos esperados son lo bastante grandes, por lo general de al menos 5 en cada categoría. Con conteos esperados menores, combina categorías o usa una prueba multinomial exacta.

## Ejemplo

Una celda de inyección de plástico usa un molde de 4 cavidades para un clip. En una semana, el inspector de línea separa 80 piezas incompletas (llenado corto) y anota el número de cavidad grabado en cada pieza:

| Cavidad | 1 | 2 | 3 | 4 | Total |
| --- | --- | --- | --- | --- | --- |
| Piezas incompletas | 18 | 14 | 31 | 17 | 80 |

```chart
{"type": "bar", "title": "Piezas incompletas por cavidad en una semana", "categories": ["Cavidad 1", "Cavidad 2", "Cavidad 3", "Cavidad 4"], "values": [18, 14, 31, 17], "yLabel": "Piezas incompletas"}
```

Las cuatro cavidades producen el mismo número de piezas, así que si las piezas incompletas no tuvieran nada que ver con la cavidad, cada una tendría la cuarta parte. H₀: p₁ = p₂ = p₃ = p₄ = 0.25.

- Conteo esperado por cavidad: 80 × 0.25 = 20.
- Contribuciones: (18 − 20)²/20 = 0.20; (14 − 20)²/20 = 1.80; (31 − 20)²/20 = 6.05; (17 − 20)²/20 = 0.45.
- χ² = 0.20 + 1.80 + 6.05 + 0.45 = 8.50, con 4 − 1 = 3 grados de libertad.
- Valor p = P(χ²₃ ≥ 8.50) = 0.037. El valor crítico al 5% es 7.81.

| Cavidad | Observado | Esperado | Contribución |
| --- | --- | --- | --- |
| 1 | 18 | 20 | 0.20 |
| 2 | 14 | 20 | 1.80 |
| 3 | 31 | 20 | 6.05 |
| 4 | 17 | 20 | 0.45 |

## Cómo interpretar los resultados

### En palabras sencillas

La cavidad 3 tuvo 31 tiros cortos donde se esperaban unos 20, mientras que las otras tres quedaron cerca de su parte justa. El valor p, la probabilidad de cuentas así de disparejas si las cavidades llenaran igual de bien, es 0.037: unas 4 veces de cada 100. Es evidencia razonable de que la cavidad 3 llena mal, así que revisa primero su entrada y sus ventilas, pero no es abrumadora: confírmalo con otra semana de datos antes de sacar el molde.

### Los detalles

- **El valor p** de 0.037 está debajo de 0.05: las piezas incompletas no se reparten de forma pareja entre las cavidades.
- **Las contribuciones muestran dónde.** La cavidad 3 sola aporta 6.05 de los 8.50, con 31 piezas incompletas contra 20 esperadas. Las otras tres cavidades están cerca de una parte igual; una prueba solo con las cavidades 1, 2 y 4 da χ² = 0.53 con p = 0.77.
- **En términos de herramental**, una sola cavidad que llena mal suele tener una causa local: una compuerta parcialmente tapada, un venteo obstruido con residuos, un circuito de enfriamiento que trabaja frío o un canal de alimentación más largo que los demás. Revisa primero la compuerta y los venteos de la cavidad 3.
- **La evidencia es moderada.** p = 0.037 no es abrumadora. Confirma con otra semana de datos o un estudio corto antes de bajar el molde, y recuerda que señalar la categoría más grande después de ver los datos hace que su diferencia parezca más significativa de lo que es.

## Errores comunes

- **Usar porcentajes en lugar de conteos.** La prueba necesita los conteos originales; los mismos porcentajes con 80 piezas o con 8,000 aportan evidencia muy distinta.
- **Elegir las proporciones después de ver los datos.** Las proporciones declaradas deben venir del diseño (cavidades iguales), del historial o de un modelo, no de los conteos que se están probando.
- **Suponer partes iguales cuando la exposición es distinta.** Si un turno trabaja 10 horas y otro 6, conteos de defectos iguales no son lo esperado. Haz que las proporciones correspondan a la exposición.
- **Ignorar conteos esperados pequeños.** Una categoría con un conteo esperado de 1 puede dar una χ² grande por una sola unidad. Combina las categorías escasas.

## Preguntas frecuentes

### ¿Cuántos grados de libertad tiene una prueba de bondad de ajuste de chi-cuadrada?

El número de categorías menos 1, porque los conteos deben sumar el total. Si estimas parámetros con los datos para fijar las proporciones, resta uno más por cada parámetro.

### ¿Puedo probar contra proporciones desiguales?

Sí. Escribe cualquier conjunto de proporciones que sume 1, como la mezcla de tipos de defecto del año pasado: 50%, 30%, 20%. Los conteos esperados son entonces N por cada proporción.

### ¿Qué diferencia hay entre bondad de ajuste y la prueba de independencia?

La bondad de ajuste compara una variable con proporciones que tú das. La prueba de independencia compara dos variables entre sí en una tabulación cruzada, con conteos esperados calculados con los totales de la tabla.

### ¿Una prueba chi-cuadrada con dos categorías es igual a una prueba de proporción?

Sí. Con dos categorías, la prueba de bondad de ajuste de chi-cuadrada equivale a la [prueba de 1 proporción](learn:one-proportion-test) con aproximación normal: χ² es igual a z² y los valores p coinciden. Con conteos pequeños, usa mejor la prueba binomial exacta.
