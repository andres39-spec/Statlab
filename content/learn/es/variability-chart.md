---
title: Gráfica de variabilidad: compara la dispersión entre factores
description: Qué muestra una gráfica de variabilidad, cómo leer las medias de cada celda y la gráfica de desviaciones estándar, con un ejemplo de volumen de llenado.
slug: grafica-de-variabilidad
category: quality-tools
tools: stat.quality.variability
related: multi-vari-chart, boxplot, test-for-equal-variances, one-way-anova, gage-rr-crossed
updated: 2026-12-24
---

Una **gráfica de variabilidad** muestra cada observación agrupada en una jerarquía de factores, como máquina, luego cabezal, luego pieza. Para cada combinación de niveles (una celda) muestra los valores individuales, su media y su dispersión, normalmente con una segunda gráfica de las desviaciones estándar de las celdas debajo. Muestra de un vistazo qué grupos difieren en nivel, cuáles difieren en dispersión y en qué nivel de la jerarquía entra la variación.

## En palabras sencillas

Cuando los valores pasan por varias capas, como una llenadora, luego una boquilla, luego una botella, ayuda ver dónde entra la variación. Una gráfica de variabilidad agrupa cada valor según esas capas y muestra lado a lado los valores, el promedio y la dispersión de cada grupo, como un árbol genealógico donde cada rama muestra a sus miembros. De un vistazo ves qué grupos quedan más arriba o más abajo y cuáles se dispersan más.

## Cuándo usarla

- Tus datos vienen de una estructura de factores anidados o cruzados: líneas y estaciones, llenadoras y boquillas, moldes y cavidades, operadores y piezas.
- Quieres ver diferencias de dispersión, no solo diferencias de promedios.
- Estás revisando un estudio de medición y quieres ver las lecturas de cada operador en cada pieza.
- Quieres una imagen que acompañe a un [ANOVA](learn:one-way-anova) o a una [prueba de varianzas iguales](learn:test-for-equal-variances), para no confiar a ciegas en los valores p.

## Cómo funciona

1. **Ordena los factores de afuera hacia adentro.** Pon primero el factor más amplio (llenadora) y luego el factor dentro de él (boquilla). El eje x enlista todas las celdas, agrupadas por el factor externo.
2. **Grafica cada observación** en su celda, para ver cada valor y no solo un resumen.
3. **Marca las medias de las celdas** y, si ayuda, las medias de los grupos externos.
4. **Grafica las desviaciones estándar de las celdas** en una segunda gráfica debajo, con el mismo eje x. Una celda con una barra alta varía más que las demás.

Para cada celda con valores x₁ … xₙ:

```formula
Media de la celda = (x₁ + … + xₙ) / n
DE de la celda = √( Σ (xᵢ − x̄)² / (n − 1) )
```

La gráfica responde tres preguntas en orden. ¿Los grupos externos difieren en nivel? ¿Los grupos internos de cada grupo externo difieren en nivel? ¿Alguna celda difiere en dispersión?

## Ejemplo

Una planta de jugos llena botellas de 500 mL en dos llenadoras rotativas, cada una con muchas boquillas. El objetivo de la línea es 501.0 mL, pero la planta consume más jugo del que explican las botellas embarcadas, señal de sobrellenado. El técnico de calidad toma 5 botellas consecutivas de cada una de tres boquillas en cada llenadora y mide el volumen de llenado (mL).

| Llenadora | Boquilla | Botellas (mL) | Media | DE |
| --- | --- | --- | --- | --- |
| 1 | 1 | 500.8, 501.3, 500.5, 501.0, 500.9 | 500.90 | 0.29 |
| 1 | 2 | 501.2, 500.7, 501.0, 501.4, 500.8 | 501.02 | 0.29 |
| 1 | 3 | 500.6, 501.1, 500.9, 500.4, 501.0 | 500.80 | 0.29 |
| 2 | 1 | 501.5, 501.0, 501.3, 501.7, 501.2 | 501.34 | 0.27 |
| 2 | 2 | 501.1, 501.6, 501.4, 500.9, 501.3 | 501.26 | 0.27 |
| 2 | 3 | 502.9, 500.8, 503.6, 501.4, 504.1 | 502.56 | 1.42 |

```chart
{"type": "boxplot", "title": "Volumen de llenado por llenadora y boquilla", "groups": [{"name": "L1 B1", "values": [500.8, 501.3, 500.5, 501.0, 500.9]}, {"name": "L1 B2", "values": [501.2, 500.7, 501.0, 501.4, 500.8]}, {"name": "L1 B3", "values": [500.6, 501.1, 500.9, 500.4, 501.0]}, {"name": "L2 B1", "values": [501.5, 501.0, 501.3, 501.7, 501.2]}, {"name": "L2 B2", "values": [501.1, 501.6, 501.4, 500.9, 501.3]}, {"name": "L2 B3", "values": [502.9, 500.8, 503.6, 501.4, 504.1]}], "yLabel": "Volumen de llenado (mL)"}
```

```chart
{"type": "bar", "title": "Desviación estándar del volumen de llenado por llenadora y boquilla", "categories": ["L1 B1", "L1 B2", "L1 B3", "L2 B1", "L2 B2", "L2 B3"], "values": [0.29, 0.29, 0.29, 0.27, 0.27, 1.42], "yLabel": "Desviación estándar (mL)"}
```

