---
title: Simulación Monte Carlo: predecir un resultado con entradas inciertas
description: Qué hace una simulación Monte Carlo, cuándo usarla en apilamientos de tolerancias y costos, y un ejemplo que predice cuántos ensambles quedan fuera de los límites de su holgura.
slug: simulacion-monte-carlo
category: improvement
tools: project.risk.monte-carlo
related: fmea-explained, process-capability-explained, normal-distribution-explained, probability-distributions, cp-cpk-pp-ppk, random-data
updated: 2026-12-23
---

**Una simulación Monte Carlo predice cuánto varía un resultado cuando se forma a partir de entradas que varían.** Describes cada entrada con una distribución (una media y una dispersión, o un rango), escribes cómo se calcula el resultado a partir de ellas y dejas que la computadora saque miles de juegos de entradas al azar. Cada juego da un valor del resultado; juntos muestran todo su rango, su promedio y la proporción que cae fuera de un límite. Los ingenieros la usan en apilamientos de tolerancias, tiempos de ciclo, costos y cualquier fórmula cuyas entradas sean inciertas.

## En palabras sencillas

Algunos resultados dependen de varias cosas que varían un poco cada una: la holgura entre piezas depende del largo de cada pieza, el costo de un proyecto del precio de cada artículo. Sumar los peores casos hace que el resultado parezca mucho más riesgoso de lo que es, y sumar los valores típicos esconde el riesgo. Una simulación Monte Carlo hace lo que harías con una montaña de piezas reales: toma una de cada una al azar, las junta, anota el resultado y lo repite diez mil veces. La montaña de resultados muestra qué tan seguido la holgura queda demasiado chica o demasiado grande, igual que se aprende cómo sale un juego de dados jugándolo muchas veces en lugar de adivinar.

## Cuándo usarla

- **Apilamientos de tolerancias.** Una holgura, un largo o un claro formado por varias piezas, cada una con su tolerancia.
- **Antes de un experimento o de una solicitud de inversión**, para ver si un cambio propuesto puede siquiera cumplir una meta.
- **Tiempos de ciclo y de entrega** formados por varios pasos que varían.
- **Estimaciones de costos y beneficios** con precios, volúmenes o ahorros inciertos, como los beneficios financieros de un proyecto.
- **Cuando la fórmula no es una suma sencilla.** Para sumas de entradas normales independientes, una fórmula cerrada da la respuesta; para productos, cocientes, límites y distribuciones mezcladas, la simulación es el camino práctico.

## Cómo funciona

1. **Escribe la función de transferencia**: cómo se calcula el resultado Y a partir de las entradas, por ejemplo holgura = carcasa − (pieza A + pieza B + pieza C).
2. **Describe cada entrada** con una distribución: normal con media y desviación estándar, uniforme entre dos límites, triangular con un valor más probable, u otra forma que se ajuste a tus datos. Usa datos del proceso cuando los tengas, como un [estudio de capacidad](learn:process-capability-explained).
3. **Saca las entradas al azar**, un valor de cada una, y calcula Y. Repite muchas veces: 10,000 ensayos es un buen inicio, y 100,000 o más cuando te importan los resultados raros.
4. **Resume Y**: su media, su desviación estándar, un histograma y la proporción de ensayos fuera de los límites de especificación, a menudo en partes por millón (PPM).
5. **Pregunta qué pasaría si**: cambia la dispersión o la media de una entrada y vuelve a correr para ver cuál entrada pesa más.

La respuesta es una estimación: otra semilla aleatoria da un conteo un poco distinto. Entre más ensayos, menor ese vaivén. Un conteo de k ensayos fuera de los límites, de N, tiene una incertidumbre de alrededor de √k, así que para estimar una tasa de 100 PPM con un error de más o menos 10% necesitas unas 100 fallas, es decir, un millón de ensayos.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Riesgo y control › Simulación Monte Carlo**. La herramienta queda en la fase actual del proyecto, normalmente Analizar o Mejorar, así que la revisión de fase y el reporte storyboard la incluyen.

- **Entradas:** una fila por entrada, con su nombre, su distribución y los números que la describen.
- **Resultado:** la fórmula que combina las entradas, y los límites de especificación inferior y superior si los hay.
- **Ensayos y semilla:** cuántos juegos aleatorios sacar, y la semilla que hace repetible la corrida. La misma semilla siempre da los mismos números, así que un reporte se puede revisar después.

El resultado muestra la media y la desviación estándar del resultado, su histograma contra los límites y la proporción de ensayos fuera de ellos. Guarda una copia de la herramienta para el proceso actual y otra para la propuesta, y compáralas lado a lado.

## Ejemplo: la holgura en la tapa de una caja de engranes

Una planta ensambla la tapa de una caja de engranes en la que tres piezas van dentro de una carcasa. La holgura que queda al final debe estar entre **0.10 y 0.50 mm** para que entre un sello. Los estudios de capacidad de la planta dan cada dimensión como normal:

| Entrada | Media (mm) | Desviación estándar (mm) |
| --- | --- | --- |
| Largo de la carcasa | 50.00 | 0.04 |
| Pieza A | 20.00 | 0.03 |
| Pieza B | 15.00 | 0.03 |
| Pieza C | 14.70 | 0.02 |

```formula
holgura = carcasa − (A + B + C)
media de la holgura = 50.00 − (20.00 + 15.00 + 14.70) = 0.30 mm
```

