---
title: Variación por causas comunes y causas especiales, con ejemplos
description: La diferencia entre variación por causas comunes y por causas especiales, cómo las separa una gráfica de control y por qué cada una pide una respuesta distinta.
slug: causas-comunes-y-causas-especiales
category: spc
tools:
related: what-is-spc, special-cause-tests, control-charts-explained, how-spc-improves-manufacturing, i-mr-chart
updated: 2026-12-02
---

**La variación por causas comunes es la variación natural y cotidiana que forma parte de un proceso: muchas fuentes pequeñas que juntas producen una dispersión estable y predecible. La variación por causas especiales viene de una fuente específica que normalmente no forma parte del proceso, como una herramienta rota o un lote malo de material, y vuelve impredecibles los resultados.** Una gráfica de control las distingue. La diferencia importa porque las dos piden respuestas opuestas: una causa especial deben encontrarla y eliminarla las personas más cercanas al proceso, mientras que la variación por causas comunes solo se reduce cambiando el proceso mismo.

## En palabras sencillas

Todo proceso varía un poco: no hay dos piezas exactamente iguales. La mayor parte de esa variación es por causas comunes, muchas fuentes pequeñas de todos los días que juntas dan una dispersión estable y predecible, como las pequeñas diferencias en tu trayecto al trabajo de un día a otro. La variación por causas especiales viene de algo específico y fuera de lo común, como una llanta ponchada: una herramienta rota o un lote malo de material. Una gráfica de control, que grafica los valores en el orden en que se tomaron, distingue las dos, y piden respuestas opuestas: busca y elimina una causa especial, pero deja el proceso en paz cuando solo ves variación por causas comunes, porque ajustarlo por ella solo empeora las cosas.

## Variación por causas comunes

Todo proceso la tiene. Piensa en las decenas de influencias pequeñas sobre un diámetro maquinado: pequeñas diferencias en la dureza de la barra, el juego de los baleros del husillo, la temperatura del refrigerante, la carga de viruta, la forma en que la pieza asienta en la boquilla, la repetibilidad del instrumento. Ninguna importa mucho por sí sola, actúan todo el tiempo, y su efecto combinado es una dispersión que se ve igual de un día a otro.

Señales de variación por causas comunes:

- Los puntos se quedan dentro de los límites de control y no muestran patrones.
- La dispersión es más o menos la misma de una hora a otra y de un turno a otro.
- No puedes señalar un resultado individual y decir qué lo hizo diferente, porque nada lo hizo.

Shewhart las llamó **causas aleatorias** (*chance causes*); el término de Deming, **causas comunes**, subraya que son comunes a todos los resultados que produce el proceso.

## Variación por causas especiales

Una causa especial, que Shewhart llamó **causa asignable**, es algo específico que ocurre en un momento dado y cambia los resultados. Ejemplos:

- Un inserto de corte se despostilla y el acabado superficial cambia de golpe.
- El martes llega un lote nuevo de resina con distinto índice de fluidez.
- Un técnico captura un ajuste equivocado después de un cambio de modelo.
- Un instrumento se cae y a partir de ahí lee 0.02 mm de más.
- El aire acondicionado falla en una tarde calurosa.

Señales de variación por causas especiales:

- Un punto fuera de los límites de control, o uno de los [patrones](learn:special-cause-tests) como una corrida larga de un lado de la línea central o una tendencia sostenida.
- Un salto repentino, una deriva o un ciclo que coincide con algo de la planta (turnos, lotes, mantenimiento).
- Resultados que puedes relacionar con un evento cuando preguntas "¿qué fue diferente en ese momento?".

## Lado a lado

