---
title: Gráficas normal, seminormal y de Pareto de efectos en DOE
description: Cómo leer las gráficas normal, seminormal y de Pareto de los efectos de un experimento de 2 niveles, y cómo el método de Lenth juzga un diseño sin réplicas.
slug: graficas-de-efectos
category: doe
tools: stat.doe.factorial.analyze
related: factorial-design, screening-design, interaction-plot, main-effects-plot, doe-explained, probability-plot
updated: 2026-12-02
---

Las **gráficas de efectos** muestran qué factores e interacciones de un experimento de 2 niveles importan. Las gráficas **normal** y **seminormal** dibujan los efectos estimados contra los cuantiles que tendrían si todos fueran puro ruido: los efectos inactivos se alinean cerca de cero y los reales se separan de la línea. La **gráfica de Pareto de efectos** ordena los efectos absolutos como barras y agrega una línea de referencia para la significancia.

## En palabras sencillas

Después de un experimento que pone cada factor en un nivel bajo y uno alto, las gráficas de efectos muestran qué factores mueven de verdad el resultado. La mayoría de los efectos en un proceso real son diminutos, puro ruido, y se alinean ordenadamente cerca de cero; los pocos que importan se separan de esa línea, como las personas altas en una foto de grupo. La versión de barras ordena los efectos del mayor al menor y dibuja una línea que el ruido ordinario rara vez cruza.

## Cuándo usarlas

- Corriste un factorial o un [diseño de cribado](learn:screening-design) sin réplicas y sin grados de libertad para el error, así que las pruebas t habituales no están disponibles.
- Quieres una imagen rápida de cuáles de muchos efectos merecen atención antes de ajustar un modelo reducido.
- Quieres explicar el resultado de un experimento a personas que no van a leer una tabla de ANOVA.

## Cómo funciona

Parte de los m efectos del diseño. En un factorial 2ᵏ cada efecto es la media de la respuesta en el nivel alto de su columna menos la media en el nivel bajo, así que un 2³ sin réplicas da m = 7 efectos.

**Gráfica normal.** Ordena los efectos de menor a mayor y grafica el i-ésimo contra el cuantil normal Φ⁻¹((i − 0.5)/m). En un proceso real la mayoría de los efectos son pequeños (escasez de efectos), así que caen en una recta que pasa por cero. Los efectos lejos de esa recta probablemente son reales; los positivos se separan hacia arriba a la derecha y los negativos hacia abajo a la izquierda.

**Gráfica seminormal.** Usa los efectos en valor absoluto, ordenados, contra Φ⁻¹(0.5 + 0.5(i − 0.5)/m). El signo ya no importa, así que los efectos grandes siempre aparecen arriba a la derecha. Es la gráfica más fácil de leer; Cuthbert Daniel la propuso en 1959. Algunos programas usan posiciones de graficación un poco distintas, lo que mueve los puntos un poco pero no cambia la conclusión.

El **método de Lenth** pone un número a "lejos de la línea". Estima el ruido de un efecto a partir de los propios efectos:

```formula
s₀ = 1.5 × mediana|efecto|
PSE = 1.5 × mediana{ |efecto| : |efecto| < 2.5 s₀ }
ME = t(0.975, m/3) × PSE
SME = t(γ, m/3) × PSE,  γ = (1 + 0.95^(1/m)) / 2
```

PSE es el pseudo error estándar. El margen de error (ME) funciona como un límite individual de 95%; el margen de error simultáneo (SME) protege a los m efectos juntos. Los efectos más allá de SME están claramente activos; los que quedan entre ME y SME son posibles. El método viene de R. V. Lenth (1989), "Quick and easy analysis of unreplicated factorials", Technometrics.

**Gráfica de Pareto.** Barras de los efectos absolutos, del mayor al menor, con líneas en ME y SME. Si el diseño tiene réplicas o puntos centrales, los programas suelen graficar efectos estandarizados (valores t), con una línea en el valor crítico de t.

## Ejemplo

Una línea de tarjetas de circuito impreso estudia el cobre removido en una pasada de grabado. Tres factores se fijan en dos niveles en un diseño 2³ sin réplicas: A, temperatura del grabador (45 y 55 °C); B, proveedor del grabador (X y Y); y C, presión de rociado (1.5 y 2.5 bar). La respuesta es el cobre removido, en µm.

| Corrida | A (°C) | B | C (bar) | Removido (µm) |
| --- | --- | --- | --- | --- |
| 1 | 45 | X | 1.5 | 9.26 |
| 2 | 55 | X | 1.5 | 11.31 |
| 3 | 45 | Y | 1.5 | 9.15 |
| 4 | 55 | Y | 1.5 | 12.11 |
| 5 | 45 | X | 2.5 | 9.64 |
| 6 | 55 | X | 2.5 | 16.90 |
| 7 | 45 | Y | 2.5 | 9.55 |
| 8 | 55 | Y | 2.5 | 17.19 |

