---
title: Prueba Z de 1 muestra: fórmula, ejemplo y cuándo usarla
description: Cómo la prueba Z de 1 muestra compara una media con un objetivo cuando conoces la desviación estándar del proceso, con fórmula, intervalo y un ejemplo.
slug: prueba-z-de-1-muestra
category: basic-statistics
tools: stat.basic.one-z
related: one-sample-t-test, sample-size-1-sample-z, hypothesis-testing-explained, p-value-explained, confidence-intervals-explained, i-mr-chart
updated: 2026-12-02
---

La **prueba Z de 1 muestra** revisa si la media de un proceso difiere de un valor objetivo cuando ya conoces la desviación estándar σ del proceso. Compara la media de la muestra con el objetivo en unidades del error estándar σ/√n y lee el valor p de la distribución normal estándar. Si no conoces σ y tienes que estimarla con la misma muestra, usa la [prueba t de 1 muestra](learn:one-sample-t-test).

## En palabras sencillas

Esta prueba revisa si el promedio de un proceso difiere de un objetivo cuando ya sabes cuánto varía el proceso, por ejemplo por un año de registros estables. Compara qué tan lejos está el promedio de la muestra del objetivo con cuánto se movería por azar un promedio de esa cantidad de piezas. Si no conoces la dispersión del proceso y debes juzgarla con la misma muestra, usa mejor la prueba que compara con un objetivo usando la dispersión de la propia muestra.

## Cuándo usarla

- Un proceso tiene un historial largo y estable (por ejemplo, un año en una [gráfica I-MR](learn:i-mr-chart)), así que su desviación estándar está bien establecida, y quieres saber si un cambio movió la media.
- Estás revisando un lote o un ajuste nuevo contra un valor nominal, con una dispersión conocida del proceso y la medición.
- Estás aprendiendo pruebas de hipótesis: la prueba Z es el caso más sencillo, y la prueba t parte de ella.

En la práctica σ casi nunca se conoce con exactitud. Usa la prueba Z solo cuando la σ conocida venga de muchos más datos que la muestra que pruebas y el proceso haya seguido estable desde entonces.

## Cómo funciona

Hipótesis, con μ la media del proceso y μ₀ el objetivo:

- H₀: μ = μ₀ (la media está en el objetivo).
- H₁: μ ≠ μ₀ (bilateral), o μ > μ₀, o μ < μ₀ (unilateral, elegida antes de ver los datos).

El estadístico de prueba:

```formula
Z = (x̄ − μ₀) / (σ / √n)
```

Bajo H₀, Z sigue la distribución normal estándar. En una prueba bilateral, el valor p es 2 × (1 − Φ(|Z|)), donde Φ es la función de distribución normal estándar. Para H₁: μ > μ₀ es 1 − Φ(Z).

El intervalo de confianza de 95% para la media es:

```formula
x̄ ± z(0.975) · σ / √n,   con z(0.975) = 1.960
```

Supuestos: las observaciones son independientes, σ es conocida, y los datos son aproximadamente normales o n es lo bastante grande para que la media muestral se acerque a una normal.

## Ejemplo

Un torno CNC maquina flechas con un diámetro exterior de 12.000 ± 0.030 mm. Un año de gráficas de individuos muestra un proceso estable con σ = 0.008 mm. Después de un cambio de herramienta, el operador mide 16 flechas consecutivas:

| Diámetro (mm) | | | |
| --- | --- | --- | --- |
| 12.009 | 12.009 | 12.000 | 12.004 |
| 12.005 | 12.005 | 12.022 | 12.002 |
| 12.002 | 12.001 | 12.013 | 12.001 |
| 12.004 | 12.012 | 12.011 | 11.997 |

```chart
{"type": "run", "title": "Diámetro de las flechas después del cambio de herramienta", "y": [12.009, 12.009, 12.000, 12.004, 12.005, 12.005, 12.022, 12.002, 12.002, 12.001, 12.013, 12.001, 12.004, 12.012, 12.011, 11.997], "center": 12.0, "xLabel": "Flecha", "yLabel": "Diámetro (mm)"}
```

El ingeniero prueba H₀: μ = 12.000 contra la alternativa bilateral H₁: μ ≠ 12.000 con α = 0.05.

