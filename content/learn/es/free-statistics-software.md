---
title: Software de estadística gratis para ingenieros: qué buscar
description: Qué revisar antes de confiar datos de ingeniería a un software de estadística gratuito: resultados validados, métodos abiertos y privacidad.
slug: software-de-estadistica-gratis
category: basic-statistics
tools:
related: statistics-for-engineers, descriptive-statistics, project-files, import-data, export-data
updated: 2026-12-07
---

Un buen software de estadística gratuito para trabajo de ingeniería te da **resultados que puedes verificar, métodos que puedes ver y control sobre tus datos**. Antes de confiar en cualquier herramienta, revisa seis cosas: si sus resultados están validados contra valores de referencia publicados, si te dice exactamente qué fórmulas y qué valores predeterminados usa, a dónde van tus datos, si funciona sin conexión, si puedes meter y sacar datos en formatos comunes, y si funciona en tu idioma y con tu formato de números. El precio es lo fácil; un Cpk equivocado o un archivo de producción filtrado cuestan mucho más que una licencia. Esta guía explica cada criterio, muestra una prueba de exactitud sencilla que puedes hacer con cualquier herramienta y describe cómo aborda StatLab cada punto.

## En palabras sencillas

Un programa gratuito solo vale la pena si puedes confiar en sus números. Antes de depender de uno, hazte seis preguntas sencillas: ¿se ha comprobado contra respuestas publicadas?, ¿dice cómo calcula cada resultado?, ¿a dónde van tus datos?, ¿funciona sin internet?, ¿puedes meter y sacar tus datos con facilidad?, y ¿habla tu idioma y escribe los números a tu manera? Esta guía explica cada pregunta y te da una prueba rápida que puedes hacer tú mismo con cualquier programa.

## Por qué "gratis" no es la pregunta principal

Las decisiones de ingeniería dependen de resultados estadísticos: si se libera un proceso, si se acepta el lote de un proveedor, si un cambio de diseño sigue adelante. Una herramienta gratuita pero silenciosamente equivocada, o que manda datos confidenciales del proceso a un servidor del que no sabes nada, sale cara de maneras que no aparecen en ninguna factura. Así que juzga el software gratuito con el mismo criterio que cualquier otro instrumento de medición: ¿es exacto, es trazable y es seguro usarlo con datos reales?

## 1. Resultados validados