La llenadora 1 promedia 500.91 mL; la llenadora 2, 501.72 mL. Las 30 botellas juntas tienen una desviación estándar de 0.83 mL. Sin la boquilla 3 de la llenadora 2, las otras 25 botellas tienen una desviación estándar de 0.33 mL, y las cinco boquillas normales comparten una desviación estándar combinada dentro de boquilla de unos 0.28 mL.

## Cómo interpretar los resultados

### En palabras sencillas

Una boquilla destaca: la boquilla 3 de la llenadora 2 se dispersa unas cinco veces lo que las demás, saltando de 500.8 a 504.1 mL, algo típico de una válvula de llenado gastada o pegajosa, y causa la mayor parte de la variación de toda la muestra. Aparte de ella, la llenadora 2 corre unos 0.4 mL más alto que la llenadora 1, un problema de ajuste y no de azar. Las boquillas normales de cada llenadora coinciden entre sí. Eso pide dos acciones: reparar la válvula de la boquilla 3, y luego regresar la llenadora 2 a su objetivo de 501.0 mL. Cinco botellas por boquilla solo muestran diferencias grandes como estas.

### Los detalles

- **Una celda tiene otra dispersión.** La boquilla 3 de la llenadora 2 tiene una desviación estándar de 1.42 mL, unas cinco veces la de las demás. Sus valores saltan de 500.8 a 504.1 mL. Una válvula de llenado gastada o que se pega se comporta así. Esa sola boquilla aporta la mayor parte de la variación de toda la muestra.
- **Las llenadoras difieren en nivel.** Aun sin la boquilla mala, la llenadora 2 trabaja unos 0.4 mL más arriba que la llenadora 1 (las boquillas 1 y 2 promedian unos 501.3 mL contra unos 500.9 mL). Eso es un ajuste, no un efecto aleatorio.
- **Dentro de una llenadora, las boquillas buenas coinciden.** Las medias de las boquillas de la llenadora 1 van de 500.80 a 501.02 mL, un intervalo menor que la dispersión de botella a botella, así que no hay evidencia de diferencias entre boquillas ahí.
- **Dos acciones separadas.** Repara la válvula de la boquilla 3 de la llenadora 2, que ataca la dispersión. Luego regresa la llenadora 2 al objetivo de 501.0 mL, que ataca el nivel. Los dos cambios reducen el sobrellenado.
- **Cinco botellas por celda es una muestra pequeña.** Una desviación estándar de 5 valores es aproximada. Una diferencia de cinco veces es clara, pero una diferencia del 20% no lo sería. Usa una [prueba de varianzas iguales](learn:test-for-equal-variances) cuando la diferencia sea menos obvia.
- **Lo que imprime StatLab.** Estadísticas › Herramientas de calidad › Gráfica de variabilidad con Volumen como respuesta, Llenadora y Boquilla como factores anidados y la gráfica de desviaciones estándar abajo da la media y la desviación estándar de cada boquilla (boquilla 3 de la llenadora 2: 502.5600 y 1.4153 mL; las demás de 0.2702 a 0.2915 mL), las medias de las llenadoras, 500.9067 y 501.7200 mL, y los componentes de varianza del modelo anidado: llenadora 28.88%, boquilla dentro de la llenadora 23.01% y botellas dentro de una boquilla 48.10%. Los saltos de la boquilla mala inflan tanto la parte de botella a botella como la de la boquilla, por eso es la gráfica, no solo las partes, la que muestra dónde está el problema.

## Errores comunes

- **Ver solo las medias.** Una celda con la media en el objetivo puede ser la peor, porque sus valores se van a ambos lados. Lee siempre la gráfica de desviaciones estándar.
- **Invertir el orden de los factores.** Poner la boquilla por fuera de la llenadora hace que "boquilla 1" parezca una sola cosa cuando en realidad son dos boquillas distintas en dos máquinas. Anida los factores como está construido el proceso.
- **Muy pocos valores por celda.** Con 2 o 3 valores por celda, las desviaciones estándar brincan y la gráfica puede engañar. Busca al menos 5.
- **Tomar la gráfica como prueba.** Muestra dónde buscar. Confirma una causa sospechada corrigiéndola y comprobando que la dispersión baja.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de variabilidad y una gráfica de caja?

La gráfica de caja resume cada grupo con sus cuartiles. La gráfica de variabilidad acomoda los grupos en una jerarquía de factores, muestra los valores individuales y agrega una gráfica de desviaciones estándar. Con pocos valores por celda, los puntos individuales son más honestos que una caja.

### ¿Qué diferencia hay entre una gráfica de variabilidad y una gráfica multi-vari?

Son parientes cercanas. La [gráfica multi-vari](learn:multi-vari-chart) se organiza alrededor de las familias de variación (dentro de la pieza, de pieza a pieza, de tiempo a tiempo) y une promedios para mostrar desplazamientos. La gráfica de variabilidad se enfoca en comparar el nivel y la dispersión de cada celda entre factores anidados.

### ¿Puedo usar una gráfica de variabilidad en un estudio de medición?

Sí, y es un uso común. Pon el operador por fuera y la pieza por dentro, grafica las lecturas repetidas de cada operador en cada pieza y lee la gráfica de desviaciones estándar para la repetibilidad. Para las cifras, haz un [estudio R&R cruzado](learn:gage-rr-crossed).

### ¿La gráfica de variabilidad necesita datos balanceados?

No. Las celdas pueden tener distinta cantidad de valores. Las desviaciones estándar de las celdas pequeñas son menos confiables, así que dales menos peso al comparar.
