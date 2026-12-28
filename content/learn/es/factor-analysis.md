---
title: Análisis factorial con rotación varimax: un ejemplo resuelto
description: Cómo el análisis factorial encuentra factores ocultos detrás de variables correlacionadas, cómo la rotación varimax los aclara y cómo leer las cargas.
slug: analisis-factorial
category: multivariate
tools: stat.multivariate.factor
related: principal-components, item-analysis-cronbachs-alpha, cluster-variables, correlation
updated: 2026-12-26
---

El **análisis factorial** explica las correlaciones entre muchas variables observadas con unos pocos **factores** no observados. Cada variable se modela como una combinación de los factores comunes más una parte única. Cuando seis preguntas de una encuesta en realidad miden dos cosas, por ejemplo la calidad del producto y el servicio, el análisis factorial encuentra esos dos factores y muestra qué preguntas pertenecen a cada uno. Una **rotación**, casi siempre varimax, gira la solución para que cada variable cargue fuerte en el menor número de factores posible, lo que facilita nombrarlos.

## En palabras sencillas

Cuando las personas responden muchas preguntas de una encuesta, sus respuestas suelen venir en paquetes: alguien contento con el producto tiende a calificar alto todas las preguntas sobre el producto. El análisis factorial encuentra esos paquetes, los pocos temas ocultos que mueven las respuestas, y muestra qué preguntas pertenecen a cada tema. Es como notar que una docena de síntomas se reduce a dos enfermedades de fondo.

## Cuándo usarlo

- Tienes un cuestionario (de clientes, de empleados, de auditoría a proveedores) y quieres saber qué preguntas miden lo mismo.
- Quieres construir unas pocas puntuaciones resumen a partir de muchas mediciones correlacionadas.
- Quieres comprobar que una encuesta diseñada alrededor de ciertos temas realmente los mide.
- Tienes muchos resultados de prueba correlacionados y sospechas unas cuantas causas de fondo.

## Cómo funciona

El modelo factorial para variables estandarizadas z con m factores comunes F es:

```formula
zᵢ = ℓᵢ₁F₁ + ℓᵢ₂F₂ + … + ℓᵢₘFₘ + εᵢ
```

Las ℓ son las **cargas**, las correlaciones entre variables y factores cuando los factores no están correlacionados. La **comunalidad** de una variable, hᵢ² = Σ ℓᵢⱼ², es la parte de su varianza que explican los factores comunes; 1 − hᵢ² es su varianza única.

Los pasos:

1. **Elige el número de factores.** Mira los valores propios de la matriz de correlación: una regla común conserva los factores con valor propio mayor que 1, comparando con una gráfica de sedimentación y con lo que tenga sentido.
2. **Extrae.** Este ejemplo usa el método de componentes principales: las cargas del factor j son el j-ésimo vector propio por la raíz cuadrada de su valor propio. La máxima verosimilitud y la factorización de ejes principales son alternativas comunes y dan cargas algo distintas.
3. **Rota.** Cualquier rotación de los factores ajusta igual de bien las correlaciones, así que eliges la más fácil de interpretar. **Varimax** (Kaiser, 1958) es una rotación ortogonal que maximiza la varianza de las cargas al cuadrado dentro de cada factor, empujando cada carga hacia 0 o hacia ±1. Este ejemplo aplica la normalización de Kaiser (filas escaladas por su comunalidad durante la rotación). Las comunalidades no cambian con la rotación.
4. **Nombra los factores** según las variables con cargas rotadas grandes.

## Cómo hacerlo en StatLab

Pon una fila por persona, pieza o lote y una columna por variable. Elige **Estadísticas › Multivariado › Análisis factorial** y escoge de 3 a 50 columnas; las filas con un valor faltante en cualquiera se dejan fuera. Si lo único que tienes es una matriz de correlación o covarianza, como en el ejemplo de abajo, escríbela en la hoja de trabajo, una fila por cada columna (basta la mitad), y elige **Una matriz de correlación o covarianza**, con el número de filas de donde salió si lo sabes. Después elige:

