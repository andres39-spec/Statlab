---
title: Prueba de conteo de extremos de Tukey, explicada con un ejemplo
description: Cómo la prueba rápida de Tukey compara dos grupos contando valores en los extremos, los conteos críticos 7, 10 y 13, sus probabilidades exactas y un ejemplo.
slug: prueba-de-conteo-de-extremos-de-tukey
category: dominant-cause
tools: stat.dominant-cause.end-count
related: paired-comparisons, b-vs-c-test, mann-whitney-test, product-process-search, choosing-a-hypothesis-test
updated: 2026-12-24
---

La **prueba de conteo de extremos de Tukey**, también llamada prueba rápida de Tukey, compara dos grupos viendo solo los extremos del ordenamiento conjunto. Cuentas cuántos valores de un grupo quedan por encima de todo el otro grupo, sumas cuántos valores del otro grupo quedan por debajo de todo el primero y comparas el total con unos pocos conteos críticos: cerca de 7 para una significancia del 5%, 10 para el 1% y 13 para el 0.1%. John Tukey la publicó en 1959 como una prueba que se puede hacer de cabeza, y es la herramienta básica de las [comparaciones pareadas](learn:paired-comparisons) y de la [búsqueda de producto/proceso](learn:product-process-search).

## En palabras sencillas

La prueba de conteo de extremos de Tukey compara dos grupos mirando solo los extremos de una fila combinada. Ordena todos los valores juntos, cuenta cuántos de un grupo quedan arriba de todos los del otro grupo, suma cuántos del otro grupo quedan abajo de todos los del primero, y compara el total con unos cuantos números fáciles de recordar. Es una prueba que puedes hacer de memoria, como juzgar a dos equipos deportivos por cuántos de los primeros y los últimos lugares tiene cada uno.

## Cuándo usarla

- Quieres saber si dos grupos difieren en nivel, como dos máquinas, dos proveedores o unidades buenas y malas.
- Necesitas una respuesta rápida, con una lista corta de números, sin software.
- No quieres suponer una distribución normal.
- Estás revisando muchas variables para encontrar la que separa dos grupos, y quieres una calificación uniforme para cada una.

## Cómo funciona

1. **Pon todos los valores de ambos grupos en una sola lista ordenada.**
2. **Revisa los extremos.** Si el valor más alto y el más bajo vienen del mismo grupo, el conteo es 0 y la prueba no puede afirmar una diferencia.
3. **Cuenta desde arriba.** Llama grupo alto al que tiene el valor más alto. Cuenta sus valores que están por encima de todos los valores del otro grupo.
4. **Cuenta desde abajo.** Cuenta los valores del otro grupo que están por debajo de todos los valores del grupo alto.
5. **Suma los dos conteos.** Un valor empatado con un valor del otro grupo en la frontera cuenta como medio.

```formula
Conteo de extremos = (valores del grupo alto sobre el máximo del otro grupo) + (valores del grupo bajo bajo el mínimo del grupo alto)
```

6. **Compara con los conteos críticos.** Para dos grupos de tamaño parecido, los valores críticos bilaterales aproximados de Tukey son:

| Conteo de al menos | Significancia |
| --- | --- |
| 7 | cerca de 5% |
| 10 | cerca de 1% |
| 13 | cerca de 0.1% |

Las probabilidades exactas dependen del tamaño de los grupos. Al enlistar todas las formas de repartir los rangos entre los dos grupos se obtienen estas probabilidades de alcanzar cada conteo cuando los grupos no difieren:

| Tamaños de los grupos | P(conteo ≥ 7) | P(conteo ≥ 10) | P(conteo ≥ 13) |
| --- | --- | --- | --- |
| 6 y 6 | 0.035 | 0.004 | 0 (el máximo es 12) |
| 8 y 8 | 0.039 | 0.005 | 0.0006 |
| 10 y 10 | 0.043 | 0.006 | 0.0007 |
| 12 y 12 | 0.045 | 0.006 | 0.0008 |
| 6 y 10 | 0.055 | 0.008 | 0.0010 |

