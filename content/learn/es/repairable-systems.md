---
title: Análisis de sistemas reparables: modelo Crow-AMSAA y MCF
description: Cómo analizar fallas repetidas de máquinas reparables con el proceso de ley de potencia (Crow-AMSAA), una prueba de tendencia y la función media acumulada.
slug: sistemas-reparables
category: reliability
tools: stat.reliability.repairable
related: reliability-distribution-analysis, warranty-analysis, cox-regression, trend-analysis
updated: 2026-12-27
---

El **análisis de sistemas reparables** estudia la secuencia de fallas de una máquina que se repara y vuelve a servicio, como un compresor, una prensa o una flotilla de vehículos. La pregunta no es "¿cuánto falta para que falle?", sino "¿la tasa de fallas sube, baja o se mantiene, y cuántas reparaciones esperamos?". Las herramientas usuales son la **función media acumulada (MCF)**, una gráfica no paramétrica de reparaciones por sistema contra la edad, y el **proceso de ley de potencia**, también llamado modelo Crow-AMSAA.

## En palabras sencillas

Una máquina que se repara y vuelve a trabajar, como un compresor o una camioneta de reparto, falla una y otra vez a lo largo de su vida. La pregunta no es cuándo fallará, sino si sus fallas llegan más rápido, más lento o a un ritmo constante, como un auto viejo que visita el taller más cada año. Este análisis sigue la cuenta acumulada de reparaciones contra la edad, muestra la tendencia y pronostica cuántas reparaciones esperar después.

## Cuándo usarlo

- Una máquina o una flotilla tiene una bitácora de mantenimiento con las fechas u horas de operación de cada reparación.
- Quieres saber si un sistema se está desgastando (reparaciones cada vez más seguidas) o mejorando (crecimiento de confiabilidad después de correcciones).
- Necesitas pronosticar reparaciones, refacciones o tiempo muerto para el siguiente periodo.
- Quieres comparar dos flotillas, plantas o políticas de mantenimiento por su tasa de reparaciones.

## Cómo funciona

Una reparación suele dejar la máquina más o menos como estaba justo antes de la falla, no como nueva. Por eso los tiempos entre fallas no son valores independientes de una misma distribución, y ajustarles una Weibull es un error común. En su lugar se modela la **tasa de ocurrencia de fallas**, la intensidad u(t), en función de la edad t del sistema.

**Función media acumulada.** En una flotilla, la MCF a la edad t es el número promedio de reparaciones por sistema hasta t. En cada reparación, la MCF sube 1 dividido entre el número de sistemas que siguen en observación a esa edad. Una MCF recta indica una tasa estable; una curva que se dobla hacia arriba indica reparaciones cada vez más seguidas. No requiere ningún modelo.

**Proceso de ley de potencia (Crow-AMSAA).** El número esperado de fallas hasta la edad t y la intensidad son:

```formula
E[N(t)] = λ · t^β        u(t) = λ · β · t^(β − 1)
```

β > 1 indica deterioro, β < 1 indica mejora (crecimiento de confiabilidad) y β = 1 una tasa constante (un proceso de Poisson homogéneo). Para un sistema observado de 0 a T con fallas en t₁ … tₙ (datos truncados por tiempo), los estimadores de máxima verosimilitud son:

```formula
β̂ = n / Σ ln(T / tᵢ)        λ̂ = n / T^β̂
```

El estadístico 2n/β̂ sigue una distribución chi-cuadrada con 2n grados de libertad cuando β = 1, lo que da una prueba de tendencia y límites de confianza para β. Si la observación termina en la última falla y no en un tiempo fijo, usa tₙ como T y 2(n − 1) grados de libertad.

## Ejemplo

Una planta registra las reparaciones no programadas de un compresor de aire durante sus primeras 6,000 horas de operación. Las reparaciones ocurrieron a las:

1,850; 2,270; 2,890; 3,120; 3,130; 3,320; 3,570; 3,620; 3,640; 4,020; 4,410; 4,800; 4,880; 5,560; 5,980 horas.

Hay n = 15 reparaciones y el registro termina en T = 6,000 horas. La suma de ln(6000/tᵢ) es 7.517, así que:

```formula
β̂ = 15 / 7.517 = 2.00        λ̂ = 15 / 6000^2.00 = 4.34 × 10⁻⁷
```

La curva ajustada λt^β sigue de cerca el conteo observado:

```chart
{"type": "lines", "title": "Reparaciones acumuladas del compresor", "x": ["1850", "2270", "2890", "3120", "3130", "3320", "3570", "3620", "3640", "4020", "4410", "4800", "4880", "5560", "5980"], "series": [{"name": "Observado", "y": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]}, {"name": "Ajuste de ley de potencia", "y": [1.43, 2.16, 3.49, 4.07, 4.09, 4.61, 5.32, 5.47, 5.53, 6.75, 8.11, 9.61, 9.93, 12.89, 14.9]}], "xLabel": "Horas de operación en la reparación", "yLabel": "Reparaciones acumuladas"}
```

**¿Hay tendencia?** El estadístico es 2n/β̂ = 30 / 2.00 = 15.03, con 30 grados de libertad. La probabilidad de un valor tan bajo con una tasa constante es 0.0105, así que el valor p bilateral es 0.021. Un intervalo de confianza de 95% para β, con los cuantiles chi-cuadrada, va de 1.12 a 3.12. El compresor se está deteriorando. (La prueba de Laplace, otra prueba de tendencia común, da p = 0.072 con los mismos datos; es menos sensible a este tipo de tendencia.)

