---
title: MANOVA: análisis de varianza multivariado y lambda de Wilks
description: Cómo el MANOVA prueba varias respuestas correlacionadas a la vez, cómo leer la lambda de Wilks y las otras pruebas, y qué ve que los ANOVA separados no.
slug: manova
category: anova
tools: stat.anova.manova
related: one-way-anova, general-linear-model, discriminant-analysis, principal-components, mixed-effects-model
updated: 2026-12-26
---

El **MANOVA** (análisis de varianza multivariado) compara las medias de los grupos en dos o más respuestas al mismo tiempo. En lugar de preguntar "¿los grados difieren en resistencia?" y luego "¿difieren en elongación?", hace una sola pregunta: ¿los grados difieren en el par (resistencia, elongación)? Como usa la correlación entre las respuestas, puede detectar diferencias que ningún ANOVA de una sola respuesta ve, y controla la tasa global de falsas alarmas con una sola prueba.

## En palabras sencillas

A veces los grupos no difieren en una sola propiedad sino en el equilibrio entre dos. Esta prueba compara grupos en dos o más resultados a la vez, como la resistencia y el estiramiento, y hace una sola pregunta: ¿los grupos difieren en el par? Es como juzgar un platillo por su sabor y su textura juntos: dos platillos pueden calificar igual en cada uno por separado y aun así ser claramente distintos en cómo se combinan los dos. Una sola prueba combinada también mantiene bajo control el riesgo total de una falsa alarma.

## Cuándo usarlo

- Cada unidad da varias mediciones relacionadas: resistencia y elongación, largo y ancho, dos dimensiones de la misma característica, varias propiedades de un lote.
- Las respuestas están correlacionadas, así que las pruebas por separado cuentan dos veces la información compartida y no ven diferencias en las combinaciones.
- Quieres una prueba global antes de mirar cada respuesta, para que la probabilidad de una falsa alarma se quede en 5% en lugar de crecer con cada respuesta adicional.

Para una sola respuesta, usa el [ANOVA de un factor](learn:one-way-anova) o el [modelo lineal general](learn:general-linear-model). Para encontrar la combinación de respuestas que separa los grupos y usarla para clasificar unidades nuevas, consulta el [análisis discriminante](learn:discriminant-analysis). Para resumir muchas respuestas correlacionadas sin grupos, consulta [componentes principales](learn:principal-components).

## Cómo funciona

El ANOVA de un factor divide la variación de una respuesta en sumas de cuadrados entre grupos y dentro de grupos. El MANOVA hace lo mismo con matrices. Con p respuestas y g grupos, la matriz **H** (de la hipótesis) contiene las sumas de cuadrados y productos cruzados entre grupos, y la matriz **E** (del error) las de dentro de los grupos. Las diagonales son las sumas de cuadrados del ANOVA de siempre; los elementos fuera de la diagonal llevan las correlaciones.

El estadístico más común es la **lambda de Wilks**, la parte de la varianza generalizada que los grupos dejan sin explicar:

```formula
Λ = det(E) / det(E + H)
```

Λ está cerca de 1 cuando las medias de los grupos son iguales y cerca de 0 cuando están muy separadas en relación con la dispersión dentro de los grupos. Para dos respuestas hay una prueba F exacta:

```formula
F = [(1 − √Λ) / √Λ] · (N − g − 1) / (g − 1),   con 2(g − 1) y 2(N − g − 1) grados de libertad
```

Otros tres estadísticos salen de los valores propios λᵢ de E⁻¹H: la **traza de Pillai** V = Σ λᵢ/(1 + λᵢ), la **traza de Hotelling–Lawley** U = Σ λᵢ y la **raíz más grande de Roy** λ₁. La lambda de Wilks es Π 1/(1 + λᵢ). Con dos grupos los cuatro dan el mismo valor p; en otro caso difieren un poco. La traza de Pillai es la más robusta cuando los supuestos son dudosos.

Los supuestos son los del ANOVA extendidos a varias respuestas: unidades independientes, respuestas más o menos normales multivariadas dentro de cada grupo y matrices de covarianza parecidas entre grupos. Los grados de libertad dentro de los grupos (N − g) deben superar el número de respuestas y, en la práctica, cada grupo debería tener más unidades que respuestas.

## Cómo hacerlo en StatLab

