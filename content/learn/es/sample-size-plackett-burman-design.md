---
title: Potencia y tamaño de muestra en diseños de Plackett-Burman
description: Cómo revisar que un diseño de cribado de Plackett-Burman detecte los efectos que te importan: corridas, columnas vacías, puntos centrales y potencia.
slug: potencia-diseno-plackett-burman
category: power
tools: stat.power.plackett-burman
related: screening-design, sample-size-2-level-factorial-design, effects-plots, factorial-design, doe-explained
updated: 2026-12-02
---

La **potencia y el tamaño de muestra para un diseño de Plackett-Burman** te dicen si un experimento de cribado con cierto número de corridas puede detectar efectos principales del tamaño que te importa. Los diseños de Plackett-Burman vienen en múltiplos de 4 corridas (12, 20, 24, 28, etc.) y estudian hasta N − 1 factores en N corridas. Las preguntas usuales al planear son qué tamaño de diseño elegir, cuántos factores meter y si agregar puntos centrales, todo decidido antes de hacer la primera pieza.

## En palabras sencillas

Un experimento de cribado prueba muchos factores candidatos en pocas corridas para encontrar los pocos que importan, como una probada rápida de una docena de especias para ver cuáles cambian un platillo. Este cálculo dice si un plan con cierto número de corridas tiene una buena probabilidad de notar un efecto del tamaño que te importa, y ayuda a elegir entre, por ejemplo, 12 y 20 corridas antes de hacer cualquier pieza.

## Cuándo usarlo

- Estás planeando un [diseño de cribado](learn:screening-design) para 5 a 20 factores y quieres saber si bastan 12 corridas.
- Necesitas justificar la elección entre 12 y 20 corridas, o entre más factores y más grados de libertad para el error.
- Quieres saber qué tamaño de efecto puede encontrar el cribado de forma confiable, para que "no significativo" signifique algo.

## Cómo funciona

Un diseño de Plackett-Burman es un arreglo ortogonal de 2 niveles, así que cada efecto principal es la diferencia entre los promedios de N/2 corridas en el nivel alto y N/2 en el bajo, igual que en un [factorial de 2 niveles](learn:sample-size-2-level-factorial-design). Con tamaño de efecto Δ y desviación estándar entre corridas σ:

```formula
Var(efecto) = 4σ² / N
no centralidad δ = (Δ / σ) √N / 2
gl = corridas totales − factores − (1 si hay puntos centrales) − 1
Potencia = P( |T′| > t₁₋α/₂, gl ),   T′ ~ t no central(gl, δ)
```

El análisis es un modelo de efectos principales. Las columnas que no asignas a factores no llevan efecto (si las interacciones son chicas), así que se vuelven la estimación del error. Ese es el intercambio clave en un cribado: **cada factor que agregas quita un grado de libertad al error**.

| Diseño de 12 corridas | gl del error | Δ = 1.5σ | Δ = 2.0σ | Δ = 3.0σ |
| --- | --- | --- | --- | --- |
| 5 factores | 6 | 0.585 | 0.821 | 0.989 |
| 7 factores | 4 | 0.506 | 0.737 | 0.966 |
| 9 factores | 2 | 0.316 | 0.471 | 0.745 |
| 11 factores | 0 | sin prueba | sin prueba | sin prueba |
| 11 factores + 4 puntos centrales | 3 | 0.432 | 0.644 | 0.917 |

Con 11 factores en 12 corridas no queda nada para estimar el error, y los efectos se juzgan en una [gráfica de efectos](learn:effects-plots) seminormal con el método de Lenth en lugar de pruebas t.

Los valores de potencia salen de la distribución t no central. Como revisión, 1,000,000 de experimentos simulados de 12 corridas con 7 factores y un efecto real de 2σ (NumPy, semilla 5) dieron resultados significativos en 73.7% de ellos, contra 0.737 calculado.

## Ejemplo

Una línea de pintura en polvo tiene 7 factores candidatos para el espesor del recubrimiento: voltaje de la pistola, flujo de polvo, presión de aire, velocidad de la línea, distancia de la pistola, humedad de la cabina y pretratamiento de la pieza. Las piezas repetidas en un ajuste fijo varían con σ ≈ 2 µm. El equipo quiere encontrar cualquier factor que mueva el espesor promedio 4 µm (Δ = 2σ), con al menos 80% de potencia.

| Plan | Corridas | gl del error | Potencia para 4 µm | Potencia para 3 µm |
| --- | --- | --- | --- | --- |
| Diseño de 12 corridas | 12 | 4 | 74% | 51% |
| Diseño de 12 corridas + 4 puntos centrales | 16 | 7 | 84% | 61% |
| Diseño de 20 corridas | 20 | 12 | 98% | 87% |
| Diseño de 12 corridas, replicado | 24 | 16 | 99.6% | 93% |

