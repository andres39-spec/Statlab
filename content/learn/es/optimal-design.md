---
title: Diseño D-óptimo: cuándo y cómo usar un diseño óptimo
description: Qué son los diseños D-óptimos y otros diseños óptimos, cuándo no sirve un diseño estándar, cómo eligen corridas los algoritmos y un ejemplo con restricciones.
slug: diseno-optimo
category: doe
tools: stat.doe.optimal
related: response-surface-design, mixture-design, factorial-design, doe-explained, regression-analysis
updated: 2026-12-27
---

Un **diseño óptimo** es un experimento cuyas corridas elige una computadora para que un modelo dado sea lo más preciso posible, con las corridas que puedes pagar y los ajustes que tienes permitidos. Un **diseño D-óptimo** maximiza el determinante de X′X, la matriz de información del modelo, lo que hace lo más pequeña posible la región de confianza conjunta de los coeficientes. Los diseños óptimos cubren los huecos que dejan los diseños factoriales y de superficie de respuesta estándar: presupuestos de corridas que no cuadran, regiones con restricciones y mezclas de tipos de factores.

## En palabras sencillas

Los planes de experimentos estándar suponen que puedes probar cada combinación de ajustes en las esquinas de una caja. Los procesos reales a menudo prohíben algunas esquinas, o solo te alcanza para un número impar de corridas. Un diseño óptimo deja que una computadora elija las corridas que fijarán tu modelo con la mayor precisión posible dentro de los ajustes permitidos y las corridas que puedes pagar, como elegir los mejores lugares para una foto de grupo en un cuarto de forma rara.

## Cuándo usarlo

- Algunas combinaciones de ajustes son imposibles o peligrosas, así que un diseño en cuadrado o en cubo no cabe en la región factible.
- Tu presupuesto de corridas no coincide con ningún diseño estándar, por ejemplo 10 corridas para un modelo cuadrático en dos factores.
- Combinas tipos de factores: continuos, categóricos con tres o más niveles y componentes de mezcla.
- Quieres agregar corridas a un experimento ya hecho y necesitas las que más ayudan al modelo.

## Cómo funciona

Das cuatro cosas: el modelo (por ejemplo, un cuadrático completo), los ajustes candidatos o la región factible, las restricciones y el número de corridas N. Llama X a la matriz del modelo de N × p, una fila por corrida y una columna por término.

```formula
Criterio D: maximizar det(X′X)
Eficiencia D relativa del diseño 1 frente al 2 = ( det(X₁′X₁) / det(X₂′X₂) )^(1/p)
```

Una eficiencia D relativa de 0.5 significa que el diseño 1 necesita cerca del doble de corridas para igualar la precisión del diseño 2.

No hay una fórmula para el mejor diseño, así que el software busca. Un **algoritmo de intercambio** parte de un conjunto aleatorio de corridas, cambia una corrida a la vez por un candidato que aumente det(X′X) y se detiene cuando ningún cambio ayuda. Como puede quedarse en un óptimo local, se reinicia desde muchos diseños aleatorios y se conserva el mejor. Varios diseños pueden ser igual de buenos, así que dos programas, o dos ejecuciones del mismo programa, pueden devolver diseños distintos pero equivalentes.

Existen otros criterios. Los diseños **I-óptimos** minimizan la varianza de predicción promedio sobre la región, lo que conviene en superficies de respuesta donde la meta es predecir. Los **A-óptimos** minimizan la varianza promedio de los coeficientes. Los D-óptimos tienden a llevar las corridas a los bordes de la región; los I-óptimos ponen más corridas en el interior.

StatLab busca por D-optimalidad entre los ajustes que enumeras para cada factor, deja fuera los que incumplen una condición que escribes (como `'Temperatura' + 2 * 'Tiempo' >= 200`), y puede conservar las corridas ya hechas y elegir las que faltan, o elegir entre las filas de una hoja. Cuando todavía no hay un modelo en el que confiar, puede en cambio separar las corridas lo más posible, el criterio de distancia. No busca por A ni I-optimalidad, pero imprime los números que comparan diseños con ellas:

```formula
Eficiencia D = det(X′X)^(1/p) / N
Eficiencia A = p / (N · traza (X′X)⁻¹)
Eficiencia G = p / (N · mayor apalancamiento sobre los ajustes)
Varianza media de predicción = promedio de x′(X′X)⁻¹x sobre los ajustes
```

Una eficiencia de 100% es la de un diseño ortogonal con todos los factores en sus extremos, a la que un modelo cuadrático o una región restringida no pueden llegar; usa estos números para comparar diseños del mismo modelo y ajustes, no como una calificación sobre 100.

## Ejemplo

Una línea de recubrimiento cura piezas en un horno. La temperatura puede ir de 160 a 200 °C y el tiempo de 10 a 30 min, pero no toda combinación sirve: con una dosis de calor menor que 200 (temperatura en °C más el doble del tiempo en minutos) el recubrimiento queda blando, y arriba de 240 se amarillenta. La región factible es un hexágono dentro del rectángulo de 160–200 °C por 10–30 min, con dos esquinas cortadas: 160 °C por 10 min y 200 °C por 30 min. El equipo puede pagar 10 corridas y quiere un modelo cuadrático completo en los dos factores (6 coeficientes).

