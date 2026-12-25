# Pesos de llenado en una llenadora de dos cabezales

¿La llenadora está en su objetivo y sus dos cabezales llenan igual? 30 frascos de café de cada cabezal: estadística descriptiva, una gráfica de caja, las pruebas de valores atípicos de Grubbs y de Dixon, una prueba Z de 1 muestra de cada cabezal contra el objetivo de 502 g, las gráficas de promedio móvil, EWMA y CUSUM y el precontrol del cabezal 1, una prueba t de 2 muestras entre los cabezales, pruebas de equivalencia, las pruebas de Wilcoxon y de Mann-Whitney de sus medianas, bootstraps y una prueba de aleatorización, y las pruebas de su dispersión.

*Preparado por StatLab, Ana · 3 de diciembre de 2026*

*Archivo de proyecto: fill-weights.statlab*

## Datos

| C1 Cabezal 1 | C2 Cabezal 2 |
| ---: | ---: |
| 503.4 | 505 |
| 504.1 | 500.1 |
| 503.4 | 501.2 |
| 500.9 | 504.9 |
| 504.3 | 502.8 |
| 503.6 | 502.8 |
| 502.1 | 501 |
| 503.8 | 499.3 |
| 503.4 | 502.1 |
| 503.3 | 502 |
| 502.9 | 500 |
| 503.7 | 500.8 |
| 501.8 | 501.7 |
| 502.7 | 500.4 |
| 502.2 | 501.7 |
| 503.8 | 501.9 |
| 503 | 501.9 |
| 502.5 | 501 |
| 501.7 | 502.7 |
| 502.5 | 503.1 |
| 502.9 | 502.3 |
| 502.5 | 500.6 |
| 504.8 | 502.9 |
| 504.4 | 501 |
| 498.8 | 503.1 |
| 500.1 | 500.2 |
| 502.6 | 503.2 |
| 502.3 | 501.8 |
| 503.2 | 499.9 |
| 503.2 | 501.3 |

## Nota

*por StatLab · 14 ene 2027, 5:00*

Una llenadora de dos cabezales pone café molido en frascos etiquetados con 500 g. La línea apunta a 502 g para que casi ningún frasco pese menos que su etiqueta, y el largo registro de la báscula de control pone la desviación estándar de la llenadora en 1.5 g. Calidad tomó 30 frascos de cada cabezal (Cabezal 1 y Cabezal 2) y los pesó.

Las preguntas: ¿cada cabezal está en su objetivo de 502 g, y los dos cabezales llenan igual? Cada gramo arriba del objetivo es café regalado. Cada nota va después del resultado que explica: por qué se hizo ese análisis y qué muestra.

## Estadísticas descriptivas

*por StatLab · 14 ene 2027, 5:00*

| Variable | N | N\* | Media | EE de la media | Desv. est. | Mínimo | Q1 | Mediana | Q3 | Máximo |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Head 1 | 25 | 0 | 502.800 | 0.310 | 1.550 | 498.800 | 501.600 | 502.600 | 503.700 | 506.100 |
| Head 2 | 25 | 0 | 501.900 | 0.310 | 1.550 | 498.800 | 501.600 | 502.600 | 503.700 | 506.100 |

