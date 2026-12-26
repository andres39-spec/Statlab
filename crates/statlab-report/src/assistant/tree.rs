//! The Assistant's questions as data: each area's questions with their answers and what each answer
//! means, and the analyses they lead to, in both languages. Written for someone who has never
//! studied statistics, by the plain words' rules (`views::plain::check`), which this module's tests
//! hold every text to.
#![allow(non_upper_case_globals)]

use super::{Answer, Area, Field, Holds, Kind, Leaf, Next, Question};
use crate::i18n::Localized;
use Holds::{Groups, Numbers};
use Next::{Ask, Do};

const fn say(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

const fn answer(label: Localized, meaning: Localized, next: Next) -> Answer {
    Answer { label, meaning, next }
}

const NOT_SURE: Localized = say("I'm not sure", "No estoy seguro");

// ---- What is wrong with a choice --------------------------------------------------------------

pub const troubleColumn: Localized = say("Choose a column.", "Elige una columna.");
pub const troubleColumns: Localized = say("Choose at least {count} columns here.", "Elige al menos {count} columnas aquí.");
pub const troubleNoCause: Localized = say(
    "Choose at least one column that might drive it, here or among the groups.",
    "Elige al menos una columna que podría moverlo, aquí o entre los grupos.",
);
pub const troubleText: Localized = say(
    "{column} holds text, and this needs numbers. Choose another column, or turn it into numbers with Data › Change data type.",
    "{column} tiene texto y aquí hacen falta números. Elige otra columna, o conviértela en números con Datos › Cambiar tipo de datos.",
);
pub const troubleDates: Localized = say(
    "{column} holds dates, which cannot go here. Choose another column.",
    "{column} tiene fechas, que no van aquí. Elige otra columna.",
);
pub const troubleFew: Localized = say(
    "{column} has only {count} filled cell. An analysis needs at least 2, and more to mean anything.",
    "{column} tiene solo {count} celda con dato. Un análisis pide al menos 2, y más para decir algo.",
);
pub const troubleTwice: Localized = say(
    "{column} is already chosen in another place. Choose a different column.",
    "{column} ya está elegida en otro lugar. Elige una columna distinta.",
);
pub const troubleOneGroup: Localized = say(
    "Every filled cell of {column} says the same, so there is nothing to compare. Choose another column.",
    "Todas las celdas con dato de {column} dicen lo mismo, así que no hay nada que comparar. Elige otra columna.",
);
pub const troubleNumber: Localized = say("Type a number.", "Escribe un número.");
pub const troubleSize: Localized = say(
    "Type how many, a whole number of 1 or more, or choose the column that says it.",
    "Escribe cuántos, un número entero de 1 o más, o elige la columna que lo dice.",
);
pub const troubleLimits: Localized =
    say("The lower limit must be below the upper one.", "El límite inferior debe quedar por debajo del superior.");
pub const troubleNoLimit: Localized = say("Type at least one of the two limits.", "Escribe al menos uno de los dos límites.");
pub const troubleDifference: Localized = say("Type a number above 0, or leave it empty.", "Escribe un número mayor que 0, o déjalo vacío.");

// ---- Fields several analyses share ------------------------------------------------------------

const fn field(key: &'static str, label: Localized, hint: Localized, kind: Kind) -> Field {
    Field { key, label, hint, kind }
}

const IN_ORDER: Field = field(
    "inOrder",
    say("The rows are in the order the values were taken", "Las filas están en el orden en que se tomaron los valores"),
    say(
        "Tick it if the first row came first and the last came last. The report card then checks that nothing drifted on the way.",
        "Márcala si la primera fila fue la primera y la última, la última. La boleta revisa entonces que nada se haya movido en el camino.",
    ),
    Kind::Tick(false),
);

const MADE_IN_ORDER: Field = field(
    "inOrder",
    say("The rows are in the order the parts were made", "Las filas están en el orden en que se hicieron las piezas"),
    say(
        "Leave it ticked if the first row was made first. The report card then checks that the process held steady.",
        "Déjala marcada si la primera fila se hizo primero. La boleta revisa entonces que el proceso se haya mantenido estable.",
    ),
    Kind::Tick(true),
);

const DIFFERENCE: Field = field(
    "difference",
    say("The smallest difference that would matter to you", "La diferencia más chica que te importaría"),
    say(
        "In the units of your data. Ask yourself: how far apart would they have to be for me to change something? The report card says whether you have enough data to notice it. Leave it empty if you can't say.",
        "En las unidades de tus datos. Pregúntate: ¿qué tan separados tendrían que estar para que yo cambiara algo? La boleta dice si tienes datos suficientes para notarla. Déjala vacía si no sabes.",
    ),
    Kind::MaybeNumber,
);

const DIFFERENCE_SHARE: Field = field(
    "difference",
    say("The smallest difference that would matter to you", "La diferencia más chica que te importaría"),
    say(
        "As a share: 0.05 is 5 more in every 100. The report card says whether you checked enough items to notice it. Leave it empty if you can't say.",
        "Como proporción: 0.05 son 5 más de cada 100. La boleta dice si revisaste artículos suficientes para notarla. Déjala vacía si no sabes.",
    ),
    Kind::MaybeNumber,
);

const WHICH_WAY_TARGET: Field = field(
    "alternative",
    say("What would count as news", "Qué contaría como noticia"),
    say(
        "Choose one side only if the other side would change nothing you do. Decide it before you look at the data.",
        "Elige un solo lado únicamente si el otro lado no cambiaría nada de lo que haces. Decídelo antes de ver los datos.",
    ),
    Kind::Choice(&[
        ("not-equal", say("It is off the target, either way", "Está fuera del objetivo, hacia cualquier lado")),
        ("greater", say("It is above the target", "Está por arriba del objetivo")),
        ("less", say("It is below the target", "Está por debajo del objetivo")),
    ]),
);

const WHICH_WAY_TWO: Field = field(
    "alternative",
    say("What would count as news", "Qué contaría como noticia"),
    say(
        "Choose one side only if the other side would change nothing you do. Decide it before you look at the data.",
        "Elige un solo lado únicamente si el otro lado no cambiaría nada de lo que haces. Decídelo antes de ver los datos.",
    ),
    Kind::Choice(&[
        ("not-equal", say("The two differ, either way", "Los dos difieren, hacia cualquier lado")),
        ("greater", say("The first is larger", "El primero es mayor")),
        ("less", say("The first is smaller", "El primero es menor")),
    ]),
);

const FIRST: Field = field(
    "first",
    say("The first group's column", "La columna del primer grupo"),
    say("Its values, one a row.", "Sus valores, uno por fila."),
    Kind::Column(Numbers),
);
const SECOND: Field = field(
    "second",
    say("The second group's column", "La columna del segundo grupo"),
    say("Its values, one a row.", "Sus valores, uno por fila."),
    Kind::Column(Numbers),
);
const VALUES: Field = field(
    "columns",
    say("The column of values", "La columna de los valores"),
    say("One value a row.", "Un valor por fila."),
    Kind::One(Numbers),
);
const GROUP_COLUMNS: Field = field(
    "columns",
    say("The groups' columns", "Las columnas de los grupos"),
    say("One column for each group, its values one a row.", "Una columna por grupo, con sus valores uno por fila."),
    Kind::Columns(Numbers, 2),
);
const STACKED_VALUES: Field = field(
    "columns",
    say("The column of values", "La columna de los valores"),
    say("Every group's values, one a row.", "Los valores de todos los grupos, uno por fila."),
    Kind::One(Numbers),
);
const FACTOR: Field = field(
    "factor",
    say("The column that names the group", "La columna que nombra el grupo"),
    say(
        "Beside each value, the group it came from: a line, a supplier, a shift.",
        "Junto a cada valor, el grupo del que salió: una línea, un proveedor, un turno.",
    ),
    Kind::Column(Groups),
);
const LOWER_LIMIT: Field = field(
    "lsl",
    say("The lowest value allowed", "El valor más bajo permitido"),
    say("From the drawing or the customer. Leave it empty if there is none.", "Del plano o del cliente. Déjalo vacío si no hay."),
    Kind::MaybeNumber,
);
const UPPER_LIMIT: Field = field(
    "usl",
    say("The highest value allowed", "El valor más alto permitido"),
    say("From the drawing or the customer. Leave it empty if there is none.", "Del plano o del cliente. Déjalo vacío si no hay."),
    Kind::MaybeNumber,
);
const PART: Field = field(
    "part",
    say("The column that names the part", "La columna que nombra la pieza"),
    say("The number or name of the part each reading was taken on.", "El número o nombre de la pieza en que se tomó cada lectura."),
    Kind::Column(Groups),
);
const OPERATOR: Field = field(
    "operator",
    say("The column that names who measured", "La columna que nombra a quién midió"),
    say("The person who took each reading.", "La persona que tomó cada lectura."),
    Kind::Column(Groups),
);
const READING: Field = field(
    "column",
    say("The column of readings", "La columna de las lecturas"),
    say("What the gauge said, one reading a row.", "Lo que dijo el instrumento, una lectura por fila."),
    Kind::Column(Numbers),
);
const GAGE_LOWER: Field = field(
    "lower",
    say("The lowest value allowed", "El valor más bajo permitido"),
    say(
        "From the drawing. With the limits, the study says how much of the room between them the gauge itself uses up. Leave it empty if you don't know it.",
        "Del plano. Con los límites, el estudio dice cuánto del espacio entre ellos se gasta el instrumento mismo. Déjalo vacío si no lo sabes.",
    ),
    Kind::MaybeNumber,
);
const GAGE_UPPER: Field = field(
    "upper",
    say("The highest value allowed", "El valor más alto permitido"),
    say("From the drawing. Leave it empty if you don't know it.", "Del plano. Déjalo vacío si no lo sabes."),
    Kind::MaybeNumber,
);
const BAD_ITEMS: Field = field(
    "columns",
    say("The column of bad items", "La columna de artículos malos"),
    say("How many failed in each batch or sample, in time order.", "Cuántos fallaron en cada lote o muestra, en orden de tiempo."),
    Kind::One(Numbers),
);
const FLAWS: Field = field(
    "columns",
    say("The column of flaws", "La columna de fallas"),
    say("How many flaws were counted in each sample, in time order.", "Cuántas fallas se contaron en cada muestra, en orden de tiempo."),
    Kind::One(Numbers),
);
const ITEMS_CHECKED: Field = field(
    "subgroup",
    say("How many items were checked each time", "Cuántos artículos se revisaron cada vez"),
    say(
        "The column that says it, or one number if it was always the same.",
        "La columna que lo dice, o un número si siempre fueron los mismos.",
    ),
    Kind::Size("100"),
);
const UNITS_CHECKED: Field = field(
    "subgroup",
    say("How much was inspected each time", "Cuánto se inspeccionó cada vez"),
    say(
        "Units, metres or whatever the flaws were counted over: the column that says it, or one number if it was always the same.",
        "Unidades, metros o lo que sea sobre lo que se contaron las fallas: la columna que lo dice, o un número si siempre fue lo mismo.",
    ),
    Kind::Size("10"),
);
const GROUP_SIZE: Field = field(
    "subgroup",
    say("How many parts in each small group", "Cuántas piezas en cada grupo pequeño"),
    say(
        "The parts taken together each time, such as 5 every hour, one after another in the column; or the column that names each value's group.",
        "Las piezas que se toman juntas cada vez, como 5 cada hora, una tras otra en la columna; o la columna que nombra el grupo de cada valor.",
    ),
    Kind::Size("5"),
);
const RESPONSE: Field = field(
    "response",
    say("What you want to explain", "Lo que quieres explicar"),
    say("The column of results: strength, time, cost.", "La columna de los resultados: resistencia, tiempo, costo."),
    Kind::Column(Numbers),
);
const CAUSES: Field = field(
    "continuous",
    say("What might drive it, in numbers", "Lo que podría moverlo, en números"),
    say(
        "Temperatures, speeds, ages: columns of numbers. Leave it empty if there are none.",
        "Temperaturas, velocidades, edades: columnas de números. Déjalo vacío si no hay.",
    ),
    Kind::Columns(Numbers, 0),
);
const CAUSE_GROUPS: Field = field(
    "categorical",
    say("What might drive it, by group", "Lo que podría moverlo, por grupo"),
    say(
        "Machines, suppliers, shifts: columns of names. Leave it empty if there are none.",
        "Máquinas, proveedores, turnos: columnas de nombres. Déjalo vacío si no hay.",
    ),
    Kind::Columns(Groups, 0),
);
const DOE_FACTORS: Field = field(
    "factors",
    say("The settings you changed", "Los ajustes que cambiaste"),
    say("One column for each setting, as it was run.", "Una columna por ajuste, como se corrió."),
    Kind::Columns(Numbers, 2),
);
const DOE_RESPONSE: Field = field(
    "response",
    say("The result you measured", "El resultado que mediste"),
    say("One value for each run, beside its settings.", "Un valor por corrida, junto a sus ajustes."),
    Kind::Column(Numbers),
);

// ---- Measurement ------------------------------------------------------------------------------

const MSA_QUESTIONS: &[Question] = &[
    Question {
        id: "gives",
        text: say("What does your measurement give you?", "¿Qué te da tu medición?"),
        hint: None,
        answers: &[
            answer(
                say("A number", "Un número"),
                say(
                    "A gauge, a scale or a test machine: 25.013 mm, 4.2 kg.",
                    "Un calibrador, una báscula o una máquina de ensayo: 25.013 mm, 4.2 kg.",
                ),
                Ask("about"),
            ),
            answer(
                say("A judgment", "Un juicio"),
                say(
                    "People look and decide: pass or fail, or a grade such as A, B or C.",
                    "Las personas miran y deciden: pasa o no pasa, o un grado como A, B o C.",
                ),
                Do("agreement"),
            ),
        ],
    },
    Question {
        id: "about",
        text: say("What do you want to know about the gauge?", "¿Qué quieres saber del instrumento?"),
        hint: Some(say(
            "If you are not sure, start with the first one: it is the study most customers ask for, and it finds the most common trouble.",
            "Si no estás seguro, empieza por la primera: es el estudio que piden casi todos los clientes y encuentra el problema más común.",
        )),
        answers: &[
            answer(
                say("Would we get the same answer again?", "¿Obtendríamos la misma respuesta otra vez?"),
                say(
                    "Two or three people measure the same parts more than once, to see how much of the spread is the measuring and not the parts.",
                    "Dos o tres personas miden las mismas piezas más de una vez, para ver cuánto de la dispersión es la medición y no las piezas.",
                ),
                Ask("again"),
            ),
            answer(
                say("Does it read one known part right?", "¿Lee bien una pieza conocida?"),
                say(
                    "One person measures one reference part, whose true size is known, many times in a row. A quick first check of a new gauge.",
                    "Una persona mide muchas veces seguidas una pieza de referencia, cuyo tamaño verdadero se conoce. Una primera revisión rápida de un instrumento nuevo.",
                ),
                Do("type-1"),
            ),
            answer(
                say("Does it read right for small and large parts alike?", "¿Lee igual de bien piezas chicas y grandes?"),
                say(
                    "Several reference parts across the sizes you measure, each read about ten times.",
                    "Varias piezas de referencia a lo largo de los tamaños que mides, cada una leída unas diez veces.",
                ),
                Do("linearity"),
            ),
            answer(
                NOT_SURE,
                say("Start with whether you would get the same answer again.", "Empieza por si obtendrían la misma respuesta otra vez."),
                Ask("again"),
            ),
        ],
    },
    Question {
        id: "again",
        text: say("Can the same part be measured again?", "¿Se puede medir otra vez la misma pieza?"),
        hint: Some(say(
            "Think of what the part looks like afterwards. If it comes back unharmed, it can. If the test breaks, tears, burns or uses it up, it cannot.",
            "Piensa en cómo queda la pieza después. Si queda intacta, se puede. Si la prueba la rompe, la rasga, la quema o la gasta, no se puede.",
        )),
        answers: &[
            answer(
                say("Yes, it is unharmed", "Sí, queda intacta"),
                say("Everyone measures the very same parts.", "Todos miden exactamente las mismas piezas."),
                Ask("ready"),
            ),
            answer(
                say("No, measuring it destroys it", "No, medirla la destruye"),
                say(
                    "Each person gets pieces of their own, made as alike as possible, such as pieces cut from one bar.",
                    "Cada persona recibe sus propias piezas, hechas lo más iguales posible, como trozos de una misma barra.",
                ),
                Do("nested"),
            ),
        ],
    },
    Question {
        id: "ready",
        text: say("Do you have the readings already?", "¿Ya tienes las lecturas?"),
        hint: None,
        answers: &[
            answer(
                say("Yes, in the worksheet", "Sí, en la hoja"),
                say(
                    "One row for each reading, with the part, the person and what the gauge said.",
                    "Una fila por lectura, con la pieza, la persona y lo que dijo el instrumento.",
                ),
                Do("crossed"),
            ),
            answer(
                say("Not yet", "Todavía no"),
                say(
                    "StatLab writes the sheet to fill in: who measures which part and when, in a shuffled order.",
                    "StatLab escribe la hoja por llenar: quién mide qué pieza y cuándo, en un orden revuelto.",
                ),
                Do("worksheet"),
            ),
        ],
    },
];

const MSA_LEAVES: &[Leaf] = &[
    Leaf {
        id: "crossed",
        command: "stat.quality.gage.crossed",
        why: say(
            "It splits the spread of the readings into what the parts differ by, what the gauge adds and what the people add, so you see whether the measuring is good enough to trust.",
            "Separa la dispersión de las lecturas en lo que difieren las piezas, lo que agrega el instrumento y lo que agregan las personas, así ves si la medición es lo bastante buena para confiar en ella.",
        ),
        preset: "{}",
        fields: &[PART, OPERATOR, READING, GAGE_LOWER, GAGE_UPPER],
    },
    Leaf {
        id: "nested",
        command: "stat.quality.gage.nested",
        why: say(
            "It is the version of the study for tests that use up the part: each person's pieces are their own, and pieces made alike stand in for measuring one part twice.",
            "Es la versión del estudio para pruebas que gastan la pieza: cada persona tiene las suyas, y piezas hechas iguales hacen las veces de medir una dos veces.",
        ),
        preset: "{}",
        fields: &[PART, OPERATOR, READING, GAGE_LOWER, GAGE_UPPER],
    },
    Leaf {
        id: "worksheet",
        command: "stat.quality.gage.worksheet",
        why: say(
            "It writes the run sheet into new columns, so the study is balanced and the order is shuffled before anyone measures. Come back here when the readings are in.",
            "Escribe la hoja de corridas en columnas nuevas, así el estudio queda parejo y el orden revuelto antes de que alguien mida. Regresa aquí cuando estén las lecturas.",
        ),
        preset: "{}",
        fields: &[],
    },
    Leaf {
        id: "type-1",
        command: "stat.quality.gage.type-1",
        why: say(
            "It compares many readings of one known part with its true size: how far off they are on average, and how much they scatter against the room the drawing allows.",
            "Compara muchas lecturas de una pieza conocida con su tamaño verdadero: qué tan lejos quedan en promedio y cuánto se dispersan frente al espacio que da el plano.",
        ),
        preset: "{}",
        fields: &[
            READING,
            field(
                "reference",
                say("The part's true size", "El tamaño verdadero de la pieza"),
                say("From its certificate.", "De su certificado."),
                Kind::Number,
            ),
            field(
                "tolerance",
                say("The room the drawing allows", "El espacio que da el plano"),
                say(
                    "The highest value allowed less the lowest one: for 24.95 to 25.05 it is 0.1.",
                    "El valor más alto permitido menos el más bajo: de 24.95 a 25.05 es 0.1.",
                ),
                Kind::Number,
            ),
            field(
                "resolution",
                say("The smallest step the gauge shows", "El paso más chico que muestra el instrumento"),
                say("Such as 0.001. Leave it empty if you don't know it.", "Como 0.001. Déjalo vacío si no lo sabes."),
                Kind::MaybeNumber,
            ),
        ],
    },
    Leaf {
        id: "linearity",
        command: "stat.quality.gage.linearity-bias",
        why: say(
            "It checks the gauge against several known sizes and says whether it reads true at all of them, or drifts off as the parts get larger.",
            "Revisa el instrumento contra varios tamaños conocidos y dice si lee bien en todos, o si se desvía conforme crecen las piezas.",
        ),
        preset: "{}",
        fields: &[
            field(
                "reference",
                say("The column of true sizes", "La columna de los tamaños verdaderos"),
                say(
                    "Beside each reading, the certified size of the part it was taken on.",
                    "Junto a cada lectura, el tamaño certificado de la pieza en que se tomó.",
                ),
                Kind::Column(Numbers),
            ),
            READING,
        ],
    },
    Leaf {
        id: "agreement",
        command: "stat.quality.attribute-agreement",
        why: say(
            "It counts how often each person agrees with themself, with the others and with the right answer, if you know it.",
            "Cuenta qué tan seguido cada persona coincide consigo misma, con las demás y con la respuesta correcta, si la conoces.",
        ),
        preset: "{}",
        fields: &[
            field(
                "rating",
                say("The column of judgments", "La columna de los juicios"),
                say("What was said each time: pass, fail, a grade.", "Lo que se dijo cada vez: pasa, no pasa, un grado."),
                Kind::Column(Groups),
            ),
            field(
                "sample",
                say("The column that names the item", "La columna que nombra el artículo"),
                say("Which item was judged.", "Qué artículo se juzgó."),
                Kind::Column(Groups),
            ),
            field(
                "appraiser",
                say("The column that names who judged", "La columna que nombra a quién juzgó"),
                say("The person behind each judgment.", "La persona detrás de cada juicio."),
                Kind::Column(Groups),
            ),
            field(
                "standard",
                say("The column with the right answer", "La columna con la respuesta correcta"),
                say("From an expert or a lab, if you have it.", "De un experto o un laboratorio, si la tienes."),
                Kind::Optional(Groups),
            ),
        ],
    },
];

// ---- Capability -------------------------------------------------------------------------------

const CAPABILITY_QUESTIONS: &[Question] = &[
    Question {
        id: "recorded",
        text: say("What did you record?", "¿Qué registraste?"),
        hint: Some(say(
            "Look at one row of your data. If it is a size, a weight or a time, it is a measurement. If it is a whole number of things that went wrong, it is a count.",
            "Mira una fila de tus datos. Si es un tamaño, un peso o un tiempo, es una medida. Si es un número entero de cosas que salieron mal, es un conteo.",
        )),
        answers: &[
            answer(
                say("A measurement of each part", "Una medida de cada pieza"),
                say(
                    "Such as 25.013 mm. It says the most, so use it when you can.",
                    "Como 25.013 mm. Es lo que más dice, así que úsala cuando puedas.",
                ),
                Ask("taken"),
            ),
            answer(
                say("How many items were bad", "Cuántos artículos salieron malos"),
                say("Each item passes or fails: 3 bad out of 200.", "Cada artículo pasa o no pasa: 3 malos de 200."),
                Do("bad-items"),
            ),
            answer(
                say("How many flaws there were", "Cuántas fallas hubo"),
                say("One item can have several: 5 scratches on 10 panels.", "Un artículo puede tener varias: 5 rayones en 10 paneles."),
                Do("flaws"),
            ),
        ],
    },
    Question {
        id: "taken",
        text: say("How were the parts taken?", "¿Cómo se tomaron las piezas?"),
        hint: None,
        answers: &[
            answer(
                say("In small groups", "En grupos pequeños"),
                say(
                    "Several parts made one after another each time, such as 5 every hour. It is the best way, since it shows the spread at one moment and the drift between them.",
                    "Varias piezas hechas una tras otra cada vez, como 5 cada hora. Es la mejor forma, porque muestra la dispersión en un momento y el cambio entre ellos.",
                ),
                Ask("shape-groups"),
            ),
            answer(
                say("One at a time", "Una a la vez"),
                say("One part now and then, or every part in a row.", "Una pieza de vez en cuando, o todas seguidas."),
                Ask("shape-single"),
            ),
            answer(
                NOT_SURE,
                say(
                    "Treat them as one at a time: it is right as long as the rows are in the order made.",
                    "Trátalas como una a la vez: es correcto mientras las filas estén en el orden en que se hicieron.",
                ),
                Ask("shape-single"),
            ),
        ],
    },
    Question {
        id: "shape-groups",
        text: say("Where do the values pile up?", "¿Dónde se amontonan los valores?"),
        hint: Some(SHAPE_HINT),
        answers: &[
            answer(MIDDLE, MIDDLE_MEANS, Do("groups")),
            answer(ONE_END, ONE_END_MEANS, Do("skewed")),
            answer(NOT_SURE, SHAPE_NOT_SURE, Do("groups")),
        ],
    },
    Question {
        id: "shape-single",
        text: say("Where do the values pile up?", "¿Dónde se amontonan los valores?"),
        hint: Some(SHAPE_HINT),
        answers: &[
            answer(MIDDLE, MIDDLE_MEANS, Do("single")),
            answer(ONE_END, ONE_END_MEANS, Do("skewed")),
            answer(NOT_SURE, SHAPE_NOT_SURE, Do("single")),
        ],
    },
];

const SHAPE_HINT: Localized = say(
    "Graph › Histogram draws the values as bars, taller where there are more of them.",
    "Gráfica › Histograma dibuja los valores como barras, más altas donde hay más.",
);
const MIDDLE: Localized = say("In the middle", "En el centro");
const MIDDLE_MEANS: Localized = say(
    "Most are near the average, and fewer and fewer to both sides. Most sizes and weights do this.",
    "La mayoría cerca del promedio, y cada vez menos hacia los dos lados. Así son casi todos los tamaños y pesos.",
);
const ONE_END: Localized = say("At one end, with a long tail", "En un extremo, con una cola larga");
const ONE_END_MEANS: Localized = say(
    "Many small ones and a few large ones, as with times, flatness or runout, which cannot go below 0.",
    "Muchos chicos y unos cuantos grandes, como en tiempos, planitud o cabeceo, que no pueden bajar de 0.",
);
const SHAPE_NOT_SURE: Localized = say(
    "Choose this one: the report card checks the shape and tells you if the other study fits better.",
    "Elige esta: la boleta revisa la forma y te dice si el otro estudio va mejor.",
);

const CAPABILITY_LEAVES: &[Leaf] = &[
    Leaf {
        id: "groups",
        command: "stat.quality.capability.normal",
        why: say(
            "It compares the spread of the process with the room between your limits, both at one moment and over the whole time, and estimates how many parts fall outside.",
            "Compara la dispersión del proceso con el espacio entre tus límites, tanto en un momento como a lo largo de todo el tiempo, y estima cuántas piezas quedan fuera.",
        ),
        preset: "{}",
        fields: &[VALUES, GROUP_SIZE, LOWER_LIMIT, UPPER_LIMIT, TARGET, MADE_IN_ORDER],
    },
    Leaf {
        id: "single",
        command: "stat.quality.capability.normal",
        why: say(
            "It compares the spread of the process with the room between your limits, taking the spread at one moment from each part to the next, and estimates how many parts fall outside.",
            "Compara la dispersión del proceso con el espacio entre tus límites, tomando la dispersión de un momento de cada pieza a la siguiente, y estima cuántas piezas quedan fuera.",
        ),
        preset: r#"{ "subgroup": { "kind": "number", "value": 1 } }"#,
        fields: &[VALUES, LOWER_LIMIT, UPPER_LIMIT, TARGET, MADE_IN_ORDER],
    },
    Leaf {
        id: "skewed",
        command: "stat.quality.capability.nonnormal",
        why: say(
            "It first fits a curve that leans to one side, as your values do, and then counts how much of it falls outside your limits.",
            "Primero ajusta una curva que se inclina hacia un lado, como tus valores, y luego cuenta cuánto de ella queda fuera de tus límites.",
        ),
        preset: "{}",
        fields: &[
            VALUES,
            LOWER_LIMIT,
            UPPER_LIMIT,
            field(
                "distribution",
                say("The curve", "La curva"),
                say(
                    "If you don't know, keep the first one. The report card says whether it fits, and the others are there to try.",
                    "Si no sabes, deja la primera. La boleta dice si se ajusta, y las otras están para probar.",
                ),
                Kind::Choice(&[
                    (
                        "lognormal",
                        say("Lognormal: times, sizes that grow by a share", "Lognormal: tiempos, tamaños que crecen en proporción"),
                    ),
                    ("weibull", say("Weibull: lives, strengths, runout", "Weibull: vidas, resistencias, cabeceo")),
                    ("gamma", say("Gamma: waiting times", "Gamma: tiempos de espera")),
                ]),
            ),
            MADE_IN_ORDER,
        ],
    },
    Leaf {
        id: "bad-items",
        command: "stat.quality.capability.binomial",
        why: say(
            "It works out the share of bad items your process makes, how sure that share is, and whether it held steady from sample to sample.",
            "Calcula la proporción de artículos malos que hace tu proceso, qué tan segura es y si se mantuvo estable de muestra en muestra.",
        ),
        preset: "{}",
        fields: &[BAD_ITEMS, Field { key: "size", ..ITEMS_CHECKED }, MADE_IN_ORDER],
    },
    Leaf {
        id: "flaws",
        command: "stat.quality.capability.poisson",
        why: say(
            "It works out how many flaws your process makes for each unit, how sure that is, and whether it held steady from sample to sample.",
            "Calcula cuántas fallas hace tu proceso por unidad, qué tan seguro es ese número y si se mantuvo estable de muestra en muestra.",
        ),
        preset: "{}",
        fields: &[FLAWS, Field { key: "size", ..UNITS_CHECKED }, MADE_IN_ORDER],
    },
];

const TARGET: Field = field(
    "target",
    say("The value you aim for", "El valor al que apuntas"),
    say(
        "Often the middle of the two limits. Leave it empty if there is none.",
        "Muchas veces el centro de los dos límites. Déjalo vacío si no hay.",
    ),
    Kind::MaybeNumber,
);

// ---- Graphs -----------------------------------------------------------------------------------

const GRAPH_QUESTIONS: &[Question] = &[
    Question {
        id: "see",
        text: say("What do you want to see?", "¿Qué quieres ver?"),
        hint: Some(say(
            "If nothing here fits yet, start with where the values fall: it is the first picture to draw of any column of numbers.",
            "Si nada de esto encaja todavía, empieza por dónde caen los valores: es el primer dibujo de cualquier columna de números.",
        )),
        answers: &[
            answer(
                say("Where the values fall", "Dónde caen los valores"),
                say(
                    "Around what value, how spread out, and whether any stands apart.",
                    "Alrededor de qué valor, qué tan dispersos y si alguno se aparta.",
                ),
                Do("histogram"),
            ),
            answer(
                say("How groups compare", "Cómo se comparan los grupos"),
                say("Machines, suppliers or shifts side by side.", "Máquinas, proveedores o turnos lado a lado."),
                Ask("many"),
            ),
            answer(
                say("What happened over time", "Qué pasó con el tiempo"),
                say(
                    "Values in the order they came: trends, jumps, cycles.",
                    "Valores en el orden en que llegaron: tendencias, saltos, ciclos.",
                ),
                Do("time-series"),
            ),
            answer(
                say("Whether two numbers go together", "Si dos números van juntos"),
                say("One across, the other up, a dot for each row.", "Uno a lo ancho, el otro a lo alto, un punto por fila."),
                Do("scatterplot"),
            ),
            answer(
                say("How several numbers relate, all at once", "Cómo se relacionan varios números, todos a la vez"),
                say("A small picture for each pair of columns.", "Un dibujo pequeño por cada par de columnas."),
                Do("matrix"),
            ),
            answer(
                say("Which problem is the most common", "Qué problema es el más común"),
                say(
                    "Kinds of defect counted and put in order, the largest first.",
                    "Tipos de defecto contados y puestos en orden, el mayor primero.",
                ),
                Do("pareto"),
            ),
        ],
    },
    Question {
        id: "many",
        text: say("How many values does each group have?", "¿Cuántos valores tiene cada grupo?"),
        hint: None,
        answers: &[
            answer(
                say("A handful, up to about 15", "Unos cuantos, hasta unos 15"),
                say(
                    "Draw every value as a dot: a summary of so few would hide more than it shows.",
                    "Dibuja cada valor como un punto: un resumen de tan pocos escondería más de lo que muestra.",
                ),
                Do("individual-value"),
            ),
            answer(
                say("More than that", "Más que eso"),
                say(
                    "A box holds the middle half of the values, with lines out to the rest and dots for those that stand apart.",
                    "Una caja guarda la mitad central de los valores, con líneas hacia el resto y puntos para los que se apartan.",
                ),
                Do("boxplot"),
            ),
            answer(
                NOT_SURE,
                say(
                    "Draw every value; it is never wrong, only crowded when there are many.",
                    "Dibuja cada valor; nunca está mal, solo se amontona cuando son muchos.",
                ),
                Do("individual-value"),
            ),
        ],
    },
];

const NUMBER_COLUMNS: Field = field(
    "columns",
    say("The columns of values", "Las columnas de valores"),
    say("One or more columns of numbers.", "Una o más columnas de números."),
    Kind::Columns(Numbers, 1),
);
const BY_GROUP: Field = field(
    "group",
    say("The column that names the group", "La columna que nombra el grupo"),
    say("Leave it empty if each group has a column of its own.", "Déjala vacía si cada grupo tiene su propia columna."),
    Kind::Optional(Groups),
);

const GRAPH_LEAVES: &[Leaf] = &[
    Leaf {
        id: "histogram",
        command: "graph.histogram",
        why: say(
            "A histogram stacks the values into bars, so you see at a glance where most of them are, how wide they spread and whether they lean to one side.",
            "Un histograma apila los valores en barras, así ves de un vistazo dónde está la mayoría, qué tanto se dispersan y si se inclinan hacia un lado.",
        ),
        preset: "{}",
        fields: &[NUMBER_COLUMNS],
    },
    Leaf {
        id: "individual-value",
        command: "graph.individual-value",
        why: say(
            "It draws every value of every group as a dot, so nothing is hidden and an odd one shows at once.",
            "Dibuja cada valor de cada grupo como un punto, así nada se esconde y uno raro salta a la vista.",
        ),
        preset: r#"{ "showMean": true }"#,
        fields: &[NUMBER_COLUMNS, BY_GROUP],
    },
    Leaf {
        id: "boxplot",
        command: "graph.boxplot",
        why: say(
            "It puts one box a group side by side, so you compare where each sits and how wide it is without reading hundreds of dots.",
            "Pone una caja por grupo lado a lado, así comparas dónde está cada uno y qué tan ancho es sin leer cientos de puntos.",
        ),
        preset: "{}",
        fields: &[NUMBER_COLUMNS, BY_GROUP],
    },
    Leaf {
        id: "time-series",
        command: "graph.time-series",
        why: say(
            "It joins the values in the order of the rows, so a trend, a jump or a repeating pattern shows, which an average would hide.",
            "Une los valores en el orden de las filas, así se ve una tendencia, un salto o un patrón que se repite, que un promedio escondería.",
        ),
        preset: "{}",
        fields: &[NUMBER_COLUMNS],
    },
    Leaf {
        id: "scatterplot",
        command: "graph.scatterplot",
        why: say(
            "Each row is a dot placed by its two numbers. Dots that climb or fall together mean that the two go together, though not which one causes the other.",
            "Cada fila es un punto puesto según sus dos números. Puntos que suben o bajan juntos quieren decir que los dos van juntos, aunque no cuál causa al otro.",
        ),
        preset: "{}",
        fields: &[
            field(
                "x",
                say("Across: what you set or what comes first", "A lo ancho: lo que ajustas o lo que ocurre primero"),
                say("Such as a temperature.", "Como una temperatura."),
                Kind::Column(Numbers),
            ),
            field(
                "ys",
                say("Up: what may follow from it", "A lo alto: lo que puede depender de ello"),
                say("Such as a strength.", "Como una resistencia."),
                Kind::One(Numbers),
            ),
        ],
    },
    Leaf {
        id: "matrix",
        command: "graph.matrix",
        why: say(
            "It draws a dot picture for each pair of columns on one page, a quick way to find which ones are worth a closer look.",
            "Dibuja los puntos de cada par de columnas en una sola página, una forma rápida de ver cuáles merecen una mirada más de cerca.",
        ),
        preset: "{}",
        fields: &[field(
            "columns",
            say("The columns of values", "Las columnas de valores"),
            say("From 2 to 10 columns of numbers.", "De 2 a 10 columnas de números."),
            Kind::Columns(Numbers, 2),
        )],
    },
    Leaf {
        id: "pareto",
        command: "stat.quality.pareto",
        why: say(
            "It counts each kind and puts the largest first. A few kinds usually make up most of the trouble, and those are the ones to work on.",
            "Cuenta cada tipo y pone el mayor primero. Unos cuantos tipos suelen ser casi todo el problema, y esos son los que hay que atacar.",
        ),
        preset: "{}",
        fields: &[
            field(
                "defects",
                say("The column of kinds", "La columna de los tipos"),
                say(
                    "What went wrong each time: scratch, dent, short shot.",
                    "Lo que salió mal cada vez: rayón, abolladura, pieza incompleta.",
                ),
                Kind::Column(Groups),
            ),
            field(
                "frequencies",
                say("The column of counts", "La columna de los conteos"),
                say(
                    "Only if each kind has one row with how many there were; leave it empty if there is one row for each defect.",
                    "Solo si cada tipo tiene una fila con cuántos hubo; déjala vacía si hay una fila por defecto.",
                ),
                Kind::Optional(Numbers),
            ),
        ],
    },
];

// ---- Comparisons ------------------------------------------------------------------------------

const TEST_QUESTIONS: &[Question] = &[
    Question {
        id: "what",
        text: say("What do you want to compare?", "¿Qué quieres comparar?"),
        hint: Some(say(
            "Look at one row. If it holds a measured number, you compare averages or spreads. If it says pass or fail, you compare shares.",
            "Mira una fila. Si tiene un número medido, comparas promedios o dispersiones. Si dice pasa o no pasa, comparas proporciones.",
        )),
        answers: &[
            answer(
                say("An average", "Un promedio"),
                say(
                    "Whether something runs higher or lower: fill weight, strength, time.",
                    "Si algo anda más alto o más bajo: peso de llenado, resistencia, tiempo.",
                ),
                Ask("averages"),
            ),
            answer(
                say("How much it varies", "Cuánto varía"),
                say(
                    "Whether something is more even: one machine steadier than another.",
                    "Si algo es más parejo: una máquina más constante que otra.",
                ),
                Ask("spreads"),
            ),
            answer(
                say("A share of items", "Una proporción de artículos"),
                say("Each item passes or fails: 3 bad out of 200.", "Cada artículo pasa o no pasa: 3 malos de 200."),
                Ask("shares"),
            ),
            answer(
                say("A count of flaws", "Un conteo de fallas"),
                say(
                    "One item can have several: scratches on a panel, stops in a shift.",
                    "Un artículo puede tener varias: rayones en un panel, paros en un turno.",
                ),
                Ask("counts"),
            ),
        ],
    },
    Question {
        id: "averages",
        text: say("What do you compare the average with?", "¿Con qué comparas el promedio?"),
        hint: None,
        answers: &[
            answer(
                say("A target or a known value", "Un objetivo o un valor conocido"),
                say("One group against one number: do the jars average 500 g?", "Un grupo contra un número: ¿los frascos promedian 500 g?"),
                Do("one-average"),
            ),
            answer(
                say("Another group", "Otro grupo"),
                say("Two machines, or before and after a change.", "Dos máquinas, o antes y después de un cambio."),
                Ask("pairs"),
            ),
            answer(
                say("Two or more other groups", "Otros dos grupos o más"),
                say("Three or more suppliers, lines or recipes at once.", "Tres o más proveedores, líneas o recetas a la vez."),
                Ask("averages-laid-out"),
            ),
        ],
    },
    Question {
        id: "pairs",
        text: say("Were the same items measured both times?", "¿Se midieron los mismos artículos las dos veces?"),
        hint: Some(say(
            "Ask whether each row's two numbers belong to one thing: the same part on two gauges, the same person before and after. If you could shuffle one column and lose nothing, they are different items.",
            "Pregúntate si los dos números de cada fila son de una misma cosa: la misma pieza en dos instrumentos, la misma persona antes y después. Si pudieras revolver una columna sin perder nada, son artículos distintos.",
        )),
        answers: &[
            answer(
                say("Yes, the same items", "Sí, los mismos artículos"),
                say("Each row is one item with its two values.", "Cada fila es un artículo con sus dos valores."),
                Do("pairs"),
            ),
            answer(
                say("No, different items", "No, artículos distintos"),
                say("Some parts from one group, other parts from the other.", "Unas piezas de un grupo y otras del otro."),
                Ask("two-laid-out"),
            ),
            answer(
                NOT_SURE,
                say(
                    "Take them as different items. If they were in fact the same ones, this usually asks more of the data before it calls a difference, so it errs on the safe side.",
                    "Tómalos como artículos distintos. Si en realidad eran los mismos, esto suele pedir más a los datos antes de hablar de una diferencia, así que peca de prudente.",
                ),
                Ask("two-laid-out"),
            ),
        ],
    },
    Question {
        id: "two-laid-out",
        text: LAID_OUT,
        hint: None,
        answers: &[
            answer(SIDE_BY_SIDE, SIDE_BY_SIDE_MEANS, Do("two-averages")),
            answer(STACKED, STACKED_MEANS, Do("two-averages-stacked")),
        ],
    },
    Question {
        id: "averages-laid-out",
        text: LAID_OUT,
        hint: None,
        answers: &[
            answer(SIDE_BY_SIDE, SIDE_BY_SIDE_MEANS, Do("several-averages")),
            answer(STACKED, STACKED_MEANS, Do("several-averages-stacked")),
        ],
    },
    Question {
        id: "spreads",
        text: say("What do you compare the spread with?", "¿Con qué comparas la dispersión?"),
        hint: None,
        answers: &[
            answer(
                say("A known value", "Un valor conocido"),
                say(
                    "Whether it varies more or less than it used to, or than was promised.",
                    "Si varía más o menos que antes, o que lo prometido.",
                ),
                Do("one-spread"),
            ),
            answer(
                say("Another group", "Otro grupo"),
                say("Whether one of two is steadier.", "Si uno de los dos es más constante."),
                Do("two-spreads"),
            ),
            answer(
                say("Two or more other groups", "Otros dos grupos o más"),
                say("Three or more at once.", "Tres o más a la vez."),
                Ask("spreads-laid-out"),
            ),
        ],
    },
    Question {
        id: "spreads-laid-out",
        text: LAID_OUT,
        hint: None,
        answers: &[
            answer(SIDE_BY_SIDE, SIDE_BY_SIDE_MEANS, Do("several-spreads")),
            answer(STACKED, STACKED_MEANS, Do("several-spreads-stacked")),
        ],
    },
    Question {
        id: "shares",
        text: say("What do you compare the share with?", "¿Con qué comparas la proporción?"),
        hint: None,
        answers: &[
            answer(
                say("A target or a known share", "Un objetivo o una proporción conocida"),
                say("Whether it is above 2 in 100, say.", "Por ejemplo, si pasa de 2 de cada 100."),
                Do("one-share"),
            ),
            answer(
                say("Another group", "Otro grupo"),
                say(
                    "Bad items on two lines, or before and after a change.",
                    "Artículos malos en dos líneas, o antes y después de un cambio.",
                ),
                Do("two-shares"),
            ),
            answer(
                say("Several groups or kinds", "Varios grupos o tipos"),
                say(
                    "Whether the kind of defect goes with the shift, the machine or the supplier.",
                    "Si el tipo de defecto va con el turno, la máquina o el proveedor.",
                ),
                Do("table"),
            ),
        ],
    },
    Question {
        id: "counts",
        text: say("What do you compare the count with?", "¿Con qué comparas el conteo?"),
        hint: None,
        answers: &[
            answer(
                say("A target or a known rate", "Un objetivo o una tasa conocida"),
                say("Whether there are more than 2 a shift, say.", "Por ejemplo, si hay más de 2 por turno."),
                Do("one-count"),
            ),
            answer(say("Another group", "Otro grupo"), say("Flaws on two lines.", "Fallas en dos líneas."), Do("two-counts")),
        ],
    },
];

const LAID_OUT: Localized = say("How are the values laid out in the worksheet?", "¿Cómo están acomodados los valores en la hoja?");
const SIDE_BY_SIDE: Localized = say("One column for each group", "Una columna por grupo");
const SIDE_BY_SIDE_MEANS: Localized =
    say("Such as a column Line 1 beside a column Line 2.", "Como una columna Línea 1 junto a una columna Línea 2.");
const STACKED: Localized =
    say("All in one column, with another that names the group", "Todos en una columna, con otra que nombra el grupo");
const STACKED_MEANS: Localized = say("Such as a column Weight beside a column Line.", "Como una columna Peso junto a una columna Línea.");

const TEST_LEAVES: &[Leaf] = &[
    Leaf {
        id: "one-average",
        command: "stat.basic.one-t",
        why: say(
            "It says whether your average is further from the target than luck in picking the items could explain, and between which two values the true average likely lies.",
            "Dice si tu promedio queda más lejos del objetivo de lo que explicaría el azar al elegir los artículos, y entre qué dos valores está probablemente el promedio verdadero.",
        ),
        preset: "{}",
        fields: &[
            VALUES,
            field(
                "hypothesized",
                say("The target", "El objetivo"),
                say("The value the average should have.", "El valor que debería tener el promedio."),
                Kind::Number,
            ),
            WHICH_WAY_TARGET,
            DIFFERENCE,
            IN_ORDER,
        ],
    },
    Leaf {
        id: "pairs",
        command: "stat.basic.paired-t",
        why: say(
            "It works on each item's own difference, so how much the items differ from one another drops out and a small change shows sooner.",
            "Trabaja con la diferencia de cada artículo, así lo que difieren los artículos entre sí desaparece y un cambio chico se nota antes.",
        ),
        preset: "{}",
        fields: &[
            Field {
                label: say("The first value's column", "La columna del primer valor"),
                hint: say("Such as before the change.", "Como antes del cambio."),
                ..FIRST
            },
            Field {
                label: say("The second value's column", "La columna del segundo valor"),
                hint: say("Such as after it, in the same rows.", "Como después de él, en las mismas filas."),
                ..SECOND
            },
            WHICH_WAY_TWO,
            DIFFERENCE,
            IN_ORDER,
        ],
    },
    Leaf {
        id: "two-averages",
        command: "stat.basic.two-t",
        why: say(
            "It says whether the two averages are further apart than luck could explain, and how far apart they likely are. It does not need the two groups to vary alike.",
            "Dice si los dos promedios están más separados de lo que explicaría el azar, y qué tan separados están probablemente. No necesita que los dos grupos varíen igual.",
        ),
        preset: "{}",
        fields: &[FIRST, SECOND, WHICH_WAY_TWO, DIFFERENCE, IN_ORDER],
    },
    Leaf {
        id: "two-averages-stacked",
        command: "stat.basic.two-t",
        why: say(
            "It says whether the two averages are further apart than luck could explain, and how far apart they likely are. It does not need the two groups to vary alike.",
            "Dice si los dos promedios están más separados de lo que explicaría el azar, y qué tan separados están probablemente. No necesita que los dos grupos varíen igual.",
        ),
        preset: "{}",
        fields: &[
            Field { key: "samples", kind: Kind::Column(Numbers), ..STACKED_VALUES },
            Field {
                key: "groups",
                hint: say(
                    "It must name exactly two groups; the first in order counts as the first.",
                    "Debe nombrar exactamente dos grupos; el primero en orden cuenta como el primero.",
                ),
                ..FACTOR
            },
            WHICH_WAY_TWO,
            DIFFERENCE,
            IN_ORDER,
        ],
    },
    Leaf {
        id: "several-averages",
        command: "stat.anova.one-way",
        why: SEVERAL_AVERAGES,
        preset: r#"{ "equalVariances": false, "comparisons": ["games-howell"] }"#,
        fields: &[GROUP_COLUMNS, DIFFERENCE, IN_ORDER],
    },
    Leaf {
        id: "several-averages-stacked",
        command: "stat.anova.one-way",
        why: SEVERAL_AVERAGES,
        preset: r#"{ "equalVariances": false, "comparisons": ["games-howell"] }"#,
        fields: &[STACKED_VALUES, FACTOR, DIFFERENCE, IN_ORDER],
    },
    Leaf {
        id: "one-spread",
        command: "stat.basic.one-variance",
        why: say(
            "It says whether your values vary more, or less, than the known spread by more than luck could explain.",
            "Dice si tus valores varían más, o menos, que la dispersión conocida por más de lo que explicaría el azar.",
        ),
        preset: "{}",
        fields: &[
            VALUES,
            field(
                "hypothesized",
                say("The known spread", "La dispersión conocida"),
                say(
                    "As a standard deviation, the typical distance of the values from their average.",
                    "Como desviación estándar, la distancia típica de los valores a su promedio.",
                ),
                Kind::Number,
            ),
            WHICH_WAY_TARGET,
            IN_ORDER,
        ],
    },
    Leaf {
        id: "two-spreads",
        command: "stat.basic.two-variances",
        why: say(
            "It says whether one of the two varies more than the other by more than luck could explain, whatever their averages are.",
            "Dice si uno de los dos varía más que el otro por más de lo que explicaría el azar, sean cuales sean sus promedios.",
        ),
        preset: "{}",
        fields: &[FIRST, SECOND, WHICH_WAY_TWO, IN_ORDER],
    },
    Leaf {
        id: "several-spreads",
        command: "stat.anova.equal-variances",
        why: SEVERAL_SPREADS,
        preset: "{}",
        fields: &[GROUP_COLUMNS, IN_ORDER],
    },
    Leaf {
        id: "several-spreads-stacked",
        command: "stat.anova.equal-variances",
        why: SEVERAL_SPREADS,
        preset: "{}",
        fields: &[STACKED_VALUES, FACTOR, IN_ORDER],
    },
    Leaf {
        id: "one-share",
        command: "stat.basic.one-proportion",
        why: say(
            "It says whether your share is further from the target than luck in picking the items could explain, and between which two shares the true one likely lies.",
            "Dice si tu proporción queda más lejos del objetivo de lo que explicaría el azar al elegir los artículos, y entre qué dos proporciones está probablemente la verdadera.",
        ),
        preset: "{}",
        fields: &[
            Field { key: "columns", kind: Kind::One(Groups), ..OUTCOME },
            field(
                "hypothesized",
                say("The target share", "La proporción objetivo"),
                say("From 0 to 1: 0.02 is 2 in every 100.", "De 0 a 1: 0.02 son 2 de cada 100."),
                Kind::Number,
            ),
            WHICH_WAY_TARGET,
            DIFFERENCE_SHARE,
        ],
    },
    Leaf {
        id: "two-shares",
        command: "stat.basic.two-proportions",
        why: say(
            "It says whether the two shares are further apart than luck could explain, and how far apart they likely are.",
            "Dice si las dos proporciones están más separadas de lo que explicaría el azar, y qué tan separadas están probablemente.",
        ),
        preset: "{}",
        fields: &[
            Field { key: "first", label: say("The first group's column", "La columna del primer grupo"), ..OUTCOME },
            Field { key: "second", label: say("The second group's column", "La columna del segundo grupo"), ..OUTCOME },
            WHICH_WAY_TWO,
            DIFFERENCE_SHARE,
        ],
    },
    Leaf {
        id: "table",
        command: "stat.tables.cross-tabulation",
        why: say(
            "It counts every pair of kinds in a table and says whether the two go together more than luck could explain.",
            "Cuenta cada par de tipos en una tabla y dice si los dos van juntos más de lo que explicaría el azar.",
        ),
        preset: "{}",
        fields: &[
            field(
                "rowVariable",
                say("What happened", "Lo que pasó"),
                say("The column of kinds or outcomes, one item a row.", "La columna de tipos o resultados, un artículo por fila."),
                Kind::Column(Groups),
            ),
            field(
                "columnVariable",
                say("Where it happened", "Dónde pasó"),
                say(
                    "The column that names the group: shift, machine, supplier.",
                    "La columna que nombra el grupo: turno, máquina, proveedor.",
                ),
                Kind::Column(Groups),
            ),
        ],
    },
    Leaf {
        id: "one-count",
        command: "stat.basic.one-poisson",
        why: say(
            "It says whether your rate of flaws is further from the target than luck could explain, and between which two rates the true one likely lies.",
            "Dice si tu tasa de fallas queda más lejos del objetivo de lo que explicaría el azar, y entre qué dos tasas está probablemente la verdadera.",
        ),
        preset: "{}",
        fields: &[
            Field {
                label: say("The column of counts", "La columna de los conteos"),
                hint: say("How many flaws in each item or shift, one a row.", "Cuántas fallas en cada artículo o turno, uno por fila."),
                ..VALUES
            },
            field(
                "hypothesized",
                say("The target rate", "La tasa objetivo"),
                say("Flaws for each item or shift.", "Fallas por artículo o turno."),
                Kind::Number,
            ),
            WHICH_WAY_TARGET,
        ],
    },
    Leaf {
        id: "two-counts",
        command: "stat.basic.two-poisson",
        why: say(
            "It says whether the two rates of flaws are further apart than luck could explain, and how far apart they likely are.",
            "Dice si las dos tasas de fallas están más separadas de lo que explicaría el azar, y qué tan separadas están probablemente.",
        ),
        preset: "{}",
        fields: &[FIRST, SECOND, WHICH_WAY_TWO],
    },
];

const OUTCOME: Field = field(
    "columns",
    say("The column of outcomes", "La columna de los resultados"),
    say(
        "One item a row with two possible outcomes: 1 and 0, or two words. The last in order counts as the one you count, so 1 for bad and 0 for good, for example.",
        "Un artículo por fila con dos resultados posibles: 1 y 0, o dos palabras. El último en orden es el que se cuenta; por ejemplo, 1 para malo y 0 para bueno.",
    ),
    Kind::Column(Groups),
);

const SEVERAL_AVERAGES: Localized = say(
    "It compares all the averages at once, so that looking at many pairs does not find a gap by luck alone, and then says which groups differ. It does not need the groups to vary alike.",
    "Compara todos los promedios a la vez, así mirar muchos pares no encuentra una diferencia por puro azar, y luego dice qué grupos difieren. No necesita que los grupos varíen igual.",
);
const SEVERAL_SPREADS: Localized = say(
    "It says whether any group varies more than the others by more than luck could explain, whatever their averages are.",
    "Dice si algún grupo varía más que los otros por más de lo que explicaría el azar, sean cuales sean sus promedios.",
);

// ---- Regression -------------------------------------------------------------------------------

const REGRESSION_QUESTIONS: &[Question] = &[
    Question {
        id: "explain",
        text: say("What do you want to explain or predict?", "¿Qué quieres explicar o predecir?"),
        hint: None,
        answers: &[
            answer(
                say("A measured number", "Un número medido"),
                say("Strength, time, cost, energy.", "Resistencia, tiempo, costo, energía."),
                Ask("causes"),
            ),
            answer(
                say("Whether something happens", "Si algo ocurre"),
                say(
                    "Yes or no for each row: a part leaks, a customer returns.",
                    "Sí o no en cada fila: una pieza fuga, un cliente regresa.",
                ),
                Do("chance"),
            ),
            answer(
                say("How many times something happens", "Cuántas veces ocurre algo"),
                say("A count in each row: flaws, stops, calls.", "Un conteo en cada fila: fallas, paros, llamadas."),
                Do("count"),
            ),
        ],
    },
    Question {
        id: "causes",
        text: say("How many things might drive it?", "¿Cuántas cosas podrían moverlo?"),
        hint: Some(say(
            "Count the columns you believe matter, not every column you have. Each one you add needs about ten more rows.",
            "Cuenta las columnas que crees que importan, no todas las que tienes. Cada una que agregues pide unas diez filas más.",
        )),
        answers: &[
            answer(say("One, a number", "Una, un número"), say("Such as temperature alone.", "Como solo la temperatura."), Ask("shape")),
            answer(
                say("Several, and I know which", "Varias, y sé cuáles"),
                say("Numbers, groups or both.", "Números, grupos o ambos."),
                Do("several"),
            ),
            answer(
                say("Many, and I don't know which matter", "Muchas, y no sé cuáles importan"),
                say(
                    "StatLab adds and drops them one by one. Take what it keeps as a hint to confirm with new data, not as proof.",
                    "StatLab las agrega y quita una por una. Toma lo que deje como una pista por confirmar con datos nuevos, no como prueba.",
                ),
                Do("many"),
            ),
        ],
    },
    Question {
        id: "shape",
        text: say("If you plot the two, what do the dots follow?", "Si graficas los dos, ¿qué siguen los puntos?"),
        hint: Some(say(
            "Graph › Scatterplot draws them: put what might drive it across and the result up.",
            "Gráfica › Gráfica de dispersión los dibuja: pon a lo ancho lo que podría moverlo y a lo alto el resultado.",
        )),
        answers: &[
            answer(
                say("A straight line, more or less", "Una línea recta, más o menos"),
                say(
                    "Each step across moves the result by about the same.",
                    "Cada paso a lo ancho mueve el resultado más o menos lo mismo.",
                ),
                Do("line"),
            ),
            answer(
                say("A bend", "Una curva"),
                say("It rises and then levels off, or turns back down.", "Sube y luego se aplana, o vuelve a bajar."),
                Do("curve"),
            ),
            answer(
                NOT_SURE,
                say(
                    "Start with a line: the report card checks for a bend and says so.",
                    "Empieza con una línea: la boleta revisa si hay una curva y te lo dice.",
                ),
                Do("line"),
            ),
        ],
    },
];

const ONE_CAUSE: Field = field(
    "predictor",
    say("What might drive it", "Lo que podría moverlo"),
    say("The column of settings or conditions.", "La columna de los ajustes o condiciones."),
    Kind::Column(Numbers),
);
const PREDICT_ROWS: Field = field(
    "predict",
    say("Also predict the rows whose result is empty", "Predecir también las filas cuyo resultado está vacío"),
    say(
        "Type new settings below your data and leave the result blank: StatLab fills in what to expect.",
        "Escribe ajustes nuevos debajo de tus datos y deja el resultado en blanco: StatLab dice qué esperar.",
    ),
    Kind::Tick(false),
);

const REGRESSION_LEAVES: &[Leaf] = &[
    Leaf {
        id: "line",
        command: "stat.regression.fitted-line",
        why: say(
            "It draws the line that runs closest to the dots, says how much each step moves the result, and how far a new value may land from it.",
            "Dibuja la línea que pasa más cerca de los puntos, dice cuánto mueve el resultado cada paso y qué tan lejos de ella puede caer un valor nuevo.",
        ),
        preset: "{}",
        fields: &[RESPONSE, ONE_CAUSE, IN_ORDER],
    },
    Leaf {
        id: "curve",
        command: "stat.regression.fitted-line",
        why: say(
            "It fits a curve with one bend instead of a line, and says whether the bend is more than luck.",
            "Ajusta una curva con una sola vuelta en lugar de una línea, y dice si la vuelta es más que azar.",
        ),
        preset: r#"{ "model": "quadratic" }"#,
        fields: &[RESPONSE, ONE_CAUSE, IN_ORDER],
    },
    Leaf {
        id: "several",
        command: "stat.regression.fit",
        why: say(
            "It works out what each one adds with the others held still, which looking at them one by one cannot tell.",
            "Calcula lo que aporta cada una con las demás quietas, lo que no se puede saber mirándolas una por una.",
        ),
        preset: "{}",
        fields: &[RESPONSE, CAUSES, CAUSE_GROUPS, PREDICT_ROWS, IN_ORDER],
    },
    Leaf {
        id: "many",
        command: "stat.regression.fit",
        why: say(
            "It starts with none, adds the one that explains most, and keeps adding and dropping until no change helps.",
            "Empieza sin ninguna, agrega la que más explica y sigue agregando y quitando hasta que ningún cambio ayuda.",
        ),
        preset: r#"{ "selection": "stepwise" }"#,
        fields: &[RESPONSE, CAUSES, CAUSE_GROUPS, IN_ORDER],
    },
    Leaf {
        id: "chance",
        command: "stat.regression.binary-logistic",
        why: say(
            "It works out how the chance of the event moves with each setting, and keeps that chance between never and always, which a straight line would not.",
            "Calcula cómo cambia la probabilidad del evento con cada ajuste, y mantiene esa probabilidad entre nunca y siempre, lo que una línea recta no haría.",
        ),
        preset: "{}",
        fields: &[
            Field {
                label: say("Whether it happened", "Si ocurrió"),
                hint: say(
                    "1 and 0, or two words; the last in order is the event.",
                    "1 y 0, o dos palabras; la última en orden es el evento.",
                ),
                kind: Kind::Column(Groups),
                ..RESPONSE
            },
            CAUSES,
            CAUSE_GROUPS,
            IN_ORDER,
        ],
    },
    Leaf {
        id: "count",
        command: "stat.regression.poisson",
        why: say(
            "It works out how the usual count grows or shrinks with each setting, and never expects a count below 0.",
            "Calcula cómo crece o baja el conteo usual con cada ajuste, y nunca espera un conteo menor que 0.",
        ),
        preset: "{}",
        fields: &[
            Field {
                label: say("The column of counts", "La columna de los conteos"),
                hint: say("How many in each row.", "Cuántas en cada fila."),
                ..RESPONSE
            },
            CAUSES,
            CAUSE_GROUPS,
            IN_ORDER,
        ],
    },
];

// ---- Experiments ------------------------------------------------------------------------------

const DOE_QUESTIONS: &[Question] = &[
    Question {
        id: "stage",
        text: say("Have you run the experiment?", "¿Ya corriste el experimento?"),
        hint: Some(say(
            "An experiment here means settings you changed on purpose, following a plan. If you only recorded what happened, use Assistant › Relate one thing to another.",
            "Aquí un experimento son ajustes que cambiaste a propósito, siguiendo un plan. Si solo registraste lo que pasó, usa Asistente › Relacionar una cosa con otra.",
        )),
        answers: &[
            answer(
                say("Not yet, I am planning it", "Todavía no, lo estoy planeando"),
                say(
                    "StatLab writes the list of runs to make, in a shuffled order.",
                    "StatLab escribe la lista de corridas por hacer, en un orden revuelto.",
                ),
                Ask("goal"),
            ),
            answer(
                say("Yes, I have the results", "Sí, ya tengo los resultados"),
                say("One row for each run, with its settings and what came out.", "Una fila por corrida, con sus ajustes y lo que salió."),
                Ask("levels"),
            ),
        ],
    },
    Question {
        id: "goal",
        text: say("What do you need from it?", "¿Qué necesitas de él?"),
        hint: None,
        answers: &[
            answer(
                say("To find the few settings that matter among many", "Encontrar los pocos ajustes que importan entre muchos"),
                say("Six settings or more, with as few runs as possible.", "Seis ajustes o más, con las menos corridas posibles."),
                Do("screen"),
            ),
            answer(
                say("To learn how a few settings act, alone and together", "Saber cómo actúan unos cuantos ajustes, solos y juntos"),
                say("From two to five settings, each tried low and high.", "De dos a cinco ajustes, cada uno probado bajo y alto."),
                Do("factorial"),
            ),
            answer(
                say(
                    "To find the best values of two or three known settings",
                    "Encontrar los mejores valores de dos o tres ajustes conocidos",
                ),
                say(
                    "You already know which ones matter and want the top of the hill.",
                    "Ya sabes cuáles importan y quieres la cima de la colina.",
                ),
                Do("surface"),
            ),
            answer(
                say("To know how many runs I need", "Saber cuántas corridas necesito"),
                say(
                    "From the smallest change worth finding and how much results vary.",
                    "A partir del cambio más chico que vale la pena encontrar y de cuánto varían los resultados.",
                ),
                Do("runs"),
            ),
            answer(
                NOT_SURE,
                say(
                    "Start with a few settings, each low and high: it teaches the most for the runs it takes.",
                    "Empieza con unos cuantos ajustes, cada uno bajo y alto: es lo que más enseña por las corridas que pide.",
                ),
                Do("factorial"),
            ),
        ],
    },
    Question {
        id: "levels",
        text: say("How many values did you try of each setting?", "¿Cuántos valores probaste de cada ajuste?"),
        hint: Some(say(
            "Look down one setting's column and count its different values, leaving out the exact middle.",
            "Recorre la columna de un ajuste y cuenta sus valores distintos, sin contar el centro exacto.",
        )),
        answers: &[
            answer(
                say("Two: a low and a high", "Dos: uno bajo y uno alto"),
                say("Perhaps with some runs at the exact middle.", "Quizá con algunas corridas en el centro exacto."),
                Do("two-levels"),
            ),
            answer(
                say("Three or more, all of them numbers", "Tres o más, todos números"),
                say(
                    "A plan made to find a peak, with values in between or further out.",
                    "Un plan hecho para encontrar una cima, con valores intermedios o más afuera.",
                ),
                Do("surface-results"),
            ),
            answer(
                say("Three or more kinds, by name", "Tres o más clases, por nombre"),
                say(
                    "Materials, suppliers or tools: at least one setting has three or more kinds with no in-between.",
                    "Materiales, proveedores o herramientas: al menos un ajuste tiene tres o más clases sin valores intermedios.",
                ),
                Do("kinds"),
            ),
        ],
    },
];

const DOE_LEAVES: &[Leaf] = &[
    Leaf {
        id: "screen",
        command: "stat.doe.screening.plackett-burman",
        why: say(
            "It tries many settings in few runs, enough to tell the ones that matter from the ones that don't. How settings act together waits for a second, smaller experiment.",
            "Prueba muchos ajustes en pocas corridas, lo suficiente para separar los que importan de los que no. Cómo actúan juntos queda para un segundo experimento más chico.",
        ),
        preset: "{}",
        fields: &[],
    },
    Leaf {
        id: "factorial",
        command: "stat.doe.factorial.create",
        why: say(
            "It tries each setting low and high in every combination, so you learn what each one does and whether its effect depends on another. Add runs at the middle to see a bend.",
            "Prueba cada ajuste bajo y alto en todas las combinaciones, así sabes qué hace cada uno y si su efecto depende de otro. Agrega corridas en el centro para ver una curva.",
        ),
        preset: "{}",
        fields: &[],
    },
    Leaf {
        id: "surface",
        command: "stat.doe.response-surface.create",
        why: say(
            "It adds runs in the middle and further out, so that the result can bend and a best point can be found.",
            "Agrega corridas en el centro y más afuera, para que el resultado pueda curvarse y se pueda encontrar un mejor punto.",
        ),
        preset: "{}",
        fields: &[],
    },
    Leaf {
        id: "runs",
        command: "stat.power.factorial",
        why: say(
            "It says how likely an experiment of a given size is to notice the change you care about, before you spend a single run.",
            "Dice qué tan probable es que un experimento de cierto tamaño note el cambio que te importa, antes de gastar una sola corrida.",
        ),
        preset: "{}",
        fields: &[],
    },
    Leaf {
        id: "two-levels",
        command: "stat.doe.factorial.analyze",
        why: say(
            "It works out how much the result moves when each setting goes from low to high, which settings work together, and which of those moves are more than luck.",
            "Calcula cuánto se mueve el resultado cuando cada ajuste pasa de bajo a alto, qué ajustes trabajan juntos y cuáles de esos cambios son más que azar.",
        ),
        preset: "{}",
        fields: &[
            DOE_RESPONSE,
            Field {
                hint: say(
                    "One column for each setting, as it was run: numbers or words.",
                    "Una columna por ajuste, como se corrió: números o palabras.",
                ),
                kind: Kind::Columns(Groups, 2),
                ..DOE_FACTORS
            },
            Field {
                label: say(
                    "The smallest change in the result that would matter to you",
                    "El cambio más chico en el resultado que te importaría",
                ),
                ..DIFFERENCE
            },
        ],
    },
    Leaf {
        id: "surface-results",
        command: "stat.doe.response-surface.analyze",
        why: say(
            "It fits a surface that can bend over the settings, and says where it peaks or dips and whether that spot rests on runs nearby.",
            "Ajusta una superficie que puede curvarse sobre los ajustes, y dice dónde sube o baja más y si ese punto se apoya en corridas cercanas.",
        ),
        preset: "{}",
        fields: &[DOE_RESPONSE, DOE_FACTORS],
    },
    Leaf {
        id: "kinds",
        command: "stat.anova.glm",
        why: say(
            "It compares every kind of every setting at once, each with the others held even, and says which differences are more than luck.",
            "Compara todas las clases de todos los ajustes a la vez, cada una con las demás parejas, y dice qué diferencias son más que azar.",
        ),
        preset: "{}",
        fields: &[
            DOE_RESPONSE,
            Field {
                hint: say(
                    "One column for each setting, as it was run: names, or numbers taken as names.",
                    "Una columna por ajuste, como se corrió: nombres, o números tomados como nombres.",
                ),
                kind: Kind::Columns(Groups, 1),
                ..DOE_FACTORS
            },
            field(
                "model",
                say("What to look for", "Qué buscar"),
                say(
                    "To see whether one setting's effect depends on another, some combinations must have been run more than once.",
                    "Para ver si el efecto de un ajuste depende de otro, algunas combinaciones deben haberse corrido más de una vez.",
                ),
                Kind::Choice(&[
                    ("main", say("What each setting does", "Qué hace cada ajuste")),
                    ("twoWay", say("Also whether settings depend on each other", "También si los ajustes dependen entre sí")),
                ]),
            ),
        ],
    },
];

// ---- Control charts ---------------------------------------------------------------------------

const CHART_QUESTIONS: &[Question] = &[
    Question {
        id: "recorded",
        text: say("What do you record as the process runs?", "¿Qué registras mientras corre el proceso?"),
        hint: Some(say(
            "If you can measure it, measure it: a few measurements say as much as hundreds of pass or fail marks.",
            "Si lo puedes medir, mídelo: unas cuantas medidas dicen tanto como cientos de marcas de pasa o no pasa.",
        )),
        answers: &[
            answer(
                say("A measurement", "Una medida"),
                say("A size, a weight, a temperature, a time.", "Un tamaño, un peso, una temperatura, un tiempo."),
                Ask("taken"),
            ),
            answer(
                say("How many items were bad", "Cuántos artículos salieron malos"),
                say("Each item passes or fails: 3 bad out of 200.", "Cada artículo pasa o no pasa: 3 malos de 200."),
                Ask("bad-items"),
            ),
            answer(
                say("How many flaws there were", "Cuántas fallas hubo"),
                say("One item can have several: scratches, bubbles, stops.", "Un artículo puede tener varias: rayones, burbujas, paros."),
                Ask("flaws"),
            ),
            answer(
                say("Something rare", "Algo poco frecuente"),
                say(
                    "It happens so seldom that most samples would read 0. You count the good items between one and the next instead.",
                    "Ocurre tan rara vez que casi todas las muestras darían 0. En su lugar cuentas los artículos buenos entre uno y el siguiente.",
                ),
                Do("rare"),
            ),
        ],
    },
    Question {
        id: "taken",
        text: say("How many do you measure each time?", "¿Cuántas mides cada vez?"),
        hint: Some(say(
            "Look at how the values were taken, not at how many rows there are. If one value stands for one moment, it is one.",
            "Fíjate en cómo se tomaron los valores, no en cuántas filas hay. Si un valor representa un momento, es una.",
        )),
        answers: &[
            answer(say("One", "Una"), say("One value an hour, a batch or a day.", "Un valor por hora, por lote o por día."), Do("single")),
            answer(
                say("From 2 to 8 together", "De 2 a 8 juntas"),
                say("Such as 5 parts made one after another, every hour.", "Como 5 piezas hechas una tras otra, cada hora."),
                Do("small-groups"),
            ),
            answer(
                say("9 or more together", "9 o más juntas"),
                say(
                    "With so many, all of them are used to judge the spread, not only the largest and the smallest.",
                    "Con tantas, se usan todas para juzgar la dispersión, no solo la mayor y la menor.",
                ),
                Do("large-groups"),
            ),
            answer(
                NOT_SURE,
                say(
                    "Take them as one each time; it works for any list of values in time order.",
                    "Tómalas como una cada vez; sirve para cualquier lista de valores en orden de tiempo.",
                ),
                Do("single"),
            ),
        ],
    },
    Question {
        id: "bad-items",
        text: say("How many items do you check each time?", "¿Cuántos artículos revisas cada vez?"),
        hint: None,
        answers: &[
            answer(say("Always the same number", "Siempre los mismos"), say("Such as 100 a shift.", "Como 100 por turno."), Do("bad-same")),
            answer(
                say("It changes", "Cambia"),
                say("Such as the whole day's production.", "Como toda la producción del día."),
                Do("bad-varies"),
            ),
            answer(
                say("Thousands each time", "Miles cada vez"),
                say(
                    "With so many, tiny everyday changes would look like alarms, so the limits are widened by how much the samples really differ.",
                    "Con tantos, los cambios diminutos de cada día parecerían alarmas, así que los límites se ensanchan según lo que de verdad difieren las muestras.",
                ),
                Do("bad-thousands"),
            ),
        ],
    },
    Question {
        id: "flaws",
        text: say("How much do you inspect each time?", "¿Cuánto inspeccionas cada vez?"),
        hint: None,
        answers: &[
            answer(
                say("Always the same amount", "Siempre lo mismo"),
                say("One car door, 10 metres of cloth.", "Una puerta de auto, 10 metros de tela."),
                Do("flaws-same"),
            ),
            answer(
                say("It changes", "Cambia"),
                say("Rolls of different lengths, days of different sizes.", "Rollos de distinto largo, días de distinto tamaño."),
                Do("flaws-varies"),
            ),
            answer(
                say("Thousands of units each time", "Miles de unidades cada vez"),
                say(
                    "With so many, tiny everyday changes would look like alarms, so the limits are widened by how much the samples really differ.",
                    "Con tantas, los cambios diminutos de cada día parecerían alarmas, así que los límites se ensanchan según lo que de verdad difieren las muestras.",
                ),
                Do("flaws-thousands"),
            ),
        ],
    },
];

const IN_TIME: Field = Field { hint: say("One value a row, the oldest first.", "Un valor por fila, el más antiguo primero."), ..VALUES };

const CHART_LEAVES: &[Leaf] = &[
    Leaf {
        id: "single",
        command: "stat.control-charts.individuals.i-mr",
        why: say(
            "It draws each value in time order between the limits its own ordinary changes set, so a point outside means that something new happened, and it is worth finding out what.",
            "Dibuja cada valor en orden de tiempo entre los límites que marcan sus propios cambios ordinarios, así un punto afuera quiere decir que pasó algo nuevo, y vale la pena averiguar qué.",
        ),
        preset: "{}",
        fields: &[IN_TIME],
    },
    Leaf {
        id: "small-groups",
        command: "stat.control-charts.subgroups.xbar-r",
        why: say(
            "It watches two things at once: whether the average moves from one small group to the next, and whether the spread inside each group stays the same.",
            "Vigila dos cosas a la vez: si el promedio se mueve de un grupo pequeño al siguiente y si la dispersión dentro de cada grupo se mantiene.",
        ),
        preset: "{}",
        fields: &[IN_TIME, GROUP_SIZE],
    },
    Leaf {
        id: "large-groups",
        command: "stat.control-charts.subgroups.xbar-s",
        why: say(
            "It watches whether the average moves from one group to the next and whether the spread inside each stays the same, using every value of the group.",
            "Vigila si el promedio se mueve de un grupo al siguiente y si la dispersión dentro de cada uno se mantiene, usando todos los valores del grupo.",
        ),
        preset: "{}",
        fields: &[IN_TIME, Field { kind: Kind::Size("10"), ..GROUP_SIZE }],
    },
    Leaf {
        id: "bad-same",
        command: "stat.control-charts.attributes.np",
        why: say(
            "It draws how many were bad each time, between the limits that ordinary luck sets for a steady process.",
            "Dibuja cuántos salieron malos cada vez, entre los límites que el azar ordinario marca para un proceso estable.",
        ),
        preset: "{}",
        fields: &[BAD_ITEMS, ITEMS_CHECKED],
    },
    Leaf {
        id: "bad-varies",
        command: "stat.control-charts.attributes.p",
        why: say(
            "It draws the share that was bad each time, with limits that get wider when fewer items were checked.",
            "Dibuja la proporción que salió mala cada vez, con límites que se ensanchan cuando se revisaron menos artículos.",
        ),
        preset: "{}",
        fields: &[BAD_ITEMS, ITEMS_CHECKED],
    },
    Leaf {
        id: "bad-thousands",
        command: "stat.control-charts.attributes.laney-p",
        why: say(
            "It draws the share that was bad each time, with limits that also count how much the samples differ from one another beyond luck.",
            "Dibuja la proporción que salió mala cada vez, con límites que también cuentan lo que las muestras difieren entre sí más allá del azar.",
        ),
        preset: "{}",
        fields: &[BAD_ITEMS, ITEMS_CHECKED],
    },
    Leaf {
        id: "flaws-same",
        command: "stat.control-charts.attributes.c",
        why: say(
            "It draws how many flaws there were each time, between the limits that ordinary luck sets for a steady process.",
            "Dibuja cuántas fallas hubo cada vez, entre los límites que el azar ordinario marca para un proceso estable.",
        ),
        preset: "{}",
        fields: &[FLAWS],
    },
    Leaf {
        id: "flaws-varies",
        command: "stat.control-charts.attributes.u",
        why: say(
            "It draws the flaws for each unit inspected, with limits that get wider when less was inspected.",
            "Dibuja las fallas por unidad inspeccionada, con límites que se ensanchan cuando se inspeccionó menos.",
        ),
        preset: "{}",
        fields: &[FLAWS, UNITS_CHECKED],
    },
    Leaf {
        id: "flaws-thousands",
        command: "stat.control-charts.attributes.laney-u",
        why: say(
            "It draws the flaws for each unit inspected, with limits that also count how much the samples differ from one another beyond luck.",
            "Dibuja las fallas por unidad inspeccionada, con límites que también cuentan lo que las muestras difieren entre sí más allá del azar.",
        ),
        preset: "{}",
        fields: &[FLAWS, UNITS_CHECKED],
    },
    Leaf {
        id: "rare",
        command: "stat.control-charts.rare-events.g",
        why: say(
            "It draws how many good items passed between one event and the next, so you notice when the events come closer together, which a count of mostly zeros would not show.",
            "Dibuja cuántos artículos buenos pasaron entre un evento y el siguiente, así notas cuando los eventos se acercan, lo que un conteo de puros ceros no mostraría.",
        ),
        preset: "{}",
        fields: &[Field {
            label: say("The column of good items between events", "La columna de artículos buenos entre eventos"),
            hint: say(
                "One row for each event: how many went by since the one before.",
                "Una fila por evento: cuántos pasaron desde el anterior.",
            ),
            ..VALUES
        }],
    },
];

pub const AREAS: &[Area] = &[
    Area { id: "assistant.msa", start: "gives", questions: MSA_QUESTIONS, leaves: MSA_LEAVES },
    Area { id: "assistant.capability", start: "recorded", questions: CAPABILITY_QUESTIONS, leaves: CAPABILITY_LEAVES },
    Area { id: "assistant.graphs", start: "see", questions: GRAPH_QUESTIONS, leaves: GRAPH_LEAVES },
    Area { id: "assistant.tests", start: "what", questions: TEST_QUESTIONS, leaves: TEST_LEAVES },
    Area { id: "assistant.regression", start: "explain", questions: REGRESSION_QUESTIONS, leaves: REGRESSION_LEAVES },
    Area { id: "assistant.doe", start: "stage", questions: DOE_QUESTIONS, leaves: DOE_LEAVES },
    Area { id: "assistant.control-charts", start: "recorded", questions: CHART_QUESTIONS, leaves: CHART_LEAVES },
];
