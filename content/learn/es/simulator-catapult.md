---
title: Simulador de catapulta: practica diseño de experimentos
description: Dispara un experimento diseñado con la catapulta virtual de StatLab, encuentra qué ajustes mueven la pelota y dale al blanco. Un ejercicio guiado.
slug: simulador-catapulta
category: doe
tools: help.simulators
related: doe-explained, factorial-design, response-optimizer, interaction-plot, effects-plots, simulator-machining-line, simulator-gage
updated: 2026-12-25
---

El **simulador de catapulta** es una catapulta de mesa con seis ajustes: el ángulo de tiro, el ángulo donde se detiene el brazo, la altura del gancho, la tensión de la banda, el lugar de la copa y la pelota. Cada tiro cae en algún punto del piso, un poco distinto cada vez. Tu trabajo es darle a un blanco. Planeas un experimento, lo disparas, dejas que StatLab encuentre qué hace cada ajuste y apuntas.

## En palabras sencillas

Piensa en aprender a usar un horno nuevo. Podrías cambiar la temperatura, luego el tiempo, luego la rejilla, de uno en uno, y nunca notar que un horno más caliente necesita mucho menos tiempo. O podrías planear unas cuantas horneadas que cambien varias cosas a la vez con un patrón, y aprender cómo trabajan juntas.

La catapulta es ese horno, sin nada que quemar. Un conjunto planeado de tiros, llamado experimento diseñado, te dice qué ajustes mueven la pelota, cuánto, y cuáles se necesitan entre sí. Luego pides los ajustes que la hacen caer a 240 centímetros, disparas y averiguas si lo entendiste.

## Cuándo usarlo

- Para practicar el camino completo de un experimento en 15 minutos: planear, correr, analizar, predecir y confirmar.
- En clase, en lugar de una catapulta de madera: con el mismo número de proceso todos tienen la misma máquina y el mismo blanco.
- Para comparar diseños: dispara media fracción, un factorial completo y un [diseño de superficie de respuesta](learn:response-surface-design) en la misma máquina, y mira qué encuentra cada uno.

## Cómo funciona

Abre Ayuda › Simuladores y elige Catapulta. La distancia sale de la mecánica, no de una ecuación inventada para la lección. El brazo gira a 10 cm del piso. La banda, enganchada en un poste 10 cm delante del eje, sujeta el brazo a 12 cm del eje, así que su largo con el brazo en el ángulo θ y el gancho a la altura h es

```formula
L(θ) = √((0.12·cos θ − 0.10)² + (0.12·sin θ − h)²)
```

Jala con T + k(L − 0.15) newtons, donde T es la tensión que pones. Entre el ángulo de tiro y el de tope le da al brazo su energía, y una parte η llega al brazo y la pelota:

```formula
E = T(Lp − Ls) + k·((Lp − 0.15)² − (Ls − 0.15)²)/2
ω = √(2ηE / (J + m·r²))
```

La pelota, en la copa a una distancia r sobre el brazo, sale a la velocidad r·ω, con el ángulo de tope menos 90 grados, y vuela contra el aire. Luego cada tiro se dispersa: su velocidad en 0.8%, su ángulo en 0.4 grados y la cinta en 1 cm, como desviaciones estándar. La banda además se cansa un poco con cada tiro. El número de proceso fija k, η, el cansancio y el blanco.

| Ajuste | De | A |
| --- | --- | --- |
| Ángulo de tiro (grados) | 150 | 180 |
| Ángulo de tope (grados) | 100 | 140 |
| Altura del gancho (cm) | 10 | 20 |
| Tensión de la banda (newtons) | 4 | 12 |
| Posición de la copa (cm) | 20 | 30 |
| Pelota | Espuma | Goma |

## Ejemplo

Síguelo en tu pantalla; los números salen iguales.

1. Abre Ayuda › Simuladores › Catapulta, escribe el número de proceso **3** y presiona Empezar. El blanco está a 240 cm.
2. Abre Estadísticas › DOE › Diseño factorial › Crear diseño factorial de 2 niveles. Elige 3 factores en 8 corridas: Ángulo de tiro de 155 a 175, Tensión de la banda de 6 a 10 y Posición de la copa de 22 a 28. Pide 3 puntos centrales y la semilla aleatoria 1.
3. De vuelta en el simulador, las tres columnas ya están elegidas en **Disparar un diseño**. Presiona **Disparar todas las corridas que faltan**. Las 11 distancias entran en una columna Distancia junto al diseño.
4. Corre Estadísticas › DOE › Diseño factorial › Analizar diseño factorial con Distancia.
5. Corre Estadísticas › Regresión › Optimizador de respuesta: Distancia debe dar en un objetivo de 240, entre 230 y 250, con los tres ajustes y sus interacciones.
6. Escribe los ajustes que te da, presiona **Disparar 5 al blanco** y luego **Terminar y mostrar la verdad**.

