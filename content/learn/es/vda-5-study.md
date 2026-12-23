---
title: Estudio VDA 5: incertidumbre de medición y razones de capacidad
description: Cómo un estudio VDA 5 arma un presupuesto de incertidumbre del proceso de medición y compara la incertidumbre expandida con la tolerancia como Q_MS y Q_MP.
slug: estudio-vda-5
category: msa
tools: stat.quality.gage.vda-5
related: type-1-gage-study, gage-linearity-and-bias, gage-rr-crossed, measurement-system-analysis-explained, chunky-data-check
updated: 2026-12-02
---

Un **estudio VDA 5** juzga un proceso de medición por su **incertidumbre de medición**, siguiendo el volumen 5 de la serie de calidad de la asociación alemana de la industria automotriz (VDA), "Capacidad de los procesos de medición". En lugar de comparar la dispersión de un instrumento con la variación del proceso, enumera cada fuente de incertidumbre, desde la calibración del patrón de referencia hasta la temperatura, las combina en una incertidumbre expandida U y compara 2U con la tolerancia. El mismo enfoque aparece en la norma ISO 22514-7 y se apoya en las reglas generales para expresar la incertidumbre de la GUM (la Guía para la expresión de la incertidumbre de medida). Este artículo presenta la idea a grandes rasgos; la norma misma define qué componentes incluir y cómo evaluar cada uno.

## En palabras sencillas

Toda medición lleva algo de duda: la referencia contra la que se ajustó, la dispersión propia del medidor, la persona, la temperatura, la forma de la pieza. Un estudio VDA 5 lista cada fuente de duda, las suma en una sola incertidumbre total, y la compara con la tolerancia, como un presupuesto que muestra a dónde va cada peso de duda. Entre más pequeña la proporción de la tolerancia que usa la duda, más puedes confiar en una decisión de pasa o no pasa.

## Cuándo usarlo

- Un cliente, típicamente en la cadena de suministro automotriz, pide la capacidad de medición según VDA 5 o ISO 22514-7.
- Necesitas conocer la incertidumbre de un valor medido, por ejemplo para decidir si una pieza cercana a un límite cumple.
- Influyen factores como la temperatura, la forma de la pieza o la sujeción, y un estudio R&R no los captaría.
- Quieres un solo marco que use como entradas resultados que ya tienes, como un [estudio tipo 1 del sistema de medición](learn:type-1-gage-study), un estudio de linealidad y un estudio R&R.

## Cómo funciona

El estudio tiene dos etapas.

**1. El sistema de medición (MS).** Con un patrón de referencia, evalúas las contribuciones propias del instrumento: la incertidumbre de calibración de la referencia, la resolución, la repetibilidad sobre la referencia, el sesgo y la linealidad.

**2. El proceso de medición (MP).** Agregas lo que ocurre en el uso real: la repetibilidad sobre piezas de producción, las diferencias entre operadores o dispositivos, las interacciones, la temperatura, las desviaciones de forma de las propias piezas y la estabilidad en el tiempo.

Cada componente se convierte en una **incertidumbre estándar** u, en unidades de medición:

- **A partir de lecturas repetidas** (evaluación estadística): la desviación estándar, como la s de un estudio tipo 1.
- **A partir de un certificado de calibración:** la incertidumbre expandida declarada dividida entre su factor de cobertura, por lo general U/2.
- **A partir de límites conocidos** sin un valor preferido dentro de ellos, como el sesgo o un rango de temperatura: la semiamplitud a dividida entre √3 (una distribución rectangular).
- **Resolución:** u_RE = RE/√12, la misma regla para un paso de ancho RE.

Los componentes se combinan como la raíz cuadrada de la suma de cuadrados. La resolución y la repetibilidad se traslapan, porque ambas aparecen en la dispersión de las lecturas repetidas, así que solo se usa la mayor de las dos. Después:

```formula
u = √(u₁² + u₂² + … + u_k²)
U = k × u,   k = 2
Q_MS = 2 × U_MS / TOL × 100%
Q_MP = 2 × U_MP / TOL × 100%
```

El factor de cobertura k = 2 da una cobertura de aproximadamente 95%. Los valores máximos que se citan comúnmente son 15% para Q_MS y 30% para Q_MP, y una resolución no mayor que 5% de la tolerancia; revisa la edición de la norma y los requisitos de tu cliente, porque los límites se pueden fijar de otra forma para cada característica.

## Ejemplo

El diámetro de una flecha de 20.000 ± 0.020 mm (TOL = 40 µm) se mide con un micrómetro digital que lee en pasos de 1 µm (2.5% de la tolerancia).

**Sistema de medición.** El patrón de ajuste tiene una incertidumbre de calibración de 0.8 µm (k = 2). Un estudio tipo 1 sobre ese patrón da s = 0.9 µm y un sesgo de 0.6 µm.

| Componente | Cómo se evalúa | u (µm) |
| --- | --- | --- |
| Calibración de la referencia | 0.8/2 | 0.400 |
| Resolución | 1/√12 | 0.289 |
| Repetibilidad sobre la referencia | s | 0.900 |
| Sesgo | 0.6/√3 | 0.346 |

La resolución (0.289) es menor que la repetibilidad (0.900), así que solo entra la repetibilidad:

- u_MS = √(0.400² + 0.900² + 0.346²) = 1.044 µm; U_MS = 2 × 1.044 = 2.09 µm.
- Q_MS = 2 × 2.09/40 = **10.4%**, abajo del límite común de 15%.

**Proceso de medición.** Un estudio R&R con flechas de producción da una repetibilidad de 1.1 µm y un componente de operadores de 0.7 µm. La pieza y el micrómetro pueden diferir hasta ±2 K, lo que para el acero (11.5 × 10⁻⁶ por K) en 20 mm es una semiamplitud de 0.46 µm. La ovalidad de las flechas da una semiamplitud de 0.6 µm.

| Componente | u (µm) | Fracción de u_MP² |
| --- | --- | --- |
| Repetibilidad sobre piezas (mayor que sobre la referencia) | 1.100 | 55.7% |
| Operadores | 0.700 | 22.6% |
| Calibración de la referencia | 0.400 | 7.4% |
| Sesgo | 0.346 | 5.5% |
| Forma de la pieza (0.6/√3) | 0.346 | 5.5% |
| Temperatura (0.46/√3) | 0.266 | 3.2% |

- u_MP = 1.473 µm; U_MP = 2.95 µm.
- Q_MP = 2 × 2.95/40 = **14.7%**, abajo del límite común de 30%.

Estadísticas › Herramientas de calidad › Estudio del sistema de medición › Estudio VDA 5 toma las filas del presupuesto tal cual e imprime u_MS = 1.044 µm, Q_MS = 10.4%, u_MP = 1.473 µm y Q_MP = 14.7%, con la parte de u_MP² de cada componente como en la tabla de arriba, y la zona de conformidad de 19.9829 a 20.0171 mm.

```chart
{"type": "pareto", "title": "Presupuesto de incertidumbre: fracción de la varianza del proceso de medición por componente", "categories": ["Repetibilidad", "Operadores", "Calibración de la referencia", "Sesgo", "Forma de la pieza", "Temperatura"], "counts": [55.7, 22.6, 7.4, 5.5, 5.5, 3.2], "yLabel": "Fracción de u² (%)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Ambas etapas pasan: el micrómetro solo usa cerca de 10% de la tolerancia contra un límite usual de 15%, y todo el proceso de medición, con flechas reales, personas y temperatura, cerca de 15% contra un límite de 30%. El presupuesto muestra dónde actuar: la dispersión del micrómetro en piezas reales y las diferencias entre operadores suman casi 80% de la duda, así que un soporte o una fuerza de medición definida ayudaría más que una mejor referencia. Para proteger las decisiones en los límites, acepta una flecha solo si mide por lo menos la incertidumbre hacia dentro de cada límite, aquí entre 19.9829 y 20.0171 mm.

### Los detalles

- **Las dos etapas pasan.** El micrómetro por sí mismo usa alrededor de 10% de la tolerancia, y el proceso completo alrededor de 15%.
- **El presupuesto muestra dónde actuar.** La repetibilidad sobre piezas y las diferencias entre operadores suman casi 80% de la varianza. Un dispositivo de sujeción o una fuerza de medición definida ayudarían más que un mejor patrón de referencia.
- **U también protege la decisión en los límites.** Una regla común, de la norma ISO 14253-1, es aceptar una pieza solo si su valor medido queda al menos U_MP adentro de cada límite: aquí entre 19.9829 y 20.0171 mm, lo que deja alrededor de 85% de la tolerancia como zona de conformidad.
- **Los componentes pequeños también cuentan.** La temperatura parece menor aquí porque la pieza es corta y del mismo material que el arco del micrómetro; en piezas largas de aluminio puede dominar.

## Errores comunes

- **Omitir componentes que no se midieron.** Un componente faltante hace que U parezca mejor de lo que es. Si una fuente existe, estímala, aunque sea a grandes rasgos con una distribución rectangular.
- **Sumar la resolución y la repetibilidad.** Describen la misma dispersión; usa la mayor.
- **Usar U_MS cuando la decisión necesita U_MP.** La incertidumbre del instrumento sola ignora a los operadores, las piezas y el ambiente.
- **Comparar los valores Q con el %Tolerancia de un estudio R&R.** Q usa 2U, aproximadamente 4 incertidumbres estándar, mientras que el %Tolerancia usa 6σ del estudio R&R. Los números están en escalas distintas.

## Preguntas frecuentes

### ¿En qué se diferencia un estudio VDA 5 de un estudio R&R?

Un estudio R&R separa la variación observada en repetibilidad, reproducibilidad y piezas. Un estudio VDA 5 arma un presupuesto de incertidumbre que también incluye componentes que un estudio R&R no puede ver, como la calibración de la referencia, la temperatura y la forma de la pieza, y usa resultados de un estudio R&R como parte de sus entradas.

### ¿Por qué dividir entre √3?

Cuando solo sabes que un valor está dentro de ±a, sin ningún valor más probable que otro, la desviación estándar de esa distribución rectangular es a/√3.

### ¿Por qué la regla de la resolución es RE/√12?

Una lectura redondeada a un paso de RE puede desviarse hasta RE/2 hacia cualquier lado. Eso es una distribución rectangular con semiamplitud RE/2, cuya desviación estándar es (RE/2)/√3 = RE/√12.

### ¿De dónde vienen los límites de 15% y 30%?

Son los valores que se citan comúnmente de la norma para el sistema de medición y el proceso de medición. Son convenciones, y un cliente puede fijar límites distintos.