- la **Extracción**: **Componentes principales**, o **Máxima verosimilitud**, que además prueba si los factores bastan;
- el **Número de factores**, o nada para un factor por cada valor propio por encima del promedio;
- la **Rotación**: varimax, quartimax, equimax, orthomax con una gamma tuya, o ninguna, con la normalización de Kaiser marcada salvo que la quites.

StatLab da las cargas rotadas y sin rotar con las comunalidades, la varianza que explica cada factor, los valores propios con una gráfica de sedimentación, los coeficientes de las puntuaciones, una gráfica de cargas y, a partir de filas de datos, las puntuaciones de cada fila en los dos primeros factores como gráfica (todas listadas si lo pides). Puede ordenar las variables por el factor en el que más cargan, y mostrar lo que los factores dejan de la matriz.

Algunas convenciones que conviene saber al comparar con otro software. StatLab busca la mejor rotación desde varios inicios y la termina hasta el último dígito, lista los factores rotados por la varianza que explican, el mayor primero, y hace positiva la carga más grande de cada factor; otro programa puede listarlos en otro orden o con los signos invertidos, y es la misma solución. Cuando la máxima verosimilitud quiere que una variable no tenga varianza propia (un caso Heywood), StatLab resuelve exactamente eso y lo dice, mientras que el software de calidad habitual la mantiene en 0.005 durante la búsqueda, así que otras cargas pueden diferir en el tercer decimal. No ofrece rotaciones oblicuas.

## Ejemplo

Un distribuidor de tornillería encuesta a 120 clientes industriales con seis afirmaciones, cada una calificada en una escala de acuerdo de 1 a 7:

- P1: Las piezas llegan dentro de especificación.
- P2: El acabado superficial es igual de un lote a otro.
- P3: Las piezas duran lo que esperamos.
- P4: Las quejas se responden rápido.
- P5: El soporte técnico es útil.
- P6: Nos avisan a tiempo de los cambios de entrega.

Matriz de correlación:

| | P1 | P2 | P3 | P4 | P5 | P6 |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | 1 | 0.58 | 0.60 | 0.34 | 0.27 | 0.19 |
| P2 | 0.58 | 1 | 0.48 | 0.33 | 0.26 | 0.20 |
| P3 | 0.60 | 0.48 | 1 | 0.29 | 0.19 | 0.17 |
| P4 | 0.34 | 0.33 | 0.29 | 1 | 0.52 | 0.60 |
| P5 | 0.27 | 0.26 | 0.19 | 0.52 | 1 | 0.60 |
| P6 | 0.19 | 0.20 | 0.17 | 0.60 | 0.60 | 1 |

Los valores propios son 2.879, 1.402, 0.523, 0.472, 0.382 y 0.342. Dos son mayores que 1, así que el análisis conserva dos factores, que juntos explican (2.879 + 1.402) / 6 = 71.4% de la varianza.

| Pregunta | F1 sin rotar | F2 sin rotar | Rotado: Producto | Rotado: Servicio | Comunalidad |
| --- | --- | --- | --- | --- | --- |
| P1 | 0.720 | −0.493 | 0.857 | 0.162 | 0.761 |
| P2 | 0.685 | −0.432 | 0.789 | 0.180 | 0.656 |
| P3 | 0.650 | −0.517 | 0.825 | 0.095 | 0.690 |
| P4 | 0.751 | 0.357 | 0.278 | 0.784 | 0.692 |
| P5 | 0.683 | 0.483 | 0.140 | 0.825 | 0.700 |
| P6 | 0.662 | 0.587 | 0.052 | 0.883 | 0.783 |
| Varianza | 2.879 | 1.402 | 2.138 | 2.143 | 4.281 |

Antes de rotar, todas las preguntas cargan 0.65 o más en el primer factor (un factor de satisfacción general), y el segundo factor contrasta P1 a P3 con P4 a P6. Es correcto, pero difícil de usar. Después de la rotación varimax (de unos 45° aquí), la imagen es limpia: P1, P2 y P3 cargan en un factor, **calidad del producto**, y P4, P5 y P6 en el otro, **servicio**.

