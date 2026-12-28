//! The roadmaps: each a list of phases, each phase with the output its tollgate approves, a checklist
//! for the review, and the tools and analyses that usually serve it. Our own wording throughout.

use super::Words;

/// A phase of a roadmap.
pub struct PhaseDef {
    pub id: &'static str,
    pub name: Words,
    /// What the tollgate approves at the end of the phase.
    pub tollgate: Words,
    /// The questions the review answers before the phase passes.
    pub checklist: &'static [Words],
    /// Tool kinds that usually serve this phase, in the order they are used.
    pub tools: &'static [&'static str],
    /// Menu commands (Stat and Graph) that usually serve this phase.
    pub analyses: &'static [&'static str],
}

/// A roadmap.
pub struct Roadmap {
    pub id: &'static str,
    pub name: Words,
    pub purpose: Words,
    pub phases: &'static [PhaseDef],
}

const fn w(en: &'static str, es: &'static str) -> Words {
    Words::new(en, es)
}

static DMAIC: Roadmap = Roadmap {
    id: "dmaic",
    name: w("DMAIC", "DMAIC"),
    purpose: w(
        "Improve an existing process whose results fall short: define the problem, measure it, find the root cause, fix it and hold the gain.",
        "Mejorar un proceso existente cuyos resultados se quedan cortos: definir el problema, medirlo, encontrar la causa raíz, corregirla y mantener la ganancia.",
    ),
    phases: &[
        PhaseDef {
            id: "define",
            name: w("Define", "Definir"),
            tollgate: w(
                "An approved charter with a baseline metric and a goal",
                "Un acta aprobada con una métrica de línea base y una meta",
            ),
            checklist: &[
                w(
                    "The problem is stated in numbers, without causes or solutions",
                    "El problema está planteado en números, sin causas ni soluciones",
                ),
                w("The goal names its metric, its target and its date", "La meta nombra su métrica, su objetivo y su fecha"),
                w("The scope says what is in and what is out", "El alcance dice qué entra y qué no"),
                w("The customers and what is critical to them are known", "Se conocen los clientes y lo que es crítico para ellos"),
                w("The sponsor has approved the charter and the team", "El patrocinador aprobó el acta y el equipo"),
            ],
            tools: &["charter", "sipoc", "voc", "ctq-tree", "stakeholders", "raci", "benefits", "plan"],
            analyses: &["stat.quality.pareto", "graph.time-series"],
        },
        PhaseDef {
            id: "measure",
            name: w("Measure", "Medir"),
            tollgate: w(
                "An accepted measurement system and the baseline capability",
                "Un sistema de medición aceptado y la capacidad de línea base",
            ),
            checklist: &[
                w("The process is mapped, with where the data come from", "El proceso está mapeado, con de dónde salen los datos"),
                w(
                    "A data collection plan says what, where, how often and who",
                    "Un plan de recolección dice qué, dónde, cada cuánto y quién",
                ),
                w("The measurement system has been studied and accepted", "El sistema de medición se estudió y se aceptó"),
                w("The baseline is charted and its stability judged", "La línea base está graficada y se juzgó su estabilidad"),
                w("The baseline capability or defect rate is known", "Se conoce la capacidad o la tasa de defectos de línea base"),
            ],
            tools: &["process-map", "vsm", "data-collection"],
            analyses: &[
                "stat.quality.gage.crossed",
                "stat.quality.attribute-agreement",
                "stat.control-charts.individuals.i-mr",
                "stat.quality.capability.normal",
                "stat.basic.graphical-summary",
            ],
        },
        PhaseDef {
            id: "analyze",
            name: w("Analyze", "Analizar"),
            tollgate: w("A root cause confirmed with data", "Una causa raíz confirmada con datos"),
            checklist: &[
                w("The possible causes have been listed and narrowed down", "Las causas posibles se listaron y se redujeron"),
                w(
                    "The suspected causes were tested with data, not opinion",
                    "Las causas sospechadas se probaron con datos, no con opiniones",
                ),
                w("The root cause explains the size of the problem", "La causa raíz explica el tamaño del problema"),
                w("The team agrees which causes to act on", "El equipo está de acuerdo en qué causas atacar"),
            ],
            tools: &["fishbone", "five-whys", "ce-matrix", "mind-map", "ct-tree"],
            analyses: &[
                "stat.basic.two-t",
                "stat.anova.one-way",
                "stat.basic.correlation",
                "stat.regression.fit",
                "stat.tables.cross-tabulation",
                "stat.quality.multi-vari",
            ],
        },
        PhaseDef {
            id: "improve",
            name: w("Improve", "Mejorar"),
            tollgate: w("An improvement proven against the baseline", "Una mejora probada contra la línea base"),
            checklist: &[
                w(
                    "Solutions were generated and chosen on agreed criteria",
                    "Las soluciones se generaron y se eligieron con criterios acordados",
                ),
                w("The risks of the chosen solution were assessed", "Se evaluaron los riesgos de la solución elegida"),
                w("A pilot ran and its results were measured", "Se corrió un piloto y se midieron sus resultados"),
                w("The data show the improvement against the baseline", "Los datos muestran la mejora contra la línea base"),
            ],
            tools: &["pugh", "desirability", "impact-effort", "pfmea", "pilot-plan"],
            analyses: &["stat.doe.factorial.create", "stat.doe.factorial.analyze", "stat.regression.optimizer", "stat.basic.two-t"],
        },
        PhaseDef {
            id: "control",
            name: w("Control", "Controlar"),
            tollgate: w("A stable process and the owner's sign-off", "Un proceso estable y la firma del dueño"),
            checklist: &[
                w(
                    "A control plan says what is checked, how and what to do when it drifts",
                    "Un plan de control dice qué se revisa, cómo y qué hacer si se desvía",
                ),
                w("The process is charted and stable at its new level", "El proceso está graficado y estable en su nuevo nivel"),
                w("Standard work and training are in place", "El trabajo estandarizado y la capacitación están listos"),
                w("The owner has accepted the process and its plan", "El dueño aceptó el proceso y su plan"),
                w("The benefits are confirmed and the lessons recorded", "Los beneficios están confirmados y las lecciones registradas"),
            ],
            tools: &["control-plan", "standard-work", "handoff", "lessons"],
            analyses: &["stat.control-charts.individuals.i-mr", "stat.quality.capability.normal"],
        },
    ],
};

