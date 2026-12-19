---
title: Datos con poca resolución: cuándo la medición es muy gruesa
description: Cómo saber si el incremento de medición es demasiado grande para una gráfica de control, con la regla de Wheeler, un ejemplo resuelto y qué hacer al respecto.
slug: revision-de-resolucion-de-datos
category: quality-tools
tools: stat.quality.chunky-data
related: i-mr-chart, r-chart, xbar-r-chart, measurement-system-analysis-explained, gage-rr-crossed, run-chart
updated: 2026-12-03
---

Los **datos con poca resolución** (en inglés, *chunky data*) son mediciones registradas en escalones demasiado grandes comparados con la variación del proceso. Cuando la mayoría de las lecturas caen en dos o tres valores, los límites de una gráfica de control salen demasiado estrechos y la gráfica señala puntos perfectamente normales. La **revisión de resolución de datos** compara el incremento de medición con la gráfica de rangos y te dice si los datos pueden sostener límites de control.

## En palabras sencillas

Si mides al centímetro algo que solo varía por milímetros, la mayoría de las lecturas salen iguales y las diferencias pequeñas y normales desaparecen. Los datos registrados en pasos demasiado gruesos para el proceso se llaman datos en bloques. En una gráfica de control, que grafica los valores en el orden en que se tomaron, dibujan las líneas de aviso demasiado cerradas, así que piezas normales disparan falsas alarmas. La revisión de datos en bloques compara el paso de registro con la variación propia del proceso y te dice si las lecturas son lo bastante finas para una gráfica.

## Cuándo usarla

- Antes de confiar en los límites de cualquier [gráfica I-MR](learn:i-mr-chart), [gráfica Xbarra-R](learn:xbar-r-chart) o estudio de capacidad.
- Cuando una columna de la hoja muestra solo unos pocos valores distintos, o muchas lecturas idénticas seguidas.
- Cuando una gráfica de control señala puntos una y otra vez y nadie encuentra una causa.
- Cuando eliges un instrumento para una característica nueva y quieres saber si su resolución es suficiente.

## Cómo funciona

Los datos con poca resolución vienen de un instrumento que lee en pasos grandes o del redondeo al anotar los valores. En ambos casos el problema aparece en la gráfica de rangos, porque los rangos solo pueden tomar múltiplos enteros del incremento de medición: 0, un incremento, dos incrementos, etcétera.

La regla que se usa aquí sigue la regla de Donald Wheeler para datos con poca resolución:

1. Encuentra el **incremento de medición**, el paso más pequeño entre valores registrados.
2. Enlista los valores que puede tomar un rango: 0, 1 incremento, 2 incrementos, etcétera.
3. Cuenta cuántos de esos valores posibles quedan dentro de los límites de la gráfica de rangos (o de rangos móviles), contando el cero. Hasta subgrupos de 6 el límite inferior es cero; desde 7 queda arriba de cero, y el conteo empieza ahí.
4. Con rangos móviles, o subgrupos de 2, los datos tienen poca resolución si **tres o menos** valores posibles quedan dentro de los límites, y cuatro es el límite. Con subgrupos de 3 o más, si quedan **cuatro o menos**, y cinco es el límite.

Para rangos móviles de dos, el límite superior del rango es 3.267 MR̄, y la desviación estándar del proceso se estima como σ̂ = MR̄ / 1.128. Así que el límite queda a unas 3.7σ̂, y la regla señala los datos cuyo incremento es mayor que unas 1.2σ̂. En palabras simples: si los pasos del instrumento son más grandes que la desviación estándar de corto plazo del proceso, la gráfica no puede ver el proceso.

```formula
Valores posibles del rango = cantidad de k = 0, 1, 2, … con LCI(R) ≤ k × incremento ≤ LCS(R)
```

## Ejemplo

Una celda de rectificado termina pernos a un diámetro de 12.000 mm. El operador revisa un perno cada 15 minutos con un calibrador de herradura graduado en 0.01 mm y anota la lectura en una gráfica I-MR. Estas son 20 lecturas:

