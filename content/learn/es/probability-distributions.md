---
title: Distribuciones de probabilidad: densidad, acumulada e inversa
description: La densidad, la acumulada y la inversa de las distribuciones normal, t, chi-cuadrada, F, binomial y Poisson, con ejemplos de planta y fórmulas para calcularlas.
slug: distribuciones-de-probabilidad
category: data
tools: calc.distributions
related: super-calculator, calculator, distribution-plot, normal-distribution-explained, p-value-explained, random-data
updated: 2026-12-03
---

Una **distribución de probabilidad** describe qué tan probable es cada valor de una cantidad aleatoria: el peso de la siguiente botella, el número de piezas defectuosas en una muestra, el estadístico t de una prueba. Tres funciones responden las preguntas que le hacen los ingenieros. La **PDF** da la densidad en un valor (para conteos, la probabilidad de exactamente ese conteo). La **CDF** da la probabilidad de un valor igual o menor que x. La **CDF inversa** convierte una probabilidad de nuevo en un valor, como un percentil o un valor crítico. Seis distribuciones cubren casi todo el trabajo de calidad: normal, t, chi-cuadrada, F, binomial y Poisson.

## En palabras sencillas

No hay dos botellas que pesen exactamente lo mismo, ni dos muestras con el mismo número de piezas malas. Una distribución de probabilidad describe qué tan probable es cada valor posible, como un mapa de dónde es probable que caiga el siguiente valor. Con ella puedes preguntar tres cosas: qué tan probable es un valor exacto, qué tan probable es un valor igual o menor a cierto nivel, y qué valor separa una proporción dada, como el peso que el 99.9% de las botellas no rebasa.

## Cuándo usarlas

- Estimar la proporción de piezas fuera de especificación a partir de la media y la desviación estándar del proceso.
- Encontrar valores críticos para intervalos de confianza y pruebas, como el valor t de un intervalo del 95%.
- Calcular a mano un valor p a partir de un estadístico de prueba.
- Calcular la probabilidad de encontrar k piezas defectuosas en una muestra, o k defectos en una unidad.
- Generar [datos aleatorios](learn:random-data) de una distribución mediante su CDF inversa.

## Cómo funciona

Para un valor x y una probabilidad de cola inferior p:

```formula
PDF:           f(x)     (para conteos: P(X = k))
CDF:           F(x) = P(X ≤ x)
Cola superior: P(X > x) = 1 − F(x)
CDF inversa:   x = F⁻¹(p), el valor con probabilidad p igual o por debajo
```

Para conteos, "al menos k" es 1 − F(k − 1). Las seis distribuciones y para qué sirven:

| Distribución | Parámetros | Uso típico | Nombres en fórmulas |
| --- | --- | --- | --- |
| Normal | media, desviación estándar | Mediciones; proporción fuera de especificación | NORMPDF, NORMCDF, NORMINV |
| t | grados de libertad | Medias con σ estimada; pruebas t, intervalos | TPDF, TCDF, TINV |
| Chi-cuadrada | grados de libertad | Varianzas; pruebas sobre conteos | CHISQPDF, CHISQCDF, CHISQINV |
| F | gl del numerador y del denominador | Razón de dos varianzas; ANOVA | FPDF, FCDF, FINV |
| Binomial | n ensayos, probabilidad p | Piezas defectuosas en una muestra | BINOMPDF, BINOMCDF, BINOMINV |
| Poisson | media | Defectos por unidad, eventos por periodo | POISSONPDF, POISSONCDF, POISSONINV |

StatLab también tiene las distribuciones lognormal, exponencial, Weibull y gamma para tiempos de vida y mediciones sesgadas, la beta para proporciones, y la uniforme y la entera para simulaciones, con los nombres en fórmulas LOGNORM…, EXPON…, WEIBULL…, GAMMA…, BETA… y UNIF….

En StatLab, Calc › Distribuciones de probabilidad calcula cualquiera de ellas para valores que escribes o para una columna completa, y las mismas funciones sirven en la [calculadora](learn:calculator) (fila por fila sobre una columna) y en la [supercalculadora](learn:super-calculator) (Ctrl+K, una respuesta a la vez). Los argumentos son `NORMCDF(x, media, de)`, `NORMINV(p, media, de)` (omite la media y la de para la normal estándar), `TCDF(x, gl)`, `TINV(p, gl)`, `CHISQCDF(x, gl)`, `CHISQINV(p, gl)`, `FCDF(x, gl1, gl2)`, `FINV(p, gl1, gl2)`, `BINOMPDF(k, n, p)`, `BINOMCDF(k, n, p)`, `POISSONPDF(k, media)` y `POISSONCDF(k, media)`. Toda CDF da la cola inferior y toda inversa recibe una probabilidad de cola inferior, así que un valor bilateral del 95% usa 0.975. Algunas funciones antiguas de hojas de cálculo con nombres parecidos son bilaterales o de cola superior; revisa qué convención usa cada fuente.

## Ejemplo

**Normal: proporción fuera de especificación.** Una llenadora trabaja con una media de 500.4 g y una desviación estándar de 0.3 g; los límites son 499.5 y 501.2 g.

- Debajo de 499.5: `NORMCDF(499.5, 500.4, 0.3)` = 0.00135, es decir, 1,350 partes por millón. El límite está 3 desviaciones estándar debajo de la media.
- Arriba de 501.2: `1 - NORMCDF(501.2, 500.4, 0.3)` = 0.00383, o 3,830 ppm (2.67 desviaciones estándar arriba).
- Total: unas 5,180 ppm fuera de especificación. Centrar el proceso reduciría esta cifra.
- El percentil 99.9: `NORMINV(0.999, 500.4, 0.3)` = 501.33 g.

