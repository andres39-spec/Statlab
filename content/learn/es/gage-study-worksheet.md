---
title: Hoja de trabajo para estudio R&R: cómo planear y aleatorizar
description: Cómo planear la hoja de captura de un estudio R&R: elegir piezas, operadores y ensayos, aleatorizar el orden de las corridas y mantener el estudio a ciegas.
slug: hoja-de-trabajo-estudio-rr
category: msa
tools: stat.quality.gage.worksheet
related: gage-rr-crossed, gage-rr-nested, measurement-system-analysis-explained, gage-run-chart, attribute-agreement-analysis
updated: 2026-12-20
---

Una **hoja de trabajo para estudio R&R** es la hoja de corridas de un estudio del sistema de medición: una fila por medición, que indica qué operador mide qué pieza en qué ensayo, en orden aleatorio, con una columna vacía para el resultado. Planearla antes de que alguien tome el instrumento es lo que hace válido el análisis posterior. Un estudio mal planeado, con piezas medidas en orden fijo o piezas todas iguales, no se puede rescatar con ningún cálculo.

## En palabras sencillas

Una hoja de trabajo para un estudio del instrumento es la hoja de corridas que llenas antes de que alguien tome el instrumento: una fila por medición, que dice qué operador mide qué pieza en qué intento, en un orden revuelto, con una casilla vacía para la lectura. Planearla primero es lo que hace confiable el análisis posterior. Un estudio con piezas medidas en un orden fijo, o con piezas todas parecidas, no se puede rescatar con ningún cálculo después.

## Cuándo usarla

- Antes de cada estudio [R&R cruzado](learn:gage-rr-crossed), [R&R anidado](learn:gage-rr-nested) o de [concordancia de atributos](learn:attribute-agreement-analysis).
- Cuando quieres que el orden de las mediciones sea aleatorio pero práctico, para que los operadores no vayan y vengan entre estaciones.
- Cuando varias personas van a capturar los datos y necesitas una sola hoja que diga exactamente qué hacer y dónde anotar cada resultado.

## Cómo funciona

**1. Elige las piezas.** Escoge piezas que cubran el rango del proceso, del extremo bajo al extremo alto de la producción normal, no piezas consecutivas de una hora. Si el instrumento se usa para aceptar o rechazar piezas, incluye algunas cerca de cada límite de especificación. Diez piezas es lo usual; la variación entre piezas y el número de categorías distintas se estiman mucho mejor con más piezas que con más ensayos.

**2. Elige los operadores.** Usa a las personas que normalmente hacen la medición, por lo general tres. Si siempre mide una sola persona, un solo operador está bien, y el estudio estima entonces solo la repetibilidad.

**3. Elige el número de ensayos.** Dos o tres. Cada ensayo adicional agrega grados de libertad para la repetibilidad, pero más allá de tres la ganancia es pequeña.

**4. Aleatoriza el orden.** Dentro de cada ensayo, cada operador mide todas las piezas en un orden aleatorio nuevo. Un orden totalmente aleatorio entre operadores es mejor en teoría pero rara vez es práctico; aleatorizar dentro de cada operador y ensayo elimina el riesgo principal, que los operadores recuerden su lectura anterior.

**5. Mantenlo a ciegas.** Los operadores no deben saber qué pieza miden. Marca las piezas de forma discreta (por abajo, o con un código), y pide que una segunda persona las entregue y anote los resultados.

**6. Registra información adicional.** Fecha, hora, número de serie del instrumento, temperatura y una columna de comentarios para cualquier cosa inusual (una pieza que se cayó, un instrumento que se volvió a poner en cero).

El diseño fija los grados de libertad disponibles para cada estimación. En un estudio cruzado con p piezas, o operadores y r ensayos:

| Diseño (piezas × operadores × ensayos) | Corridas | GL piezas | GL operadores | GL interacción | GL repetibilidad |
| --- | --- | --- | --- | --- | --- |
| 10 × 3 × 2 | 60 | 9 | 2 | 18 | 30 |
| 10 × 3 × 3 | 90 | 9 | 2 | 18 | 60 |
| 10 × 2 × 3 | 60 | 9 | 1 | 9 | 40 |
| 5 × 3 × 2 | 30 | 4 | 2 | 8 | 15 |

La repetibilidad tiene GL = p·o·(r − 1); los operadores solo o − 1. La reproducibilidad siempre se estima con muy pocos grados de libertad, una de las razones por las que el componente de operadores varía tanto de un estudio a otro.

**En StatLab**, **Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Crear hoja de trabajo para estudio R&R…** escribe esta hoja para un estudio cruzado: el orden de corrida, el orden estándar, la pieza (numerada 1, 2, 3…), el operador (por nombre, o A, B, C), el ensayo y una columna vacía para las lecturas. De forma predeterminada baraja las piezas dentro de cada operador y ensayo, como recomienda el paso 4; también puede barajar todas las corridas o mantener el orden estándar. Una semilla da de nuevo la misma hoja. No escribe códigos ciegos: si los usas, agrega tú una columna con ellos.

