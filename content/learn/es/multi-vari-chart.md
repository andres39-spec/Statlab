---
title: Gráfica multi-vari: cómo encontrar la familia de variación mayor
description: Cómo una gráfica multi-vari separa la variación dentro de la pieza, entre piezas y entre tiempos, con un ejemplo de torno y consejos para planear el estudio.
slug: grafica-multi-vari
category: quality-tools
tools: stat.quality.multi-vari
related: variability-chart, dominant-cause-search-explained, components-search, concentration-chart, main-effects-plot
updated: 2026-12-24
---

Una **gráfica multi-vari** muestra cómo varía una medición en varios niveles a la vez: dentro de una pieza, de pieza a pieza y de un periodo de tiempo a otro. Al graficar los tres niveles juntos, muestra cuál **familia de variación** es la mayor, y eso te dice dónde buscar la causa. Es una de las primeras herramientas de una [búsqueda de causa dominante](learn:dominant-cause-search-explained), porque reduce la lista de sospechosos sin modificar el proceso.

## En palabras sencillas

Una gráfica multi-vari muestra cómo varía una medición en tres niveles a la vez: dentro de una pieza, de una pieza a la siguiente, y de una hora o turno a otro. Ver los tres en una sola gráfica muestra qué tipo de variación es el mayor, y eso te dice dónde buscar la causa, como un detective que reduce los sospechosos a un cuarto antes de registrarlo. No requiere cambiar el proceso, solo un muestreo cuidadoso.

## Cuándo usarla

- Un proceso produce demasiadas piezas fuera de tolerancia y no sabes de dónde viene la variación.
- Los operadores ajustan un parámetro una y otra vez, y sospechas que los ajustes no atacan el problema real.
- Quieres reducir una lista larga de causas posibles antes de hacer experimentos.
- Necesitas ver cómo varía un proceso durante un turno o un día, sin detener la producción.

## Cómo funciona

El estudio muestrea el proceso de forma estructurada, sin cambiar nada:

1. **Elige las familias.** Las tres usuales son **dentro de la pieza** (posicional: los dos extremos de un eje, las cuatro esquinas de un panel, las cavidades de un molde), **de pieza a pieza** (cíclica: piezas consecutivas hechas con segundos de diferencia) y **de tiempo a tiempo** (temporal: horas, turnos, días, lotes).
2. **Muestrea piezas consecutivas a intervalos.** Toma de 3 a 5 piezas consecutivas, mide cada una en las mismas posiciones, espera y repite. Deja correr el reloj lo suficiente para ver el rango habitual de variación. Una guía útil es continuar hasta que el estudio muestre la mayor parte (alrededor del 80%) de la variación que se ve en producción.
3. **Grafica.** Para cada pieza, grafica las lecturas de cada posición y únelas con una línea. Agrupa las piezas por periodo y une los promedios de cada periodo.
4. **Compara las familias.** Usa la amplitud promedio dentro de una pieza, la amplitud promedio de los promedios de pieza dentro de cada periodo y la amplitud de los promedios de los periodos.

```formula
Dentro de la pieza = promedio de (lectura mayor − lectura menor de cada pieza)
De pieza a pieza = promedio, entre periodos, de (promedio de pieza mayor − menor)
De tiempo a tiempo = promedio de periodo mayor − menor
```

La familia con la mayor amplitud contiene la causa dominante. Para una separación formal en componentes de varianza, un ANOVA anidado hace el mismo trabajo con más aritmética, pero la gráfica suele bastar para decidir dónde buscar después.

## Ejemplo

Un torno maquina ejes de acero entre puntos. El plano pide un diámetro de 20.000 a 20.020 mm, y la inspección final rechaza ejes por diámetro bajo. Los operadores ajustan la compensación de la herramienta después de cada rechazo, sin un efecto duradero. El ingeniero muestrea 3 ejes consecutivos cada dos horas y mide cada uno cerca del extremo del cabezal y cerca del extremo del contrapunto.

| Hora | Eje | Extremo del cabezal | Extremo del contrapunto | Promedio del eje |
| --- | --- | --- | --- | --- |
| 7:00 | 1 | 20.012 | 19.998 | 20.0050 |
| 7:00 | 2 | 20.009 | 19.996 | 20.0025 |
| 7:00 | 3 | 20.014 | 20.001 | 20.0075 |
| 9:00 | 1 | 20.010 | 19.997 | 20.0035 |
| 9:00 | 2 | 20.013 | 20.000 | 20.0065 |
| 9:00 | 3 | 20.011 | 19.996 | 20.0035 |
| 11:00 | 1 | 20.015 | 20.002 | 20.0085 |
| 11:00 | 2 | 20.012 | 19.997 | 20.0045 |
| 11:00 | 3 | 20.010 | 19.998 | 20.0040 |
| 13:00 | 1 | 20.011 | 19.996 | 20.0035 |
| 13:00 | 2 | 20.014 | 20.001 | 20.0075 |
| 13:00 | 3 | 20.012 | 19.999 | 20.0055 |

```chart
{"type": "lines", "title": "Gráfica multi-vari del diámetro por posición, eje y hora", "x": ["7:00 #1", "7:00 #2", "7:00 #3", "9:00 #1", "9:00 #2", "9:00 #3", "11:00 #1", "11:00 #2", "11:00 #3", "13:00 #1", "13:00 #2", "13:00 #3"], "series": [{"name": "Extremo del cabezal", "y": [20.012, 20.009, 20.014, 20.010, 20.013, 20.011, 20.015, 20.012, 20.010, 20.011, 20.014, 20.012]}, {"name": "Extremo del contrapunto", "y": [19.998, 19.996, 20.001, 19.997, 20.000, 19.996, 20.002, 19.997, 19.998, 19.996, 20.001, 19.999]}], "xLabel": "Hora y eje", "yLabel": "Diámetro (mm)"}
```

