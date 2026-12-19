---
title: Planes de prueba de confiabilidad: tamaño de muestra sin fallas
description: Cómo dimensionar una prueba de demostración de confiabilidad con cero o una falla permitida, con las relaciones binomial y Weibull y ejemplos.
slug: planes-de-prueba-de-confiabilidad
category: reliability
tools: stat.reliability.test-plans
related: reliability-distribution-analysis, accelerated-life-testing, how-many-samples, acceptance-sampling
updated: 2026-12-02
---

Un **plan de prueba de confiabilidad** te dice cuántas unidades probar, durante cuánto tiempo y cuántas fallas puedes permitir, para demostrar con una confianza declarada que un producto cumple una meta de confiabilidad. El más común es la **prueba de demostración sin fallas** (success run): pruebas n unidades durante un tiempo fijo y la prueba pasa si ninguna falla. Si puedes suponer una forma Weibull, puedes cambiar unidades por tiempo de prueba: menos unidades probadas por más tiempo.

## En palabras sencillas

Antes de que una pieza nueva entre a producción, un cliente puede pedirte que demuestres que dura: por ejemplo, que al menos 95 piezas de cada 100 sobreviven 1,000 horas. Un plan de prueba de confiabilidad te dice cuántas piezas probar, por cuánto tiempo y cuántas fallas puedes permitir para afirmarlo con un grado de certeza dado. El plan más simple es probar un número fijo de piezas y aprobar solo si ninguna falla; probar más tiempo te deja probar menos piezas.

## Cuándo usarlo

- Un cliente o una especificación de diseño pide demostrar "R = 95% a 1,000 horas con 90% de confianza" o una vida B10.
- Debes planear una prueba de validación y necesitas saber el número de unidades y el tiempo de banco antes de comprar piezas.
- Quieres comparar el costo de probar más unidades contra probar menos unidades por más tiempo.
- Planeas una demostración de MTBF para un producto con tasa de falla constante.

## Cómo funciona

**Prueba binomial sin fallas.** Supón que la confiabilidad real al tiempo de misión es exactamente la meta R. La probabilidad de que las n unidades sobrevivan es Rⁿ. La prueba demuestra R con confianza C cuando esa probabilidad es a lo más 1 − C:

```formula
Rⁿ ≤ 1 − C   →   n = ln(1 − C) / ln(R)
```

redondeado hacia arriba. No requiere ningún supuesto sobre la distribución de vida, pero cada unidad debe trabajar el tiempo de misión completo.

**Extensión Weibull (probar más tiempo, usar menos unidades).** Si la vida es Weibull con forma β conocida, una unidad probada k veces el tiempo de misión tiene una confiabilidad de R^(k^β) al final de su prueba. El tamaño de muestra queda:

```formula
n = ln(1 − C) / ( k^β · ln(R) )
```

La prueba no estima la forma β; debe venir de pruebas anteriores o de datos de campo de piezas parecidas, así que el plan vale lo que valga ese supuesto.

**Permitir fallas.** Con hasta r fallas permitidas, busca la n más pequeña para la cual la probabilidad binomial de r fallas o menos, con la probabilidad de falla por unidad p = 1 − R^(k^β), sea a lo más 1 − C.

**Tasa de falla constante (MTBF).** Con el modelo exponencial, las unidad-hora totales para demostrar un MTBF θ con r fallas son T = θ · χ²(C; 2r + 2) / 2, donde χ²(C; ν) es el cuantil C de la distribución chi-cuadrada.

## Ejemplo

Un fabricante de bombas debe demostrar que un nuevo rodamiento de impulsor tiene **R = 0.95 a 1,000 horas con 90% de confianza** (es decir, una vida B5 de al menos 1,000 horas).

**Sin fallas, probando hasta 1,000 horas:**

```formula
n = ln(0.10) / ln(0.95) = −2.3026 / −0.05129 = 44.9  →  45 unidades
```

**Probando más tiempo.** Pruebas anteriores con rodamientos parecidos dieron una forma Weibull de alrededor de 2. Probando hasta 1,500 horas (k = 1.5):

```formula
n = 44.9 / 1.5² = 19.95  →  20 unidades
```

Probar hasta 2,000 horas (k = 2) requiere 44.9 / 4 = 11.2, es decir, 12 unidades. Con solo 10 posiciones en el banco, la prueba debe durar k = (44.9 / 10)^(1/2) = 2.12 veces la misión, unas 2,120 horas.

Tamaños de muestra sin fallas para distintas duraciones y formas supuestas:

| Duración k | β = 1.5 | β = 2 | β = 3 |
| --- | --- | --- | --- |
| 1.0 (1,000 h) | 45 | 45 | 45 |
| 1.25 | 33 | 29 | 23 |
| 1.5 | 25 | 20 | 14 |
| 2.0 | 16 | 12 | 6 |
| 2.5 | 12 | 8 | 3 |

