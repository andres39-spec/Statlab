---
title: Prueba de la mediana de Mood: comparar medianas con atípicos
description: Cómo la prueba de la mediana de Mood compara medianas de varios grupos con una chi-cuadrada sobre conteos arriba y abajo de la mediana general.
slug: prueba-de-la-mediana-de-mood
category: hypothesis-tests
tools: stat.nonparametrics.mood-median
related: kruskal-wallis, mann-whitney-test, one-way-anova, cross-tabulation-chi-square, sign-test, boxplot
updated: 2026-12-02
---

La **prueba de la mediana de Mood** compara las medianas de dos o más grupos independientes. Encuentra la mediana de todos los datos juntos, cuenta cuántos valores de cada grupo quedan arriba de ella y cuántos en ella o abajo, y hace una prueba chi-cuadrada con esa tabla. Como solo ve de qué lado de la mediana general cae cada valor, un atípico enorme cuenta igual que cualquier otro valor arriba de la mediana. Eso la hace muy robusta, a cambio de algo de potencia.

## En palabras sencillas

La prueba de la mediana de Mood compara la mediana, el valor de en medio, de dos o más grupos de una forma muy sencilla. Encuentra la mediana de todos los valores juntos, y cuenta cuántos valores de cada grupo caen arriba y cuántos abajo. Si un grupo sigue cayendo arriba y otro abajo, más de lo que explicaría el azar, los grupos difieren. Un valor desbocado cuenta solo como "arriba", así que los atípicos, valores lejos del resto, no pueden mover el resultado.

## Cuándo usarla

- Comparar los valores típicos de varios grupos cuando los datos tienen atípicos o colas muy largas que distorsionarían las medias.
- Datos con valores censurados en un límite (como "más de 120 minutos"), donde solo se sabe con certeza de qué lado de la mediana están.
- Una comparación de medianas rápida y fácil de explicar, por ejemplo en un reporte para personas que no son estadísticos.
- Cuando los datos son más limpios, la [prueba de Kruskal–Wallis](learn:kruskal-wallis) usa todos los rangos y suele ser más potente.

## Cómo funciona

Con k grupos:

- H₀: todos los grupos tienen la misma mediana poblacional.
- H₁: al menos una mediana es distinta.

Pasos:

1. Junta los N valores y encuentra la mediana general M.
2. En cada grupo, cuenta los valores arriba de M y los valores en M o abajo. (Las convenciones para los valores exactamente iguales a M varían: unas los ponen con "en o abajo", como aquí, y otras los descartan. Cuando la mediana general cae entre dos valores de los datos, como en el ejemplo, la pregunta no surge.)
3. Eso da una tabla de conteos de 2 × k. Bajo H₀, cada grupo debería tener más o menos la mitad de sus valores de cada lado.
4. Haz la prueba chi-cuadrada de Pearson con la tabla:

```formula
χ² = Σ (Oᵢⱼ − Eᵢⱼ)² / Eᵢⱼ,   Eᵢⱼ = (total de fila × total de columna) / N,   gl = k − 1
```

El valor p es la cola superior de la distribución chi-cuadrada con k − 1 grados de libertad. Aplica la regla habitual de la chi-cuadrada: los conteos esperados deben ser de al menos unos 5, así que cada grupo necesita más o menos 10 valores o más.

Supuestos: observaciones independientes dentro de cada grupo y entre grupos; si quieres leer el resultado estrictamente como una afirmación sobre medianas, las distribuciones de los grupos deben tener formas parecidas.

## Ejemplo

Una planta química filtra cada lote de una suspensión de pigmento en un filtro prensa. El tiempo de filtración determina la capacidad de la planta. Los ingenieros prueban tres telas filtrantes, A, B y C, en 12 lotes cada una, y registran los minutos de filtración:

| Tela | Tiempo de filtración (min) | Mediana |
| --- | --- | --- |
| A | 42, 38, 45, 51, 40, 36, 47, 39, 44, 95, 43, 48 | 43.5 |
| B | 48, 55, 52, 46, 61, 50, 58, 49, 53, 57, 44, 51 | 51.5 |
| C | 41, 37, 43, 49, 39, 35, 52, 40, 38, 42, 36, 118 | 40.5 |

```chart
{"type": "boxplot", "title": "Tiempo de filtración por tela filtrante", "groups": [{"name": "Tela A", "values": [42, 38, 45, 51, 40, 36, 47, 39, 44, 95, 43, 48]}, {"name": "Tela B", "values": [48, 55, 52, 46, 61, 50, 58, 49, 53, 57, 44, 51]}, {"name": "Tela C", "values": [41, 37, 43, 49, 39, 35, 52, 40, 38, 42, 36, 118]}], "yLabel": "Tiempo de filtración (min)"}
```

