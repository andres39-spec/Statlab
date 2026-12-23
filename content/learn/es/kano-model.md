---
title: Modelo de Kano: requisitos básicos, de desempeño y de entusiasmo
description: Cómo el modelo de Kano clasifica las necesidades del cliente en básicas, de desempeño, atractivas e indiferentes con una encuesta en pares, con un ejemplo de 50 clientes y cuatro características.
slug: modelo-de-kano
category: improvement
tools: project.decisions.kano
related: house-of-quality, sipoc-diagram, dmaic-explained, pugh-matrix, tally
updated: 2026-12-23
---

**El modelo de Kano clasifica las características de un producto o servicio según cómo responde a ellas la satisfacción del cliente.** Noriaki Kano y sus colegas lo describieron en 1984. Las características **básicas** (obligatorias) causan insatisfacción cuando faltan pero no entusiasman cuando están; las **unidimensionales** (de desempeño) satisfacen más entre mejores son; las **atractivas** (de entusiasmo) agradan cuando están y no se extrañan cuando faltan; las **indiferentes** no hacen diferencia. Una encuesta corta en pares pregunta a los clientes cómo se sentirían con y sin cada característica, y sus respuestas colocan cada característica en una categoría.

## En palabras sencillas

No todas las características de un producto importan de la misma forma. Que los frenos funcionen se da por hecho: nadie los elogia, pero todos se enojan si fallan. El rendimiento de combustible agrada más entre mejor es. Un volante con calefacción sorprende y encanta, pero nadie lo extraña si no está. El modelo de Kano le hace a los clientes dos preguntas cortas sobre cada característica, cómo te sentirías si estuviera y cómo te sentirías si no estuviera, y el patrón de las respuestas dice de qué tipo es. Eso le dice al equipo qué nunca debe faltar, dónde competir y dónde un pequeño detalle puede destacar.

## Cuándo usarlo

- **Al planear un producto o servicio nuevo**, o su siguiente versión, en DMADV o en la fase Definir de un proyecto.
- **Antes de una [casa de la calidad](learn:house-of-quality)**, para decidir qué necesidades del cliente pesan más.
- **Cuando un equipo discute qué características importan**, para cambiar opiniones por respuestas de los clientes.
- **Repítelo cada pocos años**: las características atractivas se vuelven de desempeño y luego básicas a medida que los clientes se acostumbran.

## Cómo funciona

1. **Haz la lista de características** a estudiar, cada una descrita con las palabras del cliente.
2. **Haz un par de preguntas por característica.** La pregunta funcional: "Si el producto tiene esta característica, ¿cómo te sientes?" La disfuncional: "Si el producto no la tiene, ¿cómo te sientes?" Las dos se contestan en la misma escala de cinco puntos: me gustaría, lo doy por hecho, me da igual, puedo tolerarlo, me disgustaría.
3. **Clasifica el par de respuestas de cada cliente.** La lógica, en resumen:
   - Le gusta que esté y le disgusta que falte: **unidimensional**.
   - Le gusta que esté y le es neutral o tolerable que falte: **atractiva**.
   - Le es neutral o la espera cuando está y le disgusta que falte: **básica**.
   - Neutral en ambos casos, o casi: **indiferente**.
   - Le disgusta que esté y le gusta que falte: **inversa** (el cliente preferiría no tenerla).
   - Le gusta tanto que esté como que falte, o le disgustan ambos: **dudosa** (la pregunta se entendió mal).
4. **Cuenta las categorías** de cada característica entre todos los encuestados. La más frecuente es la categoría de la característica.
5. **Calcula los coeficientes de satisfacción** (Berger y colegas, 1993) para ver con cuánta fuerza cada característica sube o baja la satisfacción:

```formula
mejor = (A + O) / (A + O + M + I)
peor = −(O + M) / (A + O + M + I)
```

donde A, O, M e I son los conteos de respuestas atractivas, unidimensionales, básicas e indiferentes. El coeficiente mejor va de 0 a 1 (cuánto sube la satisfacción tenerla); el peor de 0 a −1 (cuánto la baja que falte).

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Decisiones › Análisis de Kano**. Escribe las características en la primera tabla. Luego agrega la encuesta en la segunda tabla, una fila por encuestado y característica, con la respuesta a la pregunta funcional (**Si tiene la característica**) y a la disfuncional (**Si no tiene la característica**), cada una con las cinco respuestas de la herramienta: me gustaría, lo doy por hecho, me da igual, puedo tolerarlo, me disgustaría. StatLab clasifica cada respuesta con la lógica de arriba, cuenta las respuestas de cada característica en cada categoría, reconociendo su nombre sin importar mayúsculas, y da la **categoría** de la característica, la más frecuente (un empate va a obligatoria, como StatLab llama a la básica, luego unidimensional, atractiva, indiferente, inversa y dudosa), con sus coeficientes de **satisfacción** (mejor) e **insatisfacción** (peor). Cuando una característica todavía no tiene encuesta, elegir su propio par de respuestas en la tabla de características da su categoría a partir de ese par. El dibujo muestra, para cada característica, una barra con el número de respuestas en cada categoría, para que la categoría principal resalte. La herramienta pertenece a la fase Definir de una hoja de ruta de diseño, junto a la voz del cliente.

