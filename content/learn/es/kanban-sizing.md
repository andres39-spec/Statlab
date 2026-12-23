---
title: Dimensionamiento de kanban: cuántas tarjetas y qué supermercado
description: Cómo dimensionar un circuito kanban y su supermercado con la demanda, el tiempo de reposición, el inventario de seguridad y el contenedor, con un ejemplo y lo que ahorra una reposición más corta.
slug: dimensionamiento-de-kanban
category: improvement
tools: project.lean.kanban
related: smed-quick-changeover, line-balancing, standard-work, oee-calculator, pdca-cycle
updated: 2026-12-23
---

**El dimensionamiento de kanban fija cuántas tarjetas kanban (o contenedores) circulan en un circuito de jalón, y con eso cuánto inventario puede guardar el supermercado entre dos procesos.** Cada tarjeta autoriza que se haga o se mueva un contenedor de piezas; cuando el proceso cliente usa un contenedor, su tarjeta regresa como señal para reponerlo. Con muy pocas tarjetas el proceso cliente se queda sin piezas; con demasiadas se acumulan inventario, espacio y problemas escondidos. La fórmula usual dimensiona el circuito con la demanda, el tiempo de reposición, un margen de seguridad y el tamaño del contenedor.

## En palabras sencillas

En un sistema de jalón, un proceso solo hace piezas cuando el siguiente ya usó algunas, y una tarjeta regresa para avisarlo. El número de tarjetas decide cuánto inventario hay entre los dos procesos. Debe haber suficientes tarjetas en el circuito para cubrir las piezas que se usan mientras se hace y se trae un lote nuevo, más un poco extra para los días malos. Es como una casa que guarda dos bolsas de café y compra una nueva cada vez que abre una: si la tienda queda lejos, necesita más bolsas en casa.

## Cuándo usarlo

- **Al montar un circuito de jalón** entre un proceso que surte y uno que consume, o con un proveedor externo.
- **Cuando cambian la demanda o el tiempo de reposición**: el número de tarjetas debe seguirlos.
- **Después de una mejora de cambio rápido**, porque cambios más cortos permiten lotes más chicos y tiempos de reposición más cortos, y por lo tanto menos tarjetas.
- **Cuando el supermercado se vacía o se desborda** con frecuencia.

## Cómo funciona

1. **Demanda (D):** el consumo promedio por día del proceso cliente.
2. **Tiempo de reposición (L):** el tiempo desde que se libera una tarjeta hasta que su contenedor lleno está de vuelta en el supermercado: espera para recogerla, espera en la fila, cambio, producción y transporte. Mídelo; casi siempre es más largo de lo que la gente cree.
3. **Factor de seguridad (S):** un margen, como de 10 a 30%, para la variación de la demanda y del tiempo de reposición.
4. **Cantidad por contenedor (C):** las piezas en un contenedor.
5. **Número de kanbans**, redondeado hacia arriba:

```formula
N = ⌈ D × L × (1 + S) / C ⌉
inventario máximo = N × C
```

El inventario máximo dividido entre la demanda da los días de inventario que puede guardar el circuito. Empieza con la fórmula y luego ajusta: si el supermercado nunca baja de la mitad, quita una tarjeta y observa.

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Lean › Dimensionamiento de kanban y supermercado**. Captura una fila por número de parte con su demanda diaria, su tiempo de reposición en días, el factor de seguridad en porcentaje y la cantidad por contenedor. StatLab calcula el **número de kanbans** de cada parte, redondeado hacia arriba, y su **mayor inventario en el circuito**, los kanbans por el contenedor; debajo de la tabla suma los kanbans de todos los circuitos y lo más que puede guardar el supermercado. La herramienta es una tabla, sin dibujo; para ver los días de inventario, divide el mayor inventario entre la demanda. Para mostrar el efecto de un tiempo de reposición más corto, agrega un segundo dimensionamiento de kanban a la misma fase con el nuevo tiempo, o una segunda fila para la misma parte.

## Ejemplo: soportes entre estampado y soldadura

Una celda de soldadura usa 1,200 soportes estampados al día. Los soportes viajan en contenedores de 50. El equipo mide el tiempo de reposición durante dos semanas: la tarjeta espera a que la prensa de estampado la recoja, los soportes esperan un cambio y un turno de producción, y los contenedores llenos esperan la siguiente ruta de entrega. En promedio tarda 1.5 días. El equipo usa un margen de seguridad de 20%:

```formula
N = ⌈ 1,200 × 1.5 × 1.2 / 50 ⌉ = ⌈ 2,160 / 50 ⌉ = ⌈ 43.2 ⌉ = 44 tarjetas
inventario máximo = 44 × 50 = 2,200 soportes = 2,200 / 1,200 = 1.83 días
```

