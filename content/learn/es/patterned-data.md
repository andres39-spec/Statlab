---
title: Crear datos con patrón: secuencias para experimentos y estudios
description: Cómo llenar una columna con una secuencia en StatLab: pasos, conteo hacia atrás y repeticiones, para armar un experimento o un estudio R&R.
slug: datos-con-patron
category: data
tools: calc.patterned
related: factorial-design, gage-rr-crossed, gage-study-worksheet, calculator, doe-explained
updated: 2026-12-02
---

**Crear datos con patrón** llena una columna nueva con una secuencia regular de números: del 1 al 12, de 0 a 1 en pasos de 0.1, de 10 hacia abajo hasta 0. También puede repetir cada valor y repetir toda la lista, que es justo lo que necesitas para armar las columnas de factores de un experimento o de un estudio de medición, donde cada combinación de ajustes debe aparecer el mismo número de veces. Escribir esas columnas a mano es lento y fácil de equivocar; un patrón es rápido y se puede revisar.

## En palabras sencillas

Planear un experimento significa anotar cada combinación de ajustes a probar, a menudo cada una más de una vez. Teclear esas columnas a mano es lento y fácil de equivocar. Este comando llena una columna con una secuencia regular, como de 1 a 12 o de 150 a 190 en pasos de 20, y puede repetir cada valor y la lista completa cuantas veces pidas, como un calendario repite los días dentro de las semanas y las semanas dentro de los meses.

## Cuándo usarlo

- Necesitas una columna de número de corrida o de muestra, del 1 al n.
- Estás planeando un experimento y quieres una columna por factor, con todas las combinaciones de niveles.
- Estás preparando un estudio de medición: piezas, operadores y repeticiones en un orden regular.
- Quieres una malla de valores con el mismo espaciado, como temperaturas cada 5 °C, para calcular una curva con la [calculadora](learn:calculator).
- Necesitas un índice de tiempo para lecturas tomadas a intervalos fijos.

## Cómo hacerlo en StatLab

1. Elige **Calc › Crear datos con patrón…**.
2. Llena **Desde** (el primer valor), **Hasta** (el último) y **En pasos de**. El paso puede ser decimal, y negativo para contar hacia atrás. Los valores iniciales dan del 1 al 10 en pasos de 1.
3. Ajusta **Repetir cada valor (veces)**: 2 convierte 1 2 3 en 1 1 2 2 3 3.
4. Ajusta **Repetir toda la lista (veces)**: 2 convierte 1 2 3 en 1 2 3 1 2 3. Puedes usar las dos repeticiones juntas.
5. Si quieres, escribe un **Nombre de la columna nueva (opcional)**. La vista previa muestra cuántos valores obtendrás y los primeros, como *12 valores: 150, 150, 170, …*.
6. Presiona **Aceptar**. La columna va después de la última columna en uso, y Resultados dice, por ejemplo, *Se guardaron 12 valores en C2.* <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo deshace.

Una secuencia se detiene en el último valor que no pasa de **Hasta**: de 0 a 1 en pasos de 0.3 da 0, 0.3, 0.6, 0.9. Si el paso va en dirección contraria a **Hasta**, o la columna tendría más de un millón de valores, la vista previa lo avisa y **Aceptar** queda desactivado. Las repeticiones deben ser números enteros de 1 o más.

La longitud de la columna es:

```formula
filas = (valores de la lista) × (repetir cada valor) × (repetir toda la lista)
```

## Ejemplo

Una línea de pintura quiere saber cómo afectan la temperatura y el tiempo de curado a la adherencia. El plan es un factorial completo: tres temperaturas (150, 170 y 190 °C) y dos tiempos (10 y 20 min), o sea seis combinaciones, cada una corrida dos veces. Son 12 corridas.

Desde una hoja vacía, el ingeniero crea cuatro columnas:

| Columna | Desde | Hasta | En pasos de | Repetir cada valor | Repetir toda la lista | Filas |
| --- | --- | --- | --- | --- | --- | --- |
| Corrida | 1 | 12 | 1 | 1 | 1 | 12 × 1 × 1 = 12 |
| Réplica | 1 | 2 | 1 | 6 | 1 | 2 × 6 × 1 = 12 |
| Temperatura | 150 | 190 | 20 | 2 | 2 | 3 × 2 × 2 = 12 |
| Tiempo | 10 | 20 | 10 | 1 | 6 | 2 × 1 × 6 = 12 |

La hoja después de los cuatro comandos:

