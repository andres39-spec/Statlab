---
title: Prueba de equivalencia de 1 muestra (TOST) frente a un objetivo
description: Cómo la prueba de equivalencia de 1 muestra demuestra que una media está dentro de un margen del objetivo, con dos pruebas t unilaterales y un IC de 90%.
slug: prueba-de-equivalencia-de-1-muestra
category: hypothesis-tests
tools: stat.equivalence.one-sample
related: one-sample-t-test, equivalence-test-two-sample, equivalence-test-paired, confidence-intervals-explained, hypothesis-testing-explained
updated: 2026-12-02
---

La **prueba de equivalencia de 1 muestra** demuestra que la media de un proceso está lo bastante cerca de un objetivo: dentro de un margen de equivalencia que fijas de antemano, como 500 ± 2 mL. Invierte la carga de la prueba habitual. Una [prueba t de 1 muestra](learn:one-sample-t-test) parte de suponer que la media es igual al objetivo y pide evidencia de una diferencia; la prueba de equivalencia parte de suponer que la media está fuera del margen y pide evidencia de que está dentro. El método estándar es **TOST**, dos pruebas unilaterales (*two one-sided tests*).

## En palabras sencillas

La mayoría de las pruebas empiezan suponiendo que no hay diferencia y buscan evidencia de una. Eso no puede probar que un proceso está en el objetivo: no encontrar una diferencia puede significar solo que revisaste muy pocas piezas. Una prueba de equivalencia le da la vuelta a la pregunta. Empieza suponiendo que el promedio está fuera de un margen fijado de antemano, como 2 mL hacia cada lado de 500 mL, y pide a los datos evidencia de que está dentro. Si los datos dan esa evidencia, puedes decir que el proceso está lo bastante cerca.

## Cuándo usarla

- Necesitas demostrar que un proceso o material cumple un objetivo, no solo que no encontraste diferencia: después de mover una línea, cambiar un lote del proveedor o ajustar una llenadora.
- Un cliente o un protocolo de validación te pide demostrar que la media está dentro de un margen establecido.
- Una prueba t común dio un resultado "no significativo" y alguien quiere leerlo como "es igual". Esa lectura no es válida; una prueba de equivalencia sí lo es.

Para comparar dos grupos independientes, usa la [prueba de equivalencia de 2 muestras](learn:equivalence-test-two-sample); para dos mediciones sobre las mismas unidades, usa la [prueba de equivalencia pareada](learn:equivalence-test-paired).

## Cómo funciona

Elige un objetivo T y límites de equivalencia δ_L < 0 < δ_U, a partir de la ingeniería o del cliente, antes de juntar los datos. Las hipótesis son:

```formula
H₀: μ − T ≤ δ_L  o  μ − T ≥ δ_U        H₁: δ_L < μ − T < δ_U
```

TOST divide H₀ en dos pruebas t unilaterales, cada una al nivel α (por lo general 0.05), con n − 1 grados de libertad:

```formula
t_L = (x̄ − T − δ_L) / (s/√n)     p_L = P(T ≥ t_L)
t_U = (x̄ − T − δ_U) / (s/√n)     p_U = P(T ≤ t_U)
```

La media se declara equivalente cuando las dos pruebas rechazan, es decir, cuando el mayor de p_L y p_U es menor que α. La misma decisión en una imagen: hay equivalencia cuando el **intervalo de confianza de 90%** para μ − T queda completo dentro de (δ_L, δ_U). Es de 90% y no de 95% porque cada prueba unilateral gasta 5% en su propia cola; la tasa de error global sigue siendo 5%.

La prueba supone observaciones independientes de una distribución más o menos normal; con 10 o más observaciones tolera desviaciones moderadas de la normalidad, pero no un sesgo fuerte. Consulta [intervalos de confianza explicados](learn:confidence-intervals-explained) para el intervalo en sí.

## Ejemplo

Una línea de envasado de un limpiador de 500 mL se muda a una planta nueva. El acuerdo de calidad exige que el llenado medio esté dentro de ±2 mL de 500 mL. Después del arranque, el equipo pesa 15 botellas repartidas a lo largo del primer turno y convierte los pesos a volumen (mL):

| | | | | |
| --- | --- | --- | --- | --- |
| 499.7 | 501.3 | 501.9 | 501.8 | 502.9 |
| 500.0 | 501.2 | 500.0 | 498.6 | 499.6 |
| 500.7 | 499.3 | 500.3 | 502.0 | 501.2 |

