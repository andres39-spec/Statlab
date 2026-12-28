---
title: Análisis de correspondencia: mapa de una tabla de contingencia
description: Cómo el análisis de correspondencia convierte una tabla de conteos, como defecto por línea, en un mapa de asociaciones, y cómo leer inercia y coordenadas.
slug: analisis-de-correspondencia
category: multivariate
tools: stat.multivariate.correspondence
related: cross-tabulation-chi-square, pareto-chart, principal-components, tally
updated: 2026-12-27
---

El **análisis de correspondencia** convierte una tabla de conteos de dos entradas, como tipo de defecto por línea de producción o tipo de queja por producto, en un mapa de pocas dimensiones. Las filas y columnas asociadas, es decir, que aparecen juntas más seguido de lo que predice la independencia, quedan cerca en el mapa. Es la imagen detrás de una prueba chi-cuadrada: la prueba dice si hay asociación, y el análisis de correspondencia muestra dónde está.

## En palabras sencillas

Una tabla de cuentas, como tipos de defecto por línea de producción, puede esconder su patrón entre decenas de celdas. El análisis de correspondencias dibuja la tabla como un mapa: un tipo de defecto y una línea que aparecen juntos más seguido de lo esperado quedan cerca, en la misma dirección desde el centro, y las categorías sin nada especial quedan cerca del centro. Muestra dónde está el patrón, una vez que una prueba te dijo que hay uno.

## Cuándo usarlo

- Tienes una tabla de conteos con varias filas y columnas, y una [prueba chi-cuadrada](learn:cross-tabulation-chi-square) dice que filas y columnas están relacionadas.
- Quieres ver qué tipos de defecto van con qué líneas, turnos, proveedores o moldes.
- La tabla es demasiado grande para leerla celda por celda, por ejemplo 10 códigos de defecto por 8 máquinas.
- Quieres presentar la asociación a personas que no van a leer residuos estandarizados.

## Cómo funciona

Parte de una tabla N de conteos con total general n.

1. **Perfiles y masas.** Los conteos de cada fila divididos entre su total forman su **perfil**; el total de la fila dividido entre n es su **masa**. Lo mismo para las columnas.
2. **Distancia a la independencia.** Con independencia, todos los perfiles de fila serían iguales al perfil promedio. El estadístico chi-cuadrada mide la desviación total, y la **inercia total** es ese estadístico escalado por el tamaño de muestra:

```formula
Inercia total = χ² / n
```

3. **Descompón.** Una descomposición en valores singulares de la matriz de residuos estandarizados, (pᵢⱼ − rᵢcⱼ)/√(rᵢcⱼ), donde p = N/n y r y c son las masas de filas y columnas, reparte la inercia en dimensiones. La inercia de cada dimensión es su valor singular al cuadrado, y su parte del total dice cuánto de la asociación muestra.
4. **Coordenadas.** Cada fila y cada columna recibe coordenadas en cada dimensión. En el mapa simétrico usual, ambas usan coordenadas principales. Filas cercanas tienen perfiles parecidos; una fila y una columna del mismo lado del origen y lejos de él están asociadas positivamente.

La mayoría de las tablas necesita dos dimensiones; se lee la gráfica de la dimensión 1 contra la dimensión 2.

## Cómo hacerlo en StatLab

Elige **Estadísticas › Multivariado › Análisis de correspondencia** y di qué son tus datos:

- **Dos columnas de categorías, una fila por elemento**, como el defecto y la celda de cada carcasa rechazada, con una columna de frecuencias si cada fila representa varios elementos;
- **Una tabla escrita en columnas de conteos**, como en el ejemplo de abajo, con una columna de nombres para sus filas;
- **Varias columnas de categorías**, para el análisis de correspondencia múltiple.

Después da el **Número de ejes**: 2 dibujan un mapa, 3 o más dibujan también el tercer eje contra los dos primeros. Las filas y columnas (o variables) **suplementarias** se colocan en el mapa, pero no lo trazan, lo que conviene a una categoría con pocos conteos o a un total de otro periodo. Para una tabla, elige el mapa: simétrico, o uno que coloca las filas entre las columnas o las columnas entre las filas, donde la distancia de un punto al otro conjunto sí tiene significado.

StatLab da la prueba chi-cuadrada, la inercia de cada eje y, para cada punto, su calidad, su masa y su parte de la inercia, con su coordenada, correlación al cuadrado y contribución en cada eje; y, si lo pides, la tabla con sus conteos esperados, residuos estandarizados y perfiles. Con varias columnas da también las inercias ajustadas con el método de Greenacre, que el software de calidad habitual no da.

StatLab gira cada eje para que la fila que más contribuye a él tenga una coordenada positiva. Cuando dos ejes tienen exactamente la misma inercia, ninguna dirección es mejor que otra, y StatLab lo dice en lugar de dar coordenadas que no significan nada.

## Ejemplo

Una planta de fundición a presión registra el defecto principal de cada carcasa rechazada de cuatro celdas de fundición durante un mes:

| Defecto | Celda A | Celda B | Celda C | Celda D | Total |
| --- | --- | --- | --- | --- | --- |
| Rayón | 42 | 38 | 15 | 20 | 115 |
| Golpe | 18 | 22 | 30 | 12 | 82 |
| Porosidad | 25 | 12 | 10 | 41 | 88 |
| Grieta | 8 | 9 | 24 | 6 | 47 |
| Rebaba | 14 | 16 | 12 | 15 | 57 |
| Total | 107 | 97 | 91 | 94 | 389 |