| C1 Corrida | C2 Réplica | C3 Temperatura | C4 Tiempo |
| --- | --- | --- | --- |
| 1 | 1 | 150 | 10 |
| 2 | 1 | 150 | 20 |
| 3 | 1 | 170 | 10 |
| 4 | 1 | 170 | 20 |
| 5 | 1 | 190 | 10 |
| 6 | 1 | 190 | 20 |
| 7 | 2 | 150 | 10 |
| 8 | 2 | 150 | 20 |
| 9 | 2 | 170 | 10 |
| 10 | 2 | 170 | 20 |
| 11 | 2 | 190 | 10 |
| 12 | 2 | 190 | 20 |

Cada réplica contiene las seis combinaciones de temperatura y tiempo una vez. El truco está en el orden de los factores, del que cambia más lento al que cambia más rápido:

- El factor más rápido (Tiempo) repite cada valor una vez y repite la lista hasta llenar las filas: 12 ÷ 2 = 6 veces.
- El siguiente factor (Temperatura) repite cada valor tantas veces como niveles tiene el factor más rápido, 2, y repite su lista 12 ÷ (3 × 2) = 2 veces.
- El factor más lento (Réplica) repite cada valor 3 × 2 = 6 veces, el número de combinaciones de los factores más rápidos.

Los resultados de adherencia van después en una quinta columna conforme se hacen las corridas. Ve [diseño de experimentos](learn:doe-explained) y [diseños factoriales](learn:factorial-design) para saber cómo se analiza un plan así.

## Cómo interpretar los resultados

### En palabras sencillas

Cada una de las cuatro columnas nuevas tiene 12 valores, así que se alinean. La columna de tiempo alterna 10, 20; la de temperatura cambia cada dos filas; la de réplica cambia después de seis filas. Leyendo a lo largo de las filas, cada uno de los seis pares de temperatura y tiempo aparece exactamente dos veces, una en cada réplica, que es lo que pedía el plan. Antes de presionar Aceptar, revisa que los conteos mostrados coincidan y que los primeros valores se repitan como querías; luego anota cada resultado en una columna nueva conforme se hagan las corridas.

### Los detalles

- **Revisa el conteo en la vista previa** antes de presionar **Aceptar**. Todas las columnas de factores de un estudio deben tener la misma longitud; si una dice 10 valores y otra 12, algún ajuste está mal.
- **Revisa las primeras filas de la columna nueva.** La vista previa muestra hasta 12 valores, suficientes para ver si cada valor se repite como querías.
- **Revisa las combinaciones.** En un factorial completo, cada combinación de niveles aparece el mismo número de veces. En el ejemplo, cada uno de los seis pares de temperatura y tiempo aparece exactamente dos veces.

## Errores comunes

- **Un paso en la dirección equivocada.** De 10 a 0 en pasos de 1 nunca llega, así que la vista previa dice *Con estos valores nunca se llega al final, o se generan más de un millón de valores.* Usa un paso de −1.
- **Esperar que se incluya Hasta.** Solo se incluye si los pasos caen en él. De 0 a 1 en pasos de 0.3 termina en 0.9.
- **Columnas de longitudes distintas.** Si una columna de factor es más corta, sus últimas filas quedan vacías y esas corridas no tienen ajuste. Usa la fórmula de filas de arriba para cada columna.
- **Correr las pruebas en el orden de la tabla.** El orden con patrón es para planear. Corre las pruebas en orden aleatorio cuando puedas, para que la deriva del material, del clima o del operador no coincida con un factor, y anota el orden real de corrida en su propia columna.
- **Querer niveles de texto.** El diálogo genera números. Para etiquetas como *Bajo* y *Alto*, crea los códigos 1 y 2 y luego usa [Recodificar valores](learn:recode-values).

## Preguntas frecuentes

### ¿Cómo armo un estudio de medición?

Para 10 piezas medidas dos veces por cada uno de 3 operadores (60 filas): piezas del 1 al 10, cada valor 2 veces, toda la lista 3 veces; operadores del 1 al 3, cada valor 20 veces; repeticiones del 1 al 2, cada valor una vez, toda la lista 30 veces. Ve [R&R del sistema de medición cruzado](learn:gage-rr-crossed) para el análisis.

### ¿Puedo crear una columna de fechas?

No con este diálogo, pero se logra en dos pasos. Crea un número de día, como del 1 al 5, en una columna llamada *Día*, y luego usa la [calculadora](learn:calculator) con `DATE(2026, 12, 1) + 'Día' - 1`, que da del 1 al 5 de diciembre de 2026.

### ¿Sobrescribe alguna columna?

No. Siempre llena una columna nueva después de la última en uso.

### ¿Por qué los pasos decimales dan números limpios?

StatLab redondea cada valor a los decimales del inicio y del paso, así que de 0 a 1 en pasos de 0.1 da exactamente 0.3, no 0.30000000000000004.
