---
title: Simulador de maquinado: practica gráficas de control
description: Una corrida guiada en el torno virtual de StatLab: toma muestras de ejes, grafícalas, para cuando la gráfica lo diga y mira qué causa ajustar de más.
slug: simulador-linea-de-maquinado
category: spc
tools: help.simulators
related: control-charts-explained, xbar-r-chart, common-vs-special-cause-variation, special-cause-tests, simulator-gage, simulator-catapult
updated: 2026-12-25
---

El **simulador de la línea de maquinado** es un torno virtual que hace un eje por minuto durante dos turnos. Tú tomas muestras, StatLab las escribe en tu hoja de trabajo y las graficas con los mismos comandos que usarías en el trabajo. En algún momento puede fallar algo: un inserto se despostilla, una herramienta se desgasta, el segundo turno ajusta el torno a su manera. Tú decides cuándo parar a buscar. Al final el simulador te dice qué pasó en realidad y cuántos ejes malos costaron o evitaron tus decisiones.

## En palabras sencillas

Piensa en aprender a manejar en una pista cerrada: el coche es lo bastante real para enseñarte y nadie sale lastimado. Esta es una pista cerrada para manejar una máquina. El torno hace ejes que son todos un poco distintos, como cualquier máquina real. Casi siempre esas diferencias no significan nada, y tocar la máquina solo empeora las cosas. De vez en cuando algo sí cambia, y cada minuto de espera hace más ejes malos.

La habilidad está en distinguir una cosa de la otra. Una gráfica de control lo hace: dibuja tus muestras en orden entre dos líneas, los límites de control, que marcan hasta dónde se mueven las muestras en un día ordinario, cuando nada ha cambiado. Mientras los puntos queden entre las líneas, deja la máquina en paz. Cuando un punto cruza una línea, para y busca la razón.

## Cuándo usarlo

- Antes de poner tu primera gráfica de control en una máquina real, para cometer los errores donde no cuestan.
- En clase: da a todos el mismo número de proceso y todos encuentran el mismo torno. Lo que cambia es lo que hizo cada quien.
- Para resolver la discusión de ajustar después de cada muestra: corre dos veces el mismo número de proceso, una de cada forma, y compara.

## Cómo funciona

Abre Ayuda › Simuladores y elige Línea de maquinado. El número de proceso fija todo lo que está escondido, hasta la suerte de cada eje, así que el mismo número da siempre el mismo proceso. Cada eje sale como

```formula
x(i) = 20 + ajuste + Σ causas(i) + σ·z(i)
```

en milímetros, redondeado a un micrómetro. σ queda entre 0.0055 y 0.0070 mm según el número de proceso, z(i) es un valor de la normal estándar y el plano pide de 19.975 a 20.025 mm. El ajuste es el que tú pones.

| Causa | Qué hace | Fácil | Medio | Difícil |
| --- | --- | --- | --- | --- |
| Preparación, inserto despostillado o segundo turno | Mueve todos los ejes desde ahí | 2.5 a 3.5σ | 1.5 a 2.5σ | 0.8 a 1.5σ |
| Desgaste de la herramienta | Suma más con cada eje, por cada 100 ejes | 1 a 1.3σ | 0.5 a 0.8σ | 0.25 a 0.4σ |
| Lote nuevo de material | Multiplica la dispersión | 2.2 a 2.6 | 1.7 a 2 | 1.4 a 1.6 |
| Cuántas en una corrida | | 1 | 1 o 2 | 0 a 3 |

Parar toma 15 minutos. Si algo está mal, lo encuentras y queda corregido; si no hay nada, perdiste un cuarto de hora.

## Ejemplo

Sigue esta corrida en tu pantalla. Todos los números de abajo salen iguales en la tuya.

1. Abre Ayuda › Simuladores › Línea de maquinado. Escribe el número de proceso **51**, elige **Medio**, 5 ejes en cada muestra y una muestra cada 20 ejes. Presiona Empezar.
2. Presiona **Siguientes 5 muestras** cinco veces. La columna Diámetro se llena con 125 ejes.
3. Grafícalos: Estadísticas › Gráficas de control › Gráficas de variables para subgrupos › Gráfica Xbarra-R, con Diámetro como datos y la columna Muestra como subgrupos. En los valores conocidos, da la media 20, porque ahí debe correr el torno.
4. Toma una muestra a la vez y mira la gráfica después de cada una. Se vuelve a dibujar sola.
5. Cuando un punto cruce un límite, presiona **Parar y buscar una causa**. Luego toma las muestras que faltan y presiona **Terminar y mostrar la verdad**.

