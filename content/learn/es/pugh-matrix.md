---
title: Matriz de Pugh: comparar conceptos contra una referencia
description: Cómo una matriz de Pugh compara conceptos de diseño o de solución contra una referencia, calificados mejor, igual o peor en cada criterio, con un ejemplo y los errores que hay que evitar.
slug: matriz-de-pugh
category: improvement
tools: project.decisions.pugh
related: solution-desirability-matrix, impact-effort-matrix, house-of-quality, dmaic-explained, pilot-plan
updated: 2026-12-23
---

**Una matriz de Pugh compara varios conceptos con un concepto de referencia, el dato base, criterio por criterio.** Cada concepto se marca mejor (+), igual (S) o peor (−) que la referencia en cada criterio, y se cuentan las marcas. La desarrolló Stuart Pugh para seleccionar conceptos en diseño, y los equipos de mejora la usan en la fase Mejorar para elegir entre posibles soluciones. Su fuerza es que hace una pregunta sencilla muchas veces ("¿mejor o peor que lo que tenemos?") y deja a la vista los puntos débiles de cada concepto, de modo que se puedan combinar las mejores partes de varios.

## En palabras sencillas

Cuando un equipo tiene varias ideas para resolver un problema, es difícil compararlas todas a la vez. Una matriz de Pugh compara cada idea con una referencia, normalmente la forma en que se hace hoy, en una lista corta de cosas que importan: si funciona mejor, igual o peor en costo, en seguridad, en el tiempo que toma ponerla en marcha. Contar los mejores y los peores muestra qué ideas vale la pena mirar de cerca, y dónde es débil incluso la mejor. Es como elegir un coche nuevo comparando cada uno con el que manejas hoy, una característica a la vez.

## Cuándo usarla

- **Para elegir entre tres y ocho conceptos o soluciones**, temprano, antes de un costeo detallado.
- **Cuando los criterios son difíciles de poner en números**, y un juicio sencillo de mejor, igual o peor es más honesto que una calificación del 1 al 10.
- **Para construir un concepto mejor**: la matriz muestra qué concepto es fuerte donde los demás son débiles, lo que sugiere híbridos.
- **Antes de una [matriz de deseabilidad de soluciones](learn:solution-desirability-matrix)** o de un estudio de costos detallado, para reducir las opciones.

## Cómo funciona

1. **Haz la lista de criterios.** Tómalos de los requisitos del cliente (los CTQ del proyecto), el costo, el tiempo de implementación, el riesgo, la seguridad y el mantenimiento. Lo usual son de seis a doce criterios.
2. **Elige la referencia.** El método actual, el competidor más conocido o el concepto que más le gusta al equipo. La referencia califica S en todos los criterios por definición.
3. **Compara cada concepto con la referencia** en cada criterio: + si es claramente mejor, − si es claramente peor, S si es más o menos igual o si el equipo no lo puede decir.
4. **Cuenta** los más, los menos y los iguales de cada concepto, y el neto (más menos menos). Con pesos, suma el peso de cada más y resta el peso de cada menos.
5. **Discute, no solo sumes.** Mira los menos de los conceptos más fuertes: ¿la fortaleza de otro concepto puede eliminarlos? Arma un híbrido y vuelve a correr la matriz, a menudo con el ganador como nueva referencia.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Decisiones › Matriz de Pugh**. Nombra la referencia, por lo general el diseño actual o el favorito, y hasta seis conceptos para comparar con ella. Luego agrega una fila por criterio con su peso (en blanco cuenta como 1) y la marca de cada concepto contra la referencia: + mejor, S igual o − peor. La referencia es un nombre, no una columna: cada marca ya es relativa a ella. Debajo de la tabla StatLab da el **número de +**, el **número de −**, la **suma** (más menos menos, el neto de arriba) y la **suma ponderada** de cada concepto, y dibuja como barras los más de cada concepto, sus menos debajo de cero y su suma ponderada, para que destaquen el concepto más fuerte y las debilidades por corregir. Una [matriz de deseabilidad de soluciones](learn:solution-desirability-matrix) nueva empieza con los conceptos como sus soluciones. Ponla en la fase Mejorar, donde la revisión de fase pregunta cómo se eligió la solución.

## Ejemplo: etiquetas chuecas en una línea de embotellado

Una línea de embotellado pone las etiquetas con un aplicador alimentado a mano, y el 1.8% de las botellas lleva la etiqueta chueca. El equipo tiene tres conceptos y los compara con el aplicador actual (la referencia) en seis criterios, con pesos del 1 al 5 acordados con el patrocinador:

