---
title: Búsqueda de causa dominante: la variable detrás de un problema
description: Qué es la búsqueda de causa dominante, por qué una causa suele dominar, las herramientas en orden de las pistas al control y un ejemplo con una bomba ruidosa.
slug: busqueda-de-causa-dominante
category: dominant-cause
tools:
related: components-search, multi-vari-chart, variables-search, b-vs-c-test, root-cause-analysis-tools, dmaic-explained
updated: 2026-12-23
---

La **búsqueda de causa dominante** es una estrategia para resolver problemas crónicos de calidad encontrando la variable, o las pocas variables, que causan la mayor parte de la variación de una salida. En lugar de hacer una lluvia de ideas con una lista larga de causas posibles y probarlas una por una, dejas que las piezas marquen el camino: comparas las mejores unidades con las peores, divides la variación en familias y eliminas grupos completos de sospechosos en cada paso hasta que solo queda la causa dominante. Luego la confirmas, le fijas una tolerancia realista y la aseguras. El enfoque se expone en *World Class Quality* de Keki y Adi Bhote (2.ª ed., 2000), y Stefan Steiner y Jock MacKay desarrollan un método muy parecido en *Statistical Engineering* (2005).

## En palabras sencillas

Cuando un problema lleva años, casi siempre lo impulsa una causa mucho mayor que las demás. La búsqueda de la causa dominante la encuentra como un detective que va descartando sospechosos: en lugar de hacer una lluvia de ideas con todas las causas posibles, compara las mejores piezas con las peores y deja que ellas señalen el camino. Cada paso descarta grupos enteros de sospechosos a la vez, como todo lo que cambia de pieza a pieza o todo lo que cambia de hora en hora, hasta que solo queda la causa principal. Luego la confirmas, fijas qué tan ajustada hay que mantenerla y la mantienes ahí.

## Por qué una causa suele dominar

Las causas independientes de variación se suman a través de sus varianzas, no de sus desviaciones estándar. Ese hecho simple hace que la causa más grande sea mucho más importante de lo que parece.

Supón que el diámetro de un barreno tiene una desviación estándar de 9.5 µm, formada por cuatro causas independientes:

| Causa | Su desviación estándar | Parte de la varianza | DE total si se elimina esta causa | Reducción |
| --- | --- | --- | --- | --- |
| Causa mayor | 8.0 µm | 71% | 5.1 µm | 46% |
| Segunda causa | 4.0 µm | 18% | 8.6 µm | 9% |
| Tercera causa | 2.5 µm | 7% | 9.2 µm | 3.5% |
| Todo lo demás | 2.0 µm | 4% | 9.3 µm | 2% |

El total es √(8² + 4² + 2.5² + 2²) = 9.5 µm. Eliminar la causa mayor casi reduce la variación a la mitad. Eliminar la segunda causa, que mide la mitad, la reduce solo 9%. Trabajar en la tercera causa o en "todo lo demás" apenas se nota. Es el principio de Pareto aplicado a las causas de variación: en la mayoría de los procesos una causa domina, una segunda importa un poco y el resto es ruido. Encontrar la dominante vale casi todo el esfuerzo.

## Los principios detrás de la búsqueda

- **Haz hablar a las piezas.** Las piezas ya contienen la respuesta. Medirlas y compararlas es más rápido y confiable que adivinar causas en una junta.
- **Compara extremos.** Las mejores y las peores unidades difieren en lo más que puede producir la causa dominante. Compararlas da la señal más fuerte con la menor cantidad de unidades.
- **Elimina por familias.** La variación dentro de una unidad, entre unidades consecutivas y a lo largo del tiempo viene de distintos tipos de causas. Mostrar que una familia es pequeña descarta de una vez todas las causas que contiene.
- **Revisa primero la medición.** Si el instrumento no distingue lo bueno de lo malo, todas las comparaciones posteriores son ruido.
- **Confirma antes de actuar.** Una pista es una asociación. La causa solo se demuestra cuando encenderla y apagarla enciende y apaga el problema.

## La ruta, paso a paso

