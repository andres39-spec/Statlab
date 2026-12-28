---
title: Análisis discriminante lineal: clasificar piezas o lotes
description: Cómo el análisis discriminante lineal construye funciones que asignan observaciones a grupos conocidos, cómo validarlas y cómo clasificar un lote nuevo.
slug: analisis-discriminante
category: multivariate
tools: stat.multivariate.discriminant
related: binary-logistic-regression, cluster-observations, principal-components, decision-tree
updated: 2026-12-27
---

El **análisis discriminante** usa mediciones de observaciones cuyo grupo ya conoces, como lotes buenos y malos, para construir una regla que asigne observaciones nuevas a un grupo. El **análisis discriminante lineal** (LDA) supone que cada grupo se distribuye como una normal multivariada con la misma matriz de covarianza, y da una función lineal por grupo; una observación nueva va al grupo cuya función da el valor más alto. También muestra qué mediciones separan los grupos y qué tan bien.

## En palabras sencillas

El análisis discriminante aprende de casos pasados cuyo resultado ya conoces, como lotes de resina que corrieron bien y lotes que causaron piezas incompletas, y construye una regla que clasifica un caso nuevo en un grupo o en el otro a partir de sus mediciones. Es como un inspector con experiencia que, tras ver muchos lotes buenos y malos, sabe por la fluidez y la humedad de un lote hacia dónde va a ir probablemente. También muestra qué mediciones distinguen a los grupos.

## Cuándo usarlo

- Sabes por experiencia qué lotes pasados corrieron bien y cuáles dieron problemas, y tienes resultados de inspección de entrada de todos.
- Quieres una regla para filtrar lotes, piezas o batches nuevos antes de que lleguen a producción.
- Quieres saber qué combinación de mediciones separa mejor dos o más grupos.
- Tienes pocos predictores numéricos y grupos con dispersión parecida; con muchos predictores o dispersiones muy distintas, considera la [regresión logística](learn:binary-logistic-regression) o el análisis discriminante cuadrático.

## Cómo funciona

Para cada grupo g, calcula el vector de medias x̄_g. Combina las matrices de covarianza dentro de los grupos en una sola matriz S, ponderando cada una por sus grados de libertad. La **función discriminante lineal** del grupo g es:

```formula
f_g(x) = x̄_gᵀ S⁻¹ x − ½ x̄_gᵀ S⁻¹ x̄_g  (+ ln p_g con probabilidad previa p_g)
```

Una observación nueva x va al grupo con la mayor f_g(x). Con probabilidades previas iguales, como aquí, el término ln p_g es el mismo para todos los grupos y no cambia ninguna decisión. Es lo mismo que elegir el grupo cuya media está más cerca en **distancia de Mahalanobis**, una distancia que toma en cuenta la dispersión y la correlación de las mediciones:

```formula
D²_g(x) = (x − x̄_g)ᵀ S⁻¹ (x − x̄_g)
```

Las probabilidades posteriores salen de esas distancias: con dos grupos y probabilidades previas iguales, P(g | x) = exp(−D²_g/2) / Σ exp(−D²_h/2).

Para evaluar la regla, clasifica los datos con los que se construyó. Esa tasa de **resustitución** es optimista, porque cada observación ayudó a construir la regla. La **validación cruzada dejando uno fuera** quita cada observación por turno, reconstruye la regla con las demás y clasifica la que quitó, lo que da una tasa de error más honesta.

## Cómo hacerlo en StatLab

Pon una fila por lote, pieza o carga, con su grupo conocido en una columna y sus mediciones en otras. Elige **Estadísticas › Multivariado › Análisis discriminante**, escoge la columna de grupos conocidos (de 2 a 20, números o texto) y de 1 a 50 predictores numéricos, y después:

- la **Regla**: lineal, o cuadrática, que da a cada grupo su propia matriz de covarianza y necesita más filas;
- **Qué tan común es cada grupo**: todos por igual, como en estas filas, o probabilidades tuyas;
- la **Validación cruzada**, marcada salvo que la quites, que juzga cada fila con la regla de todas las demás.

Para clasificar algo nuevo, escribe sus mediciones en una fila y deja vacío su grupo: StatLab lo pone en un grupo, con la probabilidad de cada uno, y avisa cuando no se parece a ninguno. También da la tabla de los grupos verdaderos frente a los que da la regla, con y sin validación cruzada, las distancias al cuadrado entre los grupos, las funciones lineales, cada fila puesta en otro grupo con sus probabilidades (todas las filas, si lo pides) y un mapa de las filas en los ejes discriminantes.

Dos convenciones que conviene saber al comparar con otro software. Las constantes de las funciones lineales incluyen ln p_g, como las del software de calidad habitual; algunos libros lo dejan fuera. La validación cruzada es exacta: se quita la influencia de cada fila en la media de su grupo y en la matriz de covarianza, y las probabilidades previas se quedan como están. StatLab no elige predictores paso a paso.

## Ejemplo

Una planta de moldeo sospecha que algunos lotes de resina causan piezas incompletas (tiros cortos). De los últimos 20 lotes tiene el índice de fluidez de entrada (MFI, g/10 min) y la humedad (ppm), y sabe cuáles 10 lotes corrieron bien y cuáles 10 causaron tiros cortos.

| Buenos: MFI | Humedad | Tiros cortos: MFI | Humedad |
| --- | --- | --- | --- |
| 13.1 | 650 | 11.3 | 820 |
| 11.6 | 650 | 12.2 | 1010 |
| 12.8 | 740 | 10.2 | 410 |
| 12.9 | 520 | 11.2 | 790 |
| 12.7 | 650 | 11.7 | 850 |
| 12.9 | 600 | 10.7 | 1140 |
| 12.4 | 490 | 12.9 | 760 |
| 12.9 | 530 | 12.0 | 920 |
| 12.3 | 610 | 10.3 | 740 |
| 12.3 | 480 | 11.6 | 850 |