static DMADV: Roadmap = Roadmap {
    id: "dmadv",
    name: w("DMADV", "DMADV"),
    purpose: w(
        "Design a new product or process that meets what customers need from the start: define, measure needs, analyze concepts, design and verify.",
        "Diseñar un producto o proceso nuevo que cumpla desde el inicio lo que el cliente necesita: definir, medir necesidades, analizar conceptos, diseñar y verificar.",
    ),
    phases: &[
        PhaseDef {
            id: "define",
            name: w("Define", "Definir"),
            tollgate: w("An approved charter for the design", "Un acta aprobada para el diseño"),
            checklist: &[
                w("The opportunity and its scope are stated", "La oportunidad y su alcance están planteados"),
                w("The team, sponsor and plan are agreed", "El equipo, el patrocinador y el plan están acordados"),
            ],
            tools: &["charter", "stakeholders", "plan"],
            analyses: &[],
        },
        PhaseDef {
            id: "measure",
            name: w("Measure", "Medir"),
            tollgate: w(
                "Customer needs turned into measurable requirements",
                "Las necesidades del cliente convertidas en requisitos medibles",
            ),
            checklist: &[
                w("The customers' voices were gathered", "Se recogió la voz de los clientes"),
                w("Each need has a measurable requirement and a target", "Cada necesidad tiene un requisito medible y un objetivo"),
            ],
            tools: &["voc", "ctq-tree", "kano", "house-of-quality"],
            analyses: &[],
        },
        PhaseDef {
            id: "analyze",
            name: w("Analyze", "Analizar"),
            tollgate: w("A concept chosen on the requirements", "Un concepto elegido según los requisitos"),
            checklist: &[
                w("Several concepts were compared on the requirements", "Se compararon varios conceptos según los requisitos"),
                w("The chosen concept's risks are known", "Se conocen los riesgos del concepto elegido"),
            ],
            tools: &["pugh", "dfmea", "swot"],
            analyses: &[],
        },
        PhaseDef {
            id: "design",
            name: w("Design", "Diseñar"),
            tollgate: w("A detailed design predicted to meet the requirements", "Un diseño detallado que se prevé cumple los requisitos"),
            checklist: &[
                w("The design's settings and tolerances are set", "Los ajustes y tolerancias del diseño están fijados"),
                w("Its capability against the requirements is predicted", "Se predice su capacidad contra los requisitos"),
            ],
            tools: &["dfmea", "monte-carlo", "process-map"],
            analyses: &["stat.doe.factorial.create", "stat.doe.response-surface.analyze", "stat.regression.optimizer"],
        },
        PhaseDef {
            id: "verify",
            name: w("Verify", "Verificar"),
            tollgate: w(
                "A pilot that meets the requirements and a handoff to production",
                "Un piloto que cumple los requisitos y la entrega a producción",
            ),
            checklist: &[
                w("A pilot ran and met the requirements", "Se corrió un piloto y cumplió los requisitos"),
                w("The control plan and the owner are in place", "El plan de control y el dueño están listos"),
            ],
            tools: &["pilot-plan", "control-plan", "handoff", "lessons"],
            analyses: &["stat.quality.capability.normal"],
        },
    ],
};

