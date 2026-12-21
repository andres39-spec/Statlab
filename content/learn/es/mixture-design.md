---
title: Diseño de mezclas: retícula simplex y centroide, con ejemplo
description: Cómo funcionan los diseños de mezclas cuando los ingredientes deben sumar 100%: retícula simplex y centroide simplex, el modelo de Scheffé y un ejemplo.
slug: diseno-de-mezclas
category: doe
tools: stat.doe.mixture.create, stat.doe.mixture.analyze
related: doe-explained, optimal-design, response-surface-design, response-optimizer, factorial-design
updated: 2026-12-02
---

Un **diseño de mezclas** es un experimento sobre una formulación, donde la respuesta depende de las proporciones de los ingredientes y esas proporciones deben sumar 1 (100%). Como subir un ingrediente obliga a bajar los demás, no puedes variar los componentes de forma independiente como en un [diseño factorial](learn:factorial-design). Los diseños de mezclas ponen las corridas sobre un **simplex** (un triángulo con tres componentes) y ajustan modelos hechos para esa restricción.

## En palabras sencillas

Cuando mezclas ingredientes, como tres grados de hule o las partes de una receta, las proporciones siempre deben sumar 100%: más de uno significa menos de los otros. Un diseño de mezclas planea qué mezclas probar, repartidas en todas las recetas posibles, y ajusta un modelo que respeta esa regla. Muestra qué da cada ingrediente puro, qué pares funcionan mejor juntos que cada uno solo y dónde está la mejor mezcla.

## Cuándo usarlo

- Formulas algo a partir de componentes: mezclas de polímeros, adhesivos, pinturas, aleaciones, concreto, pastas de soldadura, soluciones de limpieza, recetas de alimentos.
- La respuesta depende de las proporciones, no de la cantidad total. (Si la cantidad total también importa, es un factor de proceso aparte.)
- Quieres saber si dos componentes se mezclan de forma lineal o muestran sinergia o antagonismo.
- Necesitas la mejor mezcla, o la región de mezclas que cumple varios requisitos a la vez.

## Cómo funciona

Con q componentes x₁ a x_q, cada uno entre 0 y 1, y x₁ + … + x_q = 1:

- **Retícula simplex {q, m}:** todas las mezclas cuyas proporciones son 0, 1/m, 2/m, …, 1. La retícula {3, 2} tiene los tres componentes puros y las tres mezclas binarias 50:50, 6 corridas. La retícula {3, 3} tiene 10.
- **Centroide simplex:** los componentes puros, todas las mezclas binarias 50:50, todas las mezclas de tres partes iguales y así hasta el centroide global. Con tres componentes son 2³ − 1 = 7 corridas.
- **Diseños aumentados:** agregan mezclas de verificación interiores, como (2/3, 1/6, 1/6), para que el modelo tenga apoyo lejos de los bordes y se pueda probar la falta de ajuste.

Como las proporciones suman 1, un modelo con intercepto es redundante. La opción estándar es el **modelo cuadrático de Scheffé**, sin intercepto:

```formula
ŷ = b₁x₁ + b₂x₂ + b₃x₃ + b₁₂x₁x₂ + b₁₃x₁x₃ + b₂₃x₂x₃
```

Cada bᵢ es la respuesta predicha del componente i puro. Un término binario bᵢⱼ mide la mezcla no lineal: en la mezcla 50:50 de i y j, la respuesta se aparta del promedio en línea recta en bᵢⱼ/4. Un bᵢⱼ positivo indica sinergia; uno negativo, antagonismo. El modelo cúbico especial agrega b₁₂₃x₁x₂x₃, que necesita una mezcla con los tres componentes, como el centroide.

Cuando los componentes tienen límites inferiores o superiores (por ejemplo, un aglutinante entre 5% y 15%), la región factible ya no es el simplex completo. En ese caso usa pseudocomponentes para los límites inferiores, o deja que un [diseño óptimo](learn:optimal-design) elija las corridas dentro de la región restringida.

## Ejemplo

Un compoundeador mezcla tres grados de elastómero termoplástico, A, B y C, para un sello extruido de puerta. La respuesta es la elongación a la ruptura (%). El equipo corre una retícula {3, 2} aumentada: las 6 mezclas de la retícula, el centroide y tres mezclas de verificación interiores, 10 corridas en orden aleatorio.

| Mezcla | A | B | C | Elongación (%) |
| --- | --- | --- | --- | --- |
| 1 | 1 | 0 | 0 | 310 |
| 2 | 0 | 1 | 0 | 402 |
| 3 | 0 | 0 | 1 | 252 |
| 4 | 1/2 | 1/2 | 0 | 408 |
| 5 | 1/2 | 0 | 1/2 | 254 |
| 6 | 0 | 1/2 | 1/2 | 344 |
| 7 | 1/3 | 1/3 | 1/3 | 339 |
| 8 | 2/3 | 1/6 | 1/6 | 341 |
| 9 | 1/6 | 2/3 | 1/6 | 398 |
| 10 | 1/6 | 1/6 | 2/3 | 303 |

