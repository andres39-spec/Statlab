---
title: Gráfica de corridas del sistema de medición: el error a la vista
description: Cómo la gráfica de corridas del sistema de medición muestra cada lectura por pieza y operador para detectar sesgos, repeticiones inestables y atípicos.
slug: grafica-de-corridas-del-sistema-de-medicion
category: msa
tools: stat.quality.gage.run-chart
related: gage-rr-crossed, gage-study-worksheet, run-chart, measurement-system-analysis-explained, gage-rr-nested
updated: 2026-12-02
---

Una **gráfica de corridas del sistema de medición** grafica cada medición de un estudio R&R, agrupada por pieza, con las lecturas de cada operador en el orden en que se tomaron. Una línea horizontal marca la media general. No tiene pruebas ni porcentajes. Su trabajo es dejarte ver el sistema de medición antes de resumirlo: si los operadores coinciden, si las lecturas repetidas se mantienen juntas y si una lectura extraña está a punto de distorsionar los números de un [estudio R&R cruzado](learn:gage-rr-crossed).

## En palabras sencillas

Antes de reducir un estudio del instrumento a porcentajes, mira las lecturas tal cual. Una gráfica de corridas del instrumento grafica cada lectura, agrupada por pieza, con las lecturas de cada operador unidas por una línea, y una línea horizontal en el promedio general. De un vistazo ves si los operadores coinciden, si las lecturas repetidas se mantienen juntas y si una lectura rara está a punto de distorsionar los números.

## Cuándo usarla

- Como primera mirada a los datos de cualquier estudio R&R, antes de leer la tabla ANOVA.
- Cuando los resultados numéricos sorprenden y quieres saber por qué: una reproducibilidad grande, un ndc bajo, una interacción significativa.
- Para revisar el estudio mismo: ¿las piezas cubrían el proceso? ¿Algo derivó durante el estudio?
- Para un estudio visual rápido cuando solo hay unas cuantas lecturas, como complemento del análisis, no como sustituto.

## Cómo funciona

La gráfica acomoda los datos en tres capas:

1. **Piezas a lo largo del eje horizontal.** Cada pieza tiene su propio bloque, así que la separación entre bloques muestra la variación de pieza a pieza.
2. **Operadores dentro de cada pieza.** Las lecturas de cada operador se marcan con su propio símbolo o línea, en el orden de los ensayos.
3. **Una línea de referencia en la media general** de todas las lecturas, para que se vean fácilmente las piezas y los operadores altos y bajos.

Después lees cuatro patrones:

- **Dentro de un operador en una pieza:** qué tan separadas están las lecturas repetidas. Eso es la repetibilidad.
- **Entre operadores en la misma pieza:** si un operador queda siempre por encima o por debajo de los demás. Eso es la reproducibilidad.
- **Entre piezas:** qué tan separados están los bloques. Un buen estudio tiene piezas mucho más separadas que la dispersión de la medición.
- **Entre ensayos:** si las segundas lecturas salen más altas o más bajas que las primeras, señal de deriva, calentamiento o efecto de aprendizaje.

Un complemento numérico útil es la gráfica de rangos del método Xbarra-R: el rango promedio de las lecturas repetidas, R̄, da un límite superior de D₄ × R̄ (3.267 × R̄ con dos ensayos). Un rango por encima es una repetición que discrepa más de lo que explica el resto del estudio.

## Ejemplo

Un taller de maquinado revisa el medidor de profundidad que se usa en un barreno ciego de 12 mm. Cinco piezas que cubren el proceso son medidas dos veces por cada uno de tres operadores, en orden aleatorio, siguiendo una [hoja de trabajo para estudio R&R](learn:gage-study-worksheet).

| Pieza | A, ensayo 1 | A, ensayo 2 | B, ensayo 1 | B, ensayo 2 | C, ensayo 1 | C, ensayo 2 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 12.100 | 12.102 | 12.098 | 12.095 | 12.113 | 12.110 |
| 2 | 12.240 | 12.248 | 12.237 | 12.236 | 12.259 | 12.258 |
| 3 | 12.171 | 12.164 | 12.170 | 12.174 | 12.178 | 12.183 |
| 4 | 12.299 | 12.302 | 12.299 | 12.330 | 12.318 | 12.328 |
| 5 | 12.051 | 12.049 | 12.035 | 12.047 | 12.066 | 12.067 |

En la gráfica, cada línea une las lecturas de un operador, pieza por pieza y ensayo por ensayo (la etiqueta "4-2" significa pieza 4, ensayo 2). La cuarta línea es la media general, 12.178 mm.

