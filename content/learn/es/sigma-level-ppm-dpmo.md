---
title: Nivel sigma, PPM y DPMO explicados, con tabla de conversión
description: Qué significan el nivel sigma, las PPM, los DPU y los DPMO, cómo convertir entre ellos con y sin el desplazamiento de 1.5 sigma, y por qué seis sigma son 3.4 por millón.
slug: nivel-sigma-ppm-dpmo
category: capability
tools:
related: six-sigma-explained, process-capability-explained, cp-cpk-pp-ppk, normal-distribution-explained, capability-binomial
updated: 2026-12-02
---

**Las PPM son el número de piezas defectuosas por millón, los DPMO son el número de defectos por millón de oportunidades de defecto, y el nivel sigma traduce cualquiera de los dos al número de desviaciones estándar que caben entre la media del proceso y el límite de especificación más cercano.** Por la convención que usa Six Sigma, el nivel sigma supone que la media del proceso se desplazará 1.5 desviaciones estándar con el tiempo. Por eso un proceso "seis sigma" se cita con 3.4 defectos por millón de oportunidades, aunque un proceso perfectamente centrado con límites en ±6σ produciría solo unos 0.002 por millón. Este artículo explica cada medida y da una tabla de conversión calculada con la distribución normal.

## En palabras sencillas

La calidad a menudo se reporta como un conteo por millón: piezas defectuosas por millón, o defectos por millón de oportunidades de defecto, lo que importa cuando una tarjeta tiene cientos de lugares donde algo puede salir mal. Una tercera forma de decir lo mismo es un nivel: cuántas dispersiones del proceso, medidas como la distancia típica de una pieza al promedio, caben entre el promedio y el límite más cercano, como contar cuántos anchos de auto caben entre un auto y la orilla del camino. Este artículo muestra cómo pasar de una a otra y por qué las tablas usuales suponen que el proceso se correrá un poco con el tiempo.

## PPM: piezas defectuosas por millón

Las PPM cuentan **unidades** que fallan, escaladas a un millón:

```formula
PPM = (unidades defectuosas / unidades inspeccionadas) × 1,000,000
```

Si 18 de 12,000 soportes fallan la revisión final, PPM = 18 / 12,000 × 1,000,000 = 1,500. Las PPM son lo que la mayoría de los clientes sigue en la evaluación de proveedores, y es lo que un [análisis de capacidad](learn:process-capability-explained) estima con la distribución ajustada.

## DPU, DPO y DPMO: defectos y oportunidades

Los productos complejos pueden tener varios defectos en una unidad. Una tarjeta electrónica puede tener a la vez un componente faltante, un puente de soldadura y una pieza equivocada. Contar defectos en lugar de unidades defectuosas usa tres medidas relacionadas:

- **DPU**, defectos por unidad: defectos totales entre unidades inspeccionadas.
- **DPO**, defectos por oportunidad: defectos totales entre (unidades × oportunidades por unidad).
- **DPMO**, defectos por millón de oportunidades: DPO × 1,000,000.

```formula
DPMO = defectos / (unidades × oportunidades por unidad) × 1,000,000
```

Una **oportunidad** es un lugar donde podría ocurrir un defecto que le importa al cliente y que realmente revisas: cada unión de soldadura, cada colocación de componente, cada campo de una factura. Las oportunidades permiten comparar una pieza sencilla con una compleja, pero solo si se cuentan con honestidad. Inflar el número de oportunidades (contar cada superficie como un lugar para un rayón, por ejemplo) hace que los DPMO se vean mejor sin ningún cambio en el proceso.

## Nivel sigma (Z)

En un proceso normal, el nivel sigma es la distancia de la media al límite de especificación medida en desviaciones estándar, que suele escribirse Z:

```formula
Z = (LSE − x̄) / σ
```

Con límites a ambos lados, usa el más cercano, o convierte la fracción defectuosa total en un Z unilateral equivalente, a veces llamado **Z.bench**. Un proceso con el límite más cercano a 3σ tiene Z = 3, lo mismo que Cpk = 1.00. En general, Z = 3 × Cpk.

