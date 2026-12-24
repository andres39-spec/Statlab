---
title: Comparaciones pareadas: qué separa las piezas buenas de las malas
description: Cómo comparar unidades buenas y malas emparejadas, característica por característica, con el conteo de extremos de Tukey y sus probabilidades exactas.
slug: comparaciones-pareadas
category: dominant-cause
tools: stat.dominant-cause.paired-comparisons
related: tukey-end-count-test, product-process-search, components-search, dominant-cause-search-explained, mann-whitney-test
updated: 2026-12-24
---

Las **comparaciones pareadas** buscan la característica que separa a las unidades buenas de las malas. Eliges varias unidades buenas y varias malas, hechas más o menos al mismo tiempo, mides en cada una todas las características que se te ocurran y ordenas cada característica con una prueba de conteo de extremos. Una característica en la que las unidades buenas y malas casi no se traslapan es una pista fuerte de la causa dominante. El método es una de las herramientas para generar pistas en *World Class Quality* de Keki y Adi Bhote (2.ª ed., 2000); este artículo lo describe con sus propias palabras.

## En palabras sencillas

Cuando algunas unidades salen buenas y otras malas, y nadie sabe por qué, las comparaciones por pares buscan la diferencia. Pones unas cuantas unidades buenas junto a unas cuantas malas hechas más o menos al mismo tiempo, mides todo lo que puedas en cada una y buscas una característica donde las buenas y las malas casi no se traslapen, como ordenar una foto de equipo por estatura y descubrir que todos los jugadores lesionados están entre los más altos. Una separación limpia en una característica es una pista fuerte de la causa principal.

## Cuándo usarlas

- El producto no se puede desarmar y volver a armar (soldado, moldeado, pegado, sellado), así que la [búsqueda de componentes](learn:components-search) no es posible.
- Tienes unidades buenas y malas del mismo proceso, y las malas no son tan raras que sea imposible juntarlas.
- Puedes medir muchas características de una unidad: dimensiones, peso, dureza, acabado, composición química, rasgos en rayos X o en cortes.
- Quieres reducir una lista larga de diferencias posibles a dos o tres, antes de hacer experimentos.

## Cómo funciona

1. **Elige las unidades en pares.** Cada par es una unidad buena y una mala hechas lo más cerca posible: mismo turno, mismo lote, números de serie consecutivos. El emparejamiento hace que las unidades se parezcan en todo menos en el problema. Lo usual son de seis a ocho pares.
2. **Enlista las características.** Incluye todo lo que podría diferir, desde las dimensiones del plano hasta cosas que nadie especifica.
3. **Mide todas las características en todas las unidades**, de preferencia sin que quien mide sepa cuáles unidades son malas.
4. **Revisa cada par.** Una diferencia que aparece en todos los pares, en la misma dirección, es una pista aun antes de hacer cuentas.
5. **Ordena cada característica con el conteo de extremos.** Pon en orden todos los valores de una característica. Si el valor más alto pertenece a un grupo y el más bajo al otro, cuenta los valores del grupo de arriba que superan a todos los valores del otro grupo, y los valores del grupo de abajo que quedan por debajo de todos los valores del primero. La suma es el conteo de extremos de Tukey (consulta la [prueba de conteo de extremos de Tukey](learn:tukey-end-count-test)). Si el valor más alto y el más bajo pertenecen al mismo grupo, el conteo es 0.

```formula
Conteo de extremos = (valores del grupo de arriba sobre el máximo del otro grupo) + (valores del grupo de abajo bajo el mínimo del otro grupo)
```

6. **Juzga el conteo.** Con 6 unidades buenas y 6 malas, la probabilidad exacta de obtener cada conteo o más, si la característica no tiene nada que ver con el problema, es:

| Conteo de extremos | 6 | 7 | 8 | 10 | 12 |
| --- | --- | --- | --- | --- | --- |
| Probabilidad por azar | 0.069 | 0.035 | 0.017 | 0.004 | 0.002 |

Estos valores salen de enlistar las 924 maneras de dividir 12 valores ordenados en dos grupos de 6. La regla práctica de Tukey, un conteo de 7 o más para una significancia de cerca del 5%, coincide bien aquí.

## Cómo hacerlo en StatLab

1. Pon una fila por unidad: una columna por cada característica que mediste y una columna que diga si la unidad es buena o mala (dos valores, como Buena y Fuga).
2. Elige **Estadísticas › Herramientas de causa dominante › Comparaciones pareadas…**, elige las características, la columna de bueno/malo y escribe el valor que significa bueno.
3. StatLab calcula el conteo de extremos de Tukey de cada característica entre las unidades buenas y las malas, con su probabilidad exacta (consulta la [prueba de conteo de extremos de Tukey](learn:tukey-end-count-test)), y las ordena, el conteo mayor primero. Cada fila da las medianas de ambos grupos, qué grupo va más alto y la confianza de Bhote: 6 para 90%, 7 para 95%, 10 para 99% y 13 para 99.9%.
4. Las gráficas en orden de rango de las primeras características muestran qué tan limpio separa cada una las unidades buenas de las malas.

## Ejemplo

Una planta moldea tapones de plástico para tanques de combustible, con un empaque de hule. Cerca del 3% de los tapones fugan en una prueba de presión. El equipo toma seis pares, cada uno con un tapón con fuga y uno bueno de la misma hora, y mide cinco características en los doce tapones. Dos de ellas:

| Par | Planicidad, bueno (mm) | Planicidad, con fuga (mm) | Dureza, bueno (Shore A) | Dureza, con fuga (Shore A) |
| --- | --- | --- | --- | --- |
| 1 | 0.04 | 0.12 | 62 | 67 |
| 2 | 0.06 | 0.09 | 64 | 70 |
| 3 | 0.03 | 0.15 | 61 | 63.5 |
| 4 | 0.05 | 0.11 | 65 | 69 |
| 5 | 0.07 | 0.10 | 63 | 71 |
| 6 | 0.05 | 0.13 | 66 | 65.5 |

La planicidad es la de la ceja del tapón donde asienta el empaque. El resumen de las cinco características:

| Característica | Mediana, buenos | Mediana, con fuga | Conteo de extremos | Probabilidad por azar |
| --- | --- | --- | --- | --- |
| Planicidad de la ceja (mm) | 0.050 | 0.115 | 12 | 0.002 |
| Dureza del empaque (Shore A) | 63.5 | 68.0 | 7 | 0.035 |
| Espesor del empaque (mm) | 2.015 | 2.015 | 0 | no significativo |
| Diámetro de paso de la rosca (mm) | 31.41 | 31.40 | 0 | no significativo |
| Peso del tapón (g) | 18.65 | 18.65 | 0 | no significativo |

En la planicidad, los seis tapones con fuga son menos planos que los seis buenos: 6 valores arriba del máximo de los buenos (0.07) más 6 valores abajo del mínimo de los que fugan (0.09) dan 12. En la dureza, los tapones con fuga tienen los cuatro valores más altos por encima del máximo de los buenos, 66 (67, 69, 70, 71), y tres tapones buenos (61, 62, 63) quedan por debajo del mínimo de los que fugan, 63.5, así que el conteo es 4 + 3 = 7.

```chart
{"type": "boxplot", "title": "Planicidad de la ceja en tapones buenos y con fuga", "groups": [{"name": "Buenos", "values": [0.04, 0.06, 0.03, 0.05, 0.07, 0.05]}, {"name": "Con fuga", "values": [0.12, 0.09, 0.15, 0.11, 0.10, 0.13]}], "yLabel": "Planicidad (mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La planitud de la brida separa limpiamente las tapas: las seis tapas con fuga son menos planas que las seis buenas, algo que pasaría por azar solo unas 2 veces en 1,000, y una brida torcida es una forma creíble de que un sello fugue. La dureza del empaque es una segunda pista más débil: las tapas con fuga tienden a tener empaques más duros, con algo de traslape, una separación que el azar daría unas 3 o 4 veces en 100. El espesor, el tamaño de la rosca y el peso se traslapan por completo, así que quedan descartados. Son pistas, no pruebas: lo siguiente es hacer tapas más planas y compararlas con las actuales en una pequeña prueba de confirmación.

### Los detalles

- **La planicidad de la ceja es el principal sospechoso.** Una separación completa entre tapones buenos y malos ocurre por azar solo 2 veces de cada 1,000. Una ceja deformada es además una forma creíble de que un empaque fugue.
- **La dureza del empaque es una segunda pista.** Un conteo de 7 es significativo a un nivel de cerca del 5%, y los empaques más duros se adaptan menos a una ceja irregular. Puede importar por sí sola o solo junto con la planicidad.
- **Tres características quedan descartadas.** Conteos de 0 significan que los tapones buenos y malos se traslapan por completo en espesor, tamaño de rosca y peso.
- **Confirma antes de actuar.** Las comparaciones pareadas encuentran asociaciones, no pruebas. Después, moldea tapones con mejor planicidad y compáralos con los actuales en una [prueba B vs C](learn:b-vs-c-test), o prueba la planicidad y la dureza juntas en un experimento pequeño como la [búsqueda de variables](learn:variables-search).

## Errores comunes

- **Comparar unidades de tiempos distintos.** Si las unidades buenas son del mes pasado y las malas de hoy, cualquier deriva entre los dos periodos parece una causa. Empareja unidades hechas cerca una de otra.
- **Medir solo lo que está en el plano.** La causa muchas veces es algo que nadie especificó. Abre la red.
- **Tomar la característica más significativa como la causa.** Una característica puede seguir al problema porque ambas dependen de un tercer factor. Confírmalo con un experimento.
- **Muy pocas unidades.** Con 3 buenas y 3 malas, incluso una separación completa tiene una probabilidad de 1 en 10 (bilateral). Usa al menos 5 o 6 de cada una.
- **Ignorar los empates.** Los valores empatados entre los dos grupos en la frontera cuentan como medio cada uno en el conteo de extremos. Mide con suficiente resolución para evitar empates cuando puedas.

## Preguntas frecuentes

### ¿Por qué se eligen las unidades en pares?

Emparejar unidades buenas y malas hechas más o menos al mismo tiempo las hace parecidas en lote de material, ajustes y ambiente. Lo que aun así difiere de forma constante dentro de los pares tiene más probabilidad de estar relacionado con el problema.

### ¿Cuántos pares necesito?

De seis a ocho pares es lo común. Con 6 buenas y 6 malas, un conteo de 7 o más es significativo a cerca del 5%. Más pares hacen la prueba más sensible y la conclusión más confiable.

### ¿Puedo usar una prueba t en lugar del conteo de extremos?

Puedes, pero el conteo de extremos tiene ventajas aquí: no supone ninguna distribución, se calcula rápido a mano y premia la separación completa, que es justo lo que produce una causa dominante. Una [prueba de Mann-Whitney](learn:mann-whitney-test) es otra opción sin supuestos de distribución.

### ¿Qué diferencia hay entre las comparaciones pareadas y la búsqueda de producto/proceso?

Las comparaciones pareadas miden las propias unidades. Una [búsqueda de producto/proceso](learn:product-process-search) compara las condiciones del proceso registradas mientras se fabricaban las unidades buenas y malas.
