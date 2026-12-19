---
title: Prueba t pareada: cuándo usarla, fórmula y ejemplo resuelto
description: Cómo la prueba t pareada compara dos mediciones de las mismas unidades y por qué supera a la de 2 muestras al comparar métodos, con un ejemplo.
slug: prueba-t-pareada
category: basic-statistics
tools: stat.basic.paired-t
related: two-sample-t-test, wilcoxon-signed-rank-test, equivalence-test-paired, sample-size-paired-t, gage-linearity-and-bias, one-sample-t-test
updated: 2026-12-02
---

La **prueba t pareada** compara dos mediciones tomadas en las mismas unidades: las mismas piezas antes y después de un tratamiento, o las mismas muestras medidas con dos métodos. Trabaja con las diferencias dentro de cada par, así que la gran variación entre unidades se cancela. Es una [prueba t de 1 muestra](learn:one-sample-t-test) sobre las diferencias, con una diferencia objetivo de cero.

## En palabras sencillas

Cuando los mismos artículos se miden dos veces, como las mismas muestras en dos equipos o las mismas piezas antes y después de un cambio, esta prueba mira la diferencia dentro de cada par. Comparar cada artículo consigo mismo quita las grandes diferencias entre artículos, así que un desplazamiento pequeño y constante resalta, como pesar a las mismas personas en dos básculas de baño en lugar de pesar a personas distintas en cada una.

## Cuándo usarla

- **Comparación de métodos**: dos instrumentos, dos analizadores o dos laboratorios miden el mismo conjunto de piezas o muestras.
- **Antes y después**: las mismas piezas se miden antes y después de un tratamiento térmico, un envejecimiento o un cambio de proceso.
- **Unidades emparejadas**: dos tratamientos aplicados a las dos mitades del mismo panel, o a la cavidad izquierda y derecha del mismo disparo.
- Siempre que cada valor de una columna corresponda a un valor específico de la otra. Si los grupos están formados por unidades distintas, usa la [prueba t de 2 muestras](learn:two-sample-t-test).

## Cómo funciona

Para cada par i, calcula la diferencia dᵢ = xᵢ(segunda) − xᵢ(primera). Luego:

- H₀: μ_d = 0 (no hay diferencia sistemática entre las dos mediciones).
- H₁: μ_d ≠ 0, o > 0, o < 0.

El estadístico de prueba, con d̄ y s_d la media y la desviación estándar de las n diferencias:

```formula
t = d̄ / (s_d / √n),   gl = n − 1
```

El intervalo de confianza para la diferencia media es:

```formula
d̄ ± t(1 − α/2, n − 1) · s_d / √n
```

Supuestos: los pares son independientes entre sí y las diferencias (no los valores originales) son más o menos normales. Los valores originales pueden abarcar un rango amplio; justo en esa situación es donde el emparejamiento ayuda.

## Ejemplo

Un laboratorio de hospital va a incorporar un analizador de química clínica nuevo. Antes de ponerlo en operación, corre 10 muestras de pacientes que cubren el rango de reporte en el analizador actual (A) y en el nuevo (B). Resultados de glucosa, en mg/dL:

| Muestra | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Analizador A | 72 | 75 | 179 | 199 | 235 | 243 | 226 | 237 | 204 | 227 |
| Analizador B | 73 | 78 | 180 | 203 | 232 | 245 | 230 | 242 | 210 | 231 |
| B − A | 1 | 3 | 1 | 4 | −3 | 2 | 4 | 5 | 6 | 4 |

```chart
{"type": "lines", "title": "Glucosa en dos analizadores, las mismas 10 muestras", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], "series": [{"name": "Analizador A", "y": [72, 75, 179, 199, 235, 243, 226, 237, 204, 227]}, {"name": "Analizador B", "y": [73, 78, 180, 203, 232, 245, 230, 242, 210, 231]}], "xLabel": "Muestra", "yLabel": "Glucosa (mg/dL)"}
```

El laboratorio prueba H₀: μ_d = 0 contra una alternativa bilateral.

