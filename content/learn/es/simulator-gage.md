---
title: Simulador de instrumento: practica estudios R&R y linealidad
description: Mide pernos virtuales con un instrumento que esconde sus fallas, haz un estudio R&R en StatLab y compara su respuesta con la verdad. Ejercicio guiado.
slug: simulador-instrumento-de-medicion
category: msa
tools: help.simulators
related: gage-rr-crossed, gage-linearity-and-bias, measurement-system-analysis-explained, gage-study-worksheet, simulator-machining-line, simulator-catapult
updated: 2026-12-25
---

El **simulador del instrumento de medición** te da unos pernos, unas personas y un instrumento del que no sabes mucho. Tú eliges cuántos pernos, personas y repeticiones; StatLab toma las lecturas y las escribe en tu hoja de trabajo; tú haces el estudio con el comando de siempre. Después el simulador hace lo que ningún instrumento real puede. Te dice el tamaño verdadero de los pernos y los hábitos de cada persona, para que veas qué tan cerca quedó tu estudio.

## En palabras sencillas

Imagina que te pesas tres veces y salen tres números. Tú no cambiaste, así que la diferencia es de la báscula. Ahora pide a un amigo que lea la aguja: se para a un lado y lee un poco más. Y la báscula misma puede marcar dos kilos de más a todos, cosa que repetir nunca te va a decir.

Todo instrumento en una planta tiene estos tres problemas: su propia dispersión, las personas y un error que es igual cada vez. Un estudio del sistema de medición separa los dos primeros. El tercero necesita algo cuyo tamaño ya conozcas. En este simulador te encuentras con los tres, das tu mejor juicio y luego levantas la tapa y miras.

## Cuándo usarlo

- Antes de tu primer estudio real, para aprender cómo se ven sus números cuando sabes la respuesta correcta.
- Para ver qué tan lejos de la verdad puede quedar un estudio con 2 personas, o con 5 pernos, antes de decidir el tamaño del tuyo.
- En clase: con el mismo número de proceso, todos tienen el mismo instrumento, los mismos pernos y las mismas personas.

## Cómo funciona

Abre Ayuda › Simuladores y elige Instrumento de medición. Una lectura es

```formula
y = x + b + λ(x − 25) + o(j) + σ·f(j)·z
```

redondeada al paso del instrumento. x es el tamaño verdadero del perno, b el error que tienen todos, λ cómo cambia ese error con el tamaño, o(j) lo que agrega la persona j y f(j) cuánto más o menos se dispersa esa persona, y z es un valor de la normal estándar. Los tamaños de los pernos se dispersan 0.018 mm alrededor de 25.000 mm, y el plano acepta de 24.940 a 25.060 mm.

| Instrumento | Dispersión σ (mm) | Personas, hábito típico (mm) | Paso más pequeño (mm) |
| --- | --- | --- | --- |
| Bueno | 0.0010 a 0.0014 | 0.0004 | 0.001 |
| Regular | 0.0024 a 0.0030 | 0.0018 | 0.001 |
| Malo, gastado | 0.0065 a 0.0080 | 0.0020 | 0.005 |
| Malo, lo sostienen distinto | 0.0026 a 0.0034 | 0.0080 | 0.001 |

Todo instrumento tiene además un error de 0.001 a 0.006 mm para todos y una pendiente de hasta 0.08. Si entregas los pernos en orden en vez de revueltos, las personas recuerdan: cada lectura posterior se acerca seis décimas del camino a la primera de esa persona.

## Ejemplo

Síguelo en tu pantalla; los números salen iguales.

1. Abre Ayuda › Simuladores › Instrumento de medición. Escribe el número de proceso **14**, deja **Que decida el número** y elige el estudio R&R con 10 pernos, 3 personas y 3 veces cada uno, en orden aleatorio. Presiona **Medir**: 90 lecturas entran en las columnas Perno, Persona, Vez y Lectura.
2. Corre Estadísticas › Herramientas de calidad › Estudio del sistema de medición › R&R del sistema de medición (cruzado), con Perno como piezas, Persona como operadores y Lectura como medición. Los límites son 24.94 y 25.06.
3. Anota qué harías: quedarte con el instrumento, entrenar a las personas o comprar otro.
4. Presiona **Terminar y mostrar la verdad**.
5. Presiona **Otra corrida**, deja el número de proceso 14 y elige los **Pernos patrón**. Ana lee diez veces cada uno de cinco pernos de tamaño conocido. Corre Linealidad y sesgo del sistema de medición, con los tamaños patrón como referencia.