Media x̄ = 500.70 mL, desviación estándar s = 1.188 mL, error estándar 0.3067 mL, 14 grados de libertad.

| Prueba | Hipótesis nula | t | P |
| --- | --- | --- | --- |
| Inferior | μ − 500 ≤ −2 | 8.80 | < 0.001 |
| Superior | μ − 500 ≥ +2 | −4.24 | < 0.001 (0.0004) |

El intervalo de confianza de 90% para μ − 500 es 0.70 ± 1.761 × 0.3067, de **0.16 a 1.24 mL**, completo dentro de −2 a +2 mL. El llenado es equivalente al objetivo dentro del margen acordado (p = 0.0004).

## Cómo interpretar los resultados

### En palabras sencillas

Las 15 botellas promedian 500.70 mL. El rango que atrapa el llenado promedio verdadero 90 veces de cada 100 va de 500.16 a 501.24 mL, completamente dentro de 498 a 502 mL, así que el llenado está en el objetivo dentro del margen acordado. El valor p, la probabilidad de datos así de cercanos si el promedio en realidad estuviera desviado 2 mL o más, es 0.0004. La línea sí llena unos 0.7 mL de más, una desviación real pero pequeña, que aún podrías recortar. Esto habla solo del promedio; las botellas individuales varían unos cuantos mL a su alrededor.

### Los detalles

- **Equivalente y distinto al mismo tiempo.** Una prueba t de 1 muestra de μ = 500 con los mismos datos da t = 2.28 y p = 0.039: la línea llena unos 0.7 mL de más, y ese corrimiento es real. También es pequeño frente al margen de 2 mL. Las dos afirmaciones son ciertas; la prueba de equivalencia responde la pregunta que hace el acuerdo de calidad.
- **El intervalo cuenta la historia.** El intervalo de 90% muestra qué tan lejos del objetivo podría estar la media: a lo más 1.24 mL arriba. Si el margen hubiera sido de ±1 mL, los mismos datos no alcanzarían para demostrar equivalencia.
- **La equivalencia de la media no es la conformidad de cada botella.** Con una desviación estándar de 1.19 mL, las botellas individuales se reparten unos cuantos mL alrededor de la media. Los límites de llenado por unidad son una pregunta de capacidad, no de equivalencia.
- **Las muestras pequeñas no pueden demostrar equivalencia.** Si el equipo se hubiera detenido en las primeras cuatro botellas, una prueba t contra 500 daría p = 0.10, "sin diferencia significativa", pero el intervalo de 90% iría de −0.02 a 2.37 mL y pasaría el límite superior. No significativo no es lo mismo que equivalente.

## Errores comunes

- **Elegir el margen después de ver los datos.** Los límites deben salir de la ingeniería, del cliente o de un protocolo, fijados de antemano.
- **Usar un intervalo de 95%.** Con TOST a α = 0.05, el intervalo que corresponde es de 90%. Uno de 95% hace la prueba más estricta de lo declarado.
- **Leer una prueba t no significativa como prueba de igualdad.** Puede significar solo que hay pocos datos, como muestra el caso de las cuatro botellas.
- **Ignorar cómo se tomaron los datos.** Quince botellas de un minuto de operación dicen poco de un turno completo. Reparte la muestra sobre las condiciones que cubre la afirmación.
- **Márgenes tan amplios que no significan nada.** Un margen debe ser la diferencia más grande que no tiene consecuencias prácticas, no lo que sea que pase.

## Preguntas frecuentes

### ¿Por qué la prueba de equivalencia usa un intervalo de confianza de 90%?

Porque TOST hace dos pruebas unilaterales, cada una al 5%. Las dos condiciones juntas corresponden a un intervalo bilateral de 90%, y la probabilidad de declarar equivalencia por error se queda en 5%.

### ¿Los límites pueden ser asimétricos?

Sí. Si el sobrellenado cuesta dinero pero el llenado insuficiente rompe una norma, los límites podrían ser −1 y +3 mL. Cada prueba unilateral usa su propio límite.

### ¿Cuántas muestras necesito?

Las suficientes para que el intervalo de 90% sea angosto frente al margen. Mientras más cerca de un límite esté la media real y mayor sea la desviación estándar, más datos necesitas. Consulta [cuántas muestras necesito](learn:how-many-samples).

### ¿Y si el resultado no es ni equivalente ni distinto?

Entonces los datos no alcanzan para decidir: el intervalo cruza un límite pero también incluye el objetivo. Junta más datos o acepta que la pregunta sigue abierta.
