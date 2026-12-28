---
title: 5 porqués: cómo usarlos sin engañarte
description: Cómo usar bien los 5 porqués: un problema preciso, respuestas basadas en hechos, ramas para el escape y el sistema, y el ejemplo de un rodamiento atascado.
slug: cinco-porques
category: improvement
tools: project.ideas.five-whys
related: root-cause-analysis-tools, cause-and-effect-diagram, 8d-problem-solving, pdca-cycle, fmea-explained
updated: 2026-12-23
---

**Los 5 porqués son un método de causa raíz en el que preguntas "¿por qué pasó esto?" sobre un problema, luego vuelves a preguntar por qué sobre la respuesta, y sigues así hasta llegar a una causa sobre la que puedes actuar y que evita que el problema regrese.** Cinco es una regla práctica, no un requisito: algunas cadenas necesitan tres porqués y otras siete. El método es rápido y no necesita software, y esa también es su debilidad: es fácil responder cada porqué con una suposición creíble y llegar a una conclusión segura y equivocada. Bien usado, cada respuesta se comprueba con hechos, la cadena se ramifica donde hay más de una causa y termina en una causa de proceso o de sistema, no en una persona.

## En palabras sencillas

Los 5 porqués encuentran la raíz de un problema preguntando "¿por qué pasó esto?", luego preguntando otra vez por qué sobre la respuesta, y repitiendo hasta llegar a una causa que puedas corregir para que el problema no vuelva. Es como un niño curioso que sigue preguntando por qué hasta que sale la razón verdadera. Cinco es una costumbre, no una regla. El peligro es contestar cada porqué con una suposición creíble, así que respalda cada respuesta con evidencia: una pieza, una foto, una medición, un registro.

## De dónde vienen

Los 5 porqués se asocian con el Sistema de Producción Toyota, donde se usaban en el piso para pasar del síntoma de un problema a su causa. Se difundieron con la manufactura esbelta y hoy forman parte de casi todos los métodos de solución de problemas, como la [metodología 8D](learn:8d-problem-solving), el [ciclo PDCA](learn:pdca-cycle) y la fase Analizar de DMAIC.

## Cómo hacerlo

1. **Escribe un planteamiento preciso del problema.** Describe un solo evento o un problema bien definido, con hechos: qué, dónde, cuándo, cuánto. "El transportador 3 se detuvo 3 horas el martes porque se atascó el rodamiento del motor de arrastre" es un buen comienzo; "el mantenimiento es malo" no lo es.
2. **Ve a ver.** Revisa la pieza que falló, la máquina y los registros antes de hacer el primer porqué. Las respuestas inventadas en una sala de juntas son la fuente de error más común.
3. **Pregunta por qué y responde con un hecho.** Cada respuesta debe ser algo que puedas comprobar: una medición, una observación, un registro, una prueba. Anota la evidencia junto a la respuesta.
4. **Repite con la respuesta como nuevo problema.** Mantén cada paso pequeño; si una respuesta salta de un rodamiento a la cultura de la empresa, faltan pasos.
5. **Ramifica cuando haga falta.** Si una respuesta tiene dos causas que contribuyen, sigue las dos. El resultado es un árbol, no una sola línea.
6. **Haz las dos preguntas adicionales.** ¿Por qué no se detectó el problema antes (el escape) y por qué nuestro sistema lo permitió (la causa de sistema)?
7. **Detente en una causa sobre la que puedas actuar** y que, al eliminarla, evite que el problema se repita. Normalmente es un proceso, un estándar o un diseño, no una persona.
8. **Revisa la cadena al revés.** Léela de abajo hacia arriba con "por lo tanto": cada paso debe desprenderse del de abajo. Si un "por lo tanto" suena débil, la cadena no está demostrada.

## Ejemplo: un rodamiento de motor atascado

**Planteamiento del problema.** El martes, el transportador 3 del área de empaque se detuvo 3 horas cuando se atascó el rodamiento del lado de arrastre de su motor. Se reemplazó el motor.

**¿Por qué se atascó el rodamiento?** El desarmado muestra un rodamiento descolorido y seco, casi sin grasa en el alojamiento. *Evidencia: el rodamiento y el alojamiento dañados, fotografiados.*

**¿Por qué casi no había grasa?** El lubricador automático de ese motor estaba entregando muy poca. El equipo mide 10 dosis de él y 10 del mismo modelo de lubricador en el transportador vecino, los dos ajustados a los 0.80 g por ciclo especificados:

```chart
{"type": "boxplot", "title": "Grasa entregada por ciclo por dos lubricadores, y después de la corrección", "groups": [{"name": "Transportador vecino", "values": [0.8, 0.807, 0.793, 0.778, 0.789, 0.775, 0.802, 0.834, 0.788, 0.784]}, {"name": "Transportador 3, antes", "values": [0.497, 0.49, 0.476, 0.419, 0.468, 0.508, 0.396, 0.445, 0.365, 0.399]}, {"name": "Transportador 3, después", "values": [0.754, 0.794, 0.768, 0.807, 0.804, 0.795, 0.737, 0.787, 0.799, 0.803]}], "yLabel": "Grasa por ciclo (g)"}
```

El lubricador vecino promedia **0.795 g** (desviación estándar 0.017 g); el del transportador 3 promedia **0.446 g** (desviación estándar 0.049 g), apenas el 56% de la dosis especificada. Las dos muestras ni siquiera se traslapan: la dosis más grande del transportador 3 (0.508 g) queda muy por debajo de la más chica de su vecino (0.775 g), así que no hace falta una prueba formal para ver que la diferencia es real. *Evidencia: 20 dosis pesadas.*

**¿Por qué el lubricador entregaba tan poco?** Su línea de salida estaba parcialmente tapada con grasa endurecida. *Evidencia: se cortó y abrió la línea.*

**¿Por qué estaba tapada la línea?** La línea medía 3.5 m, más del doble de lo que las instrucciones del lubricador permiten para esta grasa, así que la grasa se separó y se endureció dentro. Los demás lubricadores del área tienen líneas cortas. *Evidencia: longitud medida de la línea, instrucciones del lubricador.*

**¿Por qué la línea era tan larga?** Hace ocho meses el motor del transportador 3 se cambió al otro lado del bastidor, y el lubricador se quedó donde estaba, con una línea más larga. *Evidencia: el registro del cambio.*

**¿Por qué nadie lo detectó durante el cambio?** El procedimiento de cambios para movimientos de equipo tiene una lista de verificación de guardas, cableado y alineación, pero nada sobre lubricación. **Causa de sistema:** los cambios de equipo no se revisan por su efecto en la lubricación.

### La rama del escape

La cadena de ocurrencia explica por qué falló el rodamiento. Una segunda cadena pregunta por qué el problema no se encontró en los ocho meses anteriores a la falla.

- **¿Por qué el mantenimiento preventivo no lo encontró?** La revisión mensual confirma que el cartucho del lubricador se vacía según lo programado, y así era: la grasa entraba a la línea, no al rodamiento.
- **¿Por qué la revisión solo mira el cartucho?** El plan de mantenimiento supone que un cartucho que se vacía significa un rodamiento engrasado. Nadie revisa la entrega en el extremo del rodamiento.
- **¿Por qué el propio rodamiento no dio una alerta temprana?** El motor no está en la ruta de monitoreo de vibraciones, que solo cubre motores arriba de cierta potencia.

### Acciones

| Causa | Acción | Tipo |
| --- | --- | --- |
| Línea larga tapada | Mover el lubricador junto al motor; limpiar el alojamiento del rodamiento; cambiar la línea | Corrección |
| El procedimiento de cambios no revisa la lubricación | Agregar la lubricación a la lista de verificación de cambios de equipo | Prevención (sistema) |
| La revisión de mantenimiento solo mira el cartucho | Agregar una revisión anual de la dosis en el extremo del rodamiento de cada línea | Detección (escape) |
| Riesgo similar en otros equipos | Revisar la longitud de las líneas de todos los lubricadores automáticos de la planta | Despliegue horizontal |

### Verificar la cadena

Cada eslabón se respaldó con evidencia, y la corrección se verificó con datos. Después de mover el lubricador, 10 dosis medidas en el rodamiento promediaron **0.785 g** (desviación estándar 0.024 g), otra vez a la par del vecino. La revisión en toda la planta encontró dos lubricadores más con líneas por encima de la longitud permitida, ambos en motores movidos en el mismo proyecto. Ese hallazgo también respalda la cadena: la causa estaba en cómo se hacían los cambios, no en un motor con mala suerte.

Leída al revés, la cadena se sostiene: el procedimiento de cambios no cubría la lubricación; *por lo tanto*, el lubricador se quedó atrás cuando se movió el motor; *por lo tanto*, la línea quedó demasiado larga; *por lo tanto*, la grasa se endureció en ella; *por lo tanto*, el rodamiento recibió alrededor de la mitad de su grasa; *por lo tanto*, trabajó en seco y se atascó.

## Cómo evitar engañarte