static CDOV: Roadmap = Roadmap {
    id: "cdov",
    name: w("CDOV", "CDOV"),
    purpose: w(
        "Develop a product or technology: choose the concept, design it, optimize it for robustness and verify it before launch.",
        "Desarrollar un producto o tecnología: elegir el concepto, diseñarlo, optimizarlo para que sea robusto y verificarlo antes del lanzamiento.",
    ),
    phases: &[
        PhaseDef {
            id: "concept",
            name: w("Concept", "Concepto"),
            tollgate: w("A concept chosen on the customers' requirements", "Un concepto elegido según los requisitos de los clientes"),
            checklist: &[
                w("The requirements come from the customers' voices", "Los requisitos vienen de la voz de los clientes"),
                w("The concepts were compared and one chosen", "Se compararon los conceptos y se eligió uno"),
            ],
            tools: &["charter", "voc", "kano", "house-of-quality", "pugh"],
            analyses: &[],
        },
        PhaseDef {
            id: "design",
            name: w("Design", "Diseño"),
            tollgate: w(
                "A design whose functions are understood and their risks assessed",
                "Un diseño cuyas funciones se entienden y cuyos riesgos se evaluaron",
            ),
            checklist: &[
                w("The design's functions and their measures are defined", "Las funciones del diseño y sus medidas están definidas"),
                w("A design FMEA covers its failure modes", "Un AMEF de diseño cubre sus modos de falla"),
            ],
            tools: &["dfmea", "ct-tree"],
            analyses: &["stat.doe.factorial.create", "stat.doe.factorial.analyze"],
        },
        PhaseDef {
            id: "optimize",
            name: w("Optimize", "Optimizar"),
            tollgate: w("Settings that make the design robust to noise", "Ajustes que hacen al diseño robusto al ruido"),
            checklist: &[
                w("The settings were optimized with designed experiments", "Los ajustes se optimizaron con experimentos diseñados"),
                w("Tolerances are set from the transfer function", "Las tolerancias se fijan a partir de la función de transferencia"),
            ],
            tools: &["monte-carlo"],
            analyses: &["stat.doe.response-surface.analyze", "stat.doe.taguchi.analyze", "stat.regression.optimizer"],
        },
        PhaseDef {
            id: "verify",
            name: w("Verify", "Verificar"),
            tollgate: w("A capable design ready for launch", "Un diseño capaz listo para el lanzamiento"),
            checklist: &[
                w("Prototypes met the requirements with capability", "Los prototipos cumplieron los requisitos con capacidad"),
                w("The control plan is ready for production", "El plan de control está listo para producción"),
            ],
            tools: &["control-plan", "handoff", "lessons"],
            analyses: &["stat.quality.capability.normal"],
        },
    ],
};

