---
title: CDOV: Concepto, Diseño, Optimizar, Verificar para nuevos productos
description: Las cuatro fases de CDOV para desarrollar productos y tecnologías robustos, sus herramientas y revisiones, y un ejemplo resuelto del impulsor de una bomba de jardín.
slug: cdov
category: improvement
tools:
related: dmadv, qfd-explained, ct-tree, doe-explained, fmea-explained, dmaic-explained
updated: 2026-12-23
---

**CDOV es una ruta de cuatro fases para desarrollar un producto o una tecnología nuevos: elegir el Concepto a partir de los requisitos de los clientes, Diseñarlo y entender sus funciones, Optimizar sus ajustes para que funcione bien a pesar del ruido (la variación de materiales, uso y entorno) y Verificar que cumple los requisitos antes del lanzamiento.** Es una ruta de diseño para Six Sigma como [DMADV](learn:dmadv), con el peso en la ingeniería de en medio: saber cómo cada parámetro de diseño impulsa cada función y elegir ajustes que hagan robusto el producto.

## En palabras sencillas

Un producto nuevo tiene que funcionar no solo en el laboratorio, sino también en una cochera fría, con una pieza un poco gastada y en manos de alguien que no leyó el manual. CDOV es un camino de cuatro pasos para diseñar un producto así: elegir la idea que mejor cumple lo que necesitan los clientes, entender cómo cada parte del diseño afecta lo que hace el producto, encontrar los ajustes que lo mantienen funcionando bien a pesar de lo que nadie puede controlar, y demostrarlo en prototipos reales antes del lanzamiento. Es como desarrollar una receta que salga bien en cualquier horno y con cualquier marca de harina, no solo en tu cocina.

## Las cuatro fases

| Fase | Propósito | Herramientas principales | Revisión de fase |
| --- | --- | --- | --- |
| Concepto | Reunir requisitos y elegir un concepto | [Acta](learn:project-charter), [voz del cliente](learn:voice-of-the-customer), análisis de Kano, [casa de la calidad](learn:qfd-explained), matriz de Pugh | Un concepto elegido según los requisitos de los clientes |
| Diseño | Definir las funciones, sus medidas y los riesgos | [AMEF](learn:fmea-explained) de diseño, [árbol CT](learn:ct-tree), diseños factoriales | Un diseño cuyas funciones se entienden y cuyos riesgos se evaluaron |
| Optimizar | Hacer el diseño robusto frente al ruido | [Experimentos diseñados](learn:doe-explained), diseños de superficie de respuesta y de Taguchi, el optimizador de respuesta, simulación Monte Carlo | Ajustes que hacen el diseño robusto frente al ruido |
| Verificar | Demostrar la capacidad y preparar la producción | Análisis de capacidad, [plan de control](learn:control-plan), entrega, lecciones aprendidas | Un diseño capaz, listo para el lanzamiento |

## Cuándo usarla

- Al desarrollar un producto o una tecnología nuevos, sobre todo si el desempeño depende de muchos parámetros de diseño.
- Cuando importa la robustez: el producto debe funcionar con distintos materiales, usuarios y condiciones.
- Cuando el desarrollo de productos de la organización ya trabaja con etapas de concepto, diseño y verificación, y las revisiones de CDOV pueden montarse sobre ellas.

## Ejemplo: el impulsor de una bomba de jardín

Una empresa desarrolla un impulsor para una bomba de jardín pequeña. **Concepto:** los clientes quieren 30 L/min a 2 bar, funcionamiento silencioso y que no se tape con hojas. Se comparan tres conceptos (impulsor abierto, semiabierto y cerrado) contra esos requisitos; el semiabierto gana porque no se tapa. **Diseño:** un [árbol CT](learn:ct-tree) relaciona el caudal y la presión con el ángulo de los álabes, el número de álabes, la holgura de punta y el diámetro de entrada; un AMEF de diseño señala la holgura de punta, que crece conforme se gasta la carcasa. **Optimizar:** un experimento diseñado varía el ángulo y el número de álabes con dos holguras de punta (el ruido). Los ajustes elegidos dan de 31 a 33 L/min con la holgura nueva o gastada, donde el primer diseño caía de 32 a 26 L/min. **Verificar:** 60 prototipos del herramental piloto cumplen el requisito de caudal con capacidad, y el plan de control fija las revisiones para producción.

## Cómo llevarla en StatLab

Inicia un espacio de trabajo con **Proyecto › Nuevo espacio de trabajo…** y elige **CDOV**. Aparecen sus cuatro fases con sus revisiones y listas de verificación, y cada una sugiere sus herramientas y análisis habituales: la voz del cliente, el análisis de Kano, la casa de la calidad y la matriz de Pugh en Concepto; el AMEF de diseño y el árbol CT en Diseño; la simulación Monte Carlo con los análisis de superficie de respuesta, de Taguchi y del optimizador en Optimizar; el análisis de capacidad y el plan de control en Verificar. Agrega las herramientas desde el menú Proyecto, liga a su fase los análisis que corras, cierra cada fase con **Proyecto › Revisión de fase…** y exporta todo el desarrollo como storyboard con **Proyecto › Reporte storyboard…**.

## Errores comunes

- **Optimizar solo para el promedio.** Robustez significa probar el diseño contra el ruido, no solo en condiciones nominales.
- **Elegir un concepto por entusiasmo.** Compara los conceptos contra los requisitos, en una matriz.
- **Verificar solo con prototipos hechos a mano.** Verifica con piezas hechas como las hará producción.
- **Perder las razones.** El storyboard guarda por qué se eligió cada ajuste, algo que el siguiente equipo de diseño necesitará.

## Comprueba lo aprendido

1. *¿Qué busca la fase Optimizar?* Ajustes que mantengan el buen desempeño del diseño a pesar del ruido.
2. *En el ejemplo, ¿cuál era el factor de ruido?* La holgura de punta, nueva o gastada.
3. *¿Qué fase elige entre los conceptos?* Concepto.

## Preguntas frecuentes

### ¿Qué es el ruido en CDOV?

Todo lo que afecta el desempeño pero no se puede o no se quiere controlar durante el uso: la variación del material, el desgaste, la temperatura, cómo usan el producto los clientes. Un diseño robusto sigue funcionando bien cuando el ruido cambia.

### ¿CDOV es solo para productos físicos?

Se creó para productos y tecnologías. Para servicios y procesos de negocio, [DMADV](learn:dmadv) suele encajar mejor.

### ¿CDOV sustituye el proceso de desarrollo de productos de una empresa?

No. Es un conjunto de herramientas y revisiones que se acomoda dentro de él, para asegurar que en cada etapa se atiendan los requisitos de los clientes y la robustez.