- **Responde con hechos, no con la historia más probable.** Marca cada respuesta como verificada o no. Una respuesta sin verificar es una hipótesis por comprobar, no un paso sobre el cual construir.
- **Cuidado con el salto.** Si un solo porqué brinca de un hecho físico a una afirmación amplia ("por falta de capacitación"), faltan pasos.
- **No te detengas en una persona.** "El técnico olvidó" lleva a "volver a capacitar al técnico", lo que rara vez evita que se repita. Pregunta por qué el proceso dependía de la memoria.
- **No vayas más allá de lo que puedes cambiar.** "Porque la grasa se degrada con el tiempo" es cierto, pero no lleva a ninguna acción. Detente en la causa más profunda que esté bajo tu control.
- **Ramifica en lugar de elegir.** Cuando dos causas contribuyen, una sola línea te obliga a quedarte con una y perder la otra.
- **Pregunta siempre por el escape.** La mayoría de los problemas tienen una causa y una oportunidad perdida de detectarlos, y las dos necesitan una acción.
- **Hazlo con la gente que conoce el proceso** y en el lugar donde ocurrió.

## Cuándo no bastan los 5 porqués

Los 5 porqués funcionan mejor con un evento único que tiene una cadena rastreable de causas físicas. Son débiles en problemas de variación, como una dimensión que se desvía o una tasa de defectos que sube y baja, donde varias causas actúan juntas y ninguna se ve en una sola pieza dañada. Para esos, empieza con datos: un [diagrama de Pareto](learn:pareto-chart) para enfocar, un [diagrama de causa y efecto](learn:cause-and-effect-diagram) para listar candidatas, una [gráfica multi-vari](learn:multi-vari-chart) o las herramientas de [búsqueda de la causa dominante](learn:dominant-cause-search-explained) para acotarlas, y una [prueba de hipótesis](learn:hypothesis-testing-explained) para confirmar. Una vez confirmada la causa con datos, los 5 porqués son una buena forma de rastrearla hasta el sistema que la permitió. La guía de [herramientas de análisis de causa raíz](learn:root-cause-analysis-tools) muestra cómo encajan.

## En el espacio de trabajo del proyecto

En StatLab, elige **Proyecto › Ideas y causas › 5 porqués…** dentro de un espacio de trabajo de proyecto para guardar la cadena con el proyecto. Escribe el problema y luego un renglón por respuesta en orden, cada uno con el nombre de su cadena (como A para la ocurrencia y B para el escape; en blanco cuando hay una sola cadena), la respuesta ("Porque…") y la evidencia que la respalda. StatLab numera los porqués dentro de cada cadena y cuenta las cadenas y la que tiene más porqués. La tabla **Causas raíz y contramedidas** cierra cada cadena con su causa raíz, la contramedida, su responsable y su fecha. Los 5 porqués aparecen en la fase Analizar de DMAIC, en D2 y D4 de un [8D](learn:8d-problem-solving), en la fase de causa raíz de un [A3](learn:a3-report) y en la fase de convergencia de una búsqueda de la causa dominante. Después, las contramedidas pueden ir a un [plan de acción](learn:action-plan) para darles seguimiento con las demás, y toda la cadena se imprime en el reporte storyboard.

## Preguntas frecuentes

### ¿Siempre necesito exactamente cinco porqués?

No. Cinco es una guía para ir más allá de la primera respuesta. Detente cuando llegues a una causa sobre la que puedas actuar y que evite la recurrencia, sea con tres porqués o con siete.

### ¿Cuál es la diferencia entre los 5 porqués y el diagrama de Ishikawa?

Un [diagrama de causa y efecto](learn:cause-and-effect-diagram) enumera muchas causas posibles en varias categorías; va a lo ancho. Los 5 porqués siguen una sola cadena de causas de un evento específico; van a lo profundo. Funcionan bien juntos: el Ishikawa para listar candidatas y los 5 porqués para rastrear una confirmada hasta su causa de sistema.

### ¿Se pueden usar los 5 porqués en incidentes de seguridad y en problemas de oficina?

Sí. El método es el mismo para una lesión, un embarque tardío o un error de facturación: un planteamiento preciso, hechos en cada paso, ramas donde haga falta y acciones a nivel de sistema. En incidentes graves, normalmente es una parte de una investigación más amplia.

### ¿Qué debe contener el registro de unos 5 porqués?

El planteamiento del problema, cada porqué con su respuesta y su evidencia, las ramas, las causas de escape y de sistema, las acciones con responsables y fechas, y cómo se verificaron las acciones.
