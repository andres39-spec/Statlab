---
title: Búsqueda de producto/proceso: compara registros de buenas y malas
description: Cómo hallar el parámetro de proceso detrás de un defecto comparando registros de unidades buenas y malas con el conteo de extremos de Tukey. Ejemplo de moldeo.
slug: busqueda-de-producto-proceso
category: dominant-cause
tools: stat.dominant-cause.product-process-search
related: paired-comparisons, tukey-end-count-test, variables-search, dominant-cause-search-explained, b-vs-c-test
updated: 2026-12-24
---

La **búsqueda de producto/proceso** busca el parámetro de proceso que separa a las unidades buenas de las malas. En lugar de medir las unidades, como hacen las [comparaciones pareadas](learn:paired-comparisons), compara las condiciones en que se fabricó cada unidad: temperaturas, presiones, tiempos, velocidades, qué herramienta o qué lote se usó. Cada parámetro se ordena entre las unidades buenas y malas con el conteo de extremos de Tukey, y los parámetros con conteos altos se vuelven los sospechosos. El método es una de las herramientas de *World Class Quality* de Keki y Adi Bhote (2.ª ed., 2000); este artículo lo describe con sus propias palabras.

## En palabras sencillas

Cuando unas unidades salen buenas y otras malas de la misma línea, la diferencia puede estar en cómo se hizo cada una y no en la unidad misma. La búsqueda de producto y proceso compara los registros de máquina de unidades buenas y malas, como temperaturas, presiones y tiempos, y busca el ajuste donde las buenas y las malas casi no se traslapan. Es como revisar la bitácora del horno de una panadería para ver qué fue distinto los días en que el pan salió mal.

## Cuándo usarla

- El defecto depende de cómo se procesó la unidad, y el proceso tiene muchos parámetros que se mueven dentro de sus ventanas.
- El proceso registra parámetros por unidad o por ciclo (moldeo, soldadura, tratamiento térmico, curado, dosificado), o puedes agregar una bitácora.
- Las unidades se pueden rastrear desde su resultado de prueba final hasta el momento en que se fabricaron.
- Una [gráfica multi-vari](learn:multi-vari-chart) muestra variación de unidad a unidad, y las unidades no se pueden desarmar para una [búsqueda de componentes](learn:components-search).

## Cómo funciona

1. **Define bueno y malo por la salida.** Usa una medición o un resultado de prueba claro, para que cada unidad caiga de un lado.
2. **Enlista los parámetros del proceso** que podrían afectar la salida. Incluye los que nadie controla de cerca, como el colchón, la humedad ambiente o el tiempo desde el arranque.
3. **Registra los parámetros de cada unidad mientras se fabrica.** Muchas máquinas ya los guardan por ciclo. Si no, arma una bitácora ligada a los números de serie.
4. **Elige unidades buenas y malas una vez que conoces los resultados.** Ocho de cada una es una elección común. Tómalas del mismo periodo para que los cambios lentos afecten a ambos grupos.
5. **Calcula el conteo de extremos de cada parámetro.** Ordena los valores del parámetro de todas las unidades. Si el valor más alto viene de un grupo y el más bajo del otro, cuenta desde arriba los valores del grupo alto que superan a todos los del otro grupo, y desde abajo los valores del grupo bajo que quedan por debajo de todos los del otro grupo. Los empates entre grupos en la frontera cuentan como medio.
6. **Juzga cada conteo.** Con 8 unidades buenas y 8 malas, la probabilidad exacta de un conteo de al menos 7 es 0.039, de al menos 8 es 0.020, de al menos 10 es 0.005 y de al menos 12 es 0.001, si el parámetro no tiene relación con el resultado. Los valores críticos aproximados de Tukey son 7 para 5%, 10 para 1% y 13 para 0.1% (consulta la [prueba de conteo de extremos de Tukey](learn:tukey-end-count-test)).
7. **Confirma.** Un conteo alto es una asociación. Cambia el parámetro a propósito y comprueba que la salida lo sigue.