Las medias de grupo son 12.59 g/10 min y 592 ppm para los lotes buenos, y 11.41 g/10 min y 829 ppm para los de tiros cortos. Las desviaciones estándar combinadas dentro de los grupos son 0.68 g/10 min y 148 ppm, con una correlación de 0.28.

Las funciones discriminantes lineales, con probabilidades previas iguales (cada constante incluye ln ½ = −0.69):

```formula
f_bueno = −172.22 + 27.680 · MFI − 0.00918 · Humedad
f_corto = −141.27 + 24.187 · MFI + 0.00626 · Humedad
```

Su diferencia, d = f_bueno − f_corto = −30.95 + 3.493 · MFI − 0.01544 · Humedad, es positiva para los lotes que parecen buenos. Más fluidez y menos humedad empujan un lote hacia el grupo bueno. La distribución de d en los dos grupos:

```chart
{"type": "boxplot", "title": "Puntuación discriminante según el resultado del lote", "groups": [{"name": "Buenos", "values": [4.78, -0.46, 2.34, 6.09, 3.38, 4.85, 4.8, 5.93, 2.6, 4.61]}, {"name": "Tiros cortos", "values": [-4.14, -3.93, -1.65, -4.02, -3.2, -11.17, 2.38, -3.23, -6.39, -3.55]}], "yLabel": "d = f_bueno − f_corto"}
```

**¿Qué tan bien clasifica?**

| Método | Correctos | Tasa |
| --- | --- | --- |
| Resustitución | 18 de 20 | 90% |
| Validación cruzada dejando uno fuera | 17 de 20 | 85% |

La resustitución clasifica mal un lote bueno (11.6, 650), de fluidez baja, y un lote de tiros cortos (12.9, 760), de fluidez alta. La validación cruzada además pierde el lote de tiros cortos con humedad muy baja (10.2, 410). Espera cerca de 85% de aciertos en lotes nuevos, no 90%.

**Llega un lote nuevo** con MFI de 12.0 y humedad de 700 ppm. Sus valores son f_bueno = −172.22 + 27.680 × 12.0 − 0.00918 × 700 = 153.51 y f_corto = 153.35. Se clasifica como bueno, pero apenas: la probabilidad posterior de bueno es 0.54. La planta decide secar más tiempo este lote antes de usarlo en lugar de confiar en un volado.

## Cómo interpretar los resultados

### En palabras sencillas

Los lotes buenos fluyen mejor y están más secos: en promedio 12.6 contra 11.4 de fluidez, y 592 contra 829 partes por millón de humedad. La regla clasifica bien 18 de los 20 lotes pasados, pero eso la favorece, porque se construyó con esos mismos lotes. Apartar cada lote por turno y clasificarlo con una regla construida con los demás da 17 de 20, así que espera acertar en cerca del 85% de los lotes nuevos. Un lote nuevo con fluidez 12.0 y humedad 700 sale bueno, pero solo con una probabilidad del 54%, casi un volado, así que la planta lo seca más tiempo antes de usarlo en lugar de confiar en la etiqueta.

### Los detalles

- **Usa la tasa de error con validación cruzada.** Es la estimación honesta de cómo le irá a la regla con lotes nuevos.
- **Mira las probabilidades posteriores, no solo la clase.** Un lote con 0.54 y otro con 0.99 reciben la misma etiqueta, pero merecen acciones distintas.
- **Lee con cuidado los coeficientes de la función diferencia.** Dependen de las unidades; los coeficientes estandarizados comparan las variables de forma justa.
- **Revisa qué grupos se confunden.** Con tres o más grupos, la tabla de clasificación muestra qué pares son difíciles de separar.

## Errores comunes

- **Reportar solo la tasa de resustitución.** Favorece a la regla, más aún con pocas observaciones y muchas variables.
- **Ignorar tamaños de grupo o costos distintos.** Si los tiros cortos son raros, o mucho más caros que un secado adicional, ajusta las probabilidades previas o el umbral de decisión.
- **Suponer covarianzas iguales a ciegas.** Si un grupo es mucho más disperso, el análisis discriminante cuadrático o la regresión logística pueden clasificar mejor.
- **Usarlo para encontrar grupos.** El LDA necesita grupos conocidos. Para descubrir grupos usa el [análisis de conglomerados](learn:cluster-observations).

## Preguntas frecuentes

### ¿Qué diferencia hay entre análisis discriminante y regresión logística?

Ambos clasifican en grupos. El LDA supone predictores normales con covarianzas iguales y es eficiente cuando eso se cumple. La regresión logística modela directamente la probabilidad del grupo, supone menos sobre los predictores y maneja con facilidad predictores categóricos.

### ¿Qué hace la probabilidad previa?

Mueve la frontera hacia el grupo más raro. Si solo el 10% de los lotes causa tiros cortos, usar probabilidades previas de 0.9 y 0.1 hace que la regla llame "tiro corto" a un lote solo cuando la evidencia es más fuerte.

### ¿Puede el LDA manejar más de dos grupos?

Sí. Cada grupo tiene su función, y una observación va al grupo con el valor más alto. Con k grupos hay hasta k − 1 direcciones discriminantes canónicas, que puedes graficar para ver la separación.

### ¿Cuántas observaciones necesito?

Varias veces más observaciones por grupo que predictores. Con 10 lotes por grupo y dos predictores, como aquí, la regla funciona pero sus coeficientes son aproximados; junta más lotes antes de depender de ella.
