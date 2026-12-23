---
title: Prueba U de Mann-Whitney: cómo funciona, con ejemplo resuelto
description: Cómo la prueba de Mann-Whitney compara dos grupos independientes con rangos, con el estadístico U, la corrección por empates, un intervalo y un ejemplo.
slug: prueba-de-mann-whitney
category: hypothesis-tests
tools: stat.nonparametrics.mann-whitney
related: two-sample-t-test, kruskal-wallis, moods-median-test, wilcoxon-signed-rank-test, tukey-end-count-test, choosing-a-hypothesis-test
updated: 2026-12-02
---

La **prueba de Mann–Whitney** (también llamada prueba de la suma de rangos de Wilcoxon) compara dos grupos independientes sin suponer datos normales. Junta las dos muestras, asigna rangos a todos los valores y pregunta si los rangos de un grupo son sistemáticamente más altos que los del otro. Es la alternativa habitual a la [prueba t de 2 muestras](learn:two-sample-t-test) cuando los datos son asimétricos, tienen atípicos o solo son ordinales.

## En palabras sencillas

Para comparar dos grupos separados cuando los valores están cargados a un lado, tienen unos cuantos extremos o solo son posiciones, la prueba de Mann-Whitney pone todos los valores en una fila del menor al mayor y pregunta si los valores de un grupo siguen quedando más arriba en esa fila que los del otro, más de lo que explicaría el azar. Como trabaja con posiciones, unas cuantas demoras muy largas no pueden dominar la respuesta. También estima qué tan grande es la diferencia típica.

## Cuándo usarla

- Comparar dos máquinas, turnos, proveedores o métodos en una medición asimétrica, como tiempos, conteos de partículas o rugosidad.
- Muestras pequeñas donde no se puede revisar la normalidad, o donde uno o dos valores extremos dominarían una prueba t.
- Datos ordinales como calificaciones o grados.
- Para tres o más grupos, usa [Kruskal–Wallis](learn:kruskal-wallis). Para datos pareados, usa la [prueba de rangos con signo de Wilcoxon](learn:wilcoxon-signed-rank-test) sobre las diferencias.

## Cómo funciona

Sea n₁ el número de valores del grupo 1 y n₂ el del grupo 2.

- H₀: las dos distribuciones son iguales.
- H₁: una distribución está desplazada respecto a la otra (bilateral), o desplazada en una dirección declarada.

Si los dos grupos tienen la misma forma y dispersión, H₀ y H₁ se vuelven afirmaciones sobre las medianas: η₁ = η₂ contra η₁ ≠ η₂.

Pasos:

1. Asigna rangos a los N = n₁ + n₂ valores juntos, de 1 (el más pequeño) a N. Los valores empatados reciben el promedio de sus rangos.
2. Suma los rangos del grupo 1: W = R₁.
3. Conviértelo en el estadístico U, el número de pares (un valor de cada grupo) en los que el valor del grupo 1 es mayor, contando los empates como un medio:

```formula
U₁ = R₁ − n₁(n₁ + 1)/2,      U₂ = n₁n₂ − U₁
```

Bajo H₀, U₁ tiene media n₁n₂/2. Con muestras pequeñas sin empates, la distribución exacta de U da el valor p. Si no, se usa esta aproximación normal, con corrección por empates y una corrección por continuidad de 0.5:

```formula
z = ( |U₁ − n₁n₂/2| − 0.5 ) / √( n₁n₂/12 · [ (N + 1) − Σ(t³ − t) / (N(N − 1)) ] )
```

donde t es el número de valores en cada grupo de empates. Los empates reducen la varianza, así que la corrección hace la prueba un poco más sensible.

**Estimación e intervalo.** La estimación del desplazamiento que corresponde es la **estimación de Hodges–Lehmann**: la mediana de las n₁ × n₂ diferencias entre un valor del grupo 2 y uno del grupo 1. El intervalo de confianza va entre dos de esas diferencias ordenadas, elegidas con la distribución de U.

Supuestos: observaciones independientes dentro de cada grupo y entre grupos; una medición continua o al menos ordinal. Para la interpretación con medianas, las dos distribuciones deben tener formas parecidas.

## Ejemplo

Un laboratorio de hospital sigue el tiempo de respuesta de las pruebas urgentes de potasio, desde que recibe la muestra hasta que reporta el resultado. El turno de noche tiene menos personal, y la gerente del laboratorio quiere saber si los resultados urgentes tardan más de noche. Toma 12 pruebas urgentes de turnos de día y 11 de turnos de noche, en minutos:

| Turno | Tiempo de respuesta (min) |
| --- | --- |
| Día | 38, 42, 35, 51, 40, 37, 45, 39, 48, 36, 41, 44 |
| Noche | 47, 52, 44, 63, 49, 58, 45, 71, 50, 46, 55 |

