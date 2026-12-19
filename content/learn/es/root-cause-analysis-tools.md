---
title: Herramientas de análisis de causa raíz: cuál usar y cuándo
description: Herramientas de análisis de causa raíz: Pareto, Ishikawa, 5 porqués, es/no es, multi-vari, búsqueda de causa dominante y pruebas de hipótesis, con un ejemplo.
slug: herramientas-de-analisis-de-causa-raiz
category: improvement
tools:
related: five-whys, cause-and-effect-diagram, pareto-chart, multi-vari-chart, dominant-cause-search-explained, hypothesis-testing-explained
updated: 2026-12-02
---

**Las herramientas de análisis de causa raíz te ayudan a pasar de un problema a la causa que, al eliminarla, hace que el problema desaparezca, y a comprobarlo con datos.** Ninguna herramienta hace todo el trabajo sola. Un [diagrama de Pareto](learn:pareto-chart) elige el problema que vale la pena resolver; un [diagrama de causa y efecto](learn:cause-and-effect-diagram) y los [5 porqués](learn:five-whys) generan causas posibles; una [gráfica multi-vari](learn:multi-vari-chart) y las herramientas de [búsqueda de la causa dominante](learn:dominant-cause-search-explained) acotan la búsqueda con datos; y las [pruebas de hipótesis](learn:hypothesis-testing-explained) y las pruebas de encender y apagar confirman la causa. Usadas en ese orden, forman un embudo que va de muchas posibilidades a una causa verificada.

## En palabras sencillas

Arreglar un síntoma hace que el problema regrese; quitar su causa raíz hace que desaparezca. Encontrar esa causa requiere varias herramientas usadas por turnos, como un detective que primero elige el caso, luego hace la lista de sospechosos, después los reduce y al final prueba quién fue. Este artículo muestra qué herramienta hace cada uno de esos trabajos: ordenar los problemas por tamaño, listar las posibles causas, reducirlas con datos y confirmar al culpable encendiéndolo y apagándolo.

## Qué cuenta como causa raíz

Una causa raíz es una causa sobre la que puedes actuar y que, al eliminarla, evita que el problema vuelva. Dos pruebas ayudan:

- **¿Puedes encender y apagar el problema con ella?** Si al restaurar la causa el defecto regresa y al quitarla desaparece, tienes evidencia sólida.
- **¿Explica todo el patrón?** Una buena causa explica dónde y cuándo aparece el problema, y también dónde y cuándo no.

Muchos problemas tienen más de una causa que contribuye, y en algunos domina una sola. En los problemas de variación, la causa individual más grande se llama causa dominante; encontrarla primero da la mayor ganancia.

## Las herramientas de un vistazo

| Herramienta | Pregunta que responde | Datos que necesita | Etapa |
| --- | --- | --- | --- |
| [Diagrama de Pareto](learn:pareto-chart) | ¿Qué defecto o ubicación importa más? | Conteos por categoría | Enfocar |
| Análisis es/no es | ¿Qué es distinto entre donde ocurre y donde no? | Hechos sobre qué, dónde, cuándo, cuántos | Enfocar |
| [Diagrama de causa y efecto](learn:cause-and-effect-diagram) | ¿Qué podría causarlo? | Conocimiento del equipo | Generar |
| [5 porqués](learn:five-whys) | ¿Qué cadena de causas llevó a este evento? | Hechos en cada paso | Generar |
| [Gráfica multi-vari](learn:multi-vari-chart) | ¿Qué familia de variación es la mayor: dentro de la pieza, entre piezas o en el tiempo? | Muestras estructuradas | Acotar |
| [Búsqueda de componentes](learn:components-search) | ¿La causa está en un componente o en el ensamble? | Una unidad buena y una mala que se puedan desarmar | Acotar |
| [Comparaciones pareadas](learn:paired-comparisons) | ¿Qué característica difiere entre unidades buenas y malas? | Varias unidades buenas y malas emparejadas | Acotar |
| [Búsqueda de producto/proceso](learn:product-process-search) | ¿Qué parámetro de proceso fue distinto cuando se hicieron las unidades buenas y las malas? | Registros de proceso por unidad | Acotar |
| [Búsqueda de variables](learn:variables-search) | ¿Cuál de 5 a 20 variables sospechosas es la dominante? | Poder fijar cada variable en alto y en bajo | Confirmar |
| [Pruebas de hipótesis](learn:hypothesis-testing-explained) | ¿Una diferencia es real o casualidad? | Muestras de cada grupo | Confirmar |
| [Gráfica de dispersión](learn:scatterplot) y [regresión](learn:regression-analysis) | ¿Cómo cambia la salida con una entrada? | Mediciones pareadas | Confirmar |
| [Diseño de experimentos](learn:doe-explained) | ¿Cómo influyen varias entradas y sus interacciones en la salida? | Corridas planeadas | Confirmar |

