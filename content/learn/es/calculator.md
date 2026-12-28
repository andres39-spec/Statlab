---
title: Fórmulas de la calculadora: calcula una columna nueva
description: Cómo usar Calc › Calculadora en StatLab para calcular una columna con una fórmula: desviación del nominal, piezas fuera de tolerancia, valores z.
slug: calculadora
category: data
tools: calc.calculator
related: super-calculator, subset-worksheet, patterned-data, descriptive-statistics, normal-distribution-explained
updated: 2026-12-02
---

La **calculadora** calcula una columna nueva con una fórmula, fila por fila: la desviación de cada pieza respecto al nominal, una marca para las piezas fuera de tolerancia, el cociente de dos columnas, una conversión de unidades, el tiempo entre dos fechas. Funciona como una fórmula de hoja de cálculo copiada hacia abajo en toda la columna, con dos diferencias que importan en estadística: los valores faltantes siguen faltando en lugar de volverse ceros, y la fórmula se escribe una vez y queda registrada, así siempre puedes ver cómo se hizo una columna.

## En palabras sencillas

La calculadora crea una columna nueva a partir de una fórmula, fila por fila, como arrastrar una fórmula de hoja de cálculo por toda una columna: la distancia de cada pieza a su medida nominal, una marca para las piezas fuera de tolerancia o un cambio de unidades. Dos cosas la hacen más segura que una hoja de cálculo: un valor faltante sigue faltando en lugar de volverse cero, y la fórmula queda escrita, así que cualquiera puede ver después cómo se hizo la columna.

## Cuándo usarla

- Necesitas una medición derivada: desviación del nominal, planitud a partir de dos alturas, un cociente, un porcentaje.
- Quieres convertir unidades, como pulgadas a milímetros o minutos a horas.
- Quieres una marca 0/1 para una condición, como fuera de tolerancia o arriba de un umbral, para contar o filtrar.
- Necesitas estandarizar una columna o comparar cada valor con el promedio de la columna.
- Quieres el tiempo entre dos eventos, como del moldeo a la inspección, a partir de dos columnas de fechas.

Para una sola respuesta rápida en lugar de una columna, usa la [supercalculadora](learn:super-calculator).

## Cómo hacerlo en StatLab

1. Elige **Calc › Calculadora…**.
2. En **Guardar el resultado en**, deja **Columna nueva** y ponle nombre en **Nombre de la columna nueva (opcional)**, o elige una columna existente para sobrescribirla (conserva su nombre).
3. Escribe la **Fórmula**. Para agregar una columna o una función donde está el cursor, elígela en **Insertar una columna** o **Insertar una función** y presiona **Insertar**.
4. Revisa la **Vista previa**. Muestra el tipo de resultado y sus primeros valores, como *Números, 8 valores: 0.012, -0.013, …*, o qué está mal y dónde.
5. Presiona **Aceptar** (o <kbd>Enter</kbd> en el cuadro de la fórmula; <kbd>Shift</kbd>+<kbd>Enter</kbd> empieza una línea nueva). Resultados anota qué fórmula se guardó en qué columna. <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

El lenguaje de fórmulas en breve:

- **Columnas**: `C1`, o el nombre entre comillas simples, `'Espesor de pared'`. Un nombre hecho solo de letras, dígitos y `_` funciona sin comillas: `Ancho`.
- **Los números** siempre llevan punto decimal (`2.5`), sea cual sea tu región. **El texto** va entre comillas dobles: `"Línea A"`.
- **Operadores**: `+ - * /`, `^` para potencias, `&` para unir texto, comparaciones `= <> < <= > >=` (verdadero es 1, falso es 0), y `AND`, `OR`, `NOT` (y, o, no).
- **Funciones por fila** trabajan en cada fila: `ABS`, `SQRT`, `ROUND(x, decimales)`, `IF(condición, a, b)`, `ISMISSING(x)`, `LN`, `LOG10`, funciones de texto y de fechas como `WEEKDAY` y `DATE(año, mes, día)`.
- **Funciones de columna** reducen una columna a un valor que aplica a todas las filas: `MEAN`, `MEDIAN`, `STDEV`, `SUM`, `MIN`, `MAX`, `RANGE`, `N`, `NMISS`, `COUNT`. Los faltantes se omiten.
- **Las funciones de probabilidad** como `NORMCDF` y `TINV` también trabajan fila por fila.
- **Los faltantes se arrastran**: un valor faltante en una fila da un resultado faltante en esa fila. Los resultados indefinidos, como dividir entre cero, también quedan faltantes.

## Ejemplo

Una prensa de troquelado hace soportes con un ancho nominal de 25.40 mm y una tolerancia de ±0.05 mm. Un técnico mide ocho soportes; el soporte 5 salió doblado y no se pudo medir.

Antes:

| C1 Pieza | C2 Ancho |
| --- | --- |
| 1 | 25.412 |
| 2 | 25.387 |
| 3 | 25.441 |
| 4 | 25.398 |
| 5 | \* |
| 6 | 25.456 |
| 7 | 25.403 |
| 8 | 25.371 |

