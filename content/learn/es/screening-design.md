---
title: Diseños de cribado: Plackett-Burman y cribado definitivo
description: Cómo hallar los pocos factores que importan entre muchos con diseños de cribado: Plackett-Burman y cribado definitivo, corridas, alias y un ejemplo.
slug: diseno-de-cribado
category: doe
tools: stat.doe.screening.plackett-burman, stat.doe.screening.analyze
related: definitive-screening-design, factorial-design, effects-plots, doe-explained, sample-size-plackett-burman-design, response-surface-design
updated: 2026-12-27
---

Un **diseño de cribado** es un experimento pequeño que prueba muchos factores a la vez para encontrar los pocos que de verdad mueven la respuesta. Las dos familias más comunes son los **diseños de Plackett-Burman**, de dos niveles, que estudian hasta N − 1 factores en N corridas (N múltiplo de 4), y los **diseños de cribado definitivo**, de tres niveles, que estudian m factores en unas 2m + 1 corridas y además detectan curvatura.

## En palabras sencillas

Cuando una docena de ajustes podrían afectar un resultado, probar cada uno por separado toma demasiado tiempo. Un diseño de cribado cambia muchos ajustes a la vez, en un patrón ingenioso de pocas corridas, para que todavía se pueda calcular el efecto de cada uno, como una ronda rápida de audiciones que elige a los pocos cantantes que vale la pena volver a escuchar. Su trabajo es separar a los muchos sospechosos en los pocos que importan y los muchos que no.

## Cuándo usarlo

- Tienes seis o más factores candidatos y no sabes bien cuáles importan.
- Las corridas son caras, así que un [factorial](learn:factorial-design) completo, o incluso una mitad, está fuera de alcance.
- Esperas escasez de efectos: unos pocos factores explicarán la mayor parte de la variación.
- Piensas dar seguimiento. Un diseño de cribado acorta la lista; no está hecho para modelar interacciones a detalle.

## Cómo funciona

**Plackett-Burman (PB).** Publicados por R. L. Plackett y J. P. Burman en 1946, estos diseños tienen un número de corridas múltiplo de 4: 12, 20, 24, 28, etcétera. El diseño de 12 corridas parte de la fila + + − + + + − − − + − y forma las diez filas siguientes desplazándola un lugar cada vez de forma cíclica; la duodécima fila es toda de signos menos. Sus 11 columnas son ortogonales entre sí, así que cada efecto principal se estima de forma independiente:

```formula
Efecto = ȳ(+) − ȳ(−) = Σ (signo × y) / (N/2)
```

Los diseños PB son de resolución III: los efectos principales están libres entre sí, pero no de las interacciones de dos factores. A diferencia de una fracción regular, cada interacción se reparte entre muchos efectos principales con pesos menores. En el diseño de 12 corridas, una interacción como AB carga ±1/3 sobre todos los efectos principales excepto A y B. Así, una interacción grande sesga un poco varios efectos principales en lugar de uno por completo. Una ventaja útil: cualesquiera tres columnas del diseño de 12 corridas contienen un factorial 2³ completo, así que si solo tres factores resultan activos, puedes estudiar sus interacciones con las mismas corridas.

Si asignas menos factores que columnas, las columnas sin usar estiman el ruido. Sus efectos deberían ser cero salvo por el error, así que su media cuadrática da un error estándar para los efectos reales.

**Diseños de cribado definitivo (DSD).** Propuestos por B. Jones y C. J. Nachtsheim en 2011, ponen cada factor en tres niveles (−1, 0, +1). Con un número par de factores m necesitan 2m + 1 corridas: 13 para 6 factores, 17 para 8. Con m impar, se construye el diseño para m + 1 y se quita una columna (17 corridas para 7 factores). Los efectos principales son ortogonales entre sí y no tienen ningún alias con las interacciones de dos factores ni con los efectos cuadráticos. Los efectos cuadráticos se pueden estimar, cosa que un PB no puede. El precio es que las interacciones de dos factores están parcialmente correlacionadas entre sí, así que un DSD identifica interacciones fuertes solo cuando hay pocos factores activos.

| Factores | Fracción regular (res. III o IV) | Plackett-Burman | Cribado definitivo |
| --- | --- | --- | --- |
| 6 | 8 (2⁶⁻³, res. III) o 16 (2⁶⁻², res. IV) | 12 | 13 |
| 7 | 8 (2⁷⁻⁴, res. III) o 16 (2⁷⁻³, res. IV) | 12 | 17 |
| 11 | 16 (2¹¹⁻⁷, res. III) | 12 | 25 |

## Ejemplo

Una línea de empaque tiene sellos débiles en bolsas. El equipo enlista siete factores y corre el diseño PB de 12 corridas, dejando cuatro columnas sin usar. Factores: A, proveedor de película (X, Y); B, temperatura de sellado (150, 170 °C); C, tiempo de permanencia (0.5, 1.0 s); D, presión de mordazas (2, 4 bar); E, tiempo de enfriamiento (1, 2 s); F, superficie de mordaza (lisa, estriada); G, velocidad de línea (30, 40 bolsas/min). La respuesta es la resistencia del sello en N por 15 mm.