| Criterio | Peso | Referencia: aplicador actual | A: etiquetadora automática nueva | B: guías y tope fijo para la botella | C: cámara que revisa y rechaza |
| --- | --- | --- | --- | --- | --- |
| Colocación de la etiqueta | 5 | S | + | + | S |
| Costo | 3 | S | − | + | − |
| Tiempo de instalación | 2 | S | − | + | S |
| Cambio entre tamaños de botella | 3 | S | + | S | S |
| Mantenimiento | 2 | S | − | S | − |
| Seguridad del operador | 4 | S | S | S | S |
| **Más** | | | 2 | 3 | 0 |
| **Menos** | | | 3 | 0 | 2 |
| **Iguales** | | | 1 | 3 | 4 |
| **Neto** | | 0 | −1 | +3 | −2 |
| **Neto ponderado** | | 0 | +1 | +10 | −5 |

El neto ponderado es la suma de los pesos de los más menos la suma de los pesos de los menos:

```formula
A: (5 + 3) − (3 + 2 + 2) = +1
B: (5 + 3 + 2) − 0 = +10
C: 0 − (3 + 2) = −5
```

## Cómo interpretar los resultados

### En palabras sencillas

Las guías con tope fijo salen claramente adelante: colocan las etiquetas mejor que hoy, cuestan menos, se instalan rápido y no son peores en nada. La etiquetadora automática nueva también colocaría mejor las etiquetas y cambiaría de tamaño más rápido, pero cuesta más, tarda más en instalarse y pide más mantenimiento. La cámara solo tira las botellas chuecas; no evita que se hagan, así que califica peor. El equipo debería hacer una prueba corta de las guías y tener presente el cambio rápido de tamaño de la etiquetadora si los cambios de tamaño se vuelven un problema.

### Los detalles

- **Conteos antes que pesos.** El concepto B no tiene ningún menos, así que gana con o sin pesos. Cuando el orden cambia con los pesos, la decisión depende de ellos, y el equipo debe decirlo.
- **Híbridos.** La fortaleza de A en el cambio de tamaño (un + donde B tiene S) sugiere preguntar si las guías de B pueden hacerse ajustables. Si es así, un híbrido B′ entra a una segunda ronda con B como nueva referencia.
- **Detección contra prevención.** C encuentra defectos; no los previene. La matriz de Pugh lo muestra como ninguna ganancia en la colocación, el criterio que más pesa.
- **Siguiente paso.** Comprueba la elección con un [plan piloto](learn:pilot-plan) y una comparación de antes y después de la tasa de etiquetas chuecas.

## Errores comunes

- **Tomar el neto como la respuesta.** La matriz es una herramienta para conversar; los menos del mejor concepto importan tanto como su total.
- **Una referencia que no es una opción real.** Compara con el método actual o con un concepto bien entendido, para que "igual" signifique algo.
- **Criterios que se traslapan.** "Costo" y "precio" contados por separado le dan al costo el doble de peso.
- **Marcar + por diferencias pequeñas.** Usa S a menos que la diferencia sea clara; si no, la matriz premia el optimismo.
- **Quedarse en una ronda.** El método de Pugh espera que el equipo combine conceptos y vuelva a correr la matriz.

## Pon a prueba lo que aprendiste

1. ¿Por qué la referencia califica S en todo? *Porque todos los conceptos se comparan con ella; es el cero de la escala.*
2. El concepto A tiene dos más y tres menos. ¿Hay que descartarlo? *No automáticamente: pregunta si sus fortalezas se pueden agregar a un concepto mejor.*
3. ¿Cuándo importan los pesos? *Cuando el orden con pesos difiere del orden por conteos; entonces la decisión descansa en los pesos, que deben acordarse y registrarse.*

## Preguntas frecuentes

### ¿Cuál es la diferencia entre una matriz de Pugh y una matriz de decisión con calificaciones?

Una matriz de Pugh solo pregunta mejor, igual o peor que una referencia. Una matriz con calificaciones, como la [matriz de deseabilidad de soluciones](learn:solution-desirability-matrix), califica cada opción en una escala numérica. La matriz de Pugh es más rápida y funciona bien al principio, cuando los conceptos todavía son burdos.

### ¿Debo usar pesos?

Los pesos ayudan cuando los criterios difieren claramente en importancia. Acuérdalos antes de calificar, y revisa si el ganador cambia sin ellos.

### ¿Cuántos conceptos caben en una matriz de Pugh?

Normalmente de tres a ocho. Con más, descarta primero los más débiles; con uno solo, no hay nada que comparar.

### ¿Quién debe llenar la matriz?

El equipo, junto, con gente que conozca el proceso, el costo y el cliente. La matriz de una sola persona registra la opinión de una sola persona.
