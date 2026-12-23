---
title: Metodología 8D explicada: las disciplinas de D0 a D8
description: Qué es la metodología 8D, qué pasa en cada disciplina de D0 a D8, en qué se diferencia la contención de la acción correctiva y un ejemplo de queja con datos.
slug: metodologia-8d
category: improvement
tools:
related: root-cause-analysis-tools, five-whys, fmea-explained, control-plan, dmaic-explained, pdca-cycle
updated: 2026-12-23
---

**La metodología 8D (ocho disciplinas) es un método en equipo para resolver un problema específico, normalmente una queja de cliente, en un orden fijo: primero proteger al cliente, luego encontrar y comprobar la causa raíz, corregirla de forma permanente y evitar que vuelva a ocurrir en cualquier otro lugar.** Los pasos van de D0, la planeación, a D8, el cierre y el reconocimiento al equipo. Su fuerza está en que separa la contención rápida, que detiene el daño, de la acción correctiva permanente, que elimina la causa, y en que hace dos preguntas sobre la causa: por qué ocurrió el problema y por qué no se detectó. El resultado se documenta en un reporte 8D, que muchos clientes exigen a sus proveedores.

## En palabras sencillas

Cuando un cliente encuentra una pieza mala, hay que hacer dos cosas: impedir que le lleguen más piezas malas ahora y averiguar por qué pasó para que no vuelva a pasar. 8D es una lista de ocho pasos que un equipo pequeño recorre en orden para lograr las dos. Primero el equipo protege al cliente, por ejemplo seleccionando el inventario. Luego encuentra la causa real y la demuestra, haciendo que el problema aparezca y desaparezca a propósito. Después corrige la causa para siempre, comprueba que la corrección funcionó y cierra la misma debilidad en otras máquinas y productos. También hace una pregunta que muchos equipos olvidan: ¿por qué nuestras propias revisiones no detectaron el problema?

## Las disciplinas de un vistazo

| Disciplina | Propósito | Resultado típico |
| --- | --- | --- |
| D0: Planear | Decidir si hace falta un 8D y tomar acciones de emergencia | Respuesta de emergencia, decisión de iniciar |
| D1: Equipo | Formar un equipo multidisciplinario pequeño con un líder y un patrocinador | Lista del equipo con roles |
| D2: Describir el problema | Plantear el problema con precisión y con datos | Planteamiento del problema, tabla es/no es |
| D3: Contención provisional | Proteger al cliente mientras se encuentra la causa | Acciones de contención verificadas |
| D4: Causa raíz | Encontrar y verificar la causa raíz y el punto de escape | Causas de ocurrencia y de escape verificadas |
| D5: Acciones correctivas permanentes | Elegir y comprobar las correcciones | Acciones verificadas que funcionan |
| D6: Implementar y validar | Poner en marcha las correcciones y confirmar los resultados | Datos que muestran que el problema desapareció; contención retirada |
| D7: Prevenir la recurrencia | Cambiar los sistemas que permitieron el problema | AMEF, plan de control y estándares actualizados; despliegue horizontal |
| D8: Cerrar y reconocer | Cerrar el 8D y reconocer al equipo | Reporte final, lecciones aprendidas |

La industria automotriz popularizó el método a finales de los años ochenta, y el paso D0 se agregó después. Hoy se usa en muchas industrias para quejas de clientes y de proveedores.

## Las disciplinas una por una

### D0: Planear y reaccionar

Antes de formar un equipo, decide si el problema amerita un 8D: ¿es grave, recurrente o lo pide el cliente, y la causa es desconocida? Si el cliente está en riesgo en este momento, toma acciones de emergencia de inmediato, como detener los embarques. Las acciones de emergencia no son una solución; compran tiempo.

### D1: Formar el equipo

Elige de cuatro a ocho personas con el conocimiento que el problema necesita: proceso, producto, calidad y, muchas veces, los operadores y el proveedor. Nombra un líder que conduzca el 8D y un patrocinador (a menudo llamado *champion*) que quite obstáculos y apruebe las acciones.

### D2: Describir el problema

Escribe el problema en términos de lo que vive el cliente y de los datos: qué, dónde, cuándo, cuántos y cómo se encontró. El método **es/no es** afina la descripción al plantear qué está afectado y qué podría estarlo pero no lo está: qué números de parte, líneas, cavidades, turnos, fechas y ubicaciones de la falla. El lado "no es" es el que acota la búsqueda, porque la causa debe explicar los dos lados.

### D3: Contención provisional

La contención protege al cliente mientras la causa sigue sin conocerse. Las acciones típicas son seleccionar el inventario en el cliente, en tránsito y en el almacén, agregar inspección al 100% o cambiar a otra herramienta o proveedor. **Verifica que la contención funcione**: registra cuántas piezas se revisaron y cuántas salieron malas, y confirma que no lleguen más defectos al cliente.

### D4: Causa raíz y punto de escape

Es el corazón del 8D, y tiene dos partes:

- **Causa de ocurrencia.** ¿Por qué ocurrió el defecto? Usa [herramientas de análisis de causa raíz](learn:root-cause-analysis-tools) como el [diagrama de causa y efecto](learn:cause-and-effect-diagram), los [5 porqués](learn:five-whys), el [diagrama de Pareto](learn:pareto-chart) y comparaciones de piezas buenas y malas.
- **Punto de escape.** ¿Por qué los controles no lo detectaron? Encuentra el punto más temprano del proceso donde el defecto debió detectarse, y por qué no se detectó.

Una causa solo es causa raíz cuando está **verificada**: el equipo puede encender y apagar el problema cambiando la causa, o los datos no dejan ninguna alternativa razonable. Una causa acordada en una junta es una hipótesis.

### D5: Elegir y verificar acciones correctivas permanentes

Para cada causa verificada, elige la acción que la elimina, tanto para la ocurrencia como para el escape. Verifica la acción antes de implementarla por completo, con una prueba y datos, y revisa que no cree un problema nuevo.

### D6: Implementar y validar

Pon las acciones en marcha en producción y valídalas con datos de producción durante suficiente tiempo y volumen. Cuando los datos muestren que el problema desapareció, retira la contención provisional. Retirar la contención sin datos es una forma común de que un problema regrese.

### D7: Prevenir la recurrencia

Pregunta qué permitió que el problema existiera y corrige el sistema: actualiza el [AMEF](learn:fmea-explained) con la causa y los controles, actualiza el [plan de control](learn:control-plan) y las instrucciones de trabajo, cambia los estándares de mantenimiento o de diseño, y aplica lo aprendido a productos, procesos y plantas parecidos (lo que suele llamarse despliegue horizontal).

### D8: Cerrar y reconocer

Revisa el 8D con el patrocinador, confirma que cada acción esté completa y sea eficaz, archiva las lecciones aprendidas y reconoce el trabajo del equipo.

## Ejemplo: carcasas agrietadas de un molde de cuatro cavidades

Un moldeador surte carcasas de plástico a un fabricante de electrodomésticos. El cliente reporta carcasas que se agrietan en la torre del tornillo al ensamblarlas.

**D0 y D1.** El moldeador detiene los embarques del producto terminado y forma un equipo: un ingeniero de proceso (líder), el técnico de mantenimiento de moldes, un ingeniero de calidad, un supervisor de moldeo y el gerente de planta como patrocinador.

**D2.** El análisis es/no es muestra que las grietas aparecen en una sola torre de tornillo, solo después de insertar el tornillo, en piezas moldeadas en las últimas tres semanas, y no en otros números de parte hechos en la misma prensa. El número de cavidad moldeado en cada pieza permite rastrear cada grieta hasta su cavidad.

**D3.** El equipo selecciona todo el inventario en el cliente y en el almacén con una prueba de inserción de tornillo. De **6,400** carcasas, **52** se agrietan, una tasa de 52 / 6,400 = **0.81%**. Las piezas seleccionadas se marcan, y cada embarque lleva un certificado de selección hasta que se cierre el 8D.

**D4.** Las grietas por cavidad cuentan casi toda la historia:

```chart
{"type": "bar", "title": "Carcasas agrietadas por cavidad del molde, 6,400 piezas seleccionadas", "categories": ["Cavidad 1", "Cavidad 2", "Cavidad 3", "Cavidad 4"], "values": [2, 3, 44, 3], "xLabel": "Cavidad", "yLabel": "Carcasas agrietadas"}
```

Cada cavidad hizo unas 1,600 piezas, así que sin efecto de cavidad cada una mostraría unas 13 grietas. La cavidad 3 tiene 44, una tasa de 2.75%, contra 0.17% de las otras tres juntas. Una [prueba de bondad de ajuste de chi-cuadrada](learn:chi-square-goodness-of-fit-test) contra proporciones iguales da χ² = 98.6 con 3 grados de libertad, p < 0.001: la diferencia no es casualidad.

El equipo se pregunta [por qué](learn:five-whys) la cavidad 3 es distinta. Su circuito de enfriamiento tiene menos flujo de agua que los demás; la línea está parcialmente tapada con sarro, así que la pieza sale más caliente al expulsarse, y el botador bajo la torre del tornillo deforma la torre y le deja esfuerzos residuales que la agrietan con el tornillo. Los cuatro circuitos tienen algo de sarro, y el de la cavidad 3 es el peor. El equipo verifica la causa encendiéndola y apagándola: después de limpiar el circuito, las piezas de la cavidad 3 pasan la prueba de tornillo; las piezas moldeadas con el flujo restringido de nuevo a propósito se agrietan.

El punto de escape: la inspección final era visual, y la grieta solo aparece al atornillar, así que la planta no tenía ninguna verificación capaz de encontrarla.

