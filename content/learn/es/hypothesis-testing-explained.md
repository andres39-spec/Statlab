---
title: Pruebas de hipótesis explicadas para ingenieros, con ejemplo
description: Cómo funcionan las pruebas de hipótesis: hipótesis nula, estadístico de prueba, valor p, alfa, errores y potencia, con un ejemplo resuelto.
slug: pruebas-de-hipotesis
category: hypothesis-tests
tools:
related: p-value-explained, confidence-intervals-explained, choosing-a-hypothesis-test, one-sample-t-test, how-many-samples, two-sample-t-test
updated: 2026-12-02
---

Una **prueba de hipótesis** es una forma ordenada de decidir si tus datos muestran un efecto real o podrían ser fácilmente azar. Empiezas suponiendo que nada cambió (la **hipótesis nula**), calculas qué tan sorprendentes serían tus datos bajo esa suposición (el **valor p**), y rechazas la suposición solo si los datos serían bastante sorprendentes, por lo general menos del 5% de las veces. Para un ingeniero responde preguntas como "¿la llenadora está fuera del objetivo?", "¿la herramienta nueva redujo la variación?" o "¿los dos proveedores son distintos?", con un riesgo de falsa alarma conocido y controlado.

## En palabras sencillas

Una prueba es una forma cuidadosa de decidir si tus datos muestran un cambio real o podrían ser fácilmente azar. Funciona como un juicio: empiezas presumiendo que nada ha cambiado, como se presume inocente a un acusado, y solo concluyes otra cosa si la evidencia sería muy sorprendente bajo esa presunción. El valor p es la probabilidad de datos al menos tan sorprendentes como los tuyos si nada hubiera cambiado en realidad. Cuando esa probabilidad está debajo de un umbral que eliges de antemano, por lo común 5 de cada 100, concluyes que el cambio es real. Una probabilidad grande no prueba que nada cambió; solo significa que los datos no lo mostraron.

## La lógica en palabras sencillas

Toda muestra varía. Pesa diez botellas de una llenadora ajustada exactamente al objetivo y su promedio aun así no quedará exactamente en el objetivo. Así que cuando un promedio sale 1.3 g arriba, la pregunta real es: ¿1.3 g es más de lo que produciría el vaivén normal de una muestra a otra?

Una prueba responde comparando la diferencia que viste con el ruido que esperarías:

```formula
estadístico de prueba = (lo observado − lo que afirma H₀) / (error estándar de lo observado)
```

Un estadístico cerca de 0 es lo que produce el azar solo. Un estadístico lejos de 0 es difícil de explicar por azar, y el valor p dice exactamente qué tan difícil.

La lógica tiene un solo sentido, y eso importa. Una prueba te puede dar evidencia *en contra* de la hipótesis nula, pero nunca puede probar que la hipótesis nula sea cierta. "Sin diferencia significativa" quiere decir que los datos no alcanzan para mostrar una diferencia, no que la diferencia sea cero.

## Los cinco pasos

1. **Plantea las hipótesis.** La hipótesis nula H₀ es la afirmación de "no pasa nada": la media es igual al objetivo, los dos proveedores tienen la misma media. La alternativa H₁ es lo que concluirías si no: la media difiere del objetivo (de dos colas), o está arriba de él (de una cola).
2. **Elige el nivel de significancia α** antes de ver los datos. α es el riesgo de falsa alarma que aceptas: 0.05 es común, 0.01 cuando una falsa alarma sale cara.
3. **Elige la prueba y revisa sus supuestos.** La prueba depende de los datos y de la pregunta; ve [qué prueba de hipótesis usar](learn:choosing-a-hypothesis-test).
4. **Calcula el estadístico de prueba y el valor p.**
5. **Decide e interpreta.** Si p ≤ α, rechaza H₀. Luego reporta el tamaño del efecto con un [intervalo de confianza](learn:confidence-intervals-explained), porque el valor p solo no dice qué tan grande es la diferencia.

## Ejemplo resuelto: ¿la llenadora está en el objetivo?

Una línea llena botellas con un objetivo de 500 g. Después de un trabajo de mantenimiento, un técnico pesa diez botellas:

| Botella | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Peso (g) | 501.8 | 499.6 | 502.4 | 500.9 | 503.1 | 500.2 | 501.5 | 502.7 | 499.9 | 501.3 |

