---
title: Gráfica de contorno: cómo leer una superficie de respuesta
description: Qué muestra una gráfica de contorno, cómo se trazan las curvas de nivel con un modelo o una cuadrícula, y un ejemplo de rendimiento de reactor con su óptimo.
slug: grafica-de-contorno
category: graphs
tools: graph.3d.contour
related: 3d-surface-plot, response-surface-design, response-optimizer, 3d-wireframe-plot, heatmap
updated: 2026-12-02
---

Una **gráfica de contorno** muestra cómo cambia una respuesta en función de dos variables, como un mapa topográfico. Las dos variables forman los ejes horizontal y vertical, y unas líneas (curvas de nivel) unen los puntos donde la respuesta tiene el mismo valor, a menudo con bandas de color entre ellas. Las colinas, valles, crestas y sillas de la respuesta se vuelven anillos, óvalos anidados y patrones cruzados que puedes leer directamente, con coordenadas exactas. Es la forma estándar de ver un modelo ajustado de un [diseño de superficie de respuesta](learn:response-surface-design).

## En palabras sencillas

Una gráfica de contorno es como un mapa de excursión. Dos ajustes que puedes cambiar, como la temperatura y el tiempo, van en los lados, y unas líneas unen los puntos donde el resultado, como el rendimiento, es el mismo, como las líneas de un mapa unen puntos de la misma altura. Los anillos marcan una cima, las líneas juntas quieren decir una pendiente fuerte, y las líneas separadas un terreno plano y tolerante donde pequeños cambios en los ajustes casi no importan.

## Cuándo usarla

- Tienes un modelo, por lo general de un experimento diseñado, que predice una respuesta a partir de dos factores, y quieres encontrar los mejores ajustes.
- Necesitas una ventana de operación: la región de ajustes donde la respuesta se mantiene arriba (o abajo) de un objetivo.
- Quieres ver interacciones: cuando el efecto de un factor depende del nivel del otro, los contornos se inclinan.
- Tienes mediciones en una cuadrícula regular, como el espesor a lo largo de una placa, y quieres un mapa de ellas.

## Cómo funciona

1. Define una cuadrícula sobre las dos variables, por ejemplo 50 × 50 puntos en la región experimental.
2. Calcula la respuesta en cada punto de la cuadrícula, con la ecuación ajustada o interpolando los valores medidos.
3. Elige los niveles de los contornos, como cada 1% de rendimiento.
4. Traza la línea donde la respuesta cruza cada nivel, interpolando entre puntos de la cuadrícula.
5. Si quieres, rellena las bandas entre niveles con una escala de color y rotula las líneas con sus valores.

Si el modelo tiene más de dos factores, la gráfica fija los demás en valores constantes, que deben indicarse en la gráfica. Cambiarlos cambia la imagen.

En un modelo cuadrático, la forma de los contornos depende de los signos de la curvatura: óvalos cerrados alrededor de un máximo o un mínimo cuando ambas curvaturas tienen el mismo signo, una silla (hipérbolas que se cruzan) cuando difieren, y bandas largas y paralelas cuando una curvatura es casi cero (una cresta).

## Ejemplo

Una planta química estudió el rendimiento de un lote contra la temperatura del reactor (150 a 190 °C) y el tiempo de reacción (20 a 60 minutos) con un diseño central compuesto. En unidades codificadas, x₁ = (temperatura − 170) / 10 y x₂ = (tiempo − 40) / 10, el modelo ajustado es:

```formula
Rendimiento = 82 + 2.1x₁ + 1.4x₂ − 1.8x₁² − 1.2x₂² − 0.9x₁x₂
```

Al evaluarlo en una cuadrícula gruesa se obtienen los valores con los que se construye una gráfica de contorno (rendimiento en %):

| Tiempo \ Temperatura | 150 °C | 160 °C | 170 °C | 180 °C | 190 °C |
| --- | --- | --- | --- | --- | --- |
| 60 min | 72.2 | 77.9 | 80.0 | 78.5 | 73.4 |
| 50 min | 72.6 | 79.2 | 82.2 | 81.6 | 77.4 |
| 40 min | 70.6 | 78.1 | 82.0 | 82.3 | 79.0 |
| 30 min | 66.2 | 74.6 | 79.4 | 80.6 | 78.2 |
| 20 min | 59.4 | 68.7 | 74.4 | 76.5 | 75.0 |

Dibujada con contornos cada 2% (en una cuadrícula fina), la gráfica muestra óvalos anidados alrededor de un pico:

