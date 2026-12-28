---
title: ¿Cuántas muestras necesito? Tamaño de muestra para ingenieros
description: Cómo elegir el tamaño de muestra para pruebas, estimaciones, demostraciones y estudios de capacidad, con fórmulas, reglas rápidas, tablas y un ejemplo.
slug: cuantas-muestras-necesito
category: power
tools:
related: sample-size-2-sample-t, sample-size-for-estimation, sample-size-for-tolerance-intervals, hypothesis-testing-explained, cp-cpk-pp-ppk, sample-size-2-level-factorial-design
updated: 2026-12-02
---

**Cuántas muestras necesitas depende de la pregunta que haces.** Detectar una diferencia, estimar un valor con una precisión declarada, demostrar un requisito y construir una gráfica de control tienen cada uno su propia lógica, y cada uno necesita un número distinto. En todos los casos la respuesta depende de las mismas pocas cosas: cuánto varían las mediciones, qué tan chico es el efecto o qué tan estrecho el intervalo que te importa, y cuánto riesgo de equivocarte aceptas. Esta guía recorre cada tipo de pregunta con fórmulas, tablas y un ejemplo resuelto.

## En palabras sencillas

"¿Cuántas debo medir?" no tiene una sola respuesta, porque depende de lo que quieres aprender. Detectar una diferencia, fijar un valor con cierta precisión, demostrar que se cumple un requisito y armar una gráfica necesitan cada uno su propio número. En todos los casos lo mueven las mismas pocas cosas: cuánto varían las mediciones, qué tan pequeña es la diferencia o qué tan angosto el rango que te importa, y cuánto riesgo de una conclusión equivocada aceptas. Datos más ruidosos y preguntas más finas necesitan más muestras, como necesitar más cucharadas para juzgar una sopa salada de forma dispareja.

## Empieza por la pregunta

| Pregunta | Qué eliges | Dónde buscar |
| --- | --- | --- |
| ¿Hay una diferencia? | α, potencia, diferencia más chica que importa, σ | [t de 2 muestras](learn:sample-size-2-sample-t), [t de 1 muestra](learn:sample-size-1-sample-t), [proporciones](learn:sample-size-2-proportions), [ANOVA](learn:sample-size-one-way-anova) |
| ¿De qué tamaño es? | Nivel de confianza, margen de error, σ o p | [Tamaño de muestra para estimación](learn:sample-size-for-estimation) |
| ¿Casi todas las piezas cumplen el límite? | Cobertura, confianza | [Intervalos de tolerancia](learn:sample-size-for-tolerance-intervals) |
| ¿Qué factores importan? | Tamaño del efecto en unidades de σ, potencia | [Diseños factoriales](learn:sample-size-2-level-factorial-design), [diseños de cribado](learn:sample-size-plackett-burman-design) |
| ¿El proceso es estable y capaz? | Sobre todo convención, más la precisión del índice | Abajo |

## Detectar una diferencia: potencia

Una prueba puede cometer dos errores: encontrar una diferencia que no existe (probabilidad α, normalmente 0.05) y no ver una que sí existe (probabilidad β). La **potencia** es 1 − β, la probabilidad de detectar una diferencia de cierto tamaño. Para dimensionar una prueba declaras cuatro cosas: α, la potencia que quieres (80% o 90% son comunes), la diferencia más chica δ que importaría y la desviación estándar σ. Solo importa la razón d = δ/σ.

Para pruebas t con α = 0.05, bilaterales, calculadas con la distribución t no central:

| d = δ/σ | 1 muestra o pareada, 80% de potencia | 2 muestras (por grupo), 80% de potencia | 1 muestra, 90% de potencia | 2 muestras (por grupo), 90% de potencia |
| --- | --- | --- | --- | --- |
| 0.5 | 34 | 64 | 44 | 86 |
| 1.0 | 10 | 17 | 13 | 23 |
| 1.5 | 6 | 9 | 7 | 11 |
| 2.0 | 5 | 6 | 5 | 7 |