1. **Define la salida.** Elige una salida medible con una escala, no un conteo de pasa/no pasa, y plantea el problema en números: qué tan grande, con qué frecuencia, desde cuándo, cuánto cuesta.
2. **Revisa la medición.** Una [gráfica de concordancia de mediciones](learn:measurement-agreement-plot) muestra en pocos minutos si el instrumento puede distinguir las piezas. Para un estudio más completo, usa un [estudio R&R](learn:gage-rr-crossed).
3. **Encuentra pistas.** Estas herramientas observan el proceso sin cambiarlo:
   - Una [gráfica multi-vari](learn:multi-vari-chart) divide la variación en familias: dentro de la unidad, de unidad a unidad y de tiempo a tiempo.
   - Una [gráfica de concentración](learn:concentration-chart) ubica dónde aparecen los defectos en la pieza.
   - La [búsqueda de componentes](learn:components-search) intercambia piezas entre un ensamble bueno y uno malo hasta que el problema se mueve.
   - Las [comparaciones pareadas](learn:paired-comparisons) miden muchas características en unidades buenas y malas emparejadas.
   - La [búsqueda de producto/proceso](learn:product-process-search) compara los registros de proceso de unidades buenas y malas.
   - La [prueba de conteo de extremos de Tukey](learn:tukey-end-count-test) califica cada comparación rápido y sin supuestos.
4. **Converge con experimentos.** Cuando las pistas dejan varios sospechosos, pruébalos a propósito. La [búsqueda de variables](learn:variables-search) maneja de 5 a 20 sospechosos en pocas corridas; con 2 a 4, un [diseño factorial](learn:factorial-design) completo también muestra cómo interactúan.
5. **Confirma la causa y la solución.** Una [prueba B vs C](learn:b-vs-c-test) compara el proceso mejor con el actual, con apenas 3 unidades de cada uno.
6. **Fija tolerancias realistas.** El [paralelogramo de tolerancia realista](learn:realistic-tolerance-parallelogram) convierte la especificación de la salida en una tolerancia de trabajo para la causa.
7. **Asegura el resultado.** Define quién ajusta la variable clave, cómo, dónde y cuándo (un plan de "control positivo"), certifica que el proceso cumple esas condiciones antes de producir y vigila la causa con [precontrol](learn:pre-control) o con una gráfica de control como la [gráfica I-MR](learn:i-mr-chart).

No todo proyecto necesita todos los pasos. Una pista clara en el paso 3 puede llevar directo a la confirmación.

## Un ejemplo resuelto: una bomba ruidosa

Una planta fabrica bombas de circulación pequeñas. Cerca del 4% no pasa la prueba de ruido al final de la línea, y años de cambios en motores y carcasas no han ayudado.

**Definir y medir.** El equipo usa el nivel sonoro en dB(A) del banco de pruebas, no el resultado de pasa/no pasa. Veinte bombas se prueban dos veces; la gráfica de concordancia de mediciones da una razón de largo a ancho de 9, así que el banco es suficientemente bueno.

**Familias.** Un estudio multi-vari toma 5 bombas consecutivas cada dos horas durante tres días. La dispersión entre bombas consecutivas es de unos 8 dB, mientras que los promedios de hora a hora y de día a día se mueven alrededor de 1 dB. La causa está en las unidades, no en la hora del día ni en el turno. La temperatura, los operadores y los lotes de material, todos ligados al tiempo, quedan descartados de una vez.

**Búsqueda de componentes.** La bomba más silenciosa de un día marca 38 dB(A) y la más ruidosa 49 dB(A). Después de desarmarlas y rearmarlas dos veces, la diferencia se mantiene. Intercambiar el motor, la carcasa y el sello de la flecha no cambia nada. Intercambiar el impulsor invierte por completo las dos bombas: la ruidosa se vuelve silenciosa y la silenciosa ruidosa.

**Comparaciones pareadas.** El equipo mide seis impulsores de bombas silenciosas y seis de bombas ruidosas. El descentramiento del barreno da un conteo de extremos de 10, que tiene una probabilidad exacta de 0.004 para 6 y 6 unidades. El balanceo da 6 (probabilidad 0.069) y el espesor de los álabes da 0. El principal sospechoso es el descentramiento del barreno del impulsor.

**Causa raíz y confirmación.** El barreno se escaria en un dispositivo cuyo perno localizador resulta estar gastado. Después de cambiar el perno, el equipo arma 3 bombas con impulsores nuevos (B) y 3 con los actuales (C), en orden aleatorio. Las tres bombas B son más silenciosas que las tres C, un resultado con una probabilidad de 1 en 20 de ocurrir por suerte.

**Tolerancia y control.** Una gráfica de dispersión del ruido contra el descentramiento en 25 impulsores, con un paralelogramo de tolerancia realista, muestra que el descentramiento debe quedar por debajo de 0.03 mm para mantener el ruido dentro del límite. La estación de escariado recibe precontrol sobre el descentramiento, y el perno del dispositivo entra a una inspección semanal.

