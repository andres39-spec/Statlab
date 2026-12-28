---
title: Plan de control: qué contiene y cómo elaborarlo
description: Qué es un plan de control, qué significa cada columna, cómo se vincula con el AMEF de proceso y un ejemplo con límites de control y plan de reacción para una flecha torneada.
slug: plan-de-control
category: improvement
tools: project.risk.control-plan
related: fmea-explained, dmaic-explained, spc-implementation-guide, xbar-r-chart, pre-control, process-capability-explained
updated: 2026-12-23
---

**Un plan de control es una tabla que indica, para cada paso de un proceso, qué características del producto y del proceso se controlan, cómo se miden, con qué frecuencia, con qué método y qué hacer cuando algo sale mal.** Es la respuesta escrita a "¿cómo nos aseguramos de que este proceso siga haciendo piezas buenas?". Nace del [AMEF](learn:fmea-explained) de proceso, que identifica lo que puede fallar, y termina en el plan de reacción, que le dice al operador exactamente qué hacer con el proceso y con el producto cuando una verificación falla. En la industria automotriz se exige un plan de control para cada número de parte; en otras industrias es la forma habitual de cerrar la fase Controlar de un proyecto [DMAIC](learn:dmaic-explained).

## En palabras sencillas

Un plan de control es la respuesta escrita a una pregunta: ¿cómo nos aseguramos de que este proceso siga haciendo piezas buenas? Es una tabla que dice, para cada paso, qué se revisa, cómo se mide, cada cuánto y, sobre todo, qué hace exactamente el operador cuando una revisión sale mal. Convierte lo que el equipo aprendió sobre lo que puede fallar en una rutina diaria en el piso.

## Para qué sirve un plan de control

Un plan de control cumple tres funciones:

- **Hace explícito el control.** Cada característica importante tiene un responsable, un método y una frecuencia por escrito, no en la memoria de alguien.
- **Conecta el riesgo con la acción.** Las características con severidad alta en el AMEF reciben controles más fuertes; las de bajo riesgo, controles más ligeros.
- **Le dice a la gente qué hacer cuando una verificación falla.** El plan de reacción suele ser la columna más útil en el piso, porque elimina las suposiciones en el momento en que hay que decidir.

Un plan de control no sustituye a las instrucciones de trabajo: resume qué se controla y cómo, y remite a las instrucciones para los pasos detallados.

## Las columnas

El formato varía entre empresas e industrias, pero la mayoría de los planes de control tiene los mismos grupos de columnas.

**Encabezado.** Número del plan de control, número de parte y nivel de revisión, nombre de la parte, planta, contacto principal, equipo, fechas de aprobación y fase del plan.

**Proceso.**

- **Número de proceso u operación**, el mismo del diagrama de flujo del proceso y del AMEF de proceso, para que los tres documentos se puedan leer lado a lado.
- **Nombre del proceso o descripción de la operación**: "tornear acabado del diámetro exterior", "prensar rodamiento", "inspección final".
- **Máquina, dispositivo, plantilla o herramientas** usadas en ese paso.

**Características.**

- **Número**, una referencia que la vincula con el dibujo o con el AMEF.
- **Característica de producto**: un atributo de la pieza, como un diámetro, un par de apriete, un color o la ausencia de rebabas.
- **Característica de proceso**: un parámetro o condición que determina una característica de producto, como la velocidad del husillo, la concentración del refrigerante, la temperatura del horno o la vida de la herramienta.
- **Clasificación de característica especial**: un símbolo para las características que afectan la seguridad, el cumplimiento regulatorio, el ajuste o la función, normalmente definido por el cliente o por la empresa.

**Métodos.**

- **Especificación o tolerancia**: 15.000 ± 0.010 mm, de 6 a 8%, como máximo 400 piezas por filo.
- **Técnica de evaluación o medición**: el instrumento, dispositivo o prueba, que debe haber pasado un [análisis del sistema de medición](learn:measurement-system-analysis-explained).
- **Tamaño y frecuencia de muestra**: 5 piezas consecutivas cada hora, 1 pieza por turno, 100%.
- **Método de control**: cómo se usan los datos, por ejemplo una [gráfica Xbarra-R](learn:xbar-r-chart), [Precontrol](learn:pre-control), una hoja de verificación, la aprobación de primera pieza, un dispositivo a prueba de error o la inspección automática al 100%.