```chart
{"type": "lines", "title": "Tamaño de muestra para 80% de potencia, α = 0.05, según el tamaño del efecto", "x": ["0.5", "1.0", "1.5", "2.0"], "series": [{"name": "t de 2 muestras (por grupo)", "y": [64, 17, 9, 6]}, {"name": "t de 1 muestra o pareada", "y": [34, 10, 6, 5]}], "xLabel": "Diferencia a detectar, d = δ/σ", "yLabel": "Tamaño de muestra"}
```

De la aproximación normal salen dos reglas rápidas, para 80% de potencia con α = 0.05:

```formula
t de 2 muestras, por grupo:   n ≈ 16 / d²
t de 1 muestra o pareada:     n ≈ 8 / d²
```

Con d = 0.5 dan 64 y 32, contra los valores exactos 64 y 34. Las reglas también muestran la lección principal: n crece con 1/d², así que **reducir a la mitad la diferencia que quieres detectar multiplica por cuatro el tamaño de muestra**.

Las proporciones necesitan muchas más unidades que las mediciones. Detectar una baja en la tasa de desperdicio de 6% a 3% con 80% de potencia toma unas 750 piezas por grupo, porque un resultado pasa/no pasa lleva mucha menos información que un valor medido. Consulta [tamaño de muestra para 2 proporciones](learn:sample-size-2-proportions); cuando puedas, mide la característica en lugar de contar defectos.

## Estimar un valor: precisión

Cuando la meta es un número con un margen de error conocido E y no una respuesta de sí o no, el tamaño de muestra sale del ancho del [intervalo de confianza](learn:confidence-intervals-explained):

```formula
Media:        n ≈ ( z σ / E )²             (z = 1.96 para 95%)
Proporción:   n ≈ z² p (1 − p) / E²
```

Algunos ejemplos con 95%:

- **Una media dentro de ±0.25σ:** (1.96/0.25)² = 61.5, o sea 62 con σ conocida; con σ estimada (t), 64.
- **Una desviación estándar dentro de ±20%:** unos 70 valores.
- **Una proporción dentro de ±3 puntos porcentuales,** sin idea de la tasa (p = 0.5): 1,068.

## Demostrar un requisito

Clientes y normas suelen pedir que demuestres que se cumple un requisito con cierta confianza, con una prueba pasa/no pasa sin fallas permitidas. Si las n unidades pasan, demostraste una confiabilidad (o una fracción conforme) R con confianza C cuando

```formula
n ≥ ln(1 − C) / ln(R)
```

| Demostrar | Confianza | Unidades, cero fallas |
| --- | --- | --- |
| 90% | 90% | 22 |
| 95% | 95% | 59 |
| 99% | 95% | 299 |

Con datos medidos y una distribución normal, un [intervalo de tolerancia](learn:sample-size-for-tolerance-intervals) puede hacer el mismo tipo de afirmación con muchas menos unidades, pero solo si el modelo normal se sostiene.

## Capacidad de proceso: ¿qué tan seguro es el índice?

Un índice de capacidad calculado con una muestra es una estimación, y es menos preciso de lo que la mayoría espera. Un error estándar aproximado para Cpk (aproximación de Bissell) es

```formula
EE(Ĉpk) ≈ √( 1/(9n) + Ĉpk² / (2(n − 1)) )
```

Para un Cpk estimado de 1.33, los intervalos aproximados de 95% de confianza son:

| n | Intervalo de 95% para Cpk | Límite inferior de 95% (unilateral) |
| --- | --- | --- |
| 30 | 0.97 a 1.69 | 1.03 |
| 50 | 1.05 a 1.61 | 1.10 |
| 100 | 1.13 a 1.53 | 1.17 |
| 200 | 1.19 a 1.47 | 1.21 |

Con 30 piezas, un 1.33 reportado es compatible con un Cpk real menor que 1.0. Por eso los estudios de capacidad suelen usar 100 valores o más, reunidos durante el tiempo suficiente para incluir las fuentes normales de variación. Consulta [Cp, Cpk, Pp y Ppk](learn:cp-cpk-pp-ppk).

## Convenciones para gráficas y sistemas de medición

Algunos tamaños de muestra los fija la práctica establecida y no un cálculo de potencia:

- **Gráficas de control:** los límites suelen calcularse con 20 a 25 subgrupos (o con un número parecido de valores individuales en una gráfica de individuales) y se recalculan cuando hay más datos. Consulta [cómo elegir una gráfica de control](learn:choosing-a-control-chart).
- **R&R del sistema de medición:** un arreglo común es 10 piezas, 3 operadores y 2 o 3 ensayos cada uno. Más piezas mejoran la estimación de la variación entre piezas más que ensayos extra. Consulta [análisis del sistema de medición](learn:measurement-system-analysis-explained).

Son puntos de partida; revisa lo que pide tu cliente o tu norma.

## Ejemplo resuelto

Una planta está calificando a un segundo proveedor de un soporte moldeado. La propiedad crítica es la resistencia a la tensión, con σ ≈ 8 MPa según los datos del proveedor actual. Una baja de 4 MPa en la resistencia media importaría. El plan es una prueba t de 2 muestras con α = 0.05.

- **Diferencia en unidades de σ:** d = 4/8 = 0.5.
- **Tamaño de muestra:** 64 soportes por proveedor para 80% de potencia, 86 para 90%.
- **Lo que habría dado la primera propuesta:** el equipo de compras había ofrecido 20 soportes de cada proveedor. Con 20 por grupo, la potencia para detectar 4 MPa es solo 34%: dos de cada tres veces, una baja real de 4 MPa pasaría sin verse.
- **Lo que pueden detectar 20 por grupo:** con 80% de potencia, una diferencia de 0.91σ, unos 7.3 MPa.

El equipo elige 64 por proveedor, tomados de al menos tres lotes de resina y repartidos en dos semanas para que la σ de la prueba se parezca a la σ de producción. También agrega al reporte el intervalo de confianza de la diferencia de medias, para que un "no hay diferencia significativa" pueda leerse contra los 4 MPa que importan.

## Consejos prácticos

- **Obtén σ de datos reales** cercanos a las condiciones del estudio: una gráfica de control, un estudio anterior o un piloto corto. El tamaño de muestra crece con σ², así que una σ de planeación 20% baja da una muestra cerca de 36% más chica de lo necesario.
- **Muestrea para representar aquello sobre lo que quieres concluir.** Sesenta y cuatro piezas consecutivas de una hora hablan de esa hora.
- **Planea las pérdidas.** Agrega unas cuantas unidades por muestras dañadas o mediciones fallidas.
- **Si n está fijo, voltea la pregunta.** Calcula la diferencia más chica que puede detectar la muestra disponible, y dilo en el reporte.
- **Reduce el ruido cuando puedas.** El pareo, los bloques y un mejor sistema de medición achican σ, y con ella el tamaño de muestra.

## Preguntas frecuentes

### ¿30 es un tamaño de muestra mágico?

No. Cerca de 30 la distribución t se parece a la normal, y de ahí viene la creencia, pero 30 no garantiza ni potencia ni precisión. Un Cpk de 30 piezas, por ejemplo, tiene un intervalo de 95% de cerca de ±0.36 alrededor de 1.33.

### ¿Importa el tamaño del lote o de la población?

Solo cuando la muestra es una fracción grande de un lote finito, a grandes rasgos más de 10%. Si no, el tamaño de muestra necesario es el mismo para un lote de 5,000 o de 5 millones.

### ¿Qué hago si no me alcanza para el tamaño de muestra?

Reporta la diferencia que el estudio puede detectar, considera un diseño pareado o por bloques para reducir σ, o haz el estudio por etapas y detente antes si la respuesta ya es clara, con un método diseñado para pruebas secuenciales.

### ¿Planeo para 80% o 90% de potencia?

80% es el mínimo usual. Elige 90% cuando no ver una diferencia real sale caro, por ejemplo cuando un resultado de "no hay diferencia" va a aprobar un proveedor o un cambio de proceso. En una prueba t de 2 muestras, pasar de 80% a 90% de potencia agrega cerca de un tercio al tamaño de muestra: de 64 a 86 por grupo con d = 0.5.

### ¿Por qué mi cálculo da una fracción?

Los tamaños de muestra siempre se redondean hacia arriba. La potencia con la n redondeada queda un poco por encima de la meta.