static DOMINANT_CAUSE: Roadmap = Roadmap {
    id: "dominant-cause",
    name: w("Dominant-cause search", "Búsqueda de la causa dominante"),
    purpose: w(
        "Find the one cause that drives most of the variation by comparing the best and worst units, and lock it in with realistic tolerances and Pre-Control.",
        "Encontrar la causa que provoca la mayor parte de la variación comparando las mejores y las peores unidades, y fijarla con tolerancias realistas y precontrol.",
    ),
    phases: &[
        PhaseDef {
            id: "define",
            name: w("Define the problem output", "Definir la salida del problema"),
            tollgate: w("A measurable output and the size of the problem", "Una salida medible y el tamaño del problema"),
            checklist: &[
                w(
                    "The output that shows the problem is defined and measurable",
                    "La salida que muestra el problema está definida y es medible",
                ),
                w("The best and worst units can be told apart", "Se pueden distinguir las mejores de las peores unidades"),
            ],
            tools: &["charter", "plan"],
            analyses: &["graph.histogram"],
        },
        PhaseDef {
            id: "measure",
            name: w("Check the measurement", "Revisar la medición"),
            tollgate: w("A measurement that can see the difference", "Una medición que puede ver la diferencia"),
            checklist: &[w(
                "The measurement's variation is small against the part-to-part variation",
                "La variación de la medición es pequeña frente a la variación entre partes",
            )],
            tools: &["data-collection"],
            analyses: &["stat.dominant-cause.measurement-agreement", "stat.quality.gage.crossed"],
        },
        PhaseDef {
            id: "converge",
            name: w("Converge on the cause", "Converger a la causa"),
            tollgate: w("The family of variation that holds the dominant cause", "La familia de variación que contiene la causa dominante"),
            checklist: &[
                w(
                    "A multi-vari study showed which family of variation is largest",
                    "Un estudio multi-vari mostró cuál familia de variación es la mayor",
                ),
                w(
                    "Components search, paired comparisons or product/process search narrowed it down",
                    "La búsqueda de componentes, las comparaciones pareadas o la búsqueda de producto/proceso la acotaron",
                ),
                w("Variables search isolated the dominant cause", "La búsqueda de variables aisló la causa dominante"),
            ],
            tools: &["fishbone", "five-whys"],
            analyses: &[
                "stat.quality.multi-vari",
                "stat.dominant-cause.components-search",
                "stat.dominant-cause.paired-comparisons",
                "stat.dominant-cause.product-process-search",
                "stat.dominant-cause.variables-search",
            ],
        },
        PhaseDef {
            id: "confirm",
            name: w("Confirm", "Confirmar"),
            tollgate: w("A confirmed improvement, better against current", "Una mejora confirmada, mejor contra actual"),
            checklist: &[w("A B vs C test confirmed the improvement", "Una prueba B vs C confirmó la mejora")],
            tools: &["pilot-plan"],
            analyses: &["stat.dominant-cause.b-vs-c", "stat.dominant-cause.end-count"],
        },
        PhaseDef {
            id: "tolerance",
            name: w("Set realistic tolerances", "Fijar tolerancias realistas"),
            tollgate: w(
                "The cause's tolerance set from the output's specification",
                "La tolerancia de la causa fijada a partir de la especificación de la salida",
            ),
            checklist: &[w(
                "The cause's tolerance comes from its relation to the output",
                "La tolerancia de la causa sale de su relación con la salida",
            )],
            tools: &[],
            analyses: &["stat.dominant-cause.tolerance-parallelogram", "stat.regression.fitted-line"],
        },
        PhaseDef {
            id: "lock",
            name: w("Lock it in", "Fijarlo"),
            tollgate: w("Key settings locked and Pre-Control running", "Ajustes clave fijados y el precontrol en marcha"),
            checklist: &[
                w("The key settings are locked: who, how, where and when", "Los ajustes clave están fijados: quién, cómo, dónde y cuándo"),
                w("Pre-Control watches the output", "El precontrol vigila la salida"),
                w("The owner has signed off", "El dueño dio su firma"),
            ],
            tools: &["key-settings-lock", "process-certification", "control-plan", "standard-work", "handoff", "lessons"],
            analyses: &["stat.dominant-cause.pre-control"],
        },
    ],
};