El ajuste por mínimos cuadrados del modelo cuadrático de Scheffé es:

```formula
ŷ = 310.8 A + 401.8 B + 253.6 C + 221.4 AB − 91.2 AC + 82.8 BC
```

El R² es 0.990 y la desviación estándar residual es de 8.6 puntos de elongación, con 4 grados de libertad. El error estándar de cada coeficiente binario es 38.1, así que los valores t son 5.82 para AB, −2.40 para AC y 2.18 para BC, contra t₀.₉₇₅,₄ = 2.776. Solo la sinergia A-B queda claramente establecida.

```chart
{"type": "lines", "title": "Elongación a lo largo del borde A-B (sin C)", "x": ["0", "20", "40", "50", "60", "80", "100"], "series": [{"name": "Modelo ajustado", "y": [401.8, 419.1, 418.6, 411.7, 400.4, 364.5, 310.8]}, {"name": "Mezcla en línea recta", "y": [401.8, 383.6, 365.4, 356.3, 347.2, 329.0, 310.8]}], "xLabel": "Proporción de A en una mezcla A-B (%)", "yLabel": "Elongación a la ruptura (%)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Por sí solo, el grado B se estira más, cerca de 402%, y el grado C menos, cerca de 254%. Los grados A y B funcionan mejor juntos que separados: una mezcla mitad y mitad se estira unos 55 puntos más que el promedio simple de los dos. La mejor mezcla encontrada es de cerca de 29% de A y 71% de B sin C, con cerca de 421%, y cualquier proporción de 20% a 40% de A se mantiene arriba de 418%, lo que deja margen para ahorrar si B es el grado caro. Los pares que incluyen a C no quedan claramente resueltos con tan pocas corridas, pero no cambian la mejor región. Confirma la mezcla elegida con lotes nuevos antes de liberarla.

### Los detalles

- **Primero los componentes puros.** B solo da la mayor elongación (unos 402%) y C la menor (unos 254%).
- **Luego los términos de mezcla.** El coeficiente AB de 221 significa que la mezcla A-B 50:50 queda 221/4 = 55 puntos arriba del promedio en línea recta de A y B. La gráfica muestra ese abultamiento.
- **La mejor mezcla no es un componente puro.** Al buscar sobre la superficie ajustada, el máximo es de unos 421% cerca de 29% A, 71% B y nada de C. Si B es el grado más caro, conviene conocer la meseta entre 20% y 40% de A: ahí la predicción se mantiene arriba de 418%.
- **Trata con cuidado los términos débiles.** AC y BC no son significativos con solo 4 grados de libertad. Más corridas cerca de esos bordes los aclararían, pero no cambian la mejor región.
- **Confirma la mezcla elegida** con lotes nuevos antes de liberar la formulación.

## Errores comunes

- **Correr un factorial sobre ingredientes.** "A alto, B alto" es imposible si deben sumar 100%, y tratar un relleno como factor independiente oculta que otra cosa bajó.
- **Ajustar un intercepto.** Con proporciones que suman 1, el intercepto es colineal con los términos lineales. Usa la forma de Scheffé.
- **Leer bᵢ como una pendiente.** En un modelo de mezclas, bᵢ es la respuesta predicha del componente puro, no el efecto de agregar más de él.
- **Solo puntos en los bordes.** Una retícula simple tiene todas las corridas en la frontera salvo el centroide; agrega mezclas interiores para verificar el modelo dentro del triángulo.
- **Ignorar las restricciones.** Si un componente debe quedar entre límites, diseña dentro de esos límites en lugar de probar mezclas que nunca podrías usar.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una retícula simplex y un centroide simplex?

Una retícula usa una malla pareja de proporciones (0, 1/m, …, 1) y sirve para polinomios hasta de grado m. Un centroide usa los componentes puros y las mezclas de partes iguales de cada subconjunto, lo que se ajusta al modelo cúbico especial.

### ¿Cuántas corridas necesito?

Al menos tantas mezclas distintas como términos tenga el modelo (6 para un cuadrático con tres componentes), más algunas mezclas de verificación interiores y réplicas para estimar el error. Con tres componentes, de diez a catorce corridas es lo común.

### ¿Puedo incluir variables de proceso como la temperatura?

Sí, cruzando el diseño de mezclas con un factorial en las variables de proceso o construyendo un diseño óptimo combinado. El número de corridas crece rápido, así que mantén pocas variables de proceso.

### ¿Por qué los coeficientes se ven tan grandes?

Los coeficientes binarios se multiplican por xᵢxⱼ, que vale como máximo 0.25. Un coeficiente de 221 es, por tanto, un efecto de 55 puntos en su punto más alto.
