---
title: Gráfica de valores individuales: cada dato por grupo
description: Qué muestra una gráfica de valores individuales, por qué supera a una de caja o de medias en grupos pequeños, y un ejemplo con adhesivo de tres proveedores.
slug: grafica-de-valores-individuales
category: graphs
tools: graph.individual-value
related: boxplot, dotplot, interval-plot, one-way-anova, two-sample-t-test
updated: 2026-12-03
---

Una **gráfica de valores individuales** muestra cada observación como un punto, en una columna vertical por grupo, sobre una escala común. No se resume nada: ves cuántos valores tiene cada grupo, dónde están, cómo se dispersan y si algún grupo se parte en dos o lleva un valor suelto. Es la gráfica más honesta para comparar grupos cuando cada uno tiene solo unos cuantos valores.

## En palabras sencillas

Una gráfica de valores individuales muestra cada medición como un punto, en una columna por grupo, en una escala común. No se promedia nada, así que ves cuántos valores tiene cada grupo, dónde se ubican, cómo se dispersan y si un grupo se divide en montones o trae un valor suelto. Es la forma más honesta de comparar grupos que tienen solo unos cuantos valores cada uno.

## Cuándo usarla

- Comparas algunos grupos con muestras pequeñas, de unos 3 a 30 valores cada uno: corridas de prueba, proveedores, dispositivos, operadores.
- Vas a hacer una [prueba t de 2 muestras](learn:two-sample-t-test) o un [ANOVA de un factor](learn:one-way-anova) y quieres ver primero los datos crudos.
- Una [gráfica de caja](learn:boxplot) se construiría con muy pocos puntos para significar algo.
- Quieres mostrarle a un público no estadístico exactamente lo que se midió.

## Cómo funciona

1. Coloca los grupos en el eje horizontal y la medición en el eje vertical.
2. Dibuja cada valor como un punto sobre su grupo.
3. Cuando varios valores son iguales o casi iguales, muévelos de lado para que no se tapen: ponlos lado a lado, centrados en el grupo, o desplaza cada uno una cantidad pequeña al azar (jitter). En ambos casos los puntos se mueven solo en horizontal, así que sus valores nunca cambian.
4. Si quieres, añade un símbolo para la media o la mediana de cada grupo, una línea que una las medias o un [intervalo de confianza](learn:interval-plot).

Como no se calculan cuartiles ni intervalos de clase, la gráfica funciona con cualquier tamaño de grupo, incluso con dos o tres valores, y con grupos de tamaños distintos.

## Ejemplo

Una planta une soportes de aluminio con un adhesivo estructural y quiere calificar una segunda fuente. El laboratorio pega 8 probetas con adhesivo de cada uno de tres proveedores y mide la resistencia al corte por traslape en MPa. El requisito mínimo es 11.0 MPa.

| Proveedor | Resistencia (MPa) |
| --- | --- |
| A | 12.6, 12.1, 12.9, 12.3, 11.8, 12.5, 12.7, 12.2 |
| B | 11.5, 12.0, 11.2, 12.3, 11.7, 11.9, 11.4, 12.1 |
| C | 12.9, 10.6, 13.1, 10.4, 12.8, 10.9, 13.0, 10.7 |

```chart
{"type": "scatter", "title": "Gráfica de valores individuales de resistencia al corte por proveedor", "x": [1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3], "y": [12.6, 12.1, 12.9, 12.3, 11.8, 12.5, 12.7, 12.2, 11.5, 12.0, 11.2, 12.3, 11.7, 11.9, 11.4, 12.1, 12.9, 10.6, 13.1, 10.4, 12.8, 10.9, 13.0, 10.7], "xLabel": "Proveedor (1 = A, 2 = B, 3 = C)", "yLabel": "Resistencia al corte (MPa)"}
```

Las estadísticas resumen:

| Proveedor | Media | Mediana | Desv. est. | Mín. | Máx. |
| --- | --- | --- | --- | --- | --- |
| A | 12.39 | 12.40 | 0.356 | 11.8 | 12.9 |
| B | 11.76 | 11.80 | 0.378 | 11.2 | 12.3 |
| C | 11.80 | 11.85 | 1.240 | 10.4 | 13.1 |

