---
title: Gráfica de zonas: puntajes para detectar corrimientos
description: Cómo la gráfica de control de zonas puntúa cada media según su zona y da señal cuando el puntaje acumulado llega a 8, con un ejemplo de panadería paso a paso.
slug: grafica-de-zonas
category: control-charts
tools: stat.control-charts.subgroups.zone
related: xbar-r-chart, special-cause-tests, cusum-chart, ewma-chart, control-charts-explained
updated: 2026-12-02
---

Una **gráfica de zonas** es una gráfica de control para medias de subgrupos que reemplaza la lista habitual de reglas de rachas con un solo sistema de puntaje. El área alrededor de la línea central se divide en zonas de 1σ de ancho; cada punto recibe un puntaje según su zona, los puntajes se suman mientras los puntos sigan del mismo lado de la línea central y la gráfica da una señal cuando el total acumulado llega a 8. Junta varias [pruebas de causas especiales](learn:special-cause-tests) en un número que los operadores pueden seguir sin memorizar reglas.

## En palabras sencillas

La mayoría de las gráficas de promedios de grupos vienen con una lista de reglas sobre patrones que hay que recordar. Una gráfica de zonas las cambia por una sola puntuación. El área alrededor de la línea central se divide en franjas; un punto en una franja más lejana gana más puntos, los puntos se suman mientras los promedios se quedan del mismo lado del centro, y el total vuelve a empezar cuando cruzan al otro lado. Cuando el total llega a 8, probablemente algo cambió. Funciona como los puntos de una licencia de manejo: una falta grande o varias chicas seguidas suman el mismo aviso.

## Cuándo usarla

- Graficas medias de subgrupos, como en una [gráfica Xbarra-R](learn:xbar-r-chart), y quieres detectar corrimientos moderados antes que con la prueba 1 sola.
- A quienes leen la gráfica les sirve más una regla simple ("un puntaje de 8 significa parar y revisar") que ocho pruebas.
- Quieres algo intermedio entre una gráfica de Shewhart simple y una gráfica ponderada en el tiempo como [CUSUM](learn:cusum-chart) o [EWMA](learn:ewma-chart), que son más sensibles a corrimientos pequeños y sostenidos pero más difíciles de explicar.

## Cómo funciona

Calcula la línea central y la σ de las medias igual que en la gráfica Xbarra. Con R̄ y el tamaño de subgrupo n, el error estándar de las medias es σ̂_x̄ = A₂R̄/3. Luego:

1. Marca cuatro zonas a cada lado de la línea central: zona 1 dentro de 1σ̂_x̄, zona 2 de 1 a 2σ̂_x̄, zona 3 de 2 a 3σ̂_x̄ y zona 4 más allá de 3σ̂_x̄.
2. Da a cada punto el peso de su zona. Los pesos comunes son 0, 2, 4 y 8 para las zonas 1 a 4. Algunas versiones le dan 1 a la zona 1, para que una racha larga de un lado también dé señal.
3. Suma el peso a un puntaje acumulado mientras los puntos consecutivos sigan del mismo lado de la línea central. Cuando un punto cae del otro lado, el puntaje vuelve a empezar con el peso de ese punto.
4. Da una señal cuando el puntaje llega a 8 o más. Después de una señal, el puntaje empieza de cero en el siguiente punto.

Con pesos 0, 2, 4, 8, la gráfica da señal con un punto más allá de 3σ (como la prueba 1), dos puntos en la zona 3 del mismo lado antes de cruzar la línea central (parecido a la prueba 5), cuatro puntos en la zona 2 (parecido a la prueba 6) o combinaciones como un punto en zona 3 y dos en zona 2. La gráfica de zonas toma el lugar de las ocho pruebas; no apliques ambas, o multiplicas las falsas alarmas.

## Ejemplo

La divisora de una panadería corta masa para hogazas de 500 g. Cada 20 minutos un supervisor pesa 4 hogazas horneadas. Con 20 subgrupos, x̄̄ = 501.725 g y R̄ = 12.0 g. Con n = 4, A₂ = 0.729, así que σ̂_x̄ = 0.729 × 12.0 / 3 = 2.916 g. Los límites de las zonas son:

| | Lado inferior (g) | Lado superior (g) |
| --- | --- | --- |
| 1σ | 498.81 | 504.64 |
| 2σ | 495.89 | 507.56 |
| 3σ (límites de control) | 492.98 | 510.47 |

Los últimos ocho subgrupos, con su puntaje:

| Subgrupo | Media (g) | Lado | Zona | Peso | Puntaje acumulado |
| --- | --- | --- | --- | --- | --- |
| 13 | 499.00 | abajo | 1 | 0 | 0 |
| 14 | 496.50 | abajo | 2 | 2 | 2 |
| 15 | 509.25 | arriba | 3 | 4 | 4 |
| 16 | 503.25 | arriba | 1 | 0 | 4 |
| 17 | 503.50 | arriba | 1 | 0 | 4 |
| 18 | 503.25 | arriba | 1 | 0 | 4 |
| 19 | 505.75 | arriba | 2 | 2 | 6 |
| 20 | 506.25 | arriba | 2 | 2 | 8 |