```chart
{"type": "lines", "title": "Gráfica de corridas del sistema de medición: profundidad por pieza y operador", "x": ["1-1", "1-2", "2-1", "2-2", "3-1", "3-2", "4-1", "4-2", "5-1", "5-2"], "series": [{"name": "Operador A", "y": [12.100, 12.102, 12.240, 12.248, 12.171, 12.164, 12.299, 12.302, 12.051, 12.049]}, {"name": "Operador B", "y": [12.098, 12.095, 12.237, 12.236, 12.170, 12.174, 12.299, 12.330, 12.035, 12.047]}, {"name": "Operador C", "y": [12.113, 12.110, 12.259, 12.258, 12.178, 12.183, 12.318, 12.328, 12.066, 12.067]}, {"name": "Media general", "y": [12.178, 12.178, 12.178, 12.178, 12.178, 12.178, 12.178, 12.178, 12.178, 12.178]}], "xLabel": "Pieza-ensayo", "yLabel": "Profundidad del barreno (mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Las piezas se distinguen con claridad: sus promedios se reparten en 0.26 mm mientras que la mayoría de las lecturas repetidas difieren en menos de 0.01 mm. El operador C lee alto en todas las piezas, unos 0.016 mm arriba de A y B, lo que apunta a la técnica, como la forma de asentar la base del medidor o la fuerza con que presiona la punta. Un par de lecturas resalta: el operador B leyó la pieza 4 como 12.299 y luego 12.330 mm, una diferencia tres veces más ancha de lo que permiten las demás. Revisa el registro de esa lectura, una viruta en el barreno o un error al leer el indicador, antes de confiar en los números del estudio, y capacita a C en el método de medición.

### Los detalles

- **Las piezas están bien separadas.** Los promedios por pieza van de 12.0525 mm (pieza 5) a 12.3127 mm (pieza 4), una dispersión de 0.26 mm. La mayoría de las lecturas repetidas difieren menos de 0.01 mm. El medidor distingue claramente estas piezas.
- **El operador C lee alto.** La línea de C queda por encima de A y B en las cinco piezas. Los promedios por operador son A 12.173, B 12.172 y C 12.188 mm, así que C lee unos 0.016 mm más. Una diferencia constante como esta suele venir de la técnica: cómo se asienta la base del medidor o con cuánta fuerza se presiona el palpador.
- **Una repetición destaca.** El operador B midió la pieza 4 como 12.299 y luego 12.330 mm, un rango de 0.031 mm. El rango promedio de los 15 pares operador-pieza es R̄ = 0.0062 mm, así que el límite de rangos es 3.267 × 0.0062 = 0.020 mm, y este par lo rebasa. Sin ese par, R̄ baja a 0.0044 mm. Revisa el registro de esa lectura (una rebaba en el barreno, una carátula mal leída) antes de confiar en la estimación de repetibilidad.
- **No hay deriva entre ensayos.** El ensayo 1 promedia 12.176 mm y el ensayo 2, 12.180 mm. Salvo B en la pieza 4, las segundas lecturas no son sistemáticamente más altas ni más bajas.

Un estudio R&R cruzado con estos datos confirma el panorama: el efecto del operador es significativo (p = 0.002) y la interacción pieza × operador no lo es (p = 0.34). La gráfica de corridas mostró ambas cosas antes de cualquier cálculo, y además señaló la lectura que infla la repetibilidad.

## Errores comunes

- **Saltarse la gráfica y leer solo porcentajes.** Una sola lectura mala puede llevar el %VE más allá de una guía, y la tabla no te dirá cuál fue.
- **Leer los ensayos como una serie de tiempo del proceso.** El eje horizontal es el orden de piezas y ensayos dentro del estudio, no el tiempo de producción.
- **Estudiar piezas demasiado parecidas.** Si los bloques de piezas se traslapan, la dispersión de la medición domina la imagen y el %VE se verá mal aun con un buen medidor.
- **Borrar la lectura extraña sin una razón.** Investígala. Si hay una causa asignable, como una pieza sucia, vuelve a medir; si no, es parte de cómo se comporta el medidor.

## Preguntas frecuentes

### ¿Una gráfica de corridas del sistema de medición es lo mismo que una gráfica de corridas?

No. Una [gráfica de corridas](learn:run-chart) grafica una serie en orden de tiempo y prueba si hay rachas. La gráfica de corridas del sistema de medición agrupa las lecturas por pieza y operador y no tiene pruebas de rachas.

### ¿Cómo se ve una buena gráfica de corridas del sistema de medición?

Grupos compactos para cada pieza, operadores traslapados dentro de cada grupo y grupos muy separados en comparación con la dispersión dentro de ellos.

### ¿Puedo usarla con un solo operador?

Sí. Entonces muestra solo la repetibilidad y la dispersión de las piezas, que es lo que puede estimar un estudio con un operador.

### ¿Sustituye al análisis R&R?

No. Muestra patrones; el análisis da tamaños e incertidumbre. Usa primero la gráfica para encontrar problemas y luego el [análisis del sistema de medición](learn:measurement-system-analysis-explained) para cuantificarlos.
