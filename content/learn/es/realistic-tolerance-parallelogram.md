---
title: Paralelogramo de tolerancia realista: tolerancia para una causa
description: Cómo fijar una tolerancia de trabajo para una variable del proceso a partir de su gráfica contra la salida, proyectando la especificación a través de una banda.
slug: paralelogramo-de-tolerancia-realista
category: dominant-cause
tools: stat.dominant-cause.tolerance-parallelogram
related: fitted-line-plot, regression-analysis, scatterplot, variables-search, pre-control, dominant-cause-search-explained
updated: 2026-12-24
---

El **paralelogramo de tolerancia realista** fija con datos una tolerancia para una variable de entrada (una causa), de modo que la salida se mantenga dentro de su especificación. Graficas la salida contra la causa, trazas una banda alrededor de la línea de tendencia y proyectas los límites de especificación de la salida, a través de la banda, sobre el eje de la causa. La banda es un paralelogramo, y el tramo del eje de la causa que permite es la tolerancia realista. El método viene de *World Class Quality* de Keki y Adi Bhote (2.ª ed., 2000), donde sigue al descubrimiento de una causa dominante; este artículo lo explica con sus propias palabras.

## En palabras sencillas

Una vez que sabes qué entrada mueve una salida, como la corriente que fija el espesor de un recubrimiento, todavía tienes que decidir qué tan estrecho mantener esa entrada. Este método responde con datos: grafica la salida contra la entrada, dibuja una banda alrededor de la tendencia lo bastante ancha para contener la dispersión ordinaria, y mira qué tramo de la entrada mantiene toda la banda dentro de los límites de la salida. Como leer una regla a través de una ventana inclinada, la forma de la banda, un paralelogramo, convierte los límites de la salida en límites para la entrada.

## Cuándo usarlo

- Encontraste la variable que mueve la salida, por ejemplo con una [búsqueda de variables](learn:variables-search), y ahora necesitas decidir qué tan estrecho controlarla.
- Una tolerancia de entrada se fijó por costumbre o por el catálogo de un proveedor, y sospechas que está demasiado holgada o innecesariamente estrecha.
- La relación entre la causa y la salida se parece a una línea recta, al menos en el rango que interesa.
- La causa explica la mayor parte de la variación de la salida, así que una gráfica de dispersión muestra una banda estrecha y no una nube.

## Cómo funciona

1. **Reúne pares.** Mide la causa (x) y la salida (y) en 20 a 30 unidades, repartidas en el rango que la causa puede tomar en producción, o uno más amplio.
2. **Ajusta una línea.** La recta de mínimos cuadrados y = b₀ + b₁x da la tendencia, y la desviación estándar de los residuos s mide qué tanto se dispersan los puntos a su alrededor.
3. **Traza la banda.** Traza dos líneas paralelas a la recta ajustada, una arriba y otra abajo. En la versión gráfica del método se trazan a ojo para encerrar todos los puntos. Este artículo usa líneas a ±3s, lo que da la misma respuesta cada vez y cubre casi todas las unidades si la dispersión es más o menos normal.
4. **Proyecta la especificación.** Con una recta creciente, el límite inferior de la causa está donde la línea inferior de la banda cruza el límite inferior de especificación de la salida; el límite superior de la causa está donde la línea superior de la banda cruza el límite superior de especificación:

```formula
x_inf = (LIE_y + 3s − b₀) / b₁
x_sup = (LSE_y − 3s − b₀) / b₁
```

Con una recta decreciente (pendiente negativa), intercambia los papeles: el límite superior de especificación fija el extremo inferior de la tolerancia de la causa, y el límite inferior fija el extremo superior.

5. **Usa el resultado.** El rango de x_inf a x_sup es la tolerancia realista de la causa. Mantener la causa dentro de él mantiene casi todas las unidades dentro de la especificación de la salida.

## Ejemplo

Un taller de galvanoplastia deposita níquel en soportes. El cliente especifica un espesor de 8 a 12 µm, y un estudio anterior mostró que la densidad de corriente es la causa dominante de la variación del espesor. El procedimiento permite de 1.8 a 3.6 A/dm². El ingeniero corre 15 soportes a lo largo del rango y mide cada uno:

| Densidad de corriente (A/dm²) | Espesor (µm) | Densidad de corriente (A/dm²) | Espesor (µm) |
| --- | --- | --- | --- |
| 1.9 | 7.8 | 2.7 | 9.9 |
| 2.0 | 7.7 | 2.8 | 10.5 |
| 2.1 | 8.3 | 2.9 | 10.5 |
| 2.2 | 8.8 | 3.0 | 11.0 |
| 2.3 | 8.7 | 3.1 | 10.9 |
| 2.4 | 8.8 | 3.3 | 12.0 |
| 2.5 | 9.6 | 3.5 | 12.3 |
| 2.6 | 9.7 | | |

```chart
{"type": "scatter", "title": "Espesor del recubrimiento contra densidad de corriente", "x": [1.9, 2.0, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8, 2.9, 3.0, 3.1, 3.3, 3.5], "y": [7.8, 7.7, 8.3, 8.8, 8.7, 8.8, 9.6, 9.7, 9.9, 10.5, 10.5, 11.0, 10.9, 12.0, 12.3], "fit": true, "xLabel": "Densidad de corriente (A/dm²)", "yLabel": "Espesor (µm)"}
```

