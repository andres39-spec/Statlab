---
title: Transformación de Box-Cox: cómo elegir lambda, con ejemplo
description: Qué hace la transformación de Box-Cox, cómo se estima lambda, por qué hay que transformar también los límites de especificación y un ejemplo de capacidad.
slug: transformacion-de-box-cox
category: capability
tools: stat.quality.box-cox
related: johnson-transformation, capability-analysis-nonnormal, individual-distribution-identification, normality-test, capability-analysis-normal
updated: 2026-12-02
---

La **transformación de Box-Cox** eleva datos positivos a una potencia λ (lambda) elegida para que los valores transformados sigan una distribución normal lo más de cerca posible. Convierte muchos conjuntos de datos sesgados a la derecha en casi normales, de modo que puedas usar herramientas basadas en la normal, como el análisis de capacidad y las gráficas de control, en la escala transformada. λ = 0.5 es una raíz cuadrada, λ = 0 un logaritmo natural, λ = −1 un recíproco y λ = 1 deja la forma sin cambio.

## En palabras sencillas

Muchas herramientas suponen que las mediciones se reúnen en forma de campana: la mayoría de los valores cerca del centro y menos entre más te alejas. Algunas mediciones, como la corriente de fuga o el tiempo de reparación, tienen en cambio una cola larga de valores grandes. La transformación de Box-Cox busca un cambio de escala sencillo, como sacar raíz cuadrada, que deje los valores en forma de campana, para que las herramientas de siempre trabajen en la escala nueva. Luego regresas las respuestas a las unidades originales.

## Cuándo usarla

- Los datos son positivos y sesgados, y una [prueba de normalidad](learn:normality-test) rechaza la distribución normal: corriente de fuga, niveles de impureza, tiempos de ciclo, rugosidad, conteo de partículas por volumen.
- Quieres hacer un [análisis de capacidad](learn:capability-analysis-normal) normal o una gráfica de control y conservar los índices y reglas conocidos.
- El sesgo viene de la naturaleza de la medición, no de una causa especial ni de la mezcla de dos procesos.
- Si los datos incluyen ceros o valores negativos, o la forma no es un sesgo simple, considera mejor la [transformación de Johnson](learn:johnson-transformation).

## Cómo funciona

La transformación, en la forma que publicaron Box y Cox en 1964, es:

```formula
y = (x^λ − 1) / λ    para λ ≠ 0
y = ln(x)            para λ = 0
```

Restar 1 y dividir entre λ solo desplaza y cambia la escala de los valores, así que muchos programas reportan la versión más simple y = x^λ. Para λ > 0, ambas dan los mismos índices de capacidad.

λ se elige por máxima verosimilitud: para cada λ candidata, transforma los datos y calcula

```formula
ℓ(λ) = −(n/2) ln σ̂²(λ) + (λ − 1) Σ ln xᵢ
```

donde σ̂²(λ) es la varianza (dividida entre n) de los valores transformados. El segundo término compensa el estiramiento de la escala. Gana la λ con el ℓ más grande. Una receta equivalente minimiza la desviación estándar de los valores transformados después de reescalarlos con la media geométrica. Un intervalo de confianza aproximado del 95% para λ contiene todos los valores cuyo ℓ está a menos de 1.92 (la mitad del percentil 95 de una chi-cuadrada con 1 grado de libertad) del máximo.

En la práctica redondeas λ a un valor cómodo dentro del intervalo, como 0.5 o 0, porque es más fácil de explicar y cambia poco.

**Transforma también los límites de especificación.** La capacidad en la escala transformada compara los datos transformados con los límites transformados: LES* = LES^λ. Cuando λ es negativa, x^λ invierte el orden de los valores, así que el límite superior se vuelve el inferior en la escala nueva.

## Ejemplo

Una línea de capacitores prueba la corriente de fuga después de dos minutos de carga. La especificación es de 5.0 µA como máximo. Estos son 30 capacitores, en µA:

1.92, 1.90, 2.58, 1.13, 1.94, 1.60, 0.99, 1.17, 1.61, 0.95, 1.58, 3.11, 0.16, 1.42, 1.78, 1.47, 0.75, 4.35, 2.28, 0.49, 1.68, 1.02, 0.85, 1.67, 1.15, 2.56, 0.93, 1.15, 0.77, 1.56

En la escala original, la media es 1.551 µA y la desviación estándar 0.834 µA. Un análisis de capacidad normal daría PPU = (5.0 − 1.551)/(3 × 0.834) = 1.38. Pero la prueba de Anderson-Darling rechaza la normalidad (A² = 0.799, p = 0.034); el histograma tiene una cola larga a la derecha.

La log-verosimilitud de Box-Cox alcanza su máximo en λ = 0.433, con un intervalo del 95% de 0.03 a 0.88. La gráfica muestra ℓ(λ) − ℓ(0.433); los valores por encima de la línea de corte en −1.92 están dentro del intervalo.