![Gráfica de resumen de Head 1: mínimo 498.800, Q1 501.600, mediana 502.600, Q3 503.700, máximo 506.100, media 502.800. Gráfica de resumen de Head 2: mínimo 498.800, Q1 501.600, mediana 502.600, Q3 503.700, máximo 506.100, media 501.900.](data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCA0MDAgMTg0IiB3aWR0aD0iNDAwIiBoZWlnaHQ9IjE4NCIgcm9sZT0iaW1nIiBhcmlhLWxhYmVsPSJHcsOhZmljYSBkZSByZXN1bWVuIGRlIEhlYWQgMTogbcOtbmltbyA0OTguODAwLCBRMSA1MDEuNjAwLCBtZWRpYW5hIDUwMi42MDAsIFEzIDUwMy43MDAsIG3DoXhpbW8gNTA2LjEwMCwgbWVkaWEgNTAyLjgwMC4gR3LDoWZpY2EgZGUgcmVzdW1lbiBkZSBIZWFkIDI6IG3DrW5pbW8gNDk4LjgwMCwgUTEgNTAxLjYwMCwgbWVkaWFuYSA1MDIuNjAwLCBRMyA1MDMuNzAwLCBtw6F4aW1vIDUwNi4xMDAsIG1lZGlhIDUwMS45MDAuIiBmb250LWZhbWlseT0ic3lzdGVtLXVpLCAtYXBwbGUtc3lzdGVtLCAnU2Vnb2UgVUknLCBSb2JvdG8sIEFyaWFsLCBzYW5zLXNlcmlmIiBmb250LXNpemU9IjEzIj48dGl0bGU+R3LDoWZpY2EgZGUgcmVzdW1lbiBkZSBIZWFkIDE6IG3DrW5pbW8gNDk4LjgwMCwgUTEgNTAxLjYwMCwgbWVkaWFuYSA1MDIuNjAwLCBRMyA1MDMuNzAwLCBtw6F4aW1vIDUwNi4xMDAsIG1lZGlhIDUwMi44MDAuIEdyw6FmaWNhIGRlIHJlc3VtZW4gZGUgSGVhZCAyOiBtw61uaW1vIDQ5OC44MDAsIFExIDUwMS42MDAsIG1lZGlhbmEgNTAyLjYwMCwgUTMgNTAzLjcwMCwgbcOheGltbyA1MDYuMTAwLCBtZWRpYSA1MDEuOTAwLjwvdGl0bGU+PHRleHQgeD0iMTYiIHk9IjE2IiBmaWxsPSIjMWIxZjI0IiBmb250LXdlaWdodD0iNjAwIj5IZWFkIDE8L3RleHQ+PGxpbmUgeDE9IjE2IiB5MT0iNjYiIHgyPSIzODQiIHkyPSI2NiIgc3Ryb2tlPSIjYjhiZWM3Ii8+PGxpbmUgeDE9IjE2IiB5MT0iNjYiIHgyPSIxNiIgeTI9IjcwIiBzdHJva2U9IiNiOGJlYzciLz48dGV4dCBkYXRhLXBhcnQ9InRpY2siIHg9IjE2IiB5PSI4MyIgZmlsbD0iIzU3NjA2YiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+NDk4PC90ZXh0PjxsaW5lIHgxPSI4OS42IiB5MT0iNjYiIHgyPSI4OS42IiB5Mj0iNzAiIHN0cm9rZT0iI2I4YmVjNyIvPjx0ZXh0IGRhdGEtcGFydD0idGljayIgeD0iODkuNiIgeT0iODMiIGZpbGw9IiM1NzYwNmIiIHRleHQtYW5jaG9yPSJtaWRkbGUiPjUwMDwvdGV4dD48bGluZSB4MT0iMTYzLjIiIHkxPSI2NiIgeDI9IjE2My4yIiB5Mj0iNzAiIHN0cm9rZT0iI2I4YmVjNyIvPjx0ZXh0IGRhdGEtcGFydD0idGljayIgeD0iMTYzLjIiIHk9IjgzIiBmaWxsPSIjNTc2MDZiIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj41MDI8L3RleHQ+PGxpbmUgeDE9IjIzNi44IiB5MT0iNjYiIHgyPSIyMzYuOCIgeTI9IjcwIiBzdHJva2U9IiNiOGJlYzciLz48dGV4dCBkYXRhLXBhcnQ9InRpY2siIHg9IjIzNi44IiB5PSI4MyIgZmlsbD0iIzU3NjA2YiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+NTA0PC90ZXh0PjxsaW5lIHgxPSIzMTAuNCIgeTE9IjY2IiB4Mj0iMzEwLjQiIHkyPSI3MCIgc3Ryb2tlPSIjYjhiZWM3Ii8+PHRleHQgZGF0YS1wYXJ0PSJ0aWNrIiB4PSIzMTAuNCIgeT0iODMiIGZpbGw9IiM1NzYwNmIiIHRleHQtYW5jaG9yPSJtaWRkbGUiPjUwNjwvdGV4dD48bGluZSB4MT0iMzg0IiB5MT0iNjYiIHgyPSIzODQiIHkyPSI3MCIgc3Ryb2tlPSIjYjhiZWM3Ii8+PHRleHQgZGF0YS1wYXJ0PSJ0aWNrIiB4PSIzODQiIHk9IjgzIiBmaWxsPSIjNTc2MDZiIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj41MDg8L3RleHQ+PGxpbmUgZGF0YS1wYXJ0PSJ3aGlza2VyIiB4MT0iNDUuNDQiIHkxPSI0MSIgeDI9IjE0OC40OCIgeTI9IjQxIiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PGxpbmUgZGF0YS1wYXJ0PSJ3aGlza2VyIiB4MT0iMjI1Ljc2IiB5MT0iNDEiIHgyPSIzMTQuMDgiIHkyPSI0MSIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjEuNSIvPjxsaW5lIHgxPSI0NS40NCIgeTE9IjM1IiB4Mj0iNDUuNDQiIHkyPSI0NyIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjEuNSIvPjxsaW5lIHgxPSIzMTQuMDgiIHkxPSIzNSIgeDI9IjMxNC4wOCIgeTI9IjQ3IiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PHJlY3QgZGF0YS1wYXJ0PSJib3giIHg9IjE0OC40OCIgeT0iMzAiIHdpZHRoPSI3Ny4yOCIgaGVpZ2h0PSIyMiIgZmlsbD0iI2UzZWFmYSIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjEuNSIvPjxsaW5lIGRhdGEtcGFydD0ibWVkaWFuIiB4MT0iMTg1LjI4IiB5MT0iMzAiIHgyPSIxODUuMjgiIHkyPSI1MiIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjIuNSIvPjxwYXRoIGRhdGEtcGFydD0ibWVhbiIgZD0iTTE5Mi42NCAzNUwxOTguNjQgNDFMMTkyLjY0IDQ3TDE4Ni42NCA0MVoiIGZpbGw9IiNiNDIzMTgiIHN0cm9rZT0iI2ZmZmZmZiIvPjx0ZXh0IHg9IjE2IiB5PSIxMDgiIGZpbGw9IiMxYjFmMjQiIGZvbnQtd2VpZ2h0PSI2MDAiPkhlYWQgMjwvdGV4dD48bGluZSB4MT0iMTYiIHkxPSIxNTgiIHgyPSIzODQiIHkyPSIxNTgiIHN0cm9rZT0iI2I4YmVjNyIvPjxsaW5lIHgxPSIxNiIgeTE9IjE1OCIgeDI9IjE2IiB5Mj0iMTYyIiBzdHJva2U9IiNiOGJlYzciLz48dGV4dCBkYXRhLXBhcnQ9InRpY2siIHg9IjE2IiB5PSIxNzUiIGZpbGw9IiM1NzYwNmIiIHRleHQtYW5jaG9yPSJtaWRkbGUiPjQ5ODwvdGV4dD48bGluZSB4MT0iODkuNiIgeTE9IjE1OCIgeDI9Ijg5LjYiIHkyPSIxNjIiIHN0cm9rZT0iI2I4YmVjNyIvPjx0ZXh0IGRhdGEtcGFydD0idGljayIgeD0iODkuNiIgeT0iMTc1IiBmaWxsPSIjNTc2MDZiIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj41MDA8L3RleHQ+PGxpbmUgeDE9IjE2My4yIiB5MT0iMTU4IiB4Mj0iMTYzLjIiIHkyPSIxNjIiIHN0cm9rZT0iI2I4YmVjNyIvPjx0ZXh0IGRhdGEtcGFydD0idGljayIgeD0iMTYzLjIiIHk9IjE3NSIgZmlsbD0iIzU3NjA2YiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+NTAyPC90ZXh0PjxsaW5lIHgxPSIyMzYuOCIgeTE9IjE1OCIgeDI9IjIzNi44IiB5Mj0iMTYyIiBzdHJva2U9IiNiOGJlYzciLz48dGV4dCBkYXRhLXBhcnQ9InRpY2siIHg9IjIzNi44IiB5PSIxNzUiIGZpbGw9IiM1NzYwNmIiIHRleHQtYW5jaG9yPSJtaWRkbGUiPjUwNDwvdGV4dD48bGluZSB4MT0iMzEwLjQiIHkxPSIxNTgiIHgyPSIzMTAuNCIgeTI9IjE2MiIgc3Ryb2tlPSIjYjhiZWM3Ii8+PHRleHQgZGF0YS1wYXJ0PSJ0aWNrIiB4PSIzMTAuNCIgeT0iMTc1IiBmaWxsPSIjNTc2MDZiIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj41MDY8L3RleHQ+PGxpbmUgeDE9IjM4NCIgeTE9IjE1OCIgeDI9IjM4NCIgeTI9IjE2MiIgc3Ryb2tlPSIjYjhiZWM3Ii8+PHRleHQgZGF0YS1wYXJ0PSJ0aWNrIiB4PSIzODQiIHk9IjE3NSIgZmlsbD0iIzU3NjA2YiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+NTA4PC90ZXh0PjxsaW5lIGRhdGEtcGFydD0id2hpc2tlciIgeDE9IjQ1LjQ0IiB5MT0iMTMzIiB4Mj0iMTQ4LjQ4IiB5Mj0iMTMzIiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PGxpbmUgZGF0YS1wYXJ0PSJ3aGlza2VyIiB4MT0iMjI1Ljc2IiB5MT0iMTMzIiB4Mj0iMzE0LjA4IiB5Mj0iMTMzIiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PGxpbmUgeDE9IjQ1LjQ0IiB5MT0iMTI3IiB4Mj0iNDUuNDQiIHkyPSIxMzkiIHN0cm9rZT0iIzFmNGZiZiIgc3Ryb2tlLXdpZHRoPSIxLjUiLz48bGluZSB4MT0iMzE0LjA4IiB5MT0iMTI3IiB4Mj0iMzE0LjA4IiB5Mj0iMTM5IiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PHJlY3QgZGF0YS1wYXJ0PSJib3giIHg9IjE0OC40OCIgeT0iMTIyIiB3aWR0aD0iNzcuMjgiIGhlaWdodD0iMjIiIGZpbGw9IiNlM2VhZmEiIHN0cm9rZT0iIzFmNGZiZiIgc3Ryb2tlLXdpZHRoPSIxLjUiLz48bGluZSBkYXRhLXBhcnQ9Im1lZGlhbiIgeDE9IjE4NS4yOCIgeTE9IjEyMiIgeDI9IjE4NS4yOCIgeTI9IjE0NCIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjIuNSIvPjxwYXRoIGRhdGEtcGFydD0ibWVhbiIgZD0iTTE1OS41MiAxMjdMMTY1LjUyIDEzM0wxNTkuNTIgMTM5TDE1My41MiAxMzNaIiBmaWxsPSIjYjQyMzE4IiBzdHJva2U9IiNmZmZmZmYiLz48L3N2Zz4=)

