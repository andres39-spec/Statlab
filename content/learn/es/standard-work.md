---
title: Trabajo estandarizado: takt time, secuencia y WIP estándar
description: Qué es el trabajo estandarizado, sus tres elementos (takt time, secuencia de trabajo e inventario estándar en proceso), cómo escribir su hoja y un ejemplo de una celda de maquinado.
slug: trabajo-estandarizado
category: improvement
tools: project.lean.standard-work
related: standard-work-combination-chart, line-balancing, smed-quick-changeover, five-s-audit, control-plan
updated: 2026-12-23
---

**El trabajo estandarizado es la mejor forma conocida hoy de hacer un trabajo, puesta por escrito para que todos lo hagan igual: la secuencia de pasos, el tiempo de cada uno y las piezas que debe haber en el proceso.** Sus tres elementos son el **takt time** (el ritmo que exige la demanda), la **secuencia de trabajo** (el orden en que el operador hace los pasos) y el **inventario estándar en proceso** (WIP estándar, las menos piezas que necesita la celda para que el trabajo fluya). Una hoja de trabajo estandarizado los muestra en una página con la distribución, la ruta del operador, las revisiones de calidad y los puntos de seguridad. Es la base de la mejora: sin un estándar, no hay nada que mejorar.

## En palabras sencillas

Si tres personas hacen el mismo trabajo de tres formas, los resultados son distintos y nadie sabe cuál forma es la mejor. El trabajo estandarizado escribe la mejor forma conocida hoy: los pasos en orden, cuánto tarda cada uno, qué revisar y cuántas piezas deben esperar en cada máquina. Se pone a la vista donde se hace el trabajo, para que un operador nuevo lo aprenda y un supervisor note cuando algo se sale. Cuando alguien encuentra una forma mejor, se cambia el estándar y todos pasan a la nueva forma. Es como la receta en la cocina de un restaurante: todos los cocineros la siguen, y el jefe de cocina la actualiza cuando encuentra una versión mejor.

## Cuándo usarlo

- **Después de una mejora**, para asegurar el método nuevo en la fase Controlar.
- **Cuando distintas personas o turnos hacen el mismo trabajo de forma diferente.**
- **Al capacitar operadores nuevos.**
- **Cuando una celda se rebalancea** a un nuevo takt time.

## Cómo funciona

1. **Takt time**: el tiempo disponible dividido entre la demanda, como en el [balanceo de línea](learn:line-balancing).
2. **Observa y cronometra el trabajo** varias veces, elemento por elemento, separando el trabajo manual, las caminatas y las esperas. Toma el menor tiempo repetible de cada elemento, no un promedio que incluya interrupciones.
3. **Escribe la secuencia de trabajo**: el orden de los elementos, con el tiempo de cada uno. El ciclo del operador es la suma de los tiempos manuales y de caminata.
4. **Fija el inventario estándar en proceso**: las piezas que necesita la celda para que un operador siga la secuencia sin esperar, normalmente una en cada máquina más las necesarias para enfriar, curar o revisar.
5. **Dibuja la hoja de trabajo estandarizado**: la distribución de la celda con la ruta del operador, la secuencia de trabajo, el WIP estándar marcado en la distribución, las revisiones de calidad y los puntos de seguridad.
6. **Publícala y úsala.** Los supervisores comparan el trabajo con ella; las desviaciones son problemas por resolver, y las mejoras cambian el estándar.

```formula
ciclo del operador = Σ tiempos manuales + Σ tiempos de caminata
```

El ciclo del operador debe quedar en el takt time o por debajo. Si queda muy por debajo, la celda quizá pueda trabajar con menos personas o tomar más trabajo; si queda arriba, la celda no puede cumplir la demanda con esa plantilla.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Lean › Trabajo estandarizado**. Escribe el trabajo, el área, la unidad de tiempo y el takt time; calcula el takt time a partir del tiempo disponible y la demanda, o deja que StatLab lo tome, con su unidad, del último [balanceo de línea](learn:line-balancing) del proyecto cuando agregas el trabajo estandarizado. Agrega el inventario estándar en proceso y quién aprobó la hoja. Luego agrega una fila por paso en orden, con las caminatas como pasos propios, con sus puntos clave, por qué importan, una marca cuando tiene un punto de seguridad, y su tiempo. StatLab suma el **tiempo total**, lo da como **porcentaje del takt time** y cuenta los **pasos con punto de seguridad**. La hoja es una tabla, sin dibujo: la distribución y el recorrido del operador quedan en la hoja publicada. Para el tiempo del trabajo manual contra el tiempo de máquina, usa la [hoja de combinación de trabajo estandarizado](learn:standard-work-combination-chart), que empieza con los pasos de esta hoja.

## Ejemplo: una celda de cuerpos de válvula

Una celda hace cuerpos de válvula en un torno y un taladro, con rebabeo, una revisión con calibre y empaque, todo a cargo de un operador. La celda trabaja un turno de 7.5 horas, 27,000 segundos, y debe entregar 375 cuerpos por turno:

```formula
takt time = 27,000 / 375 = 72 s
```

| Elemento | Manual (s) | Caminata (s) | Revisión o punto de seguridad |
| --- | --- | --- | --- |
| 1. Descargar y cargar el torno | 8 | | Soplar la rebaba del chuck |
| 2. Caminar al taladro | | 3 | |
| 3. Descargar y cargar el taladro | 7 | | Guarda cerrada antes de arrancar |
| 4. Caminar a la mesa de rebabeo | | 2 | |
| 5. Rebabear los puertos | 12 | | Guantes |
| 6. Caminar al calibre | | 2 | |
| 7. Calibrar el barreno y la rosca | 10 | | Cada pieza: pasa y no pasa |
| 8. Caminar a empaque | | 3 | |
| 9. Empacar | 6 | | |
| 10. Regresar al torno | | 4 | |
| **Total** | **43** | **14** | |

```formula
ciclo del operador = 43 + 14 = 57 s, por debajo del takt time de 72 s
```

Inventario estándar en proceso: un cuerpo en el torno, uno en el taladro y uno esperando en el calibre, tres en total. En StatLab las diez filas dan un tiempo total de 57 s, 79.2% del takt time, con 3 pasos que tienen punto de seguridad (el chuck, la guarda y los guantes).

## Cómo interpretar los resultados

### En palabras sencillas

El cliente necesita un cuerpo de válvula cada 72 segundos, y un operador que sigue los pasos en orden necesita 57 segundos, así que la celda cumple con 15 segundos de sobra en cada ciclo. De los 57 segundos, 14 se van en caminar entre estaciones, la cuarta parte del tiempo; acercar el calibre y la mesa de empaque al torno lo acortaría. Siempre debe haber tres cuerpos en la celda, uno en cada máquina y uno en el calibre. La hoja debe publicarse en la celda, y cualquier operador que encuentre una forma más rápida o más segura debe llevarla al equipo para que la hoja se cambie.

### Los detalles

- **Tiempo de sobra.** 72 − 57 = 15 s por ciclo, el 21% del takt. La celda podría tomar una pequeña tarea extra, o trabajar con una demanda más alta de hasta 27,000 / 57 = 473 cuerpos por turno.
- **Caminata.** 14 de 57 s (25%) son caminata, que no agrega valor; una distribución en U más compacta es la siguiente mejora.
- **Máquinas.** La hoja supone que cada máquina termina su ciclo antes de que el operador regrese. Si el ciclo del taladro fuera más largo que la vuelta del operador, el operador esperaría; la [hoja de combinación de trabajo estandarizado](learn:standard-work-combination-chart) lo revisa.
- **Tiempos.** Los tiempos de los elementos son los menores tiempos repetibles de diez ciclos observados; un ciclo que tarda mucho más es un problema por investigar, no un nuevo estándar.

## Errores comunes

- **Escribirlo en una oficina.** El trabajo estandarizado se construye cronometrando el trabajo real con las personas que lo hacen.
- **Estándares que nunca cambian.** Un estándar debe mejorar; uno que no ha cambiado en años probablemente se ignora.
- **Demasiado texto.** Una hoja con fotos, una distribución y pasos cortos se lee; un procedimiento de diez páginas no.
- **Promedios que esconden esperas.** Separa el tiempo manual, la caminata y las esperas, o el desperdicio queda invisible.
- **Usarlo para juzgar a las personas.** Es una herramienta para encontrar problemas en el proceso.

## Pon a prueba lo que aprendiste

1. ¿Cuáles son los tres elementos del trabajo estandarizado? *El takt time, la secuencia de trabajo y el inventario estándar en proceso.*
2. El ciclo del operador es de 80 s y el takt de 72 s. ¿Qué significa? *Que la celda no puede cumplir la demanda con esa plantilla; hay que reducir o repartir el trabajo.*
3. ¿Por qué tomar el menor tiempo repetible y no el promedio? *Porque el promedio incluye interrupciones que son problemas por quitar, no parte del método.*

## Preguntas frecuentes

### ¿Cuál es la diferencia entre trabajo estandarizado y una instrucción de trabajo?

Una instrucción de trabajo dice cómo hacer una tarea. El trabajo estandarizado agrega el tiempo contra el takt, la secuencia en toda la celda y el inventario en proceso, así que muestra si la celda puede cumplir la demanda.

### ¿Quién escribe el trabajo estandarizado?

El supervisor o líder de equipo con los operadores que hacen el trabajo, a menudo con ayuda de un ingeniero para cronometrar.

### ¿Cada cuánto hay que actualizarlo?

Cada vez que se compruebe un método mejor, y cuando cambien el takt time o el producto.

### ¿Qué es una hoja de combinación de trabajo estandarizado?

Una gráfica que muestra el tiempo manual, de máquina y de caminata contra el takt para cada elemento, para ver dónde espera el operador a una máquina. Consulta la [hoja de combinación de trabajo estandarizado](learn:standard-work-combination-chart).