Dos lotes, de 95 minutos con la tela A y de 118 minutos con la tela C, traían una cantidad inusual de partículas finas que taparon la tela. Son resultados reales, pero dicen más de la suspensión que de las telas.

- Mediana general de los 36 tiempos: 45.5 minutos (entre el valor 18 y el 19).
- Conteos:

| Tela | En 45.5 o abajo | Arriba de 45.5 |
| --- | --- | --- |
| A | 8 | 4 |
| B | 1 | 11 |
| C | 9 | 3 |
| Total | 18 | 18 |

- Cada conteo esperado es 12 × 18 / 36 = 6.
- χ² = (8 − 6)²/6 + (4 − 6)²/6 + (1 − 6)²/6 + (11 − 6)²/6 + (9 − 6)²/6 + (3 − 6)²/6 = 12.67, con 3 − 1 = 2 gl.
- Valor p = 0.0018.

Como comparación, un ANOVA de un factor con los mismos datos da p = 0.73. Los dos lotes largos suben las medias de las telas A y C a 47.3 y 47.5 minutos, cerca de los 52.0 de la tela B, e inflan la variación dentro de los grupos. Kruskal–Wallis da p = 0.0034.

## Cómo interpretar los resultados

### En palabras sencillas

Las telas no comparten el mismo tiempo de filtrado típico: el valor p, la probabilidad de cuentas así de disparejas si las tres telas fueran iguales, es 0.0018. La tela B puso 11 de sus 12 lotes arriba del punto medio general de 45.5 minutos, mientras que A y C pusieron la mayoría de los suyos abajo. La tela B es la lenta, unos 8 a 11 minutos más por lote, cerca de 20% a 27% más tiempo de prensa. Las telas A y C se ven iguales, así que elige entre ellas por precio y duración. Los dos lotes muy largos señalan un problema aparte con partículas finas en la suspensión, que conviene seguir por separado.

### Los detalles

- **El valor p** de 0.0018 dice que las telas no comparten una misma mediana de tiempo de filtración.
- **La tabla muestra cómo.** La tela B pone 11 de sus 12 lotes arriba de la mediana general; las telas A y C ponen la mayoría de los suyos abajo. La tela B es la lenta, con una mediana de 8 a 11 minutos más larga que las otras.
- **En términos de la planta**, 8 a 11 minutos extra en un ciclo de unos 40 a 44 minutos significan más o menos de 20 a 27% más tiempo de prensa por lote. Con esta evidencia, las telas A y C se ven equivalentes; la elección entre ellas puede basarse en el precio y la vida de la tela.
- **No pierdas los atípicos.** Los lotes de 95 y 118 minutos apuntan a un problema de la suspensión (finos de un paso anterior), que cuesta más que la elección de tela. Dale seguimiento por separado.

## Errores comunes

- **Usarla cuando los datos se portan bien.** La prueba de Mood desecha la mayor parte de la información de los valores. Con pocos atípicos, Kruskal–Wallis o el ANOVA detectan diferencias más pequeñas.
- **Ignorar conteos esperados pequeños.** Con menos de unos 10 valores por grupo, algunos conteos esperados bajan de 5 y el valor p chi-cuadrada deja de ser confiable.
- **Olvidar cómo se trataron los valores iguales a la mediana.** Las distintas convenciones pueden cambiar los conteos cuando muchos valores son iguales a la mediana general. Di cuál usaste.
- **Leer medianas iguales como procesos iguales.** Dos telas con la misma mediana pueden diferir mucho en sus colas. Mira también la gráfica de caja.

## Preguntas frecuentes

### ¿Qué diferencia hay entre la prueba de la mediana de Mood y Kruskal–Wallis?

Ambas comparan varios grupos sin suponer datos normales. Kruskal–Wallis usa los rangos de todos los valores; la de Mood solo usa si cada valor está arriba o abajo de la mediana general. Kruskal–Wallis suele ser más potente, mientras que la de Mood resiste mejor los atípicos extremos y es más fácil de explicar.

### ¿Por qué la prueba de la mediana de Mood es tan robusta a los atípicos?

Porque un atípico solo cuenta como un valor arriba (o abajo) de la mediana, sin importar qué tan extremo sea. Un lote que tardó 118 minutos tiene el mismo efecto que uno que tardó 47.

### ¿Puedo usar la prueba de la mediana de Mood con dos grupos?

Sí. Entonces se vuelve una prueba chi-cuadrada en una tabla de 2 × 2, una alternativa a la [prueba de Mann–Whitney](learn:mann-whitney-test) cuando los atípicos son severos.

### ¿Da intervalos de confianza?

Una buena herramienta reporta la mediana de cada grupo con un intervalo de confianza basado en los estadísticos de orden, como lo hace la [prueba de los signos](learn:sign-test). Aquí, por ejemplo, la mediana de 51.5 minutos de la tela B tiene un intervalo de 96% de 48 a 57 minutos.