Para grupos de tamaño parecido, los valores de Tukey son un poco conservadores. Cuando los tamaños difieren mucho (6 y 10 arriba), el mismo conteo es un poco menos significativo; Tukey dio una corrección para ese caso, o puedes usar las probabilidades exactas.

## Cómo hacerlo en StatLab

1. Pon los dos grupos en dos columnas, o ambos en una columna con una segunda columna que nombre el grupo de cada valor (dos nombres, como A y B).
2. Elige **Estadísticas › Herramientas de causa dominante › Prueba de conteo de extremos de Tukey…**, elige **Cada grupo en su propia columna** o **Ambos grupos en una columna, con una columna que nombra el grupo de cada fila** y elige las columnas.
3. StatLab encuentra qué grupo tiene el extremo superior, cuenta ambos extremos (un empate en el límite cuenta ½) y da la probabilidad exacta de un conteo al menos así de grande, con cualquier grupo arriba, contando todas las formas en que los valores pudieron repartirse entre los grupos, empates incluidos. Pasados 500 valores usa en su lugar la fórmula de Tukey para grupos grandes y lo dice.
4. Una tabla compara el conteo con los 7, 10 y 13 de Tukey. Con n valores en el grupo menor, cuando el grupo mayor tiene más de 3 + 4n/3 valores StatLab aplica la corrección de Tukey por tamaños desiguales, como la da Sachs, y primero resta uno al conteo mientras el grupo mayor tiene menos de 2n valores, y la parte entera de (N − n + 1)/n desde 2n (dos para 3n, tres para 4n), con N el tamaño del grupo mayor. Un conteo corregido de 7 mantiene su probabilidad cerca de 5% (de 0.050 a 0.057 entre 3n y 8n valores). El veredicto usa la probabilidad exacta; la corrección solo dice dónde cae la regla rápida de Tukey. La confianza de Bhote (6 para 90%, 7 para 95%, 10 para 99%, 13 para 99.9%) se lee del conteo corregido.
5. Una gráfica en orden de rango muestra todos los valores del menor al mayor, cada grupo en su color, para ver de un vistazo el traslape en los extremos.

## Ejemplo

Una línea de embotellado tiene dos cabezales de taponado. Los clientes dicen que algunos tapones cuestan demasiado trabajo para abrirse. El técnico de calidad mide el par de apertura de 8 tapones de cada cabezal (lbf·in):

| Cabezal A | Cabezal B |
| --- | --- |
| 14.2 | 15.8 |
| 15.1 | 16.3 |
| 13.8 | 14.8 |
| 14.6 | 15.6 |
| 15.4 | 16.9 |
| 14.0 | 15.2 |
| 14.9 | 16.1 |
| 13.5 | 14.1 |

Los 16 valores en orden, con su cabezal:

13.5 A, 13.8 A, 14.0 A, 14.1 B, 14.2 A, 14.6 A, 14.8 B, 14.9 A, 15.1 A, 15.2 B, 15.4 A, 15.6 B, 15.8 B, 16.1 B, 16.3 B, 16.9 B

- El valor más alto (16.9) es del cabezal B y el más bajo (13.5) del cabezal A, así que la prueba aplica.
- Desde arriba: los valores del cabezal B por encima del valor más alto de A (15.4) son 15.6, 15.8, 16.1, 16.3 y 16.9. Son 5.
- Desde abajo: los valores del cabezal A por debajo del valor más bajo de B (14.1) son 13.5, 13.8 y 14.0. Son 3.
- Conteo de extremos = 5 + 3 = 8.