**Plan de reacción.** Qué pasa cuando el control señala un problema: quién detiene qué, cómo se contiene y se selecciona el producto sospechoso, cómo se corrige y se verifica el proceso, y dónde se registra el evento.

## Las tres fases de un plan de control

Los planes de control crecen junto con el producto.

| Fase | Cuándo | Contenido típico |
| --- | --- | --- |
| Prototipo | Construcción de prototipos | Verificaciones dimensionales, pruebas de material y de desempeño en las piezas que se fabrican |
| Prelanzamiento | Corridas piloto, antes de la producción completa | Verificaciones adicionales y frecuencias más altas mientras el proceso no está probado |
| Producción | Producción en serie | Los controles de largo plazo, con frecuencias basadas en la estabilidad y la capacidad demostradas |

Conforme los datos muestran que el proceso es estable y capaz, el plan de producción puede reducir frecuencias, cada reducción justificada con datos.

## Cómo se vincula el plan de control con el AMEF de proceso

El AMEF de proceso y el plan de control son dos vistas del mismo razonamiento, y conviene construirlos juntos.

1. **El diagrama de flujo del proceso** enumera las operaciones. El AMEF de proceso y el plan de control usan los mismos números de operación.
2. **El AMEF de proceso** analiza cada paso: sus funciones, las formas en que puede fallar, los efectos y su severidad, las causas, y los **controles de prevención y de detección** de cada causa.
3. **El plan de control** toma las características y los controles en los que se apoya el AMEF y los convierte en un método concreto: instrumento, tamaño de muestra, frecuencia y reacción.

El vínculo funciona en los dos sentidos. Si el AMEF califica bien la detección porque "se usa una gráfica Xbarra-R cada hora", esa gráfica debe aparecer en el plan de control, con esa frecuencia, y debe usarse de verdad en el piso. Si después el plan de control elimina una verificación, hay que revisar la calificación de detección del AMEF. Cuando un defecto se escapa, se revisan los dos documentos: el AMEF, para preguntar por qué no se vio el riesgo, y el plan de control, para preguntar por qué el control no lo detectó. Eso es lo que se quiere decir con mantener los dos documentos "vinculados" o "alineados".

## Ejemplo: el diámetro exterior de una flecha torneada

Un torno CNC da el acabado al asiento de rodamiento de una flecha a **15.000 ± 0.010 mm**. El AMEF de proceso califica como severo un diámetro sobredimensionado, porque un rodamiento flojo puede fallar en campo, y señala como causas el desgaste del inserto y la deriva térmica. El plan de control de la operación 30:

| Op. | Característica | Tipo | Especificación | Medición | Muestra | Frecuencia | Método de control | Plan de reacción |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 30 | Diámetro del asiento de rodamiento | Producto, especial | 15.000 ± 0.010 mm | Calibrador neumático | 5 piezas consecutivas | Cada hora | Gráfica Xbarra-R | Plan de reacción PR-30 (abajo) |
| 30 | Rugosidad Ra | Producto | ≤ 0.8 µm | Rugosímetro | 1 pieza | Inicio de turno y después de cada cambio de inserto | Hoja de verificación | Parar, cambiar inserto, revisar las últimas 5 piezas |
| 30 | Vida del inserto | Proceso | ≤ 400 piezas por filo | Contador de piezas de la máquina | Cada inserto | En cada cambio | Contador de vida y bitácora | Cambiar el inserto al llegar a la cuenta |
| 30 | Concentración del refrigerante | Proceso | De 6 a 8% | Refractómetro | 1 lectura | Una vez por turno | Hoja de verificación | Ajustar, registrar, volver a medir |

### Cálculo de los límites de control

Los límites del diámetro salen de 25 subgrupos históricos de 5 flechas, tomados cuando se sabía que el proceso era estable. La media general es x̄̄ = 15.0010 mm y el rango promedio es R̄ = 0.0052 mm. Para subgrupos de 5, A₂ = 0.577, D₄ = 2.114 y d₂ = 2.326:

```formula
LCS = 15.0010 + 0.577 × 0.0052 = 15.0040 mm
LCI = 15.0010 − 0.577 × 0.0052 = 14.9980 mm
LCS(R) = 2.114 × 0.0052 = 0.0110 mm
σ(dentro) = R̄ / d₂ = 0.0052 / 2.326 = 0.00224 mm
```

Con esa sigma el proceso tiene Cp = 0.020 / (6 × 0.00224) = 1.49 y Cpk = (15.010 − 15.0010) / (3 × 0.00224) = **1.34**, lo que cumple una meta común de 1.33 (consulta [Cp, Cpk, Pp y Ppk](learn:cp-cpk-pp-ppk)). La fracción esperada arriba del límite superior es de unas 28 PPM. Los límites son más estrechos que la tolerancia porque se aplican a promedios de 5 piezas.

### El plan de reacción

Plan de reacción PR-30, escrito para el operador:

1. **Punto fuera de control en la gráfica Xbarra o R:** detén la máquina y avisa al líder de equipo.
2. **Revisa el subgrupo contra la tolerancia.** Si alguna pieza está fuera de especificación, deséchala, y en cualquier caso sigue con el paso 3.
3. **Contén:** pon en cuarentena todas las flechas hechas desde el último subgrupo bajo control y selecciónalas al 100% con el calibrador neumático.
4. **Corrige:** busca la causa, empezando por el inserto y el ajuste de la herramienta; cambia o ajusta lo necesario.
5. **Verifica:** mide las siguientes 5 piezas; reinicia solo si su media y su rango están dentro de los límites.
6. **Registra** el evento, la causa y la acción en la gráfica y en la bitácora.

### El plan en acción

Estas son las medias horarias de los subgrupos de un día:

```chart
{"type": "control", "title": "Diámetro del asiento de rodamiento, gráfica Xbarra, subgrupos de 5 cada hora", "y": [15.0012, 15.0005, 15.0006, 14.9986, 15.0028, 15.0021, 15.0007, 15.0018, 15.0013, 15.0004, 15.0024, 15.0047, 15.0007, 15.0002, 15.0015, 15.0009, 15.0015, 15.0004, 15.0011, 15.0001], "center": 15.001, "ucl": 15.004, "lcl": 14.998, "xLabel": "Subgrupo (hora)", "yLabel": "Diámetro medio (mm)"}
```

El subgrupo 12 tiene una media de **15.0047 mm**, arriba del LCS de 15.0040: una señal de la [prueba 1](learn:special-cause-tests). Sus cinco flechas miden 15.0041, 15.0052, 15.0038, 15.0060 y 15.0044 mm. Las cinco están dentro de la tolerancia, así que un plan que solo revisara la especificación habría dejado correr el proceso.

El plan de reacción se aplica de todos modos, y con razón. Si la media del proceso de verdad está cerca de 15.0047, la fracción de flechas individuales arriba de 15.010 es de alrededor de 0.9%:

```formula
z = (15.010 − 15.0047) / 0.00224 = 2.37, P(z > 2.37) ≈ 0.9%
```

El operador detiene el torno y pone en cuarentena la producción de esa hora para seleccionarla. La causa resulta ser un inserto despostillado, que se reemplaza. El siguiente subgrupo promedia 15.0007 mm, dentro de los límites, y la producción continúa. La causa queda en la bitácora; si los insertos despostillados siguen apareciendo, eso alimenta la siguiente revisión del AMEF de proceso.

## Cómo hacerlo en StatLab

Elige **Proyecto › Riesgo y control › Plan de control** en el espacio de trabajo del proyecto. El plan es una tabla con un renglón por característica controlada: el paso del proceso, la característica, su especificación, el método de medición, el tamaño y la frecuencia de muestra, el método de control, el plan de reacción y el responsable.

