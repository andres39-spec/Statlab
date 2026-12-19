---
title: Capacidad por lotes: variación dentro y entre lotes
description: Cómo juzgar la capacidad de un proceso por lotes separando la variación dentro y entre lotes, con un ejemplo de valoración de tabletas.
slug: capacidad-por-lotes
category: capability
tools: stat.quality.capability.batch
related: capability-between-within, one-way-anova, mixed-effects-model, capability-analysis-normal, test-for-equal-variances
updated: 2026-12-02
---

Un **análisis de capacidad por lotes** evalúa un proceso que fabrica producto en lotes (mezclas, coladas, cargas, reactores) y toma varias muestras de cada lote. Separa la variación total en una parte dentro del lote y otra entre lotes, estima la capacidad con su suma y muestra dónde queda cada lote respecto a la especificación. Responde dos preguntas a la vez: si el próximo lote será capaz y qué lotes pasados quedaron cerca de un límite.

## En palabras sencillas

Algunos productos se hacen por lotes, como mezclas, coladas o reactores, y cada lote puede salir un poco distinto del anterior. Un análisis de capacidad por lotes, que pregunta qué tan bien cabrán los lotes futuros dentro de la especificación, divide la variación en dos partes: cuánto difieren las unidades dentro de un lote y cuánto difieren los lotes entre sí. Cuenta las dos partes en su respuesta y muestra qué lotes pasados se acercaron a un límite.

## Cuándo usarlo

- Procesos farmacéuticos, químicos, de alimentos y metalúrgicos, donde cada lote se mezcla o se trata como una unidad y luego se muestrea varias veces.
- Quieres saber si importa más mejorar la uniformidad dentro de un lote o la consistencia entre lotes.
- Los lotes son una muestra aleatoria de lo que produce el proceso, sin un orden de tiempo significativo entre ellos (para subgrupos en orden de tiempo, ve la [capacidad entre/dentro](learn:capability-between-within)).
- Tienes al menos 5 o 6 lotes con varias muestras cada uno; más lotes dan una estimación entre lotes mucho mejor que más muestras por lote.

## Cómo funciona

Hay varias formas de analizar datos por lotes; este artículo usa el modelo común de efectos aleatorios de un factor. Cada valor es la media general más un efecto del lote más un error dentro del lote, ambos aleatorios:

```formula
xᵢⱼ = μ + bᵢ + eᵢⱼ,   Var(bᵢ) = σ_E²,   Var(eᵢⱼ) = σ_D²
```

Un [ANOVA de un factor](learn:one-way-anova) de los valores por lote da los cuadrados medios entre (CM_E) y dentro (CM_D). Con k lotes de n muestras cada uno:

```formula
σ_D² = CM_D
σ_E² = máx(0, (CM_E − CM_D) / n)
σ_total = √(σ_E² + σ_D²)
```

La capacidad del proceso usa σ_total: Ppk = mín(LES − x̄, x̄ − LEI) / (3σ_total). La vista lote por lote compara la media de cada lote con los límites usando σ_D, lo que muestra cuánto margen deja cada lote para sus propias unidades: Ppk_lote = mín(LES − x̄ᵢ, x̄ᵢ − LEI) / (3σ_D).

## Ejemplo

Una tableteadora fabrica seis lotes de un producto con una especificación de valoración de 95.0 a 105.0% de lo declarado en la etiqueta. El laboratorio analiza cinco tabletas de cada lote:

| Lote | Valoración (% de lo declarado) | Media | Desv. est. |
| --- | --- | --- | --- |
| 1 | 99.7, 100.6, 100.2, 99.5, 100.8 | 100.16 | 0.56 |
| 2 | 99.1, 99.1, 98.7, 99.7, 99.3 | 99.18 | 0.36 |
| 3 | 99.9, 98.9, 99.5, 98.7, 100.1 | 99.42 | 0.61 |
| 4 | 97.8, 97.9, 97.9, 96.8, 98.2 | 97.72 | 0.54 |
| 5 | 103.1, 100.1, 100.0, 100.2, 102.1 | 101.10 | 1.42 |
| 6 | 100.9, 101.7, 101.4, 101.0, 101.1 | 101.22 | 0.33 |

```chart
{"type": "boxplot", "title": "Valoración de tabletas por lote", "groups": [{"name": "1", "values": [99.7, 100.6, 100.2, 99.5, 100.8]}, {"name": "2", "values": [99.1, 99.1, 98.7, 99.7, 99.3]}, {"name": "3", "values": [99.9, 98.9, 99.5, 98.7, 100.1]}, {"name": "4", "values": [97.8, 97.9, 97.9, 96.8, 98.2]}, {"name": "5", "values": [103.1, 100.1, 100.0, 100.2, 102.1]}, {"name": "6", "values": [100.9, 101.7, 101.4, 101.0, 101.1]}], "yLabel": "Valoración (% de lo declarado)"}
```