**Paso 1.** H₀: μ = 500 g. H₁: μ ≠ 500 g. De dos colas, porque una llenadora baja es tan problema como una alta.

**Paso 2.** α = 0.05.

**Paso 3.** Una muestra de mediciones comparada con un objetivo, σ desconocida: una [prueba t de 1 muestra](learn:one-sample-t-test). Supone que las botellas son independientes y que los pesos son más o menos normales; con diez valores, basta una mirada a una gráfica de puntos para ver valores atípicos o un sesgo fuerte.

**Paso 4.** La media muestral es x̄ = 501.34 g y la desviación estándar muestral es s = 1.1974 g.

```formula
EE = s / √n = 1.1974 / √10 = 0.37865 g
t = (x̄ − μ₀) / EE = (501.34 − 500) / 0.37865 = 3.539
```

Con n − 1 = 9 grados de libertad, la probabilidad de un t al menos así de lejos de 0 en cualquier dirección, si H₀ fuera cierta, es:

```formula
p = 2 × P(T₉ ≥ 3.539) = 0.0063
```

**Paso 5.** p = 0.0063 es menor que α = 0.05, así que rechaza H₀: los datos muestran que la llenadora no está en el objetivo. El intervalo de confianza de 95% para la media usa el valor t con 9 grados de libertad, t(0.975, 9) = 2.2622:

```formula
x̄ ± t · EE = 501.34 ± 2.2622 × 0.37865 = 501.34 ± 0.857 g, de 500.48 a 502.20 g
```

Lo más probable es que la llenadora esté trabajando entre 0.5 y 2.2 g arriba del objetivo. Con 40,000 botellas al día, el sobrellenado promedio de 1.34 g son unos 54 kg de producto regalado cada día, y eso es lo que hace que valga la pena actuar.

Puedes revisar cada número en la [supercalculadora](learn:super-calculator): `TINV(0.975, 9)` da 2.26215716280, y `2 * (1 - TCDF(3.539, 9))` da el valor p.

## Dos maneras de equivocarse

| Decisión | H₀ es cierta (no hay cambio real) | H₀ es falsa (hay un cambio real) |
| --- | --- | --- |
| Rechazar H₀ | **Error tipo I**: falsa alarma, probabilidad α | Correcto: cambio detectado, probabilidad = potencia |
| No rechazar H₀ | Correcto | **Error tipo II**: cambio no detectado, probabilidad β |

α la fijas tú. β depende de qué tan grande es el cambio real, qué tan ruidoso es el proceso y cuántas muestras tomas. La **potencia**, 1 − β, es la probabilidad de que la prueba detecte un cambio de cierto tamaño.

## Potencia: por qué las muestras chicas no ven cambios reales

Supón que la desviación estándar de la llenadora es 1.2 g y pruebas con α = 0.05, de dos colas. La gráfica muestra la probabilidad de detectar un desplazamiento de la media, con muestras de 10 y de 20 botellas:

```chart
{"type": "lines", "title": "Potencia de una prueba t de 1 muestra de dos colas (σ = 1.2 g, α = 0.05)", "x": ["0", "0.25", "0.5", "0.75", "1.0", "1.25", "1.5", "1.75", "2.0"], "series": [{"name": "n = 10", "y": [5, 9, 22, 42, 65, 83, 94, 98, 100]}, {"name": "n = 20", "y": [5, 14, 42, 76, 94, 99, 100, 100, 100]}], "xLabel": "Desplazamiento real de la media (g)", "yLabel": "Probabilidad de detectarlo (%)"}
```

Con diez botellas, un desplazamiento real de 0.5 g se detecta solo el 22% de las veces; uno de 1.0 g, el 65%; uno de 1.5 g, el 94%. Duplicar la muestra a 20 sube la detección de un desplazamiento de 1.0 g al 94%. Con un desplazamiento de 0, la tasa de "detección" es la tasa de falsas alarmas del 5%, α.

Así que un resultado no significativo con una muestra chica es evidencia débil de que nada cambió. Antes de juntar datos, decide el cambio más chico que importa y elige el tamaño de muestra que da suficiente potencia para detectarlo, por lo general 80% o 90%; ve [cuántas muestras](learn:how-many-samples).

