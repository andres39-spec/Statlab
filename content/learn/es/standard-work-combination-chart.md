---
title: Hoja de combinación de trabajo: manual, máquina y caminata
description: Cómo una hoja de combinación de trabajo estandarizado pone el tiempo manual, de máquina y de caminata contra el takt para hallar esperas y el ciclo real, con un operador y dos máquinas.
slug: hoja-de-combinacion-de-trabajo-estandarizado
category: improvement
tools: project.lean.work-combination
related: standard-work, line-balancing, smed-quick-changeover, oee-calculator, five-s-audit
updated: 2026-12-23
---

**Una hoja de combinación de trabajo estandarizado muestra, elemento por elemento en una escala de tiempo, cuándo trabaja el operador a mano, cuándo trabaja sola cada máquina y cuándo camina el operador, todo contra una línea en el takt time.** Se usa donde un operador atiende varias máquinas, para ver si el operador espera a las máquinas o las máquinas esperan al operador, y así encontrar el tiempo de ciclo real de la celda. Complementa la hoja de [trabajo estandarizado](learn:standard-work), que muestra la secuencia y la distribución pero no cómo se traslapan el tiempo manual y el de máquina.

## En palabras sencillas

Cuando una persona atiende dos o tres máquinas, las máquinas trabajan solas mientras la persona carga otra. Que el trabajo fluya bien depende de los tiempos: si una máquina sigue trabajando cuando la persona regresa, la persona se queda parada esperando; si la persona llega tarde, la máquina se queda sin hacer nada. La hoja de combinación dibuja el trabajo de la persona, las caminatas y el tiempo de cada máquina como barras en una sola línea de tiempo, con una línea para el ritmo que necesitan los clientes. Al verla se nota enseguida quién espera a quién, y cuánto margen queda. Es como calcular un desayuno para que el pan tostado, los huevos y el café estén listos al mismo tiempo.

## Cuándo usarla

- **Un operador, varias máquinas**, o máquinas con ciclos automáticos largos.
- **Al diseñar una celda** o cambiar su plantilla.
- **Cuando la celda no alcanza el takt** aunque el trabajo del operador, sumado, sí cabe.
- **Después de un [balanceo de línea](learn:line-balancing)**, para revisar en detalle la vuelta de cada operador.

## Cómo funciona

1. **Takt time**, a partir del tiempo disponible y la demanda.
2. **Haz la lista de elementos** en la secuencia del operador. Para cada uno: el tiempo manual, el tiempo de caminata al siguiente elemento y, si se arranca una máquina, su tiempo automático (desde que arranca hasta que se puede descargar).
3. **Dibújalos en una escala de tiempo**: el trabajo manual como barra sólida, la caminata como línea ondulada, el tiempo de máquina como barra punteada que empieza cuando el operador arranca la máquina. Traza una línea vertical en el takt.
4. **Sigue al operador dos vueltas.** Cuando el operador llega a una máquina que sigue trabajando, marca el tiempo de espera.
5. **Lee el ciclo.** El tiempo de ciclo es el mayor entre la vuelta del operador (manual más caminata) y el ciclo propio de cada máquina (su carga y descarga manual más su tiempo automático):

```formula
vuelta del operador = Σ manual + Σ caminata
ciclo de máquina = tiempo manual en la máquina + tiempo automático
tiempo de ciclo = máx(vuelta del operador, cada ciclo de máquina)
espera por ciclo = tiempo de ciclo − vuelta del operador
```

Si el tiempo de ciclo queda arriba del takt, la celda no puede cumplir la demanda. Si el operador espera, esa espera es margen para otro trabajo.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Lean › Hoja de combinación de trabajo estandarizado**. Captura el trabajo, la unidad de tiempo y el takt time, y luego una fila por paso con su tiempo manual, el tiempo automático de la máquina si el paso arranca una, y la caminata al siguiente paso (la del último paso es de regreso al primero). StatLab suma el **tiempo manual** y el **tiempo de caminata** en la **vuelta del operador**, y da el **tiempo de ciclo**, el mayor entre la vuelta del operador y el tiempo manual más automático de cada paso, con el tiempo de ciclo menos el takt time y como porcentaje de él. El ciclo propio de cada máquina y la espera por ciclo no aparecen: la espera es el tiempo de ciclo menos la vuelta del operador, y la máquina que marca el ritmo es aquella cuyo tiempo manual más automático iguala el tiempo de ciclo. La hoja tiene un renglón por paso en una sola escala de tiempo, el trabajo manual como barra sólida, el tiempo de la máquina como línea punteada después y la caminata como línea ondulada, con el takt time y el tiempo de ciclo como líneas a lo largo de la hoja. Cuando el proyecto tiene una hoja de [trabajo estandarizado](learn:standard-work), una hoja nueva empieza con los tiempos de sus pasos como trabajo manual, su takt time y su unidad.

## Ejemplo: un operador, dos máquinas

Un operador atiende un torno (M1) y una fresadora (M2), y después rebabea y revisa cada pieza. La celda tiene 27,000 s de tiempo disponible por turno y una demanda de 450 piezas:

```formula
takt time = 27,000 / 450 = 60 s
```