Una búsqueda por intercambio sobre una malla de 61 candidatos factibles (pasos de 5 °C y 2.5 min), reiniciada 300 veces, encontró el diseño D-óptimo: los seis vértices del hexágono más el centro, con tres de esos siete puntos corridos dos veces. Quince acomodos distintos de las réplicas empataron como mejores. Uno de ellos:

| Temperatura (°C) | Tiempo (min) | Corridas |
| --- | --- | --- |
| 160 | 20 | 2 |
| 160 | 30 | 2 |
| 180 | 10 | 1 |
| 180 | 20 | 2 |
| 180 | 30 | 1 |
| 200 | 10 | 1 |
| 200 | 20 | 1 |

```chart
{"type": "scatter", "title": "Puntos del diseño D-óptimo en la ventana de curado factible", "x": [160, 160, 180, 180, 180, 200, 200], "y": [20, 30, 10, 20, 30, 10, 20], "xLabel": "Temperatura (°C)", "yLabel": "Tiempo (min)"}
```

Dos alternativas hechas a mano, comparadas en la misma escala codificada:

| Diseño (10 corridas) | det(X′X) | Eficiencia D relativa |
| --- | --- | --- |
| D-óptimo: vértices + centro, 3 réplicas | 640 | 1.00 |
| Vértices + 4 puntos centrales | 384 | 0.92 |
| Malla 3 × 3 reducida a 170–190 °C y 15–25 min, + 1 central | 0.12 | 0.24 |

La malla reducida es lo que muchos hacen cuando las esquinas están prohibidas: encogen todo el diseño hasta que cabe. Sale caro. La varianza de cada coeficiente cuadrático (en unidades codificadas) es 6.9σ² con la malla reducida, contra 0.86σ² y 1.0σ² con el diseño D-óptimo mostrado.

## Cómo interpretar los resultados

### En palabras sencillas

El mejor plan de 10 corridas usa cada esquina de la región permitida, incluidas las dos esquinas nuevas que se crearon donde se recortaron las zonas blanda y amarillenta, más el centro, y repite tres de esos puntos. El atajo común de encoger todo el plan hacia adentro para que quepa es mucho peor: hace varias veces menos precisas las partes curvas del modelo. Amontonar las corridas extra en el centro en lugar de repetir esquinas también cuesta algo de precisión. Muchos acomodos de las repeticiones empatan como los mejores, así que elige el más fácil de correr. Y si la respuesta pudiera curvarse más de lo que permite el modelo, añade unas cuantas corridas para revisarlo.

### Los detalles

- **La cobertura de la región manda en la precisión.** El diseño D-óptimo corre en todos los vértices de la región factible, incluidas las esquinas nuevas que crean los dos cortes, en lugar de encoger los rangos.
- **Las réplicas van donde más ayudan.** Replicar vértices en lugar de amontonar cuatro corridas en el centro subió la eficiencia de 0.92 a 1.00. Si necesitas una mejor estimación del error puro o una prueba de falta de ajuste, aún puedes elegir más puntos centrales a propósito.
- **La eficiencia es relativa al modelo.** Este diseño es óptimo para un modelo cuadrático. Si la respuesta real necesita un término cúbico, el diseño no tiene puntos de sobra para detectarlo. Agrega algunas corridas para falta de ajuste si tienes dudas.
- **Las soluciones equivalentes son normales.** Aquí empataron quince acomodos. Elige el más fácil de correr.

## Errores comunes

- **Encoger un diseño estándar para que cumpla una restricción.** En el ejemplo, la malla reducida necesitaría unas cuatro veces más corridas para igualar al diseño D-óptimo.
- **Especificar el modelo equivocado.** Un diseño óptimo solo es óptimo para el modelo que le das. Incluye los términos que de verdad vas a ajustar.
- **Usar el mínimo de corridas.** Con N igual al número de coeficientes no queda nada para el error ni para la falta de ajuste. Agrega cuatro corridas o más.
- **Confiar en una sola búsqueda.** Usa muchos arranques aleatorios y verifica que el mejor determinante se repita.

## Preguntas frecuentes

### ¿D-óptimo o I-óptimo?

Usa D-óptimo cuando la meta es estimar efectos y decidir qué términos importan, como en cribado o trabajo factorial. Usa I-óptimo cuando la meta es predecir la respuesta en toda la región, como al optimizar con un modelo cuadrático.

### ¿Un diseño D-óptimo es mejor que uno estándar?

Cuando un diseño estándar cabe en tu región y tu presupuesto, suele ser D-óptimo o casi, y es más fácil de explicar. Los diseños óptimos valen la pena cuando las restricciones o el presupuesto hacen incómodos a los estándar.

### ¿Puedo aumentar un experimento existente?

Sí. Fija las corridas ya hechas y deja que el algoritmo agregue las corridas nuevas que más aumentan det(X′X) para el modelo ampliado, por ejemplo para agregar términos cuadráticos a un factorial.

### ¿Por qué dos programas dan diseños D-óptimos distintos?

La búsqueda usa arranques aleatorios y suele encontrar uno de varios diseños con el mismo determinante. Compara sus eficiencias, no sus listas de corridas.