| Pernos 1–5 | Pernos 6–10 | Pernos 11–15 | Pernos 16–20 |
| --- | --- | --- | --- |
| 12.00 | 12.00 | 12.00 | 12.00 |
| 12.00 | 12.00 | 12.00 | 12.00 |
| 12.00 | 12.00 | 12.00 | 12.02 |
| 12.01 | 12.00 | 12.00 | 12.00 |
| 12.00 | 12.01 | 12.00 | 12.00 |

Los cálculos de la gráfica I-MR dan una media de 12.0020 mm, MR̄ = 0.00421 mm y σ̂ = 0.00421 / 1.128 = 0.00373 mm. Los límites de individuos son 11.9908 y 12.0132 mm, y el límite superior del rango móvil es 3.267 × 0.00421 = 0.0138 mm.

```chart
{"type": "control", "title": "Gráfica de individuos con el calibrador de 0.01 mm", "y": [12.00, 12.00, 12.00, 12.01, 12.00, 12.00, 12.00, 12.00, 12.00, 12.01, 12.00, 12.00, 12.00, 12.00, 12.00, 12.00, 12.00, 12.02, 12.00, 12.00], "center": 12.002, "ucl": 12.0132, "lcl": 11.9908, "xLabel": "Perno", "yLabel": "Diámetro (mm)"}
```

El perno 18 está arriba del límite superior, y los dos rangos móviles a su alrededor (0.02 mm) están arriba del límite de rangos móviles. El operador detiene la rectificadora, revisa la piedra y el refrigerante, y no encuentra nada.

**La revisión.** El incremento es 0.01 mm. Los rangos móviles posibles son 0, 0.01, 0.02 mm, etcétera. Solo dos de ellos, 0 y 0.01 mm, quedan dentro de los límites, que van de cero a 0.0138 mm. Tres o menos indican poca resolución, y dos queda incluso abajo de eso: los datos tienen muy poca resolución. Otra señal: 13 de los 19 rangos móviles son exactamente cero.

El ingeniero de calidad vuelve a medir los mismos 20 pernos con un calibrador digital que lee a 0.001 mm:

| Pernos 1–5 | Pernos 6–10 | Pernos 11–15 | Pernos 16–20 |
| --- | --- | --- | --- |
| 12.003 | 12.001 | 12.002 | 11.999 |
| 11.998 | 12.004 | 11.995 | 12.002 |
| 12.002 | 11.996 | 12.001 | 12.016 |
| 12.008 | 12.003 | 12.004 | 12.000 |
| 11.997 | 12.012 | 12.003 | 12.004 |

Ahora la media es 12.0025 mm, MR̄ = 0.00658 mm, σ̂ = 0.00583 mm, los límites son 11.9850 y 12.0200 mm, y el límite superior del rango móvil es 0.0215 mm. Quedan 22 valores posibles del rango (de 0 a 0.021 mm) dentro de los límites, muchos más que tres.

```chart
{"type": "control", "title": "Gráfica de individuos con el calibrador digital de 0.001 mm", "y": [12.003, 11.998, 12.002, 12.008, 11.997, 12.001, 12.004, 11.996, 12.003, 12.012, 12.002, 11.995, 12.001, 12.004, 12.003, 11.999, 12.002, 12.016, 12.000, 12.004], "center": 12.0025, "ucl": 12.02, "lcl": 11.985, "xLabel": "Perno", "yLabel": "Diámetro (mm)"}
```

Los 20 pernos están dentro de los límites. El perno 18 era el más grande, pero no era una señal.

Wheeler muestra el mismo efecto con 27 subgrupos de 5 mediciones de perillas de reóstato en su artículo "What is Chunky Data?". Registradas a 0.001 pulgadas, 19 rangos posibles quedan dentro de los límites de la gráfica de rangos, y la gráfica de medias y rangos muestra un proceso bajo control. Redondeadas a 0.01 pulgadas, el límite superior del rango baja a 0.0102 pulgadas, solo 2 rangos posibles (0 y 0.01) quedan dentro, y la gráfica ahora muestra 4 medias y 2 rangos fuera de sus límites. Las piezas no cambiaron; la gráfica dejó de verlas.

