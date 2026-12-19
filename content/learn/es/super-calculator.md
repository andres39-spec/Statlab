---
title: Supercalculadora: probabilidades, valores críticos y más
description: Cómo usar la supercalculadora de StatLab: probabilidades normales y t, valores críticos, estadísticas de columna, variables y ans, con un ejemplo.
slug: supercalculadora
category: data
tools: calc.super
related: calculator, normal-distribution-explained, confidence-intervals-explained, probability-distributions, cp-cpk-pp-ppk
updated: 2026-12-02
---

La **supercalculadora** es un panel de cálculo junto a la hoja para respuestas rápidas: una probabilidad, un valor crítico, la media de una columna, un intervalo de confianza a mano, una conversión de unidades. Escribes una línea a la vez, la respuesta aparece mientras escribes, y cada línea pasa a un historial que puedes volver a recorrer. Lee la hoja pero nunca la cambia, así que puedes probar con libertad.

## En palabras sencillas

La supercalculadora es un panel de calculadora junto a la hoja para respuestas rápidas: una probabilidad, el promedio de una columna, un rango calculado a mano, una conversión de unidades. Escribes una línea a la vez, la respuesta aparece mientras escribes, y cada línea entra en un historial que puedes recorrer, como una libreta que hace las cuentas. Lee la hoja pero nunca la cambia, así que puedes probar con libertad.

## Cuándo usarla

- Necesitas un valor crítico, como t para 95% de confianza con 11 grados de libertad, o z para 99%.
- Quieres la proporción de piezas más allá de un límite bajo un modelo normal, en porcentaje o en partes por millón.
- Quieres la media, la desviación estándar o el conteo de una columna sin correr un análisis completo.
- Estás revisando un cálculo a mano, un número de un reporte o un resultado de otro programa.
- Necesitas una cadena corta de cálculos con resultados intermedios con nombre, como un intervalo de confianza o un índice de capacidad.

Para poner resultados en la hoja como una columna nueva, usa mejor [Calc › Calculadora](learn:calculator).

## Cómo hacerlo en StatLab

1. Ábrela con **Calc › Supercalculadora** o <kbd>Ctrl</kbd>+<kbd>K</kbd>. Se acomoda a la derecha de la hoja (arriba de ella en un teléfono).
2. Escribe una expresión en **Expresión**, como `NORMINV(0.975)` o `MEAN(Llenado)`. La respuesta aparece debajo del cuadro mientras escribes, o un mensaje dice qué está mal y dónde.
3. Presiona <kbd>Enter</kbd>. La línea y su respuesta pasan al historial, y el cuadro se vacía.
4. Presiona <kbd>↑</kbd> y <kbd>↓</kbd> para traer líneas anteriores y corregirlas o reutilizarlas.
5. **Copiar** pone una respuesta en el portapapeles con precisión completa (15 cifras significativas); el historial muestra hasta 12. **Limpiar** vacía el historial y las variables. <kbd>Esc</kbd> o × cierra el panel.

Usa el mismo lenguaje de fórmulas que la calculadora, y además:

- **Variables.** `nombre = fórmula` guarda una respuesta con un nombre para las líneas siguientes. También funcionan `:=` y `LET nombre = …`.
- **`ans`** siempre guarda la última respuesta, así `ans * 1000` la continúa.
- **Columnas como valores.** Una fórmula que trabaja fila por fila, como `Llenado - 500`, da una columna completa. Guárdala en una variable y usa funciones de columna con ella: `d = Llenado - 500`, y luego `MEAN(d)`.

Funciones útiles: `NORMCDF(x, media, de)`, `NORMINV(p, media, de)`, `TCDF(x, gl)`, `TINV(p, gl)`, `CHISQCDF`, `CHISQINV`, `FCDF`, `FINV`, `BINOMPDF`, `BINOMCDF`, `POISSONPDF`, `POISSONCDF`, `FACT`, `COMBIN`, y las funciones de columna `MEAN`, `STDEV`, `N`, `NMISS`, `MIN`, `MAX`. Las funciones `…CDF` dan la probabilidad de la cola inferior, y las `…INV` reciben una.

## Ejemplo

Una línea de llenado pone mermelada en frascos etiquetados con 500 g; el límite inferior de la planta es 497 g. Un técnico pesa doce frascos y los captura en una columna llamada *Llenado*:

| Llenado (g) | | | | | |
| --- | --- | --- | --- | --- | --- |
| 502.1 | 499.4 | 501.3 | 503.0 | 500.2 | 498.7 |
| 501.8 | 502.6 | 500.9 | 499.8 | 501.5 | 502.4 |

La ingeniera de calidad abre la supercalculadora y resuelve tres preguntas, una línea a la vez:

