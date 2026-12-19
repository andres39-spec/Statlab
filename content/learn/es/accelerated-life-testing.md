---
title: Pruebas de vida acelerada: modelos de Arrhenius y de potencia
description: Cómo una prueba de vida acelerada predice la vida en uso a partir de fallas a alto esfuerzo, con un ejemplo Arrhenius-Weibull, energía de activación y vida B10.
slug: pruebas-de-vida-acelerada
category: reliability
tools: stat.reliability.accelerated-life
related: reliability-distribution-analysis, regression-with-life-data, reliability-test-plans, probit-analysis
updated: 2026-12-02
---

Una **prueba de vida acelerada** (ALT, por sus siglas en inglés) somete las unidades a un esfuerzo mayor que el de uso, como más temperatura o más voltaje, para que fallen en semanas y no en años. Un modelo relaciona la vida con el esfuerzo; el análisis ajusta ese modelo a las fallas de la prueba y lo extrapola a la condición de uso. El resultado es una estimación de vida en uso, como la vida B10, que tardaría demasiado en medirse directamente.

## En palabras sencillas

Algunas piezas deben durar años, y nadie puede esperar años para saber si lo harán. Una prueba de vida acelerada pone unas cuantas piezas en condiciones más duras de las que verán nunca, como mucho más calor, para que se desgasten en semanas. Como el calor acelera el desgaste según una regla conocida, los resultados con calor se pueden llevar de vuelta para decir cuánto durarán las piezas en uso normal. La respuesta viene con un rango, y ese rango es más ancho cuanto más lejos está el uso normal de las condiciones de la prueba.

## Cuándo usarla

- Las unidades duran años en condiciones normales y necesitas una estimación de vida en pocos meses.
- Se sabe que el mecanismo de falla se acelera con un esfuerzo (temperatura, voltaje, humedad, carga) sin cambiar de naturaleza.
- Quieres comparar diseños o proveedores por su vida, no solo por pasa o no pasa.
- Necesitas el factor de aceleración de un burn-in o de una prueba de calificación.

## Cómo funciona

El análisis tiene dos partes: una distribución de vida en cada nivel de esfuerzo (por lo general Weibull o lognormal, con la misma forma en todos los niveles) y una **relación vida-esfuerzo** para el parámetro de escala.

Para mecanismos químicos que dependen de la temperatura (pérdida de electrolito, difusión, corrosión), la opción estándar es el modelo de **Arrhenius**. Con T en kelvin, la constante de Boltzmann k = 8.617 × 10⁻⁵ eV/K y una energía de activación Eₐ en electronvolts:

```formula
η(T) = A · exp( Eₐ / (k · T) )
AF = exp[ (Eₐ / k) · (1/T_uso − 1/T_prueba) ]
```

El factor de aceleración AF indica cuántas horas a la temperatura de uso equivale una hora de prueba. Para voltaje, presión o carga mecánica es común la **ley de potencia inversa**:

```formula
η(V) = A / Vⁿ        AF = (V_prueba / V_uso)ⁿ
```

Al sacar logaritmos ambos modelos se vuelven lineales: ln η = γ₀ + Eₐ · (1/kT), o ln η = γ₀ − n · ln V. El software ajusta juntos γ₀, el coeficiente del esfuerzo y la forma Weibull β por máxima verosimilitud, con las fallas y las unidades censuradas (sobrevivientes) de todos los niveles. Es una [regresión con datos de vida](learn:regression-with-life-data) con una sola variable de esfuerzo.

Buenas prácticas para el plan de prueba:

- Usa al menos tres niveles de esfuerzo, para poder ver si la relación se cumple.
- Pon más unidades en el esfuerzo más bajo, el más cercano al uso, porque pesa más en la extrapolación.
- Mantén el esfuerzo más alto por debajo del punto donde aparece otro mecanismo de falla (un sello que se funde, una química distinta).

## Ejemplo

Un fabricante de variadores califica un capacitor electrolítico que trabaja a 55 °C dentro del gabinete. Prueba diez capacitores a cada temperatura, 85, 105 y 125 °C, durante 3,000 horas. Un capacitor falla cuando su capacitancia baja 20%. Horas a la falla (+ indica una unidad que seguía bien a las 3,000 h):

| Temperatura | Horas |
| --- | --- |
| 85 °C | 1,140; 1,460; 1,920; 2,510; 2,800; 3,000+ (5 unidades) |
| 105 °C | 730; 1,260; 2,030; 2,290; 2,670; 2,690; 2,810; 3,000+ (3 unidades) |
| 125 °C | 150; 610; 630; 650; 700; 830; 860; 1,050; 1,450; 1,930 |