Pon una fila por pieza o lote, con una columna por respuesta y una por factor. Elige **Estadísticas › ANOVA › MANOVA**, escoge de 2 a 20 **Respuestas**, al menos una columna en **Factores** (texto o números tomados como grupos, hasta 50 niveles cada una) y, si una cantidad medida también mueve las respuestas, las **Covariables**. Los **Términos** son **Efectos principales**, **Interacciones de dos factores** o **Factorial completo**, como en el modelo lineal general. Las filas con un valor faltante en cualquier columna usada se dejan fuera.

Para cada término StatLab da la lambda de Wilks, la traza de Lawley-Hotelling, la traza de Pillai y la raíz mayor de Roy, cada una con su F, sus grados de libertad y si esa F es exacta, y los números s, m y n detrás de ellas; los valores y vectores propios de E⁻¹H, las combinaciones de las respuestas que separan los niveles; las matrices H y E y las correlaciones parciales del error; el análisis de varianza de cada respuesta; y las medias ajustadas, con cada par de niveles de un factor comparado con la T² de Hotelling y el ajuste de Bonferroni.

Tres cosas difieren del software de calidad habitual. Cuando s = 2, solo la F de Wilks es exacta, así que StatLab llama aproximadas a las otras dos. También da una F para la raíz de Roy, que es una cota superior (su valor p es una cota inferior), donde otros te remiten a una gráfica. Y escala cada vector propio para que su combinación tenga una desviación estándar de 1 dentro de los grupos, como en el ejemplo de abajo, donde otros lo escalan √ν veces más corto (ν son los grados de libertad del error); la dirección es la misma.

## Ejemplo

Un moldeador compara tres grados de ABS para un clip de ajuste a presión. Moldea seis probetas de tensión de cada grado en orden aleatorio y mide la resistencia a la tensión (MPa) y la elongación a la ruptura (%):

| Grado | Resistencia (MPa) | Elongación (%) |
| --- | --- | --- |
| A | 53.4, 49.9, 49.8, 54.2, 51.1, 53.8 | 19.4, 16.4, 15.6, 19.3, 17.1, 17.2 |
| B | 49.7, 52.5, 53.9, 51.8, 54.1, 54.9 | 13.9, 15.7, 18.0, 14.9, 17.0, 17.6 |
| C | 52.1, 48.5, 51.0, 51.8, 49.5, 51.9 | 17.2, 14.4, 19.3, 18.5, 17.9, 19.8 |

Los valores van en el mismo orden de probeta, así que la primera probeta del grado A tuvo 53.4 MPa y 19.4%. Las medias por grado son A (52.03, 17.50), B (52.82, 16.18) y C (50.80, 17.85). Dentro de un grado, las probetas más resistentes también se estiran más: la correlación combinada dentro de los grados es 0.81.

Los ANOVA de un factor por separado no encuentran nada:

| Respuesta | F (2, 15) | P |
| --- | --- | --- |
| Resistencia | 1.90 | 0.184 |
| Elongación | 1.59 | 0.236 |

Las matrices son E = [[49.02, 37.58], [37.58, 43.64]] y H = [[12.40, −9.65], [−9.65, 9.27]]. El MANOVA con las dos respuestas juntas:

| Prueba | Estadístico | F | GL | P |
| --- | --- | --- | --- | --- |
| Lambda de Wilks | 0.2944 | 5.90 | 4, 28 | 0.001 |
| Traza de Pillai | 0.7145 | 4.17 | 4, 30 | 0.008 |
| Traza de Hotelling–Lawley | 2.3668 | 7.69 | 4, 26 | < 0.001 |

La raíz más grande de Roy es 2.354 y concentra 99.5% de la separación, así que una sola combinación de las respuestas hace casi todo el trabajo. Escalada a una desviación estándar de 1 dentro de los grados, esa combinación es 0.908·resistencia − 0.953·elongación, cercana a la resistencia menos la elongación.