| Elemento | Manual (s) | Caminata (s) | Automático de máquina (s) |
| --- | --- | --- | --- |
| 1. Descargar y cargar M1, arrancarla | 6 | | 35 (M1) |
| 2. Caminar a M2 | | 3 | |
| 3. Descargar y cargar M2, arrancarla | 8 | | 40 (M2) |
| 4. Caminar a la mesa | | 3 | |
| 5. Rebabear y revisar la pieza | 15 | | |
| 6. Regresar a M1 | | 4 | |

```formula
vuelta del operador = 6 + 8 + 15 + 3 + 3 + 4 = 39 s
ciclo de M1 = 6 + 35 = 41 s
ciclo de M2 = 8 + 40 = 48 s
tiempo de ciclo = máx(39, 41, 48) = 48 s
espera por ciclo = 48 − 39 = 9 s
```

StatLab muestra el tiempo manual, 29 s, el tiempo de caminata, 10 s, la vuelta del operador, 39 s, y el tiempo de ciclo, 48 s, 12 s por debajo del takt time y 80% de él.

Siguiendo al operador con la celda ya en marcha: M2 arranca y trabaja 40 s. Antes de volver a ella, el operador camina a la mesa (3 s), rebabea y revisa (15 s), camina a M1 (4 s), la recarga (6 s) y camina a M2 (3 s), 31 s en total. El operador llega 9 s antes de que M2 termine, y espera. M1, mientras tanto, tiene 42 s entre cargas (3 + 8 + 9 + 3 + 15 + 4), más que sus 35 s de trabajo, así que siempre está lista. En cada ciclo el operador espera unos **9 s en M2**.

```chart
{"type": "bar", "title": "Ciclo de cada parte de la celda contra el takt time de 60 s", "categories": ["Vuelta del operador", "Ciclo de M1", "Ciclo de M2", "Takt time"], "values": [39, 41, 48, 60], "yLabel": "Segundos"}
```

## Cómo interpretar los resultados

### En palabras sencillas

El cliente necesita una pieza cada 60 segundos, y la celda hace una cada 48 segundos, así que cumple con holgura. Lo que marca ese ritmo es la fresadora, no la persona: en cada vuelta, el operador llega a la fresadora y se queda parado unos 9 segundos mientras termina. Esos 9 segundos se pueden usar en trabajo útil, como empacar las piezas terminadas, sin hacer más lenta la celda. Si la demanda sube por encima de lo que permite un ritmo de 48 segundos, hay que empezar por un programa de fresado más corto, no por un operador más rápido.

### Los detalles

- **Restricción.** El ciclo de M2 (48 s) es el más largo, así que es el tiempo de ciclo de la celda; la vuelta del operador (39 s) y M1 (41 s) tienen holgura.
- **Producción.** A 48 s la celda puede hacer 27,000 / 48 = 562 piezas por turno, contra 450 pedidas, un 25% más de lo necesario.
- **Uso de la espera.** Se pueden agregar hasta 9 s de trabajo a la vuelta sin cambiar el tiempo de ciclo; más de 9 s volvería al operador la restricción.
- **Si baja el takt.** Con un takt menor a 48 s (demanda mayor a 562), hace falta acortar el tiempo automático de M2 o una segunda fresadora; trabajar más rápido a mano no ayudaría.

## Errores comunes

- **Sumar el tiempo de máquina al del operador.** Las máquinas trabajan mientras el operador está en otro lado; solo importa el traslape.
- **Seguir la vuelta una sola vez.** La espera a menudo aparece solo en la segunda vuelta; sigue al operador dos veces.
- **Olvidar las caminatas.** La caminata suele ser una cuarta parte o más de la vuelta del operador.
- **Usar el tiempo ideal de la máquina.** Usa el tiempo medido desde el arranque hasta "lista para descargar", incluido cualquier arranque gradual o enfriamiento.
- **Suponer que el operador es el cuello de botella.** La hoja a menudo muestra que lo es una máquina.

## Pon a prueba lo que aprendiste

1. La vuelta del operador es de 39 s y el ciclo de la máquina más lenta de 48 s. ¿Cuál es el tiempo de ciclo? *48 s, fijado por la máquina.*
2. ¿Se pueden agregar 5 s de trabajo sin hacer más lenta la celda? *Sí: el operador espera 9 s por ciclo, así que 5 s caben.*
3. ¿Para qué se traza la línea del takt? *Para ver de inmediato si el ciclo cumple el ritmo que exige la demanda.*

## Preguntas frecuentes

### ¿Cuál es la diferencia entre esta hoja y la hoja de trabajo estandarizado?

La hoja de [trabajo estandarizado](learn:standard-work) muestra la secuencia, la distribución y el inventario estándar en proceso. La hoja de combinación agrega la escala de tiempo con el tiempo de máquina, así que muestra las esperas y el ciclo real.

### ¿La hoja sirve para dos operadores?

Dibuja una hoja por operador, cada una con las máquinas que atiende ese operador. Las máquinas compartidas deben aparecer en ambas, con los mismos tiempos.

### ¿Qué pasa si el tiempo automático de una máquina varía?

Usa su tiempo típico y revisa también los ciclos más largos. Una máquina cuyo tiempo varía mucho cerca del tiempo de ciclo a veces marcará el ritmo.

### ¿Es lo mismo que una gráfica yamazumi?

No. Una gráfica yamazumi apila el trabajo de cada estación en una barra contra el takt, para balancear estaciones. La hoja de combinación muestra los tiempos dentro de la vuelta de un operador.