El modelo Arrhenius-Weibull, ajustado por máxima verosimilitud con las 30 unidades:

| Estimación | Valor | IC aproximado de 95% |
| --- | --- | --- |
| Forma Weibull β | 1.97 | – |
| Energía de activación Eₐ | 0.444 eV | 0.236 a 0.653 eV |
| Escala η a 55 °C | 18,240 h | – |
| B10 a 55 °C | 5,820 h | 2,050 a 16,500 h |

El factor de aceleración de 125 °C a 55 °C:

```formula
AF = exp[ (0.444 / 8.617×10⁻⁵) · (1/328.15 − 1/398.15) ] = 15.8
```

así que una hora a 125 °C equivale a unas 16 horas a 55 °C. Desde 105 °C el factor es 8.0.

```chart
{"type": "bar", "title": "Vida B10 estimada del capacitor por temperatura", "categories": ["55 °C (uso)", "85 °C", "105 °C", "125 °C"], "values": [5816, 1559, 728, 367], "yLabel": "Vida B10 (horas)"}
```

La vida B10 en uso, unas 5,800 horas, equivale a solo 0.66 años de operación continua. Si el variador trabaja día y noche y necesita 5 años de vida, este capacitor no alcanza, ni siquiera con el límite superior de confianza de 16,500 horas.

## Cómo interpretar los resultados

### En palabras sencillas

Cada hora a 125 °C desgastó los capacitores más o menos como 16 horas a sus 55 °C normales. Con las 30 piezas de la prueba juntas, uno de cada diez capacitores fallaría hacia las 5,800 horas de uso normal, mucho menos de un año funcionando día y noche. Tomando en cuenta la incertidumbre de una prueba pequeña, esa cifra podría estar entre unas 2,050 y 16,500 horas. Aun el extremo optimista queda muy lejos de una vida de cinco años, así que este capacitor no sirve para el variador.

### Los detalles

- **Comprueba que la forma sea la misma en todos los esfuerzos.** Ajusta primero cada temperatura por separado; si las gráficas de probabilidad tienen pendientes claramente distintas, el mecanismo cambia con el esfuerzo y la extrapolación no es válida.
- **Compara Eₐ con valores conocidos del mecanismo.** Si la estimación está muy lejos de lo que muestran piezas parecidas, busca un modo de falla nuevo en el esfuerzo más alto.
- **Lee el intervalo, no solo la estimación.** Aquí el intervalo de B10 abarca un factor de ocho, porque 55 °C queda muy por debajo del rango de prueba. Cada paso de extrapolación lo ensancha.
- **Decide con el límite inferior.** Una revisión de diseño debe preguntar si el límite inferior de confianza de B10 cumple el requisito.

## Errores comunes

- **Suponer una energía de activación.** Valores como 0.7 eV se copian a menudo de manuales; el valor real de tu pieza puede ser muy distinto, y la vida estimada es muy sensible a él.
- **Usar grados Celsius en la ecuación de Arrhenius.** La temperatura debe estar en kelvin (°C + 273.15).
- **Exagerar el esfuerzo.** Con esfuerzos extremos la pieza puede fallar por un mecanismo que nunca ocurre en uso, y el modelo predice disparates.
- **Ignorar las sobrevivientes.** Las unidades censuradas a 85 °C aportan la mayor parte de la información sobre la vida a bajo esfuerzo.

## Preguntas frecuentes

### ¿Cuál es una energía de activación típica?

Depende del mecanismo; los valores publicados para mecanismos de falla electrónicos van de unas décimas de eV a más de 1 eV. Siempre que puedas, estímala con tu propia prueba a tres o más temperaturas.

### ¿Puedo usar solo dos niveles de esfuerzo?

Puedes ajustar el modelo, pero no puedes comprobar si la relación vida-esfuerzo es recta. Con tres o más niveles puedes ver curvatura o un cambio de mecanismo.

### ¿Y la humedad o los esfuerzos combinados?

Modelos como el de Peck (temperatura y humedad) o el de Eyring generalizado agregan un segundo término de esfuerzo. Se ajustan igual, con un coeficiente por esfuerzo, pero requieren más celdas de prueba.

### ¿Uso Weibull o lognormal?

Ajusta ambas y compara las gráficas de probabilidad y las log-verosimilitudes en cada nivel, como en el [análisis de distribución de confiabilidad](learn:reliability-distribution-analysis). Elige la que ajuste y concuerde con la física; si no está claro, reporta las dos respuestas.
