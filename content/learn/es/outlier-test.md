---
title: Prueba de valores atípicos: prueba de Grubbs y de Dixon
description: Cómo probar si un valor extremo es un atípico con la prueba de Grubbs y la razón de Dixon, sus fórmulas, un ejemplo de titulación y qué hacer después.
slug: prueba-de-valores-atipicos
category: basic-statistics
tools: stat.basic.outlier
related: boxplot, normality-test, descriptive-statistics, graphical-summary, individuals-chart, dotplot
updated: 2026-12-02
---

Una **prueba de valores atípicos** revisa si el valor más extremo de una muestra está más lejos del resto de lo que permitiría el azar si todos los datos vinieran de una misma distribución normal. La **prueba de Grubbs** mide la distancia del valor extremo a la media en desviaciones estándar. La **prueba de Dixon** compara el hueco entre el valor sospechoso y su vecino más cercano con el rango de los datos, y está pensada para muestras pequeñas. Un resultado significativo dice que el valor es inusual; no dice que esté equivocado.

## En palabras sencillas

A veces un valor en un conjunto de mediciones se ve sospechosamente lejos de los demás. Una prueba de valores atípicos revisa si un valor está de verdad lejos del resto, más de lo que la dispersión ordinaria lo pondría si todos los valores vinieran de la misma fuente estable, o si es solo la suerte del sorteo. Señala el valor; no puede decirte por qué está ahí, así que el siguiente paso siempre es buscar una causa.

## Cuándo usarla

- Una réplica de un conjunto de resultados de laboratorio se ve muy alejada y necesitas una revisión objetiva antes de decidir qué hacer con ella.
- Estás limpiando un conjunto de datos antes de un estudio de capacidad o una prueba, y quieres señalar valores para investigar.
- Un procedimiento o una norma exige una prueba de atípicos documentada antes de excluir una réplica.
- Con datos en orden de tiempo, una [gráfica de individuos](learn:individuals-chart) suele ser más informativa: muestra cuándo ocurrió el valor inusual.

## Cómo funciona

Ambas pruebas suponen que, salvo un posible atípico, los datos vienen de una distribución normal. Prueban un valor sospechoso a la vez.

- H₀: todos los valores vienen de la misma distribución normal (no hay atípico).
- H₁: el valor más extremo no viene de esa distribución.

**Prueba de Grubbs.** Con x̄ y s calculadas con los n valores:

```formula
G = máx |xᵢ − x̄| / s
```

Una G grande significa que el valor extremo está inusualmente lejos de la media. El valor crítico bilateral al nivel α usa la distribución t con n − 2 grados de libertad:

```formula
G_crít = ((n − 1)/√n) · √( t² / (n − 2 + t²) ),   t = t(1 − α/(2n), n − 2)
```

