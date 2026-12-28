---
title: DMAIC explicado: las cinco fases, herramientas y entregables
description: Qué pasa en cada fase de DMAIC (Definir, Medir, Analizar, Mejorar, Controlar), qué herramientas usa, qué debe entregar cada revisión y un ejemplo de proyecto resuelto.
slug: dmaic
category: improvement
tools: project.new, project.workspace, project.tollgate, project.storyboard
related: six-sigma-explained, root-cause-analysis-tools, control-plan, sipoc-diagram, process-capability-explained, pdca-cycle
updated: 2026-12-23
---

**DMAIC es el método de solución de problemas de Six Sigma, en cinco fases: Definir el problema, Medir el desempeño actual, Analizar los datos para encontrar la causa raíz, Mejorar el proceso y demostrarlo, y Controlarlo para que la ganancia dure.** Cada fase termina con una revisión de fase (*tollgate*), en la que el patrocinador verifica que la fase entregó lo que debía antes de que el equipo avance. DMAIC está pensado para problemas de un proceso existente cuya causa todavía no se conoce. Toma más tiempo que una corrección rápida, y a cambio confirma la causa con datos antes de gastar dinero en una solución.

## En palabras sencillas

DMAIC es una receta de cinco pasos para resolver un problema que se repite en un proceso cuya causa nadie conoce todavía. Primero defines el problema y la meta, luego mides cómo están las cosas hoy, después buscas en los datos la causa real, luego cambias el proceso y pruebas que el cambio funciona, y al final pones controles para que la mejora no se pierda. Un patrocinador revisa cada paso antes de que el equipo avance, para que nadie salte a una solución antes de encontrar la causa.

## Las cinco fases de un vistazo

| Fase | Propósito | Herramientas principales | Entregable de la revisión |
| --- | --- | --- | --- |
| Definir | Acordar el problema, el cliente, el alcance y la meta | Acta del proyecto, [SIPOC](learn:sipoc-diagram), voz del cliente (VOC), árbol CTQ | Acta aprobada con una métrica base y una meta |
| Medir | Cuantificar el problema con datos confiables | Mapa de proceso, plan de recolección de datos, [análisis del sistema de medición](learn:measurement-system-analysis-explained), [gráfica de control](learn:control-charts-explained) y [capacidad](learn:process-capability-explained) base | Sistema de medición aceptado y capacidad base |
| Analizar | Encontrar y confirmar la causa raíz | [Diagrama de causa y efecto](learn:cause-and-effect-diagram), [5 porqués](learn:five-whys), matriz C&E, [gráfica multi-vari](learn:multi-vari-chart), [pruebas de hipótesis](learn:hypothesis-testing-explained), [regresión](learn:regression-analysis) | Causa raíz confirmada con datos |
| Mejorar | Desarrollar, probar y demostrar una solución | [Diseño de experimentos](learn:doe-explained), matriz de Pugh, [AMEF](learn:fmea-explained), piloto | Mejora demostrada contra la base |
| Controlar | Conservar la ganancia y entregar | [Plan de control](learn:control-plan), [gráficas de control](learn:choosing-a-control-chart), trabajo estandarizado, entrega | Proceso estable y firma del dueño |

Las secciones siguientes recorren cada fase con un mismo ejemplo: una celda de maquinado con demasiados barrenos sobredimensionados.

## Definir

La fase de Definir convierte una queja ("hay mucho desperdicio en las carcasas") en un proyecto con límites claros.

- **Acta del proyecto.** Un acuerdo de una página: planteamiento del problema (qué, dónde, desde cuándo, cuánto), caso de negocio, meta, alcance (qué entra y qué no), equipo, patrocinador y calendario. La meta debe ser específica, como "reducir el desperdicio por sobremedida de alrededor de 2% a menos de 0.1% en cuatro meses".
- **[SIPOC](learn:sipoc-diagram).** Un mapa de alto nivel de proveedores, entradas, pasos del proceso, salidas y clientes que fija dónde empieza y dónde termina el proceso.
- **Voz del cliente (VOC).** Lo que el cliente realmente necesita, tomado de quejas, entrevistas, especificaciones y devoluciones.
- **Árbol CTQ.** Desglosa cada necesidad general ("los baleros deben entrar a presión de forma confiable") en requisitos medibles ("diámetro del barreno de 25.000 ± 0.030 mm").

