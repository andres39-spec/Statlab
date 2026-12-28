---
title: Prueba t de 2 muestras: prueba de Welch explicada con ejemplo
description: Cómo la prueba t de 2 muestras compara dos medias con el método de Welch para varianzas desiguales, sus grados de libertad, la versión agrupada y un ejemplo.
slug: prueba-t-de-2-muestras
category: basic-statistics
tools: stat.basic.two-t
related: paired-t-test, mann-whitney-test, two-variances-test, one-way-anova, sample-size-2-sample-t, equivalence-test-two-sample
updated: 2026-12-02
---

La **prueba t de 2 muestras** revisa si dos grupos independientes, como dos máquinas, dos proveedores o dos ajustes, tienen medias distintas. Divide la diferencia entre las medias de las muestras entre su error estándar y lee el valor p de una distribución t. Hoy la opción por defecto es la **prueba t de Welch**, que no supone que los dos grupos tengan la misma desviación estándar; la versión agrupada, más antigua, sí lo supone.

## En palabras sencillas

Esta prueba compara los promedios de dos grupos separados, como dos máquinas o dos proveedores. Dos muestras casi nunca tienen exactamente el mismo promedio, aun de máquinas idénticas, como dos personas que lanzan cada una una moneda 20 veces y obtienen conteos de águilas un poco distintos. La prueba pregunta si la diferencia es más grande de lo que la dispersión dentro de cada grupo explicaría por azar, y da el rango donde probablemente está la diferencia real.

## Cuándo usarla

- Quieres comparar dos máquinas, líneas, turnos, proveedores o recetas en una medición continua.
- Las dos muestras son independientes: piezas distintas en cada grupo, sin un emparejamiento natural. Si cada unidad se mide en ambas condiciones, usa la [prueba t pareada](learn:paired-t-test).
- Necesitas estimar qué tan grande es la diferencia, con un intervalo de confianza.
- Con tres o más grupos, usa [ANOVA de un factor](learn:one-way-anova) en lugar de varias pruebas t.

## Cómo funciona

Hipótesis, con μ₁ y μ₂ las medias de los dos procesos:

- H₀: μ₁ − μ₂ = 0 (u otra diferencia declarada δ₀).
- H₁: μ₁ − μ₂ ≠ 0, o > 0, o < 0.

**Prueba de Welch** (varianzas desiguales, la opción por defecto):

```formula
t = (x̄₁ − x̄₂) / √(s₁²/n₁ + s₂²/n₂)
```

Sus grados de libertad salen de la fórmula de Welch–Satterthwaite y casi nunca son un número entero:

```formula
gl = (s₁²/n₁ + s₂²/n₂)² / [ (s₁²/n₁)²/(n₁ − 1) + (s₂²/n₂)²/(n₂ − 1) ]
```

El intervalo de confianza para la diferencia es (x̄₁ − x̄₂) ± t(1 − α/2, gl) × √(s₁²/n₁ + s₂²/n₂).

**Prueba agrupada** (supone varianzas iguales): combina las dos varianzas en sₚ² = [(n₁ − 1)s₁² + (n₂ − 1)s₂²]/(n₁ + n₂ − 2), usa el error estándar sₚ√(1/n₁ + 1/n₂) y n₁ + n₂ − 2 grados de libertad. Es un poco más potente cuando las desviaciones estándar de verdad son iguales, pero puede dar valores p engañosos cuando no lo son, sobre todo con tamaños de muestra distintos. La prueba de Welch pierde muy poco cuando las varianzas son iguales, así que es la opción más segura.

Supuestos: observaciones independientes dentro de cada grupo y entre grupos; cada grupo más o menos normal, o lo bastante grande (unos 15 o más por grupo) para que las medias se acerquen a la normal.

## Ejemplo

Una planta de electrónica opera dos máquinas de microsoldadura de alambre (bonders). Una ingeniera de procesos sospecha que el bonder B hace uniones más débiles. Jala 10 uniones del bonder A y 12 del bonder B y registra la fuerza de tensión en gramos-fuerza (gf):

| Bonder A (gf) | Bonder B (gf) |
| --- | --- |
| 9.3, 9.6, 10.0, 9.2, 9.4, 8.9, 9.9, 10.1, 9.8, 9.6 | 10.5, 9.2, 8.4, 9.0, 8.3, 9.3, 8.9, 7.5, 9.5, 7.3, 8.8, 9.3 |

```chart
{"type": "boxplot", "title": "Fuerza de tensión de la unión por bonder", "groups": [{"name": "Bonder A", "values": [9.3, 9.6, 10.0, 9.2, 9.4, 8.9, 9.9, 10.1, 9.8, 9.6]}, {"name": "Bonder B", "values": [10.5, 9.2, 8.4, 9.0, 8.3, 9.3, 8.9, 7.5, 9.5, 7.3, 8.8, 9.3]}], "yLabel": "Fuerza de tensión (gf)"}
```

