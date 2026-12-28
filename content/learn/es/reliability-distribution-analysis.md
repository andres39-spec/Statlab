---
title: Análisis de Weibull: distribución de confiabilidad con censura
description: Cómo ajustar modelos Weibull, lognormal y exponencial a tiempos de falla con unidades suspendidas, estimar la vida B10 y leer la gráfica de probabilidad.
slug: analisis-de-distribucion-de-confiabilidad
category: reliability
tools: stat.reliability.distribution
related: accelerated-life-testing, reliability-test-plans, regression-with-life-data, warranty-analysis, probability-plot
updated: 2026-12-02
---

El **análisis de distribución de confiabilidad** ajusta un modelo estadístico, por lo general una distribución Weibull, lognormal o exponencial, a los tiempos en que fallaron las unidades. El modelo ajustado convierte unos cuantos resultados de prueba en los números que necesitas: la vida a la que falla el 10% de las unidades (B10), la confiabilidad a un tiempo de misión y la tasa de riesgo. Maneja unidades **censuradas**, las que no habían fallado cuando terminó la prueba, así que no tienes que esperar a que todas se rompan.

## En palabras sencillas

Una prueba de vida rara vez corre hasta que se rompe cada unidad; la detienes, y algunas unidades siguen funcionando. El análisis de distribución de confiabilidad ajusta una curva a los tiempos de falla, contando a los sobrevivientes como "duraron por lo menos esto", y convierte un puñado de resultados en los números que necesitan los ingenieros: la edad en la que falla 1 de cada 10 unidades, la proporción que sigue funcionando a cierta edad, y si las fallas se aceleran con la edad, como llantas que se gastan, o llegan al azar, como piedras que estrellan un parabrisas.

## Cuándo usarlo

- Hiciste una prueba de vida y algunas unidades sobrevivieron hasta el final (censura por la derecha).
- Necesitas una vida B10 o B1 para una revisión de diseño, una estimación de garantía o un intervalo de mantenimiento.
- Quieres saber si las fallas son tempranas (mortalidad infantil), aleatorias o por desgaste.
- Quieres comparar un modelo ajustado con las devoluciones de campo o con lo que afirma un proveedor.

## Cómo funciona

**Elige un modelo.** La distribución Weibull tiene una forma β y una escala η (la vida característica, a la que falla el 63.2% de las unidades):

```formula
R(t) = exp( −(t / η)^β )        F(t) = 1 − R(t)
h(t) = (β / η) · (t / η)^(β − 1)
```

R(t) es la confiabilidad, F(t) la fracción fallada y h(t) la tasa de riesgo, la tasa instantánea de falla de las unidades que siguen funcionando. β < 1 indica un riesgo que baja (fallas tempranas), β = 1 un riesgo constante (la distribución exponencial, fallas aleatorias) y β > 1 un riesgo que sube (desgaste). El modelo lognormal supone que ln(t) es normal y se usa para grietas por fatiga y algunas fallas electrónicas.

**Estima los parámetros.** Hay dos métodos comunes:

- **Máxima verosimilitud (MLE)** busca los valores de β y η que hacen más probables los datos observados. Una falla aporta su densidad f(t); una unidad censurada aporta R(t), la probabilidad de sobrevivir ese tiempo. Es el método por omisión en la mayoría de los casos y el mejor cuando hay mucha censura.
- **Regresión de rangos** grafica cada falla en una probabilidad acumulada estimada y ajusta una recta. La estimación usual es la aproximación de Bernard al rango de mediana, donde i es el orden de la falla y n el número de unidades probadas:

```formula
F̂ᵢ ≈ (i − 0.3) / (n + 0.4)
```

En papel Weibull, ln(−ln(1 − F)) es lineal en ln(t), con pendiente β. Este ejemplo hace la regresión de ln(t) sobre ln(−ln(1 − F̂)), la convención que recomienda la mayoría de los manuales de Weibull. Si hay suspensiones entre fallas, primero hay que ajustar los rangos (método de Johnson); en este ejemplo todas quedan después de la última falla, así que se usan los rangos de mediana sin ajuste.

**Calcula las cantidades.** La vida B10 resuelve F(t) = 0.10:

```formula
B10 = η · (−ln 0.90)^(1/β)
```