```chart
{"type": "boxplot", "title": "Par de apertura del tapón por cabezal de taponado", "groups": [{"name": "Cabezal A", "values": [14.2, 15.1, 13.8, 14.6, 15.4, 14.0, 14.9, 13.5]}, {"name": "Cabezal B", "values": [15.8, 16.3, 14.8, 15.6, 16.9, 15.2, 16.1, 14.1]}], "yLabel": "Par de apertura (lbf·in)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Cinco tapas del cabezal B quedan arriba de todas las tapas del cabezal A, y tres tapas del cabezal A quedan abajo de todas las del cabezal B, un conteo de extremos de 8. Un conteo así de alto pasa por azar solo unas 2 veces de cada 100 cuando los cabezales en realidad son iguales, así que los cabezales difieren: el cabezal B aprieta más fuerte, con su valor de en medio en unos 15.7 contra 14.4 del cabezal A. Las tapas difíciles de abrir probablemente vienen del cabezal B, así que revisa primero su embrague de par. Un conteo de 0 no probaría que los cabezales son iguales: un cabezal que se dispersa más puede tener a la vez el valor más alto y el más bajo.

### Los detalles

- **Los cabezales difieren.** Un conteo de 8 supera el valor crítico de Tukey para el 5%, que es 7. La probabilidad exacta de un conteo de 8 o más con dos grupos de 8 es 0.020.
- **El cabezal B aplica más par.** Su mediana es 15.7 lbf·in contra 14.4 del cabezal A. Los tapones difíciles de abrir muy probablemente salen del cabezal B, así que revisa primero el ajuste de su embrague de par.
- **El resultado coincide con otras pruebas.** Una prueba exacta de Mann-Whitney con los mismos datos da un valor p bilateral de 0.015. El conteo de extremos llega casi a la misma conclusión con aritmética mental.
- **Un conteo de 0 no prueba que no haya diferencia.** Si un grupo solo fuera más variable, con el valor más alto y el más bajo, el conteo sería 0 aunque los grupos difieran. Mira los datos, no solo el conteo.

## Errores comunes

- **Contar desde el grupo equivocado.** El conteo de arriba usa el grupo que tiene el valor más alto; el de abajo usa el otro grupo. Si el mismo grupo tiene los dos extremos, detente: el conteo es 0.
- **Usarla para diferencias de dispersión.** La prueba detecta un cambio de nivel. Dos grupos con el mismo centro pero distinta dispersión dan un conteo bajo.
- **Ignorar tamaños de grupo muy distintos.** Con 6 y 10 valores, un conteo de 7 tiene una probabilidad de 0.055, no menor que 0.05. Usa las probabilidades exactas o la corrección de Tukey.
- **Olvidar los empates.** Un empate en la frontera cuenta como medio, no como uno. Redondear mucho los valores crea empates y debilita la prueba.

## Preguntas frecuentes

### ¿Quién inventó la prueba de conteo de extremos?

John W. Tukey, en el artículo de 1959 "A quick, compact, two-sample test to Duckworth's specifications", en la revista *Technometrics*. La diseñó para que fuera tan rápida que no necesitara tablas.

### ¿Cómo se compara con la prueba de Mann-Whitney?

Las dos usan rangos y no necesitan suponer normalidad. La [prueba de Mann-Whitney](learn:mann-whitney-test) usa todos los rangos y suele ser más potente. El conteo de extremos usa solo los extremos, lo que la hace más rápida y especialmente buena para detectar la separación completa que produce una causa dominante.

### ¿Qué tamaños de muestra necesita la prueba?

Al menos 4 o 5 por grupo para poder llegar a un conteo de 7; de 6 a 10 por grupo es lo común. Con 3 y 3 valores, el conteo más grande posible es 6.

### ¿Puedo usar el conteo de extremos en una prueba B vs C?

Sí. La [prueba B vs C](learn:b-vs-c-test) básica con 3 y 3 unidades pide una separación completa. Con muestras más grandes puedes permitir cierto traslape y juzgar el resultado con el conteo de extremos.