*Caja de Q1 a Q3 con una línea en la mediana; un rombo en la media; bigotes hasta el mínimo y el máximo.*

### En palabras sencillas

Pediste un resumen de Head 1 y Head 2: dónde quedan los valores, cuánto varían y si alguno se ve fuera de lugar.

Head 1 tiene 25 valores. Su promedio es 502.800, y su mediana, el valor de en medio, con la mitad de los valores por debajo y la mitad por encima, es 502.600. Su desviación estándar, la distancia típica de un valor al promedio, es 1.550: entre más chica, más parecidos son los valores. La mitad central de los valores queda entre 501.600 y 503.700, y todos entre 498.800 y 506.100.

Head 2 tiene 25 valores. Su promedio es 501.900, y su mediana, el valor de en medio, con la mitad de los valores por debajo y la mitad por encima, es 502.600. Su desviación estándar, la distancia típica de un valor al promedio, es 1.550: entre más chica, más parecidos son los valores. La mitad central de los valores queda entre 501.600 y 503.700, y todos entre 498.800 y 506.100. El promedio queda bastante por debajo de la mediana: unos cuantos valores chicos lo jalan hacia abajo, así que la mediana dice mejor cómo es un valor típico.

Siguiente paso: un histograma, una gráfica de barras que cuenta los valores en cada rango, muestra su forma, y una gráfica de control, que los grafica en el orden en que se tomaron, muestra si el proceso se mantuvo estable mientras se tomaban; si no, estos números describen una mezcla de condiciones distintas.