## Ejemplo

Una planta de motores prueba 12 rodamientos de ventilador en un banco a carga nominal. La prueba termina a las 2,000 horas. Fallan nueve rodamientos; tres siguen funcionando (2,000+).

| Orden i | Horas | Rango de mediana F̂ |
| --- | --- | --- |
| 1 | 455 | 0.0565 |
| 2 | 760 | 0.1371 |
| 3 | 935 | 0.2177 |
| 4 | 1,080 | 0.2984 |
| 5 | 1,195 | 0.3790 |
| 6 | 1,310 | 0.4597 |
| 7 | 1,440 | 0.5403 |
| 8 | 1,570 | 0.6210 |
| 9 | 1,785 | 0.7016 |
| – | 2,000+ (3 unidades) | – |

Para la primera falla, F̂ = (1 − 0.3) / (12 + 0.4) = 0.0565. En escalas Weibull, los nueve puntos quedan cerca de una recta (correlación 0.996):

```chart
{"type": "scatter", "title": "Gráfica de probabilidad Weibull de las fallas de rodamientos", "x": [6.12, 6.633, 6.841, 6.985, 7.086, 7.178, 7.272, 7.359, 7.487], "y": [-2.845, -1.914, -1.404, -1.037, -0.741, -0.485, -0.252, -0.03, 0.19], "fit": true, "xLabel": "ln(horas)", "yLabel": "ln(−ln(1 − F))"}
```

Los ajustes:

| Método | Forma β | Escala η (h) | B10 (h) |
| --- | --- | --- | --- |
| Máxima verosimilitud | 2.37 | 1,683 | 650 |
| Regresión de rangos | 2.33 | 1,639 | 624 |

El ajuste por máxima verosimilitud da un intervalo de confianza aproximado de 95% para β de 1.35 a 4.15 (aproximación normal en escala logarítmica), así que el riesgo claramente sube: estos rodamientos fallan por desgaste. Con el modelo MLE:

- B10 = 1,683 × (0.10536)^(1/2.37) = 650 horas; B1 = 241 horas.
- Confiabilidad a 1,000 horas: R = exp(−(1000/1683)^2.37) = 0.747, así que cerca de una cuarta parte de los rodamientos falla antes de 1,000 horas.
- Riesgo a 1,000 horas: 0.00069 por hora, cerca del 6.9% de los rodamientos sobrevivientes cada 100 horas, y en aumento.
- Vida media: 1,491 horas.

Al comparar modelos por log-verosimilitud: Weibull −73.42, lognormal −73.16, exponencial −76.64. La exponencial ajusta claramente peor. Weibull y lognormal ajustan casi igual de bien, algo típico con nueve fallas; la B10 lognormal sería de 685 horas. Elige entre ellas según la física (la fatiga por contacto de rodadura suele modelarse con Weibull) y reporta la respuesta más conservadora cuando la decisión esté cerrada.

En StatLab, **Estadísticas › Confiabilidad/Supervivencia › Análisis de distribución…** toma las horas y una columna que dice qué rodamientos seguían funcionando, o simplemente las 2,000 horas a las que se detuvo la prueba. Da la fila de máxima verosimilitud de arriba con un intervalo del 95% para cada número (de 359 a 1,179 horas para la B10, de 47.3% a 89.2% todavía funcionando a 1,000 horas), y dibuja la parte que sigue funcionando, la gráfica de probabilidad y la tasa de falla. **Qué distribución se ajusta mejor** pone los tres modelos lado a lado, y **Ajustar por** cambia a la regresión de rangos. Los valores predeterminados del software de calidad habitual son los mismos: máxima verosimilitud, intervalos normales (en el logaritmo para β, η y las vidas) y rangos medianos para los puntos de la gráfica.

## Cómo interpretar los resultados

### En palabras sencillas

Estos rodamientos se desgastan: la tasa de fallas sube con la edad, así que reemplazarlos a una edad fija ayudaría. Se espera que falle un rodamiento de cada diez hacia las 650 horas, y cerca de una cuarta parte hacia las 1,000 horas. Nueve fallas dejan mucha incertidumbre, así que da el rango de valores probables junto con esos números, no solo la cifra suelta. Aquí dos tipos de curva se ajustan casi igual de bien; elige la que coincide con cómo fallan físicamente los rodamientos y reporta la respuesta más cautelosa. No te apoyes en las fallas más tempranas que predice la curva, como 1 de cada 100, porque ahí solo hay uno o dos resultados de prueba.