| Corrida | A | B | C | D | E | F | G | Resistencia |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | + | + | − | + | + | + | − | 25.0 |
| 2 | − | + | + | − | + | + | + | 26.0 |
| 3 | + | − | + | + | − | + | + | 24.8 |
| 4 | − | + | − | + | + | − | + | 25.8 |
| 5 | − | − | + | − | + | + | − | 23.3 |
| 6 | − | − | − | + | − | + | + | 21.7 |
| 7 | + | − | − | − | + | − | + | 20.9 |
| 8 | + | + | − | − | − | + | − | 23.5 |
| 9 | + | + | + | − | − | − | + | 25.5 |
| 10 | − | + | + | + | − | − | − | 27.2 |
| 11 | + | − | + | + | + | − | − | 24.6 |
| 12 | − | − | − | − | − | − | − | 20.1 |

Los efectos, en N/15 mm: B 2.93, C 2.40, D 1.63, E 0.47, G 0.17, A 0.03, F 0.03. Las cuatro columnas sin usar dan 0.43, 0.07, −0.20 y −0.10. Su media cuadrática, √((0.433² + 0.067² + 0.200² + 0.100²)/4) = 0.246, es el error estándar de un efecto con 4 grados de libertad. Con t₀.₉₇₅,₄ = 2.776, todo efecto mayor que 2.776 × 0.246 = 0.68 es significativo al 5%.

```chart
{"type": "bar", "title": "Efectos absolutos sobre la resistencia del sello, diseño de cribado de 12 corridas", "categories": ["B: Temperatura", "C: Permanencia", "D: Presión", "E: Enfriamiento", "G: Velocidad", "A: Proveedor", "F: Superficie"], "values": [2.933, 2.4, 1.633, 0.467, 0.167, 0.033, 0.033], "yLabel": "Efecto absoluto (N/15 mm)"}
```

## Cómo interpretar los resultados

### En palabras sencillas

Destacan tres ajustes: la temperatura de sellado, el tiempo de permanencia y la presión de las mordazas, y los tres hacen el sello más fuerte. Cada uno mueve la resistencia más que los 0.68 N por 15 mm que podría producir la dispersión ordinaria; los otros cuatro se quedan debajo de esa línea. El proveedor de película y la superficie de las mordazas no hacen una diferencia detectable aquí, así que elígelos por costo. El tiempo de enfriamiento podría importar en un rango más amplio, así que di "no detectado", no "sin importancia". Lo siguiente es estudiar juntos los tres ajustes activos en un experimento completo con corridas al centro para confirmarlos y encontrar sus mejores niveles.

### Los detalles

- **Destacan tres factores: temperatura, tiempo de permanencia y presión de mordazas.** Los tres aumentan la resistencia. Los otros cuatro quedan por debajo del límite de 0.68.
- **Inactivo no significa sin importancia para siempre.** El tiempo de enfriamiento (0.47) podría importar en un rango más amplio. "No se detectó aquí" es la forma honesta de decirlo.
- **Mira juntos los tres factores activos.** Como cualesquiera tres columnas de este diseño forman un factorial 2³ completo, puedes ajustar B, C, D y sus interacciones con estas 12 corridas, y luego confirmar con un factorial dedicado con puntos centrales.
- **Decide los factores inactivos.** El proveedor y la superficie de la mordaza se pueden elegir por costo. Eso ya es un resultado útil.

## Errores comunes

- **Cribar con rangos estrechos.** Un factor probado en un rango demasiado pequeño parecerá inactivo.
- **Tomar los efectos principales de un PB como limpios cuando hay interacciones probables.** Una interacción fuerte reparte ±1/3 de su tamaño sobre otros efectos y puede crear un falso positivo. Confirma a los ganadores.
- **Llenar todas las columnas.** Con 11 factores en 12 corridas no queda nada para estimar el error y tendrás que depender de una [gráfica seminormal](learn:effects-plots).
- **Saltarse el seguimiento.** El cribado ordena los factores; los ajustes para producción salen de un experimento [factorial](learn:factorial-design) o de [superficie de respuesta](learn:response-surface-design).

## Preguntas frecuentes

### ¿Plackett-Burman o cribado definitivo?

Usa un PB cuando los factores son categóricos o la curvatura es poco probable y quieres el menor número de corridas. Usa un DSD cuando la mayoría de los factores son continuos y sospechas un pico o un valle dentro del rango, porque estima efectos cuadráticos y mantiene los efectos principales libres de todas las interacciones de dos factores.

### ¿Cuántos factores aguanta un diseño de 12 corridas?

Hasta 11. Dejar tres o cuatro columnas vacías te da una estimación del error y hace el análisis mucho más seguro.

### ¿Puedo agregar puntos centrales a un diseño de Plackett-Burman?

Sí, si todos los factores son numéricos. Unos cuantos puntos centrales prueban si hay curvatura en general, aunque no dicen qué factor la causa.

### ¿Cuántas corridas necesito para detectar un efecto?

Depende del ruido y del tamaño de efecto que te importa. Consulta [potencia y tamaño de muestra para un diseño de Plackett-Burman](learn:sample-size-plackett-burman-design).