## Cómo hacerlo en StatLab

1. Pon una fila por unidad: una columna por cada parámetro del proceso registrado al hacerla y una columna que diga si la unidad salió buena o mala.
2. Elige **Estadísticas › Herramientas de causa dominante › Búsqueda de producto/proceso…**, elige los parámetros, la columna de bueno/malo y escribe el valor que significa bueno.
3. StatLab calcula el conteo de extremos de cada parámetro entre unidades buenas y malas con su probabilidad exacta, ordena los parámetros, el conteo mayor primero, y da para cada uno las medianas de las unidades buenas y de las malas, qué grupo va más alto y la confianza de Bhote (6 para 90%, 7 para 95%, 10 para 99%, 13 para 99.9%).
4. Las gráficas en orden de rango de los primeros parámetros muestran dónde se separan las unidades buenas de las malas.

## Ejemplo

Un moldeador por inyección fabrica una carcasa de pared gruesa que a veces muestra rechupes. La máquina registra cada inyección. El equipo elige 8 inyecciones que dieron carcasas buenas y 8 que dieron carcasas con rechupes, todas de los mismos dos turnos, y extrae cinco parámetros registrados de cada una. Dos de ellos:

| Buenas: pico de presión de sostenimiento (bar) | Con rechupe: pico de presión de sostenimiento (bar) | Buenas: colchón (mm) | Con rechupe: colchón (mm) |
| --- | --- | --- | --- |
| 612 | 588 | 4.1 | 3.2 |
| 605 | 596 | 3.8 | 3.5 |
| 618 | 579 | 4.4 | 2.9 |
| 609 | 601 | 3.9 | 3.95 |
| 615 | 592 | 4.2 | 3.4 |
| 603 | 585 | 3.6 | 3.0 |
| 611 | 606 | 4.0 | 3.85 |
| 607 | 604 | 4.3 | 4.15 |

Los conteos de extremos de los cinco parámetros:

| Parámetro | Mediana, buenas | Mediana, con rechupe | Conteo de extremos | Probabilidad por azar |
| --- | --- | --- | --- | --- |
| Pico de presión de sostenimiento (bar) | 610 | 594 | 12 | 0.001 |
| Colchón (mm) | 4.05 | 3.45 | 8 | 0.020 |
| Temperatura del molde (°C) | 59.5 | 60.5 | 3.5 | no significativo |
| Temperatura de la masa fundida (°C) | 240.5 | 240.5 | 0 | no significativo |
| Tiempo de enfriamiento (s) | 18.0 | 18.05 | 0 | no significativo |

La presión de sostenimiento, paso a paso: las inyecciones buenas tienen el valor más alto (618) y las de rechupe el más bajo (579). Seis inyecciones buenas quedan arriba de la inyección con rechupe más alta (606): 607, 609, 611, 612, 615 y 618. Seis inyecciones con rechupe quedan abajo de la inyección buena más baja (603): 579, 585, 588, 592, 596 y 601. El conteo de extremos es 6 + 6 = 12.

La temperatura del molde muestra la regla de empates: una inyección con rechupe (62 °C) es igual a la inyección buena más alta, así que cuenta como medio, y el conteo es 2.5 desde arriba más 1 desde abajo.