| | Causa común | Causa especial |
| --- | --- | --- |
| Origen | Muchas influencias pequeñas, siempre presentes | Un evento o condición específica e identificable |
| En una gráfica de control | Puntos dentro de los límites, sin patrones | Puntos fuera de los límites o un patrón no aleatorio |
| Predictibilidad | Estable y predecible | Impredecible mientras está presente |
| Quién suele actuar | La dirección, cambiando el sistema (equipo, material, método, diseño) | Operadores, técnicos e ingenieros cercanos al proceso |
| Respuesta correcta | Estudiar todo el proceso; reducir la variación con proyectos de mejora | Encontrar la causa, eliminarla y evitar que regrese |
| Respuesta equivocada | Reaccionar a puntos individuales | Ignorar la señal o tratarla como ruido |

## Por qué importa la diferencia: dos errores opuestos

**Error 1: tratar la variación por causas comunes como especial.** Una lectura sale un poco alta, así que alguien ajusta la máquina, convoca a una junta o culpa al operador. Nada específico causó esa lectura, así que la acción no corrige nada. Peor aún, ajustar un proceso estable en respuesta al ruido aumenta su variación. Deming llamó a esto sobreajuste; el artículo sobre [cómo el SPC mejora la manufactura](learn:how-spc-improves-manufacturing) muestra con datos simulados cómo ajustar después de cada pieza hace la dispersión alrededor de un 40% mayor.

**Error 2: tratar la variación por causas especiales como común.** Un cambio real pasa desapercibido porque "el proceso siempre varía un poco". La causa sigue ahí, las piezas malas se acumulan y, para cuando el problema es evidente, el rastro ya se enfrió.

No puedes evitar por completo ambos errores; reducir uno aumenta el otro. Los límites a tres sigma de Shewhart son un equilibrio deliberado: falsas alarmas lo bastante raras para que la gente confíe en la gráfica, y una detección de cambios reales lo bastante rápida para ser útil.

## Cómo las distingue una gráfica de control

Una [gráfica de control](learn:control-charts-explained) calcula sus límites con la variación de corto plazo: dentro de subgrupos pequeños o entre valores individuales consecutivos. Esa variación de corto plazo es, por diseño, solo variación por causas comunes. Por eso los límites muestran hasta dónde se mueve el proceso por sí solo. Un punto fuera de ellos, o un patrón que sería muy improbable solo con causas comunes, es evidencia de que algo más está actuando.

## Ejemplo: espesor de película de pintura

Una línea de pintura aplica un recubrimiento con una especificación de 50 a 70 µm. Una vez por hora, un inspector mide el espesor de película en un panel de prueba. Estas son 20 horas, en µm:

| Horas | Espesor de película (µm) |
| --- | --- |
| 1 a 10 | 59, 58, 57, 52, 58, 60, 61, 57, 64, 63 |
| 11 a 20 | 57, 58, 60, 57, 59, 61, 47, 57, 57, 57 |

En la hora 9 el panel mide 64 µm, el valor más alto hasta ese momento. El supervisor quiere que el pintor baje el flujo. Antes de que alguien toque la pistola, el equipo grafica una [gráfica I-MR](learn:i-mr-chart).

- Media de los 20 valores: x̄ = 1,159 / 20 = **57.95 µm**.
- Los 19 rangos móviles suman 68, así que MR̄ = 68 / 19 = **3.579 µm**.
- Desviación estándar de corto plazo: σ̂ = MR̄ / 1.128 = **3.173 µm**.
- Límites: 57.95 ± 3 × 3.173, lo que da **48.43 y 67.47 µm**. El límite superior de la gráfica de rango móvil es 3.267 × 3.579 = 11.69 µm.

```chart
{"type": "control", "title": "Gráfica de individuos del espesor de película de pintura", "y": [59, 58, 57, 52, 58, 60, 61, 57, 64, 63, 57, 58, 60, 57, 59, 61, 47, 57, 57, 57], "center": 57.95, "ucl": 67.47, "lcl": 48.43, "xLabel": "Hora", "yLabel": "Espesor de película (µm)"}
```

**La hora 9 es variación por causas comunes.** Con 64 µm está bien dentro de los límites y no forma parte de ningún patrón. Bajar el flujo habría sido sobreajuste: los siguientes paneles habrían salido más delgados sin razón, y quizá alguien después lo habría vuelto a subir.