- Media de la muestra: x̄ = 12.00606 mm.
- Error estándar: σ/√n = 0.008/√16 = 0.002 mm.
- Z = (12.00606 − 12.000)/0.002 = 3.03.
- Valor p = 2 × (1 − Φ(3.03)) = 0.0024.
- IC de 95%: 12.00606 ± 1.960 × 0.002 = 12.0021 a 12.0100 mm.

| N | Media | σ (conocida) | EE de la media | Z | Valor p | IC de 95% |
| --- | --- | --- | --- | --- | --- | --- |
| 16 | 12.00606 | 0.008 | 0.002 | 3.03 | 0.0024 | (12.0021, 12.0100) |

## Cómo interpretar los resultados

### En palabras sencillas

Las 16 flechas promedian 12.006 mm contra el objetivo de 12.000. Si el promedio siguiera en 12.000, una muestra así de alejada aparecería solo una vez de cada 400: ese es el valor p, la probabilidad de una diferencia tan grande por puro azar. Así que el cambio de herramienta movió el diámetro. El rango que atrapa el promedio verdadero 95 veces de cada 100 va de 12.002 a 12.010 mm, y deja fuera el 12.000. El corrimiento le quita margen hacia el límite superior, así que ajusta el desplazamiento del torno unos 0.006 mm hacia abajo para regresarlo al centro.

### Los detalles

- **El valor p** de 0.0024 está muy por debajo de 0.05. Si la media siguiera en 12.000 mm, una media muestral así de alejada saldría apenas una vez de cada 400. El ingeniero concluye que el cambio de herramienta movió la media.
- **El intervalo** dice que la nueva media está entre unos 12.002 y 12.010 mm. No contiene 12.000, lo que coincide con la prueba.
- **Tradúcelo a términos de ingeniería.** Con σ = 0.008 mm, el corrimiento cuesta capacidad. Centrado, Cpk sería 0.030/(3 × 0.008) = 1.25. Con la media en 12.006, Cpk = (12.030 − 12.006)/(3 × 0.008) = 1.00. Un ajuste de offset de unos −0.006 mm en el torno regresa el proceso al centro.
- **Revisa la σ conocida.** La desviación estándar de la muestra aquí es 0.0063 mm, congruente con 0.008 mm. Si la dispersión de la muestra fuera mucho mayor que la σ conocida, la prueba Z exageraría la evidencia y la prueba t sería la opción más segura.

## Errores comunes

- **Usar la desviación estándar de la muestra como σ "conocida".** Eso convierte la prueba en una prueba t con la distribución equivocada, y el valor p sale demasiado pequeño en muestras chicas.
- **Usar una σ de antes de un cambio en el proceso.** Si el cambio de herramienta también cambió la dispersión, la σ anterior ya no aplica.
- **Probar datos que no son independientes.** Las piezas consecutivas de un proceso que se desplaza están correlacionadas. La prueba las trata como independientes y exagera la evidencia.
- **Confundir significativo con importante.** Con muestras grandes, la prueba señala corrimientos de una micra. Compara siempre el intervalo con la tolerancia.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una prueba Z y una prueba t?

La prueba Z usa una σ conocida y la distribución normal. La prueba t estima σ con la muestra y usa la distribución t, que tiene colas más pesadas para tomar en cuenta esa incertidumbre extra. Al crecer n, las dos dan casi la misma respuesta.

### ¿Cuándo es σ realmente "conocida"?

Cuando sale de una gran cantidad de datos anteriores, tomados con el proceso estable y en las mismas condiciones que la muestra que pruebas. Una gráfica de control con muchos subgrupos bajo control es una fuente típica.

### ¿Uso una prueba unilateral o bilateral?

Bilateral, a menos que solo importe una dirección y lo hayas decidido antes de tomar los datos, como probar si un peso de llenado bajó del valor de la etiqueta. Elegir la unilateral después de ver los datos reduce el valor p a la mitad sin justificación.

### ¿Cuántas piezas necesito?

Depende del corrimiento más pequeño que necesites detectar y del riesgo que aceptes. Consulta [tamaño de muestra para Z de 1 muestra](learn:sample-size-1-sample-z).