**D5 y D6.** Para la ocurrencia: limpiar todos los circuitos de enfriamiento, agregar un medidor de flujo con alarma en cada circuito y tratar el agua de enfriamiento. Para el escape: una prueba de inserción de tornillo en una pieza por cavidad cada dos horas. En las siguientes **12,000** carcasas, **ninguna** se agrieta. Cero fallas no prueban una tasa de cero, pero sí le ponen un límite superior:

```formula
Límite superior al 95% = 1 − 0.05^(1/12,000) = 0.025%
```

Eso es aproximadamente 3 / 12,000, la "regla de tres" para cero fallas, y queda muy por debajo del 0.81% encontrado en la selección. Si la tasa siguiera en 0.81%, la probabilidad de no ver ninguna grieta en 12,000 piezas sería prácticamente cero. El equipo retira la selección.

**D7.** El AMEF de proceso suma un renglón de causa para el enfriamiento tapado, con la alarma de flujo como prevención y la prueba de tornillo como detección; el plan de control agrega las dos verificaciones; el estándar de mantenimiento agrega el desincrustado de las líneas de enfriamiento; y los medidores de flujo se instalan en los demás moldes de varias cavidades de la planta.

**D8.** El patrocinador revisa el reporte con el cliente, el equipo presenta los resultados a la planta y el 8D se cierra.

## 8D comparado con DMAIC y PDCA

| | 8D | [DMAIC](learn:dmaic-explained) | [PDCA](learn:pdca-cycle) |
| --- | --- | --- | --- |
| Parte de | Un problema o queja específica | Una brecha crónica de desempeño | Una idea u oportunidad |
| Contención | Incluida (D3) | No es un paso formal | No es un paso formal |
| Análisis del escape | Incluido (D4) | No es un paso formal | No |
| Duración típica | Días a semanas | Meses | Días a semanas |
| Resultado | Reporte 8D al cliente | Proyecto con revisiones de fase | Ciclo en una página |

Cuando el equipo 8D no logra encontrar la causa raíz con las herramientas habituales, porque el problema viene de la variación y no de un evento único, el siguiente paso es un proyecto [DMAIC](learn:dmaic-explained) o una [búsqueda de la causa dominante](learn:dominant-cause-search-explained).

## En el espacio de trabajo del proyecto

Elige **Proyecto › Nuevo espacio de trabajo…** y la ruta **Solución de problemas 8D** para llevar un 8D en StatLab. El espacio de trabajo tiene una fase por disciplina, de D0 a D8, cada una con su lista de verificación y las herramientas que suele necesitar: acciones de contención en D0 y D3; el [acta](learn:project-charter) y una [matriz RACI](learn:raci-chart) en D1; unos [5 porqués](learn:five-whys) y un diagrama de Pareto para describir el problema en D2; la [espina de pescado](learn:cause-and-effect-diagram) y los 5 porqués, con una prueba t de 2 muestras o una tabulación cruzada para revisar las causas, en D4; el AMEF de proceso y una matriz de Pugh para elegir las acciones correctivas en D5; el plan piloto, el plan de control y una gráfica P en D6; el trabajo estandarizado y las lecciones aprendidas en D7; y la entrega en D8. **Proyecto › Revisión de fase…** cierra cada disciplina con quién la aprobó y cuándo, y **Proyecto › Reporte storyboard…** le da al cliente un reporte en el orden en que se lee un 8D.

## Errores comunes

- **Contar la contención como la solución.** La selección protege al cliente; no elimina la causa.
- **"Error del operador" como causa raíz.** Pregunta por qué el proceso permitió el error y busca una acción a prueba de error.
- **Saltarse el punto de escape.** Sin él, el siguiente defecto del mismo tipo también llegará al cliente.
- **Causas sin verificar.** Una causa creíble que el equipo no puede encender y apagar puede ser la equivocada.
- **Sin despliegue horizontal.** La misma debilidad suele existir en el siguiente molde, línea o planta.

## Preguntas frecuentes

### ¿Qué significa 8D?

Ocho disciplinas: los ocho pasos de D1 a D8. D0, la planeación y la respuesta de emergencia, se agregó después, así que muchos formatos 8D tienen nueve secciones.

### ¿Cuánto debe durar un 8D?

La contención suele empezar en uno o dos días. La causa raíz y las acciones correctivas normalmente toman unas semanas, y la validación dura lo que necesiten los datos. Muchos clientes fijan sus propios plazos para cada paso.

### ¿Cuál es la diferencia entre contención y acción correctiva?

La contención (D3) protege al cliente de los defectos que ya existen o que podrían fabricarse antes de la corrección, por ejemplo con una selección. La acción correctiva (D5 y D6) elimina la causa para que el defecto deje de producirse. La contención se retira solo después de validar la acción correctiva.

### ¿El 8D es lo mismo que el análisis de causa raíz?

El análisis de causa raíz es una disciplina dentro del 8D (D4). La metodología 8D lo rodea con el equipo, la descripción del problema, la contención, la acción correctiva, la validación y la prevención.