- **El óptimo.** Al igualar a cero las pendientes del modelo se obtiene el punto estacionario en x₁ = 0.48, x₂ = 0.40, es decir, 174.8 °C y 44.0 minutos, con un rendimiento predicho de 82.8%. Ambas curvaturas son negativas, así que es un máximo.
- **La ventana de operación.** El contorno de 82% encierra más o menos de 168 a 182 °C y de 36 a 53 minutos. En cualquier punto dentro, el rendimiento predicho queda a menos de 0.8 puntos del pico. El contorno de 80% es mucho más amplio, de unos 162 a 188 °C, y se sale por el borde superior de la región en 60 minutos.
- **La inclinación.** Los óvalos se estiran de arriba a la izquierda hacia abajo a la derecha por el término de interacción negativo (−0.9x₁x₂). Un reactor más caliente necesita un lote más corto: 165 °C durante 50 minutos da 81.2%, y 180 °C durante 35 minutos da 81.8%. En esa dirección el rendimiento cae más o menos a la mitad de velocidad que en la dirección perpendicular.

Esa inclinación le sirve a la planta. Si el tiempo de ciclo importa más que la energía, puede operar más caliente y más corto perdiendo poco rendimiento. Un estudio de un factor a la vez, que cambia la temperatura con un tiempo fijo y luego el tiempo con una temperatura fija, fácilmente la habría pasado por alto.

## Cómo interpretar los resultados

### En palabras sencillas

El rendimiento llega a su máximo, cerca de 82.8%, alrededor de 175 °C y 44 minutos. En cualquier punto entre unos 168 y 182 °C y entre 36 y 53 minutos se queda a menos de 0.8 puntos del máximo, una ventana amplia y tolerante. Los anillos están inclinados, así que un reactor más caliente necesita un lote más corto: 180 °C por 35 minutos todavía da cerca de 81.8%. Si el tiempo de ciclo importa, la planta puede trabajar más caliente y más corto y perder poco rendimiento. El mapa solo es confiable dentro del rango que cubrió el experimento.

### Los detalles

- **Anillos cerrados** marcan un pico o un pozo; los rótulos de valor dicen cuál.
- **El espaciado** muestra la pendiente: líneas juntas indican que la respuesta cambia rápido; separadas, que es plana y tolerante.
- **Óvalos o bandas inclinados** indican que los factores interactúan.
- **Contornos que se salen por el borde** indican que la mejor región puede estar fuera del rango probado. No extrapoles; haz más experimentos en esa dirección.
- **Distancia a los datos.** Un modelo solo es confiable dentro de la región que cubrió el diseño.

## Errores comunes

- **Ignorar los otros factores.** Con tres o más factores, una gráfica de contorno es una rebanada. Revisa rebanadas con otros ajustes o usa un [optimizador de respuesta](learn:response-optimizer).
- **Confiar en un mal modelo.** Los contornos de un modelo con R² bajo o falta de ajuste significativa dibujan un mapa muy seguro del ruido.
- **Leer con demasiada precisión entre contornos muy separados.** Añade más niveles o evalúa el modelo en ese punto.
- **Elegir una escala de color que esconde el orden.** Usa una escala que vaya de claro a oscuro, no un arcoíris, para que se distinga lo alto de lo bajo.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de contorno y una de superficie?

Muestran la misma función. Una [gráfica de superficie 3D](learn:3d-surface-plot) la dibuja como un paisaje en perspectiva, útil para una primera impresión. Una gráfica de contorno la ve desde arriba, lo que facilita leer ajustes y valores exactos.

### ¿Por qué mis contornos son óvalos inclinados?

Porque los dos factores interactúan: el mejor nivel de uno depende del nivel del otro. Óvalos alineados con los ejes indican que no hay interacción.

### ¿Qué significa una forma de silla?

La respuesta sube en una dirección y baja en otra a partir del punto estacionario, así que ese punto no es máximo ni mínimo. Los mejores ajustes están en el borde de la región, y un [optimizador de respuesta](learn:response-optimizer) puede encontrarlos.

### ¿Puedo hacer una gráfica de contorno con datos crudos?

Sí, si los datos cubren una cuadrícula o se pueden interpolar sobre una. Con puntos dispersos, la interpolación puede inventar rasgos entre ellos, así que mantén visibles los puntos originales.

### ¿Qué dibuja StatLab con esta tabla?

Gráfica › Gráficas 3D › Gráfica de contorno toma los 25 rendimientos como filas de Temperatura, Tiempo y Rendimiento. Cubren cada combinación de las cinco temperaturas y los cinco tiempos, así que StatLab los dibuja tal como son, sin modelo, y elige niveles redondos cada 5%: 60, 65, 70, 75 y 80%. Nombra el rendimiento más alto de la tabla, 82.3% con 180 °C y 40 minutos, dentro de la región, y el más bajo, 59.4% con 150 °C y 20 minutos, en su borde. Para encontrar el máximo entre los puntos de la cuadrícula, ajusta el modelo con Estadísticas › DOE › Diseño de superficie de respuesta › Analizar diseño de superficie de respuesta.
