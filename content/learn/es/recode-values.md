---
title: Recodificar valores: reemplazar códigos y agrupar rangos
description: Cómo recodificar valores en StatLab: convierte códigos en etiquetas o rangos de números en clases, con reglas en orden, faltantes y un ejemplo.
slug: recodificar-valores
category: data
tools: data.recode
related: change-data-type, extract-from-date-time, pareto-chart, tally, calculator
updated: 2026-12-02
---

**Recodificar** reemplaza los valores de una columna según reglas: cada `1` se vuelve *Mañana*, cada valor de 58 a 62 se vuelve *OK*, cada valor faltante se vuelve *Sin dato*. Convierte códigos en nombres legibles, agrupa una medición en clases y limpia etiquetas inconsistentes, sin volver a capturar los datos a mano. El resultado va a una columna nueva o reemplaza la original.

## En palabras sencillas

Los datos a menudo llegan como códigos o números crudos difíciles de leer: un turno escrito como 1, 2 o 3, o una dureza que solo importa como blanda, buena o dura. Recodificar reemplaza valores con reglas que tú escribes, como "cada 1 se vuelve Mañana" o "cada valor de 58 a 62 se vuelve OK", como un traductor que trabaja con un glosario corto. Te ahorra volver a teclear y conserva los datos originales a menos que decidas sobrescribirlos.

## Cuándo usarlo

- Un registrador de datos o una exportación del MES escribe turnos, máquinas o tipos de defecto como números, y tus reportes necesitan nombres.
- Quieres agrupar una medición en clases, como abajo, dentro y arriba de especificación, para contar cada clase o hacer un [diagrama de Pareto](learn:pareto-chart).
- Las etiquetas son inconsistentes (`Pasa`, `PASA`, `OK`) y deben quedar iguales antes de contarlas o de [desapilar](learn:unstack-column) por ellas.
- Necesitas números a partir de texto, como `TRUE`/`FALSE` o `Pasa`/`Falla` convertidos en 1 y 0.

## Cómo hacerlo en StatLab

1. Selecciona una celda de la columna que vas a recodificar y elige **Datos › Recodificar valores…**.
2. Revisa la **Columna**.
3. Llena una regla por fila: un **Valor actual** y su **Valor nuevo**. **Agregar regla** da más filas. Un valor actual puede ser:
   - un valor: `3`, `Línea A`. El texto debe coincidir exactamente, incluidas las mayúsculas;
   - un rango de números: `1:5` abarca todos los valores de 1 a 5, con ambos extremos incluidos;
   - `*`: los valores faltantes.
4. En **Dónde poner el resultado**, elige **En una columna nueva** (con un nombre como *Turno_recod*) o **Reemplazar la columna original**.
5. Presiona **Aceptar**. Resultados anota qué columna se recodificó y en cuál, y <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

Cómo se aplican las reglas:

- **Cada valor toma la primera regla que coincide**, de arriba abajo. Pon primero la regla más específica.
- **Los valores que ninguna regla abarca se quedan como están.**
- **El tipo del resultado sigue a su contenido.** Si todos los resultados son números, la columna es numérica; si alguno es texto, toda la columna es de texto, y los números sin regla también se vuelven texto.

## Ejemplo

Una línea de tratamiento térmico registra el turno como 1, 2 o 3 y la dureza de cada pieza en HRC. La especificación es de 58 a 62 HRC. En una pieza no se anotó el turno.

Antes:

| C1 Turno | C2 Dureza |
| --- | --- |
| 1 | 58.2 |
| 2 | 61.5 |
| 3 | 55.9 |
| 1 | 63.1 |
| \* | 59.4 |
| 2 | 57.3 |
| 3 | 64.8 |
| 1 | 62 |

**De códigos de turno a nombres.** Recodifica Turno con cuatro reglas, en una columna nueva:

| Valor actual | Valor nuevo |
| --- | --- |
| `1` | Mañana |
| `2` | Tarde |
| `3` | Noche |
| `*` | Sin dato |

**De dureza a clases.** Recodifica Dureza con tres reglas, en este orden:

| Valor actual | Valor nuevo |
| --- | --- |
| `58:62` | OK |
| `0:58` | Blanda |
| `62:100` | Dura |