*Ejemplo.* Una celda maquina carcasas de balero con un barreno de 25.000 ± 0.030 mm. Los barrenos sobredimensionados causan baleros flojos en la línea de ensamble del cliente. El acta fija como métrica base la fracción de barrenos fuera de especificación, como meta un Ppk de al menos 1.33 en el barreno, y como alcance una máquina con su dispositivo de dos posiciones. **Revisión:** el patrocinador aprueba el acta con su métrica base y su meta.

## Medir

La fase de Medir establece qué tan grande es realmente el problema, con datos confiables.

- **Mapa de proceso.** Un mapa detallado de los pasos, muchas veces con carriles para quién hace qué, que muestra dónde se pueden tomar datos.
- **Plan de recolección de datos.** Qué medir, cómo, con qué frecuencia, quién, y qué factores de estratificación (máquina, posición, turno, lote de material) se registran junto con los datos, para que la fase de Analizar pueda usarlos.
- **Análisis del sistema de medición.** Un [estudio R&R](learn:gage-rr-crossed) o similar para confirmar que el instrumento puede distinguir las piezas. Si no, corrige primero el instrumento.
- **Gráfica de control y capacidad base.** Una gráfica de control muestra si el proceso es estable; la capacidad muestra cómo se compara con la especificación.

*Ejemplo.* Un estudio R&R del calibrador neumático muestra que usa una parte pequeña de la tolerancia, así que el equipo lo acepta. Treinta barrenos consecutivos, medidos en dos turnos con la posición del dispositivo registrada, dan una media de **25.0113 mm** y una desviación estándar de **0.0093 mm**. Eso significa:

```formula
Ppk = (25.030 − 25.0113) / (3 × 0.0093) = 0.67
```

La fracción esperada arriba del LSE es de alrededor de 2.2% (22,290 PPM). Uno de los 30 barrenos, con 25.031 mm, efectivamente salió fuera. Treinta piezas dan una base aproximada; un estudio real agregaría más datos en más tiempo. **Revisión:** sistema de medición aceptado y capacidad base.

## Analizar

La fase de Analizar pasa de "cuánto" a "por qué". Tiene dos mitades: generar causas posibles y después confirmar las reales con datos.

- **Generar:** un [diagrama de causa y efecto](learn:cause-and-effect-diagram) organiza las causas posibles por categoría; los [5 porqués](learn:five-whys) siguen una cadena de causas hacia abajo; una **matriz C&E** califica cada entrada según su efecto probable en cada CTQ para decidir qué investigar primero.
- **Acotar:** una [gráfica multi-vari](learn:multi-vari-chart) separa la variación en familias (dentro de la pieza, de pieza a pieza, en el tiempo) y señala dónde está la fuente más grande. La [búsqueda de la causa dominante](learn:dominant-cause-search-explained) ofrece más herramientas para esto.
- **Confirmar:** las [pruebas de hipótesis](learn:hypothesis-testing-explained) (como una [prueba t de 2 muestras](learn:two-sample-t-test)) y la [regresión](learn:regression-analysis) verifican si una causa sospechosa realmente cambia la salida, y cuánto.

*Ejemplo.* La gráfica multi-vari muestra poca variación dentro de una pieza y entre piezas consecutivas, pero una diferencia clara entre las dos posiciones del dispositivo y una deriva durante la primera hora después del arranque. Una prueba sobre la posición confirma la diferencia; una regresión del tamaño del barreno contra la temperatura del refrigerante muestra el efecto del calentamiento. **Revisión:** causa raíz confirmada con datos, en este caso dos causas: el desfase entre posiciones del dispositivo y la dilatación térmica durante el calentamiento.

## Mejorar

La fase de Mejorar desarrolla soluciones para las causas confirmadas y demuestra que funcionan.

