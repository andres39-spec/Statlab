---
title: Diseño de experimentos (DOE) explicado para ingenieros
description: Qué es el diseño de experimentos, por qué cambiar un factor a la vez no ve las interacciones y cómo elegir, dimensionar, correr y analizar un experimento.
slug: diseno-de-experimentos
category: doe
tools:
related: factorial-design, screening-design, response-surface-design, effects-plots, sample-size-2-level-factorial-design, how-many-samples
updated: 2026-12-02
---

El **diseño de experimentos (DOE)** es una forma de aprender cómo afectan las entradas a una salida cambiando varias entradas a la vez, con un patrón planeado, y analizando los resultados con estadística. Un diseño bien elegido estima el efecto de cada factor y sus interacciones con muchas menos corridas que probar un factor a la vez, y te dice qué tan seguro puedes estar de cada conclusión. Esta guía explica las ideas, las principales familias de diseños y cómo planear un experimento de principio a fin.

## En palabras sencillas

Cambiar un ajuste a la vez y ver qué pasa es lento, y se pierde los casos en que el mejor valor de un ajuste depende de otro. El diseño de experimentos cambia varios ajustes a la vez con un patrón planeado, para que cada corrida te enseñe sobre todos los ajustes juntos. Es como una cata bien planeada donde cada combinación de ingredientes aparece de forma equilibrada: con pocas tandas aprendes qué ingredientes importan, cuáles funcionan juntos y qué tan seguro puedes estar.

## ¿Por qué no cambiar un factor a la vez?

La forma intuitiva de experimentar es dejar todo fijo, cambiar un ajuste, ver qué pasa y seguir con el siguiente. Falla de dos maneras: necesita muchas corridas para la información que da, y no puede ver interacciones, donde el efecto de un factor depende del nivel de otro.

Un ejemplo chico muestra el segundo problema. Un paso químico tiene dos factores, la temperatura de reacción (A) y la cantidad de catalizador (B), cada uno en un nivel bajo y uno alto. Los rendimientos (%) en las cuatro combinaciones son:

| | B bajo | B alto |
| --- | --- | --- |
| A bajo | 70 | 69 |
| A alto | 68 | 80 |

Un ingeniero que trabaja un factor a la vez empieza en (bajo, bajo) con 70%. Subir solo la temperatura da 68%, así que la temperatura regresa a bajo. Subir solo el catalizador da 69%, así que el catalizador también regresa. La conclusión es que ningún factor ayuda, y la mejor condición, 80% con ambos altos, nunca se prueba.

Un factorial de 2×2 corre las cuatro combinaciones y calcula cada efecto como una diferencia de promedios:

```formula
Efecto de A  = (68 + 80)/2 − (70 + 69)/2 = 74.0 − 69.5 = 4.5
Efecto de B  = (69 + 80)/2 − (70 + 68)/2 = 74.5 − 69.0 = 5.5
Interacción AB = (70 + 80)/2 − (68 + 69)/2 = 75.0 − 68.5 = 6.5
```

La interacción es el efecto más grande: cada factor solo ayuda cuando el otro está alto. Las líneas que se cruzan abajo son su imagen, la misma que dibuja una [gráfica de interacción](learn:interaction-plot).

```chart
{"type": "lines", "title": "Rendimiento en cuatro combinaciones de temperatura y catalizador", "x": ["Temperatura baja", "Temperatura alta"], "series": [{"name": "Catalizador bajo", "y": [70, 68]}, {"name": "Catalizador alto", "y": [69, 80]}], "xLabel": "Temperatura de reacción", "yLabel": "Rendimiento (%)"}
```

En un factorial, cada corrida se usa para estimar cada efecto. Por eso un factorial saca más información del mismo número de corridas: cada efecto es un promedio de la mitad de las corridas contra la otra mitad, no una comparación de dos corridas sueltas.

## Tres principios que hacen confiables los resultados

