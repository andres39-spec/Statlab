---
title: Método de Winters: pronóstico de datos estacionales con tendencia
description: Cómo el método de Winters (Holt-Winters) suaviza nivel, tendencia y factores estacionales para pronosticar series estacionales, con un ejemplo trimestral.
slug: metodo-de-winters
category: time-series
tools: stat.time-series.winters
related: decomposition, double-exponential-smoothing, forecast-with-best-arima, time-series-plot
updated: 2026-12-24
---

El **método de Winters**, también llamado suavización exponencial de Holt-Winters, pronostica series que tienen tendencia y un patrón estacional. Extiende la [suavización exponencial doble](learn:double-exponential-smoothing) con una tercera cantidad suavizada: un factor estacional para cada estación del ciclo. Cada periodo actualiza el nivel, la tendencia y el factor de la estación actual, así que el pronóstico sigue los cambios en el crecimiento y en la forma de la temporada.

## En palabras sencillas

Algunos números crecen con los años y además siguen el mismo patrón cada año, como la venta de helados o de aires acondicionados: alta en verano, baja en invierno, un poco más alta cada año. El método de Winters pronostica una serie así llevando tres estimaciones que se actualizan con cada periodo nuevo: el tamaño actual del negocio, qué tan rápido crece, y cuánto suele quedar cada temporada arriba o abajo de ese tamaño. Cada actualización se apoya más en los periodos recientes y menos en los viejos, como confías más en el clima del mes pasado que en el de hace diez años cuando haces la maleta para un viaje.

## Cuándo usarlo

- Una [gráfica de series de tiempo](learn:time-series-plot) muestra un patrón estacional que se repite y una tendencia.
- La tendencia o el patrón estacional pueden cambiar lentamente con los años, así que los índices fijos de una [descomposición](learn:decomposition) se volverían obsoletos.
- Necesitas pronósticos para el siguiente ciclo (los próximos cuatro trimestres o doce meses) que se actualicen con cada periodo nuevo.
- Tienes al menos dos ciclos completos de datos; StatLab necesita dos para fijar sus valores iniciales, y tres o más dan a los índices estacionales más en qué apoyarse.

## Cómo funciona

Primero elige la forma. En la forma **multiplicativa** los índices estacionales son razones (1.30 significa 30% arriba del nivel), adecuadas cuando las oscilaciones crecen con el nivel. En la forma **aditiva** son cantidades que se suman al nivel, adecuadas cuando las oscilaciones mantienen su tamaño.

Para la forma multiplicativa con longitud estacional p y pesos α (nivel), γ (tendencia) y δ (estacional), cada periodo t actualiza:

```formula
ajusteₜ = (Lₜ₋₁ + Tₜ₋₁) · Sₜ₋ₚ
Lₜ = α·(yₜ / Sₜ₋ₚ) + (1 − α)·(Lₜ₋₁ + Tₜ₋₁)
Tₜ = γ·(Lₜ − Lₜ₋₁) + (1 − γ)·Tₜ₋₁
Sₜ = δ·(yₜ / Lₜ) + (1 − δ)·Sₜ₋ₚ
F(t+m) = (Lₜ + m·Tₜ) · S        S el índice más reciente de esa estación
```

La actualización del nivel desestacionaliza la observación nueva con el índice del ciclo anterior para esta estación. La de la tendencia es la misma que en el método de Holt. La estacional mezcla la razón de este periodo al nivel con el índice del ciclo anterior. La forma aditiva resta y suma donde la multiplicativa divide y multiplica. El ajuste del periodo t es el pronóstico hecho un periodo antes, cuando yₜ aún no se conocía, y el error es yₜ − ajusteₜ.

**Valores iniciales.** StatLab los fija como los describe la ayuda del software de calidad habitual: L₀ y T₀ son la ordenada y la pendiente de la recta de mínimos cuadrados de los primeros p valores sobre los periodos 1, …, p, y cada índice estacional es la media, estación por estación, de los datos menos la recta de mínimos cuadrados de toda la serie sobre 1, …, n (la forma aditiva). Para la forma multiplicativa StatLab toma en cambio los datos entre esa recta, cosa que la ayuda no detalla; los índices promedian entonces 1. La actualización empieza en el periodo 1.

**Pesos.** StatLab usa 0.2 para los tres por omisión. También puede buscar los pesos de 0 a 1 que hacen mínima la suma de los errores a un paso al cuadrado: una rejilla con pasos de 0.1 y luego el método de Newton desde los dos mejores puntos y el mejor de cada cara del cubo, de modo que un peso que debe estar en 0 o en 1 se encuentra allí, una opción de StatLab que el software de calidad habitual no ofrece. Con el peso del nivel en 0 el nivel nunca sigue a los datos, así que la tendencia nunca cambia y su peso no influye; la búsqueda lo da entonces como 0.

