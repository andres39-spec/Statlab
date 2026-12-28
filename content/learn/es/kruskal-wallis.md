---
title: Prueba de Kruskal-Wallis explicada, con un ejemplo
description: Cómo la prueba de Kruskal-Wallis compara tres o más grupos con rangos, con el estadístico H, la corrección por empates y comparaciones posteriores.
slug: prueba-de-kruskal-wallis
category: hypothesis-tests
tools: stat.nonparametrics.kruskal-wallis
related: one-way-anova, mann-whitney-test, moods-median-test, friedman-test, boxplot, choosing-a-hypothesis-test
updated: 2026-12-02
---

La **prueba de Kruskal–Wallis** compara tres o más grupos independientes sin suponer datos normales. Asigna rangos a todos los valores juntos y pregunta si el rango promedio difiere entre grupos más de lo que permitiría el azar. Es la alternativa por rangos al [ANOVA de un factor](learn:one-way-anova) y la extensión de la [prueba de Mann–Whitney](learn:mann-whitney-test) a más de dos grupos.

## En palabras sencillas

Para comparar tres o más grupos cuando los valores están cargados hacia un lado o tienen unos cuantos extremos, la prueba de Kruskal-Wallis ordena todos los valores juntos del menor al mayor y pregunta si las posiciones de algún grupo quedan más arriba de lo que explicaría el azar. Trabajar con posiciones significa que un solo valor extremo cuenta solo como "el mayor", así que no puede dominar el resultado. Responde si los grupos difieren, y comparaciones posteriores muestran qué pares.

## Cuándo usarla

- Comparar tres o más proveedores, máquinas, lotes o métodos en una medición asimétrica o con atípicos.
- Grupos pequeños donde no se puede revisar la normalidad.
- Datos ordinales, como grados visuales o calificaciones de un panel, de varios grupos.
- Si los grupos son bloques de unidades emparejadas (cada unidad se mide en todas las condiciones), usa la [prueba de Friedman](learn:friedman-test).

## Cómo funciona

Con k grupos de tamaños n₁ … nₖ y N valores en total:

- H₀: los k grupos vienen de la misma distribución.
- H₁: al menos un grupo tiende a dar valores mayores o menores que los demás.

Cuando los grupos tienen formas parecidas, es una prueba de igualdad de medianas.

Pasos:

1. Asigna rangos a los N valores juntos, de 1 a N. Los valores empatados reciben el promedio de sus rangos.
2. Para cada grupo, suma sus rangos (Rⱼ) y calcula su rango medio R̄ⱼ = Rⱼ/nⱼ. Bajo H₀, cada rango medio debería estar cerca de (N + 1)/2.
3. Calcula el estadístico H:

```formula
H = 12 / (N(N + 1)) · Σ Rⱼ² / nⱼ − 3(N + 1)
```

4. Si hay empates, divide H entre un factor de corrección, donde t es el tamaño de cada grupo de empates:

```formula
H_ajust = H / ( 1 − Σ(t³ − t) / (N³ − N) )
```

Bajo H₀, H se acerca a una distribución chi-cuadrada con k − 1 grados de libertad cuando cada grupo tiene al menos unos 5 valores. El valor p es la cola superior.

**¿Qué grupos difieren?** Una H significativa solo dice que los grupos no son todos iguales. Para saber qué pares difieren, un seguimiento común es la prueba de Dunn: compara cada par de rangos medios con un estadístico z y ajusta los valores p por el número de comparaciones (aquí con Bonferroni).

Supuestos: observaciones independientes dentro de cada grupo y entre grupos; una medición continua u ordinal; para la interpretación con medianas, formas parecidas en todos los grupos.

## Ejemplo

Un fabricante de electrónica califica a tres proveedores de un capacitor electrolítico de aluminio. Una prueba clave es la corriente de fuga después de 2 minutos a voltaje nominal, con un límite superior de 10 µA. La corriente de fuga suele ser asimétrica a la derecha. El ingeniero prueba 8 capacitores de cada proveedor, en µA:

| Proveedor | Corriente de fuga (µA) | Mediana |
| --- | --- | --- |
| A | 1.8, 2.4, 1.5, 3.1, 2.0, 1.7, 2.6, 5.9 | 2.2 |
| B | 2.2, 3.4, 2.9, 4.8, 2.7, 3.8, 2.4, 3.3 | 3.1 |
| C | 4.1, 6.3, 3.6, 5.2, 9.8, 4.4, 3.9, 5.5 | 4.8 |

```chart
{"type": "boxplot", "title": "Corriente de fuga por proveedor de capacitores", "groups": [{"name": "Proveedor A", "values": [1.8, 2.4, 1.5, 3.1, 2.0, 1.7, 2.6, 5.9]}, {"name": "Proveedor B", "values": [2.2, 3.4, 2.9, 4.8, 2.7, 3.8, 2.4, 3.3]}, {"name": "Proveedor C", "values": [4.1, 6.3, 3.6, 5.2, 9.8, 4.4, 3.9, 5.5]}], "yLabel": "Corriente de fuga (µA)"}
```

