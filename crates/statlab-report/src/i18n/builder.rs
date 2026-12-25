//! The words of the Graph builder's panel (P10).
#![allow(non_upper_case_globals)]

use super::Localized;

macro_rules! words {
    ($($key:ident: $en:expr, $es:expr;)*) => {
        $(pub const $key: Localized = Localized { en: $en, es: $es };)*
        /// Every string by its name.
        pub const BUILDER: &[(&str, Localized)] = &[$((stringify!($key), $key)),*];
    };
}

words! {
    bldColumns: "Columns", "Columnas";
    bldColumnsHint: "Press a column to choose where it goes, or drag it there.",
        "Oprime una columna para elegir a dónde va, o arrástrala ahí.";
    bldNoColumns: "The worksheet is empty. Type, paste or import some data first.",
        "La hoja de cálculo está vacía. Primero escribe, pega o importa datos.";
    bldRoles: "What the picture shows", "Lo que muestra la gráfica";
    bldY: "Y", "Y";
    bldX: "X", "X";
    bldColor: "Color", "Color";
    bldPanel: "Panel", "Panel";
    bldSize: "Size", "Tamaño";
    bldColorRows: "Color (rows of the map)", "Color (filas del mapa)";
    bldYHint: "The numbers to draw. Several columns get panels of their own.",
        "Los números por dibujar. Varias columnas llevan paneles propios.";
    bldXHint: "What goes across: groups, or numbers for a scatterplot.",
        "Lo que va a lo ancho: grupos, o números en una dispersión.";
    bldColorHint: "A color for each of its values.", "Un color para cada uno de sus valores.";
    bldPanelHint: "A small picture for each of its values.", "Una gráfica pequeña para cada uno de sus valores.";
    bldSizeHint: "Larger numbers make larger points.", "Números más grandes hacen puntos más grandes.";
    bldPutIn: "Put in {role}", "Poner en {role}";
    bldPutMenu: "Put {column} in…", "Poner {column} en…";
    bldTakeOut: "Take out of {role}", "Quitar de {role}";
    bldInRole: "{column}, in {role}", "{column}, en {role}";
    bldAdd: "Add a column…", "Agregar una columna…";
    bldRemove: "Take {column} out of Y", "Quitar {column} de Y";
    bldClear: "Clear {role}", "Vaciar {role}";
    bldNow: "{column} is now in {role}.", "{column} ahora está en {role}.";
    bldGone: "{column} is out of {role}.", "{column} salió de {role}.";
    bldCleared: "{role} is empty.", "{role} quedó vacío.";
    bldNowKind: "The picture is now: {kind}.", "La gráfica ahora es: {kind}.";
    bldNeedsNumbers: "{role} needs numbers, and {column} has none.", "{role} necesita números, y {column} no tiene.";
    bldFull: "Y takes at most {most} columns.", "Y toma como máximo {most} columnas.";
    bldUndo: "Undo", "Deshacer";
    bldRedo: "Redo", "Rehacer";
    bldUndone: "Undone.", "Deshecho.";
    bldRedone: "Done again.", "Hecho de nuevo.";
    bldStartOver: "Start over", "Empezar de nuevo";
    bldKinds: "Kind of picture", "Tipo de gráfica";
    bldHistogram: "Histogram", "Histograma";
    bldDotplot: "Dotplot", "Puntos apilados";
    bldBoxplot: "Boxplot", "Diagrama de caja";
    bldIndividual: "Individual values", "Valores individuales";
    bldInterval: "Interval", "Intervalos";
    bldBar: "Bars", "Barras";
    bldScatter: "Scatterplot", "Dispersión";
    bldSeries: "Time series", "Serie de tiempo";
    bldMeans: "Line of means", "Línea de medias";
    bldMap: "Heat map", "Mapa de calor";
    bldWhyY: "{kind} needs a column of numbers in Y.", "{kind}: necesita una columna de números en Y.";
    bldWhyNoX: "{kind} has no X: clear X, or put that column in Color or Panel.",
        "{kind}: no lleva X. Vacía X, o pon esa columna en Color o Panel.";
    bldWhyX: "{kind} needs a column in X.", "{kind}: necesita una columna en X.";
    bldWhyXNumbers: "{kind} needs a column of numbers in X.", "{kind}: necesita una columna de números en X.";
    bldWhyMap: "{kind} needs a column in X and one in Color.", "{kind}: necesita una columna en X y otra en Color.";
    bldWhyXMany: "X has {n} different values, and this picture takes at most {most} along its axis.",
        "X tiene {n} valores distintos, y esta gráfica admite como máximo {most} a lo largo de su eje.";
    bldWhyColorMany: "Color has {n} different values, and this picture takes at most {most}.",
        "Color tiene {n} valores distintos, y esta gráfica admite como máximo {most}.";
    bldWhyRows: "{kind} draws at most {most} values: a boxplot or a histogram shows so many better.",
        "{kind}: dibuja como máximo {most} valores. Un diagrama de caja o un histograma muestra mejor tantos.";
    bldOptions: "Options", "Opciones";
    bldStatistic: "Show of each group", "Mostrar de cada grupo";
    bldOverlay: "Draw the Y columns on the same axes", "Dibujar las columnas Y en los mismos ejes";
    bldConnectMeans: "Join the groups with a line", "Unir los grupos con una línea";
    bldConnectPoints: "Join the points in the order of X", "Unir los puntos en el orden de X";
    bldMeansMark: "Mark the means", "Marcar las medias";
    bldFit: "Draw a fitted line for each group", "Dibujar una línea ajustada para cada grupo";
    bldShared: "Same scales in every panel", "Las mismas escalas en todos los paneles";
    bldTitle: "Title (optional)", "Título (opcional)";
    bldFilter: "Filter the rows by", "Filtrar las filas por";
    bldFilterHow: "Keep", "Conservar";
    bldFilterValues: "Chosen values", "Valores elegidos";
    bldFilterRange: "A range", "Un rango";
    bldFilterKeep: "Values to keep", "Valores por conservar";
    bldFilterAll: "All", "Todos";
    bldFilterNone: "None", "Ninguno";
    bldFilterFrom: "From", "Desde";
    bldFilterTo: "To", "Hasta";
    bldFilterNumber: "Type a number, or leave it empty.", "Escribe un número, o déjalo vacío.";
    bldFilterOrder: "The range's end is below its start.", "El final del rango queda antes de su inicio.";
    bldFilterPick: "Choose at least one value to keep.", "Elige al menos un valor por conservar.";
    bldFilterMany: "This column has {n} different values, too many to list here.",
        "Esta columna tiene {n} valores distintos, demasiados para listarlos aquí.";
    bldPicture: "The picture", "La gráfica";
    bldEmpty: "Put a column in Y or X to start: the picture draws itself as you go.",
        "Pon una columna en Y o X para empezar: la gráfica se dibuja sola mientras avanzas.";
    bldDrawing: "Drawing…", "Dibujando…";
    bldNumbers: "The numbers behind it", "Los números detrás";
    bldKeep: "Keep it", "Conservarla";
    bldOpenIn: "Open in", "Abrir en";
    bldOpenInHint: "Turns the picture into this graph's own result, with more options and explanations.",
        "Convierte la gráfica en el resultado propio de esta gráfica, con más opciones y explicaciones.";
    bldOpenNone: "No other graph draws this same picture: keep it here.",
        "Ninguna otra gráfica dibuja esta misma imagen: consérvala aquí.";
}