## Ejemplo

Una planta revisa el medidor de interiores que se usa en un barreno de cilindro de 40 mm. El equipo planea 10 piezas × 3 operadores × 2 ensayos = 60 mediciones.

Toman piezas de tres días de producción, eligen dos barrenos chicos, dos grandes y seis intermedios, y los numeran del 1 al 10. Un técnico además da a cada pieza un código ciego, escrito por abajo: la pieza 1 es 104, la 2 es 108, la 3 es 105, la 4 es 110, la 5 es 102, la 6 es 109, la 7 es 107, la 8 es 103, la 9 es 101 y la 10 es 106.

El orden de las corridas: en el ensayo 1, el operador A mide las diez piezas en un orden aleatorio, luego B en otro y luego C en otro; el ensayo 2 repite el patrón con órdenes aleatorios nuevos, después de un descanso para que las lecturas no estén frescas en la memoria. Las primeras 12 filas de la hoja:

| Corrida | Operador | Ensayo | Pieza | Código | Diámetro (mm) |
| --- | --- | --- | --- | --- | --- |
| 1 | A | 1 | 6 | 109 | |
| 2 | A | 1 | 7 | 107 | |
| 3 | A | 1 | 1 | 104 | |
| 4 | A | 1 | 8 | 103 | |
| 5 | A | 1 | 4 | 110 | |
| 6 | A | 1 | 3 | 105 | |
| 7 | A | 1 | 5 | 102 | |
| 8 | A | 1 | 10 | 106 | |
| 9 | A | 1 | 2 | 108 | |
| 10 | A | 1 | 9 | 101 | |
| 11 | B | 1 | 5 | 102 | |
| 12 | B | 1 | 9 | 101 | |

Quien entrega las piezas lee la columna Código; el operador solo ve la pieza. El análisis usa las columnas Pieza y Operador, así que los códigos nunca llegan al cálculo.

## Cómo interpretar los resultados

### En palabras sencillas

La hoja no da resultados propios; decide qué tan buenos pueden ser los resultados posteriores. Antes de empezar, revisa cuatro cosas. Cada combinación de pieza, operador e intento aparece exactamente una vez. Las piezas cubren todo el rango que hace el proceso. El orden está revuelto y se conserva, para que después puedas graficar las lecturas en el orden en que se tomaron y detectar un corrimiento. Y el instrumento se usa como se usa normalmente: calibrado, a su temperatura usual, con su dispositivo y su método habituales. Los códigos ocultos en las piezas evitan que los operadores recuerden lecturas anteriores.

### Los detalles

La hoja de trabajo no tiene resultados propios; decide qué tan buenos podrán ser los resultados posteriores. Antes de empezar, revisa cuatro cosas:

- **Cada combinación de pieza, operador y ensayo aparece exactamente una vez.** Un análisis cruzado necesita una tabla balanceada; una celda faltante obliga a un análisis más complejo.
- **Las piezas cubren el proceso.** Si después los valores medidos salen muy juntos, el %VE saldrá inflado y el ndc subestimado.
- **El orden es aleatorio y queda registrado.** Conserva la columna de orden de corrida para graficar los resultados en orden de tiempo con una [gráfica de corridas del sistema de medición](learn:gage-run-chart) y detectar derivas durante el estudio.
- **El instrumento está en su estado normal.** Calibrado, a su temperatura normal, con su dispositivo normal y usado con el método normal. Si no, el estudio describe un instrumento que nadie usa.

## Errores comunes

- **Medir las piezas en orden numérico.** Los operadores saben entonces qué pieza sigue y cuánto midió la vez anterior.
- **Usar solo al mejor operador.** El estudio debe reflejar a todos los que usan el instrumento en producción.
- **Limpiar o volver a calibrar con el patrón entre ensayos** si eso no se hace en el uso normal. Esconde fuentes reales de variación.
- **Anotar resultados en hojas sueltas y capturarlos después.** Cada copia agrega errores. Captura los resultados directamente en la hoja de trabajo.

## Preguntas frecuentes

### ¿Por qué aleatorizar dentro de cada operador y no entre todas las corridas?

Un orden totalmente aleatorio haría que los operadores se turnaran en casi cada corrida, lo que es lento y agrega manipulación. Aleatorizar el orden de las piezas dentro de cada operador y ensayo da la mayor parte del beneficio: ningún operador puede predecir qué pieza sigue.

### ¿Pueden los operadores medir en días distintos?

Sí, y repartir los ensayos en el tiempo puede ser realista. Registra la fecha, porque un efecto del día aparecerá como parte de la reproducibilidad o de la repetibilidad según cómo se hayan acomodado las corridas.

### ¿Qué hago si una pieza se rompe durante el estudio?

Reemplázala por una pieza parecida para todos los operadores y ensayos, o quítala por completo del análisis. Una pieza medida solo por algunos operadores desbalancea el diseño cruzado.
