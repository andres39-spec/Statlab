---
title: Prueba de 2 proporciones: comparar dos tasas de defectos
description: Cómo comparar dos tasas de defectos o rendimientos con la prueba z de 2 proporciones y la exacta de Fisher, con fórmulas, intervalo y un ejemplo.
slug: prueba-de-2-proporciones
category: basic-statistics
tools: stat.basic.two-proportions
related: one-proportion-test, cross-tabulation-chi-square, sample-size-2-proportions, p-chart, two-sample-poisson-rate-test, hypothesis-testing-explained
updated: 2026-12-02
---

La **prueba de 2 proporciones** revisa si dos grupos tienen tasas distintas de algún resultado pasa/no pasa: defectuoso o bueno, falló o aprobó, devuelto o conservado. Compara las dos proporciones de las muestras p̂₁ = x₁/n₁ y p̂₂ = x₂/n₂ y da un valor p y un intervalo de confianza para la diferencia. Con conteos grandes usa una aproximación normal (z); con conteos pequeños, la prueba exacta de Fisher es la opción más segura.

## En palabras sencillas

Esta prueba compara dos grupos en un resultado de pasa o no pasa: la proporción de tarjetas que fallan una prueba antes y después de una reparación, o las tasas de defectos de dos líneas. Aun sin una diferencia real, dos muestras rara vez muestran exactamente la misma proporción, como dos puñados de dulces surtidos que nunca traen el mismo número de rojos. La prueba dice si la diferencia es más grande de lo que ese azar daría normalmente, y qué tan grande podría ser la diferencia real.

## Cuándo usarla

- Comparar la tasa de defectos antes y después de un cambio de proceso, como un nuevo dispositivo de prueba, herramienta o proveedor.
- Comparar el rendimiento a la primera en dos líneas, dos turnos o dos versiones de producto.
- Comparar la fracción de unidades que fallan una prueba de confiabilidad con dos diseños.
- Para conteos de defectos por unidad (una unidad puede tener varios defectos) en lugar de unidades defectuosas, usa la [prueba de tasa de Poisson de 2 muestras](learn:two-sample-poisson-rate-test). Para más de dos grupos, usa la [tabulación cruzada y chi-cuadrada](learn:cross-tabulation-chi-square).

## Cómo funciona

Hipótesis, con p₁ y p₂ las proporciones reales:

- H₀: p₁ = p₂ (no hay diferencia).
- H₁: p₁ ≠ p₂, o p₁ > p₂, o p₁ < p₂.

La **prueba z** usa la proporción combinada p̂ = (x₁ + x₂)/(n₁ + n₂), porque bajo H₀ los dos grupos comparten una sola tasa:

```formula
z = (p̂₁ − p̂₂) / √( p̂(1 − p̂)(1/n₁ + 1/n₂) )
```

El valor p sale de la distribución normal estándar. El **intervalo de confianza** para la diferencia usa la proporción propia de cada grupo, porque no supone que H₀ sea cierta:

```formula
(p̂₁ − p̂₂) ± z(1 − α/2) · √( p̂₁(1 − p̂₁)/n₁ + p̂₂(1 − p̂₂)/n₂ )
```

La **prueba exacta de Fisher** toma la tabla 2×2 de unidades defectuosas y buenas con sus totales de fila y columna fijos, y calcula la probabilidad de cada tabla posible con la distribución hipergeométrica. El valor p bilateral que se usa aquí suma las probabilidades de todas las tablas que no son más probables que la observada. Es válida con cualquier tamaño de muestra, y es la prueba que conviene cuando algún conteo esperado (total de fila × total de columna / gran total) es menor que unos 5.

Supuestos: las unidades son independientes y las de cada grupo comparten una misma tasa.

## Ejemplo

Una planta de electrónica prueba cada tarjeta controladora ensamblada en una estación de prueba funcional. Muchas fallas resultan ser falsos rechazos causados por contactos de resorte gastados en el dispositivo de prueba. El ingeniero de pruebas reconstruye el dispositivo con contactos nuevos y compara una semana antes con una semana después:

| Periodo | Tarjetas probadas | Fallaron | Tasa de falla |
| --- | --- | --- | --- |
| Antes de la reconstrucción | 860 | 41 | 4.77% |
| Después de la reconstrucción | 815 | 20 | 2.45% |

```chart
{"type": "bar", "title": "Tasa de falla en prueba funcional antes y después de reconstruir el dispositivo", "categories": ["Antes", "Después"], "values": [4.77, 2.45], "yLabel": "Tasa de falla (%)"}
```