La prueba chi-cuadrada de independencia da χ² = 73.46 con 12 grados de libertad, p < 0.001, así que la mezcla de defectos difiere entre celdas. La inercia total es 73.46 / 389 = 0.1888.

| Dimensión | Inercia | Proporción | Acumulada |
| --- | --- | --- | --- |
| 1 | 0.1284 | 68.0% | 68.0% |
| 2 | 0.0583 | 30.9% | 98.9% |
| 3 | 0.0021 | 1.1% | 100% |

```chart
{"type": "bar", "title": "Proporción de la inercia por dimensión", "categories": ["Dimensión 1", "Dimensión 2", "Dimensión 3"], "values": [68.0, 30.9, 1.1], "yLabel": "Proporción de la inercia (%)"}
```

Dos dimensiones muestran el 98.9% de la asociación. Las coordenadas principales:

| Fila | Dim 1 | Dim 2 | | Columna | Dim 1 | Dim 2 |
| --- | --- | --- | --- | --- | --- | --- |
| Rayón | 0.095 | 0.333 | | Celda A | 0.153 | 0.180 |
| Golpe | −0.351 | −0.029 | | Celda B | −0.083 | 0.278 |
| Porosidad | 0.496 | −0.274 | | Celda C | −0.554 | −0.219 |
| Grieta | −0.602 | −0.264 | | Celda D | 0.447 | −0.280 |
| Rebaba | 0.043 | 0.011 | | | | |

Cómo leer el mapa:

- **La dimensión 1** va de la celda D y la porosidad (positiva) a la celda C, las grietas y los golpes (negativa). Porosidad y grietas juntas aportan cerca del 77% de la inercia de esta dimensión. Qué extremo es el positivo no significa nada: otro programa puede mostrar el mismo mapa reflejado.
- **La dimensión 2** separa los rayones, con las celdas A y B (positiva), de la porosidad y las grietas (negativa).
- **La rebaba** queda cerca del origen: las rebabas se reparten entre las celdas en proporción a sus totales, así que no tienen nada propio de una celda.

Los residuos estandarizados de la prueba chi-cuadrada confirman las celdas más fuertes: porosidad en la celda D (+4.28; 41 observados contra 21.3 esperados) y grietas en la celda C (+3.92; 24 contra 11.0). La planta tiene ahora dos investigaciones separadas: gases o venteo en la celda D, y temperatura del dado o expulsión en la celda C, además de una pregunta de manejo por los rayones de las celdas A y B.

## Cómo interpretar los resultados

### En palabras sencillas

La mezcla de defectos sí cambia entre celdas. En el mapa resaltan dos historias: la porosidad va con la celda D, que tuvo 41 carcasas porosas donde se esperaban unas 21, y las grietas van con la celda C, que tuvo 24 donde se esperaban unas 11. Los rayones se inclinan hacia las celdas A y B. Las rebabas quedan cerca del centro, repartidas entre las celdas según su producción. Así que la planta tiene trabajos separados: gas o ventilación en la celda D, temperatura del molde o expulsión en la celda C, y manejo por los rayones en las celdas A y B.

### Los detalles

- **Revisa primero las proporciones de inercia.** Si las dos primeras dimensiones muestran la mayor parte de la inercia, el mapa de dos dimensiones es una imagen fiel.
- **Lee direcciones desde el origen.** Una fila y una columna lejos del origen en la misma dirección están asociadas; direcciones opuestas indican que se evitan.
- **No leas literalmente las distancias entre filas y columnas.** En el mapa simétrico, las distancias entre dos filas o entre dos columnas tienen significado; la distancia de una fila a una columna es solo una guía aproximada.
- **Usa las contribuciones para ver qué define cada dimensión.** Un punto con contribución grande da forma al eje; un punto cerca del origen y con poca masa aporta poco.

## Errores comunes

- **Usarlo con tablas diminutas.** En una tabla de 2 × 2, una prueba chi-cuadrada y las cuatro proporciones lo dicen todo.
- **Ignorar los conteos pequeños.** Filas o columnas con muy pocos conteos pueden quedar lejos del origen por azar; júntalas o trátalas como puntos suplementarios.
- **Leer los puntos cerca del origen como "parecidos".** Cerca del origen significa cerca del perfil promedio, no necesariamente parecidos entre sí de una forma interesante.
- **Olvidar los conteos.** El mapa muestra perfiles, no volúmenes. Los rayones son la categoría más grande, y el mapa no lo muestra; acompáñalo con un [diagrama de Pareto](learn:pareto-chart).

## Preguntas frecuentes

### ¿Qué relación tiene el análisis de correspondencia con la prueba chi-cuadrada?

La inercia total es el estadístico chi-cuadrada dividido entre n, y el mapa descompone ese estadístico en dimensiones. Una prueba chi-cuadrada significativa es una buena razón para dibujar el mapa.

### ¿Qué es la inercia?

La dispersión ponderada de los perfiles de fila (o de columna) alrededor de su promedio, medida con distancias chi-cuadrada. Inercia cero significa que todas las filas tienen el mismo perfil.

### ¿Puedo analizar más de dos variables categóricas?

Sí, con el análisis de correspondencia múltiple, que pone en un mapa las categorías de todas las variables juntas a partir de cada par de variables. Se usa a menudo con respuestas de encuestas. Sus ejes muestran una parte pequeña de la inercia total aunque el mapa sea bueno, porque el acuerdo de cada variable consigo misma cuenta en el total; mira los porcentajes ajustados.

### ¿Qué significa la masa de un punto?

Su parte del conteo total. Los puntos con masa grande atraen los ejes hacia ellos; los puntos con masa pequeña pueden quedar muy lejos con poca influencia.