Las tres familias:

| Familia | Cómo se mide | Tamaño (mm) |
| --- | --- | --- |
| Dentro de la pieza | Diferencia promedio entre los dos extremos (de 0.012 a 0.015 en cada eje) | 0.0135 |
| De pieza a pieza | Rango promedio de los tres promedios de eje en cada periodo (0.0050, 0.0030, 0.0045, 0.0040) | 0.0041 |
| De tiempo a tiempo | Rango de los promedios de los periodos (de 20.0045 a 20.0057) | 0.0012 |

## Cómo interpretar los resultados

### En palabras sencillas

La mayor parte de la variación está dentro de cada flecha: cada flecha es unos 0.0135 mm más grande del lado del cabezal que del lado del contrapunto, una conicidad metida en cada pieza. Las diferencias de una flecha a otra son mucho menores, unos 0.004 mm, y el cambio de hora a hora es mínimo, cerca de 0.001 mm. Eso explica por qué ajustar el desplazamiento de la herramienta después de cada rechazo nunca ayudó: un ajuste mueve los dos extremos juntos y no puede quitar una conicidad. Una conicidad constante en un torno apunta a un contrapunto desalineado con el husillo; lo estaba, y una vez corregido las flechas quedaron holgadamente dentro de la tolerancia.

### Los detalles

- **Domina la variación dentro de la pieza.** Cada eje mide unos 0.0135 mm más en el extremo del cabezal que en el del contrapunto. Las dos líneas de la gráfica corren paralelas y nunca se cruzan. Es una conicidad, presente en cada pieza.
- **La variación de tiempo a tiempo es pequeña.** Los promedios de los periodos difieren solo 0.0012 mm. El desgaste de la herramienta y el calentamiento, las razones detrás de tantos ajustes de compensación, no son el problema. Mover la compensación desplaza los dos extremos juntos y no puede eliminar una conicidad.
- **La variación de pieza a pieza es la segunda.** Unos 0.004 mm de variación entre ejes consecutivos es real, pero mucho menor que la conicidad.
- **Dónde buscar después.** Una conicidad constante en un torno que trabaja entre puntos apunta a la alineación del contrapunto con el eje del husillo, o a que la pieza se flexiona más en un extremo. El ingeniero revisa la alineación del contrapunto y la encuentra desplazada. Después de corregirla, la dispersión restante (de pieza a pieza más de tiempo a tiempo) queda muy dentro de la tolerancia de 0.020 mm.
- **Lo que imprime StatLab.** Estadísticas › Herramientas de calidad › Gráfica multi-vari con Diámetro como respuesta y Hora, Eje y Extremo como factores dibuja los dos extremos de cada eje, une los promedios de los ejes dentro de cada hora y los promedios de las horas entre sí, y da estas tres familias: hora 0.001167 mm, eje dentro de la hora 0.004125 mm y extremo dentro del eje 0.013500 mm. Sus componentes de varianza dan al extremo dentro del eje el 100% de la varianza: con una lectura en cada extremo, esa familia hace las veces del error, y los componentes de la hora y del eje, estimados por debajo de 0, se muestran como 0.

## Errores comunes

- **Un estudio demasiado corto.** Si el estudio dura una hora y el problema aparece cada semana, la familia de tiempo a tiempo se ve pequeña solo porque el estudio no la captó. Continúa hasta ver el rango habitual del problema.
- **Cambiar el proceso durante el estudio.** Un estudio multi-vari observa; no debe incluir ajustes, a menos que los registres y los trates como una familia.
- **Medir posiciones distintas en piezas distintas.** La variación dentro de la pieza solo aparece si todas las piezas se miden en las mismas posiciones.
- **Ignorar el sistema de medición.** Si el instrumento varía tanto como las piezas, todas las familias se ven grandes. Revisa primero el instrumento, por ejemplo con una [gráfica de concordancia de mediciones](learn:measurement-agreement-plot).
- **Usar solo la desviación estándar general.** Mezcla todas las familias en un solo número y esconde la estructura que la gráfica revela.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica multi-vari y una gráfica de variabilidad?

Las dos muestran datos agrupados por varios factores. La gráfica multi-vari se construye alrededor de las familias de variación y une promedios para mostrar cómo se desplaza cada nivel. La [gráfica de variabilidad](learn:variability-chart) muestra cada observación en una jerarquía de factores y suele agregar una gráfica de desviaciones estándar, por eso es común en estudios de medición y al comparar la dispersión de grupos.

### ¿Cuántas piezas necesito para un estudio multi-vari?

Muchas veces bastan de 3 a 5 piezas consecutivas por periodo y de 4 a 6 periodos, si los periodos cubren todo el rango del problema. Más que la cantidad, importa que el muestreo capte la variación que causa los rechazos.

### ¿Y si dos familias tienen un tamaño parecido?

Entonces tienes dos causas que investigar, o una causa que actúa sobre ambas. Divide más la familia mayor (por ejemplo, por cavidad o por husillo) y repite el estudio.

### ¿Puedo usar una gráfica multi-vari con más de tres familias?

Sí. Agrega familias como cavidad, operador, lote de material o máquina. Con más de tres o cuatro niveles la gráfica se satura, así que haz gráficas separadas para distintos pares de factores.
