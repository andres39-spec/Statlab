---
title: Modelo de efectos mixtos: factores aleatorios y varianzas
description: Cómo un modelo de efectos mixtos maneja factores aleatorios como lotes u operadores, por qué cambia las pruebas F y cómo leer componentes de varianza.
slug: modelo-de-efectos-mixtos
category: anova
tools: stat.anova.mixed
related: general-linear-model, one-way-anova, interaction-plot, gage-rr-crossed, gage-rr-nested
updated: 2026-12-26
---

Un **modelo de efectos mixtos** contiene factores fijos, cuyos niveles específicos elegiste y te importan (dos temperaturas de curado, tres ajustes de máquina), y factores aleatorios, cuyos niveles son una muestra de una población más grande (cinco lotes de todos los que el proveedor fabricará, seis operadores de toda la plantilla). Estima los efectos fijos, divide la variación en **componentes de varianza** para cada fuente aleatoria y, lo más importante, prueba los efectos fijos contra el término de error correcto.

## En palabras sencillas

Algunas cosas de un experimento las eliges a propósito, como dos temperaturas de curado. Otras son solo una muestra de muchas, como cinco lotes de todos los que un proveedor hará jamás. Un modelo de efectos mixtos trata distinto los dos tipos. Pregunta si los ajustes elegidos hacen una diferencia que se mantendrá también en los lotes futuros, no solo en los que tocó probar, y muestra cuánta de la variación viene de cada fuente al azar, como los lotes o los operadores.

## Cuándo usarlo

- Algunos factores son muestras: lotes de material, cargas, piezas, operadores, días, sitios de prueba. Quieres conclusiones que valgan para los lotes u operadores futuros, no solo para los del estudio.
- Quieres saber cuánto aporta cada fuente a la variación total: de lote a lote, dentro del lote, de la medición.
- Un factor fijo está cruzado con uno aleatorio, como una temperatura probada en varios lotes, y necesitas una prueba válida del factor fijo.
- Los datos están desbalanceados, con corridas faltantes, que las fórmulas simples de ANOVA no pueden manejar.

Los [estudios R&R del sistema de medición](learn:gage-rr-crossed) son un caso especial: las piezas y los operadores son aleatorios, y los componentes de varianza son la repetibilidad y la reproducibilidad. Los factores aleatorios anidados, como piezas que mide un solo operador, aparecen en el [R&R anidado](learn:gage-rr-nested). Con solo factores fijos, usa el [modelo lineal general](learn:general-linear-model).

## Cómo funciona

Toma un factor fijo A (a niveles) cruzado con un factor aleatorio B (b niveles), con n réplicas por celda:

```formula
y = μ + αᵢ + Bⱼ + (αB)ᵢⱼ + ε,    Bⱼ ~ N(0, σ²_B),  (αB)ᵢⱼ ~ N(0, σ²_AB),  ε ~ N(0, σ²)
```

Las αᵢ son números fijos por estimar; Bⱼ y (αB)ᵢⱼ son aleatorios y se describen solo por sus varianzas. Las sumas de cuadrados del ANOVA son las mismas que en un análisis de efectos fijos, pero los **cuadrados medios esperados** cambian. En el modelo no restringido que se usa aquí:

| Fuente | Cuadrado medio esperado |
| --- | --- |
| A (fijo) | σ² + nσ²_AB + (efecto fijo de A) |
| B (aleatorio) | σ² + nσ²_AB + a·n·σ²_B |
| A × B (aleatorio) | σ² + nσ²_AB |
| Error | σ² |

Cada prueba F divide entre el cuadrado medio cuya esperanza coincide con todo menos el término probado. Por eso **el factor fijo A se prueba contra la interacción A × B**, no contra el error: la pregunta es si el efecto de A es consistente entre lotes, y la variación de ese efecto de lote a lote es la vara de medir.

Los componentes de varianza salen de igualar los cuadrados medios con sus esperanzas:

```formula
σ̂²_B = (CM_B − CM_AB) / (a·n)    σ̂²_AB = (CM_AB − CM_E) / n    σ̂² = CM_E
```

Este es el estimador de ANOVA (método de momentos). StatLab ajusta los modelos mixtos por **REML** (máxima verosimilitud restringida), que también maneja datos desbalanceados y nunca da una varianza negativa: la que saldría negativa se pone en 0. Con datos balanceados como los del ejemplo, REML da los mismos componentes siempre que ninguna estimación de ANOVA sea negativa.

Con REML no hay cuadrados medios que dividir, así que cada término fijo se prueba con una F armada con sus coeficientes y la covarianza estimada de estos. El **método de Kenward y Roger**, el predeterminado aquí y en el software de calidad habitual, amplía esa covarianza para tomar en cuenta que las varianzas son estimadas y calcula cuántos grados de libertad merece el denominador; con datos balanceados y ninguna varianza en 0 da exactamente las pruebas F de arriba. El **método de Satterthwaite**, la otra opción, solo fija los grados de libertad.