## Ejemplo: características de un esmeril de banco

Un fabricante de esmeriles de banco encuesta a 50 clientes de talleres sobre cuatro características, 200 filas de respuestas en la herramienta. Los conteos que da StatLab, después de clasificar el par de respuestas de cada cliente:

| Característica | Atractiva | Unidimensional | Básica | Indiferente | Inversa | Categoría | Mejor | Peor |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Protector ocular que cumple las normas de seguridad | 2 | 6 | 38 | 4 | 0 | Básica | 0.16 | −0.88 |
| Poca vibración | 8 | 30 | 7 | 5 | 0 | Unidimensional | 0.76 | −0.74 |
| Luz LED de trabajo | 27 | 6 | 2 | 15 | 0 | Atractiva | 0.66 | −0.16 |
| Registro de uso inalámbrico | 6 | 2 | 1 | 38 | 3 | Indiferente | 0.17 | −0.06 |

```formula
protector: mejor = (2 + 6) / 50 = 0.16, peor = −(6 + 38) / 50 = −0.88
poca vibración: mejor = (8 + 30) / 50 = 0.76, peor = −(30 + 7) / 50 = −0.74
luz de trabajo: mejor = (27 + 6) / 50 = 0.66, peor = −(6 + 2) / 50 = −0.16
registro de uso: mejor = (6 + 2) / 47 = 0.17, peor = −(2 + 1) / 47 = −0.06
```

Los coeficientes del registro de uso usan 47, no 50, porque las tres respuestas inversas quedan fuera.

## Cómo interpretar los resultados

### En palabras sencillas

El protector ocular es obligatorio: casi nadie se alegra por tenerlo, pero casi nueve de cada diez clientes estarían molestos sin él, así que nunca debe faltar ni ser débil. La poca vibración es donde el esmeril compite: entre más suave trabaja, más contentos están los clientes. La luz de trabajo es una sorpresa agradable que dos de cada tres clientes recibirían bien, por poco costo. El registro de uso deja fría a la mayoría, y unos pocos preferirían no tenerlo, así que por ahora no vale lo que cuesta.

### Los detalles

- **Categorías.** La categoría más frecuente de cada característica es clara aquí (38, 30, 27 y 38 de 50). Cuando dos categorías quedan cerca, reporta ambas; la característica puede estar pasando de una a otra, o dos grupos de clientes pueden querer cosas distintas.
- **Coeficientes.** El peor del protector, −0.88, es el mayor en tamaño: fallar en él cuesta la mayor satisfacción. La poca vibración es fuerte en ambos sentidos (0.76 y −0.74), la marca de una característica de desempeño.
- **Respuestas inversas.** A tres clientes les disgusta el registro de uso; si forman un grupo, como talleres que no quieren ser rastreados, ofrécelo como opción y no de serie.
- **Uso en el diseño.** Las características básicas fijan requisitos mínimos; las unidimensionales reciben metas y pesos en una [casa de la calidad](learn:house-of-quality); las atractivas se eligen por costo.

## Errores comunes

- **Hacer una sola pregunta.** "¿Quieres esta característica?" no distingue una básica de una atractiva. Se necesitan las dos preguntas.
- **Características descritas en términos de ingeniería.** Los clientes contestan sobre lo que entienden: "poca vibración", no "grado de balanceo dinámico".
- **Promediar grupos de clientes distintos.** Una característica puede ser atractiva para aficionados e indiferente para fábricas; separa los conteos por grupo.
- **Tomar el resultado como permanente.** Lo atractivo se vuelve expectativa en pocos años.

## Pon a prueba lo que aprendiste

1. Una característica que nadie elogia pero todos extrañan, ¿de qué tipo es? *Básica.*
2. ¿Por qué las respuestas inversas quedan fuera de los coeficientes? *Porque esos clientes preferirían no tener la característica; no pertenecen a ninguno de los dos lados de la escala de satisfacción.*
3. ¿Qué característica debe recibir una meta de desempeño en el diseño? *La poca vibración, la característica unidimensional.*

## Preguntas frecuentes

### ¿A cuántos clientes debo encuestar?

De veinte a treinta por grupo de clientes suele mostrar con claridad la categoría principal; más cuando las categorías quedan cerca o cuando quieres comparar grupos.

### ¿Qué es una respuesta dudosa?

Un par de respuestas que se contradicen, como que te guste la característica tanto con ella como sin ella. Una proporción alta de respuestas dudosas indica que la pregunta no era clara.

### ¿El modelo de Kano es solo para productos?

No. Funciona para servicios y procesos internos: lo que un cliente espera de una entrega, una factura o una mesa de ayuda.

### ¿Cómo alimenta Kano a la casa de la calidad?

Las categorías y los coeficientes ayudan a fijar la importancia de cada necesidad del cliente. Las básicas reciben un requisito firme; las unidimensionales los pesos más altos; las atractivas un peso menor.