En esta historia nadie hizo una lluvia de ideas con cincuenta causas. Cada paso eliminó a la mayoría de los sospechosos restantes, y toda la búsqueda tomó unas cuantas decenas de mediciones.

## Dónde encaja y sus límites

La búsqueda de causa dominante encaja dentro de un proyecto DMAIC como el centro de la fase de Análisis (consulta [DMAIC explicado](learn:dmaic-explained)), y complementa las [herramientas de análisis de causa raíz](learn:root-cause-analysis-tools) más generales. Comparada con empezar por un [diagrama de causa y efecto](learn:cause-and-effect-diagram) y un [experimento diseñado](learn:doe-explained) grande, suele necesitar menos unidades y menos tiempo, e involucra a la gente que conoce las piezas.

También tiene límites:

- **Supone que existe una causa dominante.** Cuando muchas causas pequeñas se suman, las comparaciones muestran efectos parciales por todos lados. Los experimentos clásicos y la regresión manejan mejor ese caso.
- **Necesita unidades buenas y malas.** Para un diseño nuevo sin producción todavía, usa experimentos diseñados.
- **Las muestras pequeñas tienen dos caras.** Comparar extremos da señales fuertes, pero reglas prácticas como las razones de decisión son aproximadas. Usa probabilidades exactas cuando puedas, y confirma siempre.
- **Las herramientas de pistas encuentran asociaciones.** Solo un experimento o una prueba B vs C demuestra causa y efecto.

## En el espacio de trabajo del proyecto

Elige **Proyecto › Nuevo espacio de trabajo…** y la ruta **Búsqueda de la causa dominante** para llevar la búsqueda en StatLab. Sus seis fases siguen la ruta descrita arriba: definir la salida del problema (el [acta](learn:project-charter), el [plan del proyecto](learn:project-plan-gantt) y un histograma de la salida); revisar la medición (un [plan de recolección de datos](learn:data-collection-plan), la gráfica de concordancia de mediciones o un estudio del sistema de medición); converger hacia la causa (una gráfica multi-vari y las herramientas de búsqueda, búsqueda por componentes, comparaciones pareadas, búsqueda de producto y proceso y búsqueda de variables, con una [espina de pescado](learn:cause-and-effect-diagram) y [5 porqués](learn:five-whys) para las pistas); confirmar (un plan piloto con B contra C o la prueba de conteo de extremos); fijar tolerancias realistas (el paralelogramo de tolerancias y una gráfica de línea ajustada); y asegurar el cambio (el plan de control, el trabajo estandarizado, el Pre-Control, la entrega y las lecciones aprendidas). Las herramientas de búsqueda llegan a StatLab en una fase posterior de su plan; la lista de verificación y la revisión de cada fase ya registran las decisiones. **Proyecto › Reporte storyboard…** guarda toda la búsqueda, pista por pista, para el siguiente equipo.

## Preguntas frecuentes

### ¿Qué es una causa dominante?

Una causa que por sí sola explica una gran parte de la variación de una salida, muchas veces más de la mitad de la varianza. Eliminarla o controlarla hace una diferencia visible, a diferencia de las muchas causas pequeñas que forman el resto.

### ¿La búsqueda de causa dominante es lo mismo que Seis Sigma?

No, pero funcionan juntas. [Seis Sigma](learn:six-sigma-explained) es un programa y una estructura de proyecto (DMAIC) que usa muchas herramientas. La búsqueda de causa dominante es una estrategia específica para la fase de Análisis, construida alrededor de comparar extremos y eliminar familias de variación.

### ¿Y si no hay una sola causa dominante?

Entonces las herramientas de pistas muestran varios efectos parciales y ninguna inversión completa. Usa las pistas para elegir unos cuantos sospechosos y estúdialos juntos en un [diseño factorial](learn:factorial-design), o modela la salida con regresión.

### ¿Por qué comparar las mejores y las peores unidades en lugar de unidades al azar?

Porque la diferencia entre los extremos es el efecto más grande que produce la causa dominante. Las unidades al azar difieren sobre todo en cantidades pequeñas, así que encontrar la causa entre ellas requiere muestras mucho más grandes.

### ¿Necesito software estadístico para esto?

La mayoría de los pasos se pueden hacer a mano: el conteo de extremos, el orden de la prueba B vs C y los límites de decisión son aritmética sencilla. El software ayuda con las gráficas, las probabilidades exactas y para mantener cada estudio junto con sus datos.