**Precisión.** MAPE es la media de |eₜ/yₜ| en porcentaje (sobre los valores distintos de 0, que StatLab deja fuera), MAD la media de |eₜ| y MSD la media de eₜ².

**Límites de predicción.** Desde el origen, el último periodo usado, el pronóstico m periodos adelante tiene límites F ± z·dₘ·ΔW, según Brown (1963), como los da la ayuda del software de calidad habitual: ΔW es el error absoluto medio a un paso hasta el origen (en la forma multiplicativa, de yₜ/Sₜ₋ₚ − (Lₜ₋₁ + Tₜ₋₁), en la escala desestacionalizada), z el cuantil normal del nivel, y dₘ, 1.25 en m = 1, crece con m a través del mayor peso θ:

```formula
dₘ = 1.25 · √( (1 + θ/(1 + ν)³ · (1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 + θ/(1 + ν)³ · (1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²)) ),   ν = 1 − θ
```

## Ejemplo

Un fabricante de compresores para aire acondicionado envía la mayoría de sus unidades en primavera y verano. Envíos trimestrales de cinco años:

| Año | T1 | T2 | T3 | T4 |
| --- | --- | --- | --- | --- |
| 1 | 438 | 592 | 687 | 351 |
| 2 | 506 | 684 | 751 | 428 |
| 3 | 522 | 699 | 850 | 446 |
| 4 | 551 | 747 | 898 | 483 |
| 5 | 610 | 806 | 951 | 502 |

Las oscilaciones crecen con el nivel, así que conviene la forma multiplicativa. Valores iniciales: la recta de los cuatro trimestres del año 1 tiene ordenada L₀ = 558.5 y pendiente T₀ = −16.6 por trimestre, que baja porque el año 1 termina en su cuarto trimestre bajo. La recta de los 20 trimestres es 509.41 + 11.018·t, y la razón media de cada trimestre a ella da los índices estacionales 0.8631, 1.1390, 1.3098 y 0.6876.

Con α = γ = δ = 0.2, la primera actualización (año 1, T1):

- Ajuste: (558.5 − 16.6) × 0.8631 = 467.7. Real: 438.
- Nivel: 0.2 × (438 / 0.8631) + 0.8 × 541.9 = 535.01.
- Tendencia: 0.2 × (535.01 − 558.5) + 0.8 × (−16.6) = −17.98.
- Índice de T1: 0.2 × (438 / 535.01) + 0.8 × 0.8631 = 0.8542.

```chart
{"type": "lines", "title": "Envíos trimestrales de compresores y ajustes a un paso de Winters", "x": ["A1 T1", "A1 T2", "A1 T3", "A1 T4", "A2 T1", "A2 T2", "A2 T3", "A2 T4", "A3 T1", "A3 T2", "A3 T3", "A3 T4", "A4 T1", "A4 T2", "A4 T3", "A4 T4", "A5 T1", "A5 T2", "A5 T3", "A5 T4"], "series": [{"name": "Envíos", "y": [438, 592, 687, 351, 506, 684, 751, 428, 522, 699, 850, 446, 551, 747, 898, 483, 610, 806, 951, 502]}, {"name": "Ajuste, α = γ = δ = 0.2", "y": [467.7, 588.9, 654.5, 335.4, 406.9, 556.6, 665.0, 355.0, 472.7, 645.3, 754.2, 415.2, 538.7, 729.4, 855.4, 462.6, 594.4, 808.7, 949.8, 508.9]}], "xLabel": "Trimestre", "yLabel": "Compresores enviados"}
```

El inicio a la baja deja bajos los ajustes de los años 1 y 2, y el método tarda hasta el año 3 en alcanzar la serie; en los 20 trimestres los errores a un paso tienen MAPE 6.82%, MAD 40.77 y MSD 2970.9. Al final del año 5 el nivel es 697.18, la tendencia 12.34 por trimestre y los índices estacionales 0.9075, 1.1993, 1.3845 y 0.7263.

Pronósticos para el año 6, con límites de predicción del 95%:

| Trimestre | T1 | T2 | T3 | T4 |
| --- | --- | --- | --- | --- |
| α = γ = δ = 0.2 | 643.9 | 865.8 | 1016.5 | 542.3 |
| límites del 95% | 543.9 a 743.8 | 763.7 a 967.8 | 912.3 a 1120.8 | 435.6 a 648.9 |
| pesos buscados: α = 0.818, γ = 0.207, δ = 0 | 639.7 | 855.5 | 996.8 | 530.1 |

Para T1: (697.18 + 12.34) × 0.9075 = 643.9, y los límites son 643.9 ± 1.96 × 1.25 × 40.79, con ΔW = 40.79 el error absoluto medio a un paso en la escala desestacionalizada. Los pesos que encuentra la búsqueda de StatLab bajan el MSD a 794.6; con δ = 0 conservan para siempre los índices iniciales. Los dos juegos de pronósticos difieren en 20 unidades como mucho, muy dentro de los límites, así que el plan no depende de los pesos exactos. La planta programa unos 1,000 a 1,020 compresores para el tercer trimestre.