```chart
{"type": "boxplot", "title": "Pico de presión de sostenimiento de inyecciones con y sin rechupe", "groups": [{"name": "Buenas", "values": [612, 605, 618, 609, 615, 603, 611, 607]}, {"name": "Con rechupe", "values": [588, 596, 579, 601, 592, 585, 606, 604]}], "yLabel": "Pico de presión de sostenimiento (bar)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La presión pico de sostenimiento separa limpiamente las inyecciones: todas las buenas menos dos alcanzaron un pico más alto que todas las de rechupes menos dos, una separación que el azar da solo cerca de una vez en 1,000. El colchón, el material que queda frente al husillo, apunta en el mismo sentido, menos en las inyecciones malas. Las temperaturas y el tiempo de enfriamiento quedan descartados. Como nadie cambió el ajuste de presión, una sola causa explica ambas pistas: material que se regresa por un anillo de retención gastado en el husillo, y el equipo de mantenimiento encontró justo eso. Confirma la reparación con piezas nuevas contra las actuales, y luego vigila la presión pico como aviso temprano.

### Los detalles

- **La presión de sostenimiento es la señal más fuerte.** Un conteo de 12 con 8 y 8 unidades ocurre por azar cerca de una vez en 1,000. Las inyecciones con rechupe alcanzaron un pico de presión de sostenimiento más bajo.
- **El colchón apunta en la misma dirección.** Las inyecciones con rechupe también terminaron con menos material frente al husillo (conteo 8, probabilidad 0.020).
- **Busca una sola causa detrás de ambos.** El punto de ajuste de la presión de sostenimiento no cambió. Un pico de presión menor junto con un colchón más pequeño es lo que ocurre cuando el material fundido se regresa por el anillo de retención del husillo durante el sostenimiento, así que la cavidad recibe menos compactación. El equipo de mantenimiento saca el husillo y encuentra un anillo de retención gastado.
- **Las temperaturas y el tiempo de enfriamiento quedan descartados.** Sus conteos son bajos, así que cambiarlos difícilmente ayudará.
- **Confirma la solución.** Después de reemplazar el anillo, compara carcasas nuevas con las actuales en una [prueba B vs C](learn:b-vs-c-test). Luego vigila el pico de presión de sostenimiento o el colchón, que ahora se sabe que avisan del problema.

## Errores comunes

- **Comparar grupos de periodos distintos.** Si las unidades buenas son de otra semana, cualquier deriva lenta parece una causa. Toma los dos grupos de la misma ventana de tiempo.
- **Confiar en los puntos de ajuste.** Los puntos de ajuste rara vez difieren entre unidades buenas y malas. Registra los valores reales: presiones, temperaturas y tiempos medidos.
- **Tratar parámetros correlacionados como causas separadas.** Aquí, la presión y el colchón reflejan los dos el anillo de retención. Pregunta qué mecanismo físico podría mover varios parámetros juntos.
- **Muy pocas unidades.** Con 4 buenas y 4 malas, incluso una separación completa tiene una probabilidad de cerca de 0.03. Usa al menos de 6 a 8 de cada una.
- **Quedarse en la asociación.** Los datos muestran qué difiere, no por qué. Confírmalo cambiando el parámetro o corrigiendo el mecanismo sospechoso.

## Preguntas frecuentes

### ¿Qué diferencia hay entre la búsqueda de producto/proceso y las comparaciones pareadas?

Las [comparaciones pareadas](learn:paired-comparisons) miden características de las propias unidades, como dimensiones o dureza. La búsqueda de producto/proceso compara las condiciones del proceso registradas mientras se fabricaban las unidades. Las dos ordenan cada variable con el mismo conteo de extremos.

### ¿Por qué usar el conteo de extremos en lugar de una prueba t?

El conteo de extremos no supone ninguna distribución, se calcula rápido a mano y busca directamente la separación en los extremos, que es lo que produce una causa dominante. Una [prueba de Mann-Whitney](learn:mann-whitney-test) es una buena alternativa cuando quieres un valor p de una prueba estándar.

### ¿Y si ningún parámetro tiene un conteo alto?

La causa puede ser un parámetro que no registraste, o algo del material o de las propias unidades. Agrega parámetros a la bitácora, o cambia a [comparaciones pareadas](learn:paired-comparisons) sobre las unidades.

### ¿Puedo usar más de 8 unidades por grupo?

Sí. Más unidades hacen la prueba más sensible. Usa las probabilidades exactas para tus tamaños de muestra, o los valores críticos de Tukey cuando los dos grupos tengan tamaños parecidos.