```chart
{"type": "control", "title": "Gráfica Xbarra del peso de las hogazas", "y": [501.25, 501.75, 500.5, 499.0, 499.25, 501.0, 498.0, 500.5, 499.5, 505.25, 498.25, 503.5, 499.0, 496.5, 509.25, 503.25, 503.5, 503.25, 505.75, 506.25], "center": 501.73, "ucl": 510.47, "lcl": 492.98, "xLabel": "Subgrupo", "yLabel": "Peso medio (g)"}
```

```chart
{"type": "bar", "title": "Puntaje acumulado por zonas", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "values": [0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 0, 0, 2, 4, 4, 4, 4, 6, 8], "lines": [{"value": 8, "label": "Señal = 8"}], "yLabel": "Puntaje acumulado"}
```

Ninguna media sale de los límites de control, y ninguna de las ocho pruebas habituales se ha activado en el subgrupo 20: el subgrupo 15 es el único punto más allá de 2σ, y solo seis puntos seguidos quedan arriba de la línea central. Sin embargo, el puntaje de zonas llega a 8 en el subgrupo 20. La bitácora de producción muestra que justo antes del subgrupo 15 se empezó a usar un lote nuevo de harina, que absorbe más agua. Las hogazas salían unos 5 g más pesadas que antes; se ajustó la divisora.

## Cómo interpretar los resultados

### En palabras sencillas

Ningún promedio de hogazas salió del rango ordinario, y ninguna de las reglas de patrones de costumbre se había activado para el subgrupo 20, el grupo pequeño número 20 de hogazas medido junto. Aun así la puntuación subió: 4 puntos por el promedio del subgrupo 15, 509.25 g, muy arriba del centro, luego 2 más por cada uno de los subgrupos 19 y 20 en la segunda franja, para llegar a 8 en el subgrupo 20, unos 4.5 g arriba de la línea central. La bitácora de producción mostró un lote nuevo de harina, que absorbe más agua, en uso desde justo antes del subgrupo 15, y las hogazas pesaban unos 5 g más. Ajusta la divisora, y lleva una gráfica de la dispersión junto a esta, porque la gráfica de zonas solo vigila el promedio.

### Los detalles

- **Un puntaje de 8 o más** es la señal. Mira los puntos que lo formaron: un punto lejano o varios moderados del mismo lado.
- **Puntajes que crecen despacio** en la zona 2 apuntan a un corrimiento sostenido de 1 a 2σ̂_x̄.
- **Un puntaje que se reinicia seguido** significa que los puntos cruzan la línea central con frecuencia, que es lo que hace un proceso estable.
- **Revisa la dispersión por separado.** La gráfica de zonas solo vigila la media; mantén a su lado una [gráfica R](learn:r-chart) o una [gráfica S](learn:s-chart).
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas de variables para subgrupos › Gráfica de zonas, con subgrupos de 4 y σ por Rbarra, centra la gráfica en 501.725 con la zona 4 más allá de 492.98 y 510.47, y el puntaje acumulado llega a 8 en el subgrupo 20, su primera señal.

## Errores comunes

- **Usar la gráfica de zonas y las ocho pruebas al mismo tiempo.** Cada sistema agrega falsas alarmas; elige uno.
- **Cambiar los pesos después.** Elige los pesos antes de empezar y mantenlos, o la tasa de falsas alarmas de la gráfica será desconocida.
- **Olvidar reiniciar después de una señal.** Arrastrar el puntaje hace que la siguiente señal llegue demasiado pronto.
- **Estimar σ con todos los valores juntos.** Como en toda gráfica Xbarra, σ debe ser la estimación dentro de los subgrupos, o las zonas quedan demasiado anchas.

## Preguntas frecuentes

### ¿Qué son las zonas de una gráfica de zonas?

Son bandas de 1σ̂_x̄ de ancho a cada lado de la línea central: dentro de 1σ, de 1 a 2σ, de 2 a 3σ y más allá de 3σ. Son las mismas zonas que usan las reglas de rachas (en otras gráficas suelen llamarse C, B y A).

### ¿Por qué el puntaje se reinicia cuando un punto cruza la línea central?

El puntaje mide la evidencia de que la media se movió hacia un lado. Un punto del otro lado es evidencia en contra, así que la cuenta vuelve a empezar.

### ¿Es mejor una gráfica de zonas que una Xbarra con reglas de rachas?

Detecta más o menos los mismos patrones. Su ventaja es la sencillez en planta: un número y un umbral. Para corrimientos pequeños que persisten, una [gráfica CUSUM](learn:cusum-chart) o una [gráfica EWMA](learn:ewma-chart) es más sensible.

### ¿Puedo usar una gráfica de zonas con valores individuales?

Sí. Usa la σ̂ = MR̄/1.128 de la gráfica de individuos para fijar las zonas y puntúa cada valor de la misma forma.
