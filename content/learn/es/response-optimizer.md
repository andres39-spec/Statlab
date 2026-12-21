---
title: Optimizador de respuesta: funciones de deseabilidad
description: Cómo el optimizador de respuesta usa las funciones de deseabilidad de Derringer y Suich para equilibrar varias respuestas, con un ejemplo de recubrimiento.
slug: optimizador-de-respuesta
category: regression
tools: stat.regression.optimizer
related: regression-analysis, response-surface-design, factorial-design, contour-plot, doe-explained
updated: 2026-12-02
---

El **optimizador de respuesta** encuentra los ajustes de los factores que mejor cumplen varias metas a la vez, a partir de modelos que ya ajustaste. Convierte cada respuesta en una deseabilidad entre 0 (inaceptable) y 1 (ideal), las combina en una deseabilidad compuesta y busca en el espacio de los factores los ajustes que la hacen más grande. El método es el enfoque de deseabilidad de Derringer y Suich (Journal of Quality Technology, 1980).

## En palabras sencillas

Los procesos reales rara vez tienen una sola meta. Un recubrimiento debe ser lo bastante grueso pero no demasiado, y adherirse lo más fuerte posible, y los ajustes que ayudan a una meta pueden dañar a otra. El optimizador de respuestas califica qué tan bien cumple cada resultado su meta, de 0 para inaceptable a 1 para ideal, combina las calificaciones en una sola y busca los ajustes que la hacen más alta, como elegir una casa sopesando a la vez precio, tamaño y trayecto.

## Cuándo usarlo

- Corriste un experimento diseñado, como un [diseño de superficie de respuesta](learn:response-surface-design) o un [diseño factorial](learn:factorial-design), y ajustaste un modelo para cada respuesta.
- Las respuestas jalan en direcciones distintas: más temperatura mejora la adherencia, pero deja el recubrimiento demasiado grueso.
- Necesitas un solo ajuste recomendado, con los valores predichos de cada respuesta, para confirmarlo con algunas corridas.
- Quieres ver cuánto cedes en una respuesta para ganar en otra.

El optimizador es tan bueno como los modelos que usa. Ajusta y revisa cada uno primero con el [análisis de regresión](learn:regression-analysis).

## Cómo funciona

**1. Una deseabilidad por respuesta.** A cada respuesta le das una meta y límites:

- **Maximizar**: un límite inferior L (abajo de él, d = 0) y un objetivo T (en él o arriba, d = 1).
- **Minimizar**: un objetivo T (en él o abajo, d = 1) y un límite superior U (arriba de él, d = 0).
- **Objetivo**: L, T y U; d sube de 0 en L a 1 en T y vuelve a 0 en U.

Entre los límites, d avanza en línea recta o en curva. Para una respuesta que se quiere maximizar:

```formula
d = ((ŷ − L) / (T − L))ʳ    para L ≤ ŷ ≤ T
```

Para un objetivo, el lado izquierdo usa ((ŷ − L)/(T − L))ʳ¹ y el derecho ((U − ŷ)/(U − T))ʳ². El exponente de forma r fija qué tan estricta es la meta: r = 1 es lineal, r > 1 exige estar cerca del objetivo para que d suba y r < 1 se conforma con estar más o menos cerca.

**2. Una deseabilidad compuesta.** Las deseabilidades individuales se combinan en una media geométrica ponderada, donde la importancia wᵢ dice cuánto cuenta cada respuesta:

```formula
D = (d₁^w₁ · d₂^w₂ · … · dₖ^wₖ)^(1 / Σwᵢ)
```

Como es un producto, D vale 0 en cuanto una sola respuesta es inaceptable. Un ajuste no puede compensar una respuesta reprobada con otra muy buena.

**3. Una búsqueda.** El optimizador evalúa D en la región del experimento (por lo general con una cuadrícula fina y una búsqueda local) y reporta los ajustes con la D más alta.

## Ejemplo

Una línea de acabado aplica pintura en polvo a soportes de acero. Un experimento varió la temperatura de curado (160 a 200 °C) y el tiempo de curado (10 a 20 min), y dio estos modelos en unidades codificadas, donde A y B van de −1 a +1 (A = (temperatura − 180)/20, B = (tiempo − 15)/5):

```formula
Espesor     = 24.0 + 3.0A + 2.0B + 0.8AB − 0.5A²
Adherencia  = 10.5 + 1.2A + 0.6B + 0.3AB − 0.9A² − 0.4B²
```

Las metas, con r = 1 e igual importancia:

| Respuesta | Meta | Inferior | Objetivo | Superior |
| --- | --- | --- | --- | --- |
| Espesor de película (µm) | Objetivo | 20 | 25 | 30 |
| Adherencia por arranque (MPa) | Maximizar | 8 | 12 | |

Una búsqueda sobre la región experimental (una cuadrícula, luego una búsqueda local y luego el óptimo exacto) encuentra el mejor compromiso en A ≈ 0.265 y B ≈ 0.109, es decir, unos 185.3 °C durante 15.5 min:

| Respuesta | Predicho | Deseabilidad |
| --- | --- | --- |
| Espesor | 25.00 µm | 1.000 |
| Adherencia | 10.82 MPa | 0.706 |
| D compuesta | | 0.840 |

El compromiso se ve claro si dejas el tiempo en 15.5 min y mueves la temperatura:

| Temperatura (°C) | 160 | 170 | 180 | 185 | 190 | 195 | 200 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Espesor (µm) | 20.62 | 22.54 | 24.20 | 24.94 | 25.61 | 26.23 | 26.78 |
| Adherencia (MPa) | 8.43 | 9.72 | 10.56 | 10.81 | 10.95 | 10.97 | 10.89 |
| D | 0.115 | 0.466 | 0.733 | 0.833 | 0.804 | 0.749 | 0.682 |

```chart
{"type": "lines", "title": "Deseabilidad contra temperatura de curado a 15.5 min", "x": ["160", "170", "180", "185", "190", "195", "200"], "series": [{"name": "d espesor", "y": [0.124, 0.507, 0.84, 0.988, 0.877, 0.754, 0.644]}, {"name": "d adherencia", "y": [0.107, 0.429, 0.639, 0.702, 0.737, 0.743, 0.721]}, {"name": "D compuesta", "y": [0.115, 0.466, 0.733, 0.833, 0.804, 0.749, 0.682]}], "xLabel": "Temperatura de curado (°C)", "yLabel": "Deseabilidad"}
```

La adherencia más alta que permite el modelo en toda la región, 11.32 MPa, se da a unos 196.7 °C y 20 min, donde la película mide 28.8 µm, casi fuera de rango. El optimizador cede medio megapascal de adherencia para mantener el espesor en el objetivo.

## Cómo interpretar los resultados

### En palabras sencillas

El mejor punto medio es de unos 185 grados por 15.5 minutos. Ahí la película queda justo en su objetivo de 25 micrómetros, una calificación perfecta, mientras que la adherencia llega a 10.8 MPa, una calificación de cerca de 0.71: la adherencia es donde el punto medio cede terreno. Es posible una adherencia mayor, unos 11.3 MPa cerca de 197 grados y 20 minutos, pero ahí la película queda casi demasiado gruesa. La calificación total se mantiene bastante alta de 180 a 190 grados, así que la variación ordinaria de temperatura es tolerable. Las predicciones son promedios, y los soportes individuales se dispersarán a su alrededor: corre unas cuantas piezas con el ajuste elegido antes de cambiar el proceso.

### Los detalles

- **Lee las deseabilidades individuales, no solo D.** D = 0.840 dice que el compromiso es bueno en conjunto; d = 0.706 para la adherencia dice que ahí es donde estás cediendo.
- **Revisa qué tan aguda es la cima.** En la tabla, D se mantiene arriba de 0.73 de 180 a 190 °C, frente a 0.833 cerca del óptimo. Una cima ancha significa que el proceso tolera la deriva normal de la temperatura; una aguda, que necesitas un control estrecho.
- **Las predicciones son medias.** En el óptimo, los soportes individuales siguen dispersos alrededor de 25 µm según la S del modelo. Si la dispersión importa, agrega la desviación estándar como respuesta a minimizar, o revisa que el intervalo de predicción quepa entre los límites.
- **Confirma con corridas reales.** Corre algunas piezas con el ajuste recomendado y compáralas con los valores predichos antes de cambiar el plan de control.

## Errores comunes

- **Optimizar fuera de la región experimental.** Los modelos se ajustaron de 160 a 200 °C; una recomendación a 215 °C es una adivinanza.
- **Fijar límites que premian lo imposible.** Si ningún ajuste alcanza el objetivo, todas las d se quedan bajas y D casi no distingue entre ajustes. Basa L, T y U en la especificación y en lo que el proceso puede dar.
- **Tratar D como una probabilidad.** Es una calificación para comparar ajustes, no la probabilidad de que las piezas cumplan la especificación.
- **Olvidar otras respuestas.** Un ajuste ideal para espesor y adherencia puede duplicar el costo de energía. Incluye en la optimización todas las respuestas que importan.
- **Usar modelos que no ajustan.** Un modelo que no captura una curvatura llevará al optimizador a la esquina equivocada. Revisa antes los residuos de cada modelo.

## Preguntas frecuentes

### ¿Qué es una buena deseabilidad compuesta?

No hay un umbral fijo. Una D cercana a 1 significa que todas las respuestas cumplen su objetivo; una D de 0.5 a 0.8 es un compromiso razonable cuando las metas chocan. Compara D entre ajustes candidatos en lugar de contra un número fijo.

### ¿Qué diferencia hay entre peso e importancia?

El exponente de forma r, al que a veces llaman peso, cambia qué tan rápido sube la deseabilidad de una respuesta hacia su objetivo. La importancia cambia cuánto cuenta esa respuesta en la compuesta. Aquí, darle a la adherencia el doble de importancia que al espesor no mueve el óptimo en absoluto, porque el mejor ajuste ya mantiene el espesor justo en el objetivo, donde su deseabilidad es 1 sea cual sea su importancia; solo cambia D, a 0.793.

### ¿Puede manejar factores categóricos?

Sí: evalúa D en cada nivel del factor categórico y se queda con el mejor. La recomendación nombra entonces un nivel, como un proveedor o un tipo de boquilla.

### ¿Por qué no solo superponer gráficas de contorno?

Puedes hacerlo, y con dos factores una [gráfica de contorno](learn:contour-plot) de cada respuesta es una buena verificación. El optimizador agrega un solo número para ordenar los ajustes y funciona con más factores de los que puedes graficar.