| Término | Efecto (cm) | Valor p |
| --- | --- | --- |
| Ángulo de tiro | 74.5 | 0.001 |
| Tensión de la banda | 68 | 0.001 |
| Posición de la copa | 65.5 | 0.001 |
| Ángulo de tiro × Tensión de la banda | 10 | 0.136 |
| Ángulo de tiro × Posición de la copa | 9.5 | 0.150 |
| Tensión de la banda × Posición de la copa | 12 | 0.094 |

## Cómo interpretar los resultados

### En palabras sencillas

Once tiros bastaron para conocer la máquina. Llevar el brazo de 155 a 175 grados manda la pelota 74.5 centímetros más lejos, tensar la banda 68 más, y mover la copa hacia afuera 65.5 más. Nada más se distinguió de la suerte propia de los tiros.

El optimizador pide un tiro de unos 159.5 grados, una tensión de 9.2 y la copa en 27.3. Muchas otras mezclas caerían en el mismo lugar, así que si uno de los ajustes es más barato de cambiar, empieza por ahí. Los cinco tiros de confirmación cayeron a 245, 240, 241, 234 y 235 centímetros, un promedio de 239, todos a menos de 10 del blanco. Ese último paso es lo que lo hace conocimiento y no una corazonada.

### Los detalles

El modelo de tres efectos principales con sus interacciones de dos factores tiene S = 6.99 cm con 3 grados de libertad, R² = 99.51% y R²(pred) = 83.98%. Los puntos centrales no muestran curvatura (p = 0.336) y la falta de ajuste no es significativa (p = 0.299).

Las interacciones, de 10, 9.5 y 12 cm, no llegan aquí a 0.05. La mecánica dice que son reales: la energía de la banda multiplica la palanca de la copa. Once tiros simplemente no pueden distinguir 12 cm del ruido con esta dispersión. Dos réplicas de las esquinas dejan más grados de libertad y achican el error estándar de cada efecto; [potencia y tamaño de muestra para diseños](learn:sample-size-2-level-factorial-design) dice cuánto.

La distancia predicha en el óptimo es 240 cm, con un intervalo de confianza del 95% de 228.605 a 251.395 cm. A la larga, los ajustes que disparaste caen a 239 cm.

El ángulo de tope se quedó en 120 en este experimento. El informe muestra lo que no viste: la pelota llega más lejos con el tope cerca de 113 grados y cae antes a ambos lados. Un ajuste que dejas fuera del diseño se guarda sus secretos.

## Errores comunes

- **Disparar las corridas en el orden de la tabla.** La banda se cansa, y en orden estándar esa deriva le toca al ajuste que cambia más despacio. El orden aleatorio la reparte.
- **Cambiar un ajuste a la vez.** Al final le das al blanco y sigues sin saber por qué. Inténtalo con el mismo número de proceso y cuenta los tiros.
- **Saltarse los tiros de confirmación.** El modelo se ajustó a los tiros que tenías. Los tiros nuevos son la prueba.
- **Apuntar fuera de los niveles que disparaste.** El modelo solo sabe lo que ha visto; más allá de esos niveles adivina.

## Preguntas frecuentes

### ¿Cómo nombro las columnas para que el simulador las encuentre?

Dale a cada factor el nombre que el simulador da al ajuste: Ángulo de tiro, Ángulo de tope, Altura del gancho, Tensión de la banda, Posición de la copa, Pelota. O elige tú las columnas; sirve cualquier nombre.

### ¿Qué pasa con los ajustes que dejo fuera del diseño?

Se quedan donde los pusiste en el panel. En el ejemplo el ángulo de tope queda en 120 grados, el gancho en 15 cm y la pelota es la de goma.

### ¿Puedo disparar una corrida a la vez?

Sí. **Disparar la siguiente corrida** las dispara una por una de arriba abajo y escribe cada distancia junto a su renglón, como harías en una mesa real.
