---
title: Estudio R&R anidado: sistema de medición en pruebas destructivas
description: Cómo un estudio R&R anidado evalúa un sistema de medición cuando cada pieza solo se puede probar una vez, con un ejemplo de prueba de tensión y cómo leerlo.
slug: estudio-rr-anidado
category: msa
tools: stat.quality.gage.nested
related: gage-rr-crossed, gage-study-worksheet, measurement-system-analysis-explained, gage-rr-expanded, type-1-gage-study
updated: 2026-12-02
---

Un **estudio R&R anidado del sistema de medición** evalúa un sistema de medición cuando la misma pieza no se puede medir dos veces, como en las pruebas destructivas (tensión, desprendimiento, reventamiento, análisis químico) o cuando el objeto cambia durante la prueba. Cada operador prueba un conjunto distinto de piezas, así que las piezas están "anidadas" dentro de los operadores. Para estimar la repetibilidad, cada pieza se reemplaza por un pequeño grupo de probetas que se suponen idénticas, como trozos contiguos cortados de un mismo rollo. El análisis separa entonces la variación en repetibilidad, reproducibilidad y pieza a pieza, igual que un [estudio R&R cruzado](learn:gage-rr-crossed).

## En palabras sencillas

Algunas pruebas destruyen la pieza, como jalar un alambre hasta que se rompe, así que nadie puede medir la misma pieza dos veces. El estudio anidado lo resuelve cortando unas cuantas piezas lado a lado de la misma fuente, que se suponen iguales, y dándole a cada operador sus propias fuentes. Luego reparte la variación de los resultados entre la prueba que no se repite a sí misma, los operadores que difieren y las diferencias reales entre fuentes. Como las "repeticiones" en realidad son piezas vecinas, parte de la variación real del material termina contada como error de la prueba.

## Cuándo usarlo

- La prueba destruye o cambia el objeto: pruebas de tensión y de arranque, dureza en un punto, presión de reventamiento, titulación de una muestra.
- Puedes preparar varias probetas lo más parecidas posible de una misma fuente: un rollo, una lámina, un lote de mezcla, un disparo de moldeo.
- Cada operador recibe sus propias fuentes, porque no hay suficiente material de una fuente para todos los operadores.
- Si cada operador pudiera probar probetas de las mismas fuentes, el diseño sería cruzado; suele ser mejor, porque separa con más claridad las diferencias entre operadores de las diferencias entre fuentes.

## Cómo funciona

El modelo tiene operadores, piezas dentro de operadores y probetas repetidas dentro de las piezas:

```formula
yᵢⱼₖ = μ + Oᵢ + Pⱼ₍ᵢ₎ + eₖ₍ᵢⱼ₎
```

Con o operadores, p piezas por operador y r probetas por pieza, un ANOVA anidado da tres cuadrados medios. Los componentes de varianza son:

```formula
σ²_repetibilidad = CM_error
σ²_pieza = (CM_pieza(operador) − CM_error) / r
σ²_operador = (CM_operador − CM_pieza(operador)) / (p·r)
```

Las estimaciones negativas se fijan en cero. Fíjate en la prueba F de los operadores: divide CM_operador entre CM_pieza(operador), no entre CM_error, porque los operadores se comparan a través de piezas distintas. No hay interacción operador por pieza, porque ninguna pieza la ven dos operadores.

El R&R es σ²_repetibilidad + σ²_operador, y las medidas de resumen (%Contribución, %Variación del estudio, %Tolerancia, número de categorías distintas) se calculan exactamente como en un estudio cruzado.

El supuesto clave es que las probetas de una pieza son idénticas. Cualquier diferencia real entre ellas, como la variación a lo largo de un rollo, se cuenta como repetibilidad, así que un estudio anidado tiende a hacer que el sistema de medición parezca peor de lo que es.

## Ejemplo

Una trefiladora prueba la resistencia a la tensión de alambre de aluminio; la especificación es de 160 a 200 MPa. La prueba rompe la probeta, así que para el estudio se toman 15 rollos de producción y se cortan dos probetas contiguas de cada rollo. Tres técnicos de laboratorio prueban cinco rollos cada uno:

| Técnico | Rollo | Probeta 1 | Probeta 2 |
| --- | --- | --- | --- |
| A | 1 | 180.6 | 181.6 |
| A | 2 | 176.9 | 178.1 |
| A | 3 | 176.9 | 179.7 |
| A | 4 | 170.5 | 170.8 |
| A | 5 | 187.9 | 185.6 |
| B | 6 | 187.3 | 189.4 |
| B | 7 | 177.6 | 177.4 |
| B | 8 | 182.2 | 185.9 |
| B | 9 | 182.8 | 184.4 |
| B | 10 | 180.4 | 179.6 |
| C | 11 | 183.4 | 182.6 |
| C | 12 | 179.1 | 176.0 |
| C | 13 | 177.0 | 178.1 |
| C | 14 | 178.7 | 174.6 |
| C | 15 | 179.1 | 179.9 |

```chart
{"type": "boxplot", "title": "Resistencia a la tensión por técnico", "groups": [{"name": "A", "values": [180.6, 181.6, 176.9, 178.1, 176.9, 179.7, 170.5, 170.8, 187.9, 185.6]}, {"name": "B", "values": [187.3, 189.4, 177.6, 177.4, 182.2, 185.9, 182.8, 184.4, 180.4, 179.6]}, {"name": "C", "values": [183.4, 182.6, 179.1, 176.0, 177.0, 178.1, 178.7, 174.6, 179.1, 179.9]}], "yLabel": "Resistencia a la tensión (MPa)"}
```