### Los detalles

Head 1 tiene 25 valores. La media (promedio) es 502.800 y la mediana (valor central) es 502.600. Están cerca, así que los valores se reparten de forma pareja a ambos lados del centro. Un valor típico está a unos 1.550 de la media (la desviación estándar). La mitad central de los valores está entre 501.600 y 503.700 (Q1 y Q3), y todos entre 498.800 y 506.100. Si estos valores son una muestra aleatoria de un proceso estable, la media del proceso está entre 502.160 y 503.440 con 95% de confianza: la media ± 2.064 × EE de la media, donde 2.064 es el valor t para 24 grados de libertad.

Head 2 tiene 25 valores. La media (promedio) es 501.900 y la mediana (valor central) es 502.600. La media está bastante abajo de la mediana: unos cuantos valores bajos la jalan hacia abajo, así que los datos se cargan a la izquierda (sesgo a la izquierda). Aquí la mediana describe un valor típico mejor que la media. Un valor típico está a unos 1.550 de la media (la desviación estándar). La mitad central de los valores está entre 501.600 y 503.700 (Q1 y Q3), y todos entre 498.800 y 506.100. Si estos valores son una muestra aleatoria de un proceso estable, la media del proceso está entre 501.260 y 502.540 con 95% de confianza: la media ± 2.064 × EE de la media, donde 2.064 es el valor t para 24 grados de libertad.