La recta de mínimos cuadrados es espesor = 2.054 + 2.944 × densidad de corriente, con una desviación estándar de los residuos s = 0.200 µm y R² = 0.982. Las líneas de la banda quedan 3s = 0.60 µm arriba y abajo de la recta ajustada.

- Extremo inferior: (8 + 0.60 − 2.054) / 2.944 = 2.22 A/dm²
- Extremo superior: (12 − 0.60 − 2.054) / 2.944 = 3.17 A/dm²

La tolerancia realista de la densidad de corriente es **de 2.22 a 3.17 A/dm²**. Trazar la banda a ojo alrededor de los 15 puntos (el residuo más grande es 0.32 µm) daría un rango un poco más amplio, de 2.13 a 3.27 A/dm².

## Cómo interpretar los resultados

### En palabras sencillas

Para mantener cada soporte entre 8 y 12 micrómetros, la densidad de corriente debe quedarse entre 2.22 y 3.17 amperes por decímetro cuadrado. El procedimiento escrito permite de 1.8 a 3.6, lo cual es demasiado holgado: en cualquiera de los extremos recubre soportes fuera de los límites, lo que coincide con los rechazos en los datos. La nueva ventana es más angosta pero viable para un rectificador con control automático. La dispersión que no causa la corriente usa cerca de 1.2 de los 4 micrómetros permitidos; el resto es lo que puede usar la corriente. Mantén la corriente dentro de la nueva ventana, por ejemplo con reglas simples de semáforo, en vez de atrapar piezas delgadas y gruesas en la inspección.

### Los detalles

- **El procedimiento actual está demasiado holgado.** A 1.8 A/dm² la recta predice 7.35 µm, y a 3.6 A/dm² predice 12.65 µm. Los dos extremos del rango permitido producen soportes fuera de especificación, lo que coincide con los rechazos en 1.9, 2.0 y 3.5 A/dm² de los datos.
- **La nueva tolerancia es más estrecha pero alcanzable.** Una ventana de unos 0.95 A/dm² es un objetivo realista para un rectificador de galvanoplastia con control de lazo cerrado.
- **Mira cómo se reparte la tolerancia.** La banda ocupa 6s = 1.2 µm de los 4 µm de tolerancia del espesor; esa es la parte causada por todo lo que no es la densidad de corriente. Los 2.8 µm restantes son los que la pendiente deja usar a la densidad de corriente (0.95 × 2.944).
- **Controla la causa, no solo la salida.** Vigilar la densidad de corriente entre 2.22 y 3.17 amperes por decímetro cuadrado, por ejemplo con [precontrol](learn:pre-control), previene los problemas de espesor en lugar de encontrarlos en la inspección.
- **Lo que imprime StatLab.** Estadísticas › Herramientas de causa dominante › Paralelogramo de tolerancia realista con Densidad de corriente como causa, Espesor como salida y los límites 8 y 12 da la recta 2.05366 + 2.9439 × densidad de corriente, S = 0.199831 µm y R² = 98.19%, y, con la banda a ±3 S (0.599494 µm), una tolerancia realista de 2.22353 a 3.17499 A/dm²; con la banda que encierra todos los puntos (0.319009 µm), de 2.12825 a 3.27027 A/dm².

## Errores comunes

- **Usar una causa que no es dominante.** Si la dispersión es una nube amplia, la banda ocupa la mayor parte de la tolerancia de la salida y la tolerancia realista se reduce casi a nada, o desaparece. Encuentra primero la causa dominante.
- **Un rango estrecho de x.** Si todos los datos están en medio del rango, la pendiente se estima mal y la proyección a los límites de especificación es una extrapolación larga. Reparte las unidades en todo el rango, y un poco más allá.
- **Ignorar la curvatura.** Si la relación se curva, una recta ubica mal los límites. Revisa los residuos en una [gráfica de línea ajustada](learn:fitted-line-plot) antes de proyectar.
- **Confundir la dirección de la pendiente.** Con pendiente negativa, el límite superior de la salida fija el límite inferior de la causa. Dibújalo antes de calcular.
- **Olvidar el error de medición en x.** Si la causa se mide mal, la dispersión se ve más amplia de lo que es y la tolerancia sale demasiado estrecha. Revisa primero el instrumento.

## Preguntas frecuentes

### ¿Por qué se llama paralelogramo?

Las dos líneas de la banda son paralelas a la recta ajustada, y los dos límites de especificación de la salida son líneas horizontales. Juntas encierran un paralelogramo, y la proyección de sus esquinas sobre el eje x da la tolerancia.

### ¿Cuántos puntos necesito?

De veinte a treinta es lo común. Con menos puntos, tanto la pendiente como la dispersión son inciertas. Repartir los puntos en todo el rango importa más que agregar muchos puntos en el centro.

### ¿Uso ±3s o un intervalo de predicción?

Los dos son razonables. ±3s es sencillo y responde a la idea de cubrir casi todas las unidades. Un intervalo de predicción del 95% del [análisis de regresión](learn:regression-analysis) también toma en cuenta la incertidumbre de la recta ajustada, y se ensancha hacia los extremos de los datos. Uses el que uses, indícalo junto con el resultado.

### ¿El método puede manejar dos causas?

No directamente. Con dos causas importantes, ajusta un modelo con ambas, por ejemplo con un [análisis de regresión](learn:regression-analysis), y fija las tolerancias juntas, o mantén una causa fija mientras fijas la otra.