Los 5.9 µA del proveedor A y los 9.8 µA del proveedor C están lejos del resto de sus grupos, y una prueba de Anderson–Darling rechaza la normalidad para el proveedor A (p = 0.016). La prueba de Kruskal–Wallis es una elección natural.

- Al asignar rangos a los 24 valores (2.4 aparece dos veces y recibe el rango 6.5 en ambas): las sumas de rangos son 57.5, 89.5 y 153.0.
- Rangos medios: A 7.19, B 11.19, C 19.13, contra un rango medio general de 12.5.
- H = 12/(24 × 25) × (57.5²/8 + 89.5²/8 + 153²/8) − 3 × 25 = 11.81.
- Corrección por empates: un par de empates, así que H_ajust = 11.81/(1 − 6/13,800) = 11.82.
- gl = 3 − 1 = 2, valor p = 0.0027.

Comparaciones por pares de Dunn, ajustadas con Bonferroni para 3 comparaciones:

| Par | Diferencia de rango medio | z | p ajustado |
| --- | --- | --- | --- |
| A vs B | −4.00 | −1.13 | 0.77 |
| A vs C | −11.94 | −3.38 | 0.002 |
| B vs C | −7.94 | −2.25 | 0.074 |

## Cómo interpretar los resultados

### En palabras sencillas

Los proveedores no dan todos la misma fuga: el valor p, la probabilidad de posiciones así de separadas si los tres proveedores fueran iguales, es 0.0027. Las comparaciones por pares muestran dónde: el proveedor C fuga claramente más que A, mientras que B queda en medio y no es claramente distinto de ninguno con 8 piezas cada uno. Las 24 piezas pasan el límite de 10 microamperes, pero la mediana de C, su valor de en medio, es más del doble de la de A, y su peor pieza casi llega al límite. Más fuga a menudo significa una capa aislante más débil dentro del capacitor, así que revisa más de cerca al proveedor C antes de aprobarlo.

### Los detalles

- **El valor p** de 0.0027 dice que los proveedores no dan todos la misma corriente de fuga.
- **El seguimiento muestra dónde.** Los capacitores del proveedor C fugan claramente más que los del A. El proveedor B queda en medio; la evidencia de que difiere de C es sugerente (p ajustado = 0.074) pero no concluyente con 8 piezas de cada uno.
- **En términos de ingeniería**, las 24 piezas pasan el límite de 10 µA, pero la mediana del proveedor C es más del doble de la del A, y su peor pieza (9.8 µA) está casi en el límite. Una fuga mayor suele indicar una capa de óxido más delgada o menos estable, lo que importa para la vida a alta temperatura. El proveedor C necesita una revisión más a fondo antes de aprobarlo.
- **Los atípicos no movieron el resultado.** En rangos, los 9.8 µA del proveedor C cuentan simplemente como el valor más grande. Un ANOVA habría dado la misma dirección aquí, pero con datos asimétricos como estos su valor p es menos confiable.

## Errores comunes

- **Quedarse en "los grupos difieren".** Kruskal–Wallis no dice qué grupos difieren. Haz después comparaciones por pares ajustadas.
- **Hacer muchas pruebas de Mann–Whitney sin ajuste.** Tres pruebas sin ajustar al 5% cada una elevan bastante arriba de 5% la probabilidad de una falsa alarma.
- **Tratarla como prueba de medianas cuando las formas difieren.** Si un grupo está mucho más disperso, H puede ser significativa con medianas iguales.
- **Ignorar los bloques.** Si cada lote se probó en un día distinto y el día importa, la comparación queda confundida; diseña la prueba para medir los grupos en las mismas condiciones.

## Preguntas frecuentes

### ¿Qué diferencia hay entre Kruskal–Wallis y el ANOVA de un factor?

El ANOVA compara medias y supone datos normales con varianzas iguales. Kruskal–Wallis compara distribuciones de rangos y no necesita ninguna de las dos cosas. Con datos normales el ANOVA es un poco más potente; con datos asimétricos o atípicos Kruskal–Wallis suele ser más confiable.

### ¿Qué significa el estadístico H?

H mide qué tan lejos están los rangos medios de los grupos del rango medio general, ponderados por el tamaño de cada grupo. H = 0 significa que todos los grupos tienen el mismo rango medio. Una H grande significa que los rangos se concentran en algunos grupos.

### ¿Cuántos valores por grupo necesito?

La aproximación chi-cuadrada funciona bien con al menos unos 5 valores por grupo. Con grupos más pequeños, los valores p exactos (de todos los arreglos posibles de rangos) son más precisos.

### ¿Qué prueba posterior uso después de Kruskal–Wallis?

La prueba de Dunn con un ajuste por comparaciones múltiples es la opción más común. Las pruebas de Mann–Whitney por pares con ajuste de Bonferroni son una alternativa más sencilla.