| Grupo | N | Media | Desv. est. |
| --- | --- | --- | --- |
| Bonder A | 10 | 9.580 | 0.382 |
| Bonder B | 12 | 8.833 | 0.875 |

Prueba de Welch, bilateral, α = 0.05:

- Diferencia: 9.580 − 8.833 = 0.747 gf.
- Error estándar: √(0.382²/10 + 0.875²/12) = 0.280.
- t = 0.747/0.280 = 2.67.
- gl = 15.61 con la fórmula de Welch–Satterthwaite.
- Valor p = 0.017.
- t(0.975, 15.61) = 2.124, así que el IC de 95% para μ_A − μ_B es 0.747 ± 2.124 × 0.280 = 0.15 a 1.34 gf.

Como comparación, la prueba agrupada da sₚ = 0.698, t = 2.50 con 20 gl, p = 0.021 y un IC de 95% de 0.12 a 1.37 gf. La conclusión es la misma aquí, pero la versión agrupada reclama 20 grados de libertad que no tiene, porque la desviación estándar del bonder B es más del doble de la del A.

## Cómo interpretar los resultados

### En palabras sencillas

Las uniones de la Soldadora B son más débiles en promedio por unos 0.75 gf. El valor p, la probabilidad de una diferencia así de grande si ambas soldadoras hicieran en realidad uniones igual de fuertes, es 0.017, así que los datos dan buenas razones para concluir que las soldadoras difieren. La diferencia real probablemente está entre 0.15 y 1.34 gf, así que su tamaño no está bien precisado; más uniones lo afinarían. La Soldadora B además se dispersa más del doble que la Soldadora A, y sus dos uniones más débiles son las que amenazan una especificación de tracción mínima. Compara los ajustes y los registros de mantenimiento de las dos soldadoras, y luego confirma un arreglo con una muestra nueva.

### Los detalles

- **El valor p** de 0.017 está debajo de 0.05: los bonders difieren en la fuerza media de tensión. Las uniones del bonder B son más débiles en promedio.
- **El intervalo** pone la diferencia entre 0.15 y 1.34 gf. El extremo inferior es pequeño; el superior es más de tres veces la desviación estándar del bonder A. Más datos afinarían la estimación.
- **Mira también la dispersión.** El bonder B no solo está más bajo, también es mucho más variable, y sus dos uniones más débiles (7.3 y 7.5 gf) son las que crean el riesgo de no cumplir una especificación de tensión mínima. Revisa la dispersión formalmente con la [prueba de 2 varianzas](learn:two-variances-test) y busca la causa (desgaste del capilar, fuerza de unión o potencia ultrasónica).
- **Actúa sobre la pregunta de ingeniería.** El siguiente paso probable es comparar los ajustes y los registros de mantenimiento de los dos bonders, y luego confirmar una corrección con una muestra nueva.

## Errores comunes

- **Usar la prueba de 2 muestras con datos pareados.** Si las mismas piezas o los mismos pacientes se miden dos veces, el emparejamiento elimina la variación entre piezas; ignorarlo desperdicia potencia.
- **Usar por costumbre la prueba agrupada.** Cuando las desviaciones estándar y los tamaños de grupo son distintos, el valor p agrupado puede estar muy equivocado. La prueba de Welch evita el problema.
- **Hacer muchas pruebas t entre varios grupos.** Cada prueba tiene 5% de riesgo de falsa alarma, y los riesgos se suman. Usa ANOVA con comparaciones múltiples.
- **Comparar medias e ignorar las colas.** En tensión de unión, presión de ruptura u otras características con especificación mínima, un grupo con buena media y mucha dispersión puede ser el peor.

## Preguntas frecuentes

### ¿Uso la prueba de Welch o la agrupada?

La de Welch, a menos que tengas razones fuertes para creer que las desviaciones estándar son iguales. La prueba de Welch es casi igual de potente cuando son iguales y mucho más confiable cuando no lo son.

### ¿Por qué los grados de libertad no son un número entero?

La fórmula de Welch–Satterthwaite aproxima la distribución del estadístico t cuando las varianzas difieren, y la distribución t que mejor se ajusta suele tener gl fraccionarios. La distribución t está definida para cualquier gl positivo, así que no es un problema.

### ¿Y si mis datos no son normales?

Con 15 a 20 o más por grupo, la prueba es robusta a una asimetría moderada. Con muestras pequeñas y asimétricas o con valores atípicos, usa la [prueba de Mann–Whitney](learn:mann-whitney-test), que compara los grupos por rangos.

### ¿Cuántas muestras por grupo necesito?

Depende de la diferencia que quieras detectar y de la dispersión. Consulta [tamaño de muestra para t de 2 muestras](learn:sample-size-2-sample-t).