### Los detalles

- **Revisa primero la gráfica de probabilidad.** Puntos que se curvan lejos de la recta, o dos grupos con pendientes distintas, indican un modelo equivocado o modos de falla mezclados. Analiza cada modo por separado.
- **Lee β para entender el mecanismo de falla.** Un β cercano a 1 dice que el reemplazo preventivo no ayuda; un β muy por arriba de 1 dice que reemplazar a una edad fija sí ayuda.
- **Reporta la vida que necesitas, con su intervalo.** Una B10 de 650 horas a partir de nueve fallas tiene mucha incertidumbre; da sus límites de confianza, no solo el valor puntual.
- **No extrapoles demasiado.** La B1 depende de la cola inferior del modelo, donde solo tienes uno o dos datos.

## Errores comunes

- **Descartar las unidades sobrevivientes.** Analizar solo las nueve fallas hace que los rodamientos parezcan mucho peores de lo que son. Las unidades censuradas aportan información.
- **Suponer una tasa de falla constante.** Aquí el modelo exponencial daría una B10 de solo 194 horas, menos de un tercio del valor Weibull; con β < 1 el error va en sentido contrario.
- **Mezclar modos de falla.** Una fractura de jaula y un desconchado de pista tienen distribuciones distintas; juntarlos curva la gráfica.
- **Usar rangos medios o i/n.** Sesgan los puntos graficados; los rangos de mediana son el estándar.

## Preguntas frecuentes

### ¿Uso máxima verosimilitud o regresión de rangos?

Usa máxima verosimilitud cuando haya muchas suspensiones o necesites intervalos de confianza; aprovecha bien las unidades censuradas. La regresión de rangos es fácil de revisar a mano y algunas industrias la prefieren para muestras pequeñas y completas. Cuando ambas coinciden, como aquí, cualquiera sirve.

### ¿Qué significa la vida característica η?

Es el tiempo al que ha fallado el 63.2% de las unidades, sin importar β, porque F(η) = 1 − e⁻¹. Fija la escala de la distribución; β fija la forma.

### ¿Cuántas fallas necesito?

Se puede ajustar una Weibull con tres o cuatro fallas, pero la forma queda mal definida con menos de unas diez. Si conoces β por pruebas anteriores en piezas parecidas, un [plan de prueba](learn:reliability-test-plans) puede demostrar confiabilidad con pocas fallas o ninguna.

### ¿Y si no falló ninguna unidad?

Entonces no se puede ajustar una distribución, pero con β conocida por pruebas anteriores de la misma falla las horas prometen de todos modos una vida mínima. Si los 12 rodamientos hubieran funcionado 2,000 horas sin una falla, con β = 2.37 y 95% de confianza:

```formula
η ≥ (Σ tᵢ^β / −ln 0.05)^(1/β) = (12 · 2000^2.37 / 2.9957)^(1/2.37) = 3,592 horas,   B10 ≥ 1,390 horas
```

StatLab lo da cuando se llena **Forma supuesta**; los manuales de confiabilidad lo llaman Weibayes.

### ¿Y si las unidades fallan de varias formas?

Da la columna que dice qué falló y elige **Cuánto acorta la vida cada forma de fallar**. StatLab ajusta cada modo de falla con las fallas de los demás contadas como todavía funcionando, los junta como riesgos en competencia y muestra cuál sería la vida sin cada uno, que es lo más que se puede ganar al corregirlo.

### ¿Y si las unidades solo se revisan de vez en cuando?

Entonces de cada falla solo se sabe que cayó entre dos revisiones (censura por intervalo). Da la última revisión en que cada unidad funcionaba y la primera en que ya había fallado; anotar la revisión como el tiempo de falla haría ver las vidas más largas de lo que son.

### ¿Qué diferencia hay entre la vida B10 y el MTTF?

B10 es el tiempo al que falla el 10% de las unidades. El MTTF es la media de la distribución. En fallas por desgaste la media queda muy lejos del punto donde empiezan las fallas, así que B10 o B1 son mejores metas de diseño.