El valor p que se usa aquí invierte la misma relación: convierte G en un valor t y multiplica su probabilidad de cola superior por 2n (por n cuando solo se prueba un extremo), con tope en 1. Es muy preciso para los valores p pequeños, que son los que importan. La prueba de Grubbs se describe en el [e-Handbook de NIST/SEMATECH](https://www.itl.nist.gov/div898/handbook/eda/section3/eda35h1.htm).

**Prueba de Dixon.** Ordena los datos, x₍₁₎ ≤ … ≤ x₍ₙ₎. Para un valor sospechoso alto, la razón más sencilla (r₁₀, a menudo llamada Q) es el hueco con su vecino dividido entre el rango:

```formula
r₁₀ = (x₍ₙ₎ − x₍ₙ₋₁₎) / (x₍ₙ₎ − x₍₁₎)
```

Para 8 a 10 valores, Dixon recomendó r₁₁ = (x₍ₙ₎ − x₍ₙ₋₁₎)/(x₍ₙ₎ − x₍₂₎), que deja fuera del rango el extremo opuesto para que un segundo atípico en el otro extremo no enmascare al primero. La razón suele compararse con valores críticos tabulados; StatLab en cambio calcula su valor p exactamente, a partir de la distribución de la razón con datos normales, para las seis razones de Dixon (r₁₀, r₁₁, r₁₂, r₂₀, r₂₁ y r₂₂, donde r₂ⱼ mide el hueco hasta el segundo vecino, para que dos atípicos juntos no se oculten entre sí); cuando se prueba cualquiera de los extremos duplica el valor p de la razón mayor, una cota un poco por encima de la probabilidad exacta, del lado seguro. La prueba de Dixon solo requiere ordenar los datos, lo que la hizo popular para conjuntos pequeños de laboratorio; la de Grubbs suele preferirse cuando n pasa de unos 10.

## Ejemplo

Una planta química revisa cada lote de solución de hipoclorito de sodio por titulación. Para una validación del método, una analista titula 10 veces un mismo lote bien mezclado. Cloro disponible, en porcentaje:

| Réplica | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Cl (%) | 12.47 | 12.52 | 12.44 | 12.50 | 12.48 | 12.46 | 12.71 | 12.49 | 12.45 | 12.51 |

```chart
{"type": "boxplot", "title": "Diez titulaciones replicadas de un lote", "groups": [{"name": "Lote 1147", "values": [12.47, 12.52, 12.44, 12.50, 12.48, 12.46, 12.71, 12.49, 12.45, 12.51]}], "yLabel": "Cloro disponible (%)"}
```

La réplica 7 (12.71%) sobresale.

**Prueba de Grubbs**, bilateral, α = 0.05:

- x̄ = 12.503, s = 0.0772.
- G = (12.71 − 12.503)/0.0772 = 2.68.
- Con n = 10, t(1 − 0.05/20, 8) = 3.833, así que G_crít = (9/√10) × √(3.833²/(8 + 3.833²)) = 2.29.
- G = 2.68 > 2.29. El valor p es 0.0004 (una simulación de 400,000 muestras normales de 10 da el mismo valor).

**r₁₁ de Dixon**: ordenados, los dos valores más bajos son 12.44 y 12.45 y los dos más altos 12.52 y 12.71, así que r₁₁ = (12.71 − 12.52)/(12.71 − 12.45) = 0.73. El valor crítico al 5% para n = 10, probando el extremo que sea más alejado, es 0.535 (la misma simulación da unos 0.53), así que la prueba de Dixon coincide: StatLab da p = 0.0013.

Sin la réplica 7, las otras nueve dan x̄ = 12.480 y s = 0.0274, y la prueba de Grubbs no encuentra otro atípico (G = 1.46, p = 1).

## Cómo interpretar los resultados

### En palabras sencillas

La réplica 7, con 12.71%, está lejos del resto: si las diez titulaciones midieran el mismo lote de la misma forma, un valor así de alejado saldría mucho menos de una vez en mil intentos. La prueba no puede decir por qué, pero la bitácora del laboratorio sí: el analista se pasó del punto final en esa. Con esa causa registrada, déjala fuera y dilo en el reporte. Importa mucho: con ella, la distancia típica de una titulación al promedio es 0.077%; sin ella, 0.027%, lo que puede decidir si el método pasa. Si no se encuentra una causa, conserva el valor e investiga el método.

### Los detalles

- **La réplica 7 es un atípico estadístico.** Si las 10 titulaciones vinieran de una misma distribución normal, un valor así de alejado saldría mucho menos de 1 vez en 1,000.
- **La prueba no te dice por qué.** Revisa la bitácora del laboratorio. Aquí la analista había anotado que en la réplica 7 se pasó del punto final, una causa asignable conocida. Con ese registro, excluirla está justificado, y el reporte debe decirlo.
- **El efecto en los números es grande.** Incluir la réplica 7 casi triplica la desviación estándar (0.077 contra 0.027). En una validación de método, esa es la diferencia entre una repetibilidad aceptable y una inaceptable.
- **Si no hay causa asignable**, conserva el valor, repórtalo y considera si el método tiene errores grandes ocasionales que haya que corregir. Un atípico sin explicación es información sobre el proceso.

## Errores comunes

- **Borrar atípicos solo porque una prueba los señala.** Un valor extremo real del proceso no es un error. Quita un valor solo con una causa documentada.
- **Probar una y otra vez hasta que no quede nada.** Cada ronda quita el valor más extremo y hace que el siguiente se vea peor. Las pruebas de Grubbs repetidas pierden su tasa de error declarada; una prueba diseñada para varios atípicos (como la prueba ESD generalizada) lo maneja bien.
- **Probar datos no normales.** En una distribución asimétrica, la cola larga siempre produce "atípicos". Revisa primero la forma, por ejemplo con una [prueba de normalidad](learn:normality-test) de los datos sin el valor sospechoso.
- **Usar una prueba de atípicos en lugar de una gráfica de control.** Con datos de producción en orden de tiempo, la gráfica muestra cuándo y con qué frecuencia aparecen los valores inusuales, lo que apunta a la causa.

## Preguntas frecuentes

### ¿Cuándo uso la prueba de Dixon en lugar de la de Grubbs?

La prueba de Dixon se diseñó para muestras pequeñas, de unos 3 a 10 valores, y solo necesita los datos ordenados. La de Grubbs usa todos los valores a través de la media y la desviación estándar, y es la opción habitual a partir de unos 7 valores. En la mayoría de los conjuntos pequeños las dos coinciden.

### ¿La prueba de Grubbs puede encontrar dos atípicos?

Prueba un valor a la vez. Dos atípicos del mismo lado pueden enmascararse entre sí, porque ambos inflan la desviación estándar. Usa una prueba diseñada para varios atípicos, o mira primero los datos con una [gráfica de caja](learn:boxplot) o una [gráfica de puntos](learn:dotplot).

### ¿Un valor fuera de los bigotes de la gráfica de caja es un atípico?

La gráfica de caja marca los valores a más de 1.5 rangos intercuartílicos de los cuartiles. Es una regla práctica para detectar valores que conviene revisar, no una prueba con una tasa de error conocida. En datos normales de tamaño moderado, de vez en cuando marca un valor por azar.

### ¿Reporto los resultados con o sin el atípico?

Reporta ambos cuando la causa es desconocida, y di en cuál se apoyan tus conclusiones. Cuando existe una causa documentada, reporta el valor, la causa y el análisis sin él.
