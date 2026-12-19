---
title: Potencia y tamaño de muestra en diseños factoriales de 2 niveles
description: Cuántas réplicas y puntos centrales necesita un factorial de 2 niveles para detectar un efecto dado, con la t no central, una curva de potencia y un ejemplo.
slug: potencia-diseno-factorial-2-niveles
category: power
tools: stat.power.factorial
related: factorial-design, effects-plots, sample-size-plackett-burman-design, doe-explained, how-many-samples
updated: 2026-12-02
---

La **potencia y el tamaño de muestra para un diseño factorial de 2 niveles** te dicen cuántas réplicas (y puntos centrales) necesita un experimento para que un efecto de cierto tamaño, expresado en unidades de la desviación estándar entre corridas σ, salga significativo con la probabilidad elegida. En un [diseño factorial](learn:factorial-design), cada corrida aporta a todos los efectos, así que la respuesta depende del número total de corridas en las esquinas, no del número de factores, y de los grados de libertad que quedan para estimar el error.

## En palabras sencillas

Un experimento que prueba cada combinación de ajustes altos y bajos para unos cuantos factores debe ser lo bastante grande para ver los efectos que te importan a través de la dispersión ordinaria de una corrida a otra. Este cálculo dice cuántas veces repetir el juego de combinaciones para que un efecto de cierto tamaño tenga una buena probabilidad de destacar, como decidir cuántas vueltas cronometrar antes de confiar en que unas llantas nuevas hacen más rápido un auto.

## Cuándo usarlo

- Estás planeando un factorial de 2 niveles completo o fraccionado y quieres saber si basta con una réplica.
- Necesitas elegir entre agregar réplicas, agregar puntos centrales o agregar un factor.
- Quieres declarar en un plan de prueba qué tamaño de efecto puede detectar el experimento.

## Cómo funciona

Un efecto en un diseño de 2 niveles es la diferencia entre la respuesta promedio en el nivel alto y en el nivel bajo. Con N corridas factoriales, cada promedio usa N/2 corridas, así que la varianza del efecto es 4σ²/N. Su estadístico t sigue una distribución t no central cuando el efecto real es Δ:

```formula
Var(efecto) = 4σ² / N
t = efecto / (2 s / √N)
no centralidad δ = (Δ / σ) √N / 2
gl = corridas totales − términos del modelo − 1
Potencia = P( |T′| > t₁₋α/₂, gl ),   T′ ~ t no central(gl, δ)
```

Tres cosas fijan la potencia:

- **N, el número de corridas factoriales** (esquinas × réplicas). Entra como √N, así que duplicar las corridas multiplica la no centralidad por 1.41.
- **Los grados de libertad del error.** Son las corridas que sobran después de ajustar el modelo. Con pocas, la t crítica es grande y la potencia se desploma aunque δ sea razonable.
- **Los puntos centrales** no cambian la varianza de un efecto, porque están en el nivel cero de todos los factores. Agregan grados de libertad al error y permiten probar curvatura, que usa uno de ellos.

El cálculo usa un diseño 2³ con un modelo de 3 efectos principales y 3 interacciones de dos factores (más un término de curvatura cuando hay puntos centrales), α = 0.05 y una prueba bilateral.

| Plan | Corridas | gl del error | Δ = 1.0σ | Δ = 1.5σ | Δ = 2.0σ | Δ = 3.0σ |
| --- | --- | --- | --- | --- | --- | --- |
| 1 réplica | 8 | 1 | 0.093 | 0.133 | 0.176 | 0.261 |
| 1 réplica + 4 puntos centrales | 12 | 4 | 0.195 | 0.369 | 0.572 | 0.880 |
| 2 réplicas | 16 | 9 | 0.431 | 0.761 | 0.944 | 1.000 |
| 3 réplicas | 24 | 17 | 0.637 | 0.933 | 0.996 | 1.000 |
| 4 réplicas | 32 | 25 | 0.776 | 0.983 | 1.000 | 1.000 |

Una simulación de 1,000,000 de experimentos del plan de 2 réplicas con un efecto real de 1.5σ (NumPy, semilla 99, prueba t de regresión) rechazó en 76.1% de ellos, contra 0.761 calculado.

## Ejemplo

Un equipo estudia la resistencia al desprendimiento de una unión adhesiva con tres factores: temperatura de curado, tiempo de curado y tratamiento superficial. Las uniones repetidas en un mismo ajuste varían con σ ≈ 4 N. Un cambio de 6 N en la resistencia promedio (Δ = 1.5σ) decidiría qué ajustes pasan a producción, así que el experimento debe detectarlo con al menos 80% de potencia.