## Cómo encajan las herramientas

### 1. Enfocar: elige el problema

La mayoría de los problemas mezcla varios tipos de defecto. Un **diagrama de Pareto** de defectos por tipo, ubicación o producto muestra qué pocas categorías concentran la mayor parte del conteo o del costo. Después, una tabla **es/no es** describe con precisión el problema elegido: qué números de parte, máquinas, turnos, posiciones y fechas están afectados, y cuáles comparables no lo están. La columna "no es" es la que hace eficiente la búsqueda, porque una causa candidata debe explicar las dos columnas.

### 2. Generar: enumera las causas posibles

Un **diagrama de causa y efecto** (Ishikawa o espina de pescado) organiza las ideas por categoría, como mano de obra, máquina, material, método, medición y medio ambiente. Es una herramienta de lluvia de ideas: todo lo que aparece en él es una hipótesis. Los **5 porqués** siguen una sola cadena de causa y efecto para un evento específico, y funcionan mejor cuando cada respuesta se comprueba con hechos antes de hacer el siguiente porqué.

### 3. Acotar: deja que las piezas hablen

Generar ideas es fácil; decidir cuál es la real es lo difícil. En lugar de probar cada idea del Ishikawa, las herramientas de causa dominante comparan directamente la producción buena y la mala:

- Una **gráfica multi-vari** divide la variación en familias (dentro de una pieza, entre piezas consecutivas, en el tiempo) y muestra cuál concentra la mayor parte. Las causas que no actúan dentro de la familia más grande se pueden descartar.
- Las **comparaciones pareadas** miden varios pares de unidades buenas y malas en muchas características y buscan una característica que las separe de forma consistente.
- La **búsqueda de componentes** intercambia piezas entre un ensamble bueno y uno malo hasta que el problema sigue a un componente.
- La **búsqueda de producto/proceso** compara los registros de proceso de unidades buenas y malas para encontrar el parámetro que fue distinto.

### 4. Confirmar: comprueba la causa

Una causa sospechosa se vuelve causa raíz cuando los datos la confirman. Una [prueba t de 2 muestras](learn:two-sample-t-test) o una [prueba de conteo de extremos de Tukey](learn:tukey-end-count-test) revisa si una diferencia entre grupos es mayor que la casualidad; una [regresión](learn:regression-analysis) cuantifica una relación; una [prueba B vs C](learn:b-vs-c-test) o un experimento diseñado confirma al cambiar la causa a propósito. La prueba más fuerte es la de encender y apagar: enciende la causa y ves el problema; apágala y ves que desaparece.

## Ejemplo: carcasas de bomba con fugas

Una planta maquina carcasas de bomba de aluminio y prueba cada unidad contra fugas al final de la línea. En un mes fallan 124 carcasas. El equipo clasifica las fallas por ubicación de la fuga:

```chart
{"type": "pareto", "title": "Fallas en la prueba de fugas por ubicación, un mes", "categories": ["Cara de sello", "Roscas de los puertos", "Porosidad de fundición", "Falta de O-ring", "Otras"], "counts": [58, 31, 19, 9, 7], "yLabel": "Carcasas rechazadas"}
```

La cara de sello suma 58 de 124 fallas (46.8%); junto con las roscas de los puertos (25.0%), las dos llegan al 71.8%. El equipo elige la cara de sello.

**Es/no es.** Las fugas en la cara de sello ocurren en los dos centros de maquinado y en todos los turnos, y aparecen en posiciones al azar alrededor de la cara. No se relacionan con un solo lote del proveedor de fundición. Eso aleja la sospecha de una sola máquina o lote y la acerca a algo de la operación de careado común a las dos máquinas.

**Ishikawa y 5 porqués.** El diagrama del equipo enumera unas 20 causas posibles, entre ellas planitud, rugosidad superficial, profundidad de la ranura del O-ring, distorsión por sujeción, residuos de refrigerante y el propio probador de fugas. Una revisión del probador con piezas patrón descarta la medición.

**Comparaciones pareadas.** En lugar de probar las 20 ideas, el equipo toma 8 carcasas con fuga y 8 buenas de los mismos días y mide en cada una la planitud, la rugosidad de la cara (Ra), la profundidad de la ranura y su ancho. Solo la rugosidad separa a los grupos:

```chart
{"type": "boxplot", "title": "Rugosidad Ra de la cara de sello, carcasas con fuga y buenas", "groups": [{"name": "Con fuga", "values": [0.77, 0.66, 0.49, 0.6, 0.58, 0.59, 0.69, 0.48]}, {"name": "Buenas", "values": [0.48, 0.33, 0.4, 0.47, 0.46, 0.36, 0.53, 0.44]}], "yLabel": "Ra (µm)"}
```

**Prueba de hipótesis.** Las carcasas con fuga promedian Ra = 0.61 µm (desviación estándar 0.098) y las buenas 0.43 µm (desviación estándar 0.066). Una [prueba t de 2 muestras](learn:two-sample-t-test) de Welch da:

```formula
t = (0.6075 − 0.4338) / √(0.0979²/8 + 0.0663²/8) = 4.15, gl = 12.3, p = 0.0013
```

El intervalo de confianza del 95% para la diferencia va de **0.083 a 0.265 µm**. La diferencia de rugosidad es real y lo bastante grande para importar.

**¿Por qué la rugosidad es alta?** Los [5 porqués](learn:five-whys), ahora con un punto de partida confirmado: la cara es rugosa porque el inserto de careado está gastado; el inserto está gastado porque se cambia cada 8 horas; el intervalo de 8 horas se fijó cuando la producción era menor, y desde una reducción del tiempo de ciclo cada inserto corta alrededor de 30% más caras por cambio. La vida del inserto nunca se convirtió a un conteo de piezas.

**Confirmación de encender y apagar.** Las caras cortadas con un inserto nuevo y con uno al final de sus 8 horas muestran otra vez la diferencia, y las fugas siguen a los insertos gastados. El equipo cambia los insertos por conteo de piezas, agrega una verificación de rugosidad al [plan de control](learn:control-plan) y actualiza el [AMEF](learn:fmea-explained).

## Cómo elegir la herramienta adecuada

- **Un evento único con una cadena clara de hechos** (un choque de máquina, una tarima mal etiquetada): 5 porqués, con evidencia en cada paso.
- **Un defecto recurrente con varios tipos**: empieza con un diagrama de Pareto y luego enfoca.
- **Un problema de variación con causa desconocida**: multi-vari y las herramientas de búsqueda de la causa dominante antes de hacer listas largas de ideas.
- **Una causa sospechosa que hay que confirmar**: una prueba de hipótesis, una prueba de encender y apagar o un experimento diseñado.
- **Una queja de cliente**: usa las herramientas dentro de un [8D](learn:8d-problem-solving), que agrega la contención y el análisis del escape.
- **Una brecha crónica de desempeño**: úsalas dentro de un proyecto [DMAIC](learn:dmaic-explained).

## Errores comunes

- **Votar la causa.** Un Ishikawa con la causa más popular encerrada en un círculo es una lista de opiniones. Confírmala con datos.
- **Quedarse en un síntoma.** "La cara de sello fuga" es el problema, no la causa.
- **Culpar a las personas.** "Error del operador" normalmente significa que el proceso hizo fácil el error. Sigue preguntando por qué.
- **Saltarse la revisión de la medición.** Un problema del instrumento puede crear un defecto que no existe.
- **Probar las ideas una por una.** Con 20 causas posibles, comparar directamente piezas buenas y malas es más rápido que 20 pruebas por separado.

## Preguntas frecuentes

### ¿Cuál es la mejor herramienta de análisis de causa raíz?

No hay una sola; cada una responde una pregunta distinta. Una secuencia práctica es Pareto para enfocar, Ishikawa y 5 porqués para generar ideas, multi-vari y comparaciones pareadas para acotarlas, y una prueba de hipótesis o de encender y apagar para confirmar.

### ¿Cuál es la diferencia entre el Ishikawa y los 5 porqués?

El Ishikawa se abre a lo ancho: enumera muchas causas posibles en varias categorías. Los 5 porqués van a lo profundo: siguen una sola cadena de causas de un evento específico. Los equipos suelen usar el Ishikawa para listar candidatas y los 5 porqués para rastrear una causa confirmada hasta su causa de sistema.

### ¿Necesito estadística para el análisis de causa raíz?

Para eventos sencillos, los hechos y la lógica muchas veces bastan. Para la variación y los defectos recurrentes se necesitan datos para distinguir las diferencias reales de la casualidad, y una prueba de hipótesis o una comparación bien diseñada es la forma más rápida de terminar el debate.

### ¿Cómo sé que encontré la verdadera causa raíz?

Cuando puedes encender y apagar el problema cambiando la causa, cuando la causa explica dónde ocurre el problema y dónde no, y cuando el problema no regresa después de la corrección.
