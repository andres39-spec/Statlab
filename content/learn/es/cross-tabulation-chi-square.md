---
title: Prueba chi-cuadrada de independencia: tabulación cruzada
description: Cómo armar una tabulación cruzada de dos variables categóricas y probar su asociación con chi-cuadrada, con conteos esperados, residuos y un ejemplo.
slug: tabulacion-cruzada-y-chi-cuadrada
category: hypothesis-tests
tools: stat.tables.cross-tabulation
related: tally, chi-square-goodness-of-fit-test, two-proportions-test, pareto-chart, hypothesis-testing-explained, choosing-a-hypothesis-test
updated: 2026-12-02
---

Una **tabulación cruzada** cuenta cuántas veces ocurre cada combinación de dos variables categóricas, como tipo de defecto por turno o motivo de rechazo por área. La **prueba chi-cuadrada de independencia** pregunta entonces si las dos variables están relacionadas: si la mezcla de una variable cambia de un nivel de la otra al siguiente. Compara cada conteo observado con el conteo esperado si las variables fueran independientes.

## En palabras sencillas

Una tabulación cruzada cuenta qué tan seguido aparece cada combinación de dos tipos de categoría, como cada motivo de rechazo en cada ubicación. La prueba que la acompaña pregunta si las dos están relacionadas: ¿la mezcla de motivos cambia de una ubicación a otra más de lo que el azar explicaría? Compara cada cuenta con la que esperarías si la mezcla fuera igual en todas partes.

## Cuándo usarla

- Quieres saber si el tipo de defecto depende del turno, la máquina, el proveedor o el producto.
- Estás comparando la tasa de pasa/no pasa de tres o más grupos (una tabla 2 × k), lo que extiende la [prueba de 2 proporciones](learn:two-proportions-test).
- Tienes datos de una encuesta o una auditoría con dos respuestas categóricas y quieres ver si van juntas.
- Para una sola variable categórica contra proporciones fijas, usa la [prueba de bondad de ajuste de chi-cuadrada](learn:chi-square-goodness-of-fit-test).

## Cómo funciona

Acomoda los conteos en una tabla con r filas y c columnas. Sea Oᵢⱼ el conteo observado en la fila i y la columna j, Rᵢ los totales de fila, Cⱼ los totales de columna y N el gran total.

- H₀: la variable de las filas y la de las columnas son independientes (todas las filas tienen los mismos porcentajes por columna).
- H₁: están asociadas.

Bajo H₀, el conteo esperado en cada celda es:

```formula
Eᵢⱼ = Rᵢ · Cⱼ / N
```

El **estadístico chi-cuadrada de Pearson** suma las diferencias al cuadrado, escaladas por los conteos esperados:

```formula
χ² = Σ (Oᵢⱼ − Eᵢⱼ)² / Eᵢⱼ,   gl = (r − 1)(c − 1)
```

El valor p es la cola superior de la distribución chi-cuadrada con esos grados de libertad. El **estadístico de razón de verosimilitud** G² = 2 Σ Oᵢⱼ ln(Oᵢⱼ/Eᵢⱼ) es una alternativa con los mismos gl; los dos suelen ser parecidos.

Para ver qué celdas mueven el resultado, mira los **residuos estandarizados (de Pearson)** (Oᵢⱼ − Eᵢⱼ)/√Eᵢⱼ. Los valores más allá de ±2, más o menos, marcan celdas con bastantes más o menos conteos de los que predice la independencia.

Supuestos: cada unidad se cuenta una vez, en una celda; las unidades son independientes; y los conteos esperados no son demasiado pequeños. Una regla común es que todos los conteos esperados sean de al menos 5, o de al menos 1 con no más de 20% menores que 5. En una tabla 2 × 2 con conteos pequeños, usa la prueba exacta de Fisher.

## Ejemplo

Un laboratorio de hospital rechaza las muestras que no se pueden analizar de forma confiable. En un mes rechazó 196 muestras. La gerente del laboratorio quiere saber si los motivos cambian según el lugar donde se toman las muestras:

| Lugar | Hemolizada | Coagulada | Volumen insuficiente | Error de etiquetado | Total |
| --- | --- | --- | --- | --- | --- |
| Urgencias | 58 | 9 | 11 | 7 | 85 |
| Hospitalización | 31 | 14 | 16 | 9 | 70 |
| Consulta externa | 17 | 6 | 8 | 10 | 41 |
| Total | 106 | 29 | 35 | 26 | 196 |

Conteos esperados bajo independencia, por ejemplo para urgencias y hemólisis: 85 × 106 / 196 = 45.97.

