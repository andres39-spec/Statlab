---
title: Estudio de estabilidad: cómo estimar la vida útil con regresión
description: Cómo un estudio de estabilidad fija la vida útil donde el límite de confianza al 95% de la regresión de valoración contra tiempo cruza la especificación.
slug: estudio-de-estabilidad
category: reliability
tools: stat.reliability.stability, stat.reliability.stability-worksheet
related: regression-analysis, fitted-line-plot, confidence-intervals-explained, general-linear-model
updated: 2026-12-27
---

Un **estudio de estabilidad** mide un atributo del producto, como la valoración (contenido) de un fármaco, la viscosidad de un adhesivo o la resistencia de un sellador, en varios momentos del almacenamiento, y estima la **vida útil**: el tiempo hasta el cual puedes confiar en que el producto promedio todavía cumple su especificación. El método estándar ajusta una recta del atributo contra el tiempo y busca dónde el límite de confianza unilateral de 95% para la media cruza el límite de especificación. El enfoque sigue la guía ICH Q1E, "Evaluation of Stability Data", que se usa en farmacéutica y se ha copiado en muchas otras industrias.

## En palabras sencillas

Los productos cambian en el anaquel: un medicamento pierde fuerza poco a poco, un pegamento se espesa poco a poco. Un estudio de estabilidad prueba un producto a varias edades y calcula su vida de anaquel, el tiempo hasta el cual puedes estar seguro de que el producto promedio todavía cumple su especificación. Ajusta una línea a cómo envejece el producto y, para ir a lo seguro, usa la orilla pesimista del rango donde podría estar esa línea, no la línea misma, como un conductor cuidadoso que planea el viaje con la lectura más baja del indicador de gasolina.

## Cuándo usarlo

- Debes fijar o confirmar una fecha de caducidad para un medicamento, un alimento, un reactivo, un adhesivo o un recubrimiento.
- Tienes mediciones de varios lotes en tiempos planeados (por ejemplo 0, 3, 6, 9, 12 y 18 meses).
- El atributo cambia de forma más o menos lineal con el tiempo, o se vuelve lineal después de una transformación.
- Necesitas decidir si los lotes se pueden combinar en una sola estimación de vida útil.

## Cómo funciona

**1. Ajusta la regresión.** Para cada lote, ajusta atributo = ordenada + pendiente × tiempo.

**2. Prueba si los lotes se pueden combinar.** Un análisis de covarianza compara tres modelos: pendientes y ordenadas separadas, pendiente común con ordenadas separadas, y una sola recta. La Q1E hace estas pruebas con un nivel de significancia de 0.25 en lugar de 0.05, para que una prueba con poca potencia no oculte diferencias reales entre lotes:

- Si las pendientes pueden diferir (p < 0.25), cada lote lleva su propia recta.
- Si las pendientes son iguales pero las ordenadas difieren, usa una pendiente común con ordenadas separadas.
- Si ambas son iguales, combina todos los datos en una sola recta.

**3. Busca dónde el límite de confianza cruza la especificación.** Para un límite inferior de especificación, calcula el límite inferior de confianza unilateral de 95% para la media en cada tiempo t. Para una sola recta con n puntos:

```formula
LIC(t) = ŷ(t) − t₀.₉₅,gl · s · √( 1/n + (t − t̄)² / Sxx )
```

donde s es la desviación estándar residual, Sxx = Σ(tᵢ − t̄)² y gl los grados de libertad residuales. La vida útil es el primer tiempo en que el límite llega a la especificación. Si los lotes conservan rectas separadas, calcúlala para cada uno y toma la más corta. Para un atributo que sube, como un producto de degradación, usa el límite superior contra un límite superior de especificación.

**4. Decide a quién representan los lotes.** Los pasos anteriores responden por los lotes que mediste: lotes **fijos**. Con seis o más, puedes tomarlos como una muestra **aleatoria** de todos los lotes por venir. El modelo tiene entonces una recta promedio, una varianza entre los niveles de los lotes y otra entre sus pendientes, estimadas por máxima verosimilitud restringida, y la vida útil es el tiempo hasta el cual un porcentaje dado de las unidades de cualquier lote, como 95%, sigue dentro de los límites. Esa respuesta depende de qué tan bien muestren unos cuantos lotes cuánto varían los lotes: en nuestras simulaciones de estudios de 3 a 10 lotes, se cumplió entre 91% y 93% de las vidas útiles calculadas con 95% de confianza.

