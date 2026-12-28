---
title: Precontrol: zonas verde, amarilla y roja y sus reglas
description: Cómo el precontrol divide la tolerancia en zonas verde, amarilla y roja, sus reglas de calificación y de muestreo de dos piezas, y cuándo conviene usarlo.
slug: precontrol
category: dominant-cause
tools: stat.dominant-cause.pre-control
related: control-charts-explained, i-mr-chart, process-capability-explained, control-plan, realistic-tolerance-parallelogram, dominant-cause-search-explained
updated: 2026-12-02
---

El **precontrol** es una forma sencilla de que un operador controle un proceso contra su especificación. La tolerancia se divide en zonas: una zona **verde** en la mitad central, zonas **amarillas** en los cuartos externos y **rojo** fuera de la especificación. El operador califica el proceso con cinco piezas verdes seguidas, luego revisa dos piezas consecutivas a intervalos regulares y sigue un conjunto corto de reglas para continuar, ajustar o detenerse. No requiere cálculos en el piso, y ese es su principal atractivo. *World Class Quality* de Keki y Adi Bhote (2.ª ed., 2000) lo presenta como el paso de control después de encontrar una causa dominante y fijar su tolerancia.

## En palabras sencillas

El Pre-Control le permite a un operador correr un proceso directo desde su tolerancia, sin cuentas en el piso. La tolerancia se pinta como un semáforo: verde en la mitad central, amarillo en los cuartos exteriores, rojo afuera. El operador arranca cuando cinco piezas seguidas salen verdes, luego revisa dos piezas a intervalos regulares y sigue unas cuantas reglas simples: seguir, ajustar o parar.

## Cuándo usarlo

- El proceso ya es capaz: su dispersión ocupa bastante menos que la tolerancia (un Cp de 1.33 o más, aproximadamente).
- Quieres un método de control que un operador aplique con un instrumento y una tarjeta de colores, sin graficar.
- La causa dominante tiene una tolerancia realista, por ejemplo de un [paralelogramo de tolerancia realista](learn:realistic-tolerance-parallelogram), y quieres mantenerla ahí.
- Las corridas son cortas, así que no hay datos suficientes para calcular límites de control antes de que termine el trabajo.

## Cómo funciona

**Zonas.** Toma los límites de especificación, LIE y LSE, y la tolerancia T = LSE − LIE.

```formula
Líneas de precontrol: LIE + T/4 y LSE − T/4
Verde: entre las dos líneas de precontrol (la mitad central de la tolerancia)
Amarillo: entre una línea de precontrol y el límite de especificación más cercano (los cuartos externos)
Rojo: fuera de los límites de especificación
```

**Calificación**, al arrancar, después de un ajuste y después de cualquier paro:

- Mide piezas consecutivas. La producción puede empezar después de **5 verdes seguidas**.
- Una amarilla reinicia la cuenta. **Dos amarillas seguidas**, o **una roja**, indican que la preparación necesita ajuste; ajusta y vuelve a calificar.

**Operación.** En cada muestreo, mide **dos piezas consecutivas**, A y B:

| A y B | Acción |
| --- | --- |
| Las dos verdes | Continúa |
| Una verde, una amarilla | Continúa |
| Las dos amarillas, del mismo lado | Ajusta el proceso hacia el centro y vuelve a calificar |
| Las dos amarillas, en lados opuestos | Detente: la variación creció. Encuentra y elimina la causa, y vuelve a calificar |
| Cualquiera roja | Detente. Corrige la causa y vuelve a calificar |

Algunas plantas miden B solo cuando A es amarilla; las decisiones son las mismas.

**Frecuencia.** Busca unos **seis pares entre ajustes**. Si el proceso suele necesitar ajuste cada 3 horas, revisa un par cada 30 minutos.

**Por qué funciona.** Para un proceso normal centrado, las zonas se traducen en probabilidades. Con T = 6σ × Cp, la zona verde abarca ±1.5σ × Cp:

| Cp | Verde | Amarillo | Probabilidad de que un par pida paro o ajuste | Probabilidad de que las primeras 5 piezas sean verdes |
| --- | --- | --- | --- | --- |
| 1.00 | 86.6% | 13.1% | 2.25% | 48.8% |
| 1.33 | 95.4% | 4.6% | 0.22% | 79.0% |
| 1.67 | 98.8% | 1.2% | 0.015% | 94.0% |
| 2.00 | 99.7% | 0.27% | 0.0007% | 98.7% |

Un proceso capaz rara vez provoca un paro falso. Un proceso con Cp cercano a 1 provoca uno cada 44 pares, más o menos, y muchas veces no logra calificar, que es la forma en que el método te dice que el proceso no es lo bastante capaz para él.

## Cómo hacerlo en StatLab

Escribe las lecturas en una columna en el orden en que se hicieron las piezas: las piezas sueltas de cada calificación y luego las dos piezas de cada muestra, una tras otra. Elige **Estadísticas › Herramientas de causa dominante › Precontrol**, escoge la columna y da los límites inferior y superior de especificación. Para una especificación unilateral da un límite y el objetivo: con solo un límite superior, la zona verde va del objetivo (0 si lo dejas vacío, como en planitud o cabeceo) a medio camino al límite; con solo un límite inferior, de medio camino hasta el objetivo. StatLab recorre las reglas por las lecturas en orden y muestra la zona de cada lectura y la decisión de cada paso (contar, calificado, reiniciar, ajustar, continuar, parar para reducir la variación, parar), los conteos, una gráfica de las lecturas sobre las bandas verde, amarilla y roja, y una tabla de probabilidades para un proceso normal centrado con Cpk de 1.00, 1.33, 1.67 y 2.00 y con la media y la desviación estándar de las propias lecturas. Cuando una señal ha terminado una corrida, cuenta los pares desde la calificación hasta cada señal y compara su promedio con seis, para decir si muestrear más o menos seguido. En la bitácora de abajo encuentra las decisiones del artículo, 4 pares entre calificar y ajustar, así que aconseja revisar un par un poco más seguido, y pone el proceso en un Cpk de 0.99, con el que un par pide actuar el 2.236% de las veces.

## Ejemplo

Una celda de torneado fabrica ejes con un diámetro de 12.00 ± 0.06 mm. La tolerancia es 0.12 mm, así que las líneas de precontrol están en 11.97 y 12.03 mm. Verde es de 11.97 a 12.03 mm, amarillo es de 11.94 a 11.97 y de 12.03 a 12.06 mm, y rojo es todo lo que quede fuera de 11.94 a 12.06 mm. La bitácora del operador en una mañana:

| Paso | Lecturas (mm) | Zonas | Decisión |
| --- | --- | --- | --- |
| Calificación | 12.036 | Amarilla | Reinicia la cuenta |
| | 12.021, 12.008, 11.992, 12.017, 12.004 | 5 verdes | Calificado, empieza la producción |
| Par de 8:00 | 12.011, 11.994 | Verde, verde | Continúa |
| Par de 8:30 | 12.019, 12.034 | Verde, amarilla | Continúa |
| Par de 9:00 | 12.025, 12.016 | Verde, verde | Continúa |
| Par de 9:30 | 12.038, 12.044 | Amarilla, amarilla (lado alto) | Ajusta la compensación de la herramienta y vuelve a calificar |
| Recalificación | 12.002, 11.996, 12.009, 11.989, 12.005 | 5 verdes | Reanuda la producción |
| Par de 10:00 | 11.998, 12.007 | Verde, verde | Continúa |

