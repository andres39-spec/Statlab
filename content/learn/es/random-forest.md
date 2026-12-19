---
title: Bosque aleatorio: bagging, muestreo de variables y error OOB
description: Cómo un bosque aleatorio promedia árboles hechos con muestras bootstrap y subconjuntos de entradas, cómo funciona el error OOB y cómo leer la importancia.
slug: bosque-aleatorio
category: predictive
tools: stat.predictive.random-forest
related: decision-tree, gradient-boosting, automated-model-comparison, regression-analysis, bootstrap-one-sample
updated: 2026-12-02
---

Un **bosque aleatorio** es una colección de [árboles de decisión](learn:decision-tree), cada uno construido con una muestra bootstrap de las filas y obligado a elegir cada división entre solo un subconjunto aleatorio de las entradas. El bosque predice promediando los árboles (para un resultado medido) o por voto de mayoría (para una clase). Promediar cancela casi toda la inestabilidad de un solo árbol, y las filas que cada árbol no vio dan una estimación integrada del error de predicción, llamada error fuera de la bolsa (OOB, por sus siglas en inglés).

## En palabras sencillas

Un solo árbol de decisión, una cadena de preguntas de sí o no que lleva a una predicción, puede cambiar mucho si los datos cambian un poco. Un bosque aleatorio hace crecer cientos de árboles, cada uno con una selección un poco distinta de las filas y con unas cuantas entradas al azar para elegir en cada pregunta, y promedia sus respuestas, así como la adivinanza promedio de una multitud le gana a la mayoría de las adivinanzas sueltas. Las filas que cada árbol nunca vio dan una revisión honesta de qué tan bien predice.

## Cuándo usarlo

- Tienes datos de proceso en tabla con varias o muchas entradas y quieres buenas predicciones con poco ajuste.
- Las relaciones pueden ser no lineales, con umbrales e interacciones que no puedes especificar de antemano.
- Quieres ordenar las entradas por cuánto ayudan a predecir, como guía de cuáles merecen un experimento diseñado.
- Tienes al menos unos cientos de filas. Con unas cuantas decenas, un modelo de regresión o un solo árbol chico es más fácil de creer.

## Cómo funciona

1. **Bootstrap.** Saca n filas con reemplazo de las n filas de datos. Algunas filas aparecen dos o más veces; cerca de 37% no aparece.
2. **Construye un árbol con muestreo de variables.** En cada división, elige la mejor división entre solo m entradas tomadas al azar, no entre las p. Los árboles crecen profundos y se detienen en un tamaño mínimo de hoja chico.
3. **Repite y promedia.** Construye B árboles así. La predicción del bosque es su promedio.

```formula
Predicción(x) = (1/B) Σ árbolᵦ(x)
Fracción de filas fuera de una muestra bootstrap = (1 − 1/n)ⁿ ≈ e⁻¹ ≈ 0.368
Var(promedio de B árboles) = ρσ² + (1 − ρ)σ² / B
```

La última línea explica el diseño. σ² es la varianza de la predicción de un árbol y ρ la correlación entre árboles. Más árboles solo reducen el segundo término; el primero se queda. El muestreo de variables baja ρ: cuando las entradas fuertes no siempre están disponibles, los árboles toman formas distintas y sus errores se cancelan mejor. Valores iniciales comunes son m ≈ p/3 para un resultado medido y m ≈ √p para una clase.

**Error fuera de la bolsa (OOB).** Para cada fila, promedia las predicciones de solo los árboles cuya muestra bootstrap dejó fuera esa fila, y compáralas con el valor real. Se comporta como una validación cruzada sin volver a ajustar.

**Importancia por permutación.** Para cada árbol, revuelve una entrada en sus filas fuera de la bolsa y mide cuánto crece el error. Una entrada en la que el bosque se apoya causa un aumento grande; una que no usa, ninguno.

## Ejemplo

Una planta de moldeo tiene registros de 200 piezas de una caracterización de proceso: el alabeo (mm) con cinco entradas, temperatura de fundido (220 a 260 °C), temperatura del molde (40 a 80 °C), presión de sostenimiento (400 a 800 bar), tiempo de sostenimiento (2 a 8 s) y tiempo de enfriamiento (10 a 30 s). El alabeo promedia 1.29 mm con una desviación estándar de 0.27 mm. Los datos son simulados, así que la estructura real se conoce: el alabeo salta cuando el tiempo de enfriamiento baja de 15 s, baja con la presión de sostenimiento y sube con la temperatura del molde, sobre todo cuando el enfriamiento es corto. La temperatura de fundido y el tiempo de sostenimiento tienen efectos chicos.

