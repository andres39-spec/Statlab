---
title: Diagrama de Ishikawa: cómo hacer un diagrama de causa y efecto
description: Cómo hacer un diagrama de Ishikawa o espina de pescado con las 6M, redactar bien el efecto y convertir la lluvia de ideas en causas que puedas verificar.
slug: diagrama-de-causa-y-efecto
category: quality-tools
tools: stat.quality.cause-effect, project.ideas.fishbone
related: five-whys, root-cause-analysis-tools, pareto-chart, fmea-explained, dominant-cause-search-explained, 8d-problem-solving
updated: 2026-12-23
---

Un **diagrama de causa y efecto**, también llamado diagrama de Ishikawa o de espina de pescado, ordena las causas posibles de un problema. El problema (el efecto) va en la cabeza del pescado. Las categorías principales de causas forman las espinas, y de ellas salen las causas específicas. Kaoru Ishikawa popularizó el diagrama en la industria japonesa. Organiza lo que un equipo sabe y sospecha; no prueba nada, así que las causas que enlista todavía deben verificarse con datos.

## En palabras sencillas

Cuando un problema tiene muchas causas posibles, un equipo puede dar vueltas sin avanzar. Un diagrama de causa y efecto, también llamado espina de pescado, escribe el problema en la cabeza de un pez y acomoda cada causa sospechosa en sus espinas: personas, máquinas, métodos, materiales, medición y entorno. Junta en un dibujo lo que el equipo sabe y sospecha, para que nada se olvide. No demuestra nada por sí solo: cada causa sospechosa se tiene que comprobar con datos.

## Cuándo usarlo

- Un [diagrama de Pareto](learn:pareto-chart) ya eligió el problema y necesitas listar qué podría causarlo.
- Estás empezando la fase de Análisis de un proyecto DMAIC, o el paso D4 de un [reporte 8D](learn:8d-problem-solving).
- Un equipo insiste en su explicación favorita y quieres que todos vean el rango completo de posibilidades.
- Necesitas planear qué datos reunir: cada causa del diagrama sugiere una verificación.

## Cómo funciona

1. **Redacta el efecto de forma específica y medible.** "Piezas fundidas malas" invita a respuestas vagas. "Porosidad por gas detectada con rayos X en el 6.2% de las carcasas de bomba en mayo" le dice a todos qué, dónde, cuánto y cuándo.
2. **Elige las categorías principales.** El conjunto clásico para manufactura son las **6M**: mano de obra, máquina, método, material, medición y medio ambiente. También puedes usar los pasos del proceso, o categorías que se ajusten a un proceso administrativo. El diagrama de StatLab empieza con las 6M en palabras simples (Personal, Máquinas, Materiales, Métodos, Mediciones y Medio ambiente), y puedes cambiarles el nombre, agregar ramas o quitarlas.
3. **Haz una lluvia de ideas en cada categoría.** Para cada causa, pregunta "¿por qué pasaría esto?" y agrega la respuesta como una rama más pequeña. Dos o tres niveles suelen bastar.
4. **Marca a los sospechosos.** Encierra en un círculo las causas que tienen evidencia o que el equipo considera probables. Anota junto a cada una cómo podrías verificarla.
5. **Verifica con datos.** Revisa las causas marcadas una por una, con un conteo estratificado, una [gráfica de concentración](learn:concentration-chart), una [gráfica multi-vari](learn:multi-vari-chart) o una prueba. Tacha las causas que los datos descartan.

## Ejemplo

Una celda de fundición a presión fabrica carcasas de aluminio para bombas. En mayo, la inspección por rayos X rechazó el 6.2% de las carcasas por porosidad por gas, contra el 1.5% del año anterior. El equipo construye un diagrama de Ishikawa para el efecto **"Porosidad por gas detectada con rayos X en el 6.2% de las carcasas de bomba, mayo"**:

- **Mano de obra**
  - La escoria se retira de la cuchara de forma irregular
  - Los operadores del turno nocturno no recibieron capacitación en el procedimiento de desgasificación
- **Máquina**
  - Válvula de vacío del molde parcialmente tapada
  - Cámara de inyección con poco llenado, que atrapa aire
  - Fuga de agua en un canal de enfriamiento del molde
- **Método**
  - Tiempo de desgasificación recortado cuando el horno está ocupado
  - Cantidad de desmoldante rociado ajustada a ojo
  - Tiempo de permanencia del metal en el horno sin controlar
- **Material**
  - Proporción de retorno de chatarra en la carga mayor al 40%
  - Desmoldante mezclado con demasiada agua
- **Medición**
  - Los inspectores interpretan distinto el nivel de aceptación de rayos X
  - Prueba de densidad del metal solo una vez por turno
- **Medio ambiente**
  - El aire húmedo del verano aumenta la absorción de hidrógeno en el metal
  - Molde todavía frío en la primera hora después del arranque

El equipo marca tres sospechosos que los registros existentes permiten revisar rápido: el molde frío en el arranque, la humedad y el tiempo de desgasificación. La bitácora de rayos X ya registra la hora de cada inyección, así que la primera verificación toma una tarde:

| Periodo | Radiografiadas | Rechazadas | Tasa de rechazo |
| --- | --- | --- | --- |
| Primera hora después del arranque | 310 | 41 | 13.2% |
| Resto del turno | 2,740 | 148 | 5.4% |
| Total | 3,050 | 189 | 6.2% |

La tasa de rechazo de la primera hora es más del doble que la del resto del turno, y una [prueba de 2 proporciones](learn:two-proportions-test) indica que una diferencia así es muy improbable por azar (p < 0.001). La rama del molde frío se queda en la lista. Pero 148 rechazos vienen del resto del turno, así que no puede ser toda la historia; el equipo sigue revisando las otras causas marcadas.

## Cómo interpretar los resultados

### En palabras sencillas

El diagrama es una lista de sospechosos, no un veredicto. El equipo escogió tres sospechosos que podía revisar rápido, y los registros respaldaron a uno: las carcasas coladas en la primera hora después del arranque, con el molde todavía frío, se rechazaron al 13.2%, más del doble del 5.4% del resto del turno, una diferencia demasiado grande para ser suerte. Pero la mayoría de los rechazos llegó más tarde en el turno, así que el molde frío es solo parte de la historia, y el equipo sigue revisando los otros sospechosos.

### Los detalles

- **El diagrama es una lista de hipótesis.** Cada rama es una afirmación que aún necesita evidencia. Una causa solo se confirma cuando los datos muestran que el efecto cambia con ella.
- **Fíjate dónde se acumulan las causas.** Una espina muy llena muestra dónde se concentra el conocimiento o la preocupación del equipo. Una espina vacía puede significar que nadie del equipo conoce esa área; invita a alguien que sí la conozca.
- **Prefiere causas que puedas medir.** "El cuidado del operador" es difícil de probar. "El tiempo de desgasificación" se puede registrar y comparar entre periodos buenos y malos.
- **Mantén vivo el diagrama.** Tacha las causas que los datos descartan y agrega nuevas conforme aprendes. El diagrama final, con sus causas verificadas, es un registro útil para el siguiente equipo.

## En el espacio de trabajo del proyecto

Además del diagrama en **Estadísticas › Herramientas de calidad**, un espacio de trabajo de proyecto tiene su propia espina de pescado: **Proyecto › Ideas y causas › Espina de pescado…**. Escribe el **efecto** y luego un renglón por **causa** con su **categoría** (una de las seis categorías de arriba o una propia; cada una se vuelve una rama) y, si quieres, notas sobre cómo revisarla. StatLab cuenta las causas y las categorías y dibuja la espina de pescado, una rama por categoría. La espina de pescado del proyecto alimenta las herramientas siguientes: una [matriz causa-efecto](learn:cause-and-effect-matrix) nueva empieza con cada causa de las espinas de pescado del proyecto como entrada y su categoría como paso, para que el equipo las califique y ordene; las entradas con mayor puntaje de la matriz inician después el AMEF de proceso, y las causas del AMEF inician el plan de control. La espina de pescado va en la fase Analizar de DMAIC, en D4 de un 8D, en la fase de causa raíz de un A3 y en el paso Planear de PDCA.

## Errores comunes

- **Un efecto vago.** Si la cabeza del pescado dice "problemas de calidad", las espinas se llenan con todo lo que el equipo se ha quejado alguna vez.
- **Tomar los votos como prueba.** Ordenar las causas por votación ayuda a decidir qué revisar primero, pero la causa más votada muchas veces no es la real.
- **Culpar a las personas.** "Error del operador" suele esconder un método, un dispositivo o una falta de capacitación. Pregunta por qué el error es posible.
- **Quedarse en el diagrama.** Un diagrama de Ishikawa terminado sin plan de recolección de datos rara vez cambia algo. Cada causa marcada necesita una verificación, un responsable y una fecha.
- **Usarlo para todo.** Para un problema crónico con muchas causas posibles y muchos datos de producción, puede ser más rápido dejar que las piezas señalen la causa con una [búsqueda de causa dominante](learn:dominant-cause-search-explained).

## Preguntas frecuentes

### ¿Cuáles son las 6M del diagrama de Ishikawa?

Mano de obra, máquina, método, material, medición y medio ambiente. Algunos equipos usan menos (4M) o agregan administración o dinero. Las categorías son solo detonadores; usa las que ayuden a tu equipo a pensar en causas.

### ¿Qué diferencia hay entre el diagrama de Ishikawa y los 5 porqués?

El diagrama de Ishikawa se abre a lo ancho: enlista muchas causas posibles en varias categorías. Los [5 porqués](learn:five-whys) profundizan en una sola cadena de causa y efecto. Funcionan bien juntos: toma una causa confirmada del diagrama y pregunta por qué ocurre hasta llegar a algo que puedas corregir.

### ¿Cuántas causas debe tener un diagrama de Ishikawa?

No hay un número fijo. De quince a treinta es lo típico en una sesión de equipo. Lo que importa es que las causas sean lo bastante específicas para verificarlas.

### ¿Qué sigue después del diagrama de Ishikawa?

Priorizar y verificar. Una matriz de causa y efecto puede calificar las causas contra las salidas que importan, y un [AMEF](learn:fmea-explained) puede evaluar los riesgos. Después reúne datos sobre los principales sospechosos y pruébalos.