```chart
{"type": "lines", "title": "Log-verosimilitud de Box-Cox relativa a su máximo", "x": ["-0.5", "-0.25", "0", "0.25", "0.5", "0.75", "1", "1.25", "1.5"], "series": [{"name": "ℓ(λ) − ℓmáx", "y": [-11.52, -5.96, -2.27, -0.38, -0.05, -1.0, -2.99, -5.82, -9.36]}, {"name": "Corte del 95%", "y": [-1.92, -1.92, -1.92, -1.92, -1.92, -1.92, -1.92, -1.92, -1.92]}], "xLabel": "λ", "yLabel": "Log-verosimilitud relativa"}
```

λ = 1 (sin transformación) y λ = 0 (logaritmo) quedan fuera del intervalo; λ = 0.5, la raíz cuadrada, queda dentro. Con y = √x:

- Los datos transformados tienen media 1.2029 y desviación estándar 0.3275, y pasan la prueba de normalidad (A² = 0.354, p = 0.44).
- El límite transformado es LES* = √5.0 = 2.2361.
- PPU = (2.2361 − 1.2029) / (3 × 0.3275) = 1.05, con unas 800 PPM esperadas por encima de 5.0 µA.

```chart
{"type": "histogram", "title": "Raíz cuadrada de la corriente de fuga", "values": [1.386, 1.378, 1.606, 1.063, 1.393, 1.265, 0.995, 1.082, 1.269, 0.975, 1.257, 1.764, 0.4, 1.192, 1.334, 1.212, 0.866, 2.086, 1.51, 0.7, 1.296, 1.01, 0.922, 1.292, 1.072, 1.6, 0.964, 1.072, 0.877, 1.249], "usl": 2.2361, "xLabel": "√(corriente de fuga)"}
```

Con la λ sin redondear, 0.433, se obtiene PPU = 1.01 y unas 1,260 PPM: la misma conclusión.

## Cómo interpretar los resultados

### En palabras sencillas

Con los números originales los capacitores parecían seguros, con solo unos 18 por millón esperados arriba del límite de 5.0 microamperes. Pero los valores originales tienen una cola larga a la derecha que una curva de campana ignora. Al sacar raíz cuadrada los valores quedan en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él), y en esa escala unos 800 capacitores por millón tendrían más fuga que el límite. Así que la respuesta honesta es la peor, y el reporte debe decir qué cambio de escala se usó.

### Los detalles

- **La respuesta normal era demasiado optimista.** Con los datos originales el proceso parecía capaz (1.38, unas 18 PPM). Después de la transformación no lo es (1.05, unas 800 PPM), porque la cola derecha es más larga de lo que permite una curva normal.
- **El intervalo de λ importa más que la λ misma.** Cualquier valor de 0.03 a 0.88 aproximadamente es consistente con los datos. Elige un valor redondo dentro de él y dilo en el reporte.
- **Revisa el resultado, no solo la λ.** Los datos transformados deben pasar una prueba de normalidad y verse rectos en una gráfica de probabilidad. Si no, Box-Cox no es la herramienta adecuada.
- **Reporta en las unidades originales.** Los clientes piensan en µA. Indica la especificación, la transformación usada y las PPM esperadas por encima de 5.0 µA.

## Errores comunes

- **Transformar los datos pero no los límites.** Comparar √x con 5.0 en lugar de √5.0 da índices sin sentido.
- **Olvidar que el orden se invierte con λ negativa.** Con λ = −1, una x grande se vuelve una 1/x pequeña, y el LES se vuelve un límite inferior.
- **Usarla con datos que tienen ceros.** x^λ y ln x no están definidos o son infinitos en cero. Sumar una constante para volver positivos los datos cambia la forma y el resultado; una transformación de Johnson o el ajuste de una distribución suelen ser opciones más limpias.
- **Transformar para esconder un problema real.** La mezcla de dos máquinas puede parecer sesgo. Box-Cox producirá una λ sin problema, pero lo correcto es separar los flujos.

## Preguntas frecuentes

### ¿Qué significan los valores comunes de lambda?

λ = 2 eleva al cuadrado, 1 deja los datos igual, 0.5 saca la raíz cuadrada, 0 el logaritmo natural, −0.5 el recíproco de la raíz cuadrada y −1 el recíproco. Los valores entre 0 y 1 sirven para datos sesgados a la derecha, el caso más común.

### ¿La transformación cambia el Cpk?

Cambia la estimación, porque los índices se calculan en una escala donde el modelo normal ajusta. Para λ > 0, la versión x^λ y la versión (x^λ − 1)/λ dan los mismos índices.

### ¿Puedo usar una gráfica de control con datos transformados?

Sí. Grafica los valores transformados con los límites de siempre y, si quieres mostrarlos en unidades originales, regrésalos con x = y^(1/λ). Los límites quedarán asimétricos alrededor de la línea central, lo que refleja el sesgo.

### ¿Por qué no simplemente ajustar una distribución lognormal?

Puedes hacerlo; λ = 0 equivale a un modelo lognormal. Box-Cox busca en toda una familia de potencias y deja que los datos elijan. Aquí rechazó el logaritmo en favor de una transformación más suave.
