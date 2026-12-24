---
title: AMEF (FMEA) explicado: diseño, proceso y prioridad de acción
description: Qué es el AMEF, en qué difieren el de diseño y el de proceso, los siete pasos AIAG-VDA, la severidad, ocurrencia y detección, y por qué la AP reemplazó al NPR.
slug: amef-fmea
category: improvement
tools: project.risk.dfmea, project.risk.pfmea
related: control-plan, root-cause-analysis-tools, 8d-problem-solving, dmaic-explained, cause-and-effect-diagram
updated: 2026-12-23
---

**El AMEF (análisis de modo y efecto de falla, FMEA por sus siglas en inglés) es un método estructurado y en equipo para encontrar las formas en que un diseño o un proceso puede fallar, juzgar qué tan grave y qué tan probable es cada falla, y actuar antes de que llegue al cliente.** Un AMEF de diseño (AMEFD o DFMEA) analiza un producto; un AMEF de proceso (AMEFP o PFMEA) analiza los pasos con que se fabrica. Cada falla se califica en severidad, ocurrencia y detección, en escalas del 1 al 10. En el manual AIAG-VDA de 2019, usado en gran parte de la industria automotriz, esas tres calificaciones llevan a una **prioridad de acción** (AP) Alta, Media o Baja, que reemplazó al antiguo número de prioridad de riesgo (NPR o RPN).

## En palabras sencillas

Un AMEF es la lista ordenada que hace un equipo de todo lo que podría salir mal en un producto o en un paso del proceso, escrita antes de que salga mal. Para cada forma en que podría fallar, el equipo pregunta qué tan grave sería el resultado para el cliente, qué tan seguido podría ocurrir la causa y qué tan probable es atrapar el problema antes de que la pieza salga. Luego actúa primero donde el daño sería mayor, como una familia que revisa el gas y las alarmas de humo antes de preocuparse por una puerta que rechina.

## De dónde viene el AMEF

El AMEF nació en procedimientos militares de Estados Unidos alrededor de 1950, pasó a la industria aeroespacial en los años sesenta y a la automotriz en los setenta. Durante décadas, las armadoras norteamericanas y las alemanas usaron manuales distintos. En 2019, el Automotive Industry Action Group (AIAG) y la Asociación Alemana de la Industria Automotriz (VDA) publicaron un manual conjunto con un método común de siete pasos, que es el que se describe aquí. Las ideas sirven en cualquier industria.

## AMEF de diseño y AMEF de proceso

| | AMEF de diseño (AMEFD) | AMEF de proceso (AMEFP) |
| --- | --- | --- |
| Qué analiza | Un sistema, subsistema o componente | El proceso de manufactura o de ensamble |
| Estructura | Sistema, luego subsistemas, luego componentes | Proceso, luego pasos del proceso, luego elementos de trabajo (personas, máquina, material, entorno) |
| Causas típicas | Material, tolerancia o geometría equivocados; un diseño que no cubre las cargas reales | Parámetro equivocado, herramienta gastada, pieza faltante, error del operador, contaminación |
| Controles de prevención | Reglas de diseño, diseños probados, simulaciones, normas | Dispositivos a prueba de error, mantenimiento, procedimientos de ajuste, capacitación |
| Controles de detección | Verificación del diseño: cálculos, pruebas, prototipos | Inspección, calibradores, sensores, [gráficas de control](learn:control-charts-explained) |
| Cuándo | Durante el diseño, antes de liberarlo | Durante la planeación del proceso, antes del herramental y el lanzamiento |

Los dos están vinculados. Las características que el AMEF de diseño marca como críticas se vuelven características especiales en el AMEF de proceso, y los controles del AMEF de proceso pasan al [plan de control](learn:control-plan). El manual también describe un tercer tipo, el AMEF complementario de monitoreo y respuesta del sistema (FMEA-MSR), para fallas que un sistema detecta y a las que reacciona mientras está en uso.

## Los siete pasos

El método AIAG-VDA divide el trabajo en siete pasos, agrupados en tres etapas.

**Análisis del sistema**

1. **Planeación y preparación.** Define el alcance y el plan del proyecto, muchas veces resumido en las cinco T en inglés: propósito (*inTent*), tiempos (*Timing*), equipo (*Team*), tareas (*Tasks*) y herramientas (*Tools*). Decide qué entra y qué no, y reúne insumos como AMEF anteriores, datos de campo y lecciones aprendidas.
2. **Análisis de la estructura.** Descompón el elemento en una estructura. En un AMEF de diseño: el sistema, el elemento en foco y sus componentes. En un AMEF de proceso: el elemento del proceso, cada paso del proceso y los elementos de trabajo de cada paso.
3. **Análisis de funciones.** Asigna funciones y requisitos a cada elemento. "Sujetar el rodamiento a la flecha con una fuerza axial de al menos 8 kN" es una función con un requisito; "sujetar el rodamiento" no lo es.

