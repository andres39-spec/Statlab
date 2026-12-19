---
title: Capacidad automatizada: deja que los datos elijan el modelo
description: Cómo un análisis de capacidad automatizado compara modelos normales, no normales y transformados, elige uno por ajuste y dónde sigue importando tu criterio.
slug: capacidad-automatizada
category: capability
tools: stat.quality.capability.automated
related: individual-distribution-identification, capability-analysis-nonnormal, box-cox-transformation, johnson-transformation, capability-analysis-normal
updated: 2026-12-02
---

Un **análisis de capacidad automatizado** hace por ti el paso de elegir el modelo en un estudio de capacidad. Ajusta a tus datos la distribución normal, varias distribuciones no normales y las transformaciones de Box-Cox y de Johnson, descarta las que no ajustan, elige la mejor de las restantes con una regla declarada y reporta Ppk y las PPM esperadas fuera de especificación con ese modelo. Ahorra tiempo, pero no sustituye una mirada a los datos y a lo que dicen las candidatas sobre la cola.

## En palabras sencillas

Antes de que un análisis de capacidad diga qué tan bien caben las piezas dentro de la especificación, necesita una curva que siga la forma de los datos, y elegirla a mano lleva tiempo. La versión automática prueba muchas curvas a la vez, descarta las que no siguen los datos, elige la mejor de las demás con una regla declarada y reporta el resultado con ella. Ahorra tiempo, pero aun así conviene mirar los datos y cuánto discrepan las curvas candidatas sobre los valores grandes poco comunes.

## Cuándo usarlo

- Haces muchos estudios de capacidad de características cuya forma no conoces de antemano, por ejemplo durante una aprobación de partes de producción con decenas de dimensiones.
- Los datos pueden ser o no normales, y quieres una regla consistente y documentada para elegir el modelo en lugar de decidir caso por caso.
- Quieres ver en una sola tabla cuánto depende la estimación de capacidad del modelo.
- Para una sola característica importante, es un buen primer paso; complétalo con la [identificación de distribución individual](learn:individual-distribution-identification) y las gráficas de probabilidad.

## Cómo funciona

Un procedimiento automatizado típico tiene cinco pasos. Los detalles cambian entre programas; esta es la lógica.

1. **Ajusta las candidatas.** Normal, lognormal, exponencial, Weibull, gamma y otras por máxima verosimilitud; Box-Cox con λ estimada y redondeada; Johnson con la familia elegida a partir de los datos.
2. **Prueba cada ajuste.** Calcula el estadístico de Anderson-Darling y su valor p. Para una transformación, prueba la normalidad de los valores transformados.
3. **Filtra.** Descarta toda candidata con p menor que un corte, comúnmente 0.05.
4. **Elige.** Entre las que quedan, conserva la normal si pasó; si no, toma la de mejor ajuste (A² más pequeño o p más grande), y prefiere el modelo más simple cuando dos están cerca.
5. **Reporta la capacidad** con el modelo elegido: PPM esperadas más allá de cada límite y Ppk. Para comparar candidatas en igualdad de condiciones, Ppk se puede calcular a partir de la fracción esperada fuera de especificación, Ppk = Φ⁻¹(1 − p)/3, que en una transformación es igual al Ppk normal en la escala transformada.

## Ejemplo

Una prensa troquela los agujeros de montaje de unos soportes. La altura de la rebaba no debe pasar de 60 µm (LES = 60, límite natural inferior 0). Estos son 30 soportes, en µm:

39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5, 16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8, 23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1

```chart
{"type": "histogram", "title": "Altura de rebaba de los agujeros troquelados", "values": [39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5, 16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8, 23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1], "usl": 60, "xLabel": "Altura de rebaba (µm)"}
```

La media es 18.38 µm y la desviación estándar 11.26 µm. Las candidatas (valores p de las distribuciones por simulación; valores p de las transformaciones con la prueba de normalidad de los valores transformados):

| Candidata | A² | P | PPM esperadas por encima de 60 µm | Ppk |
| --- | --- | --- | --- | --- |
| Normal | 0.819 | 0.030 | 85 | 1.25 |
| Exponencial | 2.147 | 0.006 | 38,197 | 0.59 |
| Lognormal | 0.384 | 0.40 | 21,096 | 0.68 |
| Weibull (forma 1.74, escala 20.69) | 0.283 | 0.66 | 1,699 | 0.98 |
| Gamma (forma 2.59, escala 7.09) | 0.238 | 0.80 | 5,343 | 0.85 |
| Box-Cox, λ = 0.5 (óptimo 0.33) | 0.275 | 0.64 | 2,714 | 0.93 |
| Johnson SB | 0.229 | 0.79 | 3,328 | 0.91 |