Los siete efectos son A = 4.9775, C = 2.8625, AC = 2.4725, AB = 0.3225, B = 0.2225, ABC = −0.1325 y BC = −0.1225 µm.

Método de Lenth: la mediana de los efectos absolutos es 0.3225, así que s₀ = 0.484. Los cuatro efectos menores que 2.5 s₀ = 1.21 tienen mediana 0.1775, así que PSE = 0.266. Con m/3 = 2.33 grados de libertad, t(0.975) = 3.764 y ME = 1.00 µm; γ = 0.99635, t(γ) = 9.008 y SME = 2.40 µm.

```chart
{"type": "bar", "title": "Gráfica de Pareto de los efectos absolutos sobre el cobre removido", "categories": ["A", "C", "AC", "AB", "B", "ABC", "BC"], "values": [4.9775, 2.8625, 2.4725, 0.3225, 0.2225, 0.1325, 0.1225], "yLabel": "Efecto absoluto (µm)"}
```

La gráfica seminormal cuenta la misma historia: cuatro puntos quedan en una línea poco inclinada cerca del origen, y A, C y AC suben bruscamente lejos de ella.

```chart
{"type": "scatter", "title": "Gráfica seminormal de los efectos sobre el cobre removido", "x": [0.0896, 0.2719, 0.4637, 0.6745, 0.9208, 1.2419, 1.8027], "y": [0.1225, 0.1325, 0.2225, 0.3225, 2.4725, 2.8625, 4.9775], "xLabel": "Cuantil seminormal", "yLabel": "Efecto absoluto (µm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Tres efectos se separan del ruido: la temperatura del grabador, la presión del rociado y las dos juntas. Subir la temperatura quita unos 5 micrómetros más de cobre, y subir la presión unos 2.9 más. El efecto de la temperatura depende de la presión: con presión baja añade unos 2.5 micrómetros, con presión alta unos 7.5. El proveedor no hace una diferencia real, así que se puede usar cualquiera. El par de temperatura y presión apenas pasa la línea más estricta, así que corre unas tarjetas de confirmación con los ajustes elegidos antes de cambiar el proceso.

### Los detalles

- **A, C y AC superan tanto ME (1.00) como SME (2.40).** La temperatura y la presión importan, y también su interacción. AC apenas pasa SME, así que vale la pena una corrida de confirmación.
- **El proveedor (B) y todas las interacciones que lo incluyen son ruido.** En cuanto al cobre removido, puedes comprar a cualquiera de los dos.
- **Lee una interacción activa antes que sus efectos principales.** A 1.5 bar, subir la temperatura agrega 2.5 µm; a 2.5 bar agrega 7.45 µm. Una [gráfica de interacción](learn:interaction-plot) lo muestra mejor que los efectos principales solos.
- **Ajusta un modelo reducido.** Quita los términos inactivos; los grados de libertad que se liberan dan una estimación real del error para pruebas t y revisión de residuos.

## Errores comunes

- **Confiar en la gráfica cuando hay muchos efectos activos.** El método de Lenth y la lectura de la recta suponen que la mayoría de los efectos son ruido. Con la mitad de los efectos activos, PSE se infla y los efectos reales se pueden esconder.
- **Hacer una gráfica normal de los datos en lugar de los efectos.** La gráfica es de los efectos estimados, no de las respuestas.
- **Ignorar los alias.** En un diseño fraccionado cada punto es una cadena de alias; etiqueta AB + CD, no solo AB.
- **Quitar un efecto principal que forma parte de una interacción activa.** Mantén el modelo jerárquico para que la interacción conserve su significado.

## Preguntas frecuentes

### ¿Qué diferencia hay entre la gráfica normal y la seminormal?

La normal usa los efectos con signo, así que también muestra la dirección; la seminormal usa valores absolutos, así que todos los efectos grandes se juntan arriba a la derecha y se ven más fácil. Ambas llevan a la misma conclusión.

### ¿Por qué el método de Lenth usa t con m/3 grados de libertad?

Lenth encontró por simulación que el pseudo error estándar se comporta más o menos como una estimación con m/3 grados de libertad. Con 7 efectos son 2.33, lo que hace anchos los márgenes; con 15 efectos son 5.

### ¿Uso ME o SME?

ME controla la tasa de error de un efecto a la vez, así que entre siete efectos algo de ruido lo cruzará por azar. SME controla el conjunto completo. Trata como activos los efectos más allá de SME y como candidatos a confirmar los que quedan entre ME y SME.

### ¿Puedo usar estas gráficas con diseños con réplicas?

Sí, pero con réplicas tienes una estimación real del error, así que la gráfica de Pareto de efectos estandarizados con una línea en el valor crítico de t es más directa. La gráfica normal sigue siendo útil para revisar los residuos y la escasez de efectos.