Los rangos se tocan en 58 y 62, así que ningún valor puede caer entre ellos. Como gana la primera regla que coincide, una pieza con exactamente 58 o 62 HRC queda *OK*, lo correcto para una especificación que incluye sus límites.

Después de las dos recodificaciones:

| C1 Turno | C2 Dureza | C3-T Turno_recod | C4-T Dureza_recod |
| --- | --- | --- | --- |
| 1 | 58.2 | Mañana | OK |
| 2 | 61.5 | Tarde | OK |
| 3 | 55.9 | Noche | Blanda |
| 1 | 63.1 | Mañana | Dura |
| \* | 59.4 | Sin dato | OK |
| 2 | 57.3 | Tarde | Blanda |
| 3 | 64.8 | Noche | Dura |
| 1 | 62 | Mañana | OK |

Al contar las clases quedan cuatro piezas OK, dos blandas y dos duras:

```chart
{"type": "bar", "title": "Piezas por clase de dureza", "categories": ["Blanda", "OK", "Dura"], "values": [2, 4, 2], "yLabel": "Piezas"}
```

Las columnas nuevas facilitan la siguiente pregunta: las dos piezas del turno de noche están fuera de especificación, una blanda y una dura. Ocho piezas son muy pocas para concluir algo, pero es una pista por la que vale la pena juntar más datos.

## Cómo interpretar los resultados

### En palabras sencillas

La nueva columna de turno muestra nombres en vez de códigos, y la columna de dureza clasifica cada pieza como OK, Blanda o Dura; una pieza exactamente en 58 o 62 cuenta como OK, porque gana la primera regla que encaja. Cuatro piezas están OK, dos blandas y dos duras, y las dos piezas del turno de noche están fuera, una para cada lado. Ocho piezas son muy pocas para culpar al turno de noche, pero es una pista que vale la pena seguir con más datos. Revisa las columnas nuevas por algún valor original que quedó sin cambiar, lo que significa que ninguna regla lo atrapó, y revisa que los conteos sumen todas las filas.

### Los detalles

- **Recorre la columna nueva buscando sobrantes.** Cualquier valor original que siga visible significa que ninguna regla lo abarcó. En un resultado de texto, un `4` sin regla se queda como el texto `4`, y es fácil no verlo.
- **Revisa la etiqueta.** Una etiqueta con -T es texto; una sin terminación significa que todos los resultados fueron números.
- **Cuenta cada clase.** Asegúrate de que los conteos sumen el número de filas, incluidos los faltantes que recodificaste.

## Errores comunes

- **Huecos entre rangos.** Las reglas `0:57.9` y `58:62` no dejan nada para 57.95, que se queda como número en una columna de texto. Haz que los rangos se toquen (`0:58`, `58:62`) y usa el orden de las reglas para decidir el límite compartido.
- **Mayúsculas y escritura en reglas de texto.** Una regla para `Pasa` no abarca `pasa` ni `PASA`. Agrega una regla por cada escritura, todas con el mismo valor nuevo.
- **Reemplazar la original por accidente.** **Reemplazar la columna original** pierde los valores crudos. Recodificar en una columna nueva deja la medición junto a su clase, y la vas a querer cuando alguien pregunte por qué una pieza se clasificó como blanda.
- **Olvidar los faltantes.** Sin una regla `*`, los faltantes siguen faltando. Muchas veces eso es lo correcto, pero decídelo a propósito.

## Preguntas frecuentes

### ¿Puedo recodificar texto en números?

Sí. Si todos los resultados son números, la columna nueva es numérica. Por ejemplo, las reglas `Pasa` → 1 y `Falla` → 0 dan una columna numérica, siempre que no quede otro texto.

### ¿Puedo recodificar fechas?

Sí, con fechas sueltas o rangos de fechas escritos como los capturarías. Para agrupar fechas por mes o por día de la semana, [Extraer de fecha/hora](learn:extract-from-date-time) suele ser más sencillo.

### ¿Qué pasa si dos reglas abarcan el mismo valor?

Gana la primera regla de arriba abajo. Úsalo a propósito en los límites, como en el ejemplo.

### ¿Cómo agrupo valores en clases del mismo ancho?

Escribe una regla de rango por clase, como `0:10`, `10:20`, `20:30`, y los límites compartidos se van a la regla anterior. Si prefieres una fórmula, la [calculadora](learn:calculator) puede calcular la clase con `FLOOR(Dureza / 2) * 2`.