**Filtro:** la normal (p = 0.030) y la exponencial (p = 0.006) quedan fuera. **Elección:** quedan cinco candidatas. La gamma tiene el valor p más grande entre las distribuciones y es un modelo simple de dos parámetros para una magnitud positiva y sesgada a la derecha, así que es la elegida. Su resultado: Ppk = 0.85, con unas 5,300 PPM de soportes por encima de 60 µm.

## Cómo interpretar los resultados

### En palabras sencillas

La curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él) habría aprobado la prensa, con unos 85 soportes por millón arriba del límite, pero no sigue las alturas de rebaba, que tienen una cola larga a la derecha. Todas las curvas que sí las siguen dan una respuesta mucho peor, de unos 1,700 a 21,000 por millón; la elegida, la curva gamma, dice unos 5,300. La cifra exacta es incierta porque las curvas discrepan más allá de la rebaba más alta medida, pero todas coinciden en que la prensa no mantiene sus soportes dentro de la especificación con suficiente margen. Revisa cómo crece la rebaba con el desgaste del punzón.

### Los detalles

- **El modelo normal habría aprobado el proceso.** Con Ppk 1.25 y 85 PPM parece casi capaz. No pasa la prueba de ajuste, y todos los modelos que sí ajustan dan un Ppk mucho menor.
- **La conclusión es sólida; los decimales, no.** Los cinco modelos aceptables dan Ppk de 0.68 a 0.98 y PPM de unas 1,700 a 21,000. Todos dicen que el proceso no es capaz a 1.33. Ese es el hallazgo; 0.85 es la mejor estimación única.
- **Los modelos discrepan en la cola.** Los cinco ajustan bien los 30 valores; difieren más allá de la observación más grande (44.5 µm), donde está el límite. Más datos, o un argumento físico a favor de una familia, acotan la elección.
- **Siguiente paso.** La altura de rebaba crece con el desgaste del punzón y el juego de la matriz. Grafícala contra los golpes desde el último afilado antes de cambiar el modelo o el límite.

## Errores comunes

- **Tomar el modelo elegido como demostrado.** "El mejor ajuste entre los probados" es una clasificación, no una prueba. Mira la gráfica de probabilidad del modelo elegido.
- **Dejar que las transformaciones ganen con demasiada facilidad.** Box-Cox y Johnson se ajustan para que los datos parezcan normales, así que sus valores p de normalidad son optimistas comparados con los de una distribución fija.
- **Usarlo con datos inestables.** Ningún modelo ajusta un proceso que cambió a la mitad. Revisa primero una [gráfica de control](learn:i-mr-chart).
- **Esconder la tabla de comparación.** Un reporte que solo muestra el modelo elegido oculta qué tan sensible es la respuesta. Incluye la tabla, aunque sea en un anexo.

## Preguntas frecuentes

### ¿Por qué preferir la normal cuando ajusta?

Porque el modelo normal es el más conocido, tiene los estimadores mejor entendidos y coincide con la forma en que la mayoría de los clientes espera ver reportada la capacidad. Si ajusta, se gana poco con un modelo más complejo.

### ¿Por qué no elegir simplemente el modelo con el valor p más alto?

Un valor p más alto solo significa menos evidencia contra el modelo. Entre varios modelos que ajustan, las diferencias pequeñas de p son ruido. La sencillez y la plausibilidad física son mejores criterios de desempate.

### ¿El método de percentiles es distinto del Ppk que se muestra aquí?

Sí, un poco. El método de percentiles usa la mediana y el percentil 99.865 de la distribución ajustada; el método Z de la tabla convierte las PPM esperadas en un Ppk. Para el ajuste gamma, el método de percentiles da (60 − 16.08)/(71.53 − 16.08) = 0.79, contra 0.85 del método Z. Consulta el [análisis de capacidad no normal](learn:capability-analysis-nonnormal) para el método de percentiles.

### ¿Cuántos datos necesito para que la elección automática sea confiable?

Treinta valores descartan los modelos claramente equivocados, como aquí. Distinguir modelos parecidos en la cola requiere 100 o más.