```chart
{"type": "lines", "title": "Bitácora de precontrol del diámetro del eje", "x": ["C1", "C2", "C3", "C4", "C5", "C6", "8:00 A", "8:00 B", "8:30 A", "8:30 B", "9:00 A", "9:00 B", "9:30 A", "9:30 B", "R1", "R2", "R3", "R4", "R5", "10:00 A", "10:00 B"], "series": [{"name": "Diámetro", "y": [12.036, 12.021, 12.008, 11.992, 12.017, 12.004, 12.011, 11.994, 12.019, 12.034, 12.025, 12.016, 12.038, 12.044, 12.002, 11.996, 12.009, 11.989, 12.005, 11.998, 12.007]}, {"name": "LSE", "y": [12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06]}, {"name": "Línea superior de precontrol", "y": [12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03]}, {"name": "Línea inferior de precontrol", "y": [11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97]}, {"name": "LIE", "y": [11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94]}], "xLabel": "Calificación (C), pares, recalificación (R)", "yLabel": "Diámetro (mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Las reglas atraparon el desgaste de la herramienta antes de cualquier flecha mala. El diámetro subió poco a poco toda la mañana, y a las 9:30 dos piezas seguidas salieron amarillas del lado alto, así que el operador ajustó mientras cada flecha seguía dentro de la tolerancia. Un solo amarillo, como a las 8:30, no es alarma: en un proceso bien centrado cuya dispersión llena tres cuartos de la tolerancia, cerca de una pieza de cada 22 cae ahí. Dos amarillos en lados opuestos significarían otra cosa, que la dispersión misma creció, y ningún ajuste lo arreglaría. Después de cada ajuste, cinco verdes seguidos muestran que funcionó.

### Los detalles

- **Las reglas atraparon la deriva antes de una pieza mala.** El diámetro fue subiendo durante la mañana conforme se gastaba la herramienta. Dos amarillas del mismo lado a las 9:30 provocaron un ajuste cuando todas las piezas seguían dentro de especificación.
- **Una sola amarilla no es una alarma.** A las 8:30 una pieza fue amarilla y su pareja verde. En un proceso centrado con Cp = 1.33, cerca de una pieza de cada 22 es amarilla, así que una amarilla aislada es de esperarse de vez en cuando, y la producción continuó.
- **Amarillas opuestas significan otra cosa.** Si el par de las 9:30 hubiera sido 11.95 y 12.05 mm, ninguna compensación lo arreglaría. La dispersión misma habría crecido, y habría que encontrar la causa (un inserto flojo, un rodamiento gastado).
- **La recalificación reinicia el reloj.** Después de cada ajuste, cinco verdes seguidas muestran que el ajuste funcionó.

## Errores comunes

- **Usar precontrol en un proceso no capaz.** Con Cp menor a 1.1, aproximadamente, las amarillas son frecuentes, el proceso se detiene seguido sin una causa real y los operadores aprenden a ignorar las reglas. Mejora primero la capacidad.
- **Saltarse la recalificación.** Ajustar y seguir sin cinco verdes significa que no sabes si el ajuste fue correcto.
- **Tomarlo como control estadístico.** El precontrol juzga piezas contra la especificación. No te dice si el proceso es estable, y puede no ver un desplazamiento que se queda dentro de la zona verde. Donde necesites entender el comportamiento del proceso, usa una gráfica de control como la [gráfica I-MR](learn:i-mr-chart).
- **Muestrear muy poco.** Con menos de unos seis pares entre ajustes, una deriva puede llegar a la zona roja entre revisiones.

## Preguntas frecuentes

### ¿Qué diferencia hay entre el precontrol y una gráfica de control?

Una [gráfica de control](learn:control-charts-explained) compara el proceso con su propio comportamiento pasado, con límites calculados a partir de datos, y señala cualquier cambio. El precontrol compara piezas individuales con zonas fijadas a partir de la especificación, y solo señala cuando el proceso amenaza con hacer piezas fuera de especificación. El precontrol es más sencillo; la gráfica de control dice más sobre el proceso.

### ¿Por qué las zonas son un cuarto de la tolerancia?

La zona verde cubre la mitad central de la tolerancia. En un proceso capaz y centrado, casi todas las piezas caen ahí, así que una amarilla es poco común y dos seguidas son lo bastante raras para actuar.

### ¿Y si mi especificación es unilateral?

Una adaptación común pone una sola línea de precontrol a la mitad entre el límite de especificación y el objetivo (o el mejor valor alcanzable), con verde del lado seguro, amarillo entre la línea y el límite, y rojo más allá del límite. Indica la regla que usas en el plan de control.

### ¿Cada cuánto debo muestrear?

Unos seis pares entre ajustes, en promedio. Empieza con una estimación basada en la experiencia y luego alarga o acorta el intervalo conforme aprendas cada cuánto necesita ajuste el proceso.