static EIGHT_D: Roadmap = Roadmap {
    id: "8d",
    name: w("8D problem solving", "Solución de problemas 8D"),
    purpose: w(
        "Answer a customer complaint in eight disciplines: from the team and containment to the root cause, the permanent fix and preventing it again.",
        "Responder una queja del cliente en ocho disciplinas: del equipo y la contención a la causa raíz, la corrección permanente y evitar que se repita.",
    ),
    phases: &[
        PhaseDef {
            id: "d0",
            name: w("D0 Prepare", "D0 Preparar"),
            tollgate: w("The complaint is understood and an 8D is needed", "Se entiende la queja y hace falta un 8D"),
            checklist: &[w("The symptom is described and its urgency judged", "El síntoma está descrito y su urgencia juzgada")],
            tools: &["containment"],
            analyses: &[],
        },
        PhaseDef {
            id: "d1",
            name: w("D1 Team", "D1 Equipo"),
            tollgate: w("A team with the knowledge and the authority", "Un equipo con el conocimiento y la autoridad"),
            checklist: &[w(
                "The team covers the process, the product and the customer",
                "El equipo cubre el proceso, el producto y el cliente",
            )],
            tools: &["charter", "raci"],
            analyses: &[],
        },
        PhaseDef {
            id: "d2",
            name: w("D2 Describe the problem", "D2 Describir el problema"),
            tollgate: w(
                "The problem described in numbers: what, where, when, how big",
                "El problema descrito en números: qué, dónde, cuándo, qué tan grande",
            ),
            checklist: &[w(
                "Is and is-not are stated for what, where, when and how many",
                "Se plantea qué es y qué no es para qué, dónde, cuándo y cuántos",
            )],
            tools: &["five-whys"],
            analyses: &["stat.quality.pareto"],
        },
        PhaseDef {
            id: "d3",
            name: w("D3 Contain", "D3 Contener"),
            tollgate: w("The customer protected while the cause is found", "El cliente protegido mientras se encuentra la causa"),
            checklist: &[w("Containment is in place and its effect verified", "La contención está puesta y su efecto verificado")],
            tools: &["containment"],
            analyses: &[],
        },
        PhaseDef {
            id: "d4",
            name: w("D4 Root cause", "D4 Causa raíz"),
            tollgate: w("The root cause and the escape point verified", "La causa raíz y el punto de escape verificados"),
            checklist: &[
                w(
                    "The root cause was verified by turning the problem on and off",
                    "La causa raíz se verificó encendiendo y apagando el problema",
                ),
                w("Why the problem escaped detection is known", "Se sabe por qué el problema escapó a la detección"),
            ],
            tools: &["fishbone", "five-whys"],
            analyses: &["stat.basic.two-t", "stat.tables.cross-tabulation"],
        },
        PhaseDef {
            id: "d5",
            name: w("D5 Choose corrective actions", "D5 Elegir acciones correctivas"),
            tollgate: w("Corrective actions chosen and shown to work", "Acciones correctivas elegidas y demostradas"),
            checklist: &[w(
                "The actions remove the root cause without new risks",
                "Las acciones eliminan la causa raíz sin riesgos nuevos",
            )],
            tools: &["pfmea", "pugh"],
            analyses: &[],
        },
        PhaseDef {
            id: "d6",
            name: w("D6 Implement and validate", "D6 Implementar y validar"),
            tollgate: w("Permanent actions in place and validated", "Acciones permanentes puestas y validadas"),
            checklist: &[w(
                "The data show the problem gone after the change",
                "Los datos muestran que el problema desapareció tras el cambio",
            )],
            tools: &["pilot-plan", "control-plan"],
            analyses: &["stat.control-charts.attributes.p"],
        },
        PhaseDef {
            id: "d7",
            name: w("D7 Prevent recurrence", "D7 Prevenir la recurrencia"),
            tollgate: w(
                "Systems changed so it cannot happen again elsewhere",
                "Sistemas cambiados para que no vuelva a pasar en otro lugar",
            ),
            checklist: &[w("Similar products and processes were checked", "Se revisaron productos y procesos similares")],
            tools: &["standard-work", "lessons"],
            analyses: &[],
        },
        PhaseDef {
            id: "d8",
            name: w("D8 Recognize the team", "D8 Reconocer al equipo"),
            tollgate: w("The 8D closed and the team recognized", "El 8D cerrado y el equipo reconocido"),
            checklist: &[w("The customer accepted the closure", "El cliente aceptó el cierre")],
            tools: &["handoff"],
            analyses: &[],
        },
    ],
};

