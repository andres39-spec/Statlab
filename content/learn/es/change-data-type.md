---
title: ¿Números guardados como texto? Cambia el tipo de datos
description: Cómo cambiar una columna entre números, texto y fechas en StatLab, qué pasa con los valores que no se pueden leer y cómo revisar el resultado.
slug: cambiar-tipo-de-datos
category: data
tools: data.change-type
related: import-data, recode-values, extract-from-date-time, calculator, export-data
updated: 2026-12-02
---

Cada columna de la hoja de trabajo tiene un **tipo de datos**: números, texto, o fechas y horas. El tipo decide qué puedes hacer con la columna: solo las columnas numéricas se pueden promediar o graficar, y solo las de fechas se pueden separar en días de la semana y horas. **Cambiar tipo de datos** convierte una columna de un tipo a otro. Su uso más común es un rescate: una columna de mediciones que se volvió texto porque alguien escribió `n/a` en una celda.

## En palabras sencillas

Cada columna guarda un solo tipo de valor: números, texto, o fechas y horas. El tipo decide qué puedes hacer con ella: solo los números se pueden promediar o graficar. Cambiar tipo de datos convierte una columna de un tipo a otro. Su uso más común es un rescate: una columna de mediciones que se volvió texto porque alguien escribió una nota como n/a en una celda.

## Cuándo usarlo

- Una columna numérica se volvió texto (su etiqueta termina en -T) por un valor equivocado como `n/a`, `<0.5`, `FDT` o un error de captura.
- Las fechas llegaron como texto, por ejemplo de un archivo con un formato poco común, y necesitas fechas reales.
- Quieres que códigos como números de parte o de lote se traten como etiquetas y no como cantidades.
- Necesitas las fechas como números de día de Excel, o convertir números de día de Excel de vuelta en fechas.

## Cómo hacerlo en StatLab

1. Selecciona una celda de la columna y elige **Datos › Cambiar tipo de datos…**.
2. Revisa la **Columna**. La nota debajo dice qué contiene ahora, por ejemplo *Ahora contiene: Texto*.
3. Elige **Cambiar a**: **Números**, **Texto** o **Fechas y horas**.
4. Presiona **Aceptar**. Resultados dice qué cambió y cuántos valores no se pudieron convertir. <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

Qué hace cada conversión:

| De | A | Qué pasa |
| --- | --- | --- |
| Texto | Números | Cada valor se lee como si lo escribieras. Los valores que no son números quedan faltantes (\*), y Resultados dice cuántos. |
| Texto | Fechas | Se leen en el orden de fecha de tu región. Los valores que no son fechas quedan faltantes. |
| Números o fechas | Texto | Cada valor se vuelve texto, escrito completo como lo capturarías. |
| Fechas | Números | Números de día, como en Excel: `46358.5` es el 2 de diciembre de 2026 a las 12:00. |
| Números | Fechas | Los números de día de Excel vuelven a ser fechas. |

## Ejemplo

Una celda de ensamble registra el torque (N·m) de un tornillo por cada lote. Dos celdas salieron mal: el operador escribió `n/a` en el lote L-204, cuya pieza se desechó antes de probarla, y `<12.0` en el lote L-206, donde la llave marcó un valor por debajo de su rango. En cuanto se escribió `n/a`, toda la columna Torque se volvió texto, y un aviso sobre la hoja lo indicó.

Antes (Torque es una columna de texto):

| C1-T Lote | C2-T Torque |
| --- | --- |
| L-201 | 12.4 |
| L-202 | 12.7 |
| L-203 | 12.1 |
| L-204 | n/a |
| L-205 | 12.5 |
| L-206 | <12.0 |

La ingeniera primero piensa en los dos valores de texto. `n/a` de verdad es una medición faltante. `<12.0` no: dice que el torque quedó por debajo de 12.0, y eso es información útil. Lo anota en su reporte, revisa el rango de la llave y luego convierte.

En **Datos › Cambiar tipo de datos…** elige Torque y **Cambiar a** **Números**. Resultados: *Se cambió C2-T Torque a números. 2 valores no se pudieron leer y ahora faltan.*