- Diferencia media: d̄ = 2.70 mg/dL.
- Desviación estándar de las diferencias: s_d = 2.584.
- Error estándar: 2.584/√10 = 0.817.
- t = 2.70/0.817 = 3.30, con 9 grados de libertad.
- Valor p = 0.0092.
- t(0.975, 9) = 2.262, así que el IC de 95% es 2.70 ± 2.262 × 0.817 = 0.85 a 4.55 mg/dL.

Una prueba de Anderson–Darling con las 10 diferencias da p = 0.29, así que la normalidad de las diferencias es razonable.

**¿Qué pasa si ignoras el emparejamiento?** Una prueba t de 2 muestras con las mismas dos columnas da p = 0.93. Las muestras van de 72 a 245 mg/dL, y esa dispersión entre pacientes (desviación estándar de unos 64 mg/dL) tapa una diferencia de 2.7 mg/dL. El emparejamiento la elimina.

## Cómo interpretar los resultados

### En palabras sencillas

El analizador nuevo lee más alto que el actual por 2.7 mg/dL en promedio. El valor p, la probabilidad de una diferencia así de constante si los dos analizadores en realidad coincidieran, es 0.009, así que el desfase es real, no ruido. El rango de valores probables para el desfase verdadero va de cerca de 0.9 a 4.5 mg/dL, completamente dentro de la tolerancia del laboratorio de 6 mg/dL hacia cualquier lado, así que la diferencia es real pero aceptable. Ignorar los pares la escondería, porque los niveles de glucosa de los propios pacientes difieren mucho más que los analizadores. Antes de ponerlo en marcha, grafica cada diferencia contra su nivel para revisar que el desfase no crezca en valores altos.

### Los detalles

- **El valor p** de 0.0092 dice que el analizador nuevo lee sistemáticamente más alto que el actual. La diferencia es real, no ruido.
- **El intervalo** dice que la diferencia está entre unos 0.9 y 4.5 mg/dL. Ese es el número que el laboratorio necesita.
- **Compáralo con lo que importa clínicamente.** Supón que el límite de aceptación del laboratorio para una diferencia sistemática entre analizadores es ±6 mg/dL. Todo el intervalo queda dentro de ese límite, así que la diferencia es real pero aceptable. La significancia estadística y la importancia práctica son preguntas distintas; el intervalo responde ambas.
- **Busca una tendencia.** Una diferencia constante y una proporcional (mayor en valores altos) requieren correcciones distintas. Grafica las diferencias contra el promedio de cada par; si crecen con el nivel, estudia la [linealidad y el sesgo](learn:gage-linearity-and-bias) en todo el rango.

## Errores comunes

- **Analizar datos pareados como dos muestras independientes.** Como muestra el ejemplo, eso puede esconder por completo una diferencia clara.
- **Emparejar datos que en realidad no están pareados.** Ordenar dos columnas por separado y alinearlas crea pares falsos. Los pares deben venir de la misma unidad.
- **Revisar la normalidad en los valores originales.** Solo las diferencias necesitan ser más o menos normales.
- **Usar un valor p significativo para rechazar un método.** Una diferencia pequeña pero constante puede ser muy significativa y aun así aceptable. Para mostrar que dos métodos coinciden dentro de un margen, usa una [prueba de equivalencia para datos pareados](learn:equivalence-test-paired).

## Preguntas frecuentes

### ¿Qué diferencia hay entre una prueba t pareada y una de 2 muestras?

La prueba pareada usa las diferencias dentro de cada unidad, así que la variación entre unidades desaparece. La de 2 muestras compara dos grupos separados y tiene que cargar toda esa variación en su error estándar. Usa la pareada siempre que cada valor tenga una pareja natural.

### ¿Cuántos grados de libertad tiene una prueba t pareada?

El número de pares menos uno. Diez pares dan 9 grados de libertad.

### ¿Y si las diferencias no son normales?

Con 20 o más pares la prueba es robusta a una asimetría moderada. Con menos pares y valores atípicos o diferencias asimétricas, usa la prueba de [Wilcoxon de 1 muestra](learn:wilcoxon-signed-rank-test) sobre las diferencias.

### ¿Cuántos pares necesito?

Depende de la diferencia más pequeña que necesites detectar y de la dispersión de las diferencias. Consulta [tamaño de muestra para t pareada](learn:sample-size-paired-t).
