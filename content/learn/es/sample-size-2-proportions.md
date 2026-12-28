---
title: Tamaño de muestra para comparar dos proporciones (defectuosos)
description: Cuántas unidades por grupo necesitas para comparar dos tasas de defectos o rendimientos: la fórmula normal, la corrección por continuidad y una simulación.
slug: tamano-de-muestra-2-proporciones
category: power
tools: stat.power.two-proportions
related: two-proportions-test, sample-size-1-proportion, cross-tabulation-chi-square, how-many-samples, sample-size-2-sample-t
updated: 2026-12-02
---

El **tamaño de muestra para una prueba de 2 proporciones** es el número de unidades por grupo necesario para que una [prueba de 2 proporciones](learn:two-proportions-test) detecte una diferencia dada entre dos tasas, como el desperdicio antes y después de un cambio o el rendimiento de dos líneas, con la potencia elegida. La fórmula de planeación usual es una aproximación normal; una corrección por continuidad la acerca a las pruebas exactas y corregidas.

## En palabras sencillas

Comparar dos tasas, como la tasa de desperdicio antes y después de un cambio, requiere más piezas de lo que casi todos esperan, porque cada pieza solo dice desperdicio o no. Este cálculo encuentra cuántas piezas necesita cada grupo para tener una buena probabilidad de notar una diferencia dada entre las tasas, como un encuestador que calcula a cuántas personas preguntar antes de declarar una elección cerrada.

## Cuándo usarlo

- Planeas comparar la tasa de defectuosos, el rendimiento o la tasa de fallas de dos grupos independientes: dos procesos, dos proveedores, método viejo contra nuevo.
- El resultado de cada unidad es pasa o no pasa.
- Necesitas saber, antes de correr la prueba, si las unidades que puedes pagar alcanzan para mostrar la diferencia que esperas.

## Cómo funciona

Sean p₁ y p₂ las dos proporciones que quieres distinguir y p̄ = (p₁ + p₂)/2. Para una prueba bilateral con nivel α y potencia 1 − β, el número por grupo es

```formula
n = ( z₁₋α/₂ √(2 p̄ (1 − p̄)) + z₁₋β √(p₁(1 − p₁) + p₂(1 − p₂)) )² / (p₁ − p₂)²
```

El primer término refleja la dispersión bajo la hipótesis nula (ambas tasas iguales a p̄) y el segundo la dispersión bajo la alternativa. Esta fórmula corresponde a la prueba z combinada sin corrección por continuidad. Si vas a usar la prueba exacta de Fisher o la chi-cuadrada con corrección de Yates, que son más conservadoras, usa el tamaño corregido (Fleiss):

```formula
n_cc = (n/4) ( 1 + √( 1 + 4 / (n |p₁ − p₂|) ) )²
```

Lo que manda en n es la diferencia relativa a las propias tasas. Pasar de 6% a 3% es un cambio relativo grande pero absoluto pequeño, y las tasas pequeñas significan pocos eventos por unidad inspeccionada.

## Ejemplo

Una línea de prensas desperdicia 6% de sus piezas. Se espera que una nueva rutina de limpieza de troqueles lo baje a 3%. La planta correrá la rutina vieja y la nueva en conjuntos distintos de piezas y comparará las tasas de desperdicio con una prueba bilateral con α = 0.05 y 80% de potencia.

Aquí p̄ = 0.045, √(2 × 0.045 × 0.955) = 0.2932 y √(0.06 × 0.94 + 0.03 × 0.97) = 0.2924:

```formula
n = (1.960 × 0.2932 + 0.842 × 0.2924)² / 0.03² = 748.4 → 749 piezas por rutina
```

Son 1,498 piezas en total. Con la corrección por continuidad, la respuesta es 814 por rutina.

Una simulación revisa ambas. En 400,000 pruebas simuladas (NumPy, semilla 99), la prueba z combinada sin corrección con 749 piezas por grupo rechazó en 81.0% de los casos, un poco arriba del 80% planeado, así que la fórmula es algo conservadora para esa prueba. La prueba con corrección por continuidad con 814 por grupo rechazó en 80.9%.