```chart
{"type": "control", "title": "Gráfica Xbarra de las primeras 28 muestras del proceso 51", "y": [20.0032, 20.0074, 19.9944, 19.9960, 19.9970, 20.0002, 19.9984, 20.0004, 20.0010, 20.0018, 20.0072, 20.0020, 19.9944, 19.9976, 19.9960, 19.9994, 19.9948, 20.0070, 20.0008, 19.9982, 19.9988, 20.0046, 19.9970, 20.0058, 20.0022, 20.0022, 20.0044, 20.0108], "center": 20, "ucl": 20.00962, "lcl": 19.99038, "xLabel": "Muestra", "yLabel": "Diámetro medio (mm)"}
```

Ahora la otra lección. Empieza una corrida nueva con el número de proceso **3**, **Difícil**, 1 eje en cada muestra y una muestra cada 10 ejes. Marca **Corregir el ajuste después de cada muestra por todo lo que se desvió**, toma muestras hasta que acaben los turnos y mira la verdad.

## Cómo interpretar los resultados

### En palabras sencillas

Durante 27 muestras los puntos se mueven entre las líneas, y lo correcto es no hacer nada. La muestra 28 promedia 20.0108 milímetros, por encima de la línea superior, que está en 20.0096. Paras, y ahí está: el inserto se despostilló en el eje 541. Ibas en el eje 560, así que solo 20 ejes salieron del inserto despostillado y 1 de ellos fue malo. Si nadie hubiera estado mirando, los dos turnos habrían terminado con 20 ejes malos en vez de 1.

En la segunda corrida nada salió mal en todo el día. El torno solo no habría hecho ningún eje malo. Pero moviste el ajuste 92 veces, cada vez para responder a una diferencia que era solo azar, y los ejes terminaron 1.40 veces más dispersos, con 3 de ellos malos. El cuidado fue real e hizo daño. Por eso primero va la gráfica y después el ajuste.

### Los detalles

Los límites salen del rango promedio de las muestras, 0.01668 mm, así que σ̂ = R̄/d₂ = 0.00717 mm (la σ verdadera de este proceso es 0.00687 mm), y 20 ± 3σ̂/√5 da 19.99038 y 20.00962 mm. El inserto despostillado movió el centro 2.05σ. Con n = 5, una muestra cualquiera señala un cambio así con probabilidad 0.9437, de modo que la gráfica necesita 1.1 muestras en promedio. En una gráfica de ejes individuales el mismo cambio esperaría mucho más, y por eso se acostumbran muestras de cuatro o cinco.

La desviación estándar de los 940 ejes hechos fue 0.00698 mm, contra 0.00974 mm de los mismos ejes si nadie hubiera parado el torno.

La segunda corrida es el experimento clásico del embudo. Mover el ajuste por toda la distancia del último eje al objetivo les suma a los siguientes el ruido propio de ese eje. Dos ruidos independientes del mismo tamaño dan una desviación estándar √2 = 1.41 veces mayor, y esta corrida dio 0.00918 mm contra 0.00656 mm, 1.40 veces.

## Errores comunes

- **Ajustar según la última muestra.** Se siente cuidadoso y agrega dispersión. Ajusta cuando la gráfica muestre un cambio, y por el promedio de varias muestras.
- **Tomar los límites de un tramo que ya trae el cambio.** Los rangos anchos o una media corrida lo esconden. Usa las primeras dos horas, o una media que conozcas, como aquí.
- **Leer los límites del plano como los de la gráfica.** Los ejes aún cumplían el plano cuando la muestra 28 dio la señal. De eso se trata: te enteras antes que el cliente.
- **Juzgar por una sola corrida.** En el nivel difícil un cambio pequeño puede esconderse horas por puro azar. Prueba varios números de proceso.

## Preguntas frecuentes

### ¿Los datos son reales?

No. Se simulan con una fórmula que puedes leer arriba, con cambios del tamaño que tienen los tornos reales. La práctica sí es real: las muestras, la gráfica y la decisión son las que enfrentarías frente a una máquina.

### ¿Puede toda una clase trabajar en el mismo proceso?

Sí. Da a todos el mismo número de proceso, nivel, tamaño de muestra y espacio entre muestras. Así los sucesos escondidos y la suerte de cada eje son iguales para todos, y cualquier diferencia en la cuenta final de ejes malos se debe a las decisiones.

### ¿Por qué cambia la gráfica cuando tomo otra muestra?

StatLab mantiene los resultados al día con la hoja de trabajo. Los ejes nuevos entran en las mismas columnas, así que la gráfica se vuelve a calcular con ellos.

### ¿Y si paro y no hay nada mal?

Pierdes 15 minutos, como en el trabajo, y el informe lo cuenta como falsa alarma. Con límites a 3 sigmas eso pasa en unas 3 de cada 1,000 muestras cuando nada ha cambiado.