```chart
{"type": "lines", "title": "Unidades para una prueba sin fallas de R = 0.95 con 90% de confianza", "x": ["1.0", "1.25", "1.5", "2.0", "2.5"], "series": [{"name": "β = 1.5", "y": [45, 33, 25, 16, 12]}, {"name": "β = 2", "y": [45, 29, 20, 12, 8]}, {"name": "β = 3", "y": [45, 23, 14, 6, 3]}], "xLabel": "Duración (múltiplo del tiempo de misión)", "yLabel": "Unidades"}
```

**¿Y si β está mal?** El equipo elige 20 unidades por 1,500 horas, suponiendo β = 2. Si la forma real fuera 1.5, pasar la prueba daría solo 1 − 0.95^(20 × 1.5^1.5) = 84.8% de confianza en lugar de 90%. Si fuera 3, la confianza sería de 96.9%. Sobrestimar β hace el plan demasiado permisivo.

**Permitir una falla.** Para tolerar una falla a 1,000 horas, el plan requiere 77 unidades (probabilidad de 0 o 1 fallas = 0.097). A 1,500 horas con β = 2 (p = 1 − 0.95^2.25 = 0.109 por unidad), requiere 35 unidades.

**Para comparar, una prueba de MTBF.** Demostrar un MTBF de 5,000 horas con 90% de confianza y cero fallas requiere T = 5,000 × 4.605 / 2 = 11,513 unidad-hora; con una falla permitida, 5,000 × 7.779 / 2 = 19,449 unidad-hora.

## Cómo interpretar los resultados

### En palabras sencillas

Para respaldar la afirmación con 90% de certeza y sin fallas permitidas, prueba 45 rodamientos por 1,000 horas. Si se desgastan como los rodamientos anteriores, 20 rodamientos probados por 1,500 horas, o 12 por 2,000 horas, la respaldan igual de bien. Ese atajo descansa en el patrón de desgaste supuesto: si los rodamientos en realidad se desgastan más despacio, 20 rodamientos por 1,500 horas dan solo cerca de 85% de certeza. Permitir una falla requiere 77 rodamientos a 1,000 horas. Aprobar respaldra la meta con esa certeza y nada más; una falla significa que el plan no pasa, y la pieza que falló muestra qué arreglar.

### Los detalles

- **Pasar demuestra la meta con la confianza declarada, nada más.** Cero fallas en 45 unidades no significa R = 1; significa que tienes 90% de confianza en que R ≥ 0.95.
- **Una falla es información.** Si una unidad falla, analízala. El plan no se cumple, y el modo de falla te dice qué corregir.
- **Revisa el supuesto de β antes de acortar la prueba.** Menos unidades probadas más tiempo solo es válido si el mecanismo de falla y su forma son los mismos durante el tiempo extendido.

## Errores comunes

- **Tomar β de un manual para un diseño nuevo.** Usa tus propios datos de piezas parecidas y elige un valor conservador (más bajo) si tienes dudas.
- **Probar mucho más allá del tiempo de misión.** Con k = 3 o más puede aparecer un modo de desgaste que nunca ocurre en uso, o un modo temprano débil puede quedar oculto por la extrapolación.
- **Confundir confianza con confiabilidad.** "95% de confiabilidad con 90% de confianza" tiene dos números distintos para dos ideas distintas.
- **Probar en condiciones más suaves que las de uso.** La demostración solo aplica a las condiciones probadas.

## Preguntas frecuentes

### ¿Por qué es tan popular la prueba sin fallas?

Requiere el menor número de unidades para una meta y una confianza dadas, y su regla de pasa o no pasa es sencilla. La desventaja es que una sola falla hace que el plan no se cumpla, aunque el producto sea aceptable.

### ¿Puedo combinar el enfoque Weibull con esfuerzo acelerado?

Sí. Una [prueba acelerada](learn:accelerated-life-testing) convierte horas de prueba a alto esfuerzo en horas equivalentes de uso con un factor de aceleración, que luego entra en la k de la fórmula. Ambos supuestos, β y el factor de aceleración, deben cumplirse.

### ¿Qué relación tiene con el muestreo de aceptación?

Las matemáticas binomiales son las mismas que en el [muestreo de aceptación](learn:acceptance-sampling) por atributos: eliges n y un número de aceptación para que un lote (aquí, un diseño) en la calidad límite tenga poca probabilidad de pasar.

### ¿Qué nivel de confianza uso?

Por lo general lo fijan los clientes y las normas de la industria; 90% y 95% son comunes. Más confianza cuesta unidades: con 95% de confianza, la prueba sin fallas a 1,000 horas de arriba requiere 59 unidades en lugar de 45.