## Cómo hacerlo en StatLab

1. Pon la respuesta en una columna y cada factor en su propia columna, una fila por medición. Puede haber filas faltantes o repetidas de forma dispareja.
2. Elige **Estadísticas › ANOVA › Modelo de efectos mixtos…**, la respuesta, los **factores fijos** y los **factores aleatorios**, y las **covariables** numéricas si las hay.
3. Cuando cada nivel de un factor pertenece a un solo nivel de otro, como los lotes dentro de los proveedores, indícalo en **Factores anidados**.
4. Elige los términos: los factores solos, también sus interacciones de dos factores (por omisión), todas las interacciones, o los que marques. Un término que contiene un factor aleatorio es aleatorio. Un término aleatorio con una sola fila en cada combinación no se distingue del error, así que déjalo fuera: con una corrida por tratamiento y bloque, toma los factores solos.
5. StatLab da la varianza de cada término aleatorio con su parte del total, su error estándar, intervalo y prueba Z; las pruebas F de los términos fijos; los coeficientes; el efecto de cada nivel aleatorio; las medias ajustadas con las comparaciones de Tukey; y las gráficas de los residuos. Las filas con todos los factores pero sin respuesta se predicen, incluso para un lote nuevo.

## Ejemplo

Una planta de ensamble quiere subir la temperatura de curado de un adhesivo estructural de 150 a 170 °C. Como cada lote de adhesivo es un poco distinto, el ingeniero toma al azar cinco lotes de las entregas recientes del proveedor y pega dos probetas de corte por traslape por lote a cada temperatura (20 probetas, corridas en orden aleatorio). Resistencia al corte (MPa):

| Lote | 150 °C | 170 °C |
| --- | --- | --- |
| 1 | 26.3, 26.7 | 28.7, 29.4 |
| 2 | 19.6, 20.2 | 22.4, 22.4 |
| 3 | 24.4, 24.6 | 26.6, 25.7 |
| 4 | 23.7, 23.2 | 24.5, 25.1 |
| 5 | 25.7, 25.9 | 24.8, 24.6 |

```chart
{"type": "lines", "title": "Resistencia media al corte por temperatura de curado para cada lote", "x": ["150 °C", "170 °C"], "series": [{"name": "Lote 1", "y": [26.5, 29.05]}, {"name": "Lote 2", "y": [19.9, 22.4]}, {"name": "Lote 3", "y": [24.5, 26.15]}, {"name": "Lote 4", "y": [23.45, 24.8]}, {"name": "Lote 5", "y": [25.8, 24.7]}], "xLabel": "Temperatura de curado", "yLabel": "Resistencia media al corte (MPa)"}
```

La temperatura es fija; el lote y la interacción temperatura × lote son aleatorios:

| Fuente | GL | SC | CM | F | P | Se prueba contra |
| --- | --- | --- | --- | --- | --- | --- |
| Temperatura | 1 | 9.661 | 9.661 | 4.37 | 0.105 | Temp × Lote |
| Lote | 4 | 92.315 | 23.079 | 10.43 | 0.022 | Temp × Lote |
| Temp × Lote | 4 | 8.847 | 2.212 | 17.35 | < 0.001 | Error |
| Error | 10 | 1.275 | 0.1275 | | | |
| Total | 19 | 112.098 | | | | |

Componentes de varianza:

| Fuente | Varianza | Proporción | Desviación estándar (MPa) |
| --- | --- | --- | --- |
| Lote | 5.217 | 81.7% | 2.284 |
| Temp × Lote | 1.042 | 16.3% | 1.021 |
| Error (de probeta a probeta) | 0.128 | 2.0% | 0.357 |

La ganancia media de 150 a 170 °C es 1.39 MPa. Con el cuadrado medio de la interacción como término de error (4 grados de libertad, t = 2.776), su intervalo de confianza de 95% va de −0.46 a 3.24 MPa.

## Cómo interpretar los resultados

### En palabras sencillas

El curado más caliente subió la resistencia 1.39 MPa en promedio, pero la ganancia varió mucho de un lote a otro: de 2.55 MPa mejor a 1.10 MPa peor. El efecto de la temperatura depende del lote, así que con solo cinco lotes los datos no alcanzan para fijar la ganancia promedio de los lotes futuros: podría estar razonablemente entre 0.46 MPa peor y 3.24 MPa mejor. Tratar los cinco lotes como si fueran los únicos habría afirmado una ganancia segura, lo cual engaña. Las diferencias de un lote a otro son por mucho la mayor fuente de variación, cerca del 82%, así que trabaja con el proveedor en la uniformidad de los lotes y averigua por qué el lote 5 se comporta distinto antes de cambiar el curado.

