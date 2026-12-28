---
title: Diseño factorial: diseños de 2 niveles completos y fraccionados
description: Cómo funcionan los diseños factoriales de 2 niveles: completos y fraccionados, resolución y alias, puntos centrales, bloques y aleatorización, con un ejemplo.
slug: diseno-factorial
category: doe
tools: stat.doe.factorial.create, stat.doe.factorial.general, stat.doe.factorial.analyze, stat.doe.factorial.binary
related: doe-explained, effects-plots, screening-design, sample-size-2-level-factorial-design, response-surface-design, main-effects-plot
updated: 2026-12-02
---

Un **diseño factorial** es un experimento que cambia varios factores a la vez y corre combinaciones de sus niveles, para estimar el efecto de cada factor y cómo interactúan. En un diseño de **2 niveles** cada factor tiene un ajuste bajo y uno alto. Un **factorial completo** corre las 2ᵏ combinaciones de k factores; un **factorial fraccionado** corre una mitad, un cuarto o una fracción menor planeada, y acepta que algunos efectos queden mezclados (confundidos como alias) con otros.

## En palabras sencillas

Un diseño factorial es un experimento que cambia varios ajustes juntos y corre las combinaciones de sus valores bajos y altos con un patrón planeado. Así cada corrida te enseña algo sobre cada ajuste, y aprendes qué ajustes importan, y si el efecto de uno depende de otro, con muchas menos corridas que cambiando uno a la vez. Cuando hay muchos ajustes, correr una mitad o una cuarta parte planeada de las combinaciones ahorra más corridas, a cambio de que algunos efectos queden mezclados con otros.

## Cuándo usarlo

- Tienes de dos a unos seis factores que crees que importan y quieres sus efectos principales y sus interacciones de dos factores.
- Un [diseño de cribado](learn:screening-design) ya redujo una lista larga de sospechosos a unos pocos.
- Esperas interacciones, como temperatura y tiempo en un curado, que una prueba de un factor a la vez no vería.
- Necesitas un primer modelo antes de optimizar. Si ya buscas las curvas de respuesta, pasa a un [diseño de superficie de respuesta](learn:response-surface-design).

## Cómo funciona

Codifica cada factor como −1 (bajo) y +1 (alto). Un factorial completo de k factores tiene 2ᵏ corridas: 8 con tres factores, 16 con cuatro, 32 con cinco. El **efecto** de un factor es el promedio de la respuesta en su nivel alto menos el promedio en su nivel bajo:

```formula
Efecto(A) = ȳ(A = +1) − ȳ(A = −1)
```

Una columna de **interacción** es el producto de las columnas de los factores (AB = A × B), y su efecto se calcula igual. Un efecto AB grande significa que el efecto de A depende del ajuste de B. El coeficiente de regresión de cada término es la mitad de su efecto.

**Factoriales fraccionados.** Con 2ᵏ⁻ᵖ corridas construyes las primeras k − p columnas como un factorial completo y fijas las demás con **generadores**. En un diseño 2⁴⁻¹ (8 corridas, 4 factores) el generador D = ABC da la **relación de definición** I = ABCD. Multiplica cualquier efecto por ABCD para encontrar su alias: A es alias de BCD, y AB de CD. El diseño no puede separar efectos que son alias; estima su suma.

La **resolución** es la longitud de la palabra más corta de la relación de definición:

| Resolución | Qué queda confundido | Ejemplos |
| --- | --- | --- |
| III | Efectos principales con interacciones de dos factores | 2³⁻¹ (4 corridas), 2⁷⁻⁴ (8 corridas) |
| IV | Efectos principales libres; interacciones de dos factores entre sí | 2⁴⁻¹ (8 corridas), 2⁶⁻² (16 corridas) |
| V | Efectos principales e interacciones de dos factores libres entre sí | 2⁵⁻¹ (16 corridas) |

