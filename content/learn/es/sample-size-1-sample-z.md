---
title: Tamaño de muestra para la prueba Z de 1 muestra, con fórmula
description: Cómo calcular el tamaño de muestra de una prueba Z de 1 muestra con σ conocida: la fórmula, la potencia exacta, un ejemplo y la curva de potencia.
slug: tamano-de-muestra-z-1-muestra
category: power
tools: stat.power.one-z
related: one-sample-z-test, sample-size-1-sample-t, how-many-samples, hypothesis-testing-explained, sample-size-for-estimation
updated: 2026-12-02
---

El **tamaño de muestra para una prueba Z de 1 muestra** responde a la pregunta: ¿cuántas mediciones necesito para que, si la media del proceso de verdad se movió una cantidad dada, la [prueba Z de 1 muestra](learn:one-sample-z-test) lo detecte con alta probabilidad? Se aplica cuando la desviación estándar σ se conoce por larga experiencia, como una gráfica de control estable. Como σ es conocida, la respuesta sale de una fórmula cerrada sobre la distribución normal, sin aproximaciones.

## En palabras sencillas

Cuando ya sabes por larga experiencia cuánto se dispersa un proceso, por ejemplo por meses de gráficas estables, puedes calcular exactamente cuántas mediciones necesita una revisión. Este cálculo encuentra el número que da una alta probabilidad de detectar un corrimiento del promedio por una cantidad que te importa, como saber cuántos sorbos de café toma notar que alguien cambió el azúcar.

## Cuándo usarlo

- Planeas probar la media de un proceso contra una meta y ya conoces bien σ, por ejemplo por meses de datos de gráficas de control.
- Quieres saber el menor desplazamiento que puede detectar una muestra planeada, o la potencia de un tamaño de muestra que alguien ya eligió.
- Necesitas una primera estimación rápida para una prueba t. La respuesta de Z se queda un poco corta; el [tamaño de muestra para t de 1 muestra](learn:sample-size-1-sample-t) da la cifra exacta cuando σ se estima de la muestra.

## Cómo funciona

Hay cuatro cantidades ligadas; fija tres y obtienes la cuarta:

- **α**, el nivel de significancia (el riesgo de falsa alarma), a menudo 0.05.
- **Potencia**, 1 − β, la probabilidad de detectar el desplazamiento, a menudo 0.80 o 0.90.
- **δ**, el menor desplazamiento de la media que importa en la práctica.
- **n**, el tamaño de muestra, junto con la σ conocida.

Para una prueba bilateral, la potencia exacta es:

```formula
Potencia = Φ(δ√n/σ − z₁₋α/₂) + Φ(−δ√n/σ − z₁₋α/₂)
```

El segundo término es la pequeñísima probabilidad de rechazar del lado equivocado; si lo ignoras y despejas n, obtienes la fórmula conocida:

```formula
n = ( (z₁₋α/₂ + z₁₋β) σ / δ )²
```

Redondea al siguiente número entero. Para una prueba unilateral, cambia z₁₋α/₂ por z₁₋α. Despejada al revés, el menor desplazamiento que detecta una muestra de n es δ = (z₁₋α/₂ + z₁₋β) σ / √n.

## Ejemplo

Una llenadora pone 500 g de salsa en cada frasco. Meses de gráficas de individuos muestran σ = 1.2 g y un proceso estable. Después de cambiar una boquilla, calidad quiere revisar la media con una prueba Z bilateral con α = 0.05, y quiere 90% de potencia para detectar un desplazamiento de 1.0 g en cualquier dirección.

Con z₀.₉₇₅ = 1.960 y z₀.₉₀ = 1.282:

```formula
n = ( (1.960 + 1.282) × 1.2 / 1.0 )² = (3.890)² = 15.13 → 16 frascos
```

Con la fórmula exacta de potencia: 15 frascos dan 0.898, apenas por debajo de la meta; 16 frascos dan 0.915. Si solo importa un desplazamiento en una dirección (un llenado bajo, por ejemplo), una prueba unilateral necesita ((1.645 + 1.282) × 1.2)² = 12.33, es decir 13 frascos, con potencia 0.913.

