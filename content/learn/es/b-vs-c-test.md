---
title: Prueba B vs C: demuestra una mejora con 3 y 3 unidades
description: Cómo la prueba B vs C confirma que un proceso mejor supera al actual con solo 3 unidades de cada uno, por qué el riesgo es 1 en 20 y cómo hacerla bien.
slug: prueba-b-vs-c
category: dominant-cause
tools: stat.dominant-cause.b-vs-c
related: tukey-end-count-test, mann-whitney-test, two-sample-t-test, variables-search, dominant-cause-search-explained, hypothesis-testing-explained
updated: 2026-12-24
---

La **prueba B vs C** comprueba si un proceso o diseño propuesto como **mejor** (B, del inglés *better*) realmente supera al **actual** (C, del inglés *current*), con muy pocas unidades. En su forma básica haces 3 unidades con B y 3 con C, en orden aleatorio, y ordenas las seis por la salida. Si las tres unidades B quedan mejor que las tres C, la probabilidad de que eso pasara por suerte es de 1 en 20, así que puedes afirmar la mejora con 95% de confianza. Es el paso de confirmación de una [búsqueda de causa dominante](learn:dominant-cause-search-explained), como la describen Keki y Adi Bhote en *World Class Quality* (2.ª ed., 2000).

## En palabras sencillas

Cambiaste algo y crees que ahora el proceso es mejor. ¿Con qué tan pocas piezas lo puedes demostrar? La prueba B contra C hace 3 piezas de la forma nueva, B, y 3 de la forma actual, C, en orden revuelto, y luego ordena las seis de la mejor a la peor. Si las tres piezas B ocupan los tres mejores lugares, el cambio funciona: si las dos formas fueran en realidad iguales, ese orden saldría por suerte solo una vez de cada 20 intentos. Te dice que B es mejor, no por cuánto.

## Cuándo usarla

- Encontraste una causa probable y una solución, y quieres una prueba antes de cambiar el proceso o el diseño.
- Las unidades son caras, lentas o destructivas de probar, así que una comparación grande no es práctica.
- Quieres comprobar que un cambio hecho por costo o comodidad no empeoró las cosas (con B como la forma nueva y más barata).
- Necesitas una prueba que cualquiera pueda seguir en un pizarrón, sin supuestos sobre la distribución.

## Cómo funciona

1. **Decide la dirección de antemano.** Indica hacia dónde va "mejor" (menos deformación, más resistencia) antes de ver cualquier dato.
2. **Fabrica las unidades en orden aleatorio.** Intercala unidades B y C, por ejemplo sacando el orden de un sombrero, para que una deriva del proceso durante la prueba no favorezca a ningún lado.
3. **Mide y ordena todas las unidades juntas** de la mejor a la peor.
4. **Cuenta los acomodos.** Si B y C son en realidad iguales, todas las formas de repartir los seis lugares entre tres unidades B y tres C son igual de probables. Hay C(6, 3) = 20 formas, y exactamente una pone las tres B arriba:

```formula
P(todas las B mejores que todas las C, por azar) = 1 / C(nB + nC, nB) = 1 / C(6, 3) = 1/20 = 0.05
```

5. **Decide.** Si cada B supera a cada C, concluye que B es mejor con 95% de confianza. Si no, la prueba no demuestra una mejora.

Otros tamaños de muestra funcionan igual. Cuando cada B debe superar a cada C:

| Unidades B | Unidades C | Probabilidad por azar |
| --- | --- | --- |
| 1 | 19 | 0.050 |
| 2 | 5 | 0.048 |
| 2 | 6 | 0.036 |
| 3 | 3 | 0.050 |
| 3 | 4 | 0.029 |
| 4 | 4 | 0.014 |
| 5 | 5 | 0.004 |

La línea "1 B y 19 C" es útil cuando ya existen datos de C: una unidad nueva que supera a 19 unidades actuales da la misma confianza del 95%. Las muestras más grandes también permiten cierto traslape entre B y C; entonces usa un conteo de extremos (consulta la [prueba de conteo de extremos de Tukey](learn:tukey-end-count-test)) o una [prueba de Mann-Whitney](learn:mann-whitney-test).

## Cómo hacerlo en StatLab

1. Pon los resultados de las unidades B en una columna y los de las C en otra (lo usual es 3 y 3; hasta 100 unidades en total).
2. Elige **Estadísticas › Herramientas de causa dominante › Prueba B vs C…**, elige la columna de B y la de C, y di si los valores mejores son los **más altos** o los **más bajos**.
3. StatLab ordena todas las unidades juntas y dice si cada B le gana a cada C. Si es así, la probabilidad de que ocurra por azar es 1/C(n_B + n_C, n_B): 1/20 = 0.05 para 3 y 3, 1/70 para 4 y 4. Si los grupos se traslapan, da la prueba exacta unilateral de Mann-Whitney de la suma de rangos de B en la dirección mejor, con los empates en su rango promedio.
4. También da la distancia entre la peor B y la mejor C (en la dirección mejor) y la diferencia entre sus medianas, con una gráfica de las unidades en orden de rango.

