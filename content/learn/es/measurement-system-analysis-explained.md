---
title: Análisis del sistema de medición (MSA): guía práctica
description: Qué es el análisis del sistema de medición, por qué importa el error de medición, qué estudio responde cada pregunta y cómo leer sus resultados.
slug: analisis-del-sistema-de-medicion-explicado
category: msa
tools:
related: gage-rr-crossed, type-1-gage-study, gage-linearity-and-bias, attribute-agreement-analysis, emp-crossed, process-capability-explained
updated: 2026-12-02
---

El **análisis del sistema de medición (MSA)** es el conjunto de estudios que te dicen qué parte de la variación de tus datos viene de la medición y no del producto, y si la medición es suficientemente buena para el trabajo que le das. Cada número en una gráfica de control o en un estudio de capacidad es un valor del producto más un error de medición. El MSA estima el tamaño y las fuentes de ese error (el instrumento, los operadores, el método, el ambiente), para que sepas qué decisiones pueden respaldar los datos antes de tomarlas.

## En palabras sencillas

Cada número que registras es el valor verdadero de la pieza más algo de error al medirla. El análisis del sistema de medición es el conjunto de estudios que te dice qué tan grande es ese error y de dónde viene: el instrumento, las personas que lo usan, el método o el entorno. Así sabes qué decisiones pueden respaldar tus datos, como revisar que una regla sea lo bastante fina antes de usarla para separar piezas que difieren por un pelo.

## Por qué importa el error de medición

El error de medición se suma a la variación que ves. Si el producto varía con desviación estándar σ_p y la medición agrega un error independiente σ_m, las lecturas varían con

```formula
σ_observada = √(σ_p² + σ_m²)
```

Eso tiene tres consecuencias prácticas:

- **La capacidad se ve peor de lo que es.** Un proceso con un Cp verdadero de 1.00 puede mostrar un Cp menor en los datos, porque los datos también cargan la dispersión del instrumento. Consulta [capacidad del proceso explicada](learn:process-capability-explained).
- **Las gráficas de control reaccionan más lento.** Las señales del proceso se diluyen con el ruido, así que los cambios tardan más en aparecer.
- **Las piezas cercanas a los límites se juzgan mal.** Una pieza buena cerca de un límite puede leerse afuera, y una pieza mala puede leerse adentro. Ambos errores cuestan dinero; uno de ellos llega al cliente.

### Un ejemplo resuelto

Un proceso de torneado hace pernos con una media de 10.000 mm, una desviación estándar del producto σ_p = 0.010 mm y límites de 9.970 a 10.030 mm. El Cp verdadero es 0.060/(6 × 0.010) = 1.00, y 0.27% de los pernos (unos 2,700 por millón) están realmente fuera de especificación. El instrumento tiene una desviación estándar de medición σ_m = 0.004 mm.

- σ observada = √(0.010² + 0.004²) = 0.01077 mm, así que el Cp observado es 0.060/(6 × 0.01077) = 0.93.
- La medición ocupa 13.8% de la varianza observada, 37.1% de la desviación estándar observada y 40% de la tolerancia (6 × 0.004/0.060).
- Integrando sobre la distribución del producto, se aceptan unos 760 pernos malos por millón y se rechazan unos 3,400 pernos buenos por millón.
- Un instrumento dos veces mejor (σ_m = 0.002 mm, 20% de la tolerancia) lo reduce a unos 500 pernos malos aceptados y 1,070 pernos buenos rechazados por millón.

El mismo instrumento da veredictos muy distintos según la pregunta. Para seleccionar pernos en los límites, 40% de la tolerancia es mucho. Para vigilar el proceso en una gráfica de control, es bueno: el producto explica 86% de la varianza, lo que en los términos de Wheeler (consulta [EMP cruzado](learn:emp-crossed)) lo hace un monitor de primera clase.

## Qué puede fallar en un sistema de medición

El error de medición tiene dos familias: **exactitud** (¿el instrumento lee en promedio el valor verdadero?) y **precisión** (¿cuánto se dispersan las lecturas repetidas?).

