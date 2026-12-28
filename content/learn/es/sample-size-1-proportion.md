---
title: Tamaño de muestra para la prueba de 1 proporción, binomial exacta
description: Cuántas unidades necesita una prueba de 1 proporción para mostrar que cambió una tasa de defectos: fórmula normal, binomial exacta y su diente de sierra.
slug: tamano-de-muestra-1-proporcion
category: power
tools: stat.power.one-proportion
related: one-proportion-test, sample-size-2-proportions, sample-size-for-estimation, how-many-samples, p-chart
updated: 2026-12-02
---

El **tamaño de muestra para una prueba de 1 proporción** es el número de unidades que hay que inspeccionar para que una [prueba de 1 proporción](learn:one-proportion-test) detecte un cambio dado en una proporción, como una tasa de defectuosos o un rendimiento a la primera, con la potencia elegida. Una aproximación normal da una respuesta rápida. El cálculo binomial exacto es más honesto con proporciones pequeñas y muestra una sorpresa: la potencia no siempre sube con n.

## En palabras sencillas

Antes de inspeccionar piezas para demostrar que una tasa de defectos bajó, necesitas saber cuántas inspeccionar. Muy pocas, y una mejora real se puede esconder detrás de la suerte; demasiadas desperdician tiempo. Este cálculo encuentra el número de piezas que da una buena probabilidad de detectar una baja dada, por ejemplo de 5 de cada 100 a 2 de cada 100. Las tasas de defectos raros necesitan sorprendentemente muchas piezas, porque cada pieza solo dice buena o mala.

## Cuándo usarlo

- Quieres mostrar que una tasa de defectuosos bajó de un valor histórico o contractual después de una mejora.
- Necesitas revisar si la tasa de un proveedor supera un límite acordado.
- Planeas una prueba pasa/no pasa, como una prueba de fugas o funcional, y quieres saber cuántas unidades dan una probabilidad razonable de ver el cambio.

## Cómo funciona

Sea p₀ la proporción bajo la hipótesis nula y p₁ el valor que quieres detectar. Para una prueba unilateral con nivel α, la aproximación normal es

```formula
n = ( (z₁₋α √(p₀(1 − p₀)) + z₁₋β √(p₁(1 − p₁))) / (p₀ − p₁) )²
```

Para una prueba bilateral, usa z₁₋α/₂. La aproximación es mala cuando n·p es pequeño, algo común con tasas de defectos de unos pocos por ciento.

**Método binomial exacto.** El número de defectuosos X en n unidades es binomial. Para mostrar que la tasa bajó de p₀, rechaza cuando X ≤ c, donde c es el mayor conteo con P(X ≤ c | p₀) ≤ α. La potencia es P(X ≤ c | p₁). Como c solo toma valores enteros, el α real salta por debajo del nominal al cambiar n, y la potencia sigue un **diente de sierra**: sube con n hasta que c aumenta y luego cae un poco. Una n mayor puede tener menos potencia que una menor.

## Ejemplo

Un proveedor de estampado ha corrido con 5% de piezas no conformes. Después de reparar el troquel, el ingeniero de calidad quiere mostrar que la tasa ahora está por debajo de 5%, con una prueba unilateral con α = 0.05, y quiere 80% de potencia si la tasa real bajó a 2%.

Aproximación normal, con z₀.₉₅ = 1.645 y z₀.₈₀ = 0.842:

```formula
n = ( (1.645 × 0.2179 + 0.842 × 0.1400) / 0.03 )² = 252.1 → 253 piezas
```

El cálculo binomial exacto cuenta otra historia. Con 253 piezas el conteo crítico es c = 6, el α real es solo 0.029 y la potencia es 0.755, por debajo de la meta. El primer tamaño de muestra que llega a 80% es menor: **234 piezas, rechazando H₀ si 6 o menos son no conformes**, con α real = 0.0499 y potencia 0.809. Otras buenas opciones quedan justo después de cada escalón de c:

| n | Rechazar si X ≤ | α real | Potencia con p = 0.02 |
| --- | --- | --- | --- |
| 234 | 6 | 0.0499 | 0.809 |
| 253 | 6 | 0.0287 | 0.755 |
| 260 | 7 | 0.0498 | 0.847 |
| 286 | 8 | 0.0493 | 0.877 |

A partir de 286 piezas, la potencia ya no vuelve a bajar de 0.80.