Prueba de H₀: p_antes = p_después, bilateral, α = 0.05:

- Diferencia: 0.0477 − 0.0245 = 0.0231 (2.31 puntos porcentuales).
- Proporción combinada: 61/1675 = 0.0364.
- Error estándar bajo H₀: √(0.0364 × 0.9636 × (1/860 + 1/815)) = 0.00916.
- z = 0.0231/0.00916 = 2.53, valor p = 0.012.
- IC de 95% para la diferencia: 0.0231 ± 1.960 × 0.00906 = 0.0054 a 0.0409, es decir, de 0.5 a 4.1 puntos porcentuales.
- Prueba exacta de Fisher, bilateral: p = 0.013.

Los conteos esperados de fallas son unos 31 y 30, así que la aproximación normal es confiable aquí, y las dos pruebas coinciden.

## Cómo interpretar los resultados

### En palabras sencillas

La tasa de fallas bajó de 4.77% a 2.45% después de reconstruir el accesorio de prueba. El valor p, la probabilidad de una baja así de grande si la reconstrucción no hubiera cambiado nada, es 0.012, así que los datos dan buenas razones para concluir que la reconstrucción funcionó. La baja real probablemente está entre 0.5 y 4.1 puntos porcentuales, unas 5 a 35 tarjetas menos por semana enviadas a diagnóstico. Una tasa de fallas de 2.45% todavía puede incluir falsos rechazos, así que vuelve a probar las tarjetas que fallaron y grafica la tasa para ver que se mantenga. Esta comparación de antes y después supone que nada más cambió esa semana, como la mezcla de productos o un lote de componentes.

### Los detalles

- **El valor p** de 0.012 dice que es poco probable que la baja en la tasa de falla sea casualidad. La reconstrucción del dispositivo funcionó.
- **El intervalo** dice que la reconstrucción bajó la tasa de falla entre 0.5 y 4.1 puntos porcentuales. Con unas 850 tarjetas por semana, son más o menos de 5 a 35 tarjetas menos por semana enviadas a diagnóstico.
- **Mira lo que queda.** Una tasa de falla de 2.45% sigue siendo alta si muchas de esas también son falsos rechazos. Vuelve a probar las tarjetas rechazadas para separar defectos reales de problemas del dispositivo, y sigue la tasa en una [gráfica P](learn:p-chart) para ver si se mantiene.
- **Revisa que la comparación sea justa.** Un estudio antes/después supone que nada más cambió esa semana, como la mezcla de productos o un lote de componentes. Si algo cambió, la diferencia podría no deberse al dispositivo.

## Errores comunes

- **Usar la prueba z con conteos pequeños.** Con solo unas cuantas fallas en un grupo, usa la prueba exacta de Fisher.
- **Comparar porcentajes sin los tamaños de muestra.** 2 de 20 y 200 de 2,000 son ambos 10%, pero aportan cantidades de evidencia muy distintas.
- **Contar defectos en lugar de unidades defectuosas.** Si una tarjeta puede tener varios defectos, los conteos no son binomiales; usa una prueba de tasa de Poisson.
- **Ignorar el tiempo.** Si la tasa ya venía bajando antes del cambio, una prueba antes/después le atribuye al cambio esa tendencia. Grafica primero la tasa en el tiempo.

## Preguntas frecuentes

### ¿Por qué la prueba usa una proporción combinada y el intervalo no?

La prueba pregunta cómo se verían los datos si H₀ fuera cierta, y bajo H₀ ambos grupos comparten una tasa, que se estima mejor combinándolos. El intervalo estima la diferencia real, así que usa la tasa propia de cada grupo.

### ¿Cuándo debo usar la prueba exacta de Fisher?

Cuando algún conteo esperado de la tabla 2×2 es menor que unos 5, lo que pasa con muestras pequeñas o tasas de defectos muy bajas. También es válida con muestras grandes, pero ahí da casi la misma respuesta que la prueba z.

### ¿La prueba de 2 proporciones es igual a una prueba chi-cuadrada?

En una tabla 2×2, el estadístico chi-cuadrada de Pearson es igual a z², y los valores p bilaterales coinciden. La prueba chi-cuadrada se extiende a más grupos y más categorías.

### ¿Cuántas unidades necesito?

Detectar un cambio de 4.8% a 2.5% requiere varios cientos de unidades por grupo; detectar cambios más pequeños requiere miles. Consulta [tamaño de muestra para 2 proporciones](learn:sample-size-2-proportions).