Solo con los números, B y C parecen iguales: sus medias difieren en 0.04 MPa. La gráfica muestra que no se parecen en nada. B es un solo grupo compacto. C son dos grupos: cuatro probetas entre 12.8 y 13.1 MPa, más fuertes que cualquiera de B, y cuatro entre 10.4 y 10.9 MPa, todas debajo del requisito de 11.0 MPa. Ninguna probeta de C cae entre 10.9 y 12.8 MPa, así que la mediana de 11.85 MPa de C describe un valor que nunca ocurrió.

El laboratorio revisó los registros de las probetas: el proveedor C había enviado dos tambores, y las cuatro probetas débiles se pegaron todas con el segundo. El hallazgo regresa al proveedor como un problema de variación entre lotes; promediar los dos tambores lo habría escondido. Una gráfica de caja de C también lo habría escondido, con una caja ancha común de 10.6 a 13.0 MPa.

## Cómo interpretar los resultados

### En palabras sencillas

Por sus promedios, los proveedores B y C se ven iguales, pero los puntos cuentan otra historia. B es un solo grupo apretado. C son dos montones: cuatro probetas más resistentes que cualquiera de B, y cuatro debajo del requisito de 11.0 MPa, sin nada en medio. Los registros mostraron que las cuatro probetas débiles salieron todas del segundo tambor de C. Así que C tiene un problema de un tambor a otro que un promedio, o incluso una gráfica de caja, escondería. Devuelve el hallazgo al proveedor C, y busca montones ocultos como estos antes de promediar cualquier grupo.

### Los detalles

- **Cuenta los puntos.** Asegúrate de que cada grupo tenga la cantidad de valores que esperas; los resultados faltantes o duplicados se notan de inmediato.
- **Compara centros y dispersiones.** ¿Los grupos se traslapan mucho, o uno queda claramente por encima de otro?
- **Busca grupos dentro de un grupo.** Dos montones en una columna indican un factor oculto, como un lote, un dispositivo o un operador. Encuéntralo antes de promediar nada.
- **Revisa los puntos sueltos.** Un punto lejos de su grupo puede mover mucho la media de una muestra pequeña. Rastréalo hasta su registro.
- **Compara con los requisitos.** Dibuja la especificación o el requisito como línea de referencia y cuenta los puntos que la rebasan.

## Errores comunes

- **Mostrar solo una barra con las medias.** Con 8 valores por grupo, una gráfica de barras de medias esconde la dispersión y los grupos que más importan.
- **Puntos encimados.** Sin desplazamiento, los valores iguales quedan uno sobre otro y el grupo parece más pequeño de lo que es.
- **Leer el desplazamiento como dato.** La posición lateral dentro de una columna no significa nada.
- **Concluir solo con la imagen.** La gráfica muestra qué probar; usa una [prueba t de 2 muestras](learn:two-sample-t-test) o un [ANOVA](learn:one-way-anova) para juzgar si una diferencia de medias supera al azar, y solo después de revisar que cada grupo sea una sola población.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de valores individuales y una gráfica de puntos?

Una [gráfica de puntos](learn:dotplot) apila los valores a lo largo de un eje horizontal, con una fila por grupo. Una gráfica de valores individuales pone cada grupo en una columna vertical, lo que facilita comparar muchos grupos lado a lado y añadir medias o intervalos.

### ¿Cuándo conviene más una gráfica de caja?

Cuando cada grupo tiene más de unos 20 a 30 valores, las columnas de puntos se saturan y una [gráfica de caja](learn:boxplot) las resume con más claridad. Por debajo de eso, muestra los valores individuales.

### ¿Qué es el jitter?

Un pequeño desplazamiento horizontal al azar que se añade a cada punto para que los valores iguales no se encimen. Solo cambia la posición dentro de la columna, nunca el valor medido. Poner los valores iguales lado a lado logra lo mismo sin azar, así que la imagen sale igual cada vez que se dibuja.

### ¿Puedo añadir la media o un intervalo de confianza?

Sí. Un símbolo para la media, o un intervalo para la media como en una [gráfica de intervalos](learn:interval-plot), ayudan a la vista, siempre que los puntos individuales sigan visibles.
