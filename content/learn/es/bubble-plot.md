---
title: Gráfica de burbujas: tres variables en una gráfica de dispersión
description: Cómo una gráfica de burbujas añade una tercera variable como tamaño, por qué el área (no el radio) debe seguir a los datos, y un ejemplo para priorizar prensas.
slug: grafica-de-burbujas
category: graphs
tools: graph.bubble
related: scatterplot, matrix-plot, heatmap, pareto-chart, graph-builder
updated: 2026-12-02
---

Una **gráfica de burbujas** es una [gráfica de dispersión](learn:scatterplot) en la que cada punto es un círculo cuyo tamaño muestra una tercera variable. La posición da dos variables con precisión, y el tamaño añade una idea aproximada de una tercera, como volumen, costo o cantidad. Funciona con unas pocas decenas de elementos como máximo, donde cada burbuja es algo que puedes nombrar: una máquina, un producto, un proveedor o una línea.

## En palabras sencillas

Una gráfica de burbujas es una gráfica de dispersión donde cada punto es una burbuja cuyo tamaño muestra un tercer número. Dónde está la burbuja da dos números con precisión, como la edad de una máquina y su tiempo muerto, y su tamaño agrega una idea aproximada de un tercero, como cuánto produce la máquina. Funciona mejor con unas cuantas decenas de cosas que puedes nombrar, como máquinas, productos o proveedores.

## Cuándo usarla

- Quieres ordenar o priorizar elementos que difieren en tres medidas a la vez, por ejemplo máquinas por antigüedad, tiempo muerto y producción.
- La tercera variable indica "cuánto está en juego", como volumen o costo, y basta una comparación aproximada.
- Hay pocos elementos, de unos 5 a 30, para poder rotular cada burbuja.

Para leer con precisión la tercera variable, usa mejor una tabla, una segunda gráfica o un color con leyenda. Las personas juzgan las áreas con mucha menos exactitud que las posiciones.

## Cómo funciona

1. Ubica cada elemento en (x, y), como en una gráfica de dispersión.
2. Dibuja alrededor del punto un círculo cuya **área** sea proporcional a la tercera variable, z. Como el área de un círculo crece con el cuadrado del radio, el radio sigue a la raíz cuadrada:

```formula
radio = c × √z
```

donde c es un factor de escala elegido para que la burbuja más grande no tape la gráfica.

3. Dibuja primero las burbujas más grandes, o hazlas semitransparentes, para que las pequeñas no queden ocultas.
4. Añade una leyenda de tamaños con dos o tres burbujas de referencia, y rotula las burbujas si hay espacio.

La variable del tamaño debe ser cero o positiva. Los valores negativos, como una utilidad que puede ser pérdida, necesitan otra codificación, como el color.

## Ejemplo

Una gerente de mantenimiento tiene presupuesto para reconstruir una de siete prensas de inyección. Para cada una reúne su antigüedad, su tiempo muerto no planeado de los últimos seis meses (horas promedio por mes) y su producción mensual promedio (miles de piezas).

| Prensa | Antigüedad (años) | Tiempo muerto (h/mes) | Producción (miles de piezas/mes) |
| --- | --- | --- | --- |
| P1 | 3 | 4.5 | 120 |
| P2 | 5 | 6.0 | 210 |
| P3 | 8 | 5.2 | 180 |
| P4 | 11 | 9.8 | 95 |
| P5 | 14 | 8.1 | 160 |
| P6 | 17 | 14.6 | 60 |
| P7 | 21 | 16.9 | 140 |

Una gráfica de burbujas pone la antigüedad en el eje horizontal, el tiempo muerto en el vertical y la producción como tamaño de burbuja. Las burbujas suben de abajo a la izquierda hacia arriba a la derecha: las prensas más viejas pierden más horas (la correlación entre antigüedad y tiempo muerto es 0.93). Las dos prensas de arriba a la derecha, P6 y P7, tienen el mayor tiempo muerto, pero sus burbujas difieren: la producción de P7, de 140 mil piezas al mes, es más del doble de las 60 mil de P6, así que una hora perdida en P7 cuesta más piezas. P7 es la candidata natural. P4, con tiempo muerto moderado y una burbuja pequeña, puede esperar.

La escala importa. La producción va de 60 a 210 mil, una razón de 3.5. Con el área proporcional a la producción, la burbuja de P2 tiene un radio √3.5 = 1.87 veces el de P6 y se ve unas 3.5 veces más grande, que es lo correcto. Si el radio se hiciera proporcional a la producción, la burbuja de P2 cubriría 3.5² = 12.25 veces el área de la de P6 y exageraría la diferencia por un factor de 3.5.

## Cómo interpretar los resultados

### En palabras sencillas

Las prensas más viejas pierden más horas: las burbujas suben de abajo a la izquierda hacia arriba a la derecha. Las prensas P6 y P7 tienen el mayor tiempo muerto, pero la burbuja de P7 es más del doble de grande, porque hace 140 mil piezas al mes contra 60 mil de P6, así que cada hora perdida en P7 cuesta más piezas. P7 es la primera prensa que hay que reparar. Usa el tamaño de las burbujas para ordenar y lee los números exactos en la tabla.

### Los detalles

- **Lee primero la posición.** Los dos ejes llevan la información precisa. El patrón de los centros de las burbujas es una gráfica de dispersión como cualquier otra.
- **Usa el tamaño para ordenar, no para medir.** "P7 produce mucho más que P6" es una lectura segura; "P2 produce 3.5 veces lo de P6" se lee mejor en la tabla.
- **Busca burbujas grandes en la esquina mala.** En gráficas de priorización, las burbujas grandes donde ambos ejes son desfavorables son donde más rinde actuar.
- **Revisa la leyenda de tamaños.** Asegúrate de que la gráfica escale el área, no el radio, y fíjate qué representan la burbuja más pequeña y la más grande.

## Errores comunes

- **Escalar el radio con los datos.** Exagera cada diferencia al elevarla al cuadrado. El área debe ser proporcional al valor.
- **Demasiadas burbujas.** Con más de unas decenas, las burbujas se enciman en una mancha. Usa un [mapa de calor](learn:heatmap) o una [gráfica de dispersión agrupada](learn:binned-scatterplot) para conjuntos grandes.
- **Esconder burbujas pequeñas tras las grandes.** Dibuja primero las grandes o usa transparencia.
- **Añadir sombreado 3D o perspectiva.** Hace que las burbujas parezcan esferas, cuyo volumen aparente engaña todavía más.
- **Codificar como tamaño la variable más importante.** Pon la variable que más importa en un eje, donde se lee con exactitud.

## Preguntas frecuentes

### ¿El tamaño de la burbuja debe representar el radio o el área?

El área. El ojo juzga un círculo por su área, así que el área debe ser proporcional al valor, con lo que el radio queda proporcional a la raíz cuadrada del valor.

### ¿Cuántas burbujas puede mostrar una gráfica de burbujas?

Con claridad, de unas 5 a 30. Más allá, los rótulos y las superposiciones se vuelven un problema.

### ¿Puedo mostrar una cuarta variable?

Sí, con color para una categoría como planta o familia de producto. Más de cuatro variables en una gráfica suele ser difícil de leer; considera una [gráfica de matriz](learn:matrix-plot) o una [gráfica de coordenadas paralelas](learn:parallel-coordinates-plot).

### ¿Cuándo es mejor una gráfica de burbujas que una tabla?

Cuando el patrón entre elementos importa más que los números exactos, como al priorizar prensas para una reconstrucción. Cuando la gente necesita los valores exactos, dales también la tabla.