## Cómo hacerlo en StatLab

1. Pon una fila por cada valor medido, con tres columnas: la respuesta, el tiempo de almacenamiento y el lote. Para planear un estudio nuevo, **Estadísticas › Confiabilidad/Supervivencia › Crear hoja de estudio de estabilidad…** escribe esas filas para los lotes y tiempos que indiques, con los lotes barajados dentro de cada tiempo para que ninguno se mida siempre primero, y una columna vacía para la respuesta.
2. Elige **Estadísticas › Confiabilidad/Supervivencia › Estudio de estabilidad…** y esas tres columnas. Indica si los lotes son aquellos para los que es la vida útil o una muestra de todos los lotes por venir.
3. Escribe el límite inferior, el superior o ambos. Con ambos, indica si la respuesta solo puede bajar o solo puede subir; si no, cada lado toma la mitad del error.
4. Deja vacío el porcentaje de las unidades para la media de cada lote, como hace la Q1E, o escribe uno, como 95, para el tiempo hasta el cual esa proporción de las unidades sigue dentro de los límites. El nivel de significancia para agrupar los lotes empieza en 0.25.

StatLab imprime las pruebas para agrupar los lotes con el modelo al que llevan, la recta de cada lote, el tiempo en que su media llega al límite y su vida útil, la más corta como la del estudio, el ajuste y el residuo de cada valor, y una gráfica de los lotes con la recta y el límite de confianza del lote que fija la vida útil. Para las tabletas de abajo, con un límite inferior de 95, da 25.13, 23.01 y 26.33 meses, así que 23.01 para el estudio.

## Ejemplo

Una planta fabrica una tableta con especificación de valoración de al menos 95.0% de lo declarado. Tres lotes de producción se almacenan en condiciones de largo plazo y se analizan a los 0, 3, 6, 9, 12 y 18 meses:

| Mes | 0 | 3 | 6 | 9 | 12 | 18 |
| --- | --- | --- | --- | --- | --- | --- |
| Lote 1 | 100.7 | 99.8 | 99.2 | 97.9 | 98.7 | 97.2 |
| Lote 2 | 100.0 | 99.7 | 98.9 | 98.0 | 97.9 | 96.2 |
| Lote 3 | 100.8 | 100.0 | 99.8 | 99.0 | 98.6 | 96.9 |

```chart
{"type": "lines", "title": "Valoración de tres lotes de tabletas durante el almacenamiento", "x": ["0", "3", "6", "9", "12", "18"], "series": [{"name": "Lote 1", "y": [100.7, 99.8, 99.2, 97.9, 98.7, 97.2]}, {"name": "Lote 2", "y": [100.0, 99.7, 98.9, 98.0, 97.9, 96.2]}, {"name": "Lote 3", "y": [100.8, 100.0, 99.8, 99.0, 98.6, 96.9]}, {"name": "Límite inferior", "y": [95, 95, 95, 95, 95, 95]}], "xLabel": "Meses de almacenamiento", "yLabel": "Valoración (% de lo declarado)"}
```

**Pruebas para combinar** (residual del modelo de rectas separadas: 12 grados de libertad):

| Prueba | F | p | Decisión con 0.25 |
| --- | --- | --- | --- |
| Pendientes iguales | 0.45 | 0.650 | Las pendientes se pueden combinar |
| Ordenadas iguales | 6.62 | 0.012 | Las ordenadas difieren |

Los lotes pierden valoración al mismo ritmo, pero el lote 2 empezó más bajo. El modelo es una pendiente común con ordenadas separadas:

| | Lote 1 | Lote 2 | Lote 3 |
| --- | --- | --- | --- |
| Ordenada (%) | 100.52 | 100.06 | 100.79 |
| Pendiente común | −0.2010% por mes (EE 0.0135) | | |

La desviación estándar residual es s = 0.339 con 14 grados de libertad, y t₀.₉₅,₁₄ = 1.761.

**Vida útil.** El límite inferior de 95% de la media de cada lote llega a 95.0% en:

| Lote | La media llega a 95.0% | El límite inferior llega a 95.0% |
| --- | --- | --- |
| 1 | 27.5 meses | 25.1 meses |
| 2 | 25.2 meses | 23.0 meses |
| 3 | 28.8 meses | 26.3 meses |