static A3: Roadmap = Roadmap {
    id: "a3",
    name: w("A3 report", "Reporte A3"),
    purpose: w(
        "Tell a whole improvement on one sheet: the background, the current state, the goal, the causes, the countermeasures and the follow-up.",
        "Contar una mejora completa en una hoja: el contexto, el estado actual, la meta, las causas, las contramedidas y el seguimiento.",
    ),
    phases: &[
        PhaseDef {
            id: "plan",
            name: w("Background, current state and goal", "Contexto, estado actual y meta"),
            tollgate: w("The gap between now and the goal, in numbers", "La brecha entre hoy y la meta, en números"),
            checklist: &[w("The current state is drawn and measured", "El estado actual está dibujado y medido")],
            tools: &["charter", "process-map"],
            analyses: &["stat.quality.pareto"],
        },
        PhaseDef {
            id: "analysis",
            name: w("Root cause analysis", "Análisis de causa raíz"),
            tollgate: w("The causes of the gap", "Las causas de la brecha"),
            checklist: &[w("The causes were checked against the facts", "Las causas se comprobaron contra los hechos")],
            tools: &["fishbone", "five-whys"],
            analyses: &[],
        },
        PhaseDef {
            id: "countermeasures",
            name: w("Countermeasures and plan", "Contramedidas y plan"),
            tollgate: w("Countermeasures with owners and dates", "Contramedidas con responsables y fechas"),
            checklist: &[w("Each cause has a countermeasure with an owner", "Cada causa tiene una contramedida con responsable")],
            tools: &["impact-effort", "action-plan"],
            analyses: &[],
        },
        PhaseDef {
            id: "follow-up",
            name: w("Results and follow-up", "Resultados y seguimiento"),
            tollgate: w("Results confirmed and the standard updated", "Resultados confirmados y el estándar actualizado"),
            checklist: &[w("The results were measured against the goal", "Los resultados se midieron contra la meta")],
            tools: &["standard-work", "lessons"],
            analyses: &["graph.time-series"],
        },
    ],
};

static PDCA: Roadmap = Roadmap {
    id: "pdca",
    name: w("PDCA", "PHVA"),
    purpose: w(
        "Plan a change, do it on a small scale, check the results and act on what was learned, then turn the wheel again.",
        "Planear un cambio, hacerlo en pequeño, verificar los resultados y actuar según lo aprendido, y volver a girar la rueda.",
    ),
    phases: &[
        PhaseDef {
            id: "plan",
            name: w("Plan", "Planear"),
            tollgate: w("A plan with a prediction to test", "Un plan con una predicción que probar"),
            checklist: &[w(
                "The change, its prediction and its measure are written",
                "El cambio, su predicción y su medida están escritos",
            )],
            tools: &["charter", "fishbone", "action-plan"],
            analyses: &[],
        },
        PhaseDef {
            id: "do",
            name: w("Do", "Hacer"),
            tollgate: w("The change tried on a small scale", "El cambio probado en pequeño"),
            checklist: &[w(
                "The trial ran as planned and its data were collected",
                "La prueba se corrió como se planeó y se recogieron sus datos",
            )],
            tools: &["pilot-plan", "data-collection"],
            analyses: &[],
        },
        PhaseDef {
            id: "check",
            name: w("Check", "Verificar"),
            tollgate: w("The results compared with the prediction", "Los resultados comparados con la predicción"),
            checklist: &[w("The data were compared with the prediction", "Los datos se compararon con la predicción")],
            tools: &[],
            analyses: &["stat.basic.two-t", "graph.time-series"],
        },
        PhaseDef {
            id: "act",
            name: w("Act", "Actuar"),
            tollgate: w("The change adopted, adapted or abandoned", "El cambio adoptado, adaptado o abandonado"),
            checklist: &[w("The decision and the next cycle are recorded", "La decisión y el siguiente ciclo están registrados")],
            tools: &["standard-work", "lessons"],
            analyses: &[],
        },
    ],
};