**La hora 17 es una causa especial.** Con 47 µm está abajo del límite inferior, y entre sus rangos móviles (14 y 10 µm) hay uno arriba del límite de rango móvil de 11.69 µm. También está abajo de la especificación de 50 µm. El pintor encontró una boquilla de aspersión parcialmente tapada, la limpió y la hora 18 regresó a 57 µm.

Al quitar la hora 17 como causa especial explicada, los 19 valores restantes dan una media de 58.53 µm, MR̄ = 2.667 µm y límites de 51.43 y 65.62 µm. La hora 9 sigue dentro de ellos. Observa cómo una sola causa especial había ensanchado los límites originales: por eso conviene recalcular los límites después de encontrar y eliminar una causa asignable.

## Qué hacer con cada una

Ante una **causa especial**:

1. Reacciona rápido, mientras el rastro está fresco.
2. Encuentra la causa: revisa qué cambió en material, máquina, método, personas, medición y medio ambiente.
3. Corrígela y contén el producto sospechoso.
4. Evita que se repita: un dispositivo a prueba de error, una revisión de mantenimiento, un mejor procedimiento.
5. Registra la señal, la causa y la corrección junto a la gráfica.

Ante una **variación por causas comunes** demasiado grande para la especificación:

1. Deja de perseguir puntos individuales.
2. Estudia el proceso como un todo: ¿qué fuentes aportan más? Una [gráfica multi-vari](learn:multi-vari-chart) separa la variación en familias dentro de la pieza, de pieza a pieza y de tiempo a tiempo, y la [búsqueda de la causa dominante](learn:dominant-cause-search-explained) acota las fuentes.
3. Cambia el sistema: equipo, materiales, parámetros o diseño, por lo general con un proyecto como [DMAIC](learn:dmaic-explained), y confirma el cambio con datos.

## Ideas equivocadas comunes

- **"Especial" no significa "malo".** Un punto abajo del límite inferior en una gráfica de defectos, o una caída repentina de la variación, también es una causa especial. Averigua qué pasó y trata de conservarlo.
- **"Común" no significa "aceptable".** Un proceso estable puede producir 5% de desperdicio. La estabilidad solo significa que ese desperdicio es predecible.
- **Fuera de especificación no es lo mismo que fuera de control.** Una pieza puede fallar la especificación por variación por causas comunes, y una causa especial puede aparecer cuando todas las piezas siguen dentro de especificación.
- **Una causa no es especial porque alguien pueda nombrarla.** Los operadores cambian cada turno, y eso forma parte del sistema a menos que la gráfica muestre una diferencia entre ellos.

## Preguntas frecuentes

### ¿Se puede eliminar la variación por causas comunes?

No, solo reducirla. Todo proceso tiene algo de variación de muchas fuentes pequeñas. Mejor equipo, materiales y métodos la achican, pero siempre queda algo.

### ¿El error del operador es una causa común o especial?

Depende. Un error único, como capturar un ajuste equivocado, es una causa especial. Los errores pequeños y frecuentes que vienen de instrucciones confusas, mala iluminación o un diseño fácil de ensamblar mal forman parte del sistema, así que son causas comunes que la dirección debe atender.

### ¿Cómo sé si mi proceso tiene solo variación por causas comunes?

Grafícalo en una gráfica de control con límites basados en la variación de corto plazo, con 20 a 25 subgrupos o 20 a 30 valores individuales. Si ningún punto está fuera de los límites y las [pruebas de causas especiales](learn:special-cause-tests) no encuentran patrones, el proceso se comporta como si solo hubiera causas comunes.

### ¿Quién debe actuar ante las causas especiales?

Por lo general, quienes operan el proceso, porque están más cerca y pueden actuar rápido. El [plan de reacción](learn:control-plan) de cada gráfica debe decir quién hace qué cuando da una señal y cuándo escalar.