**Peor caso.** Si cada pieza estuviera en su media ± 3 desviaciones estándar, la holgura podría ir de 0.30 − 0.36 = −0.06 mm a 0.30 + 0.36 = 0.66 mm, fuera de los límites por ambos lados. El peor caso dice que el diseño no funciona.

**Simulación.** Una corrida de 100,000 ensayos saca cada dimensión al azar y calcula cada holgura. Las holguras promedian 0.300 mm con una desviación estándar de unos 0.0616 mm. Unos 118 de los 100,000 ensayos quedan fuera de los límites, cerca de las **1,177 PPM** que da la fórmula normal, ya que para entradas normales independientes las desviaciones estándar se suman en cuadratura:

```formula
s(holgura) = √(0.04² + 0.03² + 0.03² + 0.02²) = √0.0038 = 0.0616 mm
z = (0.50 − 0.30) / 0.0616 = 3.24, P(fuera) = 2 × 0.000588 = 0.00118
```

**Qué pasaría si.** La carcasa tiene la mayor dispersión. El equipo pregunta al proveedor cuánto costaría una desviación estándar de 0.02 mm y vuelve a correr la simulación: la desviación estándar de la holgura baja a 0.0510 mm y la proporción fuera a unas **88 PPM**, trece veces menos.

```chart
{"type": "curve", "title": "Holgura entre las piezas, carcasa actual", "mean": 0.30, "sd": 0.0616, "from": 0.10, "to": 0.50, "xLabel": "Holgura (mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La holgura entre las piezas casi siempre va a quedar bien: unas 12 tapas de cada 10,000 tendrán una holgura demasiado chica o demasiado grande, no el desastre que sugería el peor caso. La carcasa es la pieza cuyo largo varía más, así que es la que hay que atacar. Si el proveedor puede hacer la carcasa con el doble de precisión, fallará menos de 1 tapa de cada 10,000. El siguiente paso es preguntar cuánto cuesta eso y compararlo con lo que cuestan hoy las tapas que fallan.

### Los detalles

- **Media y dispersión.** La media simulada (0.300 mm) y la desviación estándar (0.0616 mm) coinciden con el cálculo de raíz de la suma de cuadrados, como debe ser en una suma lineal de entradas normales independientes. Para una función no lineal, o entradas que no son normales, solo la simulación da la respuesta.
- **Proporción fuera.** 1,177 PPM corresponden a una z de 3.24 en cada límite, un Ppk de alrededor de 1.08 para la holgura. Una corrida de 100,000 ensayos la estima con más o menos 20 fallas, alrededor de ±18%.
- **Sensibilidad.** Cada entrada aporta su varianza a la de la holgura: la carcasa aporta 0.0016 de 0.0038 mm², 42%; las piezas A y B 24% cada una; la pieza C 11%. Reducir a la mitad la desviación estándar del mayor contribuyente da la mayor ganancia.
- **Supuestos.** Se supone que las entradas son independientes. Si dos piezas salen de la misma herramienta y se desvían juntas, modela esa relación, o la simulación será optimista.

## Errores comunes

- **Inventar las distribuciones de entrada.** El resultado vale lo que valen sus entradas. Usa datos del proceso, no las tolerancias del plano, cuando los tengas.
- **Suponer una independencia que no existe.** Piezas maquinadas en el mismo dispositivo, o costos que suben juntos, necesitan un modelo de esa relación.
- **Muy pocos ensayos para un resultado raro.** 1,000 ensayos no distinguen 50 PPM de 500 PPM.
- **Reportar una sola corrida como exacta.** Di cuántos ensayos y qué semilla, y espera que otra semilla difiera un poco.
- **Confundir la tolerancia con la dispersión.** Una tolerancia de plano de ±0.12 mm no es una desviación estándar de 0.12 mm.

## Pon a prueba lo que aprendiste

1. ¿Por qué el peor caso exagera el riesgo de la holgura? *Porque supone que todas las piezas están en su extremo al mismo tiempo, lo que casi nunca pasa con piezas independientes.*
2. La simulación encuentra 3 fallas en 1,000 ensayos. ¿La tasa de fallas es de 3,000 PPM? *Esa es la estimación, pero es burda: con solo 3 fallas la tasa real podría ser fácilmente la mitad o el doble. Corre más ensayos.*
3. ¿Qué entrada debe atacar primero el equipo? *La que más aporta a la dispersión del resultado: aquí la carcasa, con 42%.*

## Preguntas frecuentes

### ¿Cuántos ensayos necesito?

Los suficientes para ver muchas veces los resultados que te importan. Para el promedio y la desviación estándar, 10,000 ensayos sobran. Para una proporción fuera de los límites, busca al menos 50 a 100 fallas, lo que para 100 PPM significa alrededor de un millón de ensayos.

### ¿Por qué la respuesta cambia un poco cada vez?

Porque las entradas se sacan al azar. Fija la semilla para repetir una corrida exactamente, y sube el número de ensayos para que la diferencia entre semillas sea pequeña.

### ¿Monte Carlo es lo mismo que la raíz de la suma de cuadrados?

Para una suma de entradas normales independientes dan la misma respuesta, y la raíz de la suma de cuadrados es más rápida. Monte Carlo también maneja productos, cocientes, entradas no normales y límites, donde no existe una fórmula sencilla.

### ¿Puedo usarla para costos y beneficios?

Sí. Describe cada precio o volumen incierto con un rango, escribe el costo o el ahorro como resultado y lee la probabilidad de que el proyecto quede por debajo de su meta.