Los **puntos centrales** son corridas con todos los factores numéricos en su punto medio. No cambian los efectos estimados, pero permiten probar curvatura y, si se repiten, estimar el error puro. Los **bloques** dividen las corridas en grupos (dos días, dos lotes de material) y sacrifican una interacción de orden alto a la diferencia entre bloques. La **aleatorización**, correr las pruebas en orden aleatorio, protege los efectos de derivas como el desgaste de la herramienta o el calentamiento del equipo.

## Ejemplo

Una línea de ensamble pega un soporte con adhesivo estructural. El equipo estudia cuatro factores en un diseño 2⁴⁻¹ (resolución IV, generador D = ABC) con tres puntos centrales: 11 corridas en orden aleatorio. La respuesta es la fuerza de desprendimiento en newtons.

| Orden estándar | Orden de corrida | A: Temp. de curado (°C) | B: Tiempo de curado (min) | C: Presión de sujeción (bar) | D: Ancho del cordón (mm) | Fuerza (N) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 2 | 60 | 20 | 2 | 2 | 41.3 |
| 2 | 9 | 80 | 20 | 2 | 3 | 50.3 |
| 3 | 5 | 60 | 40 | 2 | 3 | 46.7 |
| 4 | 6 | 80 | 40 | 2 | 2 | 60.9 |
| 5 | 4 | 60 | 20 | 4 | 3 | 43.3 |
| 6 | 7 | 80 | 20 | 4 | 2 | 47.9 |
| 7 | 11 | 60 | 40 | 4 | 2 | 44.0 |
| 8 | 3 | 80 | 40 | 4 | 3 | 63.6 |
| 9 | 1 | 70 | 30 | 3 | 2.5 | 50.6 |
| 10 | 8 | 70 | 30 | 3 | 2.5 | 49.9 |
| 11 | 10 | 70 | 30 | 3 | 2.5 | 51.3 |

Las ocho corridas factoriales dan siete efectos, cada uno un par de alias:

| Término (y su alias) | Efecto (N) |
| --- | --- |
| A (= BCD) | 11.85 |
| B (= ACD) | 8.10 |
| C (= ABD) | −0.10 |
| D (= ABC) | 2.45 |
| AB + CD | 5.05 |
| AC + BD | 0.25 |
| AD + BC | 0.10 |

Los tres puntos centrales tienen media de 50.60 N y desviación estándar de 0.70 N (2 grados de libertad). El error estándar de un efecto es 2s/√8 = 0.495 N y, con t₀.₉₇₅,₂ = 4.303, todo efecto mayor que 2.13 N es significativo al 5%. Eso señala A, B, D y el par AB + CD. La prueba de curvatura compara la media factorial (49.75 N) con la media central (50.60 N): t = −1.79, muy dentro de ±4.30, así que no hay evidencia de curvatura.