- **Aleatorización.** Corre las combinaciones en orden aleatorio. Así, cualquier cosa que derive durante el experimento (desgaste de herramienta, temperatura ambiente, un lote nuevo de material) se reparte como ruido en lugar de disfrazarse de efecto de un factor.
- **Réplica.** Repite corridas para medir la variación entre corridas. Sin una estimación del ruido no puedes distinguir un efecto real del azar. Medir varias veces la misma pieza no es replicar; una réplica es una corrida nueva de todo el montaje.
- **Bloques.** Cuando conoces una fuente de ruido, como dos turnos o dos lotes de material, agrupa las corridas en bloques para separar su efecto del de los factores.

Los **puntos centrales**, corridas con cada factor numérico en su punto medio, agregan una revisión de curvatura y una estimación del ruido sin alterar las estimaciones del factorial.

## Las principales familias de diseños

**Los factoriales completos** corren todas las combinaciones de niveles. Con dos niveles por factor, k factores toman 2ᵏ corridas: 8 para 3 factores, 32 para 5 y 128 para 7. Estiman todos los efectos principales e interacciones. Consulta [diseño factorial](learn:factorial-design).

**Los factoriales fraccionados** corren una mitad, un cuarto o una fracción menor elegida. Un diseño 2⁷⁻⁴ estudia 7 factores en 8 corridas. El precio es la confusión de efectos (aliasing): algunos efectos ya no se pueden separar. La resolución del diseño dice qué tan grave es. En resolución III, los efectos principales están confundidos con interacciones de dos factores; en resolución IV, los efectos principales quedan libres de interacciones de dos factores, pero esas interacciones se confunden entre sí; en resolución V, los efectos principales y las interacciones de dos factores quedan libres unos de otros.

**Los diseños de cribado** separan los pocos factores que importan entre muchos. Un diseño de Plackett-Burman de 12 corridas maneja hasta 11 factores; un diseño de cribado definitivo estudia 6 factores en tres niveles con 13 corridas y puede detectar curvatura. Consulta [diseño de cribado](learn:screening-design).

**Los diseños de superficie de respuesta** ajustan modelos curvos para encontrar un óptimo una vez que se conocen los factores importantes. Un diseño central compuesto para 3 factores usa 8 corridas en las esquinas, 6 corridas axiales y puntos centrales; un diseño de Box-Behnken usa los puntos medios de las aristas y evita las esquinas extremas. Consulta [diseño de superficie de respuesta](learn:response-surface-design).

**Casos especiales.** Los [diseños de mezclas](learn:mixture-design) manejan ingredientes que deben sumar 100%. Los [diseños óptimos](learn:optimal-design) se construyen por computadora cuando la región es irregular o el número de corridas es fijo. Los [diseños de Taguchi](learn:taguchi-design) usan arreglos ortogonales con énfasis en la robustez ante factores de ruido.

## Los experimentos vienen en secuencia

Un solo experimento grande rara vez es el mejor plan. Una secuencia típica es:

1. **Cribar** de 6 a 15 factores candidatos con un diseño chico para encontrar los 2 a 4 que importan.
2. **Caracterizar** esos factores con un factorial completo o de resolución V, con réplicas y puntos centrales, para estimar interacciones y revisar curvatura.
3. **Optimizar** con un diseño de superficie de respuesta si hay curvatura, y luego encontrar los mejores ajustes con un [optimizador de respuesta](learn:response-optimizer).
4. **Confirmar** con unas cuantas corridas en los ajustes elegidos, y comparar con la predicción.

Una regla práctica común es no gastar más de una cuarta parte del presupuesto en el primer experimento, porque sus resultados siempre cambian el plan del siguiente.

## Cómo planear un experimento paso a paso