Los promedios por técnico son A 178.86, B 182.70 y C 178.85 MPa. El ANOVA anidado:

| Fuente | GL | SC | CM | F | P |
| --- | --- | --- | --- | --- | --- |
| Técnico | 2 | 98.561 | 49.280 | 1.28 | 0.314 |
| Rollo (técnico) | 12 | 463.174 | 38.598 | 17.57 | < 0.001 |
| Repetibilidad | 15 | 32.955 | 2.197 | | |
| Total | 29 | 594.690 | | | |

Componentes de varianza: σ²_repetibilidad = 2.197; σ²_técnico = (49.280 − 38.598)/(5 × 2) = 1.068; σ²_rollo = (38.598 − 2.197)/2 = 18.200.

| Fuente | Varianza | %Contribución | Desv. est. | %VE | %Tolerancia |
| --- | --- | --- | --- | --- | --- |
| R&R total | 3.265 | 15.21 | 1.807 | 39.00 | 27.11 |
| Repetibilidad | 2.197 | 10.23 | 1.482 | 31.99 | 22.23 |
| Reproducibilidad | 1.068 | 4.98 | 1.034 | 22.31 | 15.50 |
| Rollo a rollo | 18.200 | 84.79 | 4.266 | 92.08 | 63.99 |
| Variación total | 21.466 | 100.00 | 4.633 | 100.00 | 69.50 |

ndc = piso(1.41 × 4.266 / 1.807) = piso(3.33) = 3.

## Cómo interpretar los resultados

### En palabras sencillas

Contra la tolerancia de 40 MPa, la prueba consume cerca del 27%, lo que es justo pero aceptable. Contra el proceso es débil: solo puede separar los rollos en unos tres grupos, muy pocos para seguir cambios pequeños en la resistencia de los rollos. La mayor parte del error de la prueba viene de que los dos especímenes de un rollo no coinciden, hasta por 4.1 MPa, y parte de eso puede ser variación real a lo largo del alambre y no del equipo. El técnico B lee unos 3.8 MPa más, pero con solo cinco rollos cada uno eso podría ser fácilmente por los rollos. Prueba un material de referencia uniforme en la máquina de tensión para ver cuánto de la dispersión es del instrumento.

### Los detalles

- **Contra la tolerancia, la prueba es marginal.** El R&R es 27% de la tolerancia de 40 MPa, dentro de la franja de 10% a 30% de las guías automotrices comunes.
- **Contra el proceso, es débil.** Con 39% de la variación del estudio y ndc = 3, la prueba solo puede clasificar los rollos en unos tres grupos. Eso limita su uso para SPC de la resistencia del rollo.
- **La repetibilidad es la parte mayor, y puede que no toda venga de la prueba.** Las dos probetas de un rollo difieren hasta 4.1 MPa (rollo 14). Parte de eso es variación real a lo largo del alambre, que el diseño anidado no puede separar de la máquina de tensión. Un [estudio tipo 1](learn:type-1-gage-study) con un material de referencia, o probetas tomadas aún más cerca, mostraría cuánto le corresponde al instrumento.
- **Las diferencias entre técnicos no son significativas.** El promedio de B es unos 3.8 MPa más alto, pero con solo cinco rollos cada uno, las diferencias entre rollos podrían explicarlo (p = 0.314). La estimación de 1.07 para σ²_técnico es incierta.

## Errores comunes

- **Usar probetas que no se parecen.** Si las probetas "idénticas" vienen de extremos opuestos de un rollo, la repetibilidad absorbe variación real del producto y el estudio falla por la razón equivocada.
- **Probar a los operadores con F contra el término de error.** En un diseño anidado esa prueba está mal; llamaría diferencias entre operadores a lo que son diferencias entre rollos.
- **Elegir un diseño anidado cuando se puede uno cruzado.** Si hay material suficiente para dar a cada operador probetas de las mismas fuentes, hazlo.
- **Leer el %VE con muy pocas piezas por operador.** Cinco rollos por operador dan pocos grados de libertad; todos los componentes son aproximados.

## Preguntas frecuentes

### ¿Qué significa "anidado"?

Cada pieza pertenece a un solo operador. El rollo 6 lo prueba B y nunca A ni C. En un estudio cruzado, cada operador prueba cada pieza.

### ¿Por qué no hay término de interacción?

Una interacción significaría que un operador mide algunas piezas de forma distinta que otras. Para verla, dos operadores tienen que probar las mismas piezas. En un diseño anidado nunca lo hacen.

### ¿Cómo hago que una prueba destructiva se vea tan buena como realmente es?

Haz que las probetas dentro de una pieza sean lo más parecidas posible (cortes contiguos, el mismo lote de mezcla, el mismo disparo), y agrega una revisión aparte del instrumento con un material de referencia estable.

### ¿Puedo usar los resultados para estudios de capacidad?

Sí, con cuidado. La desviación estándar de rollo a rollo (4.27 MPa) estima la variación del producto mejor que la total (4.63 MPa), que todavía incluye el error de medición.