Un bosque de 300 árboles, con 2 entradas probadas en cada división y al menos 5 piezas por hoja, da un **RMSE OOB de 0.112 mm y un R² OOB de 0.821**. Los árboles individuales del bosque, cada uno juzgado en sus propias filas fuera de la bolsa, solo llegan a 0.178 mm. En promedio, 36.9% de las filas quedó fuera de la bolsa en cada árbol, cerca del 36.7% teórico para n = 200.

```chart
{"type": "lines", "title": "Error fuera de la bolsa contra número de árboles, alabeo de piezas moldeadas", "x": ["10", "25", "50", "100", "150", "200", "250", "300"], "series": [{"name": "2 entradas por división", "y": [0.1414, 0.1233, 0.1158, 0.1155, 0.1155, 0.1145, 0.1128, 0.1123]}, {"name": "Las 5 entradas por división (bagging)", "y": [0.1198, 0.1099, 0.1076, 0.107, 0.1058, 0.1067, 0.1067, 0.1069]}], "xLabel": "Número de árboles", "yLabel": "RMSE OOB (mm)"}
```

El error se estabiliza hacia los 50 árboles. El número de entradas por división importa más:

| Entradas por división (m) | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- |
| RMSE OOB (mm) | 0.139 | 0.112 | 0.106 | 0.106 | 0.107 |

Aquí solo dos entradas llevan casi toda la señal, así que con m = 1 muchas divisiones se ven forzadas a usar entradas débiles. m = 3 es lo mejor, y el bagging simple (m = 5) queda muy cerca.

La importancia por permutación (aumento del error cuadrático medio OOB, mm²) ordena las entradas en el orden del modelo real:

```chart
{"type": "bar", "title": "Importancia por permutación de cada entrada", "categories": ["Tiempo de enfriamiento", "Presión de sostenimiento", "Temperatura del molde", "Tiempo de sostenimiento", "Temperatura de fundido"], "values": [0.046, 0.037, 0.0099, 0.0011, 0.0007], "yLabel": "Aumento del MSE OOB (mm²)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

El bosque predice el alabeo con un error típico de 0.112 mm, juzgado solo con piezas que cada árbol nunca vio, frente a 0.27 mm de dispersión natural del alabeo, y mucho mejor que los 0.178 mm de un solo árbol. El error deja de mejorar después de unos 50 árboles, así que 300 sobran; dejar que cada pregunta elija entre 3 entradas funciona mejor. Las entradas que más importan son, en orden, el tiempo de enfriamiento, la presión de sostenimiento y la temperatura del molde, igual que el patrón verdadero detrás de estas piezas simuladas. Ese orden trata de predicción, no prueba causas: confirma las entradas principales con un experimento diseñado.

### Los detalles

- **El error OOB es el número honesto.** El error de entrenamiento de un bosque siempre es mucho menor y dice poco.
- **Una curva OOB plana quiere decir que hay suficientes árboles.** Más árboles cuestan tiempo, nunca exactitud.
- **La importancia habla de predicción, no de causa.** Dos entradas correlacionadas se reparten la importancia, y una entrada puede salir alta porque sigue a la causa real.
- **Para ver la forma de un efecto,** grafica la predicción promedio del bosque mientras varía una entrada (una gráfica de dependencia parcial).

## Errores comunes

- **Tratar mediciones repetidas como filas independientes.** Si cada pieza se midió tres veces, copias de la misma pieza caen dentro y fuera de la muestra bootstrap, y el error OOB se ve mucho mejor de lo que es. Promedia las repeticiones primero.
- **Extrapolar.** Un bosque predice un valor plano fuera del rango de los datos.
- **Ajustar m y el tamaño de hoja con el error OOB y luego reportar ese mismo error.** Se vuelve un poco optimista; confírmalo con datos reservados.
- **Confiar en la importancia por conteo de divisiones o por impureza con entradas mixtas.** Favorece a las entradas con muchos valores distintos. Prefiere la importancia por permutación.

## Preguntas frecuentes

### ¿Cuántos árboles necesito?

Los suficientes para que la curva OOB se aplane: aquí, de 50 a 100. Usa unos cientos si el tiempo de cómputo es barato, lo que da valores de importancia más estables.

### ¿Un bosque aleatorio puede sobreajustar?

Agregar árboles no aumenta el error. Los árboles en sí pueden ajustar ruido, así que un tamaño de hoja muy chico con datos ruidosos puede perjudicar; un tamaño mínimo de hoja de unas 5 filas es un punto de partida común para un resultado medido.

### ¿Cuál es la diferencia entre bagging y un bosque aleatorio?

El bagging usa las p entradas en cada división (m = p). Un bosque aleatorio usa m < p para que los árboles se parezcan menos.

### ¿Puedo sacar reglas de un bosque?

No directamente; son cientos de árboles. Usa la importancia y las gráficas de dependencia parcial, o ajusta un árbol chico a las predicciones del bosque como resumen aproximado.