```chart
{"type": "scatter", "title": "Cargas factoriales rotadas de las seis preguntas", "x": [0.857, 0.789, 0.825, 0.278, 0.14, 0.052], "y": [0.162, 0.18, 0.095, 0.784, 0.825, 0.883], "xLabel": "Carga en calidad del producto", "yLabel": "Carga en servicio"}
```

Los tres puntos de abajo a la derecha son P1 a P3; los tres de arriba a la izquierda son P4 a P6. P4 ("las quejas se responden rápido") tiene una carga secundaria pequeña en calidad del producto (0.278), lo cual tiene sentido: las quejas suelen ser por problemas del producto.

## Cómo interpretar los resultados

### En palabras sencillas

Dos temas explican cerca del 71% de cómo varían las respuestas. Las tres preguntas sobre las piezas, cumplir la especificación, acabado uniforme y durar lo esperado, forman un tema, la calidad del producto. Las tres sobre respuestas, soporte y aviso de cambios en las entregas forman el otro, el servicio. La pregunta sobre responder quejas se inclina un poco también hacia la calidad del producto, lo cual tiene sentido, porque las quejas son sobre todo por las piezas. El distribuidor ahora puede seguir dos calificaciones en lugar de seis respuestas, después de revisar que cada grupo de preguntas sea congruente.

### Los detalles

- **Lee las cargas rotadas.** Las cargas mayores que unos 0.5 en valor absoluto suelen definir un factor; las menores que 0.3 por lo general se ignoran.
- **Revisa las comunalidades.** Una variable con comunalidad baja (digamos menor que 0.3) no la explican los factores comunes y quizá mide otra cosa.
- **Busca cargas cruzadas.** Una pregunta que carga parecido en dos factores es ambigua; considera redactarla de nuevo.
- **Nombra los factores por su contenido y luego revisa la confiabilidad.** Una vez agrupadas las preguntas, usa el [análisis de ítems](learn:item-analysis-cronbachs-alpha) para comprobar que cada grupo forma una escala consistente.

## Errores comunes

- **Leer las cargas sin rotar.** El primer factor sin rotar suele ser un factor general que carga en todo.
- **Muy pocos encuestados.** Con menos de unos 5 a 10 encuestados por pregunta, y menos de unos 100 en total, las cargas son inestables.
- **Conservar factores solo por la regla del valor propio.** Un factor con una sola pregunta, o uno que no puedes nombrar, suele ser ruido.
- **Tratar el análisis factorial y el PCA como lo mismo.** El [PCA](learn:principal-components) resume la varianza total; el análisis factorial modela la varianza compartida. A menudo coinciden, como aquí, pero no siempre.

## Preguntas frecuentes

### ¿Qué diferencia hay entre varimax y las rotaciones oblicuas?

Varimax mantiene los factores no correlacionados. Las rotaciones oblicuas, como promax u oblimin, permiten que los factores se correlacionen, lo que suele ser realista (los clientes contentos con el producto tienden a estar más contentos con el servicio). Entonces se leen una matriz de patrones y una matriz de correlación entre factores.

### ¿Cuántos factores debo conservar?

Usa varias guías a la vez: valores propios mayores que 1, la gráfica de sedimentación, la proporción de varianza explicada y, sobre todo, que cada factor se pueda interpretar y tenga al menos tres preguntas.

### ¿Qué son las puntuaciones factoriales?

Estiman la posición de cada encuestado en cada factor, por ejemplo una puntuación de calidad del producto y otra de servicio. Luego puedes graficarlas, compararlas o usarlas en una regresión como cualquier otra variable.

### ¿Puedo usar el análisis factorial con datos de proceso?

Sí, cuando muchas mediciones dependen de unas pocas causas, como zonas de temperatura o propiedades de la materia prima. En trabajo de proceso el PCA es más común porque requiere menos supuestos.