| Plan | Corridas | gl del error | Potencia para detectar 6 N |
| --- | --- | --- | --- |
| 1 réplica + 4 puntos centrales | 12 | 4 | 37% |
| 2 réplicas | 16 | 9 | 76% |
| 2 réplicas + 3 puntos centrales | 19 | 11 | 78% |
| 2 réplicas + 10 puntos centrales | 26 | 18 | 81% |
| 3 réplicas | 24 | 17 | 93% |

Una sola réplica se queda muy corta. Dos réplicas se acercan, y los puntos centrales suben la potencia muy despacio: agregan grados de libertad pero ninguna información sobre los efectos. Diez puntos centrales llegan a 81% con 26 corridas, mientras que **tres réplicas llegan a 93% con 24 corridas**. El equipo corre tres réplicas y agrega 3 puntos centrales para revisar curvatura, 27 corridas en total, aleatorizadas en tres días con los días como bloques.

```chart
{"type": "lines", "title": "Potencia para detectar un efecto en un factorial 2³, α = 0.05", "x": ["0.5", "1.0", "1.5", "2.0", "2.5", "3.0"], "series": [{"name": "1 réplica + 4 puntos centrales", "y": [0.086, 0.195, 0.369, 0.572, 0.753, 0.88]}, {"name": "2 réplicas", "y": [0.146, 0.431, 0.761, 0.944, 0.993, 1.0]}, {"name": "3 réplicas", "y": [0.212, 0.637, 0.933, 0.996, 1.0, 1.0]}, {"name": "4 réplicas", "y": [0.275, 0.776, 0.983, 1.0, 1.0, 1.0]}], "xLabel": "Tamaño del efecto Δ/σ", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Correr una sola vez cada una de las ocho combinaciones es demasiado poco para notar un cambio de 6 N en la resistencia de la unión. Repetir el juego tres veces, 24 corridas, da 93% de probabilidad de notarlo, más que añadir muchas corridas al centro, que ayudan poco a poco porque no dicen nada de los efectos mismos. Los efectos más pequeños salen caros: un efecto del mismo tamaño que la dispersión entre corridas necesita cinco repeticiones para tener 80% de probabilidad. El equipo corre tres repeticiones más 3 corridas al centro para revisar curvatura, 27 corridas en orden aleatorio a lo largo de tres días.

### Los detalles

- **Lee una fila para ver qué puede detectar un plan.** Dos réplicas de un 2³ detectan un efecto de 2σ casi seguro (94%) y uno de 1σ menos de la mitad de las veces (43%).
- **Lee una columna para encontrar las réplicas que necesitas.** Para 80% de potencia: 2 réplicas con 2σ, 3 con 1.5σ y 5 con 1σ.
- **Los efectos chicos salen caros.** Pasar de 1.5σ a 1σ lleva el plan de 3 a 5 réplicas.
- **Un diseño sin réplicas no está perdido,** pero sus pruebas de significancia descansan en muy pocos grados de libertad. Analízalo con una [gráfica de efectos](learn:effects-plots) normal o seminormal y el método de Lenth, que usan los propios efectos chicos como estimación del error.

## Errores comunes

- **Declarar el efecto como coeficiente.** El software que ajusta modelos codificados −1/+1 reporta coeficientes, que son la mitad del efecto. Un efecto de 6 N es un coeficiente de 3 N.
- **Usar una σ que incluye los efectos de los factores.** Toma σ de corridas repetidas en un mismo ajuste o de los residuos de un experimento anterior, no de la dispersión de toda la producción pasada.
- **Contar los puntos centrales como réplicas.** Ayudan a la estimación del error y a la prueba de curvatura, no a la precisión de los efectos.
- **Planear para un efecto y olvidar los demás.** Todos los efectos principales e interacciones de un factorial completo tienen la misma varianza, así que la misma potencia aplica a cada uno; con muchos efectos probados, espera algunas falsas alarmas con α = 0.05.

## Preguntas frecuentes

### ¿Agregar un factor reduce la potencia?

La varianza de cada efecto solo depende del número de corridas, así que un 2⁴ en 16 corridas estima los efectos con la misma precisión que un 2³ con 2 réplicas. Tiene menos grados de libertad del error cuando sus interacciones extra entran al modelo: con 4 efectos principales y 6 interacciones de dos factores, la potencia con 1.5σ es 0.672 contra 0.761.

### ¿Cuántos puntos centrales debo agregar?

De tres a cinco es lo común. Dan una prueba de curvatura y algunos grados de libertad de error puro, que importan sobre todo en un diseño sin réplicas. Más allá de eso, una réplica suele valer más.

### ¿Por qué el tamaño del efecto se expresa en unidades de σ?

Porque la potencia solo depende de Δ/σ, de N y de los grados de libertad. Expresar Δ en unidades de σ hace que una sola tabla sirva para cualquier respuesta.

### ¿La potencia es la misma para las interacciones?

Sí, en un factorial completo o en una fracción donde la interacción no esté confundida. Cada interacción es un contraste entre dos mitades de las corridas, igual que un efecto principal.