**Análisis de fallas y mitigación del riesgo**

4. **Análisis de fallas.** Construye cadenas de falla: un **modo de falla** (la función no cumplida) en el elemento en foco, su **efecto de falla** en el nivel superior o en el cliente, y su **causa de falla** en el nivel inferior.
5. **Análisis del riesgo.** Registra los **controles de prevención** actuales (que evitan que la causa ocurra) y los **controles de detección** (que encuentran la causa o el modo de falla antes de que el producto salga), luego califica severidad, ocurrencia y detección y determina la prioridad de acción.
6. **Optimización.** Elige acciones que reduzcan el riesgo, con un responsable y una fecha, y vuelve a calificar cuando las acciones estén hechas y comprobadas.

**Comunicación del riesgo**

7. **Documentación de resultados.** Reporta el alcance, los riesgos principales, las acciones tomadas y sus resultados, y comunícalos a la dirección, a los clientes y a los proveedores según haga falta.

## Severidad, ocurrencia y detección

Las tres se califican del 1 al 10, y 10 es lo peor.

- **Severidad (S)** califica el efecto de falla más grave. Las calificaciones más altas se reservan para efectos en la seguridad y el cumplimiento regulatorio; las intermedias cubren la pérdida o degradación de una función; las bajas cubren molestias y apariencia. La severidad solo baja con un cambio de diseño, porque describe la consecuencia, no la probabilidad.
- **Ocurrencia (O)** califica qué tan probable es que la causa ocurra, dados los controles de prevención existentes. Una mejor prevención baja la ocurrencia.
- **Detección (D)** califica qué tan bien los controles de detección encuentran la causa o el modo de falla antes de que el producto llegue al cliente. Un número bajo significa detección confiable, como una verificación automática al 100%; un número alto significa detección débil o inexistente.

Usa las tablas de calificación que tu organización o tu cliente hayan adoptado, y anota por qué se eligió cada calificación. Las calificaciones sin razones son difíciles de revisar después.

## Por qué la prioridad de acción reemplazó al NPR

El **número de prioridad de riesgo** es el producto de las tres calificaciones:

```formula
NPR = S × O × D
```

Es sencillo, pero tiene fallas bien conocidas:

- **Riesgos distintos reciben el mismo número.** Un NPR de 108 sale de 15 combinaciones diferentes, entre ellas S = 9, O = 4, D = 3 (una falla grave que ocurre de vez en cuando) y S = 3, O = 6, D = 6 (una molestia menor). El producto oculta cuál de las dos estás viendo.
- **La escala es dispareja.** De las 1,000 combinaciones posibles de calificaciones solo existen 120 valores distintos de NPR, y los huecos entre ellos son irregulares. Un NPR de 200 no es "el doble de riesgoso" que uno de 100.
- **Los umbrales dejan pasar fallas graves.** Una regla como "actuar si el NPR pasa de 100" divide las combinaciones casi exactamente a la mitad, y aun así el 27% de las combinaciones con severidad 9 o 10 quedan en 100 o menos.
- **Premia cambiar el número en lugar del riesgo.** Bajar la calificación de detección agregando inspección reduce el NPR tanto como eliminar la causa.

La **prioridad de acción (AP)** sustituye la multiplicación por una tabla de consulta. La tabla da el mayor peso a la severidad, luego a la ocurrencia y luego a la detección, y asigna cada combinación a uno de tres niveles:

| Prioridad | Qué le pide al equipo |
| --- | --- |
| Alta | Actuar para mejorar la prevención o la detección, o documentar por qué los controles actuales son adecuados |
| Media | Debería actuar, o documentar por qué los controles actuales son adecuados |
| Baja | Podría actuar |

Usa la tabla de prioridad de acción del manual o de los requisitos de tu cliente para calificar cada renglón. La idea central es que la severidad nunca se compensa con una buena detección, y que mejorar la prevención, que baja la ocurrencia, es preferible a agregar inspección.

## Ejemplo: prensar un rodamiento en una flecha

Un equipo construye el AMEF de proceso de la operación 40, que prensa un rodamiento en la flecha del ejemplo del [plan de control](learn:control-plan). Cuatro de sus cadenas de falla:

| Renglón | Modo de falla | Efecto | Causa | S | O | D | NPR |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | Rodamiento no asentado por completo | El rodamiento se mueve y el ensamble pierde su función principal en uso | Tope de la prensa desajustado | 8 | 4 | 3 | 96 |
| B | Rayón en la superficie visible de la flecha | El cliente ve una marca cosmética | Las piezas se tocan en el contenedor | 4 | 6 | 6 | 144 |
| C | Se prensa un rodamiento equivocado | Ensamble rechazado en la línea del cliente | Dos rodamientos parecidos guardados en la estación | 6 | 3 | 7 | 126 |
| D | Sin grasa en el asiento del rodamiento | Ruido y desgaste prematuro | Dosificador de grasa vacío | 7 | 3 | 5 | 105 |

```chart
{"type": "bar", "title": "NPR de las cuatro cadenas de falla de la operación 40", "categories": ["A: no asentado (S 8)", "B: rayón (S 4)", "C: rodamiento equivocado (S 6)", "D: sin grasa (S 7)"], "values": [96, 144, 126, 105], "yLabel": "NPR"}
```

Ordenados por NPR, el rayón cosmético queda primero y la pérdida de función queda al final. Un equipo que usara la regla "actuar si el NPR pasa de 100" trabajaría en B, C y D y dejaría A sin tocar. Razonar primero por severidad, que es la lógica de la prioridad de acción, pone primero el renglón A: tiene la severidad más alta y una causa que ocurre de vez en cuando. El rayón, con severidad 4, queda al final. De todos modos, el equipo califica cada renglón con la tabla de prioridad de acción que le exigen y anota el nivel junto a las calificaciones.

**Optimización del renglón A.** El equipo agrega un tope fijo con un sensor que confirma que la prensa llegó a él, e incluye el tope en el programa de mantenimiento preventivo. Esta acción de prevención baja la ocurrencia de 4 a 2. El monitoreo de fuerza y posición en cada ciclo de la prensa, con rechazo automático, baja la detección de 3 a 2. La severidad se queda en 8, porque el diseño y su consecuencia no cambiaron. El NPR bajaría de 96 a 8 × 2 × 2 = 32, pero el registro más útil es la acción misma, su responsable, su fecha y la evidencia de que funciona.

## Cómo hacerlo en StatLab

El espacio de trabajo del proyecto de StatLab tiene los dos tipos: **Proyecto › Riesgo y control › AMEF de diseño** y **Proyecto › Riesgo y control › AMEF de proceso**. Cada uno es una tabla con un renglón por cadena de falla: el paso (o, en un AMEF de diseño, el elemento y su función), el modo de falla, su efecto y severidad, su causa y ocurrencia, los controles de prevención y de detección y la calificación de detección, y las acciones con sus responsables y fechas. El recuadro de cada calificación dice, con palabras propias de StatLab, qué significa cada nivel de la escala de 1 a 10. StatLab calcula dos columnas por sí mismo:

- **NPR**, el producto S × O × D, para los equipos y clientes que todavía lo piden.
- **Prioridad de acción**, Alta, Media o Baja, con criterios propios de StatLab. Siguen la idea descrita arriba (la severidad pesa más, luego la ocurrencia y luego la detección, y una buena detección nunca compensa una causa severa y frecuente), pero están escritos para StatLab y **no** son la tabla del manual AIAG-VDA, que StatLab no reproduce. Un renglón es Alta cuando la severidad es 9 o 10 y la ocurrencia es 4 o más o la detección 7 o más; cuando la severidad es 7 u 8 y la ocurrencia es 6 o más, o 4 o más con detección de 7 o más; o cuando la severidad es 5 o más, la ocurrencia 8 o más y la detección 7 o más. Es Media cuando la severidad es 9 o 10 sin importar lo demás; cuando la severidad es 7 u 8 y la ocurrencia es 3 o más o la detección 5 o más; cuando la severidad es 4 o más y la ocurrencia es 6 o más, o 4 o más con detección de 6 o más; o cuando la severidad es 2 o más con ocurrencia y detección de 7 o más las dos. Cualquier otro renglón es Baja. En el ejemplo de arriba, los renglones A, B y D salen Media y C Baja, y el equipo toma primero A, el más severo. Si tu cliente exige la tabla del manual u otra, califica cada renglón con ella y anota su nivel en la columna de acciones; usa la prioridad de StatLab como un primer orden, no como sustituto.