**Exactitud:**

- **Sesgo:** la lectura promedio menos el valor verdadero en un punto.
- **Linealidad:** cómo cambia el sesgo a lo largo del rango de medición.
- **Estabilidad:** cómo derivan el sesgo y la dispersión con el tiempo.

**Precisión:**

- **Repetibilidad:** la variación cuando un operador mide repetidamente la misma pieza con el mismo instrumento. Suele llamarse variación del equipo.
- **Reproducibilidad:** la variación entre operadores, dispositivos, laboratorios o montajes que miden las mismas piezas. Suele llamarse variación del evaluador.
- **Resolución:** el paso más pequeño que puede mostrar el instrumento. Los pasos burdos esconden variación; consulta la [revisión de resolución de datos](learn:chunky-data-check).

Para datos por atributos, como los juicios de pasa/no pasa, las mismas ideas aparecen como concordancia: dentro de un evaluador (repetibilidad), entre evaluadores (reproducibilidad) y con un estándar (exactitud).

## Qué estudio responde cada pregunta

| Pregunta | Estudio |
| --- | --- |
| ¿La resolución es suficientemente fina, y el instrumento repite y lee bien sobre una pieza de referencia? | [Estudio tipo 1 del sistema de medición](learn:type-1-gage-study) |
| ¿El instrumento lee bien en todo su rango? | [Linealidad y sesgo del sistema de medición](learn:gage-linearity-and-bias) |
| ¿Cuánta variación viene de las repeticiones y los operadores, comparada con las piezas y la tolerancia? | [R&R del sistema de medición (cruzado)](learn:gage-rr-crossed) |
| Lo mismo, cuando la prueba destruye la pieza | [R&R del sistema de medición (anidado)](learn:gage-rr-nested) |
| Lo mismo, con factores adicionales como varios instrumentos o laboratorios, o con datos faltantes | [R&R del sistema de medición ampliado](learn:gage-rr-expanded) |
| ¿El instrumento sirve para seguir el proceso en una gráfica de control? | [EMP cruzado](learn:emp-crossed) |
| ¿Cuál es la incertidumbre de un valor medido, considerando todas las fuentes? | [Estudio VDA 5](learn:vda-5-study) |
| ¿Qué tan ancha es la zona gris de un instrumento pasa/no pasa y dónde cambia de veredicto? | [Estudio del sistema de medición por atributos](learn:attribute-gage-study) |
| ¿Los inspectores coinciden consigo mismos, entre sí y con el estándar? | [Análisis de concordancia de atributos](learn:attribute-agreement-analysis) |
| ¿El instrumento se mantiene igual a lo largo de semanas y meses? | Una gráfica de control de una pieza de referencia, como una [gráfica I-MR](learn:i-mr-chart) |

Dos herramientas apoyan los estudios: una [hoja de trabajo para estudio R&R](learn:gage-study-worksheet) planea el orden de las corridas y mantiene el estudio a ciegas, y una [gráfica de corridas del sistema de medición](learn:gage-run-chart) muestra cada lectura por pieza y operador antes de ver cualquier número resumen.

## Un orden de trabajo sensato

1. **Revisa la resolución y el instrumento solo.** Un estudio tipo 1 sobre una pieza de referencia, en las mejores condiciones, muestra si vale la pena seguir estudiando el instrumento. Si falla aquí, los operadores no lo van a salvar.
2. **Revisa el sesgo en todo el rango** si el instrumento mide más de un tamaño. Un estudio de linealidad con cinco o más valores de referencia muestra si hace falta un ajuste de escala.
3. **Estudia la medición en el uso real.** Un estudio R&R cruzado con unas 10 piezas que cubran el proceso, 2 o 3 operadores y 2 o 3 ensayos, en orden aleatorio. Usa diseños anidados o ampliados cuando la situación lo pida.
4. **Decide qué significa "suficientemente bueno" para este uso.** Seleccionar piezas en un límite, vigilar un proceso y correr un experimento necesitan cosas distintas (ve abajo).
5. **Mantenlo estable.** Mide una pieza de referencia a intervalos fijos y grafica las lecturas. Un cambio en esa gráfica significa que el estudio anterior ya no describe al instrumento.