## Cómo interpretar los resultados

### En palabras sencillas

Los envíos van ahora a unos 700 compresores por trimestre, creciendo unos 12 por trimestre, y el tercer trimestre queda alrededor de 38% arriba de ese nivel mientras el cuarto queda como una cuarta parte abajo. Cada estimación un trimestre adelante, hecha antes de conocer el trimestre, falló en promedio por cerca de 7%, sobre todo en los dos primeros años, cuando el método aún se estaba acomodando. Para el año 6 el método espera unos 644, 866, 1,017 y 542 compresores. Para el tercer trimestre da un rango de unos 912 a 1,121 que debería atrapar el número real unas 95 de cada 100 veces, y los rangos se ensanchan cuanto más adelante miran. Otro juego de pesos cambia las estimaciones en 20 como mucho, así que el plan no depende de esa elección. Planea unas 1,000 a 1,020 unidades para el tercer trimestre y actualiza el pronóstico cada trimestre conforme lleguen los envíos reales.

### Los detalles

- **Los índices estacionales** se leen como los de una descomposición: 1.3845 significa que T3 queda cerca de 38% arriba del nivel.
- **El nivel y la tendencia** dan el tamaño desestacionalizado del negocio y su crecimiento actual por periodo.
- **Los pesos** muestran qué se adapta rápido. Un δ grande significa que la forma estacional cambia de un ciclo a otro; uno pequeño, que es estable.
- **Las medidas de precisión** describen los errores a un paso desde el periodo 1, inicio incluido; los pronósticos a un ciclo completo llevan más error, por el que dₘ ensancha los límites.
- **Los límites de predicción** son una regla práctica más que un intervalo exacto: toman los errores a un paso como independientes y el modelo como correcto.

## Errores comunes

- **Muy poca historia.** Con menos de dos ciclos StatLab se niega; con solo dos o tres, cada índice estacional se apoya en dos o tres valores.
- **Usar la forma aditiva cuando las oscilaciones crecen.** Los pronósticos subestiman entonces los picos y sobrestiman los valles conforme sube el nivel. Aquí la forma aditiva falla en promedio por 8.08% contra 6.82%.
- **Sobreajustar los pesos.** Con 20 errores, una búsqueda en tres direcciones puede ajustar ruido; comprueba que los pesos encontrados den pronósticos razonables, como aquí, donde δ = 0 congela la forma estacional.
- **Olvidar los valores iniciales.** El inicio desde el primer ciclo puede ser malo, como la recta descendente del año 1 aquí; cambia los primeros ajustes, las medidas de precisión y, en series cortas, los pesos que parecen mejores.

## Preguntas frecuentes

### ¿Multiplicativo o aditivo?

Observa cómo cambian las oscilaciones estacionales al subir el nivel. Aquí la diferencia entre T3 y T4 creció de 336 unidades en el año 1 a 449 en el año 5, así que conviene la multiplicativa. Si la diferencia se mantiene parecida, usa la aditiva.

### ¿En qué se diferencia el método de Winters de la descomposición?

La descomposición estima una sola recta de tendencia y un conjunto fijo de índices estacionales con toda la historia. El método de Winters actualiza las tres partes cada periodo, así que los años recientes pesan más. Con un patrón estable dan pronósticos parecidos.

### ¿Qué tan lejos puedo pronosticar?

Mecánicamente, tan lejos como quieras: la recta de tendencia continúa y los índices estacionales se repiten. En la práctica, uno o dos ciclos adelante es razonable; más allá domina el supuesto de que la tendencia sigue, y los límites crecen solo a través de dₘ.

### ¿El método de Winters da intervalos de predicción?

Las ecuaciones de suavización solas dan pronósticos puntuales. StatLab añade los límites de Brown, como los da la ayuda del software de calidad habitual: una regla práctica construida con el error absoluto medio a un paso, no un intervalo de un modelo estadístico. En la forma multiplicativa no se escalan por el índice estacional, así que tienen el mismo ancho en una temporada alta que en una baja. Un intervalo exacto necesita un modelo detrás del método, como una forma de espacio de estados de la suavización exponencial o un modelo [ARIMA](learn:arima) estacional.

### ¿En qué difiere StatLab del software de calidad habitual?

La ayuda no dice cómo inicia los índices multiplicativos; StatLab toma la razón media de los datos a la recta de toda la serie. MAPE deja fuera los valores que son 0, donde dividiría entre 0. ΔW es el error absoluto medio de los periodos 1 al origen. Buscar los pesos es una opción propia de StatLab. Elegir un origen de pronóstico dentro de la serie deja que los valores posteriores pongan a prueba los pronósticos.
