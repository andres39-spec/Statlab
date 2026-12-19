---
title: Datos aleatorios: cómo generar muestras para simulación
description: Cómo se generan datos aleatorios, qué hace la semilla para repetirlos y dos ejemplos resueltos: la transformada inversa y una simulación de gráfica de control.
slug: datos-aleatorios
category: data
tools: calc.random
related: probability-distributions, distribution-plot, patterned-data, randomization-test, bootstrap-one-sample, control-charts-explained
updated: 2026-12-02
---

Los **datos aleatorios** son valores que la computadora extrae de una distribución de probabilidad que tú eliges: 100 valores de una distribución normal con media 50 y desviación estándar 2, por ejemplo, o 30 conteos de una Poisson con media 1.5. Como sabes exactamente qué proceso los produjo, son el banco de pruebas ideal: puedes ver cómo luce el puro azar, revisar con qué frecuencia un método da una falsa alarma, ensayar un análisis antes de que lleguen los datos reales o enseñar un concepto con tantas muestras como quieras.

## En palabras sencillas

Los datos aleatorios son valores inventados que la computadora saca de un patrón que tú eliges, como repartir cartas de una baraja que armaste tú mismo. Como sabes exactamente qué los produjo, muestran cómo se ve el azar puro. Puedes usarlos para ver cuánto se aleja una muestra de la verdad, para ensayar un análisis antes de que lleguen los datos reales, o para revisar qué tan seguido un método da una alarma cuando nada ha cambiado.

## Cuándo usarlos

- **Enseñanza e intuición.** Muestra cuánto varían un histograma, una media o una desviación estándar de una muestra a otra aunque el proceso no cambie.
- **Revisar un método.** Simula un proceso estable para ver con qué frecuencia una gráfica de control, una prueba o un índice de capacidad dan una respuesta engañosa.
- **Planeación.** Prueba un tamaño de muestra o un plan de muestreo con datos simulados antes de comprometerte; consulta también [cuántas muestras necesitas](learn:how-many-samples).
- **Estudios Monte Carlo.** Combina dimensiones aleatorias de piezas para estimar con qué frecuencia un ensamble quedará fuera de tolerancia.
- **Selección aleatoria.** Elige qué piezas inspeccionar o aleatoriza el orden de corridas de un experimento.

Para secuencias regulares como 1, 2, 3 o niveles de factor repetidos, usa mejor [datos con patrón](learn:patterned-data).

## Cómo funciona

**Números uniformes.** Un generador de números pseudoaleatorios produce una secuencia larga de números entre 0 y 1 que pasan las pruebas estadísticas de aleatoriedad. La secuencia queda totalmente determinada por su valor inicial, la **semilla**. Misma semilla, mismo generador, misma versión del software: los mismos números, siempre. Sin semilla, el generador arranca de algo como el reloj, y cada ejecución es distinta.

**Cualquier otra distribución.** El método más general es la transformada inversa: toma un número uniforme u y devuelve el valor de la distribución que tiene probabilidad u por debajo de él.

```formula
x = F⁻¹(u)
```

Para la distribución normal, F⁻¹ es la CDF normal inversa, NORMINV(u, media, de). Para una distribución discreta, como la binomial o la Poisson, devuelve el menor k cuya probabilidad acumulada F(k) sea al menos u. Las bibliotecas suelen usar métodos especiales más rápidos, pero el resultado tiene la misma distribución.

**Reproducibilidad.** Registra la semilla, el generador y la versión del software con cualquier simulación que reportes. La misma semilla en otro programa, o en otra versión del mismo, suele dar números distintos.

## Ejemplo

**La transformada inversa a mano.** Seis números uniformes se convierten en seis valores de una distribución normal con media 50 y desviación estándar 2 mediante NORMINV(u, 50, 2), la misma función que tienen la [calculadora](learn:calculator) y la [supercalculadora](learn:super-calculator) de StatLab:

| u | 0.512 | 0.087 | 0.934 | 0.271 | 0.655 | 0.990 |
| --- | --- | --- | --- | --- | --- | --- |
| x = NORMINV(u, 50, 2) | 50.06 | 47.28 | 53.01 | 48.78 | 50.80 | 54.65 |

Una u pequeña da un valor en la cola inferior, una u cercana a 0.5 un valor cercano a la media, y u = 0.990 un valor 2.33 desviaciones estándar arriba de ella. Para un conteo Poisson con media 1.5 y u = 0.40: POISSONCDF(0, 1.5) = 0.223 queda debajo de 0.40 y POISSONCDF(1, 1.5) = 0.558 queda arriba, así que el conteo es 1.

**Cómo luce una muestra.** Cien valores extraídos de la misma distribución normal (media 50, desviación estándar 2) con una semilla fija tienen una media muestral de 50.09, una desviación estándar de 1.83 y van de 46.14 a 54.51:

```chart
{"type": "histogram", "title": "100 valores aleatorios de una distribución normal, media 50, desv. est. 2", "values": [49.99, 52.09, 51.48, 51.45, 53.24, 47.59, 48.75, 47.36, 49.78, 52.0, 49.96, 50.99, 46.18, 50.29, 48.19, 53.55, 51.77, 51.9, 49.88, 51.23, 51.32, 49.31, 49.01, 49.77, 48.79, 48.81, 49.43, 48.54, 51.53, 46.81, 51.65, 48.75, 48.91, 47.3, 49.71, 49.5, 50.38, 48.93, 50.19, 53.64, 50.82, 48.85, 51.91, 49.74, 51.19, 51.23, 49.22, 46.14, 49.3, 51.1, 49.24, 50.88, 51.96, 48.91, 52.46, 53.24, 52.16, 52.33, 52.19, 54.51, 50.37, 50.0, 51.21, 48.18, 46.89, 48.24, 50.75, 50.95, 46.93, 46.23, 49.37, 49.62, 49.9, 51.34, 52.46, 50.46, 51.23, 47.81, 47.65, 50.47, 51.33, 51.45, 51.19, 51.57, 51.62, 46.5, 48.53, 50.91, 51.19, 46.98, 52.35, 49.12, 49.54, 50.55, 51.5, 47.13, 51.98, 50.15, 48.46, 49.45], "xLabel": "Valor"}
```

Aun viniendo de un proceso perfectamente normal, el histograma es irregular y la desviación estándar salió 8% por debajo del 2 real. Tenlo en cuenta antes de interpretar demasiado la forma de 100 mediciones reales.

**Una simulación: falsas alarmas en una gráfica de control.** Extrae 25 subgrupos de 5 de un proceso normal estable (media 50, desviación estándar 2), construye una gráfica Xbarra con límites calculados con los mismos datos (x̿ ± A₂R̄, con A₂ = 0.577) y revisa si alguna media de subgrupo cae fuera de los límites. Al repetirlo 100,000 veces con una semilla fija, 6,562 gráficas, el 6.6%, mostraron al menos un punto fuera de un límite, aunque nada cambió nunca. La teoría coincide: con límites conocidos, cada punto tiene una probabilidad de 0.0027 de caer fuera, así que 25 puntos dan 1 − (1 − 0.0027)²⁵ = 6.5%. Más o menos una de cada 15 gráficas estables mostrará una señal de la Prueba 1, y por eso un solo punto fuera de los límites pide una investigación, no pánico.

## Cómo interpretar los resultados

### En palabras sencillas

Cien valores sacados de un proceso centrado en 50, con una distancia típica de 2 al centro, salieron con un promedio de 50.09 y una distancia típica de 1.83, 8% debajo de la verdad, y un histograma disparejo, con sus barras, que cuentan los valores en cada rango, desiguales. Eso es lo que el azar solo le hace a una muestra de 100, así que no le leas demasiado a la forma de 100 mediciones reales. La simulación de un proceso estable encontró al menos un punto fuera de las líneas de la gráfica en 6.6% de las gráficas con 25 grupos, aunque nada cambió nunca: espera una falsa alarma de vez en cuando. Saca varias muestras, no una, para ver cuánto varían los resultados.

### Los detalles

- **Compara las estadísticas muestrales con los parámetros reales.** La diferencia es el error de muestreo, el mismo que traen tus datos reales.
- **Mira muchas muestras, no una.** Extrae varias y observa cuánto cambian los histogramas, las medias y las desviaciones estándar.
- **Reporta los resultados de una simulación con su precisión.** Una proporción p estimada con N corridas tiene un error estándar de √(p(1 − p)/N); para 6.6% con 100,000 corridas, son unos 0.08 puntos porcentuales.

## Errores comunes

- **No registrar la semilla.** Sin ella, nadie, ni siquiera tú, puede reproducir los números.
- **Reusar una semilla en corridas que deberían ser independientes.** Saldrán idénticas, no independientes.
- **Muy pocas corridas de simulación.** Diez corridas de un evento raro no dicen casi nada.
- **Simular el modelo equivocado.** Datos aleatorios normales no dicen nada de un proceso real sesgado o con deriva.
- **Mezclar datos simulados con datos reales** en la misma hoja de trabajo sin rotularlos.

## Preguntas frecuentes

### ¿Qué es una semilla aleatoria?

El valor inicial de un generador de números pseudoaleatorios. Fijarla hace que la secuencia se repita, así que una simulación o una muestra aleatoria se pueden reproducir con exactitud.

### ¿Los números aleatorios de una computadora son realmente aleatorios?

No. Son pseudoaleatorios: los produce una fórmula determinista, pero con propiedades estadísticas que, para simulación, no se distinguen del azar real. No sirven para fines de seguridad.

### ¿Cómo genero números aleatorios con distribución normal?

Extrae números uniformes entre 0 y 1 y transforma cada uno con la CDF normal inversa, NORMINV(u, media, de). Consulta [distribuciones de probabilidad](learn:probability-distributions) para las demás funciones inversas.

### ¿Cuántas corridas de simulación necesito?

Las suficientes para que el error estándar de tu respuesta sea pequeño frente a la precisión que necesitas. Para una probabilidad cercana al 5%, 10,000 corridas dan un error estándar de unos 0.2 puntos porcentuales; 100,000 corridas, unos 0.07.