Para pasar de una fracción defectuosa p a un nivel sigma, inviertes la distribución normal: Z = Φ⁻¹(1 − p), donde Φ⁻¹ es la función inversa de la distribución acumulada normal estándar.

## El desplazamiento de 1.5σ y por qué seis sigma son 3.4 DPMO

El método Six Sigma, desarrollado en Motorola en los años ochenta, agrega una convención: a largo plazo se supone que la media de un proceso se desplaza hasta 1.5 desviaciones estándar respecto a donde estaba en un estudio de corto plazo. Así, un proceso cuyos datos de corto plazo dejan el límite más cercano a 6σ se supone que, a largo plazo, entregará una media a solo 4.5σ de ese límite:

```formula
tasa de defectos de largo plazo = Φ(−(Z_corto plazo − 1.5))
proceso 6σ: Φ(−4.5) = 0.0000034 = 3.4 DPMO
```

En esta convención solo cuenta la cola más cercana a la media desplazada; la cola lejana es despreciable de unos 3σ en adelante.

El desplazamiento es una regla práctica, no una ley. Algunos procesos se desplazan más y otros casi nada, y la cifra de 1.5 se ha debatido desde que se introdujo. Lo que importa en la práctica es decir qué convención usas: un nivel sigma citado "con el desplazamiento de 1.5σ" y uno calculado directamente con datos de largo plazo no son el mismo número.

## Tabla de conversión

La tabla usa la distribución normal estándar. La segunda y la tercera columnas siguen la convención de Six Sigma (desplazamiento de 1.5σ, solo la cola más cercana). La última columna es el proceso centrado con límites en ±Z, ambas colas, sin desplazamiento.

| Nivel sigma (Z) | DPMO con desplazamiento de 1.5σ | Rendimiento con desplazamiento | PPM, centrado, sin desplazamiento |
| --- | --- | --- | --- |
| 1.0 | 691,462 | 30.85% | 317,311 |
| 1.5 | 500,000 | 50.00% | 133,614 |
| 2.0 | 308,538 | 69.15% | 45,500 |
| 2.5 | 158,655 | 84.13% | 12,419 |
| 3.0 | 66,807 | 93.32% | 2,700 |
| 3.5 | 22,750 | 97.72% | 465 |
| 4.0 | 6,210 | 99.38% | 63 |
| 4.5 | 1,350 | 99.865% | 6.8 |
| 5.0 | 233 | 99.977% | 0.57 |
| 5.5 | 32 | 99.9968% | 0.038 |
| 6.0 | 3.4 | 99.99966% | 0.002 |

```chart
{"type": "bar", "title": "DPMO en cada nivel sigma, con el desplazamiento de 1.5 sigma", "categories": ["2σ", "3σ", "4σ", "5σ", "6σ"], "values": [308538, 66807, 6210, 233, 3.4], "yLabel": "Defectos por millón de oportunidades"}
```

Hay dos cosas que resaltan. Cada sigma adicional reduce la tasa de defectos por un factor grande y creciente, por eso pasar de 3σ a 4σ suele ser alcanzable y pasar de 5σ a 6σ es difícil. Y las dos convenciones dan números muy distintos en el mismo nivel sigma: 3σ significa 66,807 DPMO con el desplazamiento pero 2,700 PPM sin él. Revisa siempre qué convención usa una cifra.

## Ejemplo resuelto: ensamble de tarjetas electrónicas

Una línea arma 1,200 tarjetas de control en una semana. Cada tarjeta tiene 40 oportunidades que revisan la inspección óptica automática y la prueba (colocaciones de componentes y uniones de soldadura que importan). La inspección registra 57 defectos, encontrados en 52 tarjetas; algunas tarjetas tenían más de uno.

- **DPU** = 57 / 1,200 = **0.0475** defectos por tarjeta.
- **DPO** = 57 / (1,200 × 40) = 57 / 48,000 = **0.0011875**.
- **DPMO** = 0.0011875 × 1,000,000 = **1,187.5**.
- **Nivel sigma**, con el desplazamiento: Z = Φ⁻¹(1 − 0.0011875) + 1.5 = 3.04 + 1.5 = **4.54**.