Después (Torque vuelve a ser numérica):

| C1-T Lote | C2 Torque |
| --- | --- |
| L-201 | 12.4 |
| L-202 | 12.7 |
| L-203 | 12.1 |
| L-204 | \* |
| L-205 | 12.5 |
| L-206 | \* |

La etiqueta es ahora C2 sin -T, y la columna ya sirve para cálculos y gráficas.

Un segundo caso de la misma planta: una columna *Envío* tiene fechas con hora. Al convertirla a **Números**, `2026-12-02 12:00` se vuelve `46358.5` y `2026-12-01 18:30` se vuelve `46357.7708333` (la celda muestra 12 cifras significativas). La parte entera cuenta días en el sistema de Excel y la parte decimal es la fracción del día: las 18:30 son 0.7708333 de un día.

## Cómo interpretar los resultados

### En palabras sencillas

Dos celdas no se pudieron leer como números y ahora están vacías, la cuenta que reporta la línea de Resultados. Una de ellas, n/a, sí era una medición faltante. La otra, una nota de que el torque estaba abajo de 12.0, tenía información real, así que la ingeniera la anotó antes de convertir. La etiqueta de la columna perdió su T y la columna vuelve a ser numérica, lista para cálculos y gráficas. Después de convertir fechas en números, o texto en fechas, compara algunos valores con la fuente.

### Los detalles

- **Lee el conteo en Resultados.** *2 valores no se pudieron leer* te dice exactamente cuántas celdas quedaron faltantes. Si el número es mayor de lo que esperabas, deshaz y revisa primero los valores de texto.
- **Revisa la etiqueta.** C2 significa numérica, C2-T texto y C2-D fechas.
- **Compara algunos valores con el origen.** Sobre todo después de convertir texto en fechas, revisa que el día y el mes estén en el orden correcto para tu región.

## Errores comunes

- **Convertir sin mirar.** Cada valor que no se puede leer queda faltante, y el texto original se pierde (hasta que deshaces). Revisa primero los valores de texto y corrige los que son errores de captura, como `l2.4` con una letra l en lugar de un uno, o `12.4 Nm` con la unidad escrita.
- **Tratar valores límite como faltantes.** `<0.5` o `>100` son resultados censurados, no celdas vacías. Volverlos faltantes sesga el promedio hacia arriba o hacia abajo. Regístralos aparte antes de convertir.
- **Esperar que regresen los ceros a la izquierda.** Convertir una columna numérica a texto escribe `12`, no `0012`: los ceros se perdieron cuando los valores se leyeron como números. Importa esos códigos desde un archivo de Excel donde estén guardados como texto, o captúralos en una columna de texto.
- **Usar números de día cuando necesitas duraciones.** No necesitas convertir las fechas para restarlas. En la [calculadora](learn:calculator), `Envío - Fabricación` da días directamente, y al multiplicar por 24 da horas.

## Preguntas frecuentes

### ¿Por qué toda mi columna se volvió texto al escribir una palabra?

Una columna guarda un solo tipo. El texto escrito en una columna numérica la vuelve de texto para que no se pierda nada de lo que escribiste, y un aviso lo indica. Presiona <kbd>Ctrl</kbd>+<kbd>Z</kbd> de inmediato para deshacer, o corrige la celda después y regresa el tipo.

### ¿Qué son los números de día de Excel?

Excel guarda una fecha como el número de días desde el 30 de diciembre de 1899, con la hora como fracción del día. StatLab usa los mismos números, así que `46358` es el 2 de diciembre de 2026 en los dos.

### ¿Puedo convertir fechas de texto escritas día primero si mi región usa mes primero?

La conversión de texto a fecha sigue la región de tu navegador. Para un archivo con otro orden de fecha, vuelve a importarlo y ajusta **Fechas** en el [diálogo de importación](learn:import-data), o cambia la región de tu navegador.

### ¿Cambiar el tipo cambia mis valores?

Solo su representación. Los números convertidos a texto y de vuelta son los mismos números. Las excepciones son los valores que no se pueden leer, que quedan faltantes, y los ceros a la izquierda, que un número no puede guardar.