```chart
{"type": "lines", "title": "Efectos principales sobre la fuerza de desprendimiento", "x": ["Bajo", "Alto"], "series": [{"name": "Temperatura de curado", "y": [43.825, 55.675]}, {"name": "Tiempo de curado", "y": [45.7, 53.8]}, {"name": "Presión de sujeción", "y": [49.8, 49.7]}, {"name": "Ancho del cordón", "y": [48.525, 50.975]}], "xLabel": "Nivel del factor", "yLabel": "Fuerza media (N)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La temperatura de curado es lo que más importa: subirla añade unos 11.9 newtons de fuerza de desprendimiento. El tiempo de curado añade unos 8.1 y un cordón más ancho unos 2.5. La presión de sujeción no hace diferencia en este rango, así que fíjala por costo o por tiempo de ciclo. También hay un efecto de unos 5 newtons que es o la temperatura y el tiempo actuando juntos o la presión y el ancho del cordón actuando juntos; este diseño corto no puede distinguirlos, pero en un curado el primero es mucho más probable. Las corridas con los ajustes en medio no muestran curvatura en la respuesta. Con todos los ajustes útiles en alto, el modelo predice unos 63.5 newtons, como dio la corrida 8. Confirma con unas cuantas corridas nuevas, o corre la otra mitad del diseño para separar el par mezclado.

### Los detalles

- **Ordena los efectos.** La temperatura y el tiempo de curado dominan; la presión de sujeción no hace nada en este rango, así que puedes fijarla por costo o tiempo de ciclo.
- **Resuelve los alias con conocimiento del proceso y luego con datos.** El efecto AB + CD es muy probablemente la interacción temperatura × tiempo, común en un curado. Para estar seguro, corre la otra mitad de la fracción (las ocho corridas con D = −ABC). Juntas, las dos mitades forman el 2⁴ completo y separan todas las interacciones de dos factores.
- **Predice con el modelo, no con la mejor corrida.** Con A, B y D en alto, el modelo predice 49.75 + (11.85 + 8.10 + 2.45 + 5.05)/2 = 63.5 N, que coincide con la corrida 8 (63.6 N). Confírmalo con unas corridas nuevas.
- **Aprovecha los puntos centrales.** Sin curvatura, un modelo lineal basta dentro de esta región. Si hubiera curvatura, tocaría un [diseño de superficie de respuesta](learn:response-surface-design).

## Errores comunes

- **Correr en orden estándar.** Cualquier deriva durante el día parecerá el efecto del factor que cambia más despacio.
- **Leer un diseño de resolución III como si los efectos principales estuvieran limpios.** Cada uno está mezclado con interacciones de dos factores.
- **Rangos demasiado estrechos.** Si los niveles alto y bajo están cerca, los efectos reales se pierden en el ruido. Elige niveles tan separados como el proceso lo permita con seguridad.
- **Pocas corridas para el ruido.** Un diseño de 8 corridas con cuatro puntos centrales detecta un efecto de dos desviaciones estándar solo un 57% de las veces. Revisa primero la [potencia del diseño](learn:sample-size-2-level-factorial-design).
- **Llamar réplicas a lecturas repetidas.** Medir la misma pieza tres veces no repite la corrida; volver a ajustar los factores y hacer una pieza nueva sí.

## Preguntas frecuentes

### ¿Qué diferencia hay entre un factorial completo y uno fraccionado?

Un factorial completo corre todas las combinaciones, así que cada efecto principal e interacción se estima por separado. Uno fraccionado corre un subconjunto planeado: ahorra corridas, pero confunde algunos efectos con otros. Con cuatro o más factores, una fracción de resolución IV o V suele ser un buen intercambio.

### ¿Cuántos puntos centrales debo agregar?

Lo común es de tres a cinco. Agregan grados de libertad para el error y una prueba de curvatura sin cambiar los efectos estimados. Solo tienen sentido si todos los factores son numéricos; con un factor categórico, pon puntos centrales en cada uno de sus niveles.

### ¿Cómo analizo un diseño sin réplicas ni puntos centrales?

No quedan grados de libertad para el error, así que usa una [gráfica normal o seminormal de los efectos](learn:effects-plots) con el pseudo error estándar de Lenth para juzgar qué efectos sobresalen.

### ¿Cuándo debo usar bloques?

Cuando no puedes correr todas las pruebas en las mismas condiciones, por ejemplo en dos turnos o con dos lotes de material. El bloque saca esa diferencia del error en lugar de dejar que infle el ruido.

### ¿Y si cada corrida solo pasa o falla?

Usa **Estadísticas › DOE › Diseño factorial › Analizar respuesta binaria**. Da el conteo de fallas de cada corrida y las piezas que hizo, o una fila por pieza con su pasa o falla. Ajusta la probabilidad de una falla por regresión logística sobre los mismos términos codificados, así que cada efecto es un cambio en el logaritmo de los momios, el enlace logit da la razón de probabilidades de cada factor y las gráficas de efectos juzgan z contra la distribución normal. Un pasa o falla lleva mucha menos información que una medición, así que planea muchas piezas por corrida.
