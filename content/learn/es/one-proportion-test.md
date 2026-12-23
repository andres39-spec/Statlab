---
title: Prueba de 1 proporción: prueba binomial exacta e intervalo
description: Cómo probar una tasa de defectos o un rendimiento contra un objetivo con la prueba binomial exacta y los intervalos exacto, de Wilson y Agresti-Coull.
slug: prueba-de-1-proporcion
category: basic-statistics
tools: stat.basic.one-proportion
related: two-proportions-test, sample-size-1-proportion, p-chart, acceptance-sampling, confidence-intervals-explained, p-value-explained
updated: 2026-12-02
---

La **prueba de 1 proporción** revisa si la proporción de unidades con cierto atributo, como defectuosas, aprobadas o tardías, difiere de un valor objetivo. Con n unidades inspeccionadas y x defectuosas, la proporción de la muestra es p̂ = x/n. La prueba exacta calcula el valor p directamente con la distribución binomial, y el intervalo exacto (Clopper–Pearson) da el rango de proporciones compatibles con los datos.

## En palabras sencillas

Cuando cada unidad tiene o no tiene una característica, como defectuosa o buena, esta prueba revisa si la proporción que la tiene difiere de un objetivo, como la promesa de un proveedor de a lo más 1% defectuoso. Calcula con exactitud qué tan probable sería tu cuenta si la proporción en verdad fuera el objetivo. También da el rango de proporciones que encajan con tus datos, lo que muestra con qué precisión la muestra fija la tasa.

## Cuándo usarla

- Un proveedor asegura una tasa de defectos de cuando mucho cierto valor y quieres verificarla con una muestra de recibo.
- Quieres un intervalo de confianza para un rendimiento, una tasa de primera pasada o una tasa de falla a partir de datos pasa/no pasa.
- Necesitas demostrar que una tasa cumple un requisito, como "al menos 99% de los sellos pasan".
- Para seguir una proporción en el tiempo, usa una [gráfica P](learn:p-chart); para comparar dos grupos, usa la [prueba de 2 proporciones](learn:two-proportions-test).

## Cómo funciona

Hipótesis, con p la proporción real y p₀ el objetivo:

- H₀: p = p₀.
- H₁: p ≠ p₀, o p > p₀, o p < p₀.

Bajo H₀, el número de defectuosas X sigue una distribución binomial con n ensayos y probabilidad p₀. La **prueba exacta** suma probabilidades binomiales:

```formula
valor p (H₁: p > p₀) = P(X ≥ x) = 1 − Σ_{k=0}^{x−1} C(n, k) p₀ᵏ (1 − p₀)ⁿ⁻ᵏ
```

Para H₁: p < p₀ es P(X ≤ x). En una prueba bilateral, una regla común (la que se usa aquí) suma las probabilidades de todos los resultados que no son más probables que el observado.

La **aproximación normal** Z = (p̂ − p₀)/√(p₀(1 − p₀)/n) funciona bien cuando np₀ y n(1 − p₀) son ambos de 5 o más. Con tasas de defectos bajas eso casi nunca se cumple, y la prueba exacta es la opción segura.

**Intervalos de confianza** para p:

- **Exacto (Clopper–Pearson)**: el límite inferior es la p con la que P(X ≥ x) = α/2, y el superior la p con la que P(X ≤ x) = α/2. Se pueden calcular con la distribución beta o F. El intervalo garantiza al menos la confianza declarada, así que es conservador (un poco ancho).
- **Puntaje de Wilson**: invierte la prueba normal de puntaje. Su cobertura es cercana al nivel declarado, aun con conteos pequeños.

```formula
(p̂ + z²/2n ± z√(p̂(1 − p̂)/n + z²/4n²)) / (1 + z²/n)
```

- **Agresti–Coull**: suma z²/2 éxitos y z²/2 fracasos (unos 2 y 2 al 95%) y luego usa la fórmula normal simple. Fácil de calcular a mano y cercano al de Wilson.

Supuestos: cada unidad es independiente y tiene la misma probabilidad de ser defectuosa.

## Ejemplo

Una planta de empaque compra blísteres a un proveedor que promete una tasa de defectos de sellado de cuando mucho 1%. Inspección de recibo hace prueba de fugas a una muestra aleatoria de 250 blísteres de un lote nuevo y encuentra 6 con fuga, p̂ = 6/250 = 2.4%.

¿El lote es peor que el 1% prometido? Las hipótesis son H₀: p = 0.01 y H₁: p > 0.01, unilateral, α = 0.05.

Si la tasa real fuera 1%, el conteo esperado sería 250 × 0.01 = 2.5 con fuga. La probabilidad de 6 o más es:

- P(X ≥ 6) = 1 − P(X ≤ 5) = 0.041.

```chart
{"type": "bar", "title": "Probabilidades binomiales de blísteres con fuga en 250 si p = 1%", "categories": ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"], "values": [0.0811, 0.2047, 0.2574, 0.2149, 0.1341, 0.0666, 0.0275, 0.0097, 0.0030, 0.0008], "yLabel": "Probabilidad"}
```