```chart
{"type": "boxplot", "title": "Tiempo de respuesta de pruebas urgentes de potasio por turno", "groups": [{"name": "Día", "values": [38, 42, 35, 51, 40, 37, 45, 39, 48, 36, 41, 44]}, {"name": "Noche", "values": [47, 52, 44, 63, 49, 58, 45, 71, 50, 46, 55]}], "yLabel": "Tiempo de respuesta (min)"}
```

Los tiempos de respuesta son asimétricos a la derecha (unos cuantos retrasos largos), así que la gerente usa la prueba de Mann–Whitney, bilateral, α = 0.05.

- Medianas: día 40.5 min, noche 50.0 min.
- Al asignar rangos a los 23 valores (44 y 45 aparecen dos veces cada uno, así que esos rangos se promedian): R_día = 90, R_noche = 186.
- U_día = 90 − 12 × 13/2 = 12, y U_noche = 12 × 11 − 12 = 120. Solo en 12 de los 132 pares día–noche el valor de día es el mayor.
- Media de U bajo H₀: 66. Con las correcciones por empates y por continuidad, z = 3.29 y el valor p bilateral es 0.0010.
- Estimación de Hodges–Lehmann de la diferencia noche − día: 10.0 min.
- Intervalo de confianza de 95% para la diferencia: 5 a 17 min (confianza alcanzada 95.6%, con la distribución exacta de U sin empates; los dos empates pequeños casi no lo afectan). StatLab elige el intervalo más angosto cuya confianza exacta es al menos el nivel pedido; el software de calidad habitual toma el nivel más cercano con una aproximación normal, así que los dos pueden diferir en una diferencia.
- En StatLab, con la noche como primera muestra, W = 186 (la suma de rangos de la noche) y el valor p ajustado es este 0.0010; también se imprime el valor p exacto dados los empates, 0.00037, que es el que toma la lectura.

## Cómo interpretar los resultados

### En palabras sencillas

Los resultados urgentes sí tardan más de noche: el valor p, la probabilidad de una diferencia así de constante si los dos turnos en realidad fueran iguales, es 0.001, cerca de 1 en 1,000. La mediana, el tiempo de en medio, es de 40.5 minutos de día y de 50 de noche, y un resultado típico tarda unos 10 minutos más de noche, posiblemente entre 5 y 17 minutos más. Contra una meta de 45 minutos, el turno de día la cumple en 10 de 12 pruebas y el de noche solo en 2 de 11. El turno de noche también tiene las demoras más largas, así que mapea su flujo de trabajo, desde el transporte de la muestra hasta quién revisa los resultados.

### Los detalles

- **El valor p** de 0.001 dice que los tiempos de respuesta del turno de noche son sistemáticamente más largos. No es un patrón casual de una muestra pequeña.
- **La estimación** dice que un resultado urgente de potasio típico tarda unos 10 minutos más de noche, y probablemente entre 5 y 17 minutos más.
- **En términos del laboratorio**, si la meta para potasio urgente es de 45 minutos, el turno de día la cumple casi siempre (10 de 12 aquí) y el de noche casi nunca (2 de 11). El siguiente paso es mapear el flujo de trabajo nocturno: transporte de muestras, centrifugado por lotes y quién valida los resultados.
- **Mira también la dispersión.** El turno de noche también tiene los retrasos más largos (63 y 71 minutos). Un corrimiento de la mediana y una cola más larga suelen tener causas distintas.

## Errores comunes

- **Llamarla prueba de medianas sin revisar las formas.** Si un grupo está mucho más disperso, la prueba puede rechazar H₀ aunque las medianas sean iguales. Mira la gráfica de caja.
- **Usarla con datos pareados.** Si las mismas muestras se cronometraron en dos condiciones, usa un método pareado.
- **Ignorar los empates.** Muchos valores empatados (por redondear tiempos a 5 minutos, por ejemplo) hacen conservadora la aproximación sin corregir. Usa la corrección por empates, que es la estándar.
- **Suponer que no tiene supuestos.** Sigue necesitando observaciones independientes. Los tiempos de respuesta de una misma hora pico suelen estar relacionados.

## Preguntas frecuentes

### ¿La prueba de Mann–Whitney y la de suma de rangos de Wilcoxon son la misma?

Sí. El estadístico W de suma de rangos de Wilcoxon es la suma de rangos de un grupo, y la U de Mann–Whitney es W menos n₁(n₁ + 1)/2. Dan el mismo valor p.

### ¿La prueba de Mann–Whitney compara medianas?

Solo cuando las dos distribuciones tienen la misma forma y difieren por un desplazamiento. En general prueba si un valor de un grupo tiende a ser mayor que un valor del otro.

### ¿Cómo maneja la prueba los empates?

Los valores empatados reciben el promedio de los rangos que ocupan, y la varianza de U se reduce con el término Σ(t³ − t)/(N(N − 1)). Con muchos empates, la distribución exacta se sustituye por la aproximación normal corregida.

### ¿Cuánta potencia pierdo frente a la prueba t?

Muy poca. Con datos normales, la prueba de Mann–Whitney tiene alrededor de 95% de la eficiencia de la prueba t, y con datos asimétricos o de colas pesadas suele ser mucho más potente.