El ANOVA:

| Fuente | GL | SC | CM | F | P |
| --- | --- | --- | --- | --- | --- |
| Lote | 5 | 43.456 | 8.691 | 16.21 | < 0.001 |
| Dentro | 24 | 12.864 | 0.536 | | |
| Total | 29 | 56.320 | | | |

Componentes de varianza: σ_D² = 0.536, así que σ_D = 0.732; σ_E² = (8.691 − 0.536) / 5 = 1.631, así que σ_E = 1.277; σ_total = √(1.631 + 0.536) = 1.472. La media general es 99.80.

| Base | σ | Ppk | PPM esperadas |
| --- | --- | --- | --- |
| Solo dentro de lotes | 0.732 | 2.19 | < 0.1 |
| Total (entre + dentro) | 1.472 | 1.09 | 762 |

Lote por lote, con σ_D = 0.732: lote 1: 2.20, lote 2: 1.90, lote 3: 2.01, lote 4: 1.24, lote 5: 1.78, lote 6: 1.72.

## Cómo interpretar los resultados

### En palabras sencillas

Las tabletas dentro de cada lote se parecen mucho, pero los lotes difieren entre sí: tres cuartas partes de toda la variación están entre lotes. Contando las dos partes, el índice es 1.09, abajo de la meta usual de 1.33, con unas 762 tabletas por millón esperadas fuera de la especificación. Mirar un solo lote, con un índice de 2.19, escondería eso. El lote 4, con un promedio de 97.72%, quedó más cerca del límite inferior, así que empieza por sus registros, y trabaja en lo que hace diferentes a los lotes, como la concentración de la materia prima o el tiempo de mezclado.

### Los detalles

- **Domina la variación entre lotes.** σ_E² es el 75% de la varianza total. Las tabletas de un lote son uniformes; los lotes difieren entre sí. El esfuerzo de mejora va en la consistencia de lote a lote (potencia de la materia prima, tiempo de mezclado, surtido), no en la uniformidad dentro del lote.
- **El proceso no es capaz a lo largo de muchos lotes.** Un Ppk de 1.09 para el total significa que un lote futuro podría quedar cerca de un límite. La cifra de 2.19 solo dentro describe un solo lote y no debe reportarse como capacidad del proceso.
- **El lote 4 es el punto débil.** Su media de 97.72 deja el menor margen hacia el límite inferior (Ppk_lote 1.24). Revisa primero sus registros.
- **El lote 5 se dispersa más.** Su desviación estándar (1.42) es de dos a cuatro veces la de los demás. Una [prueba de varianzas iguales](learn:test-for-equal-variances) mostraría si es real; si lo es, algo en el mezclado de ese lote merece atención, y la σ_D combinada lo esconde.

## Errores comunes

- **Tratar todos los valores como una sola muestra.** Las 30 tabletas no son 30 extracciones independientes; son 6 lotes. Juntarlas hace que la muestra parezca más grande de lo que es para las preguntas entre lotes.
- **Muestrear muchas tabletas de pocos lotes.** Cinco tabletas de cada uno de 6 lotes dan solo 5 grados de libertad para σ_E. Diez lotes de tres tabletas la estimarían mucho mejor.
- **Ignorar una estimación de varianza negativa.** Si CM_E es menor que CM_D, el componente entre se fija en cero. Eso significa que los lotes no difirieron de forma detectable, no que sean idénticos.
- **Confundir la capacidad por lotes con la prueba de liberación.** Cada lote puede pasar su prueba de liberación mientras el proceso en conjunto apenas es capaz.

## Preguntas frecuentes

### ¿En qué se diferencia de la capacidad entre/dentro?

Ambas suman un componente entre a la variación dentro. La capacidad entre/dentro lo estima con los rangos móviles de las medias de los subgrupos en orden de tiempo; la capacidad por lotes trata los lotes como una muestra aleatoria y lo estima con ANOVA. Para lotes en orden de tiempo, ambas deberían dar resultados parecidos.

### ¿Y si el número de muestras cambia de un lote a otro?

El ANOVA sigue funcionando, pero la fórmula simple de σ_E² usa un tamaño de muestra efectivo en lugar de n. Un [modelo de efectos mixtos](learn:mixed-effects-model) ajustado por máxima verosimilitud restringida maneja directamente tamaños desiguales.

### ¿Uso σ_total o la desviación estándar general?

Estiman lo mismo de maneras distintas. Aquí la desviación estándar general de los 30 valores es 1.394, contra σ_total = 1.472. Con pocos lotes, σ_total es mejor opción porque pondera correctamente cada lote en lugar de cada tableta.