## Cómo leer los veredictos

Los distintos estudios resumen el mismo error de formas distintas, y los denominadores importan.

- **%Variación del estudio (%VE)** compara la desviación estándar de la medición con la desviación estándar total observada en el estudio. Depende mucho de qué piezas elegiste: piezas demasiado parecidas hacen que cualquier instrumento se vea mal.
- **%Tolerancia** compara 6σ_m con el ancho de la especificación. Úsalo cuando el instrumento sirve para aceptar o rechazar piezas.
- **%Contribución** compara varianzas. A diferencia del %VE, sus partes suman 100%.
- **Número de categorías distintas (ndc)**, piso(1.41 × σ_p/σ_m), estima cuántos grupos de piezas puede distinguir el instrumento. Cinco o más es la meta común.
- **La correlación intraclase** ρ = σ_p²/(σ_p² + σ_m²), que usa EMP, es la fracción de la varianza observada que viene del producto.
- **Q_MS y Q_MP** de un estudio VDA 5 comparan el doble de la incertidumbre expandida con la tolerancia.

Las guías comunes del manual de referencia de MSA automotriz dicen que un R&R menor que 10% (de la variación del estudio o de la tolerancia) es aceptable, de 10% a 30% puede ser aceptable según la aplicación y el costo, y más de 30% no es aceptable. Son guías, no leyes. En el ejemplo resuelto de arriba, el mismo instrumento es "inaceptable" con 37% de la variación del estudio y un monitor de primera clase según EMP. Ambas afirmaciones son ciertas; responden preguntas distintas.

## Errores comunes

- **Saltarse el MSA porque el instrumento está calibrado.** La calibración revisa el sesgo contra un patrón en condiciones de laboratorio. No dice nada de los operadores, los dispositivos ni las piezas mismas.
- **Elegir piezas de un solo lote.** Si todas las piezas son casi iguales, el %VE y el ndc se ven mal aun con un instrumento excelente. Elige piezas que cubran el proceso, o juzga con el %Tolerancia.
- **Tomar un estudio como permanente.** Los instrumentos se desgastan, los operadores cambian y los métodos derivan. Repite los estudios después de los cambios y vigila una pieza de referencia entre uno y otro.
- **Promediar el sesgo de un operador.** Si un operador lee alto, corrige el método; no te limites a reportar un número de reproducibilidad.
- **Usar porcentajes sin contexto.** Un instrumento marginal para seleccionar piezas puede estar bien para SPC, y al revés.

## Preguntas frecuentes

### ¿Qué diferencia hay entre MSA y calibración?

La calibración compara un instrumento con un patrón trazable y corrige o documenta su sesgo, por lo general en un laboratorio. El MSA estudia todo el proceso de medición en uso: instrumento, personas, método, piezas y ambiente.

### ¿Cada cuánto debo repetir un estudio del sistema de medición?

Después de cualquier cambio en el instrumento, el dispositivo, el método, el software o los operadores, y a un intervalo regular fijado según el riesgo. Entre estudios, una gráfica de control de una pieza de referencia muestra si algo cambió.

### ¿Siempre se exige un R&R menor que 10%?

No. Los valores de 10% y 30% son guías. Lo que importa es si la medición respalda la decisión: seleccionar en los límites, vigilar un proceso o detectar un efecto en un experimento.

### ¿Puedo hacer MSA con un instrumento automático y sin operadores?

Sí. Sin operadores, la reproducibilidad viene de otras fuentes, como dispositivos, carga o estaciones, y un estudio tipo 1 más un estudio de piezas por repeticiones suele cubrirla.

### ¿El MSA aplica a la inspección pasa/no pasa?

Sí. Usa un [estudio del sistema de medición por atributos](learn:attribute-gage-study) para un calibre mecánico pasa/no pasa con piezas de referencia medibles, y un [análisis de concordancia de atributos](learn:attribute-agreement-analysis) para decisiones tomadas por personas.
