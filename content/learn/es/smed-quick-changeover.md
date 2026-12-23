---
title: SMED, cambio rápido: reducir el tiempo de cambio paso a paso
description: Cómo SMED reduce el tiempo de cambio separando el trabajo interno del externo, convirtiendo pasos internos y agilizando el resto, con un ejemplo que pasa de 96 a 31 minutos.
slug: smed-cambio-rapido
category: improvement
tools: project.lean.smed
related: pdca-cycle, standard-work, line-balancing, oee-calculator, kanban-sizing
updated: 2026-12-23
---

**SMED (por sus siglas en inglés, cambio de troquel en un solo dígito de minutos) es un método para reducir el tiempo de cambio: el tiempo entre la última pieza buena de un producto y la primera pieza buena del siguiente.** Shigeo Shingo lo desarrolló en plantas japonesas de estampado y moldeo en los años cincuenta y sesenta; el nombre fija la meta de cambios de menos de diez minutos, un número de un solo dígito. El método separa cada paso del cambio en trabajo interno (que solo se puede hacer con la máquina parada) y trabajo externo (que se puede hacer mientras trabaja), saca afuera todo lo posible y después acorta lo que queda.

## En palabras sencillas

Cuando una máquina pasa de un producto a otro, se queda parada y no produce nada. Buena parte de ese tiempo parado se va en tareas que no necesitaban la máquina parada: traer la herramienta siguiente, buscar las mordazas, calentar cosas. El método de cambio rápido lista cada paso, pasa las tareas que se pueden hacer con la máquina andando a antes o después del paro, y luego hace más rápidos los pasos que quedan. Es como el equipo de pits de una carrera, que acomoda cada llanta y cada herramienta antes de que llegue el auto, para que el auto se detenga solo por el trabajo que de verdad lo necesita.

## Cuándo usarlo

- **Los cambios tardan tanto** que la planta corre lotes grandes para evitarlos.
- **Se necesitan lotes más chicos o más variedad**, lo que significa más cambios.
- **Una máquina es cuello de botella**: cada minuto ahorrado en sus cambios es un minuto más de producción.
- **La disponibilidad es baja** en un desglose de [OEE](learn:oee-calculator) y los ajustes son buena parte de las pérdidas.

## Cómo funciona

1. **Graba u observa un cambio completo** y lista cada paso con su tiempo, de la última pieza buena a la primera pieza buena.
2. **Separa el trabajo interno del externo.** Marca cada paso: ¿de verdad hay que parar la máquina para hacerlo?
3. **Saca el trabajo externo del paro**: prepara herramientas, materiales, el siguiente troquel y las listas de verificación antes del paro; guarda lo viejo después.
4. **Convierte trabajo interno en externo** donde se pueda: precalienta el molde fuera de la máquina, preajusta herramientas en un portaherramientas, estandariza alturas para no tener que calzar.
5. **Agiliza lo que queda**: conectores rápidos, sujetadores de una vuelta, pernos de localización, ajustes guardados en lugar de ajustar por prueba y error, dos personas trabajando en paralelo.
6. **Estandariza** el método nuevo en una lista de verificación y en el [trabajo estandarizado](learn:standard-work), y cronométralo otra vez.

```formula
reducción = (tiempo antes − tiempo después) / tiempo antes
```

## Cómo hacerlo en StatLab

Abre el espacio de trabajo del proyecto y elige **Proyecto › Lean › Cambio rápido (SMED)**. Escribe la máquina, de qué y a qué cambia, y la unidad de tiempo, y luego lista cada actividad del cambio con su tiempo y si es interna (máquina parada) o externa (máquina en marcha). Para cada una, di cómo cambia, su nuevo tipo (interna, externa o eliminada) y su nuevo tiempo; un nuevo tipo o tiempo en blanco conserva el anterior. StatLab suma el tiempo interno y externo antes y después, calcula el **recorte del tiempo de cambio**, la parte del tiempo parado que se elimina, y dibuja el cambio antes y después como dos barras, cada una apilada por tiempo interno y externo. Usa un [PDCA](learn:pdca-cycle) para probar el método nuevo antes de que se vuelva el estándar.

## Ejemplo: cambio de molde en una inyectora

Una inyectora cambia de molde cuatro veces al día. El equipo graba un cambio; tarda 96 minutos, todos con la máquina parada:

| Paso | Antes (min) | Tipo actual | Después (min) | Tipo después | Cómo |
| --- | --- | --- | --- | --- | --- |
| 1. Traer el siguiente molde del almacén | 12 | Interno | 12 | Externo | Con la máquina trabajando |
| 2. Traer herramientas y mordazas | 6 | Interno | 6 | Externo | Kit en un carro preparado antes |
| 3. Desconectar las líneas de agua | 5 | Interno | 2 | Interno | Coples rápidos |
| 4. Desmontar y sacar el molde viejo | 10 | Interno | 10 | Interno | |
| 5. Montar y sujetar el molde nuevo | 14 | Interno | 8 | Interno | Altura de sujeción estándar, anillo de centrado |
| 6. Conectar las líneas de agua | 6 | Interno | 2 | Interno | Coples rápidos |
| 7. Precalentar el molde | 20 | Interno | 20 | Externo | Estación de precalentado junto a la máquina |
| 8. Capturar los ajustes de memoria | 8 | Interno | 3 | Interno | Ajustes guardados por molde |
| 9. Disparos de prueba y ajustes | 12 | Interno | 6 | Interno | Menos correcciones con los ajustes guardados |
| 10. Regresar el molde viejo al almacén | 3 | Interno | 3 | Externo | Después del arranque |

```formula
interno antes = 96 min
externo después = 12 + 6 + 20 + 3 = 41 min
interno después = 2 + 10 + 8 + 2 + 3 + 6 = 31 min
reducción del tiempo parado = (96 − 31) / 96 = 67.7%
```

```chart
{"type": "bar", "title": "Máquina parada por cambio, antes y después", "categories": ["Antes", "Tras sacar el trabajo externo", "Tras agilizar"], "values": [96, 55, 31], "yLabel": "Minutos"}
```

## Cómo interpretar los resultados

### En palabras sencillas

La máquina se quedaba parada 96 minutos en cada cambio de molde; ahora se queda parada 31, alrededor de un tercio. La mayor parte de la ganancia vino simplemente de hacer cuatro tareas, traer el molde y las herramientas, calentar el molde y guardar el viejo, mientras la máquina todavía trabaja. El resto vino de coples de agua más rápidos, una altura de sujeción estándar y ajustes guardados. Con cuatro cambios al día, la máquina gana más de cuatro horas de trabajo cada día. El paso más largo que queda es sacar el molde viejo, así que ahí debe empezar la siguiente ronda.

### Los detalles

- **Las dos etapas.** Sacar el trabajo externo del paro ahorró 41 minutos (de 96 a 55) casi sin costo; convertir y agilizar ahorró 24 más (de 55 a 31).
- **Ganancia diaria.** Cuatro cambios al día ahorran 4 × 65 = 260 minutos, 4 horas y 20 minutos de máquina, que pueden ir a producción o a lotes más chicos.
- **El trabajo no desaparece.** Quedan 41 minutos de trabajo externo; alguien tiene que hacerlos antes y después de cada paro, así que planea quién.
- **Siguiente ronda.** El paso 4 (10 min) y el paso 5 (8 min) son ahora el 58% del tiempo parado; un carro que deslice los moldes para meterlos y sacarlos atacaría los dos.
- **Mide la primera pieza buena.** Cuenta el cambio hasta que una pieza pase la inspección, no hasta que la máquina empiece a ciclar; si no, los disparos de prueba se esconden en el tiempo de producción.

## Errores comunes

- **Empezar con equipo caro.** Separar el trabajo interno del externo casi no cuesta y a menudo reduce el tiempo a la mitad.
- **Parar el reloj en el arranque.** El cambio termina con la primera pieza buena.
- **No estandarizar después.** Sin lista de verificación y capacitación, las costumbres viejas regresan en semanas.
- **Mejorar solo el método de un turno.** Todas las cuadrillas deben usar el método nuevo, o el promedio apenas se mueve.
- **No aprovechar el tiempo ahorrado.** Planea si la ganancia va a producción o a lotes más chicos.

## Pon a prueba lo que aprendiste

1. ¿Precalentar el molde es trabajo interno o externo? *Puede ser externo, si el molde se precalienta junto a la máquina mientras ésta sigue trabajando.*
2. Un cambio baja de 80 a 30 minutos. ¿Cuál es la reducción? *(80 − 30) / 80 = 62.5%.*
3. ¿Cuándo termina un cambio? *Cuando se hace la primera pieza buena del producto nuevo, no cuando la máquina vuelve a arrancar.*

## Preguntas frecuentes

### ¿SMED significa que cada cambio debe durar menos de diez minutos?

No. El nombre fija una meta ambiciosa; cualquier reducción grande del tiempo de cambio es un éxito. Algunos cambios pesados siguen durando más de diez minutos aun después de aplicar el método.

### ¿SMED es solo para prensas y máquinas de moldeo?

No. Sirve para cualquier cambio: una línea de llenado que cambia de tamaño de botella, un instrumento de laboratorio que cambia de método, un quirófano entre pacientes.

### ¿Cómo mido el tiempo de cambio?

Desde la última pieza buena del producto viejo hasta la primera pieza buena del nuevo, a velocidad normal. Grábalo, para poder cronometrar y discutir cada paso.

### ¿Qué hay que hacer con el tiempo ahorrado?

O producir más (si la máquina es cuello de botella) o cambiar más seguido y correr lotes más chicos, lo que reduce inventario y tiempo de entrega.