Si la rutina nueva solo bajara el desperdicio a 4%, la misma fórmula pediría 1,863 piezas por rutina. Las curvas muestran cómo crece la potencia con el número de piezas en ambos casos:

```chart
{"type": "lines", "title": "Potencia de una prueba bilateral de 2 proporciones desde 6%, α = 0.05", "x": ["100", "200", "300", "400", "500", "600", "700", "800", "900", "1000", "1100", "1200"], "series": [{"name": "Tasa nueva 3%", "y": [0.175, 0.304, 0.426, 0.535, 0.629, 0.708, 0.773, 0.826, 0.867, 0.9, 0.925, 0.944]}, {"name": "Tasa nueva 4%", "y": [0.099, 0.15, 0.202, 0.254, 0.306, 0.356, 0.404, 0.45, 0.495, 0.537, 0.576, 0.613]}], "xLabel": "Piezas por grupo", "yLabel": "Potencia"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Para tener 80% de probabilidad de confirmar una baja del desperdicio de 6% a 3%, corre unas 750 piezas con cada rutina, o unas 815 si la comparación usará un método corregido más estricto; una simulación de 400,000 ensayos coincide. Una mejora más pequeña cuesta mucho más: de 6% a 4% requiere más de 1,800 piezas por rutina. Una prueba con solo 300 piezas de cada una tiene menos de mitad de probabilidad de notar la baja de 6% a 3%, así que un resultado de "sin diferencia" de ella dice poco. La información está en las piezas desperdiciadas, unas 45 y 22 aquí, así que planea según el número de eventos que esperas.

### Los detalles

- **Planea unas 750 piezas por rutina** para tener 80% de probabilidad de confirmar una baja de 6% a 3%, o unas 815 si el análisis usará una prueba corregida o exacta.
- **Una mejora menor cuesta mucho más.** Reducir la diferencia a la mitad (de 6% a 4.5%) multiplica n por más de cuatro, a unas 3,470 por grupo; incluso de 6% a 4% se necesitan más de 1,800.
- **Poca potencia significa no concluyente, no "sin efecto".** Con 300 piezas por rutina la potencia es de solo 43%. Un resultado no significativo de una prueba así dice poco.
- **Cuenta los eventos, no solo las piezas.** Con 749 piezas y tasas de 6% y 3%, esperas unas 45 y 22 piezas desperdiciadas. La información está en esos conteos.

## Errores comunes

- **Usar la fórmula con tasas muy pequeñas sin revisar.** Cuando el número esperado de defectuosos por grupo es menor que unos 10, usa un método exacto o una simulación.
- **Comparar periodos en lugar de grupos aleatorizados.** "El mes pasado contra este mes" mezcla la rutina con todo lo demás que cambió. Alterna las rutinas o asigna al azar qué piezas reciben cuál.
- **Agrupamiento.** Las piezas de la misma bobina o del mismo turno tienden a fallar juntas. Entonces el modelo binomial subestima la variación y la potencia real es menor. Muestrea entre muchas bobinas y turnos.
- **Ignorar el pareo.** Si las dos condiciones se aplican a las mismas piezas, los datos son pareados y necesitan otra prueba, como la de McNemar.

## Preguntas frecuentes

### ¿Por qué las proporciones necesitan tantas más unidades que las mediciones?

Un resultado pasa/no pasa lleva poca información. Si puedes medir la característica detrás de la falla (una dimensión, una fuerza), una [prueba t de 2 muestras](learn:sample-size-2-sample-t) sobre esa medición suele necesitar muchas menos piezas.

### ¿Uso el tamaño corregido o sin corregir?

Usa el que corresponde a la prueba que vas a correr. El tamaño sin corregir sirve para la prueba z simple o la chi-cuadrada; el corregido, para la prueba exacta de Fisher o la chi-cuadrada con corrección de Yates.

### ¿Los grupos pueden tener tamaños distintos?

Sí. La potencia depende de ambos tamaños y, para un total fijo, es máxima cuando son iguales. Los grupos desiguales tienen sentido cuando una condición es más barata de correr.

### ¿Y una prueba unilateral?

Cambia z₁₋α/₂ por z₁₋α. Úsala solo si un cambio en la otra dirección no te interesaría, y decídelo antes de ver los datos.