## Ejemplo

Una planta moldea un panel plano grande que se deforma demasiado después de expulsarlo. Una [búsqueda de variables](learn:variables-search) apuntó a un enfriamiento disparejo, y el fabricante de moldes construyó un nuevo inserto de enfriamiento. El ingeniero corre 3 paneles con el inserto nuevo (B) y 3 con el actual (C), en el orden aleatorio C, B, B, C, B, C, y mide la deformación después de 24 horas (menos es mejor):

| Orden de corrida | Proceso | Deformación (mm) |
| --- | --- | --- |
| 1 | C | 0.71 |
| 2 | B | 0.42 |
| 3 | B | 0.38 |
| 4 | C | 0.66 |
| 5 | B | 0.45 |
| 6 | C | 0.80 |

Ordenadas de la mejor a la peor: 0.38 (B), 0.42 (B), 0.45 (B), 0.66 (C), 0.71 (C), 0.80 (C). Los tres paneles B superan a los tres paneles C.

```chart
{"type": "boxplot", "title": "Deformación del panel con el inserto nuevo (B) y el actual (C)", "groups": [{"name": "B (inserto nuevo)", "values": [0.42, 0.38, 0.45]}, {"name": "C (actual)", "values": [0.71, 0.66, 0.80]}], "yLabel": "Deformación (mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Los tres paneles hechos con el inserto nuevo se alabearon menos que los tres hechos con el actual: 0.38, 0.42 y 0.45 mm contra 0.66, 0.71 y 0.80 mm. Si el inserto no hiciera diferencia, una separación tan limpia saldría por suerte solo una vez de cada 20 intentos, así que los datos dan buenas razones para concluir que el inserto ayuda. Tres paneles por lado dicen poco sobre el tamaño de la ganancia, cerca de 0.29 mm aquí, así que mide más paneles de producción si el tamaño importa, y compáralos con la especificación, no solo con el inserto anterior.

### Los detalles

- **La mejora queda confirmada.** El orden que se obtuvo es el único acomodo de 20 que favorece por completo a B. El riesgo de afirmar una mejora que no existe es de 5%.
- **La prueba dice "mejor", no "cuánto mejor".** Las medianas son 0.42 y 0.71 mm, una diferencia de 0.29 mm en esta muestra. Con tres unidades por lado, esa estimación es aproximada. Si el tamaño de la ganancia importa, por ejemplo para cumplir una especificación, mide más unidades de producción después del cambio.
- **Compara la diferencia con lo que importa.** Una mejora real pero diminuta puede no justificar un inserto nuevo. Compara los resultados de B con la especificación o el objetivo, no solo con C.
- **Mantén honesta la dirección.** El 5% aplica porque "menos es mejor" se decidió antes. Si hubieras aceptado un resultado en cualquier dirección, la probabilidad se duplica a 10%.

## Errores comunes

- **Correr primero todas las unidades B.** Si B se hace en la mañana y C en la tarde, un efecto de calentamiento o un cambio de material puede producir el orden. Aleatoriza.
- **Elegir la dirección después de ver los datos.** Eso convierte un riesgo de 5% en uno de 10% sin que nadie lo note.
- **Repetir la prueba hasta que pase.** Correr tres pares más después de una prueba fallida, y detenerse cuando un conjunto gana, infla el riesgo muy por encima de 5%. Decide el plan antes de la primera unidad.
- **Usar unidades que no son típicas.** Unidades C escogidas de un mal día, o unidades B armadas con cuidado especial, prueban la selección, no los procesos. Fabrica ambas en condiciones normales.
- **Tomar una prueba fallida como prueba de que no hay efecto.** Con 3 y 3, una mejora moderada muchas veces no logra un orden perfecto. Una B vs C fallida significa "no demostrado", no "no hay diferencia".

## Preguntas frecuentes

### ¿Por qué la confianza es de 95% con solo seis unidades?

Porque la prueba pide un resultado extremo. Si B y C fueran iguales, las 20 formas de colocar tres unidades B entre seis lugares serían igual de probables, y solo una tiene todas las B arriba. Ver ese acomodo tiene una probabilidad de 1/20 = 0.05 por suerte.

### ¿La prueba B vs C es una prueba estadística de verdad?

Sí. Es el caso más extremo de la prueba exacta de suma de rangos (Mann-Whitney): con 3 y 3 unidades, una separación completa da un valor p exacto unilateral de 0.05. No necesita ningún supuesto sobre la forma de la distribución.

### ¿Puedo usar más de tres unidades de cada una?

Sí, y ganas flexibilidad. Con 4 B y 4 C, una separación completa tiene una probabilidad de 1/70 = 0.014. Con grupos más grandes puedes permitir cierto traslape y juzgar el resultado con un conteo de extremos o una [prueba de Mann-Whitney](learn:mann-whitney-test).

### ¿Y si una unidad C supera a una unidad B?

Con 3 y 3, la prueba no se pasa con 95% de confianza. Revisa los datos: si el traslape viene de una unidad rara, investígala y luego repite la prueba con un conjunto nuevo y aleatorizado, en lugar de descartar la unidad.