Cuando el proyecto ya tiene un [AMEF de proceso](learn:fmea-explained), un plan de control nuevo se llena solo a partir de él: cada renglón del AMEF con una causa llega como una característica en su paso, y sus controles de prevención y de detección, juntos, llegan como el método de control. Después el equipo completa la especificación, la medición, la muestra y la frecuencia, el plan de reacción y el responsable, y quita los renglones que no necesitan un control propio. Como los dos documentos viven en el mismo proyecto, un revisor puede leer el AMEF y el plan de control lado a lado, con los mismos pasos y las mismas causas.

Los análisis en los que se apoya el plan pueden quedar en la misma fase: la gráfica de control que fija los límites, el estudio de capacidad y el estudio del sistema de medición que confirma la medición. El reporte storyboard muestra entonces el plan junto con su evidencia, y la lista de entrega remite a él.

## Cómo elaborar un plan de control

1. **Parte del diagrama de flujo del proceso y del AMEF de proceso,** con los mismos números de operación.
2. **Enumera las características** de cada operación: las características de producto del dibujo y las características de proceso que el AMEF identifica como causas.
3. **Marca las características especiales** con los símbolos de tu cliente o de tu empresa.
4. **Elige el método de medición** de cada característica y confírmalo con un [estudio R&R](learn:gage-rr-crossed) o un [estudio tipo 1](learn:type-1-gage-study).
5. **Elige el método de control.** Prefiere la prevención y los dispositivos a prueba de error para las características severas; usa [gráficas de control](learn:choosing-a-control-chart) donde tengas mediciones y quieras detectar corrimientos antes de que produzcan defectos.
6. **Fija el tamaño y la frecuencia de muestra** a partir de la estabilidad y la capacidad: un proceso con Cpk bajo o que se desvía rápido necesita verificaciones frecuentes; uno estable y muy capaz se puede revisar con menos frecuencia.
7. **Escribe un plan de reacción** para cada control que diga quién hace qué con el proceso y con el producto.
8. **Revísalo en el piso** con los operadores e inspectores que lo van a usar, y actualízalo cada vez que cambien el proceso, el AMEF o el cliente.

La [guía para implementar SPC](learn:spc-implementation-guide) cubre los detalles de poner las gráficas en producción.

## Errores comunes

- **El plan de reacción dice "avisar al supervisor".** Es un comienzo, no un plan. Indica qué pasa con la máquina y con las piezas sospechosas.
- **Frecuencias sin fundamento.** "Una vez por turno" debe salir de qué tan rápido cambia el proceso y de qué tan capaz es.
- **Controles que el AMEF da por hechos pero que en el piso no se aplican.** Una auditoría que compare los dos documentos con el piso los encuentra rápido.
- **Solo características de producto.** Controlar los parámetros de proceso que causan un defecto es más temprano y más barato que inspeccionar el defecto.
- **Instrumentos que nunca se estudiaron.** Un control solo es tan bueno como su medición.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre un plan de control y un plan de inspección?

Un plan de inspección enumera qué revisar en el producto. Un plan de control también cubre las características de proceso que causan defectos, el método de control (como SPC o dispositivos a prueba de error) y el plan de reacción tanto para el proceso como para el producto. La inspección es uno de los métodos de control posibles dentro de un plan de control.

### ¿Es obligatorio un plan de control?

En la industria automotriz, la norma de gestión de calidad IATF 16949 exige planes de control, y los clientes muchas veces agregan sus propios requisitos. En otras industrias es una buena práctica más que una regla, y es el entregable habitual de la fase Controlar de un proyecto DMAIC.

### ¿Cómo elijo entre una gráfica de control y el Precontrol?

Una [gráfica de control](learn:control-charts-explained) compara el proceso con su propia variación natural y detecta corrimientos a tiempo, lo que apoya la mejora. El [Precontrol](learn:pre-control) compara las piezas con zonas de la especificación y es más sencillo para los operadores, lo que conviene en procesos capaces y corridas cortas. Los dos pueden aparecer en un plan de control; elige por característica.

### ¿Quién es responsable del plan de control?

Normalmente el ingeniero de proceso o de manufactura, con un equipo multidisciplinario de calidad, producción y mantenimiento. Los operadores que hacen las verificaciones deben participar en sus revisiones.