El diseño de 12 corridas solo no llega a 80%. Cuatro puntos centrales lo suben a 84% con 16 corridas, porque agregan grados de libertad al error; además revisan curvatura. Si al equipo también le importan efectos de 3 µm, el diseño de 20 corridas es mejor compra: 87% con 20 corridas. El equipo elige el diseño de 20 corridas, que además deja espacio para agregar factores después sin perder la estimación del error.

```chart
{"type": "lines", "title": "Potencia para detectar un efecto principal, 7 factores, α = 0.05", "x": ["0.5", "1.0", "1.5", "2.0", "2.5", "3.0"], "series": [{"name": "12 corridas", "y": [0.104, 0.267, 0.506, 0.737, 0.892, 0.966]}, {"name": "20 corridas", "y": [0.178, 0.538, 0.868, 0.983, 0.999, 1.0]}, {"name": "24 corridas", "y": [0.211, 0.633, 0.931, 0.996, 1.0, 1.0]}], "xLabel": "Tamaño del efecto Δ/σ", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Con siete factores candidatos, el plan simple de 12 corridas se queda corto de 80% de probabilidad de notar un efecto de 4 micrómetros. Añadir cuatro corridas al centro lo sube a 84% con 16 corridas, y además revisa la curvatura. Si también importan los efectos de 3 micrómetros, el plan de 20 corridas es la mejor compra, con 87% de probabilidad para los efectos de 4 micrómetros, y deja espacio para más factores después. Planea los cribados para efectos grandes: un factor con un efecto real pequeño a menudo parecerá inactivo en 12 corridas, así que "no se encontró efecto" solo significa algo al tamaño para el que planeaste.

### Los detalles

- **Un cribado de 12 corridas encuentra efectos grandes.** Planéalo para efectos de 2σ a 3σ, no para efectos de 1σ, que encuentra solo cerca de una de cada cuatro veces.
- **El número de factores pesa tanto como el número de corridas.** Pasar de 7 a 9 factores en 12 corridas baja la potencia con 2σ de 74% a 47%.
- **Un resultado "no significativo" solo dice algo al tamaño planeado.** Un factor con un efecto real de 1σ muchas veces se verá inactivo en un cribado de 12 corridas.
- **Los puntos centrales son grados de libertad de error baratos.** Son más útiles cuando el diseño está casi saturado.

## Errores comunes

- **Llenar todas las columnas con factores.** Un diseño saturado no tiene estimación del error. Deja algunas columnas vacías, agrega puntos centrales o planea analizar con una gráfica seminormal.
- **Ignorar las interacciones.** En un diseño de 12 corridas cada interacción de dos factores está parcialmente confundida con efectos principales (con pesos de ±1/3). Las interacciones grandes sesgan los efectos principales e inflan el error de las columnas vacías, lo que baja la potencia real.
- **Usar una σ de todos los datos de producción.** Toma σ de piezas repetidas en un mismo ajuste, o el cribado quedará planeado para el ruido equivocado.
- **Tratar el cribado como el último experimento.** Un cribado elige los pocos factores que vale la pena estudiar; síguelo con un diseño factorial o de superficie de respuesta con ellos.

## Preguntas frecuentes

### ¿Por qué los diseños de Plackett-Burman vienen en múltiplos de 4?

Los arreglos ortogonales de 2 niveles, donde cada columna está balanceada contra todas las demás, solo existen cuando el número de corridas es múltiplo de 4. Los diseños de Plackett-Burman llenan los tamaños entre potencias de 2, como 12, 20 y 28.

### ¿Es mejor un diseño de 20 corridas que un factorial fraccionado de 16?

En potencia, un poco: los efectos tienen varianza 4σ²/N, así que 20 corridas son algo más precisas que 16. La diferencia mayor está en la confusión. Una fracción de 16 corridas tiene confusión completa con patrones conocidos, mientras que el diseño de 20 corridas reparte cada interacción de dos factores entre muchos efectos principales con pesos parciales de ±0.2 o ±0.6.

### ¿Puedo agregar corridas después si el cribado no queda claro?

Sí. Un diseño espejo (correr el diseño otra vez con todos los signos invertidos) separa los efectos principales de las interacciones de dos factores y duplica las corridas, lo que también sube la potencia.

### ¿Cómo obtengo σ antes del experimento?

De mediciones repetidas en un mismo ajuste, de los residuos de un experimento anterior o de una carta de control del proceso en sus condiciones usuales.