Después de un proyecto de cambio rápido en la prensa, la celda de estampado puede correr soportes en cada turno, y el tiempo de reposición baja a 1 día:

```formula
N = ⌈ 1,200 × 1.0 × 1.2 / 50 ⌉ = ⌈ 28.8 ⌉ = 29 tarjetas
inventario máximo = 29 × 50 = 1,450 soportes = 1.21 días
```

```chart
{"type": "bar", "title": "Mayor inventario de soportes en el circuito", "categories": ["Reposición de 1.5 días (44 tarjetas)", "Reposición de 1 día (29 tarjetas)"], "values": [2200, 1450], "yLabel": "Soportes"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La celda de soldadura necesita 44 tarjetas, cada una para un contenedor de 50 soportes, para no esperar nunca piezas mientras se estampan y se entregan las nuevas. Ese circuito puede guardar hasta 2,200 soportes, casi dos días de soldadura. Cuando los cambios más rápidos bajen a un día el tiempo para reponer un contenedor, bastarán 29 tarjetas, y lo más que guarda el circuito bajará en 750 soportes, un tercio menos, con la misma protección contra quedarse sin piezas. El equipo debe sacar las 15 tarjetas sobrantes el día en que se compruebe el tiempo más corto, no antes.

### Los detalles

- **Redondeo.** 43.2 se redondea hacia arriba a 44; redondear hacia abajo dejaría corto el circuito en los días de mayor demanda.
- **Margen de seguridad.** El 20% cubre las variaciones ordinarias. Si la demanda es muy dispareja, o el tiempo de reposición a veces se alarga mucho, dimensiona el margen con datos, por ejemplo con la dispersión de la demanda diaria a lo largo del tiempo de reposición.
- **El tiempo de reposición manda.** El número de tarjetas crece en proporción al tiempo de reposición; bajarlo de 1.5 a 1 día quitó 15 tarjetas. Contenedores más chicos no reducen el inventario; solo hacen más fina la señal.
- **Revisa en uso.** Cuenta los contenedores llenos en el supermercado cada día durante algunas semanas. Si el conteo nunca baja de una cuarta parte de las tarjetas, el circuito tiene más de las que necesita.

## Errores comunes

- **Usar el tiempo de producción como tiempo de reposición.** Las esperas antes y después de producir suelen ser la mayor parte.
- **Redondear hacia abajo.** El circuito se vacía el primer día de mucho trabajo.
- **No quitar nunca tarjetas.** Los circuitos kanban se dimensionan una vez y luego crecen; revísalos cuando cambien la demanda o el tiempo de reposición.
- **Tarjetas perdidas o retenidas.** Una tarjeta que falta es un contenedor que falta; audita el circuito con regularidad.
- **Usar kanban para piezas erráticas y de bajo volumen.** Esas suelen convenir más bajo pedido.

## Pon a prueba lo que aprendiste

1. La demanda es de 800 al día, la reposición de 2 días, la seguridad de 25% y los contenedores llevan 40. ¿Cuántas tarjetas? *⌈800 × 2 × 1.25 / 40⌉ = ⌈50⌉ = 50.*
2. ¿Por qué redondear hacia arriba y no al entero más cercano? *Porque un circuito con muy pocas tarjetas se vacía; una tarjeta de más solo agrega un poco de inventario.*
3. ¿Qué reduce más el inventario: contenedores más chicos o un tiempo de reposición más corto? *El tiempo de reposición más corto; el inventario del circuito sigue a la demanda por el tiempo de reposición.*

## Preguntas frecuentes

### ¿Qué es un supermercado en lean?

Un almacén controlado entre dos procesos, con un lugar fijo y un máximo fijo para cada pieza. El proceso cliente toma lo que necesita, y las tarjetas le dicen al proveedor qué reponer.

### ¿Cuál es la diferencia entre un kanban de retiro y uno de producción?

Un kanban de retiro autoriza mover un contenedor del supermercado al usuario; uno de producción autoriza hacer un contenedor para rellenar el supermercado. Los dos se dimensionan igual, cada uno con su propio tiempo de reposición.

### ¿Un sistema de dos contenedores es un kanban?

Sí, el más sencillo: dos contenedores, y el vacío es la señal para rellenar. Sirve para piezas chicas y baratas.

### ¿Cada cuánto hay que revisar el número de tarjetas?

Cada vez que la demanda cambie de forma notable, y al menos cada pocos meses. Muchas plantas lo recalculan cada mes con el pronóstico de demanda más reciente.