La curva de potencia muestra cómo crece la potencia con el tamaño del desplazamiento para tres tamaños de muestra:

```chart
{"type": "lines", "title": "Potencia de una prueba Z bilateral de 1 muestra, σ = 1.2 g, α = 0.05", "x": ["0", "0.25", "0.5", "0.75", "1.0", "1.25", "1.5", "1.75", "2.0"], "series": [{"name": "n = 8", "y": [0.05, 0.091, 0.218, 0.424, 0.654, 0.838, 0.942, 0.985, 0.997]}, {"name": "n = 16", "y": [0.05, 0.133, 0.385, 0.705, 0.915, 0.986, 0.999, 1.0, 1.0]}, {"name": "n = 32", "y": [0.05, 0.218, 0.654, 0.942, 0.997, 1.0, 1.0, 1.0, 1.0]}], "xLabel": "Desplazamiento real de la media (g)", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Dieciséis frascos dan 91.5% de probabilidad de detectar un corrimiento de 1.0 g hacia cualquier lado, dado que los frascos suelen quedar a 1.2 g de su promedio; 15 frascos se quedan apenas cortos. Si solo importa el llenado bajo, bastan 13 frascos. Los corrimientos más pequeños son mucho más difíciles: con 16 frascos, un corrimiento de 0.5 g se detecta solo unas 4 veces de cada 10, así que si medio gramo importa, planea más frascos. Duplicar el número de frascos no duplica la probabilidad; hace cerca de 30% más pequeño el corrimiento que puedes detectar. Lee la curva en el corrimiento que te importa.

### Los detalles

- **Con desplazamiento cero, todas las curvas empiezan en α = 0.05.** Es la tasa de falsas alarmas, no un defecto.
- **Duplicar n no duplica la potencia.** Reduce el desplazamiento detectable en un factor de √2: con 8 frascos, 90% de potencia requiere un desplazamiento de unos 1.4 g; con 32 frascos, de unos 0.7 g.
- **Lee el diseño planeado en el desplazamiento que te importa.** Con 16 frascos, un desplazamiento de 1.0 g se detecta 91.5% de las veces y uno de 0.5 g solo 38.5%. Si 0.5 g importa, 16 frascos no alcanzan.
- **El desplazamiento detectable con un presupuesto fijo** suele ser la respuesta más útil. Con 10 frascos, el desplazamiento detectable con 90% de potencia es 3.242 × 1.2 / √10 = 1.23 g.

## Errores comunes

- **Usar el cálculo Z cuando σ no se conoce de verdad.** Si σ sale de la misma muestra pequeña, la prueba es una t y necesita algunas unidades más.
- **Elegir δ según lo que los datos podrían mostrar y no según lo que importa.** δ debe venir del producto: el desplazamiento que causaría rechazos, costaría dinero o rompería una especificación.
- **Subestimar σ.** n crece con σ², así que una σ optimista es el camino más rápido a un estudio sin potencia. Usa la desviación estándar de largo plazo (global), incluida la variación entre turnos o lotes que verá la prueba.
- **Olvidar que las muestras deben ser independientes.** Dieciséis frascos llenados uno tras otro por la misma boquilla en un minuto quizá no representen al proceso.

## Preguntas frecuentes

### ¿Por qué se redondea hacia arriba?

La fórmula da la n con la que la potencia llega exactamente a la meta. Cualquier fracción significa que una muestra menor se quedaría corta, así que tomas la siguiente unidad completa.

### ¿Qué potencia debo usar?

0.80 es un mínimo común y 0.90 es común cuando no detectar un desplazamiento sale caro. Pasar de 0.80 a 0.90 aumenta n cerca de un tercio con α = 0.05.

### ¿La fórmula es exacta?

En el caso bilateral omite la probabilidad de rechazar en la dirección equivocada, que es despreciable para cualquier potencia útil. La fórmula de potencia de arriba es exacta para un proceso normal con σ conocida.

### ¿Cuándo uso la versión t?

Siempre que σ se vaya a estimar con la misma muestra. Consulta [tamaño de muestra para la prueba t de 1 muestra](learn:sample-size-1-sample-t).