Ahora mira la misma semana desde el lado del cliente:

- **PPM defectuosas** = 52 / 1,200 × 1,000,000 = **43,333**: alrededor del 4.3% de las tarjetas necesitó reparación.
- **Rendimiento a la primera** = 1,148 / 1,200 = **95.7%**. El modelo de Poisson, que estima la fracción de unidades sin defectos como e^(−DPU), da e^(−0.0475) = 95.4%, cerca del valor observado.
- El nivel sigma equivalente para 43,333 PPM, con el desplazamiento, es Φ⁻¹(1 − 0.04333) + 1.5 = **3.21**.

La misma semana es "4.5 sigma" contada por oportunidad y "3.2 sigma" contada por tarjeta. Ninguna está mal; responden preguntas distintas. Los DPMO comparan procesos de distinta complejidad; las PPM y el rendimiento te dicen cuántas tarjetas requieren retrabajo. Reporta la que corresponda a la decisión y di cuál es.

## Nivel sigma e índices de capacidad

Para un proceso normal y estable con media x̄ y σ de corto plazo:

- Z_corto plazo = 3 × Cpk.
- Z_largo plazo = 3 × Ppk, calculado con la desviación estándar global.
- Con la convención de 1.5σ, un nivel sigma de 6 corresponde a Cp = 2.00 y a un Cpk de largo plazo de 1.5 (6σ − 1.5σ = 4.5σ = 3 × 1.5).

El artículo [Cp, Cpk, Pp y Ppk](learn:cp-cpk-pp-ppk) explica la diferencia entre las desviaciones estándar de corto y largo plazo, que es lo que el desplazamiento de 1.5σ intenta aproximar cuando solo tienes datos de corto plazo.

## Errores comunes

- **Mezclar convenciones.** Comparar un nivel sigma calculado con el desplazamiento contra uno calculado sin él.
- **Contar oportunidades con generosidad.** Duplicar las oportunidades reduce los DPMO a la mitad y sube el nivel sigma sin ninguna mejora real.
- **Aplicar tablas basadas en la normal a datos sesgados.** Con datos no normales, calcula la fracción defectuosa con la distribución correcta o con los conteos, y después convierte.
- **Citar un nivel sigma con unos cuantos defectos.** Tres defectos en 10,000 unidades dan una estimación con un intervalo de confianza muy amplio; reporta también los conteos.

## Preguntas frecuentes

### ¿Por qué seis sigma son 3.4 defectos por millón y no 0.002?

Porque la convención de Six Sigma supone que la media del proceso se desplaza 1.5σ a largo plazo. Con el límite más cercano entonces a 4.5σ, la cola más allá de él es de 3.4 por millón. Un proceso centrado con límites en ±6σ y sin desplazamiento daría unos 0.002 por millón, contando ambas colas.

### ¿Cuál es la diferencia entre PPM y DPMO?

Las PPM cuentan unidades defectuosas por millón de unidades. Los DPMO cuentan defectos por millón de oportunidades, y cada unidad tiene varias oportunidades. Una unidad con tres defectos suma uno al conteo de PPM y tres al de DPMO.

### ¿Cómo convierto un Cpk a nivel sigma?

Multiplica por 3 para obtener el Z de corto plazo: un Cpk de 1.33 es Z = 4. Con la convención de Six Sigma, ese Z de corto plazo es el nivel sigma, y la tasa de defectos esperada a largo plazo es Φ(−(Z − 1.5)), unos 6,210 DPMO para Z = 4.

### ¿Un proceso de 3 sigma es suficiente?

Depende del costo de un defecto y de cuántos pasos recorre el producto. Con la convención del desplazamiento, 3σ significa alrededor de 6.7% de defectos por oportunidad, lo que se acumula rápido con muchas oportunidades o pasos de proceso. Para una sola característica no crítica de un proceso estable y centrado, 3σ significa alrededor de 0.27% fuera de los límites.