### Los detalles

- **Los datos no fijan la ganancia por temperatura para lotes futuros.** Va de +2.55 MPa (lote 1) a −1.10 MPa (lote 5). La interacción es grande, mucho más de lo que daría la dispersión de las propias probetas, así que cinco lotes no alcanzan para fijar la ganancia promedio: p = 0.105.
- **Un análisis de efectos fijos engañaría.** Probar la temperatura contra el error de probeta a probeta (CM = 0.1275, 10 grados de libertad) da F = 75.8 y p < 0.001, con un intervalo de 1.03 a 1.75 MPa. Esa respuesta habla solo de estos cinco lotes e ignora que el siguiente lote puede responder distinto.
- **El lote es la fuente dominante de variación.** Las diferencias entre lotes explican cerca de 82% de la varianza; la resistencia de una probeta tiene una desviación estándar de unos 2.5 MPa sumando todas las fuentes aleatorias. Trabajar con el proveedor en la consistencia de los lotes importa más que la temperatura de curado.
- **La medición y la preparación de probetas no son el problema.** Su desviación estándar es de solo 0.36 MPa.
- **Lo que muestra StatLab.** La misma F de 4.37 con 1 y 4 grados de libertad y p = 0.105, los mismos componentes y el mismo intervalo de la ganancia, por REML con el método de Kenward y Roger. Sus pruebas Z de las varianzas dan p = 0.102 para el lote y 0.091 para la interacción, aunque las pruebas F de arriba no dejan duda de ninguna: Z se apoya en que haya muchos niveles, y con cinco casi nunca muestra una varianza que sí existe. Lee mejor el intervalo: de lote a lote, de 1.12 a 24.3 MPa², que dice lo poco que cuentan cinco lotes.
- **Siguiente paso:** averigua por qué el lote 5 se comporta distinto (edad, almacenamiento, otro lote de carga mineral) y prueba más lotes antes de cambiar la temperatura de curado.

## Errores comunes

- **Tratar un factor aleatorio como fijo.** Las pruebas responden entonces una pregunta sobre los lotes específicos del estudio, y los valores p de los factores fijos salen demasiado pequeños.
- **Muy pocos niveles del factor aleatorio.** Con cinco lotes, σ²_B descansa en 4 grados de libertad y es muy incierta. Busca más niveles en lugar de más réplicas por nivel.
- **Leer una varianza de 0 como prueba de que no hay.** Con REML un componente puede salir en 0, donde el método de ANOVA daría un número negativo. Significa que los datos no muestran más dispersión que la del error, no que no exista; StatLab no le da prueba ni intervalo, porque ninguno es válido en esa frontera.
- **Llamar aleatorio a un factor solo porque varía.** Un factor es aleatorio cuando sus niveles son una muestra de una población a la que quieres generalizar; dos hornos específicos que vas a seguir usando son fijos.
- **Confundir réplicas con repeticiones.** Dos lecturas de la misma probeta no son dos probetas; solo miden el instrumento.

## Preguntas frecuentes

### ¿Qué diferencia hay entre factores fijos y aleatorios?

Los niveles de un factor fijo se eligen a propósito y son los únicos que te importan. Los niveles de un factor aleatorio son una muestra de una población más grande, y te importa la variación de la población, no los niveles individuales.

### ¿Qué son los componentes de varianza?

Las partes de la varianza total que vienen de cada fuente aleatoria. Aquí, 5.22 MPa² de los lotes, 1.04 de la interacción lote por temperatura y 0.13 de probeta a probeta.

### ¿Por qué el factor fijo se prueba contra la interacción?

Porque su efecto varía de lote a lote. Para afirmar que el efecto vale para los lotes en general, lo comparas con cuánto varía entre lotes, que es lo que mide el cuadrado medio de la interacción.

### ¿Qué es REML?

La máxima verosimilitud restringida, el método estándar para estimar componentes de varianza en modelos mixtos. Maneja datos desbalanceados y, con datos balanceados y estimaciones positivas, coincide con el método de ANOVA. La máxima verosimilitud simple (ML), la otra opción de StatLab, no cuenta los coeficientes que estima, así que sus varianzas quedan bajas: 4.17 para el lote aquí en vez de 5.22.

### ¿En qué difiere StatLab del software de calidad habitual?

Las opciones por omisión son las mismas: REML, con las pruebas de Kenward y Roger, y la covarianza de las varianzas tomada de la información observada, la curvatura de la verosimilitud en su punto más alto. El software de investigación suele tomar en cambio la información esperada, que da las mismas pruebas con datos balanceados y grados de libertad un poco distintos con datos desbalanceados. Para un término aleatorio en 0, StatLab no da prueba Z, dice que la estimación está en su frontera, y prueba los términos fijos como si no estuviera.