```chart
{"type": "boxplot", "title": "Puntuación discriminante por grado de ABS", "groups": [{"name": "A", "values": [-0.74, -1.06, -0.39, 0.08, -0.64, 1.72]}, {"name": "B", "values": [1.14, 1.97, 1.05, 2.09, 2.18, 2.34]}, {"name": "C", "values": [0.18, -0.42, -2.82, -1.34, -2.85, -2.48]}], "yLabel": "Puntuación (0.908·resistencia − 0.953·elongación, centrada)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Vistos una propiedad a la vez, los tres grados parecen iguales en resistencia y en estiramiento. Vistos juntos, difieren con claridad, con solo cerca de 1 probabilidad en 1,000 de una diferencia así de clara por puro azar. Dentro de cada grado, las barras más resistentes también se estiran más, así que el equilibrio entre las dos propiedades varía poco dentro de un grado, y contra esa dispersión pequeña los grados se separan: el grado B es un poco más resistente pero se estira menos de lo que sugeriría su resistencia, y el grado C es al revés. La diferencia más clara está entre B y C. Para un broche de presión que podría agrietarse al ensamblarse, el estiramiento es lo que más importa, así que vigila el equilibrio del grado B.

### Los detalles

- **Los grados difieren, pero no en una sola propiedad.** Λ de Wilks = 0.294 (p = 0.001): los grados explican cerca de 70% de la varianza generalizada del par, mientras que cada ANOVA por su cuenta no ve nada.
- **La diferencia está en el balance entre las dos propiedades.** El grado B es un poco más resistente y menos dúctil de lo que su resistencia haría esperar; el grado C es lo contrario. Como la resistencia y la elongación suben juntas de probeta a probeta, la diferencia entre ellas varía poco dentro de un grado: su desviación estándar combinada es 1.08, contra 1.81 MPa de la resistencia y 1.71% de la elongación por separado. Frente a esa dispersión pequeña, el compromiso entre grados resalta.
- **Continúa con pruebas por pares.** Las pruebas T² de Hotelling de dos grados con ajuste de Bonferroni dan B contra C p < 0.001, A contra B p = 0.053 y A contra C p = 0.24. El contraste más claro es B, el grado más rígido, contra C, el más dúctil.
- **No reutilices la puntuación como prueba.** La puntuación discriminante se elige para separar estas 18 probetas lo mejor posible, así que el valor p de su propio ANOVA es demasiado optimista. Las pruebas del MANOVA de arriba ya toman en cuenta esa elección.
- **Para el clip,** la decisión depende de qué propiedad limita el diseño: un ajuste a presión que se agrieta al ensamblar necesita elongación, así que el compromiso del grado B es el que hay que vigilar.

## Errores comunes

- **Hacer solo ANOVA por separado.** No ven diferencias en las combinaciones, como aquí, y con muchas respuestas inflan la tasa de falsas alarmas.
- **Agregar respuestas que no importan.** Cada respuesta cuesta grados de libertad. Incluye las que responden la pregunta.
- **Ignorar matrices de covarianza desiguales con grupos de distinto tamaño.** Las pruebas son bastante robustas con grupos del mismo tamaño; si no lo son, revisa las covarianzas de los grupos y prefiere la traza de Pillai.
- **Quedarse en la prueba global.** Un MANOVA significativo dice que los grupos difieren en algo. Mira la combinación discriminante y las pruebas por pares para ver dónde.
- **Muy pocas unidades.** Cada grupo necesita más unidades que respuestas, y la potencia cae rápido al agregar respuestas.

## Preguntas frecuentes

### ¿Qué significa la lambda de Wilks?

La parte de la varianza generalizada de las respuestas que los grupos no explican. Valores cerca de 1 significan que no hay efecto de grupo; valores cerca de 0, una separación fuerte. Aquí Λ = 0.294.

### ¿Qué prueba del MANOVA debo reportar?

La lambda de Wilks es la más común. La traza de Pillai es la más robusta a covarianzas desiguales y es una buena opción por defecto con datos desbalanceados. Cuando no coinciden, los datos están cerca de la línea de decisión.

### ¿Por qué el MANOVA puede ser significativo si ningún ANOVA lo es?

Porque los grupos pueden diferir a lo largo de una combinación de respuestas en la que la dispersión dentro de los grupos es pequeña. Cada ANOVA mira una respuesta con toda su dispersión y no la ve.

### ¿El MANOVA es lo mismo que un ANOVA por respuesta con ajuste de Bonferroni?

No. Bonferroni controla la tasa de falsas alarmas pero sigue mirando una respuesta a la vez. El MANOVA usa las correlaciones y prueba combinaciones de respuestas.