1. **Declara el objetivo** en una oración: "encontrar ajustes de temperatura, tiempo y presión de curado que suban la resistencia de la unión al menos 6 N sin bajar la producción".
2. **Elige las respuestas** y revisa cómo se miden. Un sistema de medición cuyo ruido se acerca a los efectos que quieres ver los va a esconder; consulta [análisis del sistema de medición](learn:measurement-system-analysis-explained).
3. **Elige factores y niveles.** Separa los niveles lo suficiente para que un efecto real pueda verse, pero dentro del rango seguro de operación. Anota los factores que vas a mantener fijos y los factores de ruido que no puedes controlar.
4. **Elige el diseño** de las familias de arriba.
5. **Dimensiónalo.** Decide el efecto más chico que vale la pena detectar, en unidades de la desviación estándar entre corridas σ, y calcula la potencia. Para un diseño 2³, 2 réplicas detectan un efecto de 2σ con 94% de potencia pero uno de 1.5σ solo 76% de las veces; 3 réplicas lo suben a 93%. Consulta [potencia para diseños factoriales de 2 niveles](learn:sample-size-2-level-factorial-design) y [para diseños de cribado](learn:sample-size-plackett-burman-design).
6. **Córrelo** en orden aleatorio, anotando cualquier cosa rara. No "corrijas" una corrida que se vea extraña; anótala.
7. **Analiza** los efectos con una [gráfica de efectos](learn:effects-plots) de Pareto o seminormal, ajusta un modelo con los términos importantes, revisa los residuos y dibuja las gráficas de [efectos principales](learn:main-effects-plot) y de interacción.
8. **Confirma** la mejora predicha con corridas nuevas antes de cambiar el proceso.

## Cómo leer los resultados

- **Primero el tamaño del efecto, después el valor p.** Un efecto significativo de 0.2 N puede no importar; un efecto grande que apenas no sale significativo puede merecer otra mirada con más réplicas.
- **Las interacciones cambian la historia de los efectos principales.** Cuando AB es grande, el efecto de A debe describirse en cada nivel de B, como en el ejemplo de arriba.
- **La curvatura de los puntos centrales** quiere decir que un modelo de dos niveles no alcanza cerca del centro; es la señal usual para pasar a un diseño de superficie de respuesta.
- **Las gráficas de residuos** no deben mostrar patrones contra el orden de corrida ni contra los valores predichos. Una tendencia contra el orden de corrida apunta a una deriva que la aleatorización convirtió en ruido.

## Errores comunes

- **Niveles demasiado cercanos.** El efecto se esconde en el ruido, y el experimento concluye por error que el factor no importa.
- **No aleatorizar** porque cambiar un factor es lento. Si de verdad algunos factores no se pueden reajustar en cada corrida, usa un diseño de parcelas divididas y analízalo como tal.
- **Tratar mediciones repetidas como réplicas.** Así se subestima el ruido y los efectos parecen más significativos de lo que son.
- **Ignorar el sistema de medición.** Un experimento no puede detectar efectos menores que el ruido de medición.
- **Saltarse la corrida de confirmación.** Un modelo ajustado con 16 corridas es una hipótesis hasta que corridas nuevas coincidan con él.

## Preguntas frecuentes

### ¿Cuántos factores puedo estudiar a la vez?

Con un diseño de cribado, 10 o más en 12 a 20 corridas, si esperas que solo unos cuantos importen. Para estimar interacciones de forma confiable, limita el experimento de seguimiento a unos 2 a 5 factores.

### ¿Necesito software de estadística para hacer un DOE?

Lo necesitas para generar diseños fraccionados y óptimos y para analizarlos con comodidad. Los efectos de un factorial completo chico se pueden calcular a mano, como en el ejemplo de arriba.

### ¿Qué pasa si una corrida falla o se pierde?

Un factorial completo al que le falta una corrida todavía se puede analizar con un modelo de regresión, aunque algunas estimaciones quedan correlacionadas. Anota lo que pasó en lugar de repetir la corrida fuera de orden sin registrarlo.

### ¿El DOE es solo para manufactura?

No. Los mismos diseños se usan en laboratorios, desarrollo de producto, configuración de software y agricultura, donde nació el método.

### ¿En qué se distingue el DOE de analizar datos históricos?

En los datos históricos, los ajustes cambian juntos y por razones que no controlas, así que un efecto aparente puede venir de otra cosa. En un experimento tú fijas los factores, de forma independiente y en orden aleatorio, lo que sostiene conclusiones de causa y efecto.