El valor p de 0.041 está debajo de 0.05, así que los datos son evidencia de que la tasa de defectos del lote es mayor que 1%. La cota inferior exacta unilateral de 95% correspondiente es 1.05%: los datos dicen que la tasa es de al menos 1.05%.

Los intervalos bilaterales de 95% para p con cada método:

| Método | Inferior | Superior |
| --- | --- | --- |
| Exacto (Clopper–Pearson) | 0.89% | 5.15% |
| Wilson | 1.10% | 5.14% |
| Agresti–Coull | 0.98% | 5.26% |

La prueba con aproximación normal daría Z = 2.22 y p = 0.013, un resultado mucho más fuerte que el 0.041 exacto. Con un conteo esperado de solo 2.5, la curva normal se ajusta mal a la binomial y la aproximación exagera la evidencia.

## Cómo interpretar los resultados

### En palabras sencillas

Seis de 250 empaques tuvieron fuga, 2.4%. Si el lote en verdad cumpliera la promesa de 1%, tendrían fuga unos 2 o 3, y 6 o más aparecerían solo unas 4 veces de cada 100: ese es el valor p, la probabilidad de una cuenta así de alta si la promesa se cumpliera. Está debajo del umbral usual de 5 de cada 100, así que el lote probablemente es peor de lo prometido, aunque no de forma abrumadora. La tasa verdadera podría estar entre cerca de 1% y 5%; seis empaques con fuga no pueden fijarla con más precisión. Una muestra más grande o una plática con el proveedor es un siguiente paso razonable, en lugar de rechazar todos los lotes.

### Los detalles

- **La prueba responde la pregunta del proveedor.** Al nivel de 5%, el lote no cumple la promesa del 1%. La evidencia no es abrumadora (p = 0.041), así que un siguiente paso razonable es una muestra más grande o una revisión con el proveedor, no rechazar de inmediato todos los lotes.
- **El intervalo dice qué tan mal podría estar.** La tasa real puede estar entre más o menos 1% y 5%. Seis defectuosos en 250 no alcanzan para precisar una tasa.
- **Prueba unilateral, intervalo bilateral.** El intervalo exacto bilateral de 95% empieza en 0.89%, apenas debajo de 1%, mientras que la prueba unilateral rechaza. No hay contradicción: el intervalo bilateral pone 2.5% en cada cola y la prueba unilateral pone 5% en una sola. La cota unilateral correspondiente (1.05%) coincide con la prueba.
- **Lo que da StatLab.** Estadísticas › Estadística básica › 1 proporción con 6 de 250 y el método exacto da p = 0.041 para la prueba de más de 1%, y con una alternativa bilateral su intervalo exacto es el intervalo de Blaker ajustado, de 1.05% a 5.04%, que nunca es más ancho que el de Clopper y Pearson, de 0.89% a 5.15%, y aquí deja fuera el 1%. Para una cota (una prueba unilateral) da la de Clopper y Pearson, 1.05%. Los intervalos de Wilson y de Agresti y Coull son los de la tabla.
- **Las tasas bajas necesitan muestras grandes.** Para distinguir con confianza 1% de 2% necesitas cientos de unidades. Consulta [tamaño de muestra para 1 proporción](learn:sample-size-1-proportion).

## Errores comunes

- **Usar la aproximación normal con pocos defectuosos.** Con un conteo esperado menor que unos 5, da valores p demasiado pequeños e intervalos que pueden bajar de cero.
- **Reportar "0 defectos, así que la tasa es 0%".** Cero defectuosos en 100 unidades todavía permiten una tasa de hasta 3.6% con 95% de confianza (límite superior exacto).
- **Muestrear de una sola esquina del lote.** El modelo binomial necesita una muestra aleatoria; los blísteres de una misma caja pueden compartir un mismo problema de sellado.
- **Elegir la alternativa unilateral después de ver los datos.** Decide la dirección a partir de la pregunta antes de inspeccionar.

## Preguntas frecuentes

### ¿Qué intervalo de confianza uso para una proporción?

El exacto de Clopper–Pearson cuando necesitas cobertura garantizada, como en una validación o en una afirmación ante un cliente. Wilson o Agresti–Coull cuando quieres un intervalo con cobertura cercana a 95% en promedio y un poco más angosto. Los tres coinciden mucho con conteos grandes.

### ¿Por qué se llama exacta la prueba exacta?

Porque usa la propia distribución binomial en lugar de una aproximación normal. El valor p es la probabilidad real del resultado observado o uno más extremo bajo H₀.

### ¿Y si encontré cero defectuosos?

La estimación puntual es 0, pero el límite superior exacto no. Con x = 0 el límite superior exacto bilateral de 95% es 1 − 0.025^(1/n); con n = 100 es 3.6%. Un atajo común para una cota unilateral de 95% es la "regla del tres": unos 3/n.

### ¿Puedo usarla para rendimiento en lugar de defectos?

Sí. Cuenta las unidades aprobadas en lugar de las fallas y prueba contra el rendimiento objetivo. Las cuentas son las mismas con p cambiada por 1 − p.
