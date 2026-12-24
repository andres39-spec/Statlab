---
title: Beneficios financieros de un proyecto de mejora: cómo contarlos
description: Cómo calcular los ahorros de un proyecto de mejora: ahorros duros y blandos, costos únicos y recuperación, con un ejemplo resuelto de desperdicio y sus cuentas.
slug: beneficios-financieros
category: improvement
tools: project.define.benefits
related: project-charter, dmaic-explained, oee-calculator, stakeholder-analysis, six-sigma-explained
updated: 2026-12-23
---

**Los beneficios financieros de un proyecto de mejora son el dinero que ahorra o gana cada año, menos lo que cuesta hacer el cambio, contados igual antes y después para que el área de finanzas pueda revisarlos.** Los equipos los estiman en la fase Definir para justificar el proyecto y los confirman en la fase Controlar con datos reales. La división habitual es entre **ahorros duros**, que aparecen en la contabilidad (menos desperdicio, menos tiempo extra, menos material), y **ahorros blandos**, que son reales pero más difíciles de rastrear (menos esfuerzo de inspección que se reasigna, entregas más rápidas, clientes más satisfechos).

## En palabras sencillas

Los gerentes financian proyectos que se pagan solos. Esta hoja pone una cifra a lo que vale resolver el problema: cuánto dinero pierde hoy la planta por su causa, cuánto perdería al alcanzar la meta, la diferencia en un año y lo que cuesta el arreglo mismo. Es como revisar si unas ventanas nuevas se pagan con lo que ahorras en calefacción: comparas el ahorro de cada año con el precio de las ventanas y ves en cuántos meses recuperas tu dinero.

## Cuándo usarlo

- En Definir, para expresar en dinero la justificación del negocio del [acta](learn:project-charter).
- En cada revisión de fase, para actualizar la estimación conforme el equipo aprende más.
- En Controlar, para confirmar los ahorros con los datos reunidos después del cambio, normalmente durante tres a doce meses.

## Cómo funciona

1. **Encuentra el costo del problema por unidad.** Para el desperdicio: el material, la mano de obra y los gastos ya invertidos en una pieza cuando se tira. Para el retrabajo: la mano de obra y el material de la reparación. Para el tiempo muerto: el margen de las piezas que no se hicieron, si se hubieran podido vender.
2. **Multiplícalo por el volumen afectado, antes y después.** Usa la línea base y la meta de la métrica del acta, y el volumen anual planeado.
3. **Resta los costos únicos** del cambio: herramental, equipo, servicios externos, capacitación.
4. **Calcula la recuperación,** los meses de ahorro que se necesitan para cubrir los costos únicos.
5. **Separa los ahorros duros de los blandos,** y acuerda el método con finanzas antes de empezar el proyecto.

```formula
ahorro anual = (tasa base − tasa meta) × volumen anual × costo por unidad
recuperación (meses) = costos únicos ÷ (ahorro anual ÷ 12)
```

## Cómo llenarlo en StatLab

Elige **Proyecto › Definir y planear › Beneficios financieros…**. Escribe la moneda; cada costo y ahorro es de un año. Luego anota cada fuente de ahorro en su propio renglón: si es dura (aparece en la contabilidad) o blanda (real pero no registrada), una descripción, su costo al año ahora y después del proyecto, y cualquier costo único. StatLab calcula el **ahorro al año** de cada renglón y suma los ahorros duros, los blandos y los costos únicos; abajo da la **recuperación** en meses, los costos únicos sobre los ahorros duros de un mes (sin los blandos), y el **neto del primer año**, con quién de finanzas revisó las cifras, cuándo, y los supuestos, como de dónde sale cada costo por unidad. La hoja pertenece a la fase Definir y se actualiza en las revisiones siguientes; el reporte storyboard lleva las cifras más recientes. Para el ejemplo de abajo, un renglón duro con un costo de $35,904 al año ahora (4.8% de 220,000 mangueras a $3.40), $11,220 después (1.5%) y un costo único de $7,700 da un ahorro de $24,684 al año, una recuperación de 3.74 meses y un neto del primer año de $16,984.

## Ejemplo: desperdicio en una línea de engargolado

El [acta](learn:project-charter) de la línea 4 fija la línea base en 4.8% de mangueras rechazadas en la prueba de fuga y la meta en 1.5%. La línea fabrica 220,000 mangueras al año. Finanzas acepta que una manguera desechada cuesta **3.40 dólares** (sus dos conexiones de acero, la manguera, la mano de obra de engargolado y el tiempo de prueba).

- **Mangueras que se salvan al año:** (4.8% − 1.5%) de 220,000 es 3.3% de 220,000, o **7,260 mangueras**.
- **Ahorro duro:** 7,260 × 3.40 = **24,684 dólares al año**.
- **Costos únicos:** un portadados nuevo, 6,500 dólares, y capacitación para los dos turnos, 1,200 dólares: **7,700 dólares**.
- **Recuperación:** 24,684 dólares al año son 2,057 dólares al mes, así que los 7,700 se recuperan en 7,700 ÷ 2,057 = **3.7 meses**.

El equipo también anota dos ahorros blandos, sin sumarlos al total: el técnico de calidad dedica unas cuatro horas menos a la semana al análisis de rechazos, y cerrar la alerta de calidad del cliente protege el contrato del año próximo. Finanzas acepta el ahorro duro como la cifra del proyecto.

En Controlar, el equipo reporta la tasa de rechazo real de las doce semanas posteriores al cambio, la multiplica por el mismo costo por unidad y cambia la estimación por el ahorro confirmado.

## Errores comunes

- **Contar el precio de venta.** Una pieza desechada cuesta lo que se gastó en ella, no lo que valdría al venderla, salvo que la planta esté perdiendo ventas por su causa.
- **Contar dos veces el mismo ahorro.** Menos desperdicio también significa comprar menos material; cuéntalo una sola vez.
- **Anualizar un mes con suerte.** Confirma los ahorros durante el tiempo suficiente para ver que el proceso se asienta.
- **Olvidar los costos únicos.** Un ahorro de 25,000 dólares que requiere una máquina de 200,000 es otro proyecto.
- **Ahorros blandos en el total.** Repórtalos, pero sepáralos de los duros salvo que finanzas esté de acuerdo.

## Comprueba lo aprendido

1. *Una planta hace 100,000 piezas al año; el desperdicio baja de 3% a 1%; cada pieza desechada cuesta 5 dólares. ¿Cuál es el ahorro anual?* 2% de 100,000 son 2,000 piezas, por 5 dólares: 10,000 dólares.
2. *El cambio cuesta 4,000 dólares. ¿Cuál es la recuperación?* 10,000 dólares al año son unos 833 al mes, así que unos 4.8 meses.
3. *¿"Menos quejas de clientes" es un ahorro duro o blando?* Blando, salvo que se pueda ligar a dinero, como penalizaciones que el cliente ya no cobra.

## Preguntas frecuentes

### ¿Quién debe aprobar la cifra de ahorro?

Alguien de finanzas o de contraloría, con un método acordado antes de empezar el proyecto. Su aprobación es lo que hace creíble la cifra en una revisión de fase.

### ¿Y si el proyecto mejora la calidad pero no ahorra dinero?

Dilo. Algunos proyectos valen la pena por seguridad, por cumplimiento o por un requisito del cliente. Expresa el beneficio en esos términos en lugar de inventar un ahorro.

### ¿Cuenta el costo evitado?

El costo evitado (un costo que iba a llegar y ya no llegará, como un turno extra planeado) normalmente se reporta aparte de los ahorros, porque no baja el gasto de hoy.