| Línea | Respuesta |
| --- | --- |
| `m = MEAN(Llenado)` | 501.141666667 |
| `s = STDEV(Llenado)` | 1.36212289749 |
| `tam = N(Llenado)` | 12 |
| `t = TINV(0.975, tam - 1)` | 2.20098516009 |
| `medio = t * s / SQRT(tam)` | 0.865451599487 |
| `m - medio` | 500.276215067 |
| `m + medio` | 502.007118266 |
| `lie = 497` | 497 |
| `NORMCDF(lie, m, s)` | 0.00118054849169 |
| `ans * 1000000` | 1180.54849169 |
| `(m - lie) / (3 * s)` | 1.01353230174 |

**¿Dónde está centrado el proceso?** La media es 501.14 g. Las líneas 4 a 7 arman un [intervalo de confianza](learn:confidence-intervals-explained) de 95% para la media:

```formula
x̄ ± t(0.975, n − 1) · s / √n = 501.14 ± 2.201 × 1.362 / √12 = 501.14 ± 0.87 g
```

Así, el llenado promedio real muy probablemente está entre 500.28 y 502.01 g.

**¿Cuántos frascos quedan abajo de 497 g?** Si los pesos siguen una [distribución normal](learn:normal-distribution-explained) con esta media y esta desviación estándar, la proporción abajo de 497 g es 0.00118, unos 1,181 frascos por millón.

**¿Cuánto margen hay?** La última línea es la distancia de la media al límite inferior en unidades de tres desviaciones estándar, 1.01. Como s es la desviación estándar muestral total, este es el índice de desempeño inferior Ppl (ve [Cp, Cpk, Pp y Ppk](learn:cp-cpk-pp-ppk)). Valores cercanos a 1 indican que la cola inferior está cerca del límite.

## Cómo interpretar los resultados

### En palabras sencillas

Los doce frascos promedian 501.14 g, y el rango calculado a mano pone el llenado promedio verdadero entre unos 500.28 y 502.01 g, un rango que, construido así, atrapa el promedio verdadero en 95 de cada 100 muestras. Si los pesos de llenado siguen una curva de campana con este promedio y esta dispersión, cerca de 1,181 frascos por millón quedan debajo de 497 g, y el promedio está apenas a un ancho de tres distancias típicas arriba del límite, así que el extremo bajo está cerca. Doce frascos no pueden probar la forma del extremo bajo, así que toma ese conteo como una estimación del modelo. Copia las respuestas completas con Copiar en vez de volver a teclearlas.

### Los detalles

- **El historial muestra 12 cifras significativas.** Redondea para tu reporte, pero usa **Copiar** cuando necesites el valor completo en otro lado.
- **Una respuesta de columna** muestra cuántos valores tiene y los primeros, como *12 valores: 2.1, -0.6, …*.
- **La lista Variables** muestra lo que guardaste. Haz clic en un nombre para ponerlo en el cuadro.
- **Las probabilidades de `NORMCDF` son respuestas de un modelo.** Valen lo que vale el modelo normal detrás; doce frascos no pueden probar que la cola sea normal.

## Errores comunes

- **Ponerle a una variable el nombre de una función.** `n = N(Llenado)` da error, porque `N` es la función de conteo y los nombres no distinguen mayúsculas. Lo mismo pasa con `mean`, `pi` y `ans`. Usa `tam`, `prom` y similares.
- **Darle a `TINV` un α de dos colas.** Algunas tablas impresas y funciones de hojas de cálculo reciben el α de dos colas (0.05 para 95%). El `TINV` de StatLab recibe la probabilidad de la cola inferior: `TINV(0.975, 11)` da 2.201, mientras que `TINV(0.05, 11)` da −1.796, el percentil 5.
- **Comparar con `=` al inicio de una línea.** `x = 5` guarda 5 en x. Para probar si x es igual a 5, escribe `x == 5`.
- **Una variable que tapa una columna.** Si guardas una variable llamada `Llenado`, `Llenado` sin comillas ahora es la variable. Escribe `'Llenado'` o `C1` para llegar a la columna.
- **Confundir estimaciones de σ.** `STDEV` es la desviación estándar muestral total. Las gráficas de control y el Cpk usan una estimación dentro de subgrupos, que puede ser menor.

## Preguntas frecuentes

### ¿La supercalculadora cambia mi hoja?

No. Lee columnas pero nunca escribe en ellas. Para llevar una columna de resultados a la hoja, presiona **Copiar** en esa línea y pégala en una columna, o usa **Calc › Calculadora…**.

### ¿Se guarda mi historial de cálculos?

Sí, en este navegador, hasta que presiones **Limpiar**. Conserva las 200 líneas más recientes. No forma parte del archivo de proyecto.

### ¿Cómo obtengo z para un límite de 95% de un solo lado?

`NORMINV(0.95)` da 1.64485362695. Para 95% de dos lados, usa `NORMINV(0.975)`, que da 1.95996398454.

### ¿Puedo calcular probabilidades de conteos discretos?

Sí. `BINOMCDF(1, 50, 0.02)` da 0.735771394462, la probabilidad de a lo más un defectuoso en una muestra de 50 cuando el 2% sale defectuoso. `1 - POISSONCDF(3, 1.2)` da 0.0337689681857, la probabilidad de cuatro o más eventos cuando el promedio es 1.2.
