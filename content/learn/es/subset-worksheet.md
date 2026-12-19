---
title: Subconjunto de la hoja: filtrar filas con una condición
description: Cómo conservar o eliminar las filas que cumplen una condición en StatLab, como un turno o una prensa, con fórmulas, faltantes y deshacer.
slug: subconjunto-de-la-hoja
category: data
tools: data.subset
related: calculator, sort-data, insert-delete-rows-columns, unstack-column, project-files
updated: 2026-12-02
---

Sacar un **subconjunto** de la hoja de trabajo conserva solo las filas que quieres, o elimina las que no, en todas las columnas a la vez. Eliges las filas con una condición, como `Turno = "Noche"`, o con una lista de números de fila. Así reduces un conjunto de datos grande a una máquina, un turno o un lote antes de analizarlo, o quitas filas que no deberían estar, como tiros de prueba.

## En palabras sencillas

Hacer un subconjunto conserva solo las filas que quieres, o borra las que no, en todas las columnas a la vez, como sacar el contenido de un cajón de un archivero. Eliges las filas con una condición, como solo el turno de noche, o con una lista de números de fila. Reduce un conjunto grande de datos a una máquina, turno o lote antes de analizarlo, o quita filas que no deberían estar, como inyecciones de prueba.

## Cuándo usarlo

- Quieres analizar un grupo por separado: una prensa, un proveedor, un producto.
- Necesitas quitar filas que no pertenecen a un estudio: piezas de ajuste, corridas de prueba rechazadas, lecturas tomadas después de un cambio conocido.
- Quieres quitar las filas con valores faltantes en una columna clave antes de exportar los datos.
- Quieres conservar un periodo, como las filas de una semana, con una condición sobre una columna de fechas.

Si solo quieres comparar grupos, muchas veces no necesitas un subconjunto: la mayoría de los análisis aceptan una columna de grupos. El subconjunto sirve cuando las demás filas deben salir de la hoja.

## Cómo hacerlo en StatLab

1. Elige **Datos › Subconjunto de la hoja…**.
2. En **Elegir filas por**, escoge una opción:
   - **Una condición**: una fórmula que sea verdadera para las filas que quieres, escrita como en [Calc › Calculadora](learn:calculator). Ejemplos: `'Peso' > 251`, `Prensa = "P1"`, `Turno = "Noche" AND NOT ISMISSING(Peso)`.
   - **Números de fila**: una lista como `1:10, 15, 20:25`.
3. En **Qué hacer**, escoge **Conservar estas filas y eliminar el resto** o **Eliminar estas filas**.
4. Lee la línea bajo los campos. Dice cuántas filas quedarán, por ejemplo *Conserva 4 de 10 filas*, o qué está mal en la condición.
5. Presiona **Aceptar**. Resultados anota cuántas filas se conservaron. <kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace el subconjunto.

Reglas importantes:

- **Filas completas.** Las filas se conservan o eliminan en todas las columnas, así los valores de cada pieza siguen juntos.
- **Las comparaciones de texto son exactas.** `Prensa = "p1"` no coincide con `P1`. Escribe el texto entre comillas dobles, tal como aparece en la hoja.
- **Combina condiciones** con `AND` (y), `OR` (o) y `NOT` (no), y agrúpalas con paréntesis.
- **Los faltantes nunca coinciden.** Si la condición de una fila no se puede evaluar porque falta un valor que necesita, la fila cuenta como que no coincide. Con **Conservar estas filas** se elimina; con **Eliminar estas filas** se queda.

## Ejemplo

Un área de moldeo tiene dos prensas en dos turnos. Los supervisores sospechan que las piezas del turno de noche salen más pesadas. La hoja tiene diez piezas; un peso no se registró.

Antes:

| C1-T Turno | C2-T Prensa | C3 Peso (g) |
| --- | --- | --- |
| Día | P1 | 250.4 |
| Día | P2 | 249.7 |
| Noche | P1 | 251.2 |
| Noche | P2 | \* |
| Día | P1 | 250.9 |
| Noche | P1 | 252.2 |
| Noche | P2 | 249.9 |
| Día | P2 | 250.1 |
| Noche | P1 | 251.6 |
| Día | P1 | 250.3 |

Para estudiar las piezas medidas del turno de noche, la ingeniera guarda el proyecto, elige **Datos › Subconjunto de la hoja…**, **Una condición**, y escribe:

```
Turno = "Noche" AND NOT ISMISSING(Peso)
```

El diálogo muestra *Conserva 4 de 10 filas*. Cinco filas son del turno de noche, y una no tiene peso. Con **Conservar estas filas y eliminar el resto**, presiona **Aceptar**. Resultados: *Se conservaron 4 de 10 filas.*

Después:

| C1-T Turno | C2-T Prensa | C3 Peso (g) |
| --- | --- | --- |
| Noche | P1 | 251.2 |
| Noche | P1 | 252.2 |
| Noche | P2 | 249.9 |
| Noche | P1 | 251.6 |

Las filas que quedan sugieren que las piezas pesadas de la noche vienen todas de la prensa P1, lo que acota la pregunta. Deshace el subconjunto y prueba `Prensa = "P1"`, que conserva las seis filas de P1 de ambos turnos.

Dos variantes con los mismos datos:

- **Eliminar estas filas** con `'Peso' > 251` elimina las filas 3, 6 y 9 y conserva las otras siete, incluida la fila 4, porque su peso faltante no se puede comparar con 251.
- **Números de fila** `4, 7` con **Eliminar estas filas** quita exactamente esas dos filas y conserva ocho.

## Cómo interpretar los resultados

### En palabras sencillas

Antes de presionar Aceptar, el diálogo dice cuántas filas conserva la condición, aquí 4 de 10: las cinco piezas del turno de noche menos la que no tiene peso. Si el conteo está lejos de lo que esperabas, o es cero, la condición probablemente está mal, a menudo un valor de texto escrito o con mayúsculas distintas. Una fila con un valor faltante nunca se borra por una comparación, porque un peso faltante no se puede comparar con nada. Después, la línea de Resultados registra cuántas filas se conservaron, algo que puedes citar en un reporte. Guarda el proyecto antes, o usa deshacer, para recuperar los datos completos.

### Los detalles

- **Revisa el conteo antes de presionar Aceptar.** Si esperabas más o menos la mitad de las filas y el diálogo dice *Conserva 0 de 10 filas*, la condición está mal, muchas veces por una diferencia de escritura o de mayúsculas en un valor de texto.
- **Lee el mensaje cuando la condición falla.** El diálogo dice qué está mal, como un nombre de columna que no conoce, o que la condición debe ser verdadera o falsa en cada fila.
- **Lee Resultados después.** Queda el registro de cuántas filas dejó el subconjunto, que puedes citar en un reporte.

## Errores comunes

- **Hacer el subconjunto sin una copia.** El subconjunto cambia esta hoja. Guarda antes el [proyecto](learn:project-files), o usa **Guardar proyecto como…** para el subconjunto, así los datos completos siguen disponibles. Deshacer también funciona.
- **Mayúsculas equivocadas.** `Línea = "a"` no coincide con `A`. Copia el valor de una celda si no estás seguro de cómo está escrito.
- **Olvidar los faltantes.** `Peso < 250` no conserva ninguna fila con peso faltante, y con **Eliminar estas filas** las deja todas. Agrega `ISMISSING(Peso)` a la condición cuando quieras tratarlas de forma explícita.
- **Escoger a conveniencia.** Eliminar filas solo porque se ven mal no es limpiar datos. Quita filas por una razón documentada, como piezas de ajuste o una falla conocida del instrumento, y dilo en tu reporte.

## Preguntas frecuentes

### ¿Cómo conservo las filas entre dos fechas?

Compara la columna de fechas con dos fechas hechas con `DATE(año, mes, día)`, por ejemplo `Medición >= DATE(2026, 11, 1) AND Medición < DATE(2026, 12, 1)` para noviembre.

### ¿Cómo elimino todas las filas con un valor faltante en una columna?

Usa **Una condición** con `ISMISSING(Peso)` y elige **Eliminar estas filas**.

### ¿Puedo usar números de fila y una condición al mismo tiempo?

No en un solo paso. Haz el subconjunto dos veces, una con cada criterio, o combínalos en la condición usando una columna de números de fila hecha con **Calc › Crear datos con patrón…**.

### ¿El subconjunto cambia otras columnas?

Sí, a propósito. Las filas se conservan o eliminan en todas las columnas, así la hoja queda consistente.