## Significancia estadística no es importancia práctica

Con suficientes datos, diferencias diminutas se vuelven significativas. Supón que la media real de una llenadora es 500.05 g, σ = 1.5 g, y una báscula automática registra 10,000 botellas. El error estándar es 1.5 / √10,000 = 0.015 g, así que:

```formula
z = 0.05 / 0.015 = 3.33,  p = 0.00086
```

Muy significativo, y del todo intrascendente: 0.05 g está muy por debajo de lo que notaría un cliente o un auditor. Pregunta siempre qué tan grande es el efecto, con el intervalo de confianza, y compáralo con lo que importa para el producto.

## ¿De una cola o de dos?

Una prueba de dos colas pregunta "¿es distinto?"; una de una cola pregunta "¿es mayor?" (o menor). Una prueba de una cola tiene más potencia en la dirección elegida, pero no puede detectar en absoluto un cambio en la otra dirección, y tienes que elegirla antes de ver los datos. En el ejemplo, el valor p de una cola para "media arriba de 500 g" sería 0.0032, la mitad del valor de dos colas. Usa pruebas de una cola solo cuando un cambio en la otra dirección es imposible o de verdad no importa para la decisión.

## Supuestos que conviene revisar

- **Independencia.** Cada medición es una unidad distinta, no la misma pieza medida dos veces (eso pide una [prueba t pareada](learn:paired-t-test)), ni lecturas consecutivas de un proceso que se está desplazando.
- **Una muestra representativa.** Diez botellas tomadas en un minuto dicen poco de todo un turno.
- **Forma.** Las pruebas t suponen datos más o menos normales, lo que importa más con muestras chicas. Para datos sesgados, considera una [prueba no paramétrica](learn:mann-whitney-test) o una transformación.
- **Un proceso estable.** Si el proceso se desplaza mientras muestreas, la prueba responde una pregunta sobre un blanco en movimiento. Una [gráfica de control](learn:control-charts-explained) muestra si eso pasa.

## Errores comunes

- **Tomar "no significativo" como "no hay diferencia".** Revisa la potencia o el intervalo de confianza: un intervalo ancho que incluye tanto el cero como diferencias importantes quiere decir que los datos no alcanzan para decidir.
- **Elegir α o la dirección después de ver los datos.** Eso infla la tasa de falsas alarmas.
- **Correr muchas pruebas y reportar la que salió significativa.** Con 20 pruebas independientes con α = 0.05, la probabilidad de al menos una falsa alarma es 64%. Ve la [guía del valor p](learn:p-value-explained).
- **Ignorar el tamaño del efecto.** Reporta la diferencia y su intervalo de confianza, no solo p.
- **Usar una prueba de dos muestras con datos pareados**, o al revés. Ve [qué prueba de hipótesis usar](learn:choosing-a-hypothesis-test).

## Preguntas frecuentes

### ¿Cuál es la diferencia entre α y el valor p?

α es el umbral que fijas por adelantado, el riesgo de falsa alarma que aceptas. El valor p se calcula con los datos. Rechazas H₀ cuando p ≤ α. Un [valor p de 0.0063](learn:p-value-explained) con α = 0.05 significa rechazar; el mismo valor p con α = 0.001 no.

### ¿Por qué 0.05?

Por convención, no por ley. Equilibra falsas alarmas y cambios no detectados en muchas decisiones del día a día. Usa una α más chica cuando actuar por una falsa alarma sale caro, como parar una línea, y piensa en la potencia cuando no detectar un cambio sale caro, como en una característica de seguridad.

### ¿Un intervalo de confianza es una prueba de hipótesis?

Son dos vistas del mismo cálculo. Un intervalo de confianza de 95% de dos lados contiene exactamente los valores de μ₀ que una prueba de dos colas con α = 0.05 no rechazaría. El intervalo de 500.48 a 502.20 g excluye 500, igual que el rechazo. El intervalo además muestra el tamaño del efecto, por eso muchas veces es más útil; ve [intervalos de confianza explicados](learn:confidence-intervals-explained).

### ¿Cuántas muestras necesito?

Depende de la diferencia más chica que importa, de la desviación estándar del proceso, de α y de la potencia que quieras. La gráfica de arriba muestra el balance para un caso; [cuántas muestras](learn:how-many-samples) explica el cálculo.