**¿Qué significa en la práctica?**

- El MTBF acumulado, 6,000 / 15 = 400 horas, describe el promedio pasado.
- La intensidad actual es u(6000) = 4.34 × 10⁻⁷ × 2.00 × 6000^1.00 = 0.0050 por hora, un MTBF instantáneo de unas 200 horas. Hoy la máquina falla el doble de seguido que su promedio de vida.
- Reparaciones esperadas en las siguientes 1,000 horas: λ(7000^β − 6000^β) = 5.4.

Eso apoya una decisión de reparación mayor: compara el costo de unas cinco reparaciones por cada 1,000 horas, y en aumento, con el costo de un overhaul o un reemplazo.

### Lo que imprime StatLab

**Estadísticas › Confiabilidad/Supervivencia › Sistemas reparables** recibe una fila por reparación, con las horas del compresor en ese momento, y una fila más con las 6,000 horas en que termina el registro, marcada *Fin* en una segunda columna. Imprime la forma, 2.00, con dos intervalos: uno del error estándar del modelo, de 1.20 a 3.31, y el exacto de arriba, de 1.12 a 3.12. La escala es θ = 1,544 horas, la edad a la que se espera una reparación, y λ = 1/θ^β. La tasa a las 6,000 horas también tiene un intervalo exacto: de 0.0021 a 0.0101 reparaciones por hora, o sea una reparación cada 99 a 477 horas, lo que muestra qué poco fijan 15 reparaciones el paso actual.

Junto a la prueba de MIL-HDBK-189 (la chi-cuadrada de 15.03) y la de Laplace da la de Anderson-Darling, p = 0.059 aquí, que también nota las reparaciones que se amontonan a la mitad del registro. Con varias máquinas dibuja su función media acumulada con sus límites, prueba si comparten una sola forma e imprime las pruebas de tendencia de dos maneras: combinadas, que dejan que cada máquina tenga su propia tasa, y sobre el tiempo total en prueba, que toma una sola tasa para todas. Con dos grupos dibuja la diferencia de sus funciones medias acumuladas y prueba si necesitan reparaciones por igual. Los límites de la función media acumulada usan la varianza de Lawless y Nadeau, que toma en cuenta que las máquinas difieren entre sí.

## Cómo interpretar los resultados

### En palabras sencillas

El compresor se está desgastando: las reparaciones llegan más rápido conforme envejece, una tendencia demasiado clara para ser azar. Ha promediado una reparación cada 400 horas desde nuevo, pero ahora falla cada 200 horas más o menos, el doble de seguido, y se esperan unas 5 reparaciones en las próximas 1,000 horas, y más después. Planea con el ritmo actual, no con el promedio de toda su vida, que se ve mejor de lo que la máquina está ahora. Compara el costo de unas cinco reparaciones por cada 1,000 horas, y subiendo, con el costo de una reparación mayor o de un compresor nuevo.

### Los detalles

- **Lee primero β.** Te da la dirección: desgaste (β > 1), mejora (β < 1) o estable (β ≈ 1). Revisa su intervalo de confianza antes de actuar.
- **Usa la intensidad actual, no el promedio acumulado.** En un sistema que se deteriora, el MTBF promedio desde nuevo es optimista.
- **Grafica los datos.** Una gráfica acumulada recta en escalas log-log apoya el modelo de ley de potencia; un cambio brusco de pendiente sugiere un evento, como un cambio de diseño o un operador nuevo.
- **En flotillas, empieza por la MCF.** Muestra el comportamiento promedio y la dispersión entre sistemas antes de ajustar cualquier modelo.

## Errores comunes

- **Ajustar una Weibull a los tiempos entre fallas.** Eso supone que cada reparación deja la máquina como nueva y que los intervalos son independientes, lo que oculta justo la tendencia que buscas.
- **Mezclar tiempo calendario y horas de operación.** Una máquina parada un mes no envejeció; usa horas de operación o ciclos cuando los tengas.
- **Juntar sistemas de edades distintas sin una MCF.** Las máquinas más viejas de la flotilla pueden dominar los conteos.
- **Contar el mantenimiento planeado como fallas.** Deja fuera los reemplazos programados o analízalos aparte.

## Preguntas frecuentes

### ¿Por qué se llama Crow-AMSAA?

Larry Crow aplicó el proceso de ley de potencia al crecimiento de confiabilidad durante las pruebas de desarrollo en la Army Materiel Systems Analysis Activity (AMSAA) del ejército de Estados Unidos. Las gráficas de crecimiento de Duane, anteriores, están muy relacionadas.

### ¿Qué diferencia hay entre un artículo reparable y uno no reparable?

Un artículo no reparable, como un rodamiento, falla una vez y se reemplaza; su distribución de vida se analiza con el [análisis Weibull](learn:reliability-distribution-analysis). Un sistema reparable, como el compresor que contiene ese rodamiento, sigue funcionando después de las reparaciones; se analiza su tasa de fallas según la edad.

### ¿Puede β ser menor que 1 en una máquina?

Sí. Durante un programa de desarrollo o depuración, cada corrección elimina una causa de falla y la intensidad baja. Eso es crecimiento de confiabilidad, y el mismo modelo lo sigue.

### ¿Cómo comparo dos flotillas?

Grafica sus MCF en los mismos ejes y mira su diferencia con sus límites de confianza: donde los límites no tocan el cero, las flotillas difieren. StatLab dibuja ambas cuando das una columna con los dos grupos, y prueba las curvas completas de una vez. También puedes ajustar el modelo de ley de potencia a cada una y comparar sus β y λ.
