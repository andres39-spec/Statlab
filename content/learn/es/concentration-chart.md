---
title: Gráfica de concentración: dónde aparecen los defectos en la pieza
description: Cómo hacer un mapa de ubicación de defectos, probar con chi-cuadrada si los defectos se agrupan y usar el patrón para hallar la causa.
slug: grafica-de-concentracion
category: dominant-cause
tools: stat.dominant-cause.concentration
related: multi-vari-chart, pareto-chart, dominant-cause-search-explained, chi-square-goodness-of-fit-test, wafer-plot, components-search
updated: 2026-12-24
---

Una **gráfica de concentración** registra dónde se encuentra cada defecto sobre un dibujo o una foto de la pieza. Después de algunas decenas de piezas, las marcas se reparten de forma pareja o se amontonan en una zona. Un agrupamiento apunta a lo que toca, calienta, sujeta o esfuerza la pieza en ese lugar, y muchas veces eso basta para nombrar la causa. También se le llama hoja de verificación de ubicación de defectos o mapa de defectos, y es una de las herramientas para generar pistas en una [búsqueda de causa dominante](learn:dominant-cause-search-explained).

## En palabras sencillas

Marca cada defecto en un dibujo de la pieza, una pieza tras otra. Después de unas cuantas decenas de piezas, las marcas o se reparten parejo o se amontonan en un lugar. Un montón apunta a lo que toca, calienta, sujeta o presiona la pieza justo ahí, y eso a menudo basta para nombrar la causa. Ese dibujo con sus marcas es una gráfica de concentración.

## Cuándo usarla

- El defecto es visible y tiene una ubicación: rayones, golpes, inclusiones en la pintura, porosidad, huecos, puentes de soldadura, fugas.
- Un [diagrama de Pareto](learn:pareto-chart) ya eligió el tipo de defecto, y ahora necesitas saber en qué parte de la pieza ocurre.
- Sospechas que la causa es un dispositivo, una herramienta, un transportador o un paso de manejo, cada uno de los cuales toca la pieza en un lugar específico.
- Quieres un estudio rápido y barato que los inspectores puedan hacer en la línea con un dibujo impreso y una pluma.

## Cómo funciona

1. **Dibuja la pieza.** Usa un contorno simple, con todas las vistas donde puedan aparecer defectos. Divídela en zonas de igual área si piensas contar; una cuadrícula funciona para piezas planas.
2. **Marca cada defecto** donde se encuentra, con un símbolo por tipo de defecto si hay varios. Anota el número de pieza, la hora, la cavidad o el dispositivo, para poder separar la gráfica después.
3. **Junta suficientes piezas** para ver un patrón: muchas veces de 20 a 50 piezas, o unos 100 defectos.
4. **Cuenta por zona y compara con una distribución pareja.** Si las zonas tienen la misma área y los defectos caen al azar, cada zona debería recibir más o menos la misma cantidad. Una prueba de bondad de ajuste de chi-cuadrada revisa si las diferencias son mayores que las del azar:

```formula
χ² = Σ (observado − esperado)² / esperado,  con (número de zonas − 1) grados de libertad
```

Si las zonas tienen áreas distintas, haz cada conteo esperado proporcional a su área.

5. **Lee el patrón contra el proceso.** Pregunta qué toca o actúa sobre la pieza en el punto caliente, y cuándo.

## Cómo hacerlo en StatLab

StatLab no toma una imagen de la pieza para marcarla: dibuja y marca la pieza en papel o en pantalla como siempre, y luego escribe lo que dicen las marcas, ya sea la zona de cada defecto o su posición.

1. **Por zona:** una columna que nombre la zona de cada defecto, una fila por defecto, o cada zona una vez con una columna de su conteo; y, si las zonas son de distinto tamaño, una columna con el área de cada zona. **Por posición:** una columna con la x de cada defecto y otra con su y, medidas desde una esquina de la pieza, con una columna de conteos opcional.
2. Elige **Estadísticas › Herramientas de causa dominante › Gráfica de concentración…**, escoge **Por zona** o **Por posición en una cuadrícula**, y las columnas. Para una cuadrícula, da sus columnas y filas (contadas desde la izquierda y desde abajo) y, si las posiciones no llegan a los bordes de la pieza, la extensión de la pieza; los defectos fuera de ella se cuentan aparte.
3. Presiona **Aceptar**. StatLab cuenta los defectos de cada zona o celda, da la parte del área de cada una, su conteo esperado, su densidad (observados entre esperados) y su desviación estandarizada, dibuja los conteos como barras por zona o como un mapa de calor sobre la cuadrícula, nombra los lugares más densos y prueba una distribución pareja por área con la prueba chi-cuadrada. Cuando algunos lugares esperan menos de 5 defectos también da el valor p exacto, contando cada forma en que pueden caer los defectos, o, cuando son demasiadas formas, uno simulado con la **Semilla** y las **Simulaciones** dadas.

## Ejemplo

Una planta de muebles metálicos aplica pintura en polvo a puertas de gabinete. La inspección final encuentra demasiadas inclusiones de suciedad, pequeñas partículas atrapadas en el recubrimiento. El equipo imprime una vista frontal de la puerta dividida en una cuadrícula de 3 filas y 4 columnas del mismo tamaño, y un inspector marca cada inclusión en 40 puertas consecutivas. Los conteos por zona:

| | Columna 1 | Columna 2 | Columna 3 | Columna 4 | Total por fila |
| --- | --- | --- | --- | --- | --- |
| Fila superior | 8 | 29 | 33 | 7 | 77 |
| Fila media | 5 | 9 | 11 | 4 | 29 |
| Fila inferior | 3 | 4 | 5 | 2 | 14 |

```chart
{"type": "bar", "title": "Inclusiones de suciedad por zona en 40 puertas de gabinete", "categories": ["Superior 1", "Superior 2", "Superior 3", "Superior 4", "Media 1", "Media 2", "Media 3", "Media 4", "Inferior 1", "Inferior 2", "Inferior 3", "Inferior 4"], "values": [8, 29, 33, 7, 5, 9, 11, 4, 3, 4, 5, 2], "yLabel": "Inclusiones"}
```

Hay 120 inclusiones en 12 zonas de igual área, así que una distribución pareja pondría 10 en cada zona. El estadístico chi-cuadrada es 114.0 con 11 grados de libertad. El valor crítico al 5% es 19.68, y el valor p queda muy por debajo de 0.001. En StatLab, las zonas en una columna y sus conteos en otra dan el mismo 114.0 con 11 grados de libertad; cada conteo esperado es 10, así que no hace falta el conteo exacto, y las zonas más densas, Superior 3 y Superior 2, tienen el 51.67% de las inclusiones en el 16.67% de la puerta.

## Cómo interpretar los resultados

### En palabras sencillas

Las motas están lejos de repartirse parejo: las dos zonas de arriba al centro tienen 62 de las 120, cerca de la mitad, en una sexta parte de la puerta. Motas que cayeran al azar casi nunca se amontonarían así. Las puertas cuelgan de dos ganchos justo arriba de esas zonas, y la pintura se desprende de los ganchos y cae sobre la puerta de abajo. Limpiar los ganchos y marcar las siguientes 40 puertas mostrará si el montón desaparece.

### Los detalles

- **Los defectos no son aleatorios.** Una chi-cuadrada de 114 contra un valor crítico de cerca de 20 no deja duda.
- **El agrupamiento tiene forma.** Las dos zonas superiores del centro concentran 62 de las 120 inclusiones (52%) en una sexta parte del área. Los conteos bajan hacia la parte inferior de la puerta y hacia los lados.
- **Relaciona la forma con el proceso.** Las puertas cuelgan en un transportador de dos ganchos que quedan arriba de las columnas 2 y 3. La pintura se acumula en los ganchos después de muchos pasos por el horno, luego se desprende y cae sobre la puerta justo debajo. El agrupamiento queda exactamente bajo los ganchos.
- **Confirma con una revisión de antes y después.** El equipo limpia los ganchos y agrega un programa de limpieza. Una nueva gráfica de concentración en las siguientes 40 puertas debería mostrar menos inclusiones y ningún agrupamiento bajo los ganchos. Si el agrupamiento sigue, los ganchos no eran la causa.
- **La gráfica no se queda en "arriba al centro".** Convirtió una queja vaga, "suciedad en la pintura", en un sospechoso específico que se puede revisar en un día.

## Errores comunes

- **Registrar solo un conteo por pieza.** Un conteo sin ubicaciones tira la pista. El punto de la gráfica es la posición.
- **Zonas desiguales.** Comparar conteos entre zonas de áreas distintas hace que las zonas grandes se vean peor. Usa zonas iguales o pondera los conteos esperados por área.
- **Mezclar tipos de defecto.** Los rayones y las inclusiones pueden tener causas y patrones distintos. Usa un símbolo diferente para cada uno, o una gráfica separada.
- **Muy pocas piezas.** Con 10 defectos, un agrupamiento puede aparecer por azar. Junta lo suficiente para que la prueba tenga sentido; una guía común para la prueba de chi-cuadrada es un conteo esperado de al menos 5 por zona.
- **Ignorar el tiempo y la posición en el proceso.** Anota el dispositivo, la cavidad, el portapiezas o la hora de cada pieza. Un agrupamiento que aparece solo en un portapiezas o en una cavidad es una pista todavía más fuerte.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de concentración y un diagrama de Pareto?

Un [diagrama de Pareto](learn:pareto-chart) ordena los tipos de defecto por cantidad. Una gráfica de concentración muestra dónde aparece un tipo de defecto en la pieza. Usa el diagrama de Pareto para elegir el defecto y luego la gráfica de concentración para ubicarlo.

### ¿Es lo mismo que un "diagrama de sarampión"?

Sí, los dos nombres se usan para la misma idea: marcar la ubicación de los defectos en una imagen de la pieza. Algunas plantas la llaman hoja de verificación de ubicación de defectos o mapa de defectos. La [gráfica de oblea](learn:wafer-plot) es una versión especializada para obleas de semiconductores.

### ¿Cuántas piezas necesito?

Las suficientes para ver un patrón y para que la prueba tenga sentido: muchas veces de 20 a 50 piezas, o las necesarias para un conteo esperado de al menos 5 defectos por zona. Si necesitas más zonas para ver el detalle, necesitas más piezas.

### ¿Y si los defectos están repartidos de forma pareja?

También es una pista. Una distribución pareja aleja la sospecha de lo que toca la pieza en un solo lugar y la dirige a causas que actúan sobre toda la superficie, como el material del recubrimiento, el ambiente o los ajustes generales del proceso. Revisa después el tiempo y otras familias, por ejemplo con una [gráfica multi-vari](learn:multi-vari-chart).