Cuando una acción ya está en marcha, captura las calificaciones revisadas; una calificación revisada en blanco conserva la primera, y StatLab da el **NPR después** y la **prioridad después** (la del renglón A pasa a Baja, con S 8, O 2 y D 2). Debajo de la tabla da el NPR más alto, los renglones de prioridad alta y los que siguen altos después de las acciones, y dibuja el NPR de cada renglón calificado como una barra coloreada por su prioridad, del más alto al más bajo, con una marca en su NPR después de la acción.

Las herramientas se alimentan entre sí, así que el análisis se construye sobre el trabajo ya hecho:

1. Las causas del [diagrama de causa y efecto](learn:cause-and-effect-diagram) del proyecto se vuelven las entradas de la matriz de causa y efecto, donde el equipo califica con cuánta fuerza cada entrada afecta cada salida que le importa al cliente.
2. Un **AMEF de proceso** nuevo se llena solo a partir de esa matriz: las entradas con los totales más altos (las entradas calificadas que están en el total promedio de la matriz o arriba, de mayor a menor, hasta 15) llegan como causas, cada una con su paso del proceso, listas para que el equipo agregue el modo de falla, el efecto y las calificaciones.
3. Un **plan de control** nuevo se llena solo a partir del AMEF de proceso: cada renglón con una causa se vuelve una característica por controlar en su paso, con los controles de prevención y de detección ya escritos como su método de control (consulta el [plan de control](learn:control-plan)).

Cada AMEF queda en la fase del proyecto donde se hace, normalmente Analizar o Mejorar para un AMEF de proceso, y el reporte storyboard lo lleva junto con el resto del proyecto.

## Cómo se conecta el AMEF con otras herramientas

- **Trabajo de causa raíz.** El AMEF anticipa fallas; el [análisis de causa raíz](learn:root-cause-analysis-tools) y la [metodología 8D](learn:8d-problem-solving) explican fallas que ya ocurrieron. Después de un 8D, actualiza el AMEF con la causa que se pasó por alto y los controles que se agregaron.
- **Diagrama de causa y efecto.** Un [diagrama de causa y efecto](learn:cause-and-effect-diagram) es una buena forma de generar las causas del paso 4.
- **Plan de control.** Los controles de prevención y detección en los que se apoya el AMEF de proceso deben aparecer en el [plan de control](learn:control-plan), con sus métodos, frecuencias y planes de reacción.
- **DMAIC.** En la fase Mejorar de [DMAIC](learn:dmaic-explained), un AMEF de proceso revisa qué podría salir mal con el proceso nuevo antes de arrancarlo.

## Errores comunes

- **Hacerlo solo y después de los hechos.** Un AMEF que llena un ingeniero para cumplir con una auditoría no encuentra nada. Necesita un equipo multidisciplinario, desde temprano.
- **Confundir modo, efecto y causa.** "Error del operador" no es un modo de falla, y "queja del cliente" no es un efecto. Respeta la cadena: causa, luego modo, luego efecto.
- **Calificar la ocurrencia sin pensar en los controles de prevención.** La ocurrencia debe reflejar los controles que de verdad existen.
- **Confiar en la inspección.** Bajar las calificaciones de detección con más revisiones deja la causa en su lugar.
- **No actualizarlo nunca.** Un AMEF debe cambiar con cada cambio de diseño, cambio de proceso, queja y lección aprendida.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre un AMEF de diseño y uno de proceso?

El AMEF de diseño estudia cómo el diseño de un producto puede dejar de cumplir sus funciones, con causas en el propio diseño. El AMEF de proceso estudia cómo el proceso de manufactura o ensamble puede dejar de producir el diseño como se pretende, con causas en los pasos del proceso. Los dos se vinculan a través de las características especiales.

### ¿Todavía puedo usar el NPR?

Algunos clientes e industrias todavía lo piden. El manual AIAG-VDA usa en su lugar la prioridad de acción, y muchas empresas han cambiado sus procedimientos para seguirlo. Revisa los requisitos específicos de tu cliente; si tienes que reportar el NPR, no dejes que pase por encima de la severidad.

### ¿Qué calificación de severidad exige actuar?

Depende de las tablas de calificación que uses. Las severidades más altas se reservan para efectos en la seguridad y el cumplimiento regulatorio, y la prioridad de acción le da el mayor peso a la severidad, así que esas fallas llegan a prioridad Alta con calificaciones de ocurrencia y detección más bajas que las demás. La severidad por sí sola solo se reduce con un cambio de diseño.

### ¿Cada cuándo hay que actualizar un AMEF?

Cada vez que cambian el diseño o el proceso, cuando aparece una falla nueva en producción o en campo, y cuando hay lecciones aprendidas de productos parecidos. Es un documento vivo, no un entregable del lanzamiento.