| Lugar | Hemolizada | Coagulada | Volumen insuficiente | Error de etiquetado |
| --- | --- | --- | --- | --- |
| Urgencias | 45.97 | 12.58 | 15.18 | 11.28 |
| Hospitalización | 37.86 | 10.36 | 12.50 | 9.29 |
| Consulta externa | 22.17 | 6.07 | 7.32 | 5.44 |

Todos los conteos esperados son mayores que 5, así que la aproximación chi-cuadrada está bien.

- χ² de Pearson = 15.55 con (3 − 1)(4 − 1) = 6 gl, p = 0.016.
- G² de razón de verosimilitud = 15.01, p = 0.020.
- Los residuos estandarizados más grandes son +1.77 para hemólisis en urgencias y +1.96 para errores de etiquetado en consulta externa.

```chart
{"type": "lines", "title": "Motivos de rechazo como porcentaje de los rechazos de cada lugar", "x": ["Hemolizada", "Coagulada", "Volumen insuficiente", "Error de etiquetado"], "series": [{"name": "Urgencias", "y": [68.2, 10.6, 12.9, 8.2]}, {"name": "Hospitalización", "y": [44.3, 20.0, 22.9, 12.9]}, {"name": "Consulta externa", "y": [41.5, 14.6, 19.5, 24.4]}], "xLabel": "Motivo de rechazo", "yLabel": "Porcentaje de los rechazos del lugar"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La mezcla de motivos de rechazo no es la misma en todas partes: el valor p, la probabilidad de una mezcla así de dispareja si todas las ubicaciones tuvieran la misma mezcla, es 0.016, menos de 2 veces de cada 100. En urgencias el 68% de los rechazos son muestras de sangre dañadas, contra 54% en general, y en la consulta externa el 24% son errores de etiquetado, contra 13% en general. Esto apunta a dos soluciones distintas, una para la toma de sangre en urgencias y otra para el etiquetado en la recepción de la consulta. La prueba compara solo la mezcla de motivos, no qué tan seguido se rechazan las muestras de cada ubicación.

### Los detalles

- **El valor p** de 0.016 dice que la mezcla de motivos de rechazo no es la misma en todos lados. El lugar y el motivo están asociados.
- **Los residuos y los porcentajes por fila muestran cómo.** En urgencias, 68% de los rechazos son muestras hemolizadas, contra 54% en general; en consulta externa, 24% son errores de etiquetado, contra 13% en general.
- **En la práctica**, esto apunta a dos correcciones distintas. La hemólisis en urgencias suele relacionarse con la toma de sangre por catéteres intravenosos y con extracciones difíciles; los errores de etiquetado en consulta apuntan al paso de etiquetado en recepción. Una sola campaña para todo el laboratorio no atacaría ninguno de los dos.
- **La prueba no ordena los lugares por tasa de rechazo.** Solo compara la mezcla de motivos. Para comparar con qué frecuencia se rechazan las muestras de cada lugar, divide entre el número de muestras que envía cada uno.

## Errores comunes

- **Contar unidades más de una vez.** Si una muestra puede estar coagulada y además corta de volumen, debe contarse una sola vez (por ejemplo, por su motivo principal), o la prueba no es válida.
- **Hacer la prueba con porcentajes.** El estadístico chi-cuadrada necesita conteos. Los porcentajes esconden el tamaño de muestra y dan resultados sin sentido.
- **Ignorar conteos esperados pequeños.** Con muchas celdas escasas, combina categorías relacionadas o usa una prueba exacta.
- **Leer la asociación como causa.** Urgencias atiende pacientes más difíciles; la asociación con la hemólisis puede venir de los pacientes, de la técnica o de ambos.

## Preguntas frecuentes

### ¿Qué diferencia hay entre la prueba chi-cuadrada de independencia y la de bondad de ajuste?

La prueba de independencia compara dos variables categóricas en una tabla de doble entrada, con conteos esperados calculados con los totales de la propia tabla. La prueba de bondad de ajuste compara una sola variable con proporciones que defines de antemano.

### ¿Qué significan los grados de libertad en una tabla de contingencia?

Una vez fijos los totales de fila y de columna, solo (r − 1)(c − 1) celdas se pueden llenar libremente; las demás se deducen de los totales. Por eso una tabla de 3 × 4 tiene 6 grados de libertad.

### ¿Uso la chi-cuadrada de Pearson o la de razón de verosimilitud?

Cualquiera; suelen coincidir, como aquí (p = 0.016 y 0.020). La de Pearson es la que más se reporta. Cuando no coinciden, a menudo los conteos esperados son demasiado pequeños para confiar en cualquiera de las dos.

### ¿Y si mis conteos esperados son menores que 5?

Combina categorías que tenga sentido juntar (como dos motivos de rechazo menores), junta más datos o usa una prueba exacta. En una tabla 2 × 2, la prueba exacta de Fisher es la opción estándar.
