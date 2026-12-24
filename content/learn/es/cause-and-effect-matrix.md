---
title: Matriz causa-efecto: prioriza las entradas por su efecto
description: Cómo armar una matriz causa-efecto: pondera las salidas, califica cada entrada con 0, 1, 3 o 9, suma y elige qué entradas estudiar, con un ejemplo de pintura.
slug: matriz-causa-efecto
category: improvement
tools: project.ideas.ce-matrix
related: cause-and-effect-diagram, fmea-explained, control-plan, ct-tree, dmaic-explained, pareto-chart
updated: 2026-12-23
---

**Una matriz causa-efecto (matriz C&E) prioriza las entradas de un proceso según qué tanto cree el equipo que cada una afecta las salidas que le importan al cliente.** Las salidas van arriba, cada una con un peso de importancia; las entradas van a un lado, cada una calificada contra cada salida; y el total de cada entrada es la suma de sus calificaciones por los pesos de las salidas. Las entradas con los totales más altos son las primeras que hay que estudiar, y las que se vuelven los renglones de un [AMEF](learn:fmea-explained) de proceso. Va en la fase Analizar de [DMAIC](learn:dmaic-explained), justo después del [diagrama de causa y efecto](learn:cause-and-effect-diagram).

## En palabras sencillas

Una lluvia de ideas muchas veces termina con treinta causas posibles y sin tiempo para revisarlas todas. Una matriz causa-efecto ayuda al equipo a elegir. Primero el equipo dice cuánto le importa al cliente cada resultado. Luego, para cada causa posible, dice qué tanto afecta a cada resultado: nada, poco, algo o mucho. Multiplicar y sumar le da a cada causa un puntaje, y las causas con los puntajes más altos son las que hay que revisar primero con datos. Es como elegir qué reparaciones hacerle a una casa preguntando cuánto afecta cada problema a la seguridad, a la comodidad y a las cuentas, y cuánto te importa cada una de esas cosas.

## Cuándo usarla

- Después de que una espina de pescado o un árbol CT produjeron muchas entradas candidatas.
- Cuando el equipo debe elegir qué entradas medir o llevar a un AMEF.
- Cuando importan varias salidas y una entrada que las daña a todas debe quedar por encima de una que daña solo una.

## Cómo funciona

1. **Lista las salidas** (del SIPOC o del árbol CTQ) arriba, seis como máximo.
2. **Pondera cada salida** del 1 al 10 según su importancia para el cliente.
3. **Lista las entradas** a un lado, cada una con el paso del proceso al que pertenece.
4. **Califica cada entrada contra cada salida.** La escala habitual es 0 (sin efecto), 1 (débil), 3 (moderado) y 9 (fuerte); la distancia entre los números separa los efectos fuertes del resto.
5. **Suma cada entrada:** multiplica cada calificación por el peso de su salida y suma a lo largo del renglón.
6. **Ordena por total** y elige las entradas que se van a estudiar.

```formula
total(entrada) = Σ sobre las salidas de peso(salida) × calificación(entrada, salida)
```

## Cómo llenarla en StatLab

Elige **Proyecto › Ideas y causas › Matriz causa-efecto…**. En la tabla de **salidas**, escribe cada salida y su **peso** (1 a 10), seis como máximo. En la tabla de **entradas**, cada renglón lleva su **paso**, su **entrada** y una calificación contra cada salida en orden (salida 1 a salida 6), 0, 1, 3 o 9; StatLab calcula el **total** de cada entrada como los pesos de las salidas por las calificaciones, sumados, y lo deja en blanco para una entrada que todavía no tiene calificación. Debajo de la tabla suma **todas las entradas** y da el **total promedio**, el promedio sobre las entradas que tienen al menos una calificación, y dibuja las entradas ordenadas por su total. Si el proyecto ya tiene una espina de pescado, una matriz nueva empieza con cada causa de ella como entrada y su categoría como paso, para no perder nada de la lluvia de ideas. Después, un AMEF de proceso nuevo empieza con las entradas calificadas de la última matriz cuyo total está en ese total promedio o por encima de él, de mayor a menor y quince como máximo, cada una como causa con su paso.

## Ejemplo: película delgada en soportes pintados con pintura en polvo

La línea de pintura del ejemplo del [SIPOC](learn:sipoc-diagram) tiene un proyecto sobre película delgada. La espina de pescado del equipo dio nueve causas. El equipo pondera tres salidas: **espesor de película** 10, **adherencia** 8 y **brillo** 4, y califica cada entrada:

| Paso | Entrada | Espesor (10) | Adherencia (8) | Brillo (4) | Total |
| --- | --- | --- | --- | --- | --- |
| Máquinas | Voltaje de la pistola | 9 | 3 | 1 | 118 |
| Métodos | Distancia de la pistola a la pieza | 9 | 1 | 3 | 110 |
| Métodos | Velocidad de la línea | 9 | 1 | 1 | 102 |
| Máquinas | Temperatura de curado | 1 | 9 | 3 | 94 |
| Materiales | Lote de pintura | 3 | 3 | 9 | 90 |
| Materiales | Peso de la capa de conversión | 1 | 9 | 0 | 82 |
| Personal | Capacitación del operador | 3 | 3 | 1 | 58 |
| Entorno | Humedad de la cabina | 3 | 1 | 0 | 38 |
| Mediciones | Calibración del medidor de espesor | 3 | 0 | 0 | 30 |

Para el voltaje de la pistola: 10 × 9 + 8 × 3 + 4 × 1 = 90 + 24 + 4 = 118. Los nueve totales suman 722; todas las entradas tienen calificación, así que el total promedio que muestra StatLab es 722 ÷ 9 = 80.2.

```chart
{"type": "pareto", "title": "Totales de la matriz C&E por entrada", "categories": ["Voltaje de la pistola", "Distancia de la pistola", "Velocidad de la línea", "Temperatura de curado", "Lote de pintura", "Capa de conversión", "Capacitación", "Humedad de la cabina", "Calibración del medidor"], "counts": [118, 110, 102, 94, 90, 82, 58, 38, 30], "yLabel": "Puntaje total"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Tres ajustes de la cabina de pintura quedan arriba: el voltaje de la pistola, qué tan lejos está la pistola de la pieza y qué tan rápido avanza la línea. Los tres afectan mucho el grosor de la pintura, y el grosor es lo que más le importa al cliente. La temperatura del horno y el lote de pintura vienen después, sobre todo por la adherencia y el brillo. La capacitación, la humedad y el medidor quedan al final, pero un puntaje bajo aquí solo quiere decir que el equipo cree que importan menos; no los descarta. El siguiente paso es juntar datos de los ajustes de arriba y ver si el grosor de verdad los sigue.

### Los detalles

- **Orden:** voltaje de la pistola (118), distancia de la pistola (110) y velocidad de la línea (102) van al frente; los tres califican 9 en la salida con peso 10, que es lo que impulsa sus totales.
- **Corte para el AMEF:** seis entradas están en el total promedio, 80.2, o por encima (del voltaje de la pistola con 118 al peso de la capa de conversión con 82); esas seis inician las causas del AMEF de proceso, con sus pasos.
- **Sensibilidad:** el orden depende de los pesos. Con el brillo ponderado en 8 en lugar de 4, el lote de pintura subiría a 3 × 10 + 3 × 8 + 9 × 8 = 126 y encabezaría la tabla, así que los pesos merecen tanta discusión como las calificaciones.
- **La calibración del medidor** califica bajo en efecto, pero un medidor dudoso debilita todas las demás mediciones; revisa el sistema de medición antes del estudio sin importar su lugar.
- La matriz es el juicio del equipo. Confirma las entradas de arriba con datos, como una [gráfica multi-vari](learn:multi-vari-chart), un experimento diseñado o una regresión.

## Errores comunes

- **Calificar todo con 3.** La escala 0, 1, 3, 9 solo funciona cuando el equipo usa sus extremos.
- **Demasiadas salidas.** Más de seis salidas desdibujan el orden.
- **Pesos fijados después de las calificaciones.** Acuerda primero los pesos, o el equipo los ajustará a favor de su entrada favorita.
- **Tomar el total como prueba.** Ordena opiniones; los datos deciden.
- **Calificar solo.** El valor viene de que operadores, ingenieros y gente de calidad califiquen juntos.

## Comprueba lo aprendido

1. *Pesos 10, 8 y 4; calificaciones 3, 3 y 1. ¿Cuál es el total?* 30 + 24 + 4 = 58.
2. *¿Por qué 0, 1, 3 y 9 en lugar de 0 a 3?* La distancia mayor arriba separa los efectos fuertes del resto.
3. *En el ejemplo, ¿qué entradas inician el AMEF de proceso?* Las seis que están en el total promedio, 80.2, o por encima.

## Preguntas frecuentes

### ¿De dónde salen las entradas?

Del [diagrama de causa y efecto](learn:cause-and-effect-diagram), del [árbol CT](learn:ct-tree) o del mapa de proceso. En StatLab, una matriz nueva empieza con las causas de la espina de pescado del proyecto.

### ¿Cuál es la diferencia entre una matriz C&E y un AMEF?

La matriz C&E prioriza las entradas por su efecto en las salidas. Un [AMEF](learn:fmea-explained) de proceso toma las entradas principales y pregunta cómo puede fallar cada una, qué tan grave sería, qué tan seguido pasa y qué tan bien se detectaría, y planea acciones.

### ¿La matriz C&E puede sustituir a la recolección de datos?

No. Enfoca la recolección de datos en las entradas que más probablemente importan, lo que ahorra tiempo, pero solo los datos confirman una causa.