## Cómo interpretar los resultados

### En palabras sencillas

Con el calibre que lee a 0.01 mm, 13 de los 19 saltos entre pernos vecinos fueron exactamente cero, y el perno 18 pareció una alarma, aunque la rectificadora no tenía nada. Medidos otra vez a 0.001 mm, los mismos 20 pernos quedan todos dentro del rango ordinario de la gráfica, y el perno 18 es simplemente el perno más grande. Un paso de 0.01 mm era cerca de 1.7 veces la variación típica del proceso, demasiado grueso para una gráfica. Corrige la medición, no las líneas de aviso: usa un calibre más fino o registra todos los dígitos que da.

### Los detalles

- **La poca resolución estrecha los límites.** Redondear a 0.01 mm convirtió en cero la mayoría de las diferencias pequeñas, así que MR̄ bajó de 0.00658 a 0.00421 mm y los límites se cerraron. Entonces un perno normal pareció una causa especial.
- **Compara el incremento con σ̂.** Aquí el incremento (0.01 mm) es cerca de 1.7 veces la desviación estándar del proceso medida con el instrumento fino (0.00583 mm). Es demasiado grueso para una gráfica de control.
- **La revisión es sobre la gráfica, no sobre las piezas.** Los pernos siempre estuvieron bien. Lo que cambió es qué tan bien los describen las mediciones.
- **Corrige la medición, no los límites.** Abrir los límites a mano o ignorar las señales solo esconde el problema. Usa un instrumento con mejor resolución, o registra todos los dígitos que el instrumento ya da.

## Errores comunes

- **Redondear al anotar.** Muchos instrumentos leen más fino que los números que la gente escribe. Redondear en la hoja de registro es la causa más común de datos con poca resolución.
- **Juzgar la resolución solo contra la tolerancia.** Un instrumento puede servir para aceptar piezas contra una tolerancia amplia y aun así ser demasiado grueso para graficar un proceso capaz, cuya variación es mucho menor que la tolerancia.
- **Perseguir falsas alarmas.** Cuando una gráfica señala seguido y nunca se encuentra una causa, haz esta revisión antes de volver a parar la línea.
- **Creer que más datos ayudarán.** Más lecturas con poca resolución no agregan resolución. Los límites siguen demasiado estrechos sin importar cuántos puntos juntes.

## Preguntas frecuentes

### ¿Qué significa "datos con poca resolución"?

Datos cuyos valores registrados avanzan en pasos grandes comparados con la variación del proceso, así que las lecturas se amontonan en unos pocos valores. El término en inglés, *chunky data*, viene de los escritos de Donald Wheeler sobre gráficas de comportamiento del proceso.

### ¿Qué tan fino debe ser el incremento de medición?

Para graficar, el incremento debe ser menor que la desviación estándar de corto plazo del proceso, y de preferencia mucho menor. Una guía común en el análisis de sistemas de medición es que la resolución no sea mayor que una décima parte de la dispersión del proceso (unas 6σ). Para ver el panorama completo del error de medición, haz un [análisis del sistema de medición](learn:measurement-system-analysis-explained).

### ¿La poca resolución afecta los índices de capacidad?

Sí, aunque de forma menos directa. Cp y Cpk con la sigma dentro de subgrupos usan los mismos rangos que la gráfica, así que también se distorsionan. La desviación estándar general se afecta menos, pero el histograma de estos datos muestra picos altos con huecos entre ellos.

### ¿Puedo corregir los datos con poca resolución después?

En realidad no. Los dígitos perdidos no se recuperan. Puedes volver a medir piezas retenidas con un instrumento más fino, como en el ejemplo, y cambiar la recolección de datos para que registre la resolución completa de ahí en adelante.