- **[Diseño de experimentos](learn:doe-explained).** Cuando varios parámetros interactúan, un [diseño factorial](learn:factorial-design) encuentra la mejor combinación con pocas corridas.
- **Matriz de Pugh.** Compara las opciones de solución contra criterios (costo, riesgo, efecto, facilidad) respecto a una opción de referencia.
- **[AMEF](learn:fmea-explained).** Revisa qué podría salir mal con el nuevo proceso antes de ponerlo en marcha.
- **Piloto.** Aplica la solución a pequeña escala y mide el resultado igual que la base.

*Ejemplo.* El equipo agrega una compensación de herramienta por posición, un enfriador de refrigerante y un ciclo de calentamiento de 15 minutos. Un piloto de 30 barrenos da una media de **25.0024 mm** y una desviación estándar de **0.0059 mm**:

```formula
Ppk = (25.030 − 25.0024) / (3 × 0.0059) = 1.56
```

```chart
{"type": "boxplot", "title": "Diámetro del barreno antes y después de la mejora", "groups": [{"name": "Antes", "values": [25.014, 25.007, 25.008, 24.99, 25.028, 25.022, 25.009, 25.019, 25.015, 25.007, 25.021, 25.009, 25.009, 25.005, 25.016, 25.011, 25.017, 25.007, 25.013, 25.004, 25.02, 25.014, 25.015, 25.016, 25.003, 25.019, 25.031, 24.997, 24.996, 24.998]}, {"name": "Después", "values": [25.006, 25.002, 25.007, 25.005, 25.002, 25.003, 25.0, 25.006, 24.994, 24.998, 25.002, 25.012, 24.996, 24.995, 24.998, 25.007, 25.0, 25.009, 24.99, 25.008, 25.007, 24.992, 25.002, 25.008, 25.002, 25.007, 25.015, 25.003, 24.999, 24.996]}], "yLabel": "Diámetro del barreno (mm)"}
```

La mejora se demuestra, no se supone. La media se acercó 0.009 mm al nominal (una prueba t de Welch da t = 4.46, p < 0.001), y la razón de varianzas de las dos muestras, (0.0093 / 0.0059)² = 2.49, es significativa con p = 0.017 en una [prueba F de dos varianzas](learn:two-variances-test). La fracción esperada fuera de especificación baja de alrededor de 2.2% a unas 1.4 PPM. **Revisión:** mejora demostrada contra la base.

## Controlar

La fase de Controlar convierte la nueva forma de trabajar en la forma normal y devuelve el proceso a su dueño.

- **[Plan de control](learn:control-plan).** Enumera cada característica controlada, su método, tamaño de muestra, frecuencia y plan de reacción.
- **Gráficas de control.** Vigilan el proceso mejorado contra límites nuevos; consulta [qué gráfica usar](learn:choosing-a-control-chart). Algunos procesos usan [precontrol](learn:pre-control) en su lugar.
- **Trabajo estandarizado.** Instrucciones de trabajo, hojas de preparación y capacitación actualizadas.
- **Entrega.** El dueño del proceso toma el control, con los documentos, las acciones pendientes y una fecha para revisar los resultados.

*Ejemplo.* Una [gráfica Xbarra-R](learn:xbar-r-chart) de cinco barrenos por hora por posición del dispositivo, el ciclo de calentamiento en la lista de arranque y las compensaciones por posición en la hoja de preparación. Después de un mes de datos estables, el gerente de producción firma. **Revisión:** proceso estable y firma del dueño.

## DMADV para diseños nuevos

DMAIC mejora un proceso que existe. Cuando diseñas un producto o proceso nuevo, o cuando el existente ya no tiene arreglo, **DMADV** toma su lugar: Definir, Medir (necesidades del cliente y CTQ), Analizar (conceptos de diseño), Diseñar (detalles, tolerancias, proceso) y Verificar (piloto y capacidad). Ambos comparten muchas herramientas; DMADV agrega herramientas de diseño como el despliegue de la función de calidad.

## En el espacio de trabajo del proyecto

StatLab lleva un proyecto DMAIC en el mismo archivo que sus datos y análisis. Elige **Proyecto › Nuevo espacio de trabajo…** y la ruta **DMAIC**: el espacio de trabajo muestra las cinco fases, cada una con su entregable de revisión y una lista de verificación corta (para Definir: el problema y la meta están planteados en números; el alcance, el equipo y el patrocinador están acordados).