Un programa de estadística es un instrumento de medición para datos, y como cualquier instrumento necesita calibrarse contra referencias conocidas. Las mejores referencias de exactitud numérica son conjuntos de datos certificados con respuestas publicadas, como los [Statistical Reference Datasets](https://www.nist.gov/itl/sed/statistical-reference-datasets-strd) (StRD) del NIST. Incluyen datos diseñados para exhibir algoritmos débiles, por ejemplo valores con muchos dígitos al inicio que solo difieren en los últimos.

Preguntas que conviene hacer:

- ¿El proyecto dice contra qué valores de referencia revisa sus resultados, y cuántos dígitos deben coincidir?
- ¿Las revisiones son automáticas, para que un cambio posterior no pueda romper una respuesta sin que nadie lo note?
- ¿Se reproducen ejemplos de libros y publicaciones, no solo los casos fáciles?

**Cómo lo aborda StatLab.** Su plan de construcción dice que ningún análisis se publica hasta que reproduce respuestas de referencia publicadas, con pruebas automáticas que corren con cada cambio de código. Cada análisis se sostiene contra respuestas de referencia: los valores certificados del StRD del NIST (estadística univariada, ANOVA de un factor y todos los conjuntos de regresión lineal), ejemplos resueltos de libros de texto y del e-Handbook de NIST/SEMATECH, y valores calculados por separado con 30 o más cifras; el lenguaje de fórmulas de la calculadora se revisa contra los conjuntos NumAcc1 a NumAcc4 y las funciones de probabilidad con al menos 12 cifras significativas.

## Ejemplo resuelto: una prueba de exactitud con tres números

Puedes probar cualquier herramienta en un minuto. Un frecuencímetro revisa un oscilador de 10 MHz tres veces y lee 10,000,000.1, 10,000,000.2 y 10,000,000.3 Hz. Las desviaciones respecto a la media son −0.1, 0 y +0.1 Hz, así que la desviación estándar muestral real es exactamente:

```formula
s = √[((−0.1)² + 0² + 0.1²) / (3 − 1)] = √0.01 = 0.1 Hz
```

Una herramienta que usa la fórmula "abreviada" de los libros, que resta dos sumas enormes y casi iguales, pierde casi toda su precisión:

```formula
s² = (Σx² − (Σx)² / n) / (n − 1)
```

En aritmética estándar de doble precisión, esto da una varianza de 0.03125 y s = 0.17678 Hz, un 77% de más. Agrega un dígito más al inicio (100,000,000.1, 100,000,000.2 y 100,000,000.3 Hz) y la fórmula abreviada da una varianza de −2.0, que es imposible.

Una herramienta cuidadosa primero resta la media y luego eleva al cuadrado las desviaciones. `STDEV` de StatLab en la [supercalculadora](learn:super-calculator) da 0.100000000559 Hz para el primer conjunto y 0.100000001490 Hz para el segundo. La pequeñísima diferencia que queda respecto a 0.1 viene de cómo se guardan en binario valores decimales como 10,000,000.1, no del cálculo.

Captura los tres valores en cualquier herramienta que estés considerando. Si su desviación estándar no es 0.1 con muchos dígitos, desconfía también de su regresión y su ANOVA, que usan el mismo tipo de sumas.

## 2. Métodos transparentes

Dos programas correctos pueden dar respuestas distintas porque usan definiciones distintas. Los cuartiles son el caso clásico. Para los siete valores 2, 4, 6, 8, 10, 12 y 14, la regla (n + 1)p pone el primer y el tercer cuartil en 4 y 12, mientras que otra regla común da 5 y 11. Ninguna es un error, pero necesitas saber cuál estás leyendo, sobre todo cuando comparas con el reporte de otra persona.

Lo mismo pasa con los valores predeterminados de ingeniería: cómo se estima σ en una gráfica de individuos, si la capacidad usa la desviación estándar dentro o la total, qué pruebas de causas especiales están activas.

Preguntas que conviene hacer:

- ¿La documentación dice la fórmula y el estimador detrás de cada resultado?
- ¿Puedes ver, o exportar, el cálculo mismo?

**Cómo lo aborda StatLab.** Su guía del usuario dice qué definiciones usa, como los cuartiles en el rango (n + 1)p, la definición del e-Handbook de NIST/SEMATECH. Sus estimadores siguen valores predeterminados de ingeniería muy usados, y cada cuadro de diálogo deja elegir otro: σ como MR̄/1.128 en gráficas de individuos y la desviación estándar combinada para la capacidad dentro de subgrupos. Debajo de cada resultado de análisis, **Mostrar código** abre código Python que lo reproduce, con tus datos incluidos, que puedes copiar o descargar como archivo `.py` y correr con Python 3, NumPy y SciPy, y el código de Rust que lo calculó. El código fuente de toda la aplicación es público.

## 3. Privacidad de los datos

Los datos de producción muchas veces son confidenciales: rendimientos, tasas de desperdicio, números de parte del cliente, resultados de proveedores. Algunas herramientas suben los datos a un servidor para procesarlos o recopilan estadísticas de uso.

Preguntas que conviene hacer:

- ¿Los datos se procesan en tu computadora o en el servidor de alguien más?
- ¿La herramienta pide una cuenta? ¿Rastrea el uso?
- ¿Podrías usarla en una red con reglas estrictas de manejo de datos?

**Cómo lo aborda StatLab.** Todo corre dentro de tu navegador en tu computadora: la hoja, los cálculos y el motor de estadística, escrito en Rust. Nada de lo que escribes, pegas o importas se sube. StatLab no tiene cuenta ni publicidad, y no agrega analítica propia. Como cualquier sitio web, el servicio que entrega los archivos de la aplicación (Cloudflare) ve tu dirección IP cuando carga la página, pero nunca tus datos. Los archivos van solo entre StatLab y tu propio disco. Si puedes usar datos confidenciales en cualquier herramienta lo siguen decidiendo las reglas de tu empresa.

## 4. Uso sin conexión e instalación

Las plantas tienen pisos de producción sin Wi-Fi, laptops bloqueadas y salas de auditoría sin internet. Una herramienta que necesita un instalador con permisos de administrador, o conexión todo el tiempo, puede simplemente no estar disponible donde están los datos.

**Cómo lo aborda StatLab.** Corre en un navegador web sin instalar nada. Después de la primera visita, el navegador guarda una copia de la aplicación, con su motor de análisis (menos de 1 MB comprimido, escrito en Rust), así que abre y funciona sin conexión. En los navegadores que lo permiten, StatLab también se puede instalar como aplicación con su propia ventana.

## 5. Meter y sacar datos

Los datos llegan como archivos CSV de las máquinas, como hojas de cálculo de los colegas y como celdas pegadas. Los resultados van a reportes, y tu trabajo tiene que poder guardarse y volverse a abrir.

Preguntas que conviene hacer:

- ¿La importación entiende la coma o el punto decimal de tu región, tu orden de fechas y la codificación de texto de tu archivo?
- ¿Puedes exportar resultados y datos en formatos abiertos?
- ¿El archivo de proyecto se puede leer sin la herramienta que lo creó?

**Cómo lo aborda StatLab.** Puedes pegar desde hojas de cálculo, [importar](learn:import-data) archivos CSV, de texto y de Excel (.xlsx) con detección del delimitador, el separador decimal, el orden de las fechas y la codificación, y [exportar](learn:export-data) a CSV y Excel. El trabajo se guarda como [archivo de proyecto](learn:project-files), un archivo de texto en formato JSON con un número de versión del formato, que cualquier editor de texto puede abrir.

## 6. Idioma y formatos de números

Los equipos trabajan entre países. Una herramienta que se usa en una planta de habla hispana debería hablar español, y una coma decimal no debería romper los datos.

**Cómo lo aborda StatLab.** La interfaz, la guía del usuario y estos artículos están en inglés y en español. Los formatos de números y fechas siguen la región del navegador, sin importar el idioma de la interfaz, así que un ingeniero puede usar la interfaz en inglés y aun así escribir 10,25.

## Una lista de revisión

| Criterio | Qué revisar | StatLab |
| --- | --- | --- |
| Resultados validados | Conjuntos de referencia, revisiones automáticas | StRD del NIST y otros valores de referencia, revisados con cada cambio, para cada análisis |
| Métodos transparentes | Fórmulas y valores predeterminados declarados, cálculo visible | Valores predeterminados declarados, Mostrar código en cada resultado, código fuente público |
| Privacidad de los datos | Procesamiento local, sin cuenta, sin rastreo | Corre en el navegador; nada se sube |
| Uso sin conexión | Funciona sin conexión, sin instalador | Funciona sin conexión después de la primera visita |
| Entrada y salida de datos | Importación según la región, exportación en formatos abiertos | Importa CSV, texto y Excel; exporta CSV y Excel |
| Idioma | Tu idioma y tu formato de números | Inglés y español; formatos de números regionales |
| Licencia | Libre para usar, revisar y conservar | Licencia AGPL de GNU, repositorio público |

## Preguntas frecuentes

### ¿El software de estadística de código abierto es suficientemente exacto para trabajo de calidad?

Puede serlo, y la licencia no tiene nada que ver con la exactitud. Lo que importa es la evidencia: revisiones contra referencias publicadas, métodos documentados y una forma de reproducir un resultado de manera independiente. El código abierto ayuda con las dos últimas, porque cualquiera puede leer el código.

### ¿Qué permite la licencia AGPL?

Usar el software para cualquier fin, incluido el trabajo comercial, y copiarlo, modificarlo y compartirlo. Quien comparte StatLab, u opera para otros por la red una copia modificada, tiene que compartir su código fuente con la misma licencia. Usarlo en el trabajo no te obliga a nada: tus datos, tus resultados y el código que StatLab escribe para ti siguen siendo tuyos. El código, el plan de construcción y el avance de StatLab son públicos en [github.com/andres39-spec/Statlab](https://github.com/andres39-spec/Statlab).

### ¿Cómo reviso un resultado en el que no confío?

Corre un caso con respuesta conocida, como la prueba de tres números de arriba o un ejemplo de un libro. En StatLab, abre **Mostrar código** debajo del resultado y corre tú mismo el Python, o trabaja la fórmula paso a paso en la [supercalculadora](learn:super-calculator).

### ¿Qué análisis tiene StatLab hoy?

Además de la hoja, la importación y exportación de archivos y las herramientas de Datos y Calc, StatLab tiene [estadísticas descriptivas](learn:descriptive-statistics), gráficas, pruebas de hipótesis, ANOVA, tablas, pruebas no paramétricas y de equivalencia, potencia y tamaño de muestra, remuestreo, estudios del sistema de medición, regresión, diseño de experimentos, gráficas de control y análisis de capacidad. Otros, como confiabilidad y series de tiempo, siguen un plan de construcción publicado; cada artículo de este sitio muestra si su herramienta ya está disponible. Para un panorama de los métodos mismos, ve [estadística para ingenieros](learn:statistics-for-engineers).