```chart
{"type": "lines", "title": "Potencia para detectar una baja de 5% a 2% de defectuosos, α unilateral = 0.05", "x": ["200", "205", "210", "215", "220", "225", "230", "235", "240", "245", "250", "255", "260", "265", "270", "275", "280", "285", "290", "295", "300", "305", "310", "315", "320"], "series": [{"name": "Prueba binomial exacta", "y": [0.629, 0.609, 0.754, 0.738, 0.721, 0.704, 0.686, 0.806, 0.793, 0.778, 0.764, 0.749, 0.847, 0.835, 0.824, 0.811, 0.799, 0.786, 0.869, 0.86, 0.849, 0.839, 0.828, 0.896, 0.888]}, {"name": "Aproximación normal", "y": [0.681, 0.694, 0.707, 0.72, 0.732, 0.743, 0.755, 0.766, 0.776, 0.786, 0.796, 0.805, 0.815, 0.823, 0.832, 0.84, 0.847, 0.855, 0.862, 0.869, 0.875, 0.881, 0.887, 0.893, 0.898]}], "xLabel": "Tamaño de muestra n", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

El cálculo suave de StatLab dice que inspecciones unas 253 piezas para tener 80% de probabilidad de detectar una baja de 5% a 2%. Como los defectos vienen en números enteros, la probabilidad exacta sube y baja conforme añades piezas, así que revisa la probabilidad exacta en el número que elijas: aquí 234 o 260 piezas funcionan mejor que 253. Escribe la regla junto con el número, como "inspecciona 260 piezas y concluye que la tasa está debajo de 5% si 7 o menos salen malas". Espera cientos de piezas para tasas pequeñas; medir un tamaño o un peso en lugar de pasa o no pasa requiere muchas menos.

### Los detalles

- **Lo que imprime StatLab.** Estadísticas › Potencia y tamaño de muestra › 1 proporción usa la aproximación normal, la curva suave, como la mayoría del software estadístico: para este plan da 253 piezas con potencia 0.802 (0.796 con 250, 0.875 con 300). Úsala para dimensionar el estudio, luego revisa la potencia exacta en la n que elijas con la distribución binomial (Gráfica › Gráfica de distribución) y elige una n justo después de un escalón.
- **Elige n justo después de un escalón.** Con 234 o 260 piezas la prueba exacta usa casi todo su 5% de α y tiene más potencia que con 253.
- **La curva suave es un promedio, no una promesa.** La aproximación normal pasa por en medio del diente de sierra; en una n particular, la potencia exacta puede quedar varios puntos arriba o abajo.
- **Declara la regla de decisión junto con el tamaño de muestra.** "Inspecciona 260 piezas; concluye que la tasa está por debajo de 5% si 7 o menos son no conformes" es un plan completo que cualquiera puede auditar.
- **Espera muestras grandes con tasas pequeñas.** Detectar un cambio de 5% a 2% toma cientos de piezas. Las proporciones llevan mucha menos información por unidad que las mediciones, así que mide una característica continua cuando puedas.

## Errores comunes

- **Confiar en la fórmula normal con tasas bajas.** Con n·p₀ cerca de 12, como aquí, puede fallar en cualquier dirección.
- **Suponer que más piezas siempre dan más potencia.** Con una prueba exacta, revisa la potencia en la n que de verdad eliges.
- **Muestrear un solo lote o un solo turno.** Si la tasa varía entre lotes, el modelo binomial subestima la variación. Reparte la muestra en el tiempo.
- **Cambiar el método de inspección entre el antes y el después.** Un calibrador nuevo o un inspector más estricto cambia la tasa medida tanto como el proceso.

## Preguntas frecuentes

### ¿Por qué baja la potencia cuando agrego piezas?

El conteo crítico c es un número entero. Justo después de que c sube, la prueba usa casi todo su α; al crecer n con la misma c, el α real se reduce y la potencia también, hasta que c vuelve a subir.

### ¿Uso la prueba exacta o la aproximación normal?

Para planear y para la prueba misma, prefiere la binomial exacta cuando n·p₀ o n·(1 − p₀) está por debajo de unos 10 a 15. Con conteos grandes, las dos coinciden de cerca.

### ¿Y si espero cero defectos?

Entonces estás demostrando una tasa máxima más que probando un cambio. Una muestra con cero fallas respalda una tasa menor que p con confianza C cuando n ≥ ln(1 − C)/ln(1 − p); para 95% de confianza de que la tasa es menor que 5%, son 59 unidades. Consulta [cuántas muestras necesito](learn:how-many-samples).

### ¿Puedo usarlo con rendimientos en lugar de tasas de defectos?

Sí. Un rendimiento de 95% es una tasa de defectos de 5%; el cálculo es el mismo cambiando p por 1 − p.