El lote 2 limita la vida útil a 23.0 meses. Por ejemplo, a los 24 meses la media pronosticada del lote 2 es 95.23%, pero su límite inferior es 94.78%, por debajo de la especificación. Si el equipo hubiera ignorado la prueba de ordenadas y combinado los 18 puntos en una sola recta, habría declarado 24.4 meses, sobrestimando la vida útil del lote más débil.

Los datos terminan a los 18 meses, así que 23 meses es una extrapolación. La Q1E limita cuánto se puede proponer más allá de los datos de largo plazo disponibles, y la declaración se confirma a medida que llegan los siguientes tiempos.

## Cómo interpretar los resultados

### En palabras sencillas

Los tres lotes pierden concentración al mismo ritmo, unos 0.2 puntos porcentuales al mes, pero el lote 2 empezó más bajo, así que es el que fija la vida de anaquel: 23 meses. Todavía se espera que su promedio esté arriba de 95% a los 24 meses, pero la orilla cautelosa de su rango ya está debajo, así que no se pueden afirmar 24 meses. Juntar los lotes en una sola línea habría afirmado 24.4 meses y exagerado el lote más débil. Las pruebas llegan hasta 18 meses, así que 23 meses es un pronóstico más allá de los datos: confírmalo conforme lleguen las pruebas posteriores.

### Los detalles

- **Revisa primero las decisiones de combinación.** Deciden qué recta, o qué lote, fija la vida útil.
- **Lee el límite de confianza, no la recta de la media.** La media cruza la especificación más tarde; la vida útil es donde la cruza el límite de confianza.
- **Mira los residuos.** Una curvatura, un tiempo atípico o un corrimiento analítico en una fecha de prueba pueden sesgar la pendiente.
- **Toma nota de la extrapolación.** Una vida útil más allá del último tiempo depende de que la recta siga siendo recta.

## Errores comunes

- **Usar 0.05 en las pruebas de combinación.** Con pocos lotes, las diferencias reales suelen tener valores p entre 0.05 y 0.25; combinarlas sobrestima la vida útil.
- **Usar un intervalo de predicción cuando la guía pide un límite de confianza para la media**, o al revés. Conoce cuál especifica tu protocolo.
- **Ajustar una recta a datos curvos.** Si el atributo baja rápido al principio y luego se estabiliza, transfórmalo o usa un modelo adecuado.
- **Mezclar condiciones de almacenamiento.** Los datos acelerados y los de largo plazo se analizan por separado.

## Preguntas frecuentes

### ¿Por qué la guía usa un nivel de significancia de 0.25?

Los estudios de estabilidad suelen tener tres lotes y pocos tiempos, así que las pruebas de combinación tienen poca potencia. Un nivel alto hace más difícil combinar lotes que de verdad son distintos, lo que protege contra una vida útil optimista.

### ¿Por qué unilateral?

La especificación es unilateral: solo una valoración baja es un problema. Un límite unilateral de 95% pone todo el 5% de riesgo de ese lado.

### ¿Y si el atributo puede moverse en ambas direcciones?

Para un atributo con límite inferior y superior que podría ir en cualquier sentido, como el pH, usa un intervalo bilateral de 95%, cada límite con la mitad del error, y toma el cruce más temprano. Si sabes que solo puede bajar, o solo puede subir, basta un límite unilateral de 95% de ese lado. StatLab pregunta cuál es el caso, y toma el intervalo bilateral si no indicas otra cosa.

### ¿En qué se diferencia StatLab del software de calidad habitual?

En tres cosas. Para la vida útil que mantiene un porcentaje de las unidades dentro de los límites, StatLab toma el límite exacto de la distribución t no central, y el software de calidad habitual toma cuantiles normales, que dan una vida útil algo más larga con pocos valores. Hace lo mismo con lotes aleatorios, con grados de libertad calculados a partir de las varianzas (los de Satterthwaite). Y da una vida útil aunque la pendiente no sea significativa, donde el software de calidad habitual no da ninguna: si el límite de confianza nunca llega a la especificación, la tabla lo dice. Con lotes fijos y sus medias, como en el ejemplo, los dos coinciden.

### ¿Puedo usar este método fuera de la farmacéutica?

Sí. Adhesivos, recubrimientos, reactivos, alimentos y baterías usan la misma idea: modelar el cambio con el tiempo y buscar dónde un límite de confianza cruza la especificación. Tu industria puede fijar su propio nivel de confianza y sus tiempos de prueba.