- **Herramientas por fase.** Cada fase sugiere sus herramientas habituales, que agregas desde el menú **Proyecto**: el [acta del proyecto](learn:project-charter), el [SIPOC](learn:sipoc-diagram), la [voz del cliente](learn:voice-of-the-customer), el [árbol CTQ](learn:ctq-tree), el [análisis de partes interesadas](learn:stakeholder-analysis), la [matriz RACI](learn:raci-chart), los [beneficios financieros](learn:financial-benefits) y el [plan del proyecto](learn:project-plan-gantt) en Definir; el [mapa de proceso](learn:process-map), el [mapa de flujo de valor](learn:value-stream-map) y el [plan de recolección de datos](learn:data-collection-plan) en Medir; la [espina de pescado](learn:cause-and-effect-diagram), los [5 porqués](learn:five-whys), la [matriz causa-efecto](learn:cause-and-effect-matrix), el [mapa mental](learn:mind-map) y el [árbol CT](learn:ct-tree) en Analizar; la matriz de Pugh, la matriz de deseabilidad de soluciones, impacto vs. esfuerzo, el AMEF de proceso y el plan piloto en Mejorar; y el plan de control, el trabajo estandarizado, la entrega y las lecciones aprendidas en Controlar.
- **Las herramientas se alimentan entre sí.** Las causas de la espina de pescado inician la matriz causa-efecto; las entradas principales de la matriz inician el AMEF de proceso; las causas del AMEF inician el plan de control.
- **Los análisis en su fase.** Cada fase también lista sus análisis habituales (un estudio del sistema de medición y un análisis de capacidad en Medir, un experimento diseñado en Mejorar, una gráfica de control en Controlar). Los análisis que corres se pueden ligar a una fase, para que la revisión vea la evidencia donde corresponde.
- **Revisiones de fase.** **Proyecto › Revisión de fase…** recorre la lista de verificación de la fase y registra quién la aprobó y cuándo.
- **Storyboard.** **Proyecto › Reporte storyboard…** exporta todo el proyecto, fase por fase, con cada herramienta y cada análisis ligado, en HTML o PDF.

## Errores comunes

- **Poner la solución en el acta.** "Instalar un enfriador" no es un planteamiento de problema. Empieza por la brecha entre lo que es y lo que debería ser.
- **Saltarse la revisión de la medición.** Un instrumento poco confiable puede crear o esconder todo el problema.
- **Confirmar causas por votación.** Un diagrama de causa y efecto genera ideas; solo los datos las confirman.
- **Comparar el piloto con la memoria.** Mide el piloto exactamente como mediste la base y prueba la diferencia.
- **Terminar en Mejorar.** Sin plan de control y sin dueño, los procesos regresan a su comportamiento anterior.

## Preguntas frecuentes

### ¿Cuánto dura cada fase de DMAIC?

Un proyecto típico de tres a seis meses pasa unas semanas en Definir y la mayor parte del tiempo en Medir y Analizar, donde la recolección de datos marca el paso. Mejorar y Controlar suelen tomar un mes cada una, incluido el tiempo para mostrar que la ganancia se sostiene.

### ¿Puedo saltarme fases si ya conozco la causa?

Si la causa de verdad se conoce y está confirmada, no necesitas DMAIC: aplica la corrección con un [ciclo PDCA](learn:pdca-cycle) y verifícala. DMAIC es para problemas cuya causa no se conoce, y en esos casos saltarse Medir o Analizar suele significar corregir lo equivocado.

### ¿Qué es una revisión de fase (tollgate)?

Una junta breve al final de cada fase en la que el equipo presenta lo que la fase entregó y el patrocinador decide si continuar, reorientar o detener el proyecto. Evita que los proyectos se desvíen y mantiene involucrada a la dirección.

### ¿Cuál es la diferencia entre DMAIC y 8D?

La [metodología 8D](learn:8d-problem-solving) está hecha para responder a un problema específico, muchas veces una queja de cliente, con contención primero y un reporte del equipo. DMAIC está hecho para mejorar el desempeño de un proceso a lo largo del tiempo. Comparten herramientas de causa raíz, y muchas plantas usan ambos.