La media es la suma de los valores entre N; la desv. est. es la desviación estándar muestral, con N − 1 en el divisor; EE de la media = desv. est./√N. Q1, la mediana y Q3 son los cuantiles en el rango (N + 1)p, interpolados entre valores vecinos (la definición 6 de Hyndman y Fan). Para Head 1: EE de la media = 1.550/√25 = 0.310. Para Head 2: EE de la media = 1.550/√25 = 0.310. La forma se llama sesgada cuando el 3(media − mediana)/desv. est. de Pearson pasa de ±0.5, con al menos 10 valores.

Aprende más: [Descriptive statistics](<https://statlab.cc/learn/descriptive-statistics/>)

## Nota

*por StatLab · 14 ene 2027, 5:00*

Primero, los números (Estadísticas › Estadística básica › Estadísticas descriptivas). El cabezal 1 promedia 502.797 g y el cabezal 2 501.757 g, con desviaciones estándar de 1.262 y 1.378 g, acordes con los 1.5 g de la llenadora. El frasco más ligero del cabezal 1, de 498.8 g, aparece como inusualmente bajo, aunque sigue arriba de la etiqueta.

## Gráfica de caja

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Una gráfica de caja de ambas columnas (Gráfica › Gráfica de caja) pone la mediana del cabezal 1, 502.950 g, arriba de la del cabezal 2, 501.750 g, con cajas de casi la misma altura. Una gráfica no puede decir si una diferencia de un gramo es más que azar; las pruebas de abajo sí.

## Prueba de valores atípicos

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿El frasco de 498.8 g del cabezal 1 es un valor atípico, o solo el extremo ligero del cabezal? La prueba de Grubbs (Estadísticas › Estadística básica › Prueba de valores atípicos) mide el valor más extremo de cada columna en desviaciones estándar desde su media. El frasco más ligero del cabezal 1, 498.800 g en la fila 25, da G = 3.167 y p = 0.01444: un valor atípico con α = 0.05. El más extremo del cabezal 2, 505.000 g en la fila 1, da G = 2.354 y p = 0.415, no es atípico. Una señal es una pregunta, no una razón para borrar: el frasco se queda en las pruebas de abajo, y lo siguiente es leer el registro de la báscula de control para él.

## Prueba de valores atípicos

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

La prueba de Dixon hace la misma pregunta de otra forma (Estadísticas › Estadística básica › Prueba de valores atípicos, Prueba: r₂₂ de Dixon): el hueco entre el frasco extremo y el tercero más cercano, entre el rango sin los dos del otro extremo. Los 498.800 g del cabezal 1 están 2.1 g abajo del tercer frasco más ligero, de 500.9 g: r₂₂ = 0.382 y p = 0.0901, no es atípico con α = 0.05. Los 505.000 g del cabezal 2 dan r₂₂ = 0.360 y p = 0.130. Las pruebas difieren porque el segundo frasco más ligero del cabezal 1, de 500.1 g, también es ligero: r₂₂ lo salta a propósito, para que dos atípicos juntos no se oculten entre sí, mientras que la prueba de Grubbs pesa los 30 frascos a través de la media y la desviación estándar. Con 30 valores la prueba de Grubbs es la más fina; las razones de Dixon están hechas para muestras de unos 3 a 25.

## Z de 1 muestra

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿Cada cabezal está en su objetivo? La prueba Z de 1 muestra (Estadísticas › Estadística básica › Z de 1 muestra) toma la desviación estándar conocida de la llenadora, 1.5 g, en vez de estimarla con 30 frascos, y prueba la media de cada cabezal contra 502 g. Cabezal 1: Z = 2.91 y p = 0.004, con su media entre 502.2599 y 503.3334 g con 95% de confianza, así que llena de más. Cabezal 2: Z = −0.89 y p = 0.374, así que los datos no lo muestran fuera del objetivo: su media está entre 501.2199 y 502.2934 g, que incluye 502 g.

## Z de 1 muestra

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿Qué tan grande tiene que ser un desvío para que 30 frascos lo encuentren? Potencia y tamaño de muestra para la prueba Z de 1 muestra (Estadísticas › Potencia y tamaño de muestra › Z de 1 muestra), con los 1.5 g de la llenadora y α = 0.05, da la probabilidad de encontrar un desvío hacia cualquier lado: 0.446690 para 0.5 g y 0.954631 para 1 g. El desvío de cerca de un gramo del cabezal 1 casi seguro iba a notarse; un desvío de medio gramo en el cabezal 2 se pasaría por alto más veces de las que se encontraría, así que su prueba Z dice poco sobre desvíos tan chicos.

## Gráfica de promedio móvil

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Los 30 frascos del cabezal 1 se llenaron uno tras otro, así que sus pesos pueden mostrar si se desvió del objetivo o estuvo alto todo el tiempo. Una gráfica de promedio móvil (Estadísticas › Gráficas de control › Gráficas ponderadas en el tiempo › Gráfica de promedio móvil) promedia cada frasco con los cuatro anteriores, contra el objetivo de 502 g y los 1.5 g de la llenadora. Sus límites se asientan en 499.988 y 504.012 g, y ningún promedio los pasa: un desvío de media desviación estándar es demasiado pequeño para que cinco frascos a la vez lo muestren.

## Gráfica EWMA

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Una gráfica EWMA (Estadísticas › Gráficas de control › Gráficas ponderadas en el tiempo › Gráfica EWMA) recuerda más atrás: cada punto da al frasco más nuevo un peso de 0.1 y el resto a todos los frascos anteriores, con límites a 2.7 desviaciones estándar del promedio. Pasa su límite superior en los frascos 12 y 24.

## Gráfica CUSUM

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Una gráfica CUSUM (Estadísticas › Gráficas de control › Gráficas ponderadas en el tiempo › Gráfica CUSUM) suma cuánto queda cada frasco arriba de 502 g más allá de una holgura de media desviación estándar. La suma superior sube desde el primer frasco y pasa su límite de decisión de 6 g en el frasco 23, y pone la media del cabezal 1 cerca de 503.013 g: el cabezal ha llenado alto desde el inicio, no se desvió con el tiempo, y eso es lo que corrige bajar su ajuste.

## Precontrol

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

En la línea misma, un operador necesita una regla más simple que una gráfica. El precontrol (Estadísticas › Herramientas de causa dominante › Precontrol) divide los 497 a 507 g de la etiqueta en zonas: verde de 499.5 a 504.5 g, la mitad central; amarilla en los cuartos exteriores; roja más allá. Tomando los frascos del cabezal 1 como el operador los pesaría, los primeros cinco son todos verdes, así que el cabezal califica; desde ahí los frascos van en pares, y los 12 pares dicen continuar: 28 de los 30 frascos son verdes, y los dos amarillos, 504.8 g y 498.8 g, vienen cada uno con un compañero verde. El último frasco espera su par. Con la dispersión y el desvío propios del cabezal, un Cpk de 1.11, un par pide un ajuste el 0.7787% de las veces y un paro el 0.1663%.

## t de 2 muestras

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿Los dos cabezales son distintos? La prueba t de 2 muestras (Estadísticas › Estadística básica › t de 2 muestras), por el método de Welch, ya que nada dice que los cabezales varíen igual, pone el cabezal 1 1.04 g arriba del cabezal 2, con un intervalo de 95% de 0.357 a 1.723 g. T es 3.05 con 57.56 grados de libertad y p = 0.003: los datos dan evidencia fuerte de que los cabezales difieren.

## t de 2 muestras

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿Cuántos frascos necesitaría la próxima comparación de los cabezales? Potencia y tamaño de muestra para la prueba t de 2 muestras (Estadísticas › Potencia y tamaño de muestra › t de 2 muestras) encuentra el número más chico de cada cabezal que da una potencia de 0.9 con α = 0.05: 49 para una diferencia de 1 g, con potencia de 0.904339, y 191 para 0.5 g, con potencia de 0.901347. Encontrar la mitad de la diferencia pide cerca de cuatro veces los frascos.

## 1 muestra

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

La prueba Z no encontró desvío en el cabezal 2, pero no encontrarlo no es mostrar que no lo hay: con menos frascos cualquier prueba no encuentra nada. La prueba de equivalencia de 1 muestra (Estadísticas › Pruebas de equivalencia › 1 muestra) hace la pregunta al revés: ¿el cabezal 2 está a menos de 1 g del objetivo, un límite fijado antes de pesar? Su media menos 502 g es −0.24 g, y el intervalo de 90%, de −0.67 a 0.18 g, queda dentro de ±1 g, así que ambas pruebas unilaterales rechazan (p = 0.003): se muestra que el cabezal 2 está en su objetivo con un margen de 1 g.

## 2 muestras

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿Los cabezales pueden contar como iguales, a menos de 1 g uno del otro? La prueba de equivalencia de 2 muestras (Estadísticas › Pruebas de equivalencia › 2 muestras) pone el cabezal 2 1.04 g debajo del cabezal 1 (−1.04), con un intervalo de 90% de −1.61 a −0.47 g que pasa de −1 g, y p = 0.546: no se muestra que los cabezales sean equivalentes. Llevar el cabezal 1 a su objetivo también resuelve esto.

## Wilcoxon de 1 muestra

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Las pruebas Z y t suponen pesos más o menos normales, y el cabezal 1 tiene un frasco ligero. La prueba de Wilcoxon de 1 muestra (Estadísticas › No paramétricas › Wilcoxon de 1 muestra) prueba la mediana de cada cabezal contra 502 g sin ese supuesto, solo con simetría. Cabezal 1: p = 0.0007769, con su mediana entre 502.500 y 503.300 g con 95.03% de confianza. Cabezal 2: p = 0.2446, con su mediana entre 501.200 y 502.250 g. Los mismos veredictos que la prueba Z: el cabezal 1 llena de más y el cabezal 2 no muestra desvío. El cabezal 2 prueba 29 frascos, no 30: uno pesa exactamente 502 g y la prueba lo deja fuera.

## Mann-Whitney

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

La prueba de Mann-Whitney (Estadísticas › No paramétricas › Mann-Whitney) compara los cabezales por rangos: W = 1136.5, con un valor p exacto de 0.0008274. Pone la mediana del cabezal 1 1.200 g arriba de la del cabezal 2, entre 0.500 y 1.900 g con 95.04% de confianza, cerca de los 1.04 g de la prueba t.

## Bootstrap de 2 muestras

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

El bootstrap pone un intervalo a la diferencia de las medianas sin rangos ni curva normal. El bootstrap de 2 muestras (Estadísticas › Remuestreo › Bootstrap de 2 muestras) toma 30 frascos de los 30 de cada cabezal, con reemplazo, 10,000 veces, y calcula cada vez la diferencia de las medianas: la mediana del cabezal 1, 502.95 g, está 1.200 g arriba de la del cabezal 2, 501.75 g, y 95% de las diferencias remuestreadas caen entre 0.550 y 2.150 g, todas arriba de 0. La semilla, 2026, da las mismas remuestras cada vez que corre el proyecto.

## Prueba de aleatorización

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Si los cabezales llenaran igual, no importaría de qué cabezal salió cada frasco. La prueba de aleatorización (Estadísticas › Remuestreo › Prueba de aleatorización) reparte al azar los 60 frascos entre los cabezales 10,000 veces: solo 30 repartos separaron las medias tanto como los 1.040 g que muestran los cabezales, p = 0.003, con un error estándar de 0.00055 por las mezclas. El mismo veredicto que la prueba t de 2 muestras, sin suponer nada sobre la forma de los pesos.

## 1 varianza

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿La dispersión de cada cabezal cabe en los 1.5 g de la llenadora? La prueba de 1 varianza (Estadísticas › Estadística básica › 1 varianza) prueba la desviación estándar de cada cabezal contra ese valor, con el método de Bonett, que no necesita datos normales, y con la prueba de chi-cuadrada, que sí. El cabezal 1, con 1.2620 g, da p = 0.444 con Bonett y 0.249 con chi-cuadrada; el cabezal 2, con 1.3778 g, 0.590 y 0.589. La dispersión de ningún cabezal difiere del registro de la llenadora. El intervalo de Bonett del cabezal 1, de 0.8524 a 1.9992 g, es más ancho que el de chi-cuadrada, de 1.0051 a 1.6966 g: el método de Bonett toma en cuenta la cola larga que le da su frasco ligero, donde la prueba de chi-cuadrada supone datos normales.

## Bootstrap de 1 muestra

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

El bootstrap de 1 muestra (Estadísticas › Remuestreo › Bootstrap de 1 muestra) da a la desviación estándar de cada cabezal un intervalo sin suponer datos normales, a partir de 10,000 remuestras de sus 30 frascos: los 1.2620 g del cabezal 1 están entre 0.7681 y 1.6617 g, los 1.3778 g del cabezal 2 entre 0.9866 y 1.6900 g. Ambos contienen los 1.5 g de la llenadora, como encontraron las pruebas de arriba.

## 1 varianza

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿30 frascos notarían un cabezal cuya dispersión creció? Potencia y tamaño de muestra para 1 varianza (Estadísticas › Potencia y tamaño de muestra › 1 varianza), para la prueba de chi-cuadrada de que la desviación estándar está arriba de la de la llenadora, da una potencia de 0.558949 si fuera 1.25 veces la de la llenadora y 0.923468 si fuera 1.5 veces: un crecimiento grande se notaría, uno moderado solo cerca de la mitad de las veces.

## 2 varianzas

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿Los cabezales varían igual? La prueba de 2 varianzas (Estadísticas › Estadística básica › 2 varianzas) pone la razón de sus desviaciones estándar en 0.915966, y ni la prueba de Bonett (p = 0.713) ni la de Levene (p = 0.422) encuentran diferencia. La prueba t de Welch de arriba no necesitaba dispersiones iguales, y de todos modos los cabezales las tienen: mover la media del cabezal 1 es todo el ajuste.

## 2 varianzas

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

¿Qué tan distintas deben ser las dispersiones de los cabezales para que 30 frascos de cada uno lo muestren? Potencia y tamaño de muestra para 2 varianzas (Estadísticas › Potencia y tamaño de muestra › 2 varianzas), para la prueba de Levene con potencia de 0.8, encuentra las razones de desviaciones estándar que detecta: abajo de 0.552012 o arriba de 1.81155. La razón de los cabezales, 0.915966, queda muy dentro de ese rango, así que la prueba de arriba tampoco habría distinguido una razón tan cercana a 1 de dispersiones iguales.

## Tamaño de muestra para intervalos de tolerancia

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Para prometer a los clientes un rango que contenga 95% de los frascos, con 95% de confianza, un intervalo de tolerancia necesita suficientes frascos. Tamaño de muestra para intervalos de tolerancia (Estadísticas › Potencia y tamaño de muestra › Tamaño de muestra para intervalos de tolerancia) muestra lo que darían 30 y 100 frascos por cabezal. Con 30, un intervalo normal cubre más de 99.776% de los frascos solo 5% de las veces, así que es ancho; y uno sin el supuesto de normalidad, del frasco más ligero al más pesado, cubre 95% con solo 44.65% de confianza. Con 100 frascos el 99.776% del intervalo normal baja a 98.6914%, y el otro llega a 96.29% de confianza.

## Intervalos de tolerancia

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Con los 30 frascos por cabezal ya pesados, un intervalo de tolerancia (Estadísticas › Herramientas de calidad › Intervalos de tolerancia) da el rango mismo: con 95% de confianza, por lo menos el 95% de los frascos del cabezal 1 pesa entre 499.572 y 506.021 g, y del cabezal 2 entre 498.236 y 505.277 g. Cada uno es la media más o menos 2.55489 desviaciones estándar, más ancho que la dispersión de los frascos porque 30 frascos solo la estiman. Sin el supuesto de normalidad, del frasco más ligero al más pesado del cabezal 1, de 498.8 a 504.8 g, cubre 95% con mucha menos confianza, como advirtió el estudio de tamaño de muestra.

## Comparar con un objetivo, dos grupos o más

*por StatLab · 14 ene 2027, 5:00*

## Nota

*por StatLab · 14 ene 2027, 5:00*

Antes de ajustar un cabezal por esa prueba t de 2 muestras, ¿hay algo en los datos que la ponga en duda? El Asistente (Asistente › Comparar con un objetivo, dos grupos o más) ejecuta la prueba y pone a su lado una boleta de revisión, sabiendo que 1 g es la diferencia más chica que importaría y que los frascos están en el orden en que se llenaron. Las seis revisiones salen Bien: 30 frascos por cabezal notarían una diferencia verdadera de 1 g alrededor de 82.2% de las veces; el frasco más alejado, de 498.8 g, no es más raro de lo que permite el azar al mirar los dos cabezales (p = 0.0288843, contra el corte de 0.01 de la boleta); los dos cabezales varían parecido, la dispersión más ancha 1.09 veces la más angosta; y en el orden de llenado nada se mueve, con 1 frasco de 60 fuera de los límites ordinarios. El resultado aguanta.

## Nota

*por StatLab · 14 ene 2027, 5:00*

Hallazgos y acciones:

1\. El cabezal 1 promedia 502.797 g, arriba del objetivo de 502 g y cerca de un gramo arriba del cabezal 2. Acción: bajar el ajuste del cabezal 1 al objetivo.  
2\. El cabezal 2 no muestra un desvío que 30 frascos puedan detectar: su media está entre 501.2199 y 502.2934 g. Acción: ninguna por ahora; pesa más frascos si importa un desvío menor.  
3\. Ambos cabezales mantienen la dispersión de 1.5 g de la llenadora, y la misma entre sí. Acción: ninguna.

Siguiente paso: pesa 30 frascos nuevos del cabezal 1 y pégalos sobre su columna; todos los resultados de este proyecto vuelven a correr con los datos nuevos.

*Hecho con StatLab (statlab.cc), software gratuito que se ofrece tal cual, sin garantía. Verifica de forma independiente los resultados importantes.*