**Desviación del nominal.** Columna nueva llamada *Desviación*, con la fórmula:

```
'Ancho' - 25.4
```

La vista previa dice *Números, 8 valores: 0.012, -0.013, 0.041, -0.002, \*, 0.056, 0.003, -0.029*. Resultados: *Se guardó 'Ancho' - 25.4 en C3.*

**Marca de fuera de tolerancia.** Columna nueva llamada *Fuera*:

```
IF(ABS('Ancho' - 25.4) > 0.05, 1, 0)
```

**Ancho estandarizado**, redondeado a dos decimales. Columna nueva llamada *z*:

```
ROUND(('Ancho' - MEAN(Ancho)) / STDEV(Ancho), 2)
```

Es el valor z de siempre, con la media y la desviación estándar de la propia columna:

```formula
zᵢ = (xᵢ − x̄) / s
```

Aquí x̄ = 25.40971 mm y s = 0.02979 mm, de los siete soportes medidos.

Después:

| C1 Pieza | C2 Ancho | C3 Desviación | C4 Fuera | C5 z |
| --- | --- | --- | --- | --- |
| 1 | 25.412 | 0.012 | 0 | 0.08 |
| 2 | 25.387 | -0.013 | 0 | -0.76 |
| 3 | 25.441 | 0.041 | 0 | 1.05 |
| 4 | 25.398 | -0.002 | 0 | -0.39 |
| 5 | \* | \* | \* | \* |
| 6 | 25.456 | 0.056 | 1 | 1.55 |
| 7 | 25.403 | 0.003 | 0 | -0.23 |
| 8 | 25.371 | -0.029 | 0 | -1.3 |

El soporte 6 es el único fuera de tolerancia, 0.056 mm arriba del nominal. El soporte 5 sigue faltante en todas las columnas nuevas: la calculadora no adivina.

## Cómo interpretar los resultados

### En palabras sencillas

El soporte 6 es el único fuera de tolerancia: mide 0.056 mm más que los 25.40 mm nominales, más allá de los 0.05 mm permitidos. El soporte 5, que estaba doblado y nunca se midió, queda vacío en todas las columnas nuevas, porque la calculadora no adivina. La línea de Resultados guarda cada fórmula, así que quien revise puede comprobar cómo se hizo cada columna.

### Los detalles

- **Lee la vista previa antes de Aceptar.** Muestra el tipo (números, texto o fechas) y los primeros valores. Un tipo equivocado, como texto donde esperabas números, suele indicar un valor entre comillas o una columna de texto en la fórmula.
- **Revisa los resultados faltantes.** Un \* en una columna nueva significa que en esa fila faltaba un valor o el resultado no está definido. Cuéntalos con `NMISS` si son muchos.
- **Conserva la línea de Resultados.** Registra la fórmula exacta, así quien revise puede comprobar cómo se calculó *Desviación*.
- **Suma una marca 0/1 para contar.** `SUM(Fuera)` en la supercalculadora da 1, el número de soportes fuera de tolerancia.

## Errores comunes

- **Escribir coma decimal.** En las fórmulas los números siempre llevan punto: `25.4`, no `25,4`. La coma separa los valores de una función.
- **Olvidar las comillas en nombres con espacios.** `Espesor de pared - 2` no funciona; `'Espesor de pared' - 2` sí. **Insertar una columna** escribe la referencia por ti.
- **Texto con mayúsculas distintas.** `Línea = "línea a"` es falso para `Línea A`. Las comparaciones de texto son exactas.
- **Esperar un valor fijo de una función de columna.** `MEAN(Ancho)` se vuelve a calcular con la columna cada vez que corres una fórmula. Si necesitas la media de un periodo de referencia, calcúlala una vez y escribe el número.
- **Sobrescribir la columna de origen.** Guardar el resultado en la misma columna que lee la fórmula reemplaza los datos crudos. Usa una columna nueva a menos que estés seguro.

## Preguntas frecuentes

### ¿Cómo calculo el tiempo entre dos fechas?

Réstalas: `Inspección - Moldeo` da días, con fracciones para la hora del día. Multiplica por 24 para tener horas. Sumar un número a una fecha suma días: `Moldeo + 7`.

### ¿Por qué mi fórmula da un solo valor?

Una fórmula hecha solo de funciones de columna y números, como `MEAN(Ancho)`, da un valor, así que la columna nueva tiene un solo valor en la fila 1. Combinada con una columna, como en `'Ancho' - MEAN(Ancho)`, ese valor aplica a todas las filas. Para un valor que quieres leer y no guardar, la supercalculadora es más práctica.

### ¿Los nombres de las funciones están en inglés?

Sí, en todos los idiomas, como en las hojas de cálculo en inglés: `MEAN` es el promedio, `IF` es SI, `ROUND` es REDONDEAR. La lista **Insertar una función** muestra todas, así no necesitas memorizarlas.

### ¿La calculadora se actualiza cuando cambian los datos?

No. Guarda valores, no una fórmula viva. Vuelve a correrla después de cambiar los datos; el panel Resultados conserva la fórmula para que la copies.