**t: un intervalo de confianza y un valor p.** Diez piezas tienen una media de 12.40 y una desviación estándar de 0.85. `TINV(0.975, 9)` = 2.262, así que el intervalo del 95% para la media es 12.40 ± 2.262 × 0.85 / √10 = 12.40 ± 0.61, de 11.79 a 13.01. Un estadístico t = 2.5 con 9 grados de libertad tiene un valor p bilateral de `2 * (1 - TCDF(2.5, 9))` = 0.034.

**Chi-cuadrada: un intervalo para σ.** Veinte piezas dan s = 0.12. Con 19 grados de libertad, `CHISQINV(0.025, 19)` = 8.907 y `CHISQINV(0.975, 19)` = 32.852. El intervalo del 95% para σ va de √(19 × 0.12² / 32.852) = 0.091 a √(19 × 0.12² / 8.907) = 0.175. Las muestras pequeñas ubican σ solo de forma aproximada.

**F: un valor crítico de ANOVA.** Un ANOVA de un factor con 4 grupos y 20 observaciones tiene 3 y 16 grados de libertad. `FINV(0.95, 3, 16)` = 3.239 es el valor crítico al 5%. Un F observado de 4.2 tiene un valor p de `1 - FCDF(4.2, 3, 16)` = 0.023.

**Binomial: defectuosas en una muestra.** Un proceso produce 2% de piezas defectuosas, y un inspector revisa 50:

- Ninguna defectuosa: `BINOMPDF(0, 50, 0.02)` = 0.364.
- Como máximo 2: `BINOMCDF(2, 50, 0.02)` = 0.922, así que 3 o más ocurre con probabilidad 0.078.

```chart
{"type": "bar", "title": "Probabilidades binomiales, n = 50, p = 0.02", "categories": ["0", "1", "2", "3", "4", "5", "6"], "values": [0.3642, 0.3716, 0.1858, 0.0607, 0.0145, 0.0027, 0.0004], "yLabel": "Probabilidad de exactamente k defectuosas"}
```

Una muestra de 50 no encuentra ninguna defectuosa más de un tercio de las veces, aunque 1 de cada 50 piezas está mal. Por eso las muestras pequeñas no pueden probar una tasa de defectos baja.

**Poisson: defectos por unidad.** Los paneles pintados promedian 1.5 defectos superficiales cada uno. La probabilidad de un panel perfecto es `POISSONPDF(0, 1.5)` = 0.223. La probabilidad de 4 o más defectos es `1 - POISSONCDF(3, 1.5)` = 0.066, más o menos un panel de cada 15.

## Cómo interpretar los resultados

### En palabras sencillas

La llenadora, centrada en 500.4 g con una distancia típica de 0.3 g a ese centro, deja cerca de 5,180 botellas por millón fuera de los límites, la mayoría del lado pesado, así que centrarla reduciría ese número. Un inspector que revisa 50 piezas de un proceso con 2% de malas no encuentra ninguna más de un tercio de las veces, por eso una muestra pequeña y limpia no puede probar una tasa de defectos baja. Los paneles pintados que promedian 1.5 defectos salen perfectos cerca de 22% de las veces. Cada respuesta depende del modelo correcto: revisa que se ajuste a tus datos antes de confiar en sus extremos.

### Los detalles

- **Los valores de la CDF son probabilidades de cola inferior.** Réstalos de 1 para la cola superior, y duplica la cola menor para el valor p bilateral de un estadístico simétrico.
- **Los valores de la CDF inversa son puntos de corte.** TINV(0.975, gl) deja 2.5% por encima; NORMINV(0.999, …) deja 0.1% por encima.
- **Los valores de la PDF de distribuciones continuas son densidades, no probabilidades.** Solo las áreas (diferencias de la CDF) son probabilidades.
- **El modelo importa.** Una CDF normal predice bien las colas solo si el proceso de verdad se acerca a la normal; revísalo con una [gráfica de probabilidad](learn:probability-plot).

## Errores comunes

- **Usar 0.95 en lugar de 0.975** para un valor crítico bilateral del 95%.
- **Errores de uno con los conteos.** P(X ≥ 3) es 1 − BINOMCDF(2, …), no 1 − BINOMCDF(3, …).
- **Confundir los grados de libertad de la F.** Los gl del numerador van primero.
- **Usar la normal para medias de muestras pequeñas.** Con una σ estimada, usa la t; la diferencia es grande por debajo de unos 30 valores.
- **Tomar como exactas las ppm de un ajuste normal.** Las estimaciones de cola son sensibles a la forma de la distribución y a la incertidumbre de la media y la desviación estándar.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una PDF y una CDF?

La PDF da la densidad en un punto (para conteos, la probabilidad de exactamente ese conteo). La CDF la acumula: la probabilidad de un valor igual o menor que x. La CDF es la que usas para "¿qué proporción queda debajo de este límite?".

### ¿Para qué sirve una CDF inversa?

Para convertir una probabilidad en un valor: percentiles, valores críticos para pruebas e intervalos, y números aleatorios a partir de uniformes.

### ¿Puedo calcular esto hoy en StatLab?

Sí. Calc › Distribuciones de probabilidad da densidades, probabilidades acumuladas e inversas para 13 distribuciones, y las mismas funciones sirven en las fórmulas de la [calculadora](learn:calculator) y de la [supercalculadora](learn:super-calculator). Están verificadas contra valores de referencia con al menos 12 cifras significativas. Para ver un área, dibújala con una [gráfica de distribución](learn:distribution-plot).

### ¿Cuándo uso la binomial y cuándo la Poisson?

Usa la binomial para el número de piezas defectuosas entre n inspeccionadas, cada una buena o mala. Usa la Poisson para el número de defectos o eventos en una unidad fija de espacio o tiempo, donde no hay un máximo fijo.