static KAIZEN: Roadmap = Roadmap {
    id: "kaizen",
    name: w("Improvement event (kaizen)", "Evento de mejora (kaizen)"),
    purpose: w(
        "Improve an area in a few focused days: prepare, map the current state, design and try the future state, and follow up.",
        "Mejorar un área en pocos días de trabajo enfocado: preparar, mapear el estado actual, diseñar y probar el estado futuro, y dar seguimiento.",
    ),
    phases: &[
        PhaseDef {
            id: "prepare",
            name: w("Prepare", "Preparar"),
            tollgate: w("Scope, team and data ready before the event", "Alcance, equipo y datos listos antes del evento"),
            checklist: &[w("The scope, the targets and the team are set", "El alcance, los objetivos y el equipo están definidos")],
            tools: &["charter", "plan"],
            analyses: &[],
        },
        PhaseDef {
            id: "current",
            name: w("Current state", "Estado actual"),
            tollgate: w("The current state seen and measured at the workplace", "El estado actual visto y medido en el lugar de trabajo"),
            checklist: &[w(
                "Cycle times and waste were observed where the work happens",
                "Se observaron tiempos de ciclo y desperdicios donde ocurre el trabajo",
            )],
            tools: &["vsm", "process-map", "line-balancing", "five-s"],
            analyses: &[],
        },
        PhaseDef {
            id: "future",
            name: w("Future state and trial", "Estado futuro y prueba"),
            tollgate: w("The future state tried and its results measured", "El estado futuro probado y sus resultados medidos"),
            checklist: &[w("The changes were tried during the event", "Los cambios se probaron durante el evento")],
            tools: &["smed", "kanban", "standard-work", "impact-effort"],
            analyses: &[],
        },
        PhaseDef {
            id: "follow-up",
            name: w("Follow-up", "Seguimiento"),
            tollgate: w("Open actions closed within 30 days", "Acciones abiertas cerradas en 30 días"),
            checklist: &[w("The open actions have owners and dates", "Las acciones abiertas tienen responsables y fechas")],
            tools: &["action-plan", "lessons"],
            analyses: &[],
        },
    ],
};

static QFD: Roadmap = Roadmap {
    id: "qfd",
    name: w("QFD", "QFD"),
    purpose: w(
        "Deploy the customers' wishes into the design: what they want, how the design delivers it and which features matter most.",
        "Desplegar los deseos de los clientes en el diseño: qué quieren, cómo lo entrega el diseño y qué características importan más.",
    ),
    phases: &[
        PhaseDef {
            id: "voice",
            name: w("Voice of the customer", "Voz del cliente"),
            tollgate: w("The customers' needs, ranked", "Las necesidades de los clientes, priorizadas"),
            checklist: &[w(
                "The needs come from the customers in their own words",
                "Las necesidades vienen de los clientes en sus propias palabras",
            )],
            tools: &["voc", "kano"],
            analyses: &[],
        },
        PhaseDef {
            id: "house",
            name: w("House of quality", "Casa de la calidad"),
            tollgate: w("Design requirements ranked by what they deliver", "Requisitos de diseño priorizados por lo que entregan"),
            checklist: &[w(
                "Each need is related to the design requirements",
                "Cada necesidad está relacionada con los requisitos de diseño",
            )],
            tools: &["house-of-quality"],
            analyses: &[],
        },
        PhaseDef {
            id: "deploy",
            name: w("Deploy", "Desplegar"),
            tollgate: w("Targets for the requirements that matter most", "Objetivos para los requisitos que más importan"),
            checklist: &[w("The top requirements have targets and owners", "Los requisitos principales tienen objetivos y responsables")],
            tools: &["ctq-tree", "action-plan"],
            analyses: &[],
        },
    ],
};

static JUST_DO_IT: Roadmap = Roadmap {
    id: "just-do-it",
    name: w("Just do it", "Solo hazlo"),
    purpose: w(
        "Fix something whose cause and cure are already clear: plan the fix, do it and check it worked.",
        "Corregir algo cuya causa y solución ya están claras: planear la corrección, hacerla y comprobar que funcionó.",
    ),
    phases: &[
        PhaseDef {
            id: "plan",
            name: w("Plan", "Planear"),
            tollgate: w("The fix, its owner and its date", "La corrección, su responsable y su fecha"),
            checklist: &[w("The cause and the fix are clear to everyone", "La causa y la corrección están claras para todos")],
            tools: &["action-plan"],
            analyses: &[],
        },
        PhaseDef {
            id: "do",
            name: w("Do and check", "Hacer y comprobar"),
            tollgate: w("The fix done and shown to work", "La corrección hecha y comprobada"),
            checklist: &[w("The result was checked after the fix", "El resultado se comprobó después de la corrección")],
            tools: &["lessons"],
            analyses: &[],
        },
    ],
};

static ROADMAPS: [&Roadmap; 10] = [&DMAIC, &DMADV, &CDOV, &DOMINANT_CAUSE, &EIGHT_D, &A3, &PDCA, &KAIZEN, &QFD, &JUST_DO_IT];

/// Every roadmap, in the order the New project dialog lists them.
pub fn roadmaps() -> &'static [&'static Roadmap] {
    &ROADMAPS
}

/// A roadmap by its id.
pub fn roadmap(id: &str) -> Option<&'static Roadmap> {
    ROADMAPS.iter().copied().find(|map| map.id == id)
}
