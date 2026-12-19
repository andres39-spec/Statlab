---
title: Constantes de gráficas de control: A₂, d₂, c₄, D₄ y más, n = 2 a 25
description: Una tabla de las constantes A₂, A₃, c₄, B₃, B₄, d₂, d₃, D₃, D₄ y E₂ para subgrupos de 2 a 25, para qué sirve cada una y cómo se calcula.
slug: constantes-graficas-de-control
category: reference
tools:
related: xbar-r-chart, xbar-s-chart, i-mr-chart, control-charts-explained, formulas, glossary
updated: 2026-12-03
---

Las **constantes de las gráficas de control** convierten el rango promedio o la desviación estándar promedio de tus subgrupos en límites de control y en estimaciones de σ. Cada una depende solo del tamaño de subgrupo n, así que se tabulan una vez. La tabla de abajo las da con cuatro decimales para n = 2 a 25, calculadas a partir de los valores exactos que usa StatLab; StatLab las calcula para cualquier tamaño, así que los subgrupos de tamaño desigual se manejan con exactitud.

## En palabras sencillas

Las gráficas de control, que grafican los valores en orden, necesitan unos cuantos números fijos, llamados constantes, para convertir la dispersión típica de muestras pequeñas en líneas de aviso. Una muestra de cinco piezas muestra un rango más chico del que tiene en realidad todo el proceso, y las constantes corrigen eso en una cantidad que depende solo de cuántas piezas tiene cada muestra. Por eso se calculan una vez y se guardan en una tabla, que lees según el tamaño de tu muestra.

## Para qué sirve cada constante

| Constante | Se usa para | Fórmula |
| --- | --- | --- |
| d₂ | σ a partir del rango promedio | σ̂ = R̄ / d₂ |
| c₄ | σ a partir de la desviación estándar promedio | σ̂ = s̄ / c₄ |
| d₃ | La dispersión del rango | σ de R = d₃σ |
| A₂ | Límites de la gráfica Xbarra a partir de R̄ | x̄̄ ± A₂R̄ |
| A₃ | Límites de la gráfica Xbarra a partir de s̄ | x̄̄ ± A₃s̄ |
| D₃, D₄ | Límites de la gráfica R | LCI = D₃R̄, LCS = D₄R̄ |
| B₃, B₄ | Límites de la gráfica S | LCI = B₃s̄, LCS = B₄s̄ |
| E₂ | Límites de individuos a partir de rangos móviles de n valores | x̄ ± E₂MR̄ |

Con rangos móviles de dos valores consecutivos, la gráfica I-MR habitual, n = 2: E₂ = 2.6587 (a menudo impreso 2.66) y D₄ = 3.2665 (3.267).

## La tabla

```constants
{"from": 2, "to": 25}
```

Un factor inferior (B₃ o D₃) es 0 cuando la fórmula daría un número negativo: un rango o una desviación estándar no pueden ser negativos, así que la gráfica no tiene límite inferior para esos tamaños.

## Cómo se calculan

Todas las constantes salen de tres números para muestras de n valores de una distribución normal:

- **d₂**, el rango promedio en unidades de σ: el valor esperado de máx − mín para n valores normales estándar. No tiene forma cerrada; es la integral de 1 − (1 − Φ(x))ⁿ − Φ(x)ⁿ sobre todos los x, donde Φ es la distribución acumulada normal estándar.
- **d₃**, la desviación estándar de ese rango, de una integral doble del mismo tipo.
- **c₄**, la desviación estándar muestral promedio en unidades de σ:

```formula
c₄ = √(2 / (n − 1)) × Γ(n / 2) / Γ((n − 1) / 2)
```

Las demás se derivan de estas:

```formula
A₂ = 3 / (d₂√n)
A₃ = 3 / (c₄√n)
E₂ = 3 / d₂
D₃ = máx(0, 1 − 3d₃/d₂)
D₄ = 1 + 3d₃/d₂
B₃ = máx(0, 1 − 3√(1 − c₄²)/c₄)
B₄ = 1 + 3√(1 − c₄²)/c₄
```

Los valores de d₂ y d₃ de StatLab vienen de integración numérica con 15 cifras significativas y se comparan con valores de alta precisión; la tabla coincide con las tablas publicadas. Algunas tablas impresas difieren en uno en el último decimal donde derivaron una constante de otras ya redondeadas: D₄ para n = 3 es 2.5746, mientras que 1 + 3(0.888)/1.693 da 2.574.

## Ejemplo

Una línea de maquinado mide 5 ejes cada hora. En 25 subgrupos, la gran media es x̄̄ = 25.002 mm y el rango promedio es R̄ = 0.012 mm. Para n = 5, A₂ = 0.5768, D₄ = 2.1145 y d₂ = 2.3259:

- Gráfica Xbarra: 25.002 ± 0.5768 × 0.012, así que los límites son 24.9951 mm y 25.0089 mm.
- Gráfica R: el límite superior es 2.1145 × 0.012 = 0.0254 mm; D₃ = 0, así que no hay límite inferior.
- La desviación estándar de corto plazo es σ̂ = 0.012 / 2.3259 = 0.00516 mm.

## Preguntas frecuentes

### ¿Por qué StatLab no redondea las constantes?

Las constantes redondeadas agregan pequeños errores a los límites y a Cp y Cpk. StatLab usa los valores exactos, así que sus resultados coinciden con las fórmulas en muchas cifras y no solo en los tres decimales de una tabla impresa.

### ¿Qué pasa cuando los subgrupos tienen tamaños distintos?

Cada subgrupo recibe las constantes de su propio tamaño: sus límites se abren o se cierran con n, y σ se estima ponderando los subgrupos como se describe en las [fórmulas](learn:formulas#graficas-de-control).

### ¿De dónde salen E₂ y el 2.66 de las gráficas de individuos?

E₂ = 3/d₂ para rangos móviles de n valores. Para el rango móvil habitual de dos valores consecutivos, d₂ = 1.1284, así que los límites de individuos son x̄ ± 2.66 MR̄.