| Fuente | Desv. est. (mm) | %Var. del estudio | %Tolerancia |
| --- | --- | --- | --- |
| R&R total | 0.00559 | 32.94 | 27.97 |
| Repetibilidad | 0.00277 | 16.29 | 13.83 |
| Reproducibilidad | 0.00486 | 28.63 | 24.31 |
| Perno | 0.01604 | 94.42 | 80.18 |

## Cómo interpretar los resultados

### En palabras sencillas

La dispersión del instrumento es como un tercio de la dispersión de todas las lecturas, 32.94 por ciento. El consejo usual es actuar arriba de 30, así que este instrumento no basta para separar estos pernos. La verdad, 32.3 por ciento, dice lo mismo.

Ahora mira de dónde viene la dispersión. El instrumento se repite bien. Son las personas las que difieren, y la mayor diferencia es de una: Bruno lee 0.008 milímetros más alto que los otros dos. Un instrumento nuevo habría costado dinero sin cambiar nada. Una sola forma acordada de sostener este arregla casi todo.

Luego la sorpresa. El instrumento también lee de más a todos, unos 0.006 milímetros en promedio, y el estudio nunca lo mencionó. No podía, porque solo compara lecturas entre sí. Los pernos patrón lo muestran: en manos de Ana las lecturas quedan 0.0032 milímetros arriba en promedio, y más lejos en los pernos pequeños que en los grandes.

### Los detalles

La interacción entre pernos y personas tiene p = 0.436, así que se une al error, cuyo cuadrado medio descansa en 78 grados de libertad. El simulador no tiene interacción, de modo que un estudio que encuentra una encontró azar. El número de categorías distintas es 4, por debajo de las 5 usuales.

Las desviaciones estándar verdaderas son 0.00298 mm de repetibilidad, 0.00453 mm de reproducibilidad y 0.01589 mm de los pernos. Con tres personas la reproducibilidad descansa en solo 2 grados de libertad, así que espera que esa estimación sea la que más se mueva de un número de proceso a otro.

En el estudio de linealidad el sesgo baja de 0.00452 mm en 24.94 a 0.00192 mm en 25.06 sobre la recta ajustada. La pendiente es −0.02167 con p = 0.046, contra una λ verdadera de −0.0235. El sesgo promedio de 0.00322 mm tiene p < 0.001; su valor verdadero en manos de Ana es 0.00419 mm.

## Errores comunes

- **Creer que un buen R&R significa lecturas correctas.** Dice que las personas y las repeticiones coinciden entre sí. Pueden coincidir en el número equivocado.
- **Comprar un instrumento antes de preguntar de dónde viene la dispersión.** Cuando la reproducibilidad es la parte mayor, lo que necesita trabajo es el método, no el instrumento.
- **Medir los pernos en orden.** Las personas recuerdan, y el instrumento parece mejor de lo que es. Corre el mismo número de las dos formas y compara la repetibilidad.
- **Tomar un estudio como la última palabra.** Cambia el número de proceso varias veces y mira cuánto se mueve el porcentaje con el mismo tipo de instrumento.

## Preguntas frecuentes

### ¿Por qué mi estudio difiere de la verdad?

Porque descansa en una muestra: 90 lecturas, 10 pernos, 3 personas. El 32.94% del estudio contra el 32.3% verdadero quedó cerca. Con menos personas la distancia suele ser mucho mayor, y el simulador es un buen lugar para verlo.

### ¿Qué instrumento me va a tocar?

Si dejas que decida el número, el número de proceso elige uno bueno, regular o malo. También puedes elegir tú, para ver cómo se ve cada uno en un estudio.

### ¿Puedo usar otros comandos con las mismas lecturas?

Sí. Las lecturas son columnas comunes. Prueba primero la [gráfica de corridas del sistema de medición](learn:gage-run-chart), para ver las lecturas de Bruno por encima de las demás, y [EMP](learn:emp-crossed) para otra forma de juzgar los mismos datos.
