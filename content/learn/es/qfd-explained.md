---
title: QFD explicado: de los deseos del cliente a los objetivos de diseño
description: Cómo funciona el despliegue de la función de calidad: la voz del cliente, la casa de la calidad y sus prioridades, el despliegue de objetivos y un ejemplo resuelto.
slug: qfd-explicado
category: improvement
tools:
related: voice-of-the-customer, ctq-tree, dmadv, cdov, action-plan
updated: 2026-12-23
---

**El despliegue de la función de calidad (QFD, por sus siglas en inglés) es un método para llevar lo que quieren los clientes, con sus palabras, hasta los requisitos de diseño, las características de las piezas y los ajustes del proceso que lo entregan.** Su herramienta más conocida es la **casa de la calidad**: una matriz que relaciona cada necesidad del cliente (los renglones, con su importancia) con cada requisito de diseño (las columnas), califica qué tan fuerte cumple cada requisito cada necesidad y suma las calificaciones para mostrar qué requisitos importan más. QFD va al inicio de rutas de diseño como [DMADV](learn:dmadv) y [CDOV](learn:cdov), y también puede llevarse como una ruta propia.

## En palabras sencillas

Los clientes dicen lo que quieren con palabras de todos los días: "fácil de abrir", "que no gotee". Los ingenieros trabajan con cosas que pueden ajustar y medir: qué tan apretada cierra la tapa, cuánto se aplasta el sello. QFD une las dos cosas. El equipo anota lo que quieren los clientes y cuánto importa cada deseo, anota lo que el diseño puede controlar, y marca qué tanto ayuda cada característica del diseño a cada deseo. Al sumar se ve qué características merecen más atención y los objetivos más estrictos. Es como planear un viaje en familia: los deseos de todos, pesados según cuánto le importan a cada quien, deciden qué cosas del hotel importan más.

## Las tres fases de la ruta QFD de StatLab

| Fase | Propósito | Herramientas | Revisión de fase |
| --- | --- | --- | --- |
| Voz del cliente | Reunir las necesidades con las palabras de los clientes y ordenarlas | [Voz del cliente](learn:voice-of-the-customer), análisis de Kano | Las necesidades de los clientes, ordenadas |
| Casa de la calidad | Relacionar las necesidades con los requisitos de diseño y ordenar los requisitos | Casa de la calidad | Los requisitos de diseño ordenados por lo que entregan |
| Desplegar | Fijar objetivos y responsables para los requisitos que más importan | [Árbol CTQ](learn:ctq-tree), [plan de acción](learn:action-plan) | Objetivos para los requisitos que más importan |

Los programas más grandes continúan el despliegue con más casas: de los requisitos de diseño a las características de las piezas, de estas a los ajustes del proceso, y de los ajustes a los controles de producción.

## Cómo funciona la casa de la calidad

1. **Los renglones son las necesidades,** cada una con una importancia del 1 al 5 (de la VOC o de una encuesta).
2. **Las columnas son los requisitos de diseño:** características medibles que el diseño puede fijar.
3. **Cada celda califica la relación:** 9 fuerte, 3 moderada, 1 débil, en blanco si no hay.
4. **La prioridad de cada columna** es la suma de la importancia por la calificación a lo largo de la columna.
5. **El techo** (un triángulo opcional arriba) marca los requisitos que se ayudan o se estorban entre sí.
6. **El sótano** guarda los objetivos y, muchas veces, una comparación con los productos de la competencia.

```formula
prioridad(requisito) = Σ sobre las necesidades de importancia(necesidad) × calificación(necesidad, requisito)
```

## Ejemplo: la tapa de un termo de comida

El equipo que diseña una tapa para un termo de comida (el ejemplo de [DMADV](learn:dmadv)) arma una casa de la calidad pequeña:

| Necesidad (importancia) | Par de apertura | Compresión del sello | Masa de la tapa |
| --- | --- | --- | --- |
| Fácil de abrir (5) | 9 | 3 | |
| No gotea (4) | 3 | 9 | |
| Ligera para cargar (2) | | | 9 |
| Mantiene la comida caliente (3) | | 3 | 1 |
| **Prioridad** | **57** | **60** | **21** |
| **Proporción** | 41.3% | 43.5% | 15.2% |

Compresión del sello: 5 × 3 + 4 × 9 + 3 × 3 = 15 + 36 + 9 = 60. Par de apertura: 5 × 9 + 4 × 3 = 57. Masa de la tapa: 2 × 9 + 3 × 1 = 21. Las tres suman 138.

La compresión del sello y el par de apertura reúnen el 85% de la prioridad, y el techo muestra que se jalan en sentidos opuestos: apretar más el sello evita fugas pero hace la tapa más difícil de abrir. La fase de despliegue fija objetivos para los dos (compresión de 20 a 30%, par de 1.0 a 2.0 N·m), le da a cada uno un responsable en el plan de acción y pide un experimento diseñado para encontrar un sello y una rosca que cumplan ambos a la vez.

## Cómo llevarlo en StatLab

Inicia un espacio de trabajo con **Proyecto › Nuevo espacio de trabajo…** y elige **QFD**. Aparecen las tres fases con sus revisiones. Agrega la voz del cliente y un análisis de Kano en la primera, la casa de la calidad (**Proyecto › Decisiones › Casa de la calidad…**) en la segunda, y el árbol CTQ y el plan de acción en la tercera. La casa de la calidad calcula la prioridad de cada requisito a partir de las importancias y las calificaciones. Cierra cada fase con **Proyecto › Revisión de fase…** y exporta el despliegue con **Proyecto › Reporte storyboard…**.

## Errores comunes

- **Necesidades con las palabras del equipo.** Los renglones deben ser lo que dijeron los clientes, no lo que suponen los ingenieros.
- **Requisitos que son soluciones.** "Usar un sello de silicón" es una decisión de diseño; "compresión del sello" es un requisito.
- **Una casa demasiado grande.** Treinta necesidades por cuarenta requisitos toman semanas y esconden el mensaje. Quédate con las pocas importantes.
- **Calificar todo.** Una casa llena de 3 no ordena nada. La mayoría de las celdas deben quedar en blanco.
- **Detenerse en la casa.** El punto es desplegar objetivos y acciones para los requisitos principales.

## Comprueba lo aprendido

1. *Importancias 5 y 4, calificaciones 9 y 3 en una columna. ¿Cuál es su prioridad?* 45 + 12 = 57.
2. *¿Qué muestra el techo de la casa?* Los requisitos que se ayudan o se estorban entre sí.
3. *¿Qué fase fija los objetivos y los responsables?* Desplegar.

## Preguntas frecuentes

### ¿QFD es solo para productos?

No. Los servicios también lo usan: las necesidades de un paciente o de un cliente se pueden desplegar a las características de un servicio y a los pasos del proceso que lo entrega.

### ¿Dónde entra el análisis de Kano?

El análisis de Kano clasifica las necesidades en básicas (se dan por hecho y solo se notan cuando faltan), de desempeño (más es mejor) y de encanto (inesperadas). Ayuda a fijar las importancias y a decidir qué necesidades superar.

### ¿Cuál es la diferencia entre QFD y un árbol CTQ?

Un [árbol CTQ](learn:ctq-tree) desglosa una necesidad en sus requisitos medibles. QFD relaciona muchas necesidades con muchos requisitos a la vez y ordena los requisitos según cuánto entregan.
