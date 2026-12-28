//! The words of the Stat and Graph dialogs: v1's `dialogs` (`src/i18n/dialogStrings.ts`), key for
//! key, with its names, so the two read side by side; `src/i18n/dialogStrings.differential.test.ts`
//! held it to the TypeScript (in git history until R11).
#![allow(non_upper_case_globals)]

use super::Localized;

pub const analysisVariables: Localized = Localized { en: "Variables", es: "Variables" };
pub const analysisNoNumeric: Localized = Localized {
    en: "There are no numeric columns to analyze. Type, paste or import some numbers first.",
    es: "No hay columnas numéricas para analizar. Primero escribe, pega o importa algunos números.",
};
pub const normalityTest: Localized = Localized { en: "Test", es: "Prueba" };
pub const confidenceLevel: Localized = Localized { en: "Confidence level", es: "Nivel de confianza" };
pub const graphFitNormal: Localized = Localized { en: "Fit a normal distribution", es: "Ajustar una distribución normal" };
pub const graphGroups: Localized = Localized { en: "Groups (optional)", es: "Grupos (opcional)" };
pub const graphGroupsHint: Localized = Localized {
    en: "Splits each variable by the values of this column, with one graph per variable.",
    es: "Divide cada variable según los valores de esta columna, con una gráfica por variable.",
};
pub const graphTooManyGroups: Localized = Localized {
    en: "{name} has {count} different values; a graph shows at most {max} groups.",
    es: "{name} tiene {count} valores distintos; una gráfica muestra como máximo {max} grupos.",
};
pub const graphShowMean: Localized = Localized { en: "Mark the means", es: "Marcar las medias" };
pub const graphStamp: Localized = Localized { en: "Time stamp (optional)", es: "Marca de tiempo (opcional)" };
pub const graphStampHint: Localized = Localized {
    en: "Labels the time axis with this column, such as dates; without one, points are numbered 1, 2, 3…",
    es: "Rotula el eje del tiempo con esta columna, como fechas; sin ella, los puntos se numeran 1, 2, 3…",
};
pub const graphOverlay: Localized = Localized { en: "All series on one graph", es: "Todas las series en una gráfica" };
pub const graphBars: Localized = Localized { en: "Bars show", es: "Las barras muestran" };
pub const graphBarsCi: Localized = Localized { en: "A confidence interval for the mean", es: "Un intervalo de confianza para la media" };
pub const graphBarsSe: Localized = Localized { en: "The mean ± 1 standard error", es: "La media ± 1 error estándar" };
pub const graphPooled: Localized =
    Localized { en: "Use the groups’ pooled standard deviation", es: "Usar la desviación estándar combinada de los grupos" };
pub const graphPooledHint: Localized = Localized {
    en: "As one-way ANOVA does; it assumes the groups spread alike.",
    es: "Como lo hace el ANOVA de un factor; supone que los grupos se dispersan igual.",
};
pub const graphShowData: Localized = Localized { en: "Show the data", es: "Mostrar los datos" };
pub const graphNeedColumns: Localized = Localized {
    en: "This graph needs at least {n} numeric columns with data.",
    es: "Esta gráfica necesita al menos {n} columnas numéricas con datos.",
};
pub const graphYVariables: Localized = Localized { en: "Y variables", es: "Variables Y" };
pub const graphYVariable: Localized = Localized { en: "Y variable", es: "Variable Y" };
pub const graphXVariable: Localized = Localized { en: "X variable", es: "Variable X" };
pub const graphYHint: Localized = Localized {
    en: "Each one gets its own graph against X. Hold Ctrl (⌘ on a Mac) or Shift to choose several.",
    es: "Cada una tiene su propia gráfica contra X. Mantén Ctrl (⌘ en Mac) o Shift para elegir varias.",
};
pub const graphColorGroupsHint: Localized = Localized {
    en: "Marks the groups of this column with colors and symbols, each with its own line.",
    es: "Marca los grupos de esta columna con colores y símbolos, cada uno con su propia línea.",
};
pub const graphLine: Localized = Localized { en: "Line", es: "Línea" };
pub const graphLineNone: Localized = Localized { en: "None", es: "Ninguna" };
pub const graphLineLinear: Localized = Localized { en: "Least-squares line", es: "Recta de mínimos cuadrados" };
pub const graphLineConnect: Localized = Localized {
    en: "Connect the points, from the smallest x to the largest",
    es: "Unir los puntos, de la x más pequeña a la más grande",
};
pub const graphMatrixHint: Localized = Localized {
    en: "Choose 2 to {max} columns. Hold Ctrl (⌘ on a Mac) or Shift to choose several.",
    es: "Elige de 2 a {max} columnas. Mantén Ctrl (⌘ en Mac) o Shift para elegir varias.",
};
pub const graphMatrixTooMany: Localized = Localized { en: "Choose at most {max} columns.", es: "Elige como máximo {max} columnas." };
pub const graphMatrixLayout: Localized = Localized { en: "Panels", es: "Paneles" };
pub const graphMatrixFull: Localized = Localized { en: "Every pair, both ways", es: "Cada par, en ambos sentidos" };
pub const graphMatrixLower: Localized = Localized { en: "Each pair once (lower left)", es: "Cada par una vez (abajo a la izquierda)" };
pub const graphMatrixLines: Localized = Localized { en: "Add least-squares lines", es: "Agregar rectas de mínimos cuadrados" };
pub const graphSurfaceZ: Localized = Localized { en: "Z variable (the height)", es: "Variable Z (la altura)" };
pub const graphSurfaceY: Localized = Localized { en: "Y variable", es: "Variable Y" };
pub const graphSurfaceX: Localized = Localized { en: "X variable", es: "Variable X" };
pub const graphSurfaceZHint: Localized = Localized {
    en: "The response drawn over the X and Y settings; rows missing any of the three are left out.",
    es: "La respuesta dibujada sobre los valores de X y Y; se omiten las filas a las que les falte alguna de las tres.",
};
pub const graphSurfaceMesh: Localized = Localized { en: "Mesh nodes along each axis", es: "Nodos de la malla en cada eje" };
pub const graphSurfaceMeshHint: Localized = Localized {
    en: "From {min} to {max}. Used only when the rows do not form a full grid of X and Y; then the surface is interpolated on this mesh.",
    es: "De {min} a {max}. Solo se usa cuando las filas no forman una cuadrícula completa de X y Y; entonces la superficie se interpola en esta malla.",
};
pub const graphSurfaceLevels: Localized = Localized { en: "Contour levels", es: "Niveles de contorno" };
pub const graphSurfaceLevelsHint: Localized = Localized {
    en: "0 picks round levels by itself; 1 to {max} spaces that many evenly between the lowest and highest Z.",
    es: "0 elige niveles redondos por sí solo; de 1 a {max} reparte esa cantidad por igual entre la Z más baja y la más alta.",
};
pub const graphSurfaceWholeError: Localized =
    Localized { en: "Type a whole number from {min} to {max}.", es: "Escribe un número entero de {min} a {max}." };
pub const mapRows: Localized = Localized { en: "For rows", es: "Para filas" };
pub const mapColumns: Localized = Localized { en: "For columns", es: "Para columnas" };
pub const mapRowsHint: Localized = Localized {
    en: "A column of categories, text or numbers, of at most {max}: each becomes a row of cells.",
    es: "Una columna de categorías, texto o números, de {max} como máximo: cada una es una fila de celdas.",
};
pub const mapColumnsHint: Localized = Localized { en: "Another column of categories.", es: "Otra columna de categorías." };
pub const tabVariablesHint: Localized = Localized {
    en: "Numeric columns. Hold Ctrl (⌘ on a Mac) or Shift to choose several.",
    es: "Columnas numéricas. Mantén Ctrl (⌘ en Mac) o Shift para elegir varias.",
};
pub const mapSame: Localized = Localized { en: "Choose different columns.", es: "Elige columnas distintas." };
pub const mapValue: Localized = Localized { en: "Value (optional)", es: "Valor (opcional)" };
pub const mapValueHint: Localized = Localized {
    en: "The number each cell is colored by. Leave it out to color by how many rows fall on each cell.",
    es: "El número que colorea cada celda. Déjalo vacío para colorear por cuántas filas caen en cada celda.",
};
pub const mapStatistic: Localized = Localized { en: "Statistic of each cell", es: "Estadístico de cada celda" };
pub const mapScale: Localized = Localized { en: "Colors", es: "Colores" };
pub const mapSequential: Localized = Localized { en: "One color, for amounts", es: "Un color, para cantidades" };
pub const mapDiverging: Localized =
    Localized { en: "Two colors, above and below a center", es: "Dos colores, arriba y abajo de un centro" };
pub const mapCenter: Localized = Localized { en: "Center", es: "Centro" };
pub const mapCenterHint: Localized = Localized {
    en: "A value that means something: a target, zero, last year’s average.",
    es: "Un valor que signifique algo: un objetivo, el cero, el promedio del año pasado.",
};
pub const mapLow: Localized = Localized { en: "Lowest color at or below (optional)", es: "Color más bajo desde (opcional)" };
pub const mapHigh: Localized = Localized { en: "Highest color at or above (optional)", es: "Color más alto desde (opcional)" };
pub const mapCapsHint: Localized = Localized {
    en: "A cap keeps one extreme cell from washing out the others; the cell still shows its own number.",
    es: "Un tope evita que una celda extrema opaque a las demás; la celda sigue mostrando su propio número.",
};
pub const mapCapsOrder: Localized =
    Localized { en: "The lowest must be below the highest.", es: "El más bajo debe ser menor que el más alto." };
pub const mapRowOrder: Localized = Localized { en: "Order of the rows", es: "Orden de las filas" };
pub const mapColumnOrder: Localized = Localized { en: "Order of the columns", es: "Orden de las columnas" };
pub const mapOrderData: Localized = Localized { en: "As they appear in the data", es: "Como aparecen en los datos" };
pub const mapOrderNatural: Localized = Localized { en: "Alphabetical, or by number", es: "Alfabético, o por número" };
pub const mapOrderMean: Localized = Localized { en: "By mean, highest first", es: "Por media, primero la más alta" };
pub const mapOrderCluster: Localized = Localized { en: "Clustered, alike side by side", es: "Agrupado, las parecidas juntas" };
pub const mapShow: Localized =
    Localized { en: "Write each cell’s value when it fits", es: "Escribir el valor de cada celda cuando cabe" };
pub const corrTooMany: Localized = Localized { en: "Choose at most {max} columns.", es: "Elige {max} columnas como máximo." };
pub const corrOrder: Localized = Localized { en: "Order of the variables", es: "Orden de las variables" };
pub const corrGiven: Localized = Localized { en: "As they are in the worksheet", es: "Como están en la hoja" };
pub const corrCluster: Localized =
    Localized { en: "Clustered, those that rise together side by side", es: "Agrupado, juntas las que suben a la vez" };
pub const corrShape: Localized = Localized { en: "Layout", es: "Disposición" };
pub const corrTriangle: Localized = Localized { en: "Each pair once (triangle)", es: "Cada par una vez (triángulo)" };
pub const corrSquare: Localized = Localized { en: "Full square", es: "Cuadrado completo" };
pub const tabLayer: Localized = Localized { en: "For layers (optional)", es: "Para capas (opcional)" };
pub const tabLayerHint: Localized = Localized {
    en: "One table for each of its categories, and one for all of them.",
    es: "Una tabla por cada una de sus categorías, y una con todas.",
};
pub const tabColumnsOptional: Localized = Localized { en: "For columns (optional)", es: "Para columnas (opcional)" };
pub const tabVariables: Localized = Localized { en: "Columns to summarize", es: "Columnas por resumir" };
pub const tabStatistics: Localized = Localized { en: "Statistics", es: "Estadísticos" };
pub const tabNoStatistics: Localized = Localized { en: "Choose at least one statistic.", es: "Elige al menos un estadístico." };
pub const tabStatCount: Localized = Localized { en: "Count (N)", es: "Cantidad (N)" };
pub const tabStatMissing: Localized = Localized { en: "Missing values (N*)", es: "Valores faltantes (N*)" };
pub const tabStatSum: Localized = Localized { en: "Sum", es: "Suma" };
pub const tabStatMean: Localized = Localized { en: "Mean", es: "Media" };
pub const tabStatStdev: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const tabStatVariance: Localized = Localized { en: "Variance", es: "Varianza" };
pub const tabStatMinimum: Localized = Localized { en: "Minimum", es: "Mínimo" };
pub const tabStatQ1: Localized = Localized { en: "First quartile (Q1)", es: "Primer cuartil (Q1)" };
pub const tabStatMedian: Localized = Localized { en: "Median", es: "Mediana" };
pub const tabStatQ3: Localized = Localized { en: "Third quartile (Q3)", es: "Tercer cuartil (Q3)" };
pub const tabStatMaximum: Localized = Localized { en: "Maximum", es: "Máximo" };
pub const tabStatRowPercent: Localized = Localized { en: "Percent of the row", es: "Porcentaje de la fila" };
pub const tabStatColumnPercent: Localized = Localized { en: "Percent of the column", es: "Porcentaje de la columna" };
pub const tabStatTotalPercent: Localized = Localized { en: "Percent of the total", es: "Porcentaje del total" };
// P10: the parallel coordinates, binned scatter and wafer plots.
pub const advColumns: Localized = Localized { en: "Columns (one axis each)", es: "Columnas (un eje cada una)" };
pub const advColumnsHint: Localized = Localized {
    en: "2 to 20 numeric columns. Hold Ctrl (or Cmd) to choose several.",
    es: "De 2 a 20 columnas numéricas. Mantén Ctrl (o Cmd) para elegir varias.",
};
pub const advTwoAxes: Localized = Localized { en: "Choose from 2 to 20 columns.", es: "Elige de 2 a 20 columnas." };
pub const advAxes: Localized = Localized { en: "Order of the axes, from left to right", es: "Orden de los ejes, de izquierda a derecha" };
pub const advAxesHint: Localized = Localized {
    en: "Only neighbors are easy to compare: put side by side the ones you want to compare. Turn one upside down to make crossing lines run parallel.",
    es: "Solo los vecinos se comparan con facilidad: pon juntos los que quieras comparar. Pon uno al revés para que las líneas que se cruzan corran paralelas.",
};
pub const advAxisLeft: Localized = Localized { en: "Move {name} up, one axis to the left", es: "Subir {name}, un eje a la izquierda" };
pub const advAxisRight: Localized = Localized { en: "Move {name} down, one axis to the right", es: "Bajar {name}, un eje a la derecha" };
pub const advFlip: Localized = Localized { en: "Upside down", es: "Al revés" };
pub const advFlipAxis: Localized = Localized { en: "Draw {name} upside down", es: "Dibujar {name} al revés" };
pub const advAxisScale: Localized = Localized { en: "Scale of the axes", es: "Escala de los ejes" };
pub const advScaleRange: Localized =
    Localized { en: "Each from its smallest value to its largest", es: "Cada uno de su valor más pequeño al más grande" };
pub const advScaleZ: Localized =
    Localized { en: "Each in standard deviations from its mean", es: "Cada uno en desviaciones estándar desde su media" };
pub const advScaleCommon: Localized = Localized { en: "All on one scale (same units)", es: "Todos en una misma escala (mismas unidades)" };
pub const advGroupsHint: Localized = Localized {
    en: "Colors the lines by the groups of this column, 7 at most.",
    es: "Colorea las líneas según los grupos de esta columna, a lo más 7.",
};
pub const advTop: Localized = Localized { en: "Group on top", es: "Grupo encima" };
pub const advTopHint: Localized = Localized {
    en: "Drawn last, over the others, and compared with the rest: choose the group you are looking for.",
    es: "Se dibuja al final, sobre los demás, y se compara con el resto: elige el grupo que buscas.",
};
pub const advShape: Localized = Localized { en: "Shape of the bins", es: "Forma de las celdas" };
pub const advRectangles: Localized = Localized { en: "Rectangles", es: "Rectángulos" };
pub const advHexagons: Localized = Localized { en: "Hexagons", es: "Hexágonos" };
pub const advBins: Localized = Localized { en: "Size of the bins", es: "Tamaño de las celdas" };
pub const advBinsAuto: Localized =
    Localized { en: "Automatic, from the spread and the number of rows", es: "Automático, según la dispersión y el número de filas" };
pub const advBinsCount: Localized = Localized { en: "A number of bins", es: "Un número de celdas" };
pub const advBinsWidth: Localized = Localized { en: "A width", es: "Un ancho" };
pub const advXBins: Localized = Localized { en: "Bins along X", es: "Celdas a lo largo de X" };
pub const advYBins: Localized = Localized { en: "Bins along Y", es: "Celdas a lo largo de Y" };
pub const advBinsInvalid: Localized = Localized { en: "Type a whole number from 1 to 100.", es: "Escribe un número entero de 1 a 100." };
pub const advXWidth: Localized = Localized { en: "Width in X", es: "Ancho en X" };
pub const advYWidth: Localized = Localized { en: "Width in Y", es: "Ancho en Y" };
pub const advWidthInvalid: Localized = Localized { en: "Type a number above 0.", es: "Escribe un número mayor que 0." };
pub const advXStart: Localized = Localized { en: "A bin starts at X =", es: "Una celda empieza en X =" };
pub const advYStart: Localized = Localized { en: "A bin starts at Y =", es: "Una celda empieza en Y =" };
pub const advStartHint: Localized =
    Localized { en: "Leave blank for multiples of the width.", es: "Déjalo en blanco para múltiplos del ancho." };
pub const advCountScale: Localized = Localized { en: "Color of the counts", es: "Color de los conteos" };
pub const advLinear: Localized = Localized { en: "Even steps", es: "Pasos iguales" };
pub const advLog: Localized =
    Localized { en: "Logarithmic (shows the thin bins too)", es: "Logarítmico (muestra también las celdas con pocas filas)" };
pub const advMeans: Localized = Localized {
    en: "Add the mean of Y in each strip of X, with its standard error",
    es: "Agregar la media de Y en cada franja de X, con su error estándar",
};
pub const advWaferX: Localized = Localized { en: "X position (mm)", es: "Posición X (mm)" };
pub const advWaferXHint: Localized = Localized {
    en: "From the wafer's center: X grows to the right and Y upward.",
    es: "Desde el centro de la oblea: X crece a la derecha y Y hacia arriba.",
};
pub const advWaferY: Localized = Localized { en: "Y position (mm)", es: "Posición Y (mm)" };
pub const advMeasure: Localized = Localized { en: "What to draw", es: "Qué dibujar" };
pub const advMeasureValue: Localized = Localized { en: "A measurement at each site", es: "Una medición en cada sitio" };
pub const advMeasureCode: Localized =
    Localized { en: "Pass or fail, or a bin code, of each die", es: "Pasa o falla, o un código, de cada dado" };
pub const advWaferValue: Localized = Localized { en: "Column to draw", es: "Columna que se dibuja" };
pub const advPass: Localized = Localized { en: "Codes that pass", es: "Códigos que pasan" };
pub const advPassHint: Localized = Localized {
    en: "Semicolons between them, such as 1; 2. Blank takes Pass, Good or OK, or the number 1.",
    es: "Separados por punto y coma, como 1; 2. En blanco toma Pasa, Bueno u OK, o el número 1.",
};
pub const advWaferColumn: Localized = Localized { en: "Wafer (optional)", es: "Oblea (opcional)" };
pub const advWaferColumnHint: Localized =
    Localized { en: "A column that names each row's wafer.", es: "Una columna que nombra la oblea de cada fila." };
pub const advTooManyWafers: Localized =
    Localized { en: "More than 25 wafers: stack them on one map.", es: "Más de 25 obleas: apílalas en un solo mapa." };
pub const advLayout: Localized = Localized { en: "Wafers", es: "Obleas" };
pub const advLayoutEach: Localized = Localized { en: "A map for each one", es: "Un mapa para cada una" };
pub const advLayoutStack: Localized =
    Localized { en: "Stacked: one map of each site over all of them", es: "Apiladas: un mapa de cada sitio entre todas" };
pub const advDiameter: Localized = Localized { en: "Diameter (mm)", es: "Diámetro (mm)" };
pub const advDiameterHint: Localized = Localized {
    en: "Blank takes the smallest of 100, 125, 150, 200 and 300 that holds every site.",
    es: "En blanco toma el menor de 100, 125, 150, 200 y 300 que contiene todos los sitios.",
};
pub const advDiameterInvalid: Localized = Localized { en: "Type a diameter above 0.", es: "Escribe un diámetro mayor que 0." };
pub const advNotch: Localized = Localized { en: "Notch", es: "Muesca" };
pub const advNotchBottom: Localized = Localized { en: "At the bottom", es: "Abajo" };
pub const advNotchTop: Localized = Localized { en: "At the top", es: "Arriba" };
pub const advNotchLeft: Localized = Localized { en: "On the left", es: "A la izquierda" };
pub const advNotchRight: Localized = Localized { en: "On the right", es: "A la derecha" };
pub const advExclusion: Localized = Localized { en: "Edge exclusion (mm)", es: "Exclusión del borde (mm)" };
pub const advExclusionHint: Localized = Localized {
    en: "Sites this close to the edge are drawn hollow and left out of the numbers.",
    es: "Los sitios a esta distancia del borde se dibujan huecos y quedan fuera de los números.",
};
pub const advExclusionInvalid: Localized = Localized { en: "Type 0 or more.", es: "Escribe 0 o más." };
pub const advRings: Localized = Localized { en: "Rings", es: "Anillos" };
pub const advRingsHint: Localized =
    Localized { en: "Of equal width, to compare the center with the edge.", es: "De igual ancho, para comparar el centro con el borde." };
pub const advRingsInvalid: Localized = Localized { en: "Type a whole number from 1 to 10.", es: "Escribe un número entero de 1 a 10." };
pub const advColors: Localized = Localized { en: "Colors", es: "Colores" };
pub const advSequential: Localized = Localized { en: "From low to high", es: "De bajo a alto" };
pub const advDiverging: Localized = Localized { en: "Below and above a target", es: "Por debajo y por encima de un objetivo" };
pub const advTarget: Localized = Localized { en: "Target", es: "Objetivo" };
pub const advTargetHint: Localized = Localized { en: "The value the process aims at.", es: "El valor que busca el proceso." };
pub const advSmooth: Localized = Localized { en: "Shade between the sites (interpolated)", es: "Sombrear entre los sitios (interpolado)" };
pub const graphBubbleSize: Localized = Localized { en: "Bubble size", es: "Tamaño de burbuja" };
pub const graphBubbleSizeHint: Localized = Localized {
    en: "Each bubble’s area is proportional to this column; rows with a negative size are left out.",
    es: "El área de cada burbuja es proporcional a esta columna; se omiten las filas con tamaño negativo.",
};
pub const graphBubbleGroupsHint: Localized = Localized {
    en: "Colors the bubbles by the groups of this column, up to {max} groups.",
    es: "Colorea las burbujas según los grupos de esta columna, hasta {max} grupos.",
};
pub const graphBubbleLabel: Localized = Localized { en: "Bubble labels (optional)", es: "Etiquetas de burbuja (opcional)" };
pub const graphBubbleLabelHint: Localized =
    Localized { en: "Writes this column’s value beside each bubble.", es: "Escribe el valor de esta columna junto a cada burbuja." };
pub const ppPositiveHint: Localized = Localized {
    en: "Fits only values above 0, and plots them on a log scale.",
    es: "Ajusta solo valores mayores que 0 y los grafica en escala logarítmica.",
};
pub const ppIntervals: Localized =
    Localized { en: "Confidence intervals for the percentiles", es: "Intervalos de confianza para los percentiles" };
pub const dpDistributionN: Localized = Localized { en: "Distribution {n}", es: "Distribución {n}" };
pub const dpRemove: Localized = Localized { en: "Remove distribution {n}", es: "Quitar la distribución {n}" };
pub const dpAdd: Localized = Localized { en: "Add a distribution to compare", es: "Agregar una distribución para comparar" };
pub const dpShade: Localized = Localized { en: "Shade an area", es: "Sombrear un área" };
pub const dpAreaNone: Localized = Localized { en: "None", es: "Ninguna" };
pub const dpAreaRight: Localized = Localized { en: "Right tail", es: "Cola derecha" };
pub const dpAreaLeft: Localized = Localized { en: "Left tail", es: "Cola izquierda" };
pub const dpAreaBoth: Localized = Localized { en: "Both tails", es: "Ambas colas" };
pub const dpAreaMiddle: Localized = Localized { en: "Middle", es: "Centro" };
pub const dpShadeBy: Localized = Localized { en: "Define the area by", es: "Definir el área por" };
pub const dpByProbability: Localized = Localized { en: "Its probability", es: "Su probabilidad" };
pub const dpByX: Localized = Localized { en: "Values of x", es: "Valores de x" };
pub const dpProbabilityField: Localized = Localized { en: "Probability", es: "Probabilidad" };
pub const dpProbabilityTailHint: Localized = Localized {
    en: "The tail’s area; the plot finds where the tail starts.",
    es: "El área de la cola; la gráfica encuentra dónde empieza la cola.",
};
pub const dpProbabilityBothHint: Localized = Localized {
    en: "The two tails’ area together, split evenly between them.",
    es: "El área de las dos colas juntas, repartida por igual entre ellas.",
};
pub const dpProbabilityMiddleHint: Localized = Localized {
    en: "The middle area, centered so the two tails left out are equal.",
    es: "El área central, centrada para que las dos colas que quedan fuera sean iguales.",
};
pub const dpX: Localized = Localized { en: "x value", es: "Valor de x" };
pub const dpXLow: Localized = Localized { en: "Lower x value", es: "Valor de x inferior" };
pub const dpXHigh: Localized = Localized { en: "Upper x value", es: "Valor de x superior" };
pub const dpDiscreteXHint: Localized = Localized {
    en: "For counts, the area includes the values typed: P(X ≥ x), P(X ≤ x), or from the lower value to the upper one.",
    es: "En conteos, el área incluye los valores escritos: P(X ≥ x), P(X ≤ x), o del valor inferior al superior.",
};
pub const dpDiscreteProbabilityHint: Localized = Localized {
    en: "Counts go in whole steps, so each tail is the largest one that does not exceed its share.",
    es: "Los conteos van en pasos enteros, así que cada cola es la más grande que no pasa de su parte.",
};
pub const dpShadeOne: Localized =
    Localized { en: "To shade an area, plot a single distribution.", es: "Para sombrear un área, grafica una sola distribución." };
pub const dpProbabilityInvalid: Localized =
    Localized { en: "Enter a probability between 0 and 1.", es: "Escribe una probabilidad entre 0 y 1." };
pub const dpXInvalid: Localized = Localized { en: "Enter a number for each x value.", es: "Escribe un número para cada valor de x." };
pub const dpXOrder: Localized =
    Localized { en: "The lower x value must be below the upper one.", es: "El valor de x inferior debe ser menor que el superior." };
pub const ccTestsLegend: Localized = Localized { en: "Tests for special causes", es: "Pruebas de causas especiales" };
pub const ccTestsSubgroupHint: Localized = Localized {
    en: "Tests 5 to 8 run on the Xbar chart; the R and S charts take tests 1 to 4.",
    es: "Las pruebas 5 a 8 se aplican a la gráfica Xbarra; las gráficas R y S usan las pruebas 1 a 4.",
};
pub const ccTestsIndividualsHint: Localized = Localized {
    en: "Tests 5 to 8 run on the I chart; the moving range chart takes tests 1 to 4.",
    es: "Las pruebas 5 a 8 se aplican a la gráfica I; la de rango móvil usa las pruebas 1 a 4.",
};
pub const ccLayout: Localized = Localized { en: "How the data are arranged", es: "Cómo están los datos" };
pub const ccLayoutColumn: Localized = Localized { en: "All observations in one column", es: "Todas las observaciones en una columna" };
pub const ccLayoutRows: Localized =
    Localized { en: "One subgroup per row, across columns", es: "Un subgrupo por fila, en varias columnas" };
pub const ccRowColumns: Localized = Localized { en: "Columns of the subgroups", es: "Columnas de los subgrupos" };
pub const ccSubgroups: Localized = Localized { en: "Subgroups", es: "Subgrupos" };
pub const ccSubgroupSize: Localized = Localized { en: "Subgroup size", es: "Tamaño del subgrupo" };
pub const ccSubgroupSizeHint: Localized = Localized {
    en: "Consecutive rows of this size form each subgroup; a shorter last one is kept.",
    es: "Cada subgrupo son filas consecutivas de este tamaño; si el último queda más corto, se conserva.",
};
pub const ccSubgroupIds: Localized = Localized { en: "Subgroup IDs in a column", es: "Identificadores de subgrupo en una columna" };
pub const ccIdColumn: Localized = Localized { en: "ID column", es: "Columna de identificadores" };
pub const ccIdColumnHint: Localized =
    Localized { en: "A new subgroup starts wherever the value changes.", es: "Un subgrupo nuevo empieza donde cambia el valor." };
pub const ccSizes: Localized = Localized { en: "Subgroup sizes", es: "Tamaños de subgrupo" };
pub const ccSizesSame: Localized = Localized { en: "The same for every row", es: "El mismo para todas las filas" };
pub const ccSizesColumn: Localized = Localized { en: "In a column", es: "En una columna" };
pub const ccSizesUHint: Localized = Localized {
    en: "The number of units inspected in each subgroup; it can have decimals, such as square meters.",
    es: "El número de unidades inspeccionadas en cada subgrupo; puede tener decimales, como metros cuadrados.",
};
pub const ccDefectives: Localized = Localized { en: "Number defective", es: "Número de defectuosos" };
pub const ccDefects: Localized = Localized { en: "Number of defects", es: "Número de defectos" };
pub const ccSigmaMethod: Localized = Localized { en: "Estimate σ within subgroups with", es: "Estimar σ dentro de los subgrupos con" };
pub const ccSigmaRbar: Localized = Localized { en: "Rbar (average range)", es: "Rbarra (rango promedio)" };
pub const ccSigmaSbar: Localized = Localized { en: "Sbar (average standard deviation)", es: "Sbarra (desviación estándar promedio)" };
pub const ccSigmaPooled: Localized = Localized { en: "Pooled standard deviation", es: "Desviación estándar combinada" };
pub const ccStages: Localized = Localized { en: "Stages (optional)", es: "Etapas (opcional)" };
pub const ccStagesHint: Localized = Localized {
    en: "A new stage, with its own center line and limits, starts wherever the value changes.",
    es: "Una etapa nueva, con su propia línea central y sus límites, empieza donde cambia el valor.",
};
pub const ccKnown: Localized = Localized { en: "Known values (optional)", es: "Valores conocidos (opcional)" };
pub const ccKnownMean: Localized = Localized { en: "Mean", es: "Media" };
pub const ccKnownSigma: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const ccKnownProportion: Localized = Localized { en: "Proportion defective", es: "Proporción defectuosa" };
pub const ccKnownCount: Localized = Localized { en: "Mean count", es: "Conteo medio" };
pub const ccKnownCountU: Localized = Localized { en: "Mean count per unit", es: "Conteo medio por unidad" };
pub const ccKnownHint: Localized = Localized {
    en: "Empty: estimated from the data. Or one value, or one per stage separated by spaces (* to estimate that stage).",
    es: "Vacío: se estima con los datos. O un valor, o uno por etapa separados por espacios (* para estimar esa etapa).",
};
pub const ccKnownInvalid: Localized = Localized {
    en: "Write numbers separated by spaces, with * for a stage to estimate.",
    es: "Escribe números separados por espacios, con * para una etapa a estimar.",
};
pub const ccKnownStages: Localized = Localized {
    en: "Give one value, or one for each of the {count} stages.",
    es: "Da un valor, o uno para cada una de las {count} etapas.",
};
pub const ccKnownRange: Localized = Localized { en: "A proportion is between 0 and 1.", es: "Una proporción está entre 0 y 1." };
pub const ccKnownPositive: Localized = Localized { en: "It must be greater than 0.", es: "Debe ser mayor que 0." };
pub const ccSizeInvalid: Localized = Localized { en: "Enter a whole number from {min} up.", es: "Escribe un número entero desde {min}." };
pub const capVariable: Localized = Localized { en: "Variable", es: "Variable" };
pub const capSubgroupSizeHint: Localized = Localized {
    en: "Consecutive rows of this size form each subgroup; 1 for single values in time order.",
    es: "Cada subgrupo son filas consecutivas de este tamaño; 1 para valores individuales en orden de tiempo.",
};
pub const capSpecsField: Localized = Localized { en: "Specification", es: "Especificación" };
pub const capLslField: Localized = Localized { en: "Lower specification limit", es: "Límite inferior de especificación" };
pub const capUslField: Localized = Localized { en: "Upper specification limit", es: "Límite superior de especificación" };
pub const capTargetField: Localized = Localized { en: "Target (optional)", es: "Objetivo (opcional)" };
pub const capSpecHint: Localized = Localized {
    en: "Leave one limit empty for a one-sided specification.",
    es: "Deja un límite vacío para una especificación de un solo lado.",
};
pub const capTargetHint: Localized = Localized {
    en: "Adds Cpm, which also drops when the mean is off target.",
    es: "Agrega Cpm, que también baja cuando la media se aleja del objetivo.",
};
pub const capNumberInvalid: Localized = Localized { en: "Enter a number.", es: "Escribe un número." };
pub const capSpecMissing: Localized =
    Localized { en: "Enter at least one specification limit.", es: "Escribe al menos un límite de especificación." };
pub const capSpecOrder: Localized =
    Localized { en: "The lower limit must be below the upper limit.", es: "El límite inferior debe ser menor que el superior." };
pub const capMethods: Localized = Localized { en: "Estimate σ within with", es: "Estimar σ dentro con" };
pub const capSubgroupMethod: Localized = Localized { en: "Subgroups of 2 or more values", es: "Subgrupos de 2 o más valores" };
pub const capIndividualMethod: Localized =
    Localized { en: "Single values (moving ranges of 2)", es: "Valores individuales (rangos móviles de 2)" };
pub const capAverageMr: Localized = Localized { en: "Average moving range", es: "Rango móvil promedio" };
pub const capMedianMr: Localized = Localized { en: "Median moving range", es: "Rango móvil mediano" };
pub const capMssd: Localized = Localized { en: "Square root of MSSD", es: "Raíz cuadrada de la MSSD" };
pub const capUnbiased: Localized = Localized { en: "Use unbiasing constants (c4)", es: "Usar constantes de insesgamiento (c4)" };
pub const capHistoricalField: Localized = Localized { en: "Historical values (optional)", es: "Valores históricos (opcional)" };
pub const capHistoricalHint: Localized = Localized {
    en: "Empty: estimated from the data. A mean replaces the sample mean in every index; a standard deviation replaces σ within.",
    es: "Vacío: se estima con los datos. Una media reemplaza la media de la muestra en todos los índices; una desviación estándar reemplaza σ dentro.",
};
pub const capTolerance: Localized =
    Localized { en: "Process spread, in standard deviations", es: "Dispersión del proceso, en desviaciones estándar" };
pub const capToleranceHint: Localized =
    Localized { en: "Usually 6: Cp compares the tolerance with 6σ.", es: "Normalmente 6: Cp compara la tolerancia con 6σ." };
pub const capAlsoShow: Localized = Localized { en: "Also show", es: "Mostrar también" };
pub const capConfidence: Localized =
    Localized { en: "Confidence intervals for the indices", es: "Intervalos de confianza de los índices" };
pub const capLevel: Localized = Localized { en: "Confidence level (%)", es: "Nivel de confianza (%)" };
pub const capLevelInvalid: Localized = Localized { en: "Enter a level between 50 and 99.9.", es: "Escribe un nivel entre 50 y 99,9." };
pub const capSides: Localized = Localized { en: "Intervals", es: "Intervalos" };
pub const capTwoSided: Localized = Localized { en: "Two-sided", es: "Bilaterales" };
pub const capLowerBoundField: Localized = Localized { en: "Lower bound", es: "Cota inferior" };
pub const capZValues: Localized = Localized { en: "Benchmark Z values (sigma level)", es: "Valores Z de referencia (nivel sigma)" };
pub const capTestsHint: Localized = Localized {
    en: "On the summary’s control charts: tests 5 to 8 on the means or individual values; the range charts take tests 1 to 4.",
    es: "En las gráficas de control del resumen: las pruebas 5 a 8 en las medias o valores individuales; las de rangos usan las pruebas 1 a 4.",
};
pub const qtPlot: Localized = Localized { en: "Each subgroup’s point", es: "Punto de cada subgrupo" };
pub const qtPlotMean: Localized = Localized { en: "Its mean", es: "Su media" };
pub const qtPlotMedian: Localized = Localized { en: "Its median", es: "Su mediana" };
pub const qtNoColumns: Localized = Localized {
    en: "There are no columns to chart. Type, paste or import the categories first.",
    es: "No hay columnas que graficar. Escribe, pega o importa primero las categorías.",
};
pub const qtDefects: Localized = Localized { en: "Defects or categories", es: "Defectos o categorías" };
pub const qtDefectsHint: Localized = Localized {
    en: "One row per defect, or one row per category with its count in another column.",
    es: "Una fila por defecto, o una fila por categoría con su conteo en otra columna.",
};
pub const qtFrequencies: Localized = Localized { en: "Frequencies (optional)", es: "Frecuencias (opcional)" };
pub const qtFrequenciesHint: Localized = Localized {
    en: "How much each row counts, such as a count or a cost; (none) counts each row once.",
    es: "Cuánto cuenta cada fila, como un conteo o un costo; (ninguna) cuenta cada fila una vez.",
};
pub const qtBy: Localized = Localized { en: "By variable (optional)", es: "Variable de agrupación (opcional)" };
pub const qtByHint: Localized = Localized {
    en: "One chart for each of its values, such as each shift or line.",
    es: "Una gráfica por cada uno de sus valores, como cada turno o línea.",
};
pub const qtCombine: Localized =
    Localized { en: "Combine the smallest categories into Other", es: "Juntar las categorías más pequeñas en Otros" };
pub const qtCombineAfter: Localized = Localized { en: "After this cumulative percent", es: "Después de este porcentaje acumulado" };
pub const qtCombineHint: Localized = Localized {
    en: "Usually 95: the categories after the bars reach it share one bar.",
    es: "Normalmente 95: las categorías después de que las barras lo alcanzan comparten una barra.",
};
pub const qtCombineInvalid: Localized =
    Localized { en: "Enter a percent above 0 and below 100.", es: "Escribe un porcentaje mayor que 0 y menor que 100." };
pub const qtEffect: Localized = Localized { en: "Effect (the problem)", es: "Efecto (el problema)" };
pub const qtEffectHint: Localized =
    Localized { en: "Such as “Shaft diameter too large”.", es: "Como “Diámetro del eje demasiado grande”." };
pub const qtBranches: Localized = Localized { en: "Branches", es: "Ramas" };
pub const qtBranchesHint: Localized = Localized {
    en: "Each branch takes its causes from a column, one cause per row. A branch without a name takes its column’s name; one with neither is left out.",
    es: "Cada rama toma sus causas de una columna, una causa por fila. Una rama sin nombre toma el de su columna; una sin nombre ni columna se omite.",
};
pub const qtBranchName: Localized = Localized { en: "Branch {n}", es: "Rama {n}" };
pub const qtBranchColumn: Localized = Localized { en: "Causes of branch {n}", es: "Causas de la rama {n}" };
pub const qtAddBranch: Localized = Localized { en: "Add a branch", es: "Agregar una rama" };
pub const qtDropEmpty: Localized = Localized { en: "Leave out branches without causes", es: "Omitir las ramas sin causas" };
pub const qtIncrement: Localized = Localized { en: "Measurement increment (optional)", es: "Incremento de medición (opcional)" };
pub const qtIncrementHint: Localized = Localized {
    en: "Empty: found in the data, as the smallest step between values. Or type the gage’s resolution, such as 0.01.",
    es: "Vacío: se encuentra en los datos, como el paso más pequeño entre valores. O escribe la resolución del instrumento, como 0,01.",
};
pub const qtIncrementInvalid: Localized = Localized { en: "Enter a number greater than 0.", es: "Escribe un número mayor que 0." };
pub const barShows: Localized = Localized { en: "Bars show", es: "Las barras muestran" };
pub const barCounts: Localized = Localized { en: "Counts of each category", es: "Conteos de cada categoría" };
pub const barFunction: Localized = Localized { en: "A function of a variable", es: "Una función de una variable" };
pub const barTable: Localized = Localized { en: "Values from a table", es: "Valores de una tabla" };
pub const barVariablesHint: Localized = Localized {
    en: "Up to {max}; with several, they form the bars within each category.",
    es: "Hasta {max}; con varias, forman las barras dentro de cada categoría.",
};
pub const barTooManyVariables: Localized = Localized { en: "Choose at most {max} variables.", es: "Elige a lo más {max} variables." };
pub const barValues: Localized = Localized { en: "Values", es: "Valores" };
pub const barValuesHint: Localized =
    Localized { en: "Each row’s value as it is; up to {max} columns.", es: "El valor de cada fila tal cual; hasta {max} columnas." };
pub const barStat: Localized = Localized { en: "Function", es: "Función" };
pub const barStatSum: Localized = Localized { en: "Sum", es: "Suma" };
pub const barStatMean: Localized = Localized { en: "Mean", es: "Media" };
pub const barStatMedian: Localized = Localized { en: "Median", es: "Mediana" };
pub const barStatMinimum: Localized = Localized { en: "Minimum", es: "Mínimo" };
pub const barStatMaximum: Localized = Localized { en: "Maximum", es: "Máximo" };
pub const barStatStdev: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const barStatCount: Localized = Localized { en: "Count of values (N)", es: "Conteo de valores (N)" };
pub const barStatMissing: Localized = Localized { en: "Count of missing values (N*)", es: "Conteo de valores faltantes (N*)" };
pub const barCategory: Localized = Localized { en: "Categories along the axis", es: "Categorías a lo largo del eje" };
pub const barCategoryHint: Localized = Localized {
    en: "A column of categories, such as line, shift or defect type.",
    es: "Una columna de categorías, como línea, turno o tipo de defecto.",
};
pub const barCategoryOptional: Localized =
    Localized { en: "Optional: with none, one bar per variable.", es: "Opcional: sin ella, una barra por variable." };
pub const barCategoryRows: Localized =
    Localized { en: "Optional: with none, one bar per row, numbered.", es: "Opcional: sin ella, una barra por fila, numerada." };
pub const barGroups: Localized =
    Localized { en: "Groups within each category (optional)", es: "Grupos dentro de cada categoría (opcional)" };
pub const barGroupsHint: Localized = Localized {
    en: "A second category variable, drawn as clustered or stacked bars.",
    es: "Una segunda variable de categoría, como barras agrupadas o apiladas.",
};
pub const barGroupsYs: Localized =
    Localized { en: "With several variables, the variables are the groups.", es: "Con varias variables, las variables son los grupos." };
pub const barTooManyGroups: Localized = Localized {
    en: "{name} has {count} values; a chart tells at most {max} groups apart by color. Use it as the categories along the axis.",
    es: "{name} tiene {count} valores; una gráfica distingue por color a lo más {max} grupos. Úsala como las categorías a lo largo del eje.",
};
pub const barLayout: Localized = Localized { en: "Groups within a category", es: "Grupos dentro de una categoría" };
pub const barCluster: Localized = Localized { en: "Side by side", es: "Lado a lado" };
pub const barStack: Localized = Localized { en: "Stacked", es: "Apilados" };
pub const barPercent: Localized = Localized { en: "Show", es: "Mostrar" };
pub const barPercentNone: Localized = Localized { en: "The values", es: "Los valores" };
pub const barPercentTotal: Localized = Localized { en: "Percent of all bars", es: "Porcentaje de todas las barras" };
pub const barPercentCategory: Localized = Localized { en: "Percent within each category", es: "Porcentaje dentro de cada categoría" };
pub const barPercentHint: Localized = Localized {
    en: "Percents need values that add up: counts, sums or a table.",
    es: "Los porcentajes necesitan valores que se sumen: conteos, sumas o una tabla.",
};
pub const categoryOrder: Localized = Localized { en: "Order of the categories", es: "Orden de las categorías" };
pub const categoryOrderAlphabetical: Localized =
    Localized { en: "Alphabetical (numbers and dates ascending)", es: "Alfabético (números y fechas de menor a mayor)" };
pub const categoryOrderWorksheet: Localized =
    Localized { en: "As they first appear in the worksheet", es: "Como aparecen primero en la hoja" };
pub const categoryOrderIncreasing: Localized = Localized { en: "Increasing size", es: "De menor a mayor tamaño" };
pub const categoryOrderDecreasing: Localized = Localized { en: "Decreasing size", es: "De mayor a menor tamaño" };
pub const barLabels: Localized = Localized { en: "Write each bar’s value on it", es: "Escribir el valor de cada barra sobre ella" };
pub const pieShows: Localized = Localized { en: "Slices show", es: "Las rebanadas muestran" };
pub const pieColumns: Localized = Localized { en: "Categorical variables", es: "Variables de categoría" };
pub const pieColumnsHint: Localized = Localized {
    en: "A pie for each column, counting its rows; up to {max}.",
    es: "Una gráfica por columna, contando sus filas; hasta {max}.",
};
pub const pieValuesHint: Localized = Localized {
    en: "A pie for each column, adding up the values of each category; up to {max}.",
    es: "Una gráfica por columna, sumando los valores de cada categoría; hasta {max}.",
};
pub const pieTooManyColumns: Localized = Localized { en: "Choose at most {max} columns.", es: "Elige a lo más {max} columnas." };
pub const pieLabelColumn: Localized = Localized { en: "Categories", es: "Categorías" };
pub const pieLabelColumnHint: Localized =
    Localized { en: "The column that names each row’s slice.", es: "La columna que nombra la rebanada de cada fila." };
pub const pieByHint: Localized = Localized {
    en: "A pie for each of its values, such as each shift or line.",
    es: "Una gráfica por cada uno de sus valores, como cada turno o línea.",
};
pub const pieTooManyGroups: Localized = Localized {
    en: "{name} has {count} values; choose a column with at most {max}.",
    es: "{name} tiene {count} valores; elige una columna con a lo más {max}.",
};
pub const pieCombine: Localized = Localized { en: "Combine small slices into Other", es: "Juntar las rebanadas pequeñas en Otros" };
pub const pieCombineUnder: Localized = Localized { en: "Slices under this percent", es: "Rebanadas por debajo de este porcentaje" };
pub const pieCombineHint: Localized = Localized {
    en: "They share one slice, Other. Whatever you choose, at most 7 slices keep their own name and color.",
    es: "Comparten una rebanada, Otros. Elijas lo que elijas, a lo más 7 rebanadas conservan su nombre y color.",
};
pub const pieLabels: Localized = Localized { en: "Slice labels", es: "Etiquetas de las rebanadas" };
pub const pieLabelsPercent: Localized = Localized { en: "Name and percent", es: "Nombre y porcentaje" };
pub const pieLabelsCount: Localized = Localized { en: "Name and value", es: "Nombre y valor" };
pub const pieLabelsBoth: Localized = Localized { en: "Name, value and percent", es: "Nombre, valor y porcentaje" };

pub const meansData: Localized = Localized { en: "Data", es: "Datos" };
pub const meansColumns: Localized = Localized { en: "Samples in columns", es: "Muestras en columnas" };
pub const meansSummarized: Localized = Localized { en: "Summarized data", es: "Datos resumidos" };
pub const meansStacked: Localized = Localized { en: "Both samples in one column", es: "Ambas muestras en una columna" };
pub const meansStackedSamples: Localized = Localized { en: "Samples", es: "Muestras" };
pub const meansStackedGroups: Localized = Localized { en: "Groups", es: "Grupos" };
pub const meansStackedHint: Localized = Localized {
    en: "The column that tells the two samples apart: it must hold exactly two groups. The test is of the first group (in sorted order) minus the second.",
    es: "La columna que distingue las dos muestras: debe tener exactamente dos grupos. La prueba es del primer grupo (en orden) menos el segundo.",
};
pub const meansStackedSame: Localized = Localized {
    en: "Choose a column of groups other than the samples' column.",
    es: "Elige una columna de grupos distinta de la columna de muestras.",
};
pub const meansSamples: Localized = Localized { en: "Samples", es: "Muestras" };
pub const meansSamplesHint: Localized = Localized { en: "One test for each column.", es: "Una prueba por columna." };
pub const meansSample1: Localized = Localized { en: "Sample 1", es: "Muestra 1" };
pub const meansSample2: Localized = Localized { en: "Sample 2", es: "Muestra 2" };
pub const meansPairedHint: Localized = Localized {
    en: "The differences are sample 1 minus sample 2, row by row.",
    es: "Las diferencias son la muestra 1 menos la muestra 2, fila por fila.",
};
pub const meansSameColumns: Localized = Localized { en: "Choose two different columns.", es: "Elige dos columnas distintas." };
pub const meansDifferences: Localized = Localized { en: "Differences", es: "Diferencias" };
pub const meansSize: Localized = Localized { en: "Sample size", es: "Tamaño de la muestra" };
pub const meansMean: Localized = Localized { en: "Mean", es: "Media" };
pub const meansStdev: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const meansSigmaField: Localized = Localized { en: "Known standard deviation (σ)", es: "Desviación estándar conocida (σ)" };
pub const meansSigmaHint: Localized = Localized {
    en: "The process’s standard deviation, known from long experience rather than from these data.",
    es: "La desviación estándar del proceso, conocida por larga experiencia y no por estos datos.",
};
pub const meansHypothesizedMean: Localized = Localized { en: "Hypothesized mean", es: "Media hipotética" };
pub const meansHypothesizedHint: Localized = Localized {
    en: "Leave it empty to show only the confidence interval.",
    es: "Déjala vacía para mostrar solo el intervalo de confianza.",
};
pub const meansHypothesizedDifference: Localized = Localized { en: "Hypothesized difference", es: "Diferencia hipotética" };
pub const meansAlternative: Localized = Localized { en: "Alternative hypothesis", es: "Hipótesis alternativa" };
pub const meansNotEqual: Localized =
    Localized { en: "Not equal to the hypothesized value (≠)", es: "Distinta del valor hipotético (≠)" };
pub const meansLess: Localized = Localized { en: "Less than the hypothesized value (<)", es: "Menor que el valor hipotético (<)" };
pub const meansGreater: Localized = Localized { en: "Greater than the hypothesized value (>)", es: "Mayor que el valor hipotético (>)" };
pub const meansLevelField: Localized = Localized { en: "Confidence level (%)", es: "Nivel de confianza (%)" };
pub const meansLevelInvalid: Localized = Localized { en: "Enter a level between 1 and 99.99.", es: "Escribe un nivel entre 1 y 99,99." };
pub const meansPooledField: Localized = Localized {
    en: "Assume equal variances (pooled standard deviation)",
    es: "Suponer varianzas iguales (desviación estándar combinada)",
};

pub const basicEvent: Localized = Localized { en: "Event (optional)", es: "Evento (opcional)" };
pub const basicEventHint: Localized = Localized {
    en: "The value that counts as an event; every other value is a non-event. Empty: the largest number, or the last text in order.",
    es: "El valor que cuenta como evento; cualquier otro valor es un no evento. Vacío: el número mayor, o el último texto en orden.",
};
pub const basicProportionColumns: Localized = Localized {
    en: "Each column holds one trial per row, with at most two different values.",
    es: "Cada columna tiene un ensayo por fila, con como máximo dos valores distintos.",
};
pub const basicEvents: Localized = Localized { en: "Number of events", es: "Número de eventos" };
pub const basicTrials: Localized = Localized { en: "Number of trials", es: "Número de ensayos" };
pub const basicEventsInvalid: Localized = Localized {
    en: "Enter whole numbers: at least 1 trial, and no more events than trials.",
    es: "Escribe números enteros: al menos 1 ensayo, y no más eventos que ensayos.",
};
pub const basicTotal: Localized = Localized { en: "Total occurrences", es: "Ocurrencias totales" };
pub const basicCountsN: Localized = Localized { en: "Number of counts", es: "Número de conteos" };
pub const basicCountsInvalid: Localized = Localized {
    en: "Enter whole numbers: a total of 0 or more, and at least 1 count.",
    es: "Escribe números enteros: un total de 0 o más, y al menos 1 conteo.",
};
pub const basicPoissonColumns: Localized = Localized {
    en: "Each column holds counts of occurrences, whole numbers 0 or more.",
    es: "Cada columna tiene conteos de ocurrencias, números enteros de 0 o más.",
};
pub const basicLength: Localized = Localized { en: "Length of observation of each count", es: "Longitud de observación de cada conteo" };
pub const basicLengthHint: Localized = Localized {
    en: "The time, area or number of items each count covers; rates are per unit of it.",
    es: "El tiempo, área o número de piezas que cubre cada conteo; las tasas son por unidad de ella.",
};
pub const basicSigmaSize: Localized = Localized { en: "Sample size", es: "Tamaño de la muestra" };
pub const basicSizeInvalid: Localized = Localized { en: "Enter a whole number from 2 up.", es: "Escribe un número entero desde 2." };
pub const basicPositiveInvalid: Localized = Localized { en: "Enter a number above 0.", es: "Escribe un número mayor que 0." };
pub const basicHypProportion: Localized = Localized { en: "Hypothesized proportion (optional)", es: "Proporción hipotética (opcional)" };
pub const basicHypProportionInvalid: Localized =
    Localized { en: "Enter a proportion between 0 and 1, such as 0.05.", es: "Escribe una proporción entre 0 y 1, como 0,05." };
pub const basicHypRate: Localized = Localized { en: "Hypothesized rate (optional)", es: "Tasa hipotética (opcional)" };
pub const basicHypSigma: Localized =
    Localized { en: "Hypothesized standard deviation (optional)", es: "Desviación estándar hipotética (opcional)" };
pub const basicHypRatio: Localized = Localized {
    en: "Hypothesized ratio of standard deviations (σ₁/σ₂)",
    es: "Razón hipotética de desviaciones estándar (σ₁/σ₂)",
};
pub const basicHypDifference: Localized =
    Localized { en: "Hypothesized difference (sample 1 − sample 2)", es: "Diferencia hipotética (muestra 1 − muestra 2)" };
pub const basicDifferenceInvalid: Localized = Localized {
    en: "Enter a difference between −1 and 1; with the pooled estimate, 0.",
    es: "Escribe una diferencia entre −1 y 1; con la estimación combinada, 0.",
};
pub const basicOptionalHint: Localized =
    Localized { en: "Leave it empty for the interval alone.", es: "Déjalo vacío para obtener solo el intervalo." };
pub const basicMethod: Localized = Localized { en: "Method", es: "Método" };
pub const basicExact: Localized = Localized {
    en: "Exact (adjusted Blaker; Clopper-Pearson for a bound)",
    es: "Exacto (Blaker ajustado; Clopper-Pearson para un límite)",
};
pub const basicExactRate: Localized = Localized { en: "Exact", es: "Exacto" };
pub const basicWilson: Localized = Localized { en: "Wilson score", es: "Puntuación de Wilson" };
pub const basicAgresti: Localized = Localized { en: "Agresti-Coull", es: "Agresti-Coull" };
pub const basicNormal: Localized = Localized { en: "Normal approximation", es: "Aproximación normal" };
pub const basicPooledProportion: Localized = Localized {
    en: "Use the pooled estimate of the proportion for the test",
    es: "Usar la estimación combinada de la proporción en la prueba",
};
pub const basicPooledRate: Localized = Localized { en: "Use the pooled rate for the test", es: "Usar la tasa combinada en la prueba" };
pub const basicNormalData: Localized =
    Localized { en: "Use the F test and intervals for normal data", es: "Usar la prueba F y los intervalos para datos normales" };

pub const assocColumnsHint: Localized = Localized { en: "Every pair of the columns chosen.", es: "Cada par de las columnas elegidas." };
pub const assocTwoColumns: Localized = Localized { en: "Choose at least two columns.", es: "Elija al menos dos columnas." };
pub const assocPearson: Localized = Localized { en: "Pearson (a straight line)", es: "Pearson (una línea recta)" };
pub const assocSpearman: Localized =
    Localized { en: "Spearman (ranks: any steady rise or fall)", es: "Spearman (rangos: cualquier subida o bajada constante)" };
pub const assocCovarianceHint: Localized = Localized {
    en: "Each column against every other; the diagonal holds each one’s variance.",
    es: "Cada columna contra cada otra; la diagonal tiene la varianza de cada una.",
};
pub const outlierColumnsHint: Localized = Localized {
    en: "One test for each column. Both tests assume the other values are normal.",
    es: "Una prueba por columna. Ambas pruebas suponen que los demás valores son normales.",
};
pub const outlierMethod: Localized = Localized { en: "Test", es: "Prueba" };
pub const outlierGrubbs: Localized = Localized { en: "Grubbs’ test", es: "Prueba de Grubbs" };
pub const outlierR10: Localized = Localized { en: "Dixon’s r₁₀ (3 to 7 values)", es: "r₁₀ de Dixon (3 a 7 valores)" };
pub const outlierR11: Localized = Localized { en: "Dixon’s r₁₁ (8 to 10 values)", es: "r₁₁ de Dixon (8 a 10 valores)" };
pub const outlierR12: Localized =
    Localized { en: "Dixon’s r₁₂ (two left out at the other end)", es: "r₁₂ de Dixon (dos fuera en el otro extremo)" };
pub const outlierR20: Localized =
    Localized { en: "Dixon’s r₂₀ (two at the tested end)", es: "r₂₀ de Dixon (dos en el extremo probado)" };
pub const outlierR21: Localized = Localized { en: "Dixon’s r₂₁ (11 to 13 values)", es: "r₂₁ de Dixon (11 a 13 valores)" };
pub const outlierR22: Localized = Localized { en: "Dixon’s r₂₂ (14 to 25 values)", es: "r₂₂ de Dixon (14 a 25 valores)" };
pub const outlierMethodHint: Localized = Localized {
    en: "Dixon’s ratios suit small samples; Grubbs’ test any size from 3.",
    es: "Los cocientes de Dixon son para muestras pequeñas; la prueba de Grubbs, para cualquier tamaño desde 3.",
};
pub const outlierSide: Localized = Localized { en: "Value to test", es: "Valor a probar" };
pub const outlierEither: Localized = Localized { en: "The smallest or the largest", es: "El menor o el mayor" };
pub const outlierSmallest: Localized = Localized { en: "The smallest", es: "El menor" };
pub const outlierLargest: Localized = Localized { en: "The largest", es: "El mayor" };
pub const poissonCounts: Localized = Localized { en: "Counts", es: "Conteos" };
pub const poissonCountsHint: Localized =
    Localized { en: "Whole numbers from 0, such as defects per unit.", es: "Números enteros desde 0, como defectos por unidad." };
pub const poissonFrequencies: Localized = Localized { en: "Frequencies (optional)", es: "Frecuencias (opcional)" };
pub const poissonFrequenciesHint: Localized = Localized {
    en: "How many times each row’s count was seen; empty if each row is one observation.",
    es: "Cuántas veces se vio el conteo de cada fila; vacío si cada fila es una observación.",
};
pub const poissonSameColumns: Localized =
    Localized { en: "Choose a different column for the frequencies.", es: "Elija otra columna para las frecuencias." };
pub const poissonHistorical: Localized = Localized { en: "Historical mean (optional)", es: "Media histórica (opcional)" };
pub const poissonHistoricalHint: Localized = Localized { en: "Empty: the mean of the data.", es: "Vacío: la media de los datos." };

pub const anovaResponses: Localized = Localized { en: "Response", es: "Respuesta" };
pub const anovaResponsesHint: Localized = Localized {
    en: "With a factor, one column of measurements; without one, two or more columns, one level each.",
    es: "Con un factor, una columna de mediciones; sin él, dos o más columnas, un nivel cada una.",
};
pub const anovaOneResponse: Localized =
    Localized { en: "With a factor, choose one response column.", es: "Con un factor, elige una sola columna de respuesta." };
pub const anovaTwoColumns: Localized = Localized {
    en: "Without a factor, choose two or more columns, one level each.",
    es: "Sin un factor, elige dos o más columnas, un nivel cada una.",
};
pub const anovaFactor: Localized = Localized { en: "Factor (optional)", es: "Factor (opcional)" };
pub const anovaFactorHint: Localized = Localized {
    en: "A column naming each row’s level, such as the machine or supplier; empty when each column is a level.",
    es: "Una columna con el nivel de cada fila, como la máquina o el proveedor; vacío cuando cada columna es un nivel.",
};
pub const anovaTooManyLevels: Localized =
    Localized { en: "One-way ANOVA takes at most {max} levels.", es: "El ANOVA de un factor admite como máximo {max} niveles." };
pub const anovaEqualVariances: Localized = Localized { en: "Assume equal variances", es: "Suponer varianzas iguales" };
pub const anovaEqualVariancesHint: Localized = Localized {
    en: "Off: Welch’s test and Games-Howell’s comparisons, for levels whose spreads differ.",
    es: "Desactivado: la prueba de Welch y las comparaciones de Games-Howell, para niveles cuyas dispersiones difieren.",
};
pub const anovaComparisons: Localized = Localized { en: "Comparisons of the means", es: "Comparaciones de las medias" };
pub const anovaTukey: Localized = Localized { en: "Tukey (all pairs at once)", es: "Tukey (todos los pares a la vez)" };
pub const anovaFisher: Localized = Localized { en: "Fisher (one pair at a time)", es: "Fisher (un par a la vez)" };
pub const anovaGamesHowell: Localized =
    Localized { en: "Games-Howell (all pairs, unequal variances)", es: "Games-Howell (todos los pares, varianzas distintas)" };
pub const anovaDunnett: Localized = Localized { en: "Dunnett (each level with a control)", es: "Dunnett (cada nivel con un control)" };
pub const anovaHsu: Localized = Localized { en: "Hsu MCB (each level with the best)", es: "MCB de Hsu (cada nivel con el mejor)" };
pub const anovaControl: Localized = Localized { en: "Control level", es: "Nivel de control" };
pub const anovaControlHint: Localized = Localized {
    en: "The level the others are compared with, such as the current supplier or process.",
    es: "El nivel con el que se comparan los demás, como el proveedor o el proceso actual.",
};
pub const anovaControlLooks: Localized = Localized { en: "Look for levels", es: "Buscar niveles" };
pub const anovaAnyDifference: Localized = Localized { en: "Different from the control", es: "Distintos del control" };
pub const anovaAboveControl: Localized = Localized { en: "Higher than the control", es: "Mayores que el control" };
pub const anovaBelowControl: Localized = Localized { en: "Lower than the control", es: "Menores que el control" };
pub const anovaBest: Localized = Localized { en: "The best mean is", es: "La mejor media es" };
pub const anovaBestLargest: Localized = Localized { en: "The largest", es: "La más grande" };
pub const anovaBestSmallest: Localized = Localized { en: "The smallest", es: "La más pequeña" };

pub const evTooManyLevels: Localized = Localized {
    en: "The test for equal variances takes at most {max} levels.",
    es: "La prueba de varianzas iguales admite como máximo {max} niveles.",
};
pub const evNormal: Localized = Localized { en: "Assume normal data", es: "Suponer datos normales" };
pub const evNormalHint: Localized = Localized {
    en: "On: Bartlett’s test (the F test for two levels) and chi-square intervals. Off: the multiple comparisons test and Bonett’s intervals, for any shape.",
    es: "Activado: la prueba de Bartlett (la prueba F con dos niveles) y los intervalos de chi-cuadrada. Desactivado: la prueba de comparaciones múltiples y los intervalos de Bonett, para cualquier forma.",
};

pub const fpResponses: Localized = Localized { en: "Responses", es: "Respuestas" };
pub const fpResponsesHint: Localized =
    Localized { en: "The measurements to average; a plot for each.", es: "Las mediciones a promediar; una gráfica por cada una." };
pub const fpFactors: Localized = Localized { en: "Factors", es: "Factores" };
pub const fpFactorsHintMain: Localized = Localized {
    en: "1 to {max} columns, such as the settings of an experiment; each different value is a level.",
    es: "De 1 a {max} columnas, como los ajustes de un experimento; cada valor distinto es un nivel.",
};
pub const fpFactorsHintPairs: Localized = Localized {
    en: "2 to {max} columns, such as the settings of an experiment; a panel for each pair of them.",
    es: "De 2 a {max} columnas, como los ajustes de un experimento; un panel por cada par de ellas.",
};
pub const fpTooManyFactors: Localized = Localized { en: "Choose at most {max} factors.", es: "Elige como máximo {max} factores." };
pub const fpTwoFactors: Localized = Localized { en: "Choose at least 2 factors.", es: "Elige al menos 2 factores." };
pub const fpTooManyLevels: Localized = Localized {
    en: "{name} has {count} levels; a factor may have at most {max}.",
    es: "{name} tiene {count} niveles; un factor puede tener como máximo {max}.",
};
pub const fpFull: Localized = Localized { en: "Draw each pair both ways round", es: "Dibujar cada par en ambos sentidos" };
pub const fpFullHint: Localized = Localized {
    en: "Also puts the second factor along the bottom, with a line for each level of the first.",
    es: "También pone el segundo factor abajo, con una línea por cada nivel del primero.",
};

pub const anomDistribution: Localized = Localized { en: "Distribution of the data", es: "Distribución de los datos" };
pub const anomNormal: Localized = Localized { en: "Normal (measurements)", es: "Normal (mediciones)" };
pub const anomBinomial: Localized =
    Localized { en: "Binomial (defectives in samples of one size)", es: "Binomial (defectuosos en muestras de un tamaño)" };
pub const anomPoisson: Localized = Localized { en: "Poisson (defects counted per sample)", es: "Poisson (defectos contados por muestra)" };
pub const anomResponse: Localized = Localized { en: "Response", es: "Respuesta" };
pub const anomCounts: Localized = Localized { en: "Counts", es: "Conteos" };
pub const anomCountsHint: Localized = Localized {
    en: "One row per sample: its number of defectives (binomial) or of defects (Poisson).",
    es: "Una fila por muestra: su número de defectuosos (binomial) o de defectos (Poisson).",
};
pub const anomFactor: Localized = Localized { en: "Factor", es: "Factor" };
pub const anomFactorHint: Localized = Localized {
    en: "A column naming each row’s level, such as the machine or supplier.",
    es: "Una columna con el nivel de cada fila, como la máquina o el proveedor.",
};
pub const anomFactor2: Localized = Localized { en: "Second factor (optional)", es: "Segundo factor (opcional)" };
pub const anomFactor2Hint: Localized = Localized {
    en: "With two factors, every combination of their levels needs the same number of values.",
    es: "Con dos factores, cada combinación de sus niveles necesita el mismo número de valores.",
};
pub const anomTooMany: Localized = Localized {
    en: "Analysis of means takes at most {max} levels or combinations.",
    es: "El análisis de medias admite como máximo {max} niveles o combinaciones.",
};
pub const anomSize: Localized = Localized { en: "Sample size", es: "Tamaño de muestra" };
pub const anomSizeHint: Localized = Localized { en: "How many items each sample has.", es: "Cuántos artículos tiene cada muestra." };
pub const anomSizeInvalid: Localized = Localized { en: "Enter a whole number, at least 1.", es: "Escribe un número entero, al menos 1." };
pub const anomAlpha: Localized = Localized { en: "Significance level (α)", es: "Nivel de significancia (α)" };
pub const anomAlphaInvalid: Localized =
    Localized { en: "Enter a number from 0.000001 to 0.5.", es: "Escribe un número de 0.000001 a 0.5." };

pub const gageWsParts: Localized = Localized { en: "Number of parts", es: "Número de piezas" };
pub const gageWsPartsHint: Localized = Localized {
    en: "Parts that cover the range the process makes, numbered 1, 2, 3 and on; usually 10.",
    es: "Piezas que cubran el rango que hace el proceso, numeradas 1, 2, 3 y así; por lo común 10.",
};
pub const gageWsOperators: Localized = Localized { en: "Number of operators", es: "Número de operadores" };
pub const gageWsTrials: Localized = Localized { en: "Number of trials", es: "Número de ensayos" };
pub const gageWsTrialsHint: Localized = Localized {
    en: "How many times each operator measures each part; usually 2 or 3.",
    es: "Cuántas veces mide cada operador cada pieza; por lo común 2 o 3.",
};
pub const gageWsNames: Localized = Localized { en: "Operators' names (optional)", es: "Nombres de los operadores (opcional)" };
pub const gageWsNamesHint: Localized = Localized {
    en: "Separated by commas; left empty, the operators are A, B, C and on.",
    es: "Separados por comas; si lo dejas vacío, los operadores son A, B, C y así.",
};
pub const gageWsNamesCount: Localized =
    Localized { en: "Give {count} names, one for each operator, or none.", es: "Escribe {count} nombres, uno por operador, o ninguno." };
pub const gageWsMeasurement: Localized = Localized { en: "Name of the readings' column", es: "Nombre de la columna de lecturas" };
pub const gageWsMeasurementDefault: Localized = Localized { en: "Measurement", es: "Medición" };
pub const gageWsOrder: Localized = Localized { en: "Run order", es: "Orden de las corridas" };
pub const gageWsWithin: Localized =
    Localized { en: "Shuffle the parts within each operator and trial", es: "Barajar las piezas dentro de cada operador y ensayo" };
pub const gageWsAll: Localized = Localized { en: "Shuffle every run", es: "Barajar todas las corridas" };
pub const gageWsStandard: Localized =
    Localized { en: "Keep the standard order (no shuffling)", es: "Mantener el orden estándar (sin barajar)" };
pub const gageWsSizeInvalid: Localized = Localized {
    en: "Give at least 2 parts, 1 operator and 1 trial (at most {parts} parts, {operators} operators, {trials} trials and {runs} runs).",
    es: "Indica al menos 2 piezas, 1 operador y 1 ensayo (como máximo {parts} piezas, {operators} operadores, {trials} ensayos y {runs} corridas).",
};
pub const gageWsPreview: Localized = Localized { en: "{runs} runs. The first: {first}", es: "{runs} corridas. Las primeras: {first}" };
pub const gageWsPreviewRun: Localized =
    Localized { en: "{operator} measures part {part} (trial {trial})", es: "{operator} mide la pieza {part} (ensayo {trial})" };
pub const gageWsColumnRun: Localized = Localized { en: "Run order", es: "Orden de corrida" };
pub const gageWsColumnStandard: Localized = Localized { en: "Std order", es: "Orden estándar" };
pub const gageWsColumnPart: Localized = Localized { en: "Part", es: "Pieza" };
pub const gageWsColumnOperator: Localized = Localized { en: "Operator", es: "Operador" };
pub const gageWsColumnTrial: Localized = Localized { en: "Trial", es: "Ensayo" };
pub const gageWsLog: Localized = Localized {
    en: "Created a gage R&R study worksheet: {parts} parts × {operators} operators × {trials} trials, {runs} runs in columns {first} to {last} (seed {seed}).",
    es: "Se creó la hoja de un estudio R&R: {parts} piezas × {operators} operadores × {trials} ensayos, {runs} corridas en las columnas {first} a {last} (semilla {seed}).",
};
pub const gagePart: Localized = Localized { en: "Parts", es: "Piezas" };
pub const gagePartHint: Localized = Localized {
    en: "The column naming the part each reading is of; every part measured the same number of times by each operator.",
    es: "La columna que nombra la pieza de cada lectura; cada pieza medida el mismo número de veces por cada operador.",
};
pub const gageRunPartHint: Localized = Localized {
    en: "The column naming the part each reading is of; the readings plot by part, each operator's in the order of the rows.",
    es: "La columna que nombra la pieza de cada lectura; las lecturas se grafican por pieza, las de cada operador en el orden de las filas.",
};
pub const gageOperator: Localized = Localized { en: "Operators (optional)", es: "Operadores (opcional)" };
pub const gageOperatorHint: Localized = Localized {
    en: "The column naming who took each reading; leave it empty when one person took them all.",
    es: "La columna que nombra quién tomó cada lectura; déjala vacía cuando una sola persona las tomó todas.",
};
pub const gagePartNestedHint: Localized = Localized {
    en: "The column naming the part each reading is of; each operator measures parts of their own, the same number each, each the same number of times.",
    es: "La columna que nombra la pieza de cada lectura; cada operador mide piezas propias, el mismo número cada uno, cada una el mismo número de veces.",
};
pub const gageOperatorNested: Localized = Localized { en: "Operators", es: "Operadores" };
pub const gageOperatorNestedHint: Localized = Localized {
    en: "The column naming who took each reading; a part name under two operators counts as two parts.",
    es: "La columna que nombra quién tomó cada lectura; un nombre de pieza con dos operadores cuenta como dos piezas.",
};
pub const empOperatorHint: Localized = Localized {
    en: "The column naming who took each reading; 2 or more operators, each measuring every part 2 or more times.",
    es: "La columna que nombra quién tomó cada lectura; 2 o más operadores, cada uno midiendo cada pieza 2 o más veces.",
};
pub const empDecision: Localized = Localized {
    en: "Chance of a false alarm on the decision charts (α)",
    es: "Probabilidad de una falsa alarma en las gráficas de decisión (α)",
};
pub const empDecisionHint: Localized = Localized {
    en: "For the analysis of main effects (do the operators read alike?) and of mean ranges (do they repeat alike?).",
    es: "Para el análisis de efectos principales (¿los operadores leen igual?) y de rangos medios (¿se repiten igual?).",
};
pub const empIncrement: Localized = Localized { en: "Measurement increment (optional)", es: "Incremento de medición (opcional)" };
pub const empIncrementHint: Localized = Localized {
    en: "The step the readings are recorded in, such as 0.001; leave it empty to take it from the data's decimals.",
    es: "El paso en que se registran las lecturas, como 0.001; déjalo vacío para tomarlo de los decimales de los datos.",
};
pub const gageMeasurement: Localized = Localized { en: "Measurement data", es: "Datos de medición" };
pub const gageMethod: Localized = Localized { en: "Method", es: "Método" };
pub const gageAnova: Localized =
    Localized { en: "ANOVA (with the part × operator interaction)", es: "ANOVA (con la interacción pieza × operador)" };
pub const gageXbarR: Localized = Localized { en: "Xbar and R (from the ranges)", es: "Xbarra y R (a partir de los rangos)" };
pub const gageXbarRNeedsOperator: Localized =
    Localized { en: "The Xbar and R method needs an operator column.", es: "El método de Xbarra y R necesita una columna de operadores." };
pub const gageAlpha: Localized =
    Localized { en: "Significance level to remove the interaction (α)", es: "Nivel de significancia para quitar la interacción (α)" };
pub const gageAlphaInvalid: Localized =
    Localized { en: "Enter a number from 0.000001 to 0.5.", es: "Escribe un número de 0.000001 a 0.5." };
pub const gageMultiplier: Localized =
    Localized { en: "Study variation (number of standard deviations)", es: "Variación del estudio (número de desviaciones estándar)" };
pub const gageMultiplierHint: Localized = Localized {
    en: "6 covers 99.73% of a normal spread; 5.15 covers 99%.",
    es: "6 cubre el 99.73% de una dispersión normal; 5.15 cubre el 99%.",
};
pub const gageSpecs: Localized = Localized { en: "Specification (optional)", es: "Especificación (opcional)" };
pub const gageLower: Localized = Localized { en: "Lower specification limit", es: "Límite inferior de especificación" };
pub const gageUpper: Localized = Localized { en: "Upper specification limit", es: "Límite superior de especificación" };
pub const gageTolerance: Localized =
    Localized { en: "Or the tolerance's width (upper minus lower)", es: "O el ancho de la tolerancia (superior menos inferior)" };
pub const gageSpecsHint: Localized = Localized {
    en: "Give the limits, one of them, or the tolerance's width, for %Tolerance.",
    es: "Da los límites, uno de ellos o el ancho de la tolerancia, para el %Tolerancia.",
};
pub const gageSpecsOrder: Localized =
    Localized { en: "The upper limit must be above the lower one.", es: "El límite superior debe estar por encima del inferior." };
pub const gageToleranceAndLimits: Localized =
    Localized { en: "Give the limits or the tolerance's width, not both.", es: "Da los límites o el ancho de la tolerancia, no ambos." };
pub const gageHistorical: Localized =
    Localized { en: "Historical standard deviation (optional)", es: "Desviación estándar histórica (opcional)" };
pub const gageHistoricalHint: Localized = Localized {
    en: "The process's standard deviation from past data; it then sets the total variation.",
    es: "La desviación estándar del proceso según datos pasados; entonces fija la variación total.",
};
pub const gageNumberInvalid: Localized = Localized { en: "Enter a number.", es: "Escribe un número." };
pub const gagePositive: Localized = Localized { en: "Enter a number above 0.", es: "Escribe un número mayor que 0." };
pub const gageLinReference: Localized = Localized { en: "Reference values", es: "Valores de referencia" };
pub const gageLinReferenceHint: Localized = Localized {
    en: "Each reading's true value, from a more precise measurement; ideally 5 or more parts across the gage's range.",
    es: "El valor verdadero de cada lectura, de una medición más precisa; idealmente 5 o más piezas a lo largo del rango del instrumento.",
};
pub const gageLinReadings: Localized = Localized { en: "Readings", es: "Lecturas" };
pub const gageLinReadingsHint: Localized = Localized {
    en: "The gage's reading of each part, beside its reference value.",
    es: "La lectura del instrumento de cada pieza, junto a su valor de referencia.",
};
pub const gageVariation: Localized = Localized { en: "Process variation (optional)", es: "Variación del proceso (opcional)" };
pub const gageVariationHint: Localized = Localized {
    en: "6 standard deviations of the process, for %Linearity and %Bias.",
    es: "6 desviaciones estándar del proceso, para el %Linealidad y el %Sesgo.",
};
pub const gageLinMethod: Localized = Localized { en: "Repeatability for the bias tests", es: "Repetibilidad para las pruebas del sesgo" };
pub const gageLinMethodRange: Localized = Localized {
    en: "Sample range (each range over d₂*, as the AIAG manual)",
    es: "Rango muestral (cada rango entre d₂*, como el manual de AIAG)",
};
pub const gageLinMethodSd: Localized = Localized { en: "Sample standard deviation", es: "Desviación estándar muestral" };
pub const gageT1Readings: Localized = Localized { en: "Readings of the reference part", es: "Lecturas de la pieza de referencia" };
pub const gageT1ReadingsHint: Localized = Localized {
    en: "One reference part measured many times in a row (25 to 50 is usual).",
    es: "Una pieza de referencia medida muchas veces seguidas (25 a 50 es lo usual).",
};
pub const gageT1Reference: Localized = Localized { en: "Reference value", es: "Valor de referencia" };
pub const gageT1ReferenceHint: Localized = Localized { en: "The part's true value.", es: "El valor verdadero de la pieza." };
pub const gageT1Specs: Localized = Localized { en: "Tolerance", es: "Tolerancia" };
pub const gageT1SpecsHint: Localized =
    Localized { en: "Give both limits or the tolerance's width.", es: "Da ambos límites o el ancho de la tolerancia." };
pub const gageT1NeedsTolerance: Localized =
    Localized { en: "Give both limits or the tolerance's width.", es: "Da ambos límites o el ancho de la tolerancia." };
pub const gageT1Percent: Localized = Localized { en: "Share of the tolerance, percent (K)", es: "Parte de la tolerancia, porcentaje (K)" };
pub const gageT1PercentHint: Localized = Localized {
    en: "20 is usual; Cg and Cgk compare the gage's spread with this share.",
    es: "20 es lo usual; Cg y Cgk comparan la dispersión del instrumento con esta parte.",
};
pub const gageT1PercentInvalid: Localized =
    Localized { en: "Enter a number above 0 and at most 100.", es: "Escribe un número mayor que 0 y de a lo más 100." };
pub const gageT1Multiplier: Localized = Localized {
    en: "Gage spread (number of standard deviations, L)",
    es: "Dispersión del instrumento (número de desviaciones estándar, L)",
};
pub const gageT1MultiplierHint: Localized =
    Localized { en: "6 is usual; some company rules take 4.", es: "6 es lo usual; algunas reglas de empresa toman 4." };
pub const gageT1Resolution: Localized = Localized { en: "Resolution (optional)", es: "Resolución (opcional)" };
pub const gageT1ResolutionHint: Localized =
    Localized { en: "The gage's smallest step, for %Resolution.", es: "El paso más pequeño del instrumento, para el %Resolución." };

pub const gageAgData: Localized = Localized { en: "Data", es: "Datos" };
pub const gageAgSummarized: Localized =
    Localized { en: "Acceptances of each part, one row a part", es: "Aceptaciones de cada pieza, una fila por pieza" };
pub const gageAgRaw: Localized =
    Localized { en: "Each check's answer, one row a check", es: "La respuesta de cada revisión, una fila por revisión" };
pub const gageAgReference: Localized = Localized { en: "Reference values", es: "Valores de referencia" };
pub const gageAgReferenceHint: Localized = Localized {
    en: "Each part's true value, from a more precise measurement.",
    es: "El valor verdadero de cada pieza, de una medición más precisa.",
};
pub const gageAgCounts: Localized = Localized { en: "Acceptances", es: "Aceptaciones" };
pub const gageAgCountsHint: Localized =
    Localized { en: "How many times the gauge accepted each part.", es: "Cuántas veces el calibre aceptó cada pieza." };
pub const gageAgAnswers: Localized = Localized { en: "Answers", es: "Respuestas" };
pub const gageAgAnswersHint: Localized = Localized {
    en: "Two answers, such as Accept and Reject; a part's rows give its checks.",
    es: "Dos respuestas, como Acepta y Rechaza; las filas de una pieza dan sus revisiones.",
};
pub const gageAgTrials: Localized = Localized { en: "Checks of each part", es: "Revisiones de cada pieza" };
pub const gageAgTrialsHint: Localized =
    Localized { en: "20 is usual, as the AIAG test needs.", es: "20 es lo usual, como lo necesita la prueba AIAG." };
pub const gageAgTrialsInvalid: Localized =
    Localized { en: "Enter a whole number of 1 or more.", es: "Escribe un número entero de 1 o más." };
pub const gageAgAccept: Localized = Localized { en: "Answer that means accepted", es: "Respuesta que significa aceptada" };
pub const gageAgAcceptHint: Localized =
    Localized { en: "Written as in the column; capitals do not matter.", es: "Escrita como en la columna; las mayúsculas no importan." };
pub const gageAgAcceptMissing: Localized =
    Localized { en: "Enter the answer that means accepted.", es: "Escribe la respuesta que significa aceptada." };
pub const gageAgSide: Localized = Localized { en: "The gauge checks the", es: "El calibre revisa el" };
pub const gageAgLowerSide: Localized = Localized { en: "Lower limit", es: "Límite inferior" };
pub const gageAgUpperSide: Localized = Localized { en: "Upper limit", es: "Límite superior" };
pub const gageAgLimit: Localized = Localized { en: "Specification limit", es: "Límite de especificación" };
pub const gageAgLimitHint: Localized =
    Localized { en: "The limit the gauge accepts or rejects parts at.", es: "El límite en que el calibre acepta o rechaza piezas." };
pub const gageAgMethod: Localized = Localized { en: "Test of the bias", es: "Prueba del sesgo" };
pub const gageAgAiag: Localized = Localized { en: "AIAG (20 checks of 8 parts)", es: "AIAG (20 revisiones de 8 piezas)" };
pub const gageAgRegression: Localized = Localized { en: "Regression", es: "Regresión" };
pub const agreeRating: Localized = Localized { en: "Ratings", es: "Calificaciones" };
pub const agreeRatingHint: Localized = Localized {
    en: "Each rating, one row a rating: text or numbers, such as pass and fail or a grade.",
    es: "Cada calificación, una fila por calificación: texto o números, como pasa y rechaza o un grado.",
};
pub const agreeSample: Localized = Localized { en: "Samples", es: "Muestras" };
pub const agreeSampleHint: Localized = Localized {
    en: "The column naming the sample (part, item) each rating is of.",
    es: "La columna que nombra la muestra (pieza, artículo) de cada calificación.",
};
pub const agreeAppraiser: Localized = Localized { en: "Appraisers", es: "Evaluadores" };
pub const agreeAppraiserHint: Localized = Localized {
    en: "Who gave each rating; each appraiser rates every sample the same number of times.",
    es: "Quién dio cada calificación; cada evaluador califica cada muestra el mismo número de veces.",
};
pub const agreeStandard: Localized = Localized { en: "Known standard (optional)", es: "Estándar conocido (opcional)" };
pub const agreeStandardHint: Localized = Localized {
    en: "Each sample's correct rating, the same on every row of a sample; leave it empty if no one knows it.",
    es: "La calificación correcta de cada muestra, la misma en cada fila de una muestra; déjala vacía si nadie la conoce.",
};
pub const agreeOrdered: Localized = Localized {
    en: "The categories are ordered (grades), so add Kendall's coefficients",
    es: "Las categorías tienen orden (grados), así que agrega los coeficientes de Kendall",
};
pub const tablesVariables: Localized = Localized { en: "Variables", es: "Variables" };
pub const tablesVariablesHint: Localized = Localized {
    en: "Columns of categories, text or numbers; each is tallied on its own.",
    es: "Columnas de categorías, texto o números; cada una se cuenta por separado.",
};
pub const tablesPercents: Localized = Localized { en: "Show percents", es: "Mostrar porcentajes" };
pub const tablesCumulative: Localized =
    Localized { en: "Show cumulative counts and percents", es: "Mostrar conteos y porcentajes acumulados" };
pub const tablesRows: Localized = Localized { en: "For rows", es: "Para filas" };
pub const tablesRowsHint: Localized =
    Localized { en: "A column of categories, such as the defect type.", es: "Una columna de categorías, como el tipo de defecto." };
pub const tablesColumns: Localized = Localized { en: "For columns", es: "Para columnas" };
pub const tablesColumnsHint: Localized =
    Localized { en: "A second column of categories, such as the shift.", es: "Una segunda columna de categorías, como el turno." };
pub const tablesFrequencies: Localized = Localized { en: "Frequencies (optional)", es: "Frecuencias (opcional)" };
pub const tablesFrequenciesHint: Localized = Localized {
    en: "How many times each row was seen. None: each row counts once.",
    es: "Cuántas veces se vio cada fila. Ninguna: cada fila cuenta una vez.",
};
pub const tablesSame: Localized = Localized { en: "Choose three different columns.", es: "Elige tres columnas distintas." };
pub const tablesTooManyLevels: Localized = Localized {
    en: "{name} has {count} categories; a cross tabulation takes at most {max}.",
    es: "{name} tiene {count} categorías; una tabulación cruzada admite como máximo {max}.",
};
pub const tablesTooManyCells: Localized = Localized {
    en: "The table would have {count} cells; it can have at most {max}.",
    es: "La tabla tendría {count} celdas; puede tener como máximo {max}.",
};
pub const tablesShowPercents: Localized = Localized { en: "Percents", es: "Porcentajes" };
pub const tablesPercentsNone: Localized = Localized { en: "None", es: "Ninguno" };
pub const tablesPercentsRow: Localized = Localized { en: "Of each row", es: "De cada fila" };
pub const tablesPercentsColumn: Localized = Localized { en: "Of each column", es: "De cada columna" };
pub const tablesPercentsTotal: Localized = Localized { en: "Of the total", es: "Del total" };
pub const tablesExpected: Localized = Localized { en: "Show expected counts", es: "Mostrar conteos esperados" };
pub const tablesContributions: Localized =
    Localized { en: "Show each cell’s contribution to chi-square", es: "Mostrar la contribución de cada celda a chi-cuadrada" };
pub const tablesResiduals: Localized =
    Localized { en: "Show standardized and adjusted residuals", es: "Mostrar residuos estandarizados y ajustados" };
pub const tablesFitData: Localized = Localized { en: "The data", es: "Los datos" };
pub const tablesFitSummarized: Localized =
    Localized { en: "Observed counts, one category a row", es: "Conteos observados, una categoría por fila" };
pub const tablesFitRaw: Localized =
    Localized { en: "A column of categories, one item a row", es: "Una columna de categorías, un artículo por fila" };
pub const tablesObserved: Localized = Localized { en: "Observed counts", es: "Conteos observados" };
pub const tablesCategories: Localized = Localized { en: "Categories", es: "Categorías" };
pub const tablesNames: Localized = Localized { en: "Category names (optional)", es: "Nombres de las categorías (opcional)" };
pub const tablesNamesHint: Localized =
    Localized { en: "None: the categories are numbered by row.", es: "Ninguna: las categorías se numeran por fila." };
pub const tablesTest: Localized = Localized { en: "Test proportions", es: "Proporciones de prueba" };
pub const tablesTestEqual: Localized = Localized { en: "Equal", es: "Iguales" };
pub const tablesTestSpecific: Localized =
    Localized { en: "Specific proportions (adding up to 1)", es: "Proporciones específicas (que suman 1)" };
pub const tablesTestHistorical: Localized =
    Localized { en: "In proportion to historical counts", es: "En proporción a conteos históricos" };
pub const tablesProportions: Localized = Localized { en: "Proportions or historical counts", es: "Proporciones o conteos históricos" };
pub const tablesProportionsHint: Localized =
    Localized { en: "One value for each category, in the same order.", es: "Un valor por cada categoría, en el mismo orden." };
pub const tablesProportionsNeeded: Localized =
    Localized { en: "Choose the column of test proportions.", es: "Elige la columna de proporciones de prueba." };

pub const npHypothesizedMedian: Localized = Localized { en: "Hypothesized median", es: "Mediana hipotética" };
pub const npMannWhitneyHint: Localized = Localized {
    en: "The difference is sample 1 minus sample 2, estimated by the median of every pair’s difference.",
    es: "La diferencia es la muestra 1 menos la muestra 2, estimada por la mediana de la diferencia de cada par.",
};
pub const npResponse: Localized = Localized { en: "Response", es: "Respuesta" };
pub const npResponseHint: Localized = Localized { en: "One column of measurements.", es: "Una columna de mediciones." };
pub const npFactor: Localized = Localized { en: "Factor", es: "Factor" };
pub const npFactorHint: Localized = Localized {
    en: "A column naming each row’s level, such as the machine or supplier.",
    es: "Una columna con el nivel de cada fila, como la máquina o el proveedor.",
};
pub const npTreatment: Localized = Localized { en: "Treatment", es: "Tratamiento" };
pub const npTreatmentHint: Localized = Localized {
    en: "A column naming each row’s treatment, the levels compared.",
    es: "Una columna con el tratamiento de cada fila, los niveles que se comparan.",
};
pub const npBlock: Localized = Localized { en: "Blocks", es: "Bloques" };
pub const npBlockHint: Localized = Localized {
    en: "A column naming each row’s block, such as the day or the operator; each block gives one value for each treatment.",
    es: "Una columna con el bloque de cada fila, como el día o el operador; cada bloque da un valor por tratamiento.",
};
pub const npAbove: Localized =
    Localized { en: "Count runs above and below (optional)", es: "Contar corridas por encima y por debajo de (opcional)" };
pub const npAboveHint: Localized =
    Localized { en: "Leave it empty to use each column’s mean.", es: "Déjalo vacío para usar la media de cada columna." };

pub const eqSample: Localized = Localized { en: "Sample", es: "Muestra" };
pub const eqTestColumn: Localized = Localized { en: "Test sample", es: "Muestra de prueba" };
pub const eqReferenceColumn: Localized = Localized { en: "Reference sample", es: "Muestra de referencia" };
pub const eqPairedHint: Localized = Localized {
    en: "The same items, row by row; the differences are test minus reference.",
    es: "Las mismas piezas, fila por fila; las diferencias son prueba menos referencia.",
};
pub const eqTarget: Localized = Localized { en: "Target", es: "Objetivo" };
pub const eqTargetHint: Localized = Localized {
    en: "The value the mean should match; the limits are on the mean minus the target.",
    es: "El valor con el que debe coincidir la media; los límites son sobre la media menos el objetivo.",
};
pub const eqMultiply: Localized =
    Localized { en: "Limits are multiples of the target (0.05 for 5%)", es: "Los límites son múltiplos del objetivo (0.05 para 5%)" };
pub const eqTargetPositive: Localized = Localized {
    en: "Multiples of the target need a target above 0.",
    es: "Los múltiplos del objetivo necesitan un objetivo mayor que 0.",
};
pub const eqForm: Localized = Localized { en: "What to compare", es: "Qué comparar" };
pub const eqFormDifference: Localized = Localized { en: "Difference (test − reference)", es: "Diferencia (prueba − referencia)" };
pub const eqFormRatio: Localized = Localized { en: "Ratio (test / reference)", es: "Cociente (prueba / referencia)" };
pub const eqFormLog: Localized = Localized {
    en: "Ratio by log transformation (geometric means)",
    es: "Cociente por transformación logarítmica (medias geométricas)",
};
pub const eqLogNeedsData: Localized = Localized {
    en: "A ratio by log transformation needs the data, not their summary.",
    es: "Un cociente por transformación logarítmica necesita los datos, no su resumen.",
};
pub const eqHypothesis: Localized = Localized { en: "Alternative hypothesis", es: "Hipótesis alternativa" };
pub const eqBetween: Localized =
    Localized { en: "Between the lower and upper limits (equivalence)", es: "Entre los límites inferior y superior (equivalencia)" };
pub const eqGreater: Localized =
    Localized { en: "Above the lower limit (noninferiority)", es: "Arriba del límite inferior (no inferioridad)" };
pub const eqLess: Localized =
    Localized { en: "Below the upper limit (nonsuperiority)", es: "Debajo del límite superior (no superioridad)" };
pub const eqLower: Localized = Localized { en: "Lower limit", es: "Límite inferior" };
pub const eqUpper: Localized = Localized { en: "Upper limit", es: "Límite superior" };
pub const eqLimitsHint: Localized = Localized {
    en: "How far from the reference still counts as the same, decided before looking at the data.",
    es: "Qué tan lejos de la referencia aún cuenta como igual, decidido antes de ver los datos.",
};
pub const eqRatioLimitsHint: Localized =
    Localized { en: "For a ratio, limits such as 0.8 and 1.25.", es: "Para un cociente, límites como 0.8 y 1.25." };
pub const eqLimitsOrder: Localized =
    Localized { en: "The lower limit must be below the upper limit.", es: "El límite inferior debe estar debajo del superior." };
pub const eqLimitPositive: Localized =
    Localized { en: "A ratio's limits must be above 0.", es: "Los límites de un cociente deben ser mayores que 0." };
pub const eqLevelInvalid: Localized = Localized { en: "Enter a level from 60 to 99.99.", es: "Escribe un nivel de 60 a 99.99." };
pub const eqSubject: Localized = Localized { en: "Subjects", es: "Sujetos" };
pub const eqSubjectHint: Localized = Localized {
    en: "A column naming each row's subject; each subject has one value in each period.",
    es: "Una columna con el sujeto de cada fila; cada sujeto tiene un valor en cada periodo.",
};
pub const eqPeriod: Localized = Localized { en: "Period", es: "Periodo" };
pub const eqPeriodHint: Localized = Localized {
    en: "A column with two values, the first and the second period.",
    es: "Una columna con dos valores, el primer y el segundo periodo.",
};
pub const eqTreatment: Localized = Localized { en: "Treatment", es: "Tratamiento" };
pub const eqTreatmentHint: Localized = Localized {
    en: "A column with two values, the test and the reference treatment.",
    es: "Una columna con dos valores, el tratamiento de prueba y el de referencia.",
};
pub const eqTestLevel: Localized = Localized { en: "Test treatment", es: "Tratamiento de prueba" };
pub const eqTestLevelHint: Localized =
    Localized { en: "One of {values}; the other is the reference.", es: "Uno de {values}; el otro es la referencia." };
pub const eqTestLevelInvalid: Localized =
    Localized { en: "The treatment column has no value {value}.", es: "La columna de tratamientos no tiene el valor {value}." };
pub const eqDifferent: Localized = Localized { en: "Choose four different columns.", es: "Elige cuatro columnas distintas." };

pub const pwSizes: Localized = Localized { en: "Sample sizes", es: "Tamaños de muestra" };
pub const pwSizesEach: Localized = Localized { en: "Sample sizes (each group)", es: "Tamaños de muestra (de cada grupo)" };
pub const pwDifferences: Localized = Localized { en: "Differences", es: "Diferencias" };
pub const pwDifferencesHint: Localized = Localized {
    en: "The true mean minus the hypothesized one, in the measurement’s units.",
    es: "La media verdadera menos la hipotética, en las unidades de la medición.",
};
pub const pwDifferencesTwoHint: Localized = Localized {
    en: "The first group’s mean minus the second’s, in the measurement’s units.",
    es: "La media del primer grupo menos la del segundo, en las unidades de la medición.",
};
pub const pwDifferencesPairedHint: Localized = Localized {
    en: "The mean of the paired differences, in the measurement’s units.",
    es: "La media de las diferencias pareadas, en las unidades de la medición.",
};
pub const pwLargest: Localized = Localized { en: "Largest differences between means", es: "Mayores diferencias entre medias" };
pub const pwLargestHint: Localized = Localized {
    en: "The largest difference between two level means that matters.",
    es: "La mayor diferencia entre dos medias de nivel que importa.",
};
pub const pwProportions: Localized = Localized { en: "Comparison proportions", es: "Proporciones de comparación" };
pub const pwProportionsHint: Localized = Localized {
    en: "The true proportions to detect, such as 0.035.",
    es: "Las proporciones verdaderas que se quieren detectar, como 0.035.",
};
pub const pwProportions1: Localized = Localized { en: "First group’s proportions", es: "Proporciones del primer grupo" };
pub const pwProportions1Hint: Localized = Localized {
    en: "The first group’s proportions to detect against the second’s, such as 0.045.",
    es: "Las proporciones del primer grupo que se quieren detectar frente a la del segundo, como 0.045.",
};
pub const pwRatiosSd: Localized = Localized { en: "Ratios of standard deviations", es: "Cocientes de desviaciones estándar" };
pub const pwRatiosVar: Localized = Localized { en: "Ratios of variances", es: "Cocientes de varianzas" };
pub const pwRatioOneHint: Localized =
    Localized { en: "The true value over the hypothesized one, such as 1.5.", es: "El valor verdadero entre el hipotético, como 1.5." };
pub const pwRatioTwoHint: Localized =
    Localized { en: "The first group’s over the second’s, such as 1.5.", es: "El del primer grupo entre el del segundo, como 1.5." };
pub const pwPowers: Localized = Localized { en: "Power values", es: "Valores de potencia" };
pub const pwPowersHint: Localized =
    Localized { en: "The chance of finding the effect, such as 0.9.", es: "La probabilidad de encontrar el efecto, como 0.9." };
pub const pwTwoOfThree: Localized = Localized {
    en: "Fill in two of sample sizes, effects and power values, separated by spaces; StatLab works out the third.",
    es: "Llena dos de tamaños de muestra, efectos y valores de potencia, separados por espacios; StatLab calcula el tercero.",
};
pub const pwListInvalid: Localized = Localized { en: "Enter numbers separated by spaces.", es: "Escribe números separados por espacios." };
pub const pwTooMany: Localized = Localized { en: "Enter at most 100 values.", es: "Escribe 100 valores como máximo." };
pub const pwSizeInvalid1: Localized =
    Localized { en: "Enter whole numbers from 1 to 1,000,000,000.", es: "Escribe números enteros de 1 a 1,000,000,000." };
pub const pwSizeInvalid2: Localized =
    Localized { en: "Enter whole numbers from 2 to 1,000,000,000.", es: "Escribe números enteros de 2 a 1,000,000,000." };
pub const pwPowerInvalid: Localized =
    Localized { en: "Enter power values between 0 and 1, such as 0.9.", es: "Escribe valores de potencia entre 0 y 1, como 0.9." };
pub const pwProportionInvalid: Localized = Localized { en: "Enter proportions between 0 and 1.", es: "Escribe proporciones entre 0 y 1." };
pub const pwRatioInvalid: Localized = Localized { en: "Enter ratios above 0.", es: "Escribe cocientes mayores que 0." };
pub const pwDifferenceInvalid: Localized = Localized { en: "Enter differences of 0 or more.", es: "Escribe diferencias de 0 o más." };
pub const pwSigmaPaired: Localized =
    Localized { en: "Standard deviation of the differences", es: "Desviación estándar de las diferencias" };
pub const pwSigmaHint: Localized = Localized { en: "From past data or a pilot study.", es: "De datos anteriores o de un estudio piloto." };
pub const pwHypothesized: Localized = Localized { en: "Hypothesized proportion", es: "Proporción hipotética" };
pub const pwBaseline: Localized = Localized { en: "Second group’s proportion", es: "Proporción del segundo grupo" };
pub const pwOneProportionInvalid: Localized =
    Localized { en: "Enter a proportion between 0 and 1.", es: "Escribe una proporción entre 0 y 1." };
pub const pwLevels: Localized = Localized { en: "Number of levels", es: "Número de niveles" };
pub const pwLevelsInvalid: Localized =
    Localized { en: "Enter a whole number from 2 to 1000.", es: "Escribe un número entero de 2 a 1000." };
pub const pwScale: Localized = Localized { en: "The ratios are of", es: "Los cocientes son de" };
pub const pwScaleSd: Localized = Localized { en: "Standard deviations", es: "Desviaciones estándar" };
pub const pwScaleVar: Localized = Localized { en: "Variances", es: "Varianzas" };
pub const pwMethod: Localized = Localized { en: "Test", es: "Prueba" };
pub const pwMethodF: Localized = Localized { en: "F test (normal data)", es: "Prueba F (datos normales)" };
pub const pwMethodLevene: Localized = Localized { en: "Levene’s test (any shape)", es: "Prueba de Levene (cualquier forma)" };
pub const pwAlpha: Localized = Localized { en: "Significance level", es: "Nivel de significancia" };
pub const pwAlphaInvalid: Localized =
    Localized { en: "Enter a level between 0 and 1, such as 0.05.", es: "Escribe un nivel entre 0 y 1, como 0.05." };

pub const dpTwoOfThree: Localized = Localized {
    en: "Fill in two of replicates, effects and power values, separated by spaces; StatLab works out the third.",
    es: "Llena dos de réplicas, efectos y valores de potencia, separados por espacios; StatLab calcula el tercero.",
};
pub const dpReplicates: Localized = Localized { en: "Replicates", es: "Réplicas" };
pub const dpReplicatesHint: Localized =
    Localized { en: "Copies of the whole design, such as 1 2 3.", es: "Copias del diseño completo, como 1 2 3." };
pub const dpReplicatesInvalid: Localized =
    Localized { en: "Enter whole numbers from 1 to 1,000,000.", es: "Escribe números enteros de 1 a 1,000,000." };
pub const dpEffects: Localized = Localized { en: "Effects", es: "Efectos" };
pub const dpEffectsHint: Localized = Localized {
    en: "The change from a factor’s low level to its high level you want to find, in the response’s units.",
    es: "El cambio del nivel bajo de un factor a su nivel alto que quieres encontrar, en las unidades de la respuesta.",
};
pub const dpEffectInvalid: Localized = Localized { en: "Enter effects above 0.", es: "Escribe efectos mayores que 0." };
pub const dpCenters: Localized = Localized { en: "Center points per block", es: "Puntos centrales por bloque" };
pub const dpCentersInvalid: Localized = Localized {
    en: "Give a whole number of center points from 0 to 1,000,000.",
    es: "Da un número entero de puntos centrales de 0 a 1,000,000.",
};
pub const dpBlocks: Localized = Localized { en: "Each replicate is a block", es: "Cada réplica es un bloque" };
pub const dpCurvature: Localized =
    Localized { en: "Include a term for curvature in the model", es: "Incluir un término de curvatura en el modelo" };
pub const dpSigmaHint: Localized = Localized {
    en: "Of runs at the same settings, from past runs or an earlier experiment.",
    es: "De corridas con los mismos ajustes, de corridas anteriores o de un experimento previo.",
};
pub const dpTerms: Localized = Localized {
    en: "The model estimates {terms} effects besides the mean; each replicate has {runs} corner runs.",
    es: "El modelo estima {terms} efectos además de la media; cada réplica tiene {runs} corridas de esquina.",
};

pub const ssParameter: Localized = Localized { en: "What to estimate", es: "Qué estimar" };
pub const ssMean: Localized = Localized { en: "Mean (normal)", es: "Media (normal)" };
pub const ssProportion: Localized = Localized { en: "Proportion (binomial)", es: "Proporción (binomial)" };
pub const ssRate: Localized = Localized { en: "Rate (Poisson)", es: "Tasa (Poisson)" };
pub const ssStdev: Localized = Localized { en: "Standard deviation (normal)", es: "Desviación estándar (normal)" };
pub const ssVariance: Localized = Localized { en: "Variance (normal)", es: "Varianza (normal)" };
pub const ssPlanningSigma: Localized = Localized { en: "Planning standard deviation", es: "Desviación estándar de planeación" };
pub const ssPlanningProportion: Localized = Localized { en: "Planning proportion", es: "Proporción de planeación" };
pub const ssPlanningRate: Localized = Localized { en: "Planning rate", es: "Tasa de planeación" };
pub const ssPlanningVariance: Localized = Localized { en: "Planning variance", es: "Varianza de planeación" };
pub const ssPlanningHint: Localized = Localized {
    en: "Your best guess, from past data or a pilot study.",
    es: "Tu mejor estimación, de datos anteriores o de un estudio piloto.",
};
pub const ssProportionInvalid: Localized =
    Localized { en: "Enter a proportion between 0 and 1.", es: "Escribe una proporción entre 0 y 1." };
pub const ssKnown: Localized = Localized { en: "The standard deviation is known", es: "La desviación estándar es conocida" };
pub const ssLength: Localized = Localized { en: "Length of observation of each unit", es: "Longitud de observación de cada unidad" };
pub const ssLengthHint: Localized = Localized {
    en: "The time, area or amount each unit is watched for; the rate is per unit of this length.",
    es: "El tiempo, área o cantidad que se observa cada unidad; la tasa es por unidad de esta longitud.",
};
pub const ssEitherList: Localized = Localized {
    en: "Fill in margins of error or sample sizes, separated by spaces; StatLab works out the other.",
    es: "Llena márgenes de error o tamaños de muestra, separados por espacios; StatLab calcula el otro.",
};
pub const ssMargins: Localized = Localized { en: "Margins of error", es: "Márgenes de error" };
pub const ssMarginsHint: Localized = Localized {
    en: "How far from the estimate the interval may reach, in the parameter’s units.",
    es: "Qué tan lejos de la estimación puede llegar el intervalo, en las unidades del parámetro.",
};
pub const ssMarginInvalid: Localized = Localized { en: "Enter margins above 0.", es: "Escribe márgenes mayores que 0." };
pub const ssUnitsField: Localized = Localized { en: "Numbers of units", es: "Números de unidades" };
pub const ssInterval: Localized = Localized { en: "Interval", es: "Intervalo" };
pub const ssTwoSided: Localized = Localized { en: "Two-sided", es: "Bilateral" };
pub const ssLowerBound: Localized = Localized { en: "Lower bound", es: "Límite inferior" };
pub const ssUpperBound: Localized = Localized { en: "Upper bound", es: "Límite superior" };
pub const ssLevelInvalid: Localized = Localized { en: "Enter a level between 1 and 99.99.", es: "Escribe un nivel entre 1 y 99,99." };
pub const tiCoverage: Localized =
    Localized { en: "Minimum percentage of the population in the interval", es: "Porcentaje mínimo de la población en el intervalo" };
pub const tiCoverageInvalid: Localized =
    Localized { en: "Enter a percentage between 0 and 100.", es: "Escribe un porcentaje entre 0 y 100." };
pub const tiEitherList: Localized = Localized {
    en: "Fill in maximum percentages or sample sizes, separated by spaces; StatLab works out the other.",
    es: "Llena porcentajes máximos o tamaños de muestra, separados por espacios; StatLab calcula el otro.",
};
pub const tiTargets: Localized = Localized { en: "Maximum acceptable percentages", es: "Porcentajes máximos aceptables" };
pub const tiTargetsHint: Localized = Localized {
    en: "How much more than the minimum the interval may cover, such as 97.",
    es: "Cuánto más que el mínimo puede cubrir el intervalo, como 97.",
};
pub const tiTargetInvalid: Localized = Localized {
    en: "Enter percentages above the minimum and below 100.",
    es: "Escribe porcentajes mayores que el mínimo y menores que 100.",
};
pub const tiSizeInvalid: Localized =
    Localized { en: "Enter whole numbers from 2 to 10,000,000.", es: "Escribe números enteros de 2 a 10,000,000." };
pub const tiInterval: Localized = Localized { en: "Interval", es: "Intervalo" };
pub const tiTwoSided: Localized = Localized { en: "Two-sided interval", es: "Intervalo bilateral" };
pub const tiOneSided: Localized = Localized { en: "One-sided bound", es: "Límite unilateral" };
pub const tiChance: Localized =
    Localized { en: "Chance of covering more than the maximum", es: "Probabilidad de cubrir más que el máximo" };
pub const tiChanceInvalid: Localized = Localized {
    en: "Enter a chance above 0 and below the confidence level, such as 0.05.",
    es: "Escribe una probabilidad mayor que 0 y menor que el nivel de confianza, como 0.05.",
};

pub const rsStatistic: Localized = Localized { en: "Statistic", es: "Estadístico" };
pub const rsMean: Localized = Localized { en: "Mean", es: "Media" };
pub const rsMedian: Localized = Localized { en: "Median", es: "Mediana" };
pub const rsStdev: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const rsVariance: Localized = Localized { en: "Variance", es: "Varianza" };
pub const rsSum: Localized = Localized { en: "Sum", es: "Suma" };
pub const rsMinimum: Localized = Localized { en: "Minimum", es: "Mínimo" };
pub const rsMaximum: Localized = Localized { en: "Maximum", es: "Máximo" };
pub const rsSamplesHint: Localized = Localized {
    en: "One bootstrap for each column, drawn with replacement from its own values.",
    es: "Un bootstrap por cada columna, con reemplazo de sus propios valores.",
};
pub const rsDifferenceHint: Localized = Localized {
    en: "The difference is the first sample's statistic minus the second's.",
    es: "La diferencia es el estadístico de la primera muestra menos el de la segunda.",
};
pub const rsResamples: Localized = Localized { en: "Number of resamples", es: "Número de remuestras" };
pub const rsResamplesHint: Localized = Localized {
    en: "10,000 is usually enough; more resamples steady the interval's ends.",
    es: "10,000 suele bastar; más remuestras estabilizan los extremos del intervalo.",
};
pub const rsResamplesInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 1,000,000.", es: "Escribe un número entero de 1 a 1,000,000." };
pub const rsSeed: Localized = Localized { en: "Seed", es: "Semilla" };
pub const rsSeedHint: Localized = Localized {
    en: "The same seed gives the same resamples, so the result can be repeated.",
    es: "La misma semilla da las mismas remuestras, así que el resultado se puede repetir.",
};
pub const rsSeedInvalid: Localized = Localized {
    en: "Enter a whole number from 0 to 9,007,199,254,740,991.",
    es: "Escribe un número entero de 0 a 9,007,199,254,740,991.",
};
pub const rsLevelInvalid: Localized = Localized { en: "Enter a level between 50 and 99.99.", es: "Escribe un nivel entre 50 y 99,99." };
pub const rsMethod: Localized = Localized { en: "Method", es: "Método" };
pub const rsAuto: Localized = Localized {
    en: "Every split, when there are few enough; otherwise shuffles",
    es: "Todas las divisiones, si son pocas; si no, mezclas al azar",
};
pub const rsSampled: Localized = Localized { en: "Shuffles", es: "Mezclas al azar" };

pub const flResponse: Localized = Localized { en: "Response (Y)", es: "Respuesta (Y)" };
pub const flResponseHint: Localized =
    Localized { en: "The numeric column the line predicts.", es: "La columna numérica que predice la línea." };
pub const flPredictor: Localized = Localized { en: "Predictor (X)", es: "Predictor (X)" };
pub const flPredictorHint: Localized = Localized {
    en: "The numeric column it is predicted from. Rows missing either value are left out.",
    es: "La columna numérica a partir de la cual se predice. Se omiten las filas a las que les falta un valor.",
};
pub const flModel: Localized = Localized { en: "Type of regression model", es: "Tipo de modelo de regresión" };
pub const flLinear: Localized = Localized { en: "Linear", es: "Lineal" };
pub const flQuadratic: Localized = Localized { en: "Quadratic", es: "Cuadrático" };
pub const flCubic: Localized = Localized { en: "Cubic", es: "Cúbico" };
pub const flPredict: Localized = Localized { en: "Predict at these values of X", es: "Predecir en estos valores de X" };
pub const flPredictHint: Localized = Localized {
    en: "Optional: numbers separated by spaces, each with its fit, confidence interval and prediction interval.",
    es: "Opcional: números separados por espacios, cada uno con su ajuste, intervalo de confianza e intervalo de predicción.",
};
pub const flShowCi: Localized = Localized { en: "Draw the confidence interval", es: "Trazar el intervalo de confianza" };
pub const flShowPi: Localized = Localized { en: "Draw the prediction interval", es: "Trazar el intervalo de predicción" };
pub const flResiduals: Localized = Localized {
    en: "Residual plots (normal probability, versus fits, versus order, histogram)",
    es: "Gráficas de residuos (probabilidad normal, contra ajustes, contra orden, histograma)",
};
pub const flSameColumns: Localized =
    Localized { en: "Choose a predictor other than the response.", es: "Elige un predictor distinto de la respuesta." };
pub const frResponseHint: Localized =
    Localized { en: "The numeric column the model predicts.", es: "La columna numérica que predice el modelo." };
pub const frContinuous: Localized = Localized { en: "Continuous predictors", es: "Predictores continuos" };
pub const frContinuousHint: Localized = Localized {
    en: "Numeric columns taken as measured. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "Columnas numéricas tomadas como se midieron. Mantén Ctrl (⌘ en Mac) para elegir varias.",
};
pub const frCategorical: Localized = Localized { en: "Categorical predictors", es: "Predictores categóricos" };
pub const frCategoricalHint: Localized = Localized {
    en: "Columns whose values are groups, such as a supplier or a machine; each is compared with its first level.",
    es: "Columnas cuyos valores son grupos, como un proveedor o una máquina; cada una se compara con su primer nivel.",
};
pub const frNoPredictor: Localized =
    Localized { en: "Choose at least one continuous or categorical predictor.", es: "Elige al menos un predictor continuo o categórico." };
pub const frTooManyLevels: Localized = Localized {
    en: "{name} has {count} levels; a categorical predictor may have at most {max}.",
    es: "{name} tiene {count} niveles; un predictor categórico puede tener como máximo {max}.",
};
pub const frLinear: Localized = Localized { en: "Linear: each predictor's own effect", es: "Lineal: el efecto propio de cada predictor" };
pub const frInteractions: Localized =
    Localized { en: "With interactions: every pair of predictors too", es: "Con interacciones: también cada par de predictores" };
pub const frQuadratic: Localized = Localized {
    en: "Quadratic: interactions and the continuous predictors' squares",
    es: "Cuadrático: interacciones y los cuadrados de los predictores continuos",
};
pub const frWeights: Localized = Localized { en: "Weights", es: "Pesos" };
pub const frWeightsHint: Localized = Localized {
    en: "Optional: a numeric column of weights of at least 0, for weighted least squares.",
    es: "Opcional: una columna numérica de pesos de al menos 0, para mínimos cuadrados ponderados.",
};

pub const frSelection: Localized = Localized { en: "Choose the terms", es: "Elegir los términos" };
pub const frSelectionNone: Localized = Localized { en: "None: fit every term", es: "Ninguna: ajustar todos los términos" };
pub const frStepwise: Localized =
    Localized { en: "Stepwise: add and remove terms by their p-values", es: "Por pasos: agregar y quitar términos por sus valores p" };
pub const frForward: Localized =
    Localized { en: "Forward: add terms by their p-values", es: "Hacia adelante: agregar términos por sus valores p" };
pub const frBackward: Localized =
    Localized { en: "Backward: remove terms by their p-values", es: "Hacia atrás: quitar términos por sus valores p" };
pub const frForwardAicc: Localized = Localized { en: "Forward, keeping the lowest AICc", es: "Hacia adelante, conservando el menor AICc" };
pub const frForwardBic: Localized = Localized { en: "Forward, keeping the lowest BIC", es: "Hacia adelante, conservando el menor BIC" };
pub const frSelectionHint: Localized = Localized {
    en: "A term picked for a small p-value looks more convincing than it is: check the model on new data.",
    es: "Un término elegido por un valor p pequeño parece más convincente de lo que es: comprueba el modelo con datos nuevos.",
};
pub const frAlphaEnter: Localized = Localized { en: "Alpha to enter", es: "Alfa para entrar" };
pub const frAlphaRemove: Localized = Localized { en: "Alpha to remove", es: "Alfa para salir" };
pub const frAlphaInvalid: Localized = Localized { en: "Enter a number from 0 to 1.", es: "Escribe un número de 0 a 1." };
pub const frAlphaOrder: Localized = Localized {
    en: "The alpha to enter must be at most the alpha to remove.",
    es: "El alfa para entrar debe ser como máximo el alfa para salir.",
};
pub const frHierarchical: Localized = Localized {
    en: "Keep the model hierarchical (a product or square only with its predictors)",
    es: "Mantener el modelo jerárquico (un producto o cuadrado solo con sus predictores)",
};
pub const frPredict: Localized = Localized {
    en: "Predict the rows that have every predictor but no response",
    es: "Predecir las filas que tienen todos los predictores pero no la respuesta",
};

pub const gmFactors: Localized = Localized { en: "Factors", es: "Factores" };
pub const gmFactorsHint: Localized = Localized {
    en: "Columns whose values are groups, such as a machine or a supplier. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "Columnas cuyos valores son grupos, como una máquina o un proveedor. Mantén Ctrl (⌘ en Mac) para elegir varias.",
};
pub const gmNoFactor: Localized = Localized { en: "Choose at least one factor.", es: "Elige al menos un factor." };
pub const gmCovariates: Localized = Localized { en: "Covariates", es: "Covariables" };
pub const gmCovariatesHint: Localized = Localized {
    en: "Optional: numeric columns that change from row to row, whose effect is taken out before the factors are compared.",
    es: "Opcional: columnas numéricas que cambian de fila en fila, cuyo efecto se quita antes de comparar los factores.",
};
pub const gmMain: Localized =
    Localized { en: "Main effects: each factor and covariate alone", es: "Efectos principales: cada factor y covariable por sí solo" };
pub const gmTwoWay: Localized =
    Localized { en: "Two-way interactions: every pair of factors too", es: "Interacciones de dos factores: también cada par de factores" };
pub const gmFull: Localized = Localized {
    en: "Full factorial: every interaction of up to four factors",
    es: "Factorial completo: todas las interacciones de hasta cuatro factores",
};
pub const gmMeans: Localized =
    Localized { en: "Fitted means of each factor and interaction", es: "Medias ajustadas de cada factor e interacción" };
pub const gmComparisons: Localized =
    Localized { en: "Tukey's comparisons of each factor's means", es: "Comparaciones de Tukey de las medias de cada factor" };
pub const gmControlFactor: Localized = Localized {
    en: "Compare the means of a factor with a control (Dunnett)",
    es: "Comparar las medias de un factor con un control (Dunnett)",
};
pub const gmControlFactorHint: Localized = Localized {
    en: "Given where they are exact: with three levels or fewer, in balanced designs and with one factor alone.",
    es: "Se dan donde son exactas: con tres niveles o menos, en diseños balanceados y con un solo factor.",
};

// P11: MANOVA.
pub const mvResponses: Localized = Localized { en: "Responses", es: "Respuestas" };
pub const mvResponsesHint: Localized = Localized {
    en: "2 to 20 numeric columns measured on the same pieces, compared together. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "De 2 a 20 columnas numéricas medidas en las mismas piezas, comparadas juntas. Mantén Ctrl (⌘ en Mac) para elegir varias.",
};
pub const mvTwoResponses: Localized = Localized { en: "Choose 2 to 20 responses.", es: "Elige de 2 a 20 respuestas." };
pub const mvMeans: Localized = Localized {
    en: "Fitted means, and each factor's levels compared in pairs",
    es: "Medias ajustadas, y los niveles de cada factor comparados por pares",
};
pub const mvAnovas: Localized =
    Localized { en: "Each response's own analysis of variance", es: "El análisis de varianza de cada respuesta" };
pub const mvMatrices: Localized = Localized {
    en: "Matrices of sums of squares and cross products, and the error's correlations",
    es: "Matrices de sumas de cuadrados y productos cruzados, y las correlaciones del error",
};

pub const opResponses: Localized = Localized { en: "Responses and goals", es: "Respuestas y metas" };
pub const opResponsesHint: Localized = Localized {
    en: "For each response: its column, the goal, the limits past which it is no good, the target that meets the goal in full, and optionally its weight (the shape of its score between the limit and the target, 1 a straight line) and importance (how much it counts), each 0.1 to 10.",
    es: "Para cada respuesta: su columna, la meta, los límites más allá de los cuales no sirve, el objetivo que cumple la meta del todo y, si quieres, su peso (la forma de su puntuación entre el límite y el objetivo, 1 una recta) y su importancia (cuánto cuenta), cada uno de 0.1 a 10.",
};
pub const opResponseN: Localized = Localized { en: "Response {n}", es: "Respuesta {n}" };
pub const opGoal: Localized = Localized { en: "Goal", es: "Meta" };
pub const opMaximize: Localized = Localized { en: "Maximize", es: "Maximizar" };
pub const opMinimize: Localized = Localized { en: "Minimize", es: "Minimizar" };
pub const opTarget: Localized = Localized { en: "Hit a target", es: "Alcanzar un objetivo" };
pub const opLowerN: Localized = Localized { en: "Lower {n}", es: "Inferior {n}" };
pub const opTargetN: Localized = Localized { en: "Target {n}", es: "Objetivo {n}" };
pub const opUpperN: Localized = Localized { en: "Upper {n}", es: "Superior {n}" };
pub const opWeightN: Localized = Localized { en: "Weight {n}", es: "Peso {n}" };
pub const opImportanceN: Localized = Localized { en: "Importance {n}", es: "Importancia {n}" };
pub const opAddResponse: Localized = Localized { en: "Add a response", es: "Agregar una respuesta" };
pub const opNoResponse: Localized = Localized { en: "Choose at least one response.", es: "Elige al menos una respuesta." };
pub const opBadGoal: Localized = Localized {
    en: "Check response {n}: to maximize, give a lower limit below the target; to minimize, an upper limit above it; for a target, both; weight and importance from 0.1 to 10.",
    es: "Revisa la respuesta {n}: para maximizar, da un límite inferior por debajo del objetivo; para minimizar, un límite superior por encima; para un objetivo, ambos; peso e importancia de 0.1 a 10.",
};
pub const opContinuousHint: Localized = Localized {
    en: "Numeric settings searched over their range in the data, at most 10. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "Valores numéricos que se buscan en su rango en los datos, como máximo 10. Mantén Ctrl (⌘ en Mac) para elegir varios.",
};

pub const bsFree: Localized = Localized { en: "Free predictors", es: "Predictores libres" };
pub const bsFreeHint: Localized = Localized {
    en: "Numeric columns whose every combination is fitted, at most 15. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "Columnas numéricas de las que se ajusta cada combinación, como máximo 15. Mantén Ctrl (⌘ en Mac) para elegir varias.",
};
pub const bsNoFree: Localized = Localized { en: "Choose at least one free predictor.", es: "Elige al menos un predictor libre." };
pub const bsTooMany: Localized = Localized {
    en: "{count} free predictors chosen; best subsets takes at most {max}.",
    es: "{count} predictores libres elegidos; mejores subconjuntos toma como máximo {max}.",
};
pub const bsAlways: Localized = Localized { en: "Predictors in every model", es: "Predictores en todos los modelos" };
pub const bsAlwaysHint: Localized =
    Localized { en: "Optional: numeric columns every model holds.", es: "Opcional: columnas numéricas que tiene cada modelo." };
pub const bsBest: Localized = Localized { en: "Models of each size", es: "Modelos de cada tamaño" };
pub const bsBestInvalid: Localized = Localized { en: "Enter a whole number from 1 to 10.", es: "Escribe un número entero de 1 a 10." };

pub const glResponseBinaryHint: Localized = Localized {
    en: "The outcome: a column with two values, one a row, or each row's count of events when the trials are given.",
    es: "El resultado: una columna con dos valores, uno por fila, o el conteo de eventos de cada fila cuando se dan los ensayos.",
};
pub const glTrials: Localized = Localized { en: "Trials", es: "Ensayos" };
pub const glTrialsHint: Localized = Localized {
    en: "Optional: each row's number of trials, when the response counts the events out of them.",
    es: "Opcional: el número de ensayos de cada fila, cuando la respuesta cuenta los eventos de ellos.",
};
pub const glEvent: Localized = Localized { en: "Event", es: "Evento" };
pub const glEventHint: Localized = Localized {
    en: "The response's value that counts as the event; blank for the second in order.",
    es: "El valor de la respuesta que cuenta como evento; en blanco para el segundo en orden.",
};
pub const glLink: Localized = Localized { en: "Link function", es: "Función de enlace" };
pub const glLogit: Localized = Localized { en: "Logit (odds ratios)", es: "Logit (razones de probabilidades)" };
pub const glNormit: Localized = Localized { en: "Normit", es: "Normit" };
pub const glGompit: Localized = Localized { en: "Gompit", es: "Gompit" };
pub const glResponseCountHint: Localized =
    Localized { en: "The counts: whole numbers of at least 0.", es: "Los conteos: números enteros de al menos 0." };
pub const glExposure: Localized = Localized { en: "Exposure", es: "Exposición" };
pub const glExposureHint: Localized = Localized {
    en: "Optional: the area, length, time or units each count was taken over.",
    es: "Opcional: el área, la longitud, el tiempo o las unidades sobre las que se tomó cada conteo.",
};
// P11: ordinal and nominal logistic regression.
pub const crResponseOrdinalHint: Localized = Localized {
    en: "The grades or classes: text, or numbers taken as categories, one a row.",
    es: "Las calificaciones o clases: texto, o números tomados como categorías, una por fila.",
};
pub const crResponseNominalHint: Localized = Localized {
    en: "The kinds of outcome, such as a type of defect: text, or numbers taken as categories, one a row.",
    es: "Las clases de resultado, como un tipo de defecto: texto, o números tomados como categorías, una por fila.",
};
pub const crCategoryCount: Localized = Localized {
    en: "The response needs from 2 to {max} categories; this column has {count}.",
    es: "La respuesta necesita de 2 a {max} categorías; esta columna tiene {count}.",
};
pub const crOrder: Localized =
    Localized { en: "Order of the categories, from first to last", es: "Orden de las categorías, de la primera a la última" };
pub const crOrderHint: Localized = Localized {
    en: "Separate them with semicolons, such as Good; Fair; Poor. Blank keeps this order: {values}.",
    es: "Sepáralas con punto y coma, como Bueno; Regular; Malo. En blanco queda este orden: {values}.",
};
pub const crOrderTwice: Localized = Localized { en: "The order names {name} twice.", es: "El orden nombra {name} dos veces." };
pub const crOrderLeavesOut: Localized = Localized { en: "The order leaves out {name}.", es: "El orden deja fuera {name}." };
pub const crReference: Localized = Localized { en: "Reference event", es: "Evento de referencia" };
pub const crReferenceLast: Localized = Localized { en: "The last in order ({name})", es: "El último en orden ({name})" };
pub const crReferenceHint: Localized = Localized {
    en: "The category every other one is compared with. The chances come out the same whichever it is.",
    es: "La categoría con la que se compara cada una de las demás. Las probabilidades salen iguales con cualquiera.",
};
pub const crFrequencies: Localized = Localized { en: "Frequencies", es: "Frecuencias" };
pub const crFrequenciesHint: Localized =
    Localized { en: "Optional: how many observations each row stands for.", es: "Opcional: cuántas observaciones representa cada fila." };
pub const doeFactors: Localized = Localized { en: "Number of factors", es: "Número de factores" };
pub const doeFactorsHint: Localized = Localized { en: "From 2 to {max}.", es: "De 2 a {max}." };
pub const doeRuns: Localized = Localized { en: "Runs", es: "Corridas" };
pub const doeRunsFull: Localized = Localized { en: "{runs} runs, full factorial", es: "{runs} corridas, factorial completo" };
pub const doeRunsFraction: Localized = Localized {
    en: "{runs} runs, 1/{fraction} fraction, resolution {resolution}",
    es: "{runs} corridas, fracción 1/{fraction}, resolución {resolution}",
};
pub const doeRunsPb: Localized = Localized { en: "{runs} runs", es: "{runs} corridas" };
pub const doeRunsHint: Localized = Localized {
    en: "Fewer runs cost less but mix more effects together: resolution III mixes main effects with two-factor interactions, IV two-factor interactions with each other, and V or more keeps them apart.",
    es: "Menos corridas cuestan menos pero mezclan más efectos: la resolución III mezcla los efectos principales con las interacciones de dos factores, la IV las interacciones de dos factores entre sí, y la V o más las mantiene separadas.",
};
pub const doeRunsPbHint: Localized = Localized {
    en: "Each run sets every factor high or low; the design estimates each factor's main effect.",
    es: "Cada corrida pone cada factor en alto o bajo; el diseño estima el efecto principal de cada factor.",
};
pub const doeReplicates: Localized = Localized { en: "Replicates of the corner runs", es: "Réplicas de las corridas de esquina" };
pub const doeCenterPoints: Localized = Localized { en: "Center points per block", es: "Puntos centrales por bloque" };
pub const doeCenterPointsHint: Localized = Localized {
    en: "Runs with every factor at the middle of its range, to check for curvature and estimate the pure error.",
    es: "Corridas con cada factor a la mitad de su rango, para revisar la curvatura y estimar el error puro.",
};
pub const doeBlocks: Localized = Localized { en: "Blocks", es: "Bloques" };
pub const doeOneBlock: Localized = Localized { en: "1 block", es: "1 bloque" };
pub const doeBlocksCount: Localized = Localized { en: "{count} blocks", es: "{count} bloques" };
pub const doeBlocksHint: Localized = Localized {
    en: "Runs made in batches, days or shifts: blocks keep their differences out of the effects.",
    es: "Corridas hechas por lotes, días o turnos: los bloques mantienen sus diferencias fuera de los efectos.",
};
pub const doeFactorTable: Localized = Localized { en: "Factors", es: "Factores" };
pub const doeFactorTableHint: Localized = Localized {
    en: "Name each factor and give its low and high levels: two numbers, or two words for a factor such as a supplier.",
    es: "Nombra cada factor y da sus niveles bajo y alto: dos números, o dos palabras para un factor como un proveedor.",
};
pub const doeNameN: Localized = Localized { en: "Factor {n}: name", es: "Factor {n}: nombre" };
pub const doeLowN: Localized = Localized { en: "Factor {n}: low", es: "Factor {n}: bajo" };
pub const doeHighN: Localized = Localized { en: "Factor {n}: high", es: "Factor {n}: alto" };
pub const doeRandomize: Localized =
    Localized { en: "Randomize the runs within each block", es: "Aleatorizar las corridas dentro de cada bloque" };
pub const doeFactorsInvalid: Localized =
    Localized { en: "Give a whole number of factors from 2 to {max}.", es: "Da un número entero de factores de 2 a {max}." };
pub const doeReplicatesInvalid: Localized =
    Localized { en: "Give a whole number of replicates from 1 to {max}.", es: "Da un número entero de réplicas de 1 a {max}." };
pub const doeCenterInvalid: Localized =
    Localized { en: "Give a whole number of center points from 0 to {max}.", es: "Da un número entero de puntos centrales de 0 a {max}." };
pub const doeLevelsInvalid: Localized = Localized {
    en: "Factor {n} needs a name no other factor has and two different levels: two numbers, or two words.",
    es: "El factor {n} necesita un nombre que ningún otro factor tenga y dos niveles distintos: dos números o dos palabras.",
};
pub const doeCenterText: Localized = Localized {
    en: "Center points need every factor in numbers; factor {n} has words for its levels.",
    es: "Los puntos centrales necesitan todos los factores en números; el factor {n} tiene palabras como niveles.",
};
pub const doeTooManyRuns: Localized =
    Localized { en: "The design would have more than {max} runs.", es: "El diseño tendría más de {max} corridas." };
pub const doeSummary: Localized = Localized {
    en: "{runs} runs: {corners} corner runs and {centers} center points, in {blocks}.",
    es: "{runs} corridas: {corners} corridas de esquina y {centers} puntos centrales, en {blocks}.",
};
pub const doeSummaryFull: Localized = Localized {
    en: "Full factorial: every effect can be estimated on its own.",
    es: "Factorial completo: cada efecto se puede estimar por separado.",
};
pub const doeSummaryGenerators: Localized = Localized {
    en: "Generators: {generators}. Defining relation: I = {relation}.",
    es: "Generadores: {generators}. Relación definidora: I = {relation}.",
};
pub const doeSummaryAliases: Localized =
    Localized { en: "Aliases, up to three factors: {chains}.", es: "Alias, hasta tres factores: {chains}." };
pub const doeSummaryBlocks: Localized = Localized { en: "Blocks confounded with {effects}.", es: "Bloques confundidos con {effects}." };
pub const doeSummaryPb: Localized = Localized {
    en: "Each main effect is partly mixed with two-factor interactions, so the design screens for the factors that matter most.",
    es: "Cada efecto principal se mezcla en parte con interacciones de dos factores, así que el diseño filtra los factores que más importan.",
};
pub const doeMoreWords: Localized = Localized { en: "and {count} more words", es: "y {count} palabras más" };
pub const doeMoreChains: Localized = Localized { en: "and {count} more chains", es: "y {count} cadenas más" };
pub const doeLogFactorial: Localized = Localized {
    en: "Created a 2-level factorial design: {factors} factors, {runs} runs, {blocks}, in columns {first} to {last}{order}.",
    es: "Se creó un diseño factorial de 2 niveles: {factors} factores, {runs} corridas, {blocks}, en las columnas {first} a {last}{order}.",
};
pub const doeLogPb: Localized = Localized {
    en: "Created a Plackett-Burman design: {factors} factors, {runs} runs, {blocks}, in columns {first} to {last}{order}.",
    es: "Se creó un diseño de Plackett-Burman: {factors} factores, {runs} corridas, {blocks}, en las columnas {first} a {last}{order}.",
};
pub const doeLogRandom: Localized = Localized {
    en: ", the runs shuffled within each block (seed {seed})",
    es: ", con las corridas mezcladas dentro de cada bloque (semilla {seed})",
};
pub const doeLogStandard: Localized = Localized { en: ", in standard order", es: ", en orden estándar" };
pub const doeColumnStandard: Localized = Localized { en: "Std order", es: "Orden estándar" };
pub const doeColumnRun: Localized = Localized { en: "Run order", es: "Orden de corrida" };
pub const doeColumnCenter: Localized = Localized { en: "Center pt", es: "Pto central" };
pub const doeColumnBlocks: Localized = Localized { en: "Blocks", es: "Bloques" };
pub const genReplicates: Localized = Localized { en: "Replicates", es: "Réplicas" };
pub const genFactorTableHint: Localized = Localized {
    en: "Name each factor and list its levels separated by semicolons: numbers such as 150; 175; 200, or words such as North; South; East.",
    es: "Nombra cada factor y enumera sus niveles separados por punto y coma: números como 150; 175; 200, o palabras como Norte; Sur; Este.",
};
pub const genLevelsN: Localized = Localized { en: "Factor {n}: levels", es: "Factor {n}: niveles" };
pub const genLevelsInvalid: Localized = Localized {
    en: "Factor {n} needs a name no other factor has and from 2 to {max} different levels, separated by semicolons.",
    es: "El factor {n} necesita un nombre que ningún otro factor tenga y de 2 a {max} niveles distintos, separados por punto y coma.",
};
pub const genSummary: Localized = Localized {
    en: "{runs} runs: every combination of {levels} levels, in {blocks}.",
    es: "{runs} corridas: cada combinación de {levels} niveles, en {blocks}.",
};
pub const genSummaryAnalyze: Localized = Localized {
    en: "Every main effect and interaction can be estimated. Analyze the results with Stat › ANOVA › General linear model.",
    es: "Cada efecto principal e interacción se puede estimar. Analiza los resultados con Estadísticas › ANOVA › Modelo lineal general.",
};
pub const genLog: Localized = Localized {
    en: "Created a general full factorial design: {factors} factors, {runs} runs, {blocks}, in columns {first} to {last}{order}.",
    es: "Se creó un diseño factorial completo general: {factors} factores, {runs} corridas, {blocks}, en las columnas {first} a {last}{order}.",
};
pub const rsmType: Localized = Localized { en: "Design", es: "Diseño" };
pub const rsmComposite: Localized = Localized { en: "Central composite", es: "Central compuesto" };
pub const rsmBoxBehnken: Localized = Localized { en: "Box-Behnken", es: "Box-Behnken" };
pub const rsmFactorsHint: Localized = Localized { en: "From {min} to {max}.", es: "De {min} a {max}." };
pub const rsmFactorsInvalid: Localized =
    Localized { en: "Give a whole number of factors from {min} to {max}.", es: "Da un número entero de factores de {min} a {max}." };
pub const rsmCube: Localized = Localized { en: "Cube", es: "Cubo" };
pub const rsmCubeHint: Localized = Localized {
    en: "The 2-level factorial at the design's corners; a fraction of resolution V or more keeps every main effect and two-factor interaction apart.",
    es: "El factorial de 2 niveles en las esquinas del diseño; una fracción de resolución V o más mantiene separados todos los efectos principales y las interacciones de dos factores.",
};
pub const rsmBlocks2: Localized =
    Localized { en: "2 blocks: the cube, then the axial points", es: "2 bloques: el cubo y luego los puntos axiales" };
pub const rsmBlocksSplit: Localized = Localized {
    en: "{count} blocks: the cube in {cube}, then the axial points",
    es: "{count} bloques: el cubo en {cube} y luego los puntos axiales",
};
pub const rsmBlocksHint: Localized = Localized {
    en: "Blocks in each replicate, such as days: the cube's runs and the axial points made apart, with center points in each block.",
    es: "Bloques en cada réplica, como días: las corridas del cubo y los puntos axiales hechos por separado, con puntos centrales en cada bloque.",
};
pub const rsmBlockReplicates: Localized =
    Localized { en: "Put each replicate in a block of its own", es: "Poner cada réplica en un bloque propio" };
pub const rsmAlpha: Localized = Localized { en: "Axial distance α", es: "Distancia axial α" };
pub const rsmAlphaRotatable: Localized = Localized { en: "Rotatable", es: "Rotable" };
pub const rsmAlphaOrthogonal: Localized = Localized { en: "Orthogonal blocks", es: "Bloques ortogonales" };
pub const rsmAlphaFace: Localized = Localized { en: "Face-centered (α = 1)", es: "Centrado en las caras (α = 1)" };
pub const rsmAlphaCustom: Localized = Localized { en: "Another value", es: "Otro valor" };
pub const rsmAlphaValue: Localized = Localized { en: "α", es: "α" };
pub const rsmAlphaHint: Localized = Localized {
    en: "Rotatable predicts every point at the same distance from the center equally well; orthogonal blocks keep the blocks out of the model's terms; face-centered keeps each factor at three levels within its range.",
    es: "Rotable predice igual de bien cada punto a la misma distancia del centro; bloques ortogonales mantiene los bloques fuera de los términos del modelo; centrado en las caras deja cada factor en tres niveles dentro de su rango.",
};
pub const rsmAlphaInvalid: Localized = Localized { en: "Give α as a number above 0.", es: "Da α como un número mayor que 0." };
pub const rsmOrthogonalUnblocked: Localized = Localized {
    en: "Orthogonal blocks need the design in 2 or more blocks.",
    es: "Los bloques ortogonales necesitan el diseño en 2 o más bloques.",
};
pub const rsmInscribed: Localized = Localized {
    en: "Inscribed: put the axial points at the factors' low and high levels",
    es: "Inscrito: poner los puntos axiales en los niveles bajo y alto de los factores",
};
pub const rsmCenters: Localized = Localized { en: "Center points", es: "Puntos centrales" };
pub const rsmCubeCenters: Localized = Localized { en: "Center points in each cube block", es: "Puntos centrales en cada bloque del cubo" };
pub const rsmAxialCenters: Localized = Localized { en: "Center points in the axial block", es: "Puntos centrales en el bloque axial" };
pub const rsmCentersHint: Localized = Localized {
    en: "Runs with every factor at the middle of its range, to estimate the pure error; the number offered is the one usually run.",
    es: "Corridas con cada factor a la mitad de su rango, para estimar el error puro; el número propuesto es el que se suele correr.",
};
pub const rsmFactorTableHint: Localized = Localized {
    en: "Name each factor and give its low and high levels in numbers: the cube's corners, or for an inscribed design the axial points.",
    es: "Nombra cada factor y da sus niveles bajo y alto en números: las esquinas del cubo o, en un diseño inscrito, los puntos axiales.",
};
pub const rsmFactorTableHintBb: Localized = Localized {
    en: "Name each factor and give its low and high levels in numbers; the design also runs the middle level.",
    es: "Nombra cada factor y da sus niveles bajo y alto en números; el diseño también corre el nivel medio.",
};
pub const rsmLevelsInvalid: Localized = Localized {
    en: "Factor {n} needs a name no other factor has and two different numbers as its levels.",
    es: "El factor {n} necesita un nombre que ningún otro factor tenga y dos números distintos como niveles.",
};
pub const rsmSummaryComposite: Localized = Localized {
    en: "{runs} runs: {cube} cube runs, {axial} axial points at α = {alpha} and {centers} center points, in {blocks}.",
    es: "{runs} corridas: {cube} corridas del cubo, {axial} puntos axiales en α = {alpha} y {centers} puntos centrales, en {blocks}.",
};
pub const rsmSummaryBoxBehnken: Localized = Localized {
    en: "{runs} runs: {edges} runs at the middles of the edges and {centers} center points, in {blocks}; each factor takes three levels.",
    es: "{runs} corridas: {edges} corridas en los puntos medios de las aristas y {centers} puntos centrales, en {blocks}; cada factor toma tres niveles.",
};
pub const rsmSummaryRanges: Localized = Localized { en: "The factors run over {ranges}.", es: "Los factores van por {ranges}." };
pub const rsmRange: Localized = Localized { en: "{name} from {low} to {high}", es: "{name} de {low} a {high}" };
pub const rsmSummaryAnalyze: Localized = Localized {
    en: "Analyze the results with Stat › DOE › Response surface design › Analyze response surface design.",
    es: "Analiza los resultados con Estadísticas › DOE › Diseño de superficie de respuesta › Analizar diseño de superficie de respuesta.",
};
pub const rsaFactorsHint: Localized = Localized {
    en: "From 2 to 10 numeric columns of settings. A factor with five values set evenly about its middle (a central composite design's) is coded −1 and +1 at its second and fourth values; any other at its lowest and highest. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "De 2 a 10 columnas numéricas de valores. Un factor con cinco valores repartidos por igual alrededor del central (los de un diseño central compuesto) se codifica −1 y +1 en su segundo y cuarto valores; cualquier otro en el menor y el mayor. Mantén Ctrl (⌘ en Mac) para elegir varias.",
};
pub const rsaTooFew: Localized = Localized { en: "Choose at least 2 factors.", es: "Elige al menos 2 factores." };
pub const rsaOneValue: Localized = Localized {
    en: "{name} takes only one value; a factor needs at least two.",
    es: "{name} toma un solo valor; un factor necesita al menos dos.",
};
pub const rsaModel: Localized = Localized { en: "Terms", es: "Términos" };
pub const rsaModelFull: Localized = Localized {
    en: "Full quadratic: linear, squares and 2-way interactions",
    es: "Cuadrático completo: lineales, cuadrados e interacciones de 2 factores",
};
pub const rsaModelLinear: Localized = Localized { en: "Linear", es: "Lineal" };
pub const rsaModelSquares: Localized = Localized { en: "Linear and squares", es: "Lineales y cuadrados" };
pub const rsaModelInteractions: Localized = Localized { en: "Linear and 2-way interactions", es: "Lineales e interacciones de 2 factores" };
pub const rsaAlphaHint: Localized = Localized {
    en: "For the tests of the terms and of the lack of fit.",
    es: "Para las pruebas de los términos y de la falta de ajuste.",
};
pub const rsmLogComposite: Localized = Localized {
    en: "Created a central composite design: {factors} factors, {runs} runs, {blocks}, α = {alpha}, in columns {first} to {last}{order}.",
    es: "Se creó un diseño central compuesto: {factors} factores, {runs} corridas, {blocks}, α = {alpha}, en las columnas {first} a {last}{order}.",
};
pub const rsmLogBoxBehnken: Localized = Localized {
    en: "Created a Box-Behnken design: {factors} factors, {runs} runs, {blocks}, in columns {first} to {last}{order}.",
    es: "Se creó un diseño de Box-Behnken: {factors} factores, {runs} corridas, {blocks}, en las columnas {first} a {last}{order}.",
};
pub const rsmColumnPoint: Localized = Localized { en: "Pt type", es: "Tipo de pto" };
pub const mixType: Localized = Localized { en: "Design", es: "Diseño" };
pub const mixLattice: Localized = Localized { en: "Simplex lattice", es: "Retícula simplex" };
pub const mixCentroid: Localized = Localized { en: "Simplex centroid", es: "Centroide simplex" };
pub const mixExtreme: Localized =
    Localized { en: "Extreme vertices (lower and upper limits)", es: "Vértices extremos (límites inferior y superior)" };
pub const mixComponents: Localized = Localized { en: "Number of components", es: "Número de componentes" };
pub const mixComponentsInvalid: Localized = Localized {
    en: "Give the number of components as a whole number from {min} to {max}.",
    es: "Da el número de componentes como un número entero de {min} a {max}.",
};
pub const mixDegree: Localized = Localized { en: "Degree of the lattice", es: "Grado de la retícula" };
pub const mixDegreeHint: Localized = Localized {
    en: "Each share is a multiple of 1 over the degree: 2 gives the pure components and the half-and-half blends.",
    es: "Cada proporción es un múltiplo de 1 entre el grado: 2 da los componentes puros y las mezclas mitad y mitad.",
};
pub const mixDegreeEv: Localized = Localized { en: "Degree of the design", es: "Grado del diseño" };
pub const mixDegreeEvHint: Localized = Localized {
    en: "1 runs the vertices alone; 2 adds the middle of each edge; 3 the center of each face too.",
    es: "1 corre solo los vértices; 2 agrega el punto medio de cada arista; 3 también el centro de cada cara.",
};
pub const mixDegreeInvalid: Localized =
    Localized { en: "Give the degree as a whole number from 1 to {max}.", es: "Da el grado como un número entero de 1 a {max}." };
pub const mixTotal: Localized = Localized { en: "Total of the components", es: "Total de los componentes" };
pub const mixTotalHint: Localized = Localized {
    en: "What every blend adds up to: 1 for shares, 100 for percents, or a batch's mass.",
    es: "Lo que suma cada mezcla: 1 para proporciones, 100 para porcentajes o la masa de un lote.",
};
pub const mixTotalInvalid: Localized =
    Localized { en: "Give the total as a number above 0.", es: "Da el total como un número mayor que 0." };
pub const mixComponentTable: Localized = Localized { en: "Components", es: "Componentes" };
pub const mixComponentTableHint: Localized = Localized {
    en: "Each component's name and the least of it a blend may hold (0 when it may be left out).",
    es: "El nombre de cada componente y lo mínimo que una mezcla puede llevar (0 si puede faltar).",
};
pub const mixComponentTableHintEv: Localized = Localized {
    en: "Each component's name and the least and most of it a blend may hold.",
    es: "El nombre de cada componente y lo mínimo y lo máximo que una mezcla puede llevar.",
};
pub const mixNameN: Localized = Localized { en: "Component {n}: name", es: "Componente {n}: nombre" };
pub const mixLowerN: Localized = Localized { en: "Component {n}: lower limit", es: "Componente {n}: límite inferior" };
pub const mixUpperN: Localized = Localized { en: "Component {n}: upper limit", es: "Componente {n}: límite superior" };
pub const mixLimitsInvalid: Localized = Localized {
    en: "Component {n} needs a name of its own, a lower limit of 0 or more and an upper limit above it.",
    es: "El componente {n} necesita un nombre propio, un límite inferior de 0 o más y un límite superior mayor.",
};
pub const mixNoRegion: Localized = Localized {
    en: "The lower limits must add up to less than the total, and the upper ones to more, so that some blends are left to try.",
    es: "Los límites inferiores deben sumar menos que el total, y los superiores más, para que queden mezclas por probar.",
};
pub const mixCenter: Localized = Localized { en: "Add the overall centroid", es: "Agregar el centroide general" };
pub const mixAxial: Localized = Localized {
    en: "Add the axial check blends, halfway between the centroid and each vertex",
    es: "Agregar las mezclas axiales de control, a medio camino entre el centroide y cada vértice",
};
pub const mixReplicates: Localized = Localized { en: "Replicates", es: "Réplicas" };
pub const mixSummary: Localized = Localized {
    en: "{runs} runs: {vertices} vertices, {blends} other blends on the edges and faces, {centers} at the centroid and {axial} axial check blends, in {blocks}.",
    es: "{runs} corridas: {vertices} vértices, {blends} otras mezclas en las aristas y caras, {centers} en el centroide y {axial} mezclas axiales de control, en {blocks}.",
};
pub const mixSummaryPseudo: Localized = Localized {
    en: "With these lower limits the blends fill a smaller region of the same shape, each component from its lower limit up to {ranges}.",
    es: "Con estos límites inferiores las mezclas llenan una región más pequeña de la misma forma, cada componente desde su límite inferior hasta {ranges}.",
};
pub const mixLogLattice: Localized = Localized {
    en: "Created a simplex lattice mixture design of degree {degree}: {components} components, {runs} runs, {blocks}, in columns {first} to {last}{order}.",
    es: "Se creó un diseño de mezclas de retícula simplex de grado {degree}: {components} componentes, {runs} corridas, {blocks}, en las columnas {first} a {last}{order}.",
};
pub const mixLogCentroid: Localized = Localized {
    en: "Created a simplex centroid mixture design: {components} components, {runs} runs, {blocks}, in columns {first} to {last}{order}.",
    es: "Se creó un diseño de mezclas de centroide simplex: {components} componentes, {runs} corridas, {blocks}, en las columnas {first} a {last}{order}.",
};
pub const mixLogExtreme: Localized = Localized {
    en: "Created an extreme vertices mixture design of degree {degree}: {components} components, {runs} runs, {blocks}, in columns {first} to {last}{order}.",
    es: "Se creó un diseño de mezclas de vértices extremos de grado {degree}: {components} componentes, {runs} corridas, {blocks}, en las columnas {first} a {last}{order}.",
};
pub const mixaComponents: Localized = Localized { en: "Components", es: "Componentes" };
pub const mixaComponentsHint: Localized = Localized {
    en: "2 to 10 columns of amounts; each row's amounts must add up to about the same total.",
    es: "De 2 a 10 columnas de cantidades; las cantidades de cada fila deben sumar casi el mismo total.",
};
pub const mixaTooFew: Localized = Localized { en: "Choose at least 2 components.", es: "Elige al menos 2 componentes." };
pub const mixaTooMany: Localized = Localized { en: "Choose at most {max} components.", es: "Elige como máximo {max} componentes." };
pub const mixaModel: Localized = Localized { en: "Model", es: "Modelo" };
pub const mixaLinear: Localized = Localized { en: "Linear", es: "Lineal" };
pub const mixaQuadratic: Localized =
    Localized { en: "Quadratic: linear and each pair's blending", es: "Cuadrático: lineales y la mezcla de cada par" };
pub const mixaSpecialCubic: Localized =
    Localized { en: "Special cubic: quadratic and each three's blending", es: "Cúbico especial: cuadrático y la mezcla de cada trío" };
pub const mixaFullCubic: Localized = Localized {
    en: "Full cubic: special cubic and each pair's lopsided blending",
    es: "Cúbico completo: cúbico especial y la mezcla dispareja de cada par",
};
pub const mixaSpecialNeedsThree: Localized =
    Localized { en: "The special cubic needs 3 components or more.", es: "El cúbico especial necesita 3 componentes o más." };
pub const mixaPseudo: Localized = Localized {
    en: "Fit on pseudo-components (for a design with lower limits)",
    es: "Ajustar sobre pseudocomponentes (para un diseño con límites inferiores)",
};
pub const mixaTrace: Localized = Localized { en: "Response trace plot", es: "Gráfica de trazas de respuesta" };
pub const facFactors: Localized = Localized { en: "Factors", es: "Factores" };
pub const facFactorsHint: Localized = Localized {
    en: "Columns with two levels each, such as low and high; numbers may add center points halfway between. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "Columnas con dos niveles cada una, como bajo y alto; los números pueden agregar puntos centrales a medio camino. Mantén Ctrl (⌘ en Mac) para elegir varias.",
};
pub const facNoFactor: Localized = Localized { en: "Choose at least one factor.", es: "Elige al menos un factor." };
pub const facTooManyFactors: Localized = Localized { en: "Choose at most {max} factors.", es: "Elige como máximo {max} factores." };
pub const facLevels: Localized = Localized { en: "Planned levels (optional)", es: "Niveles planeados (opcional)" };
pub const facLevelsHint: Localized = Localized {
    en: "For runs that missed their settings: each numeric factor's low and high level, in the order chosen, with a semicolon between factors, such as 150 170; ; 0.5 1.5. A factor left empty takes its levels from the data.",
    es: "Para corridas que no quedaron en sus ajustes: el nivel bajo y alto de cada factor numérico, en el orden elegido, con punto y coma entre factores, como 150 170; ; 0.5 1.5. Un factor vacío toma sus niveles de los datos.",
};
pub const facLevelsInvalid: Localized = Localized {
    en: "Write each factor's low level, a space and its high level, the low one smaller, with a semicolon between factors and no more entries than factors.",
    es: "Escribe el nivel bajo de cada factor, un espacio y su nivel alto, el bajo menor, con punto y coma entre factores y no más entradas que factores.",
};
pub const facNotTwoLevels: Localized = Localized {
    en: "{name} has {count} different values; a factor needs two levels, or three numbers with the middle one a center point. If some runs missed their settings, give its planned levels below.",
    es: "{name} tiene {count} valores distintos; un factor necesita dos niveles, o tres números con el del medio como punto central. Si algunas corridas no quedaron en sus ajustes, da sus niveles planeados abajo.",
};
pub const facBlocks: Localized = Localized { en: "Blocks (optional)", es: "Bloques (opcional)" };
pub const facBlocksHint: Localized = Localized {
    en: "The column that says which block each run was made in, such as a day or a batch of material.",
    es: "La columna que dice en qué bloque se hizo cada corrida, como un día o un lote de material.",
};
pub const facOrder: Localized = Localized { en: "Terms in the model", es: "Términos del modelo" };
pub const facOrder1: Localized = Localized { en: "Main effects only", es: "Solo efectos principales" };
pub const facOrder2: Localized = Localized { en: "Up to two-factor interactions", es: "Hasta interacciones de dos factores" };
pub const facOrder3: Localized = Localized { en: "Up to three-factor interactions", es: "Hasta interacciones de tres factores" };
pub const facOrderAll: Localized = Localized { en: "Every interaction", es: "Todas las interacciones" };
pub const facCurvature: Localized =
    Localized { en: "Test the center points for curvature", es: "Probar la curvatura con los puntos centrales" };
pub const facAlpha: Localized = Localized { en: "Significance level (α)", es: "Nivel de significancia (α)" };
pub const twdColumn: Localized = Localized { en: "Column, values in time order", es: "Columna, valores en orden de tiempo" };
pub const twdSizeHint: Localized = Localized {
    en: "1 for individual values; the subgroups are consecutive rows.",
    es: "1 para valores individuales; los subgrupos son filas consecutivas.",
};
pub const twdSpan: Localized =
    Localized { en: "Span (subgroup means in each average)", es: "Amplitud (medias de subgrupo en cada promedio)" };
pub const twdSpanHint: Localized =
    Localized { en: "A whole number from 2 to 100; 3 to 5 is common.", es: "Un entero de 2 a 100; de 3 a 5 es lo común." };
pub const twdSpanInvalid: Localized = Localized { en: "Enter a whole number from 2 to 100.", es: "Escribe un entero de 2 a 100." };
pub const twdLambda: Localized = Localized { en: "Weight of the newest mean (λ)", es: "Peso de la media más reciente (λ)" };
pub const twdLambdaHint: Localized = Localized {
    en: "Above 0 and at most 1; 0.05 to 0.2 for small shifts, 1 charts the means themselves.",
    es: "Mayor que 0 y a lo sumo 1; de 0.05 a 0.2 para cambios pequeños, 1 grafica las medias mismas.",
};
pub const twdLambdaInvalid: Localized =
    Localized { en: "Enter a number above 0 and at most 1.", es: "Escribe un número mayor que 0 y a lo sumo 1." };
pub const twdWidth: Localized =
    Localized { en: "Limits' width (standard deviations, L)", es: "Ancho de los límites (desviaciones estándar, L)" };
pub const twdWidthHint: Localized =
    Localized { en: "Usually 3; a little less for a small weight.", es: "Normalmente 3; un poco menos para un peso pequeño." };
pub const twdWidthInvalid: Localized =
    Localized { en: "Enter a number above 0 and at most 10.", es: "Escribe un número mayor que 0 y a lo sumo 10." };
pub const twdK: Localized = Localized { en: "Reference value (k)", es: "Valor de referencia (k)" };
pub const twdKHint: Localized = Localized {
    en: "In standard deviations of a subgroup mean: half the shift to detect, usually 0.5.",
    es: "En desviaciones estándar de una media de subgrupo: la mitad del cambio a detectar, normalmente 0.5.",
};
pub const twdKInvalid: Localized = Localized { en: "Enter a number from 0 to 10.", es: "Escribe un número de 0 a 10." };
pub const twdH: Localized = Localized { en: "Decision interval (h)", es: "Intervalo de decisión (h)" };
pub const twdHHint: Localized = Localized {
    en: "In standard deviations of a subgroup mean: usually 4, or 5 for fewer false alarms.",
    es: "En desviaciones estándar de una media de subgrupo: normalmente 4, o 5 para menos falsas alarmas.",
};
pub const twdHInvalid: Localized =
    Localized { en: "Enter a number above 0 and at most 100.", es: "Escribe un número mayor que 0 y a lo sumo 100." };
pub const twdTarget: Localized = Localized { en: "Target (μ₀)", es: "Objetivo (μ₀)" };
pub const twdTargetHint: Localized =
    Localized { en: "Leave empty for the mean of every value.", es: "Déjalo vacío para usar la media de todos los valores." };
pub const twdSigma: Localized = Localized { en: "Standard deviation (σ)", es: "Desviación estándar (σ)" };
pub const twdSigmaHint: Localized =
    Localized { en: "Leave empty to estimate it from the data.", es: "Déjalo vacío para estimarla con los datos." };
pub const twdPositive: Localized = Localized { en: "Enter a number above 0.", es: "Escribe un número mayor que 0." };
pub const twdMethodHint: Localized = Localized {
    en: "Individual values always take the average moving range.",
    es: "Los valores individuales siempre usan el rango móvil promedio.",
};
pub const spdSigmaZ: Localized =
    Localized { en: "σ_z (how much the samples really vary)", es: "σ_z (cuánto varían de verdad las muestras)" };
pub const spdSigmaZHint: Localized = Localized {
    en: "Leave empty to estimate it from the data; 1 gives the usual chart's limits.",
    es: "Déjalo vacío para estimarla con los datos; 1 da los límites de la gráfica usual.",
};
pub const spdPart: Localized = Localized { en: "Part column", es: "Columna de partes" };
pub const spdPartHint: Localized =
    Localized { en: "A run is a stretch of consecutive rows of one part.", es: "Una corrida es un tramo de filas seguidas de una parte." };
pub const spdSigmaBy: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const spdByConstant: Localized = Localized { en: "The same for every part", es: "La misma para todas las partes" };
pub const spdByRelative: Localized = Localized { en: "Relative to size", es: "Relativa al tamaño" };
pub const spdByParts: Localized = Localized { en: "By part", es: "Por parte" };
pub const spdByRuns: Localized = Localized { en: "By run", es: "Por corrida" };
pub const spdRelativeKnown: Localized = Localized {
    en: "Relative to size takes no known means or standard deviations.",
    es: "Relativa al tamaño no toma medias ni desviaciones estándar conocidas.",
};
pub const spdMeans: Localized = Localized { en: "Known means (column)", es: "Medias conocidas (columna)" };
pub const spdSigmas: Localized = Localized { en: "Known standard deviations (column)", es: "Desviaciones estándar conocidas (columna)" };
pub const spdKnownHint: Localized = Localized {
    en: "Each row's part's value; leave none to estimate from the data.",
    es: "El valor de la parte de cada fila; deja ninguna para estimarlo con los datos.",
};
pub const spdZmrTestsHint: Localized = Localized {
    en: "All tests apply to the Z chart; the moving range chart takes test 1.",
    es: "Todas las pruebas se aplican a la gráfica Z; la de rangos móviles toma la prueba 1.",
};
pub const spdWithin: Localized = Localized { en: "Chart within subgroups", es: "Gráfica dentro de subgrupos" };
pub const spdWithinR: Localized = Localized { en: "R chart (ranges)", es: "Gráfica R (rangos)" };
pub const spdWithinS: Localized = Localized { en: "S chart (standard deviations)", es: "Gráfica S (desviaciones estándar)" };
pub const spdBwTestsHint: Localized = Localized {
    en: "All tests apply to the I chart of the means; tests 1 to 4 to the R or S chart; test 1 to the moving range chart.",
    es: "Todas las pruebas se aplican a la gráfica I de las medias; las pruebas 1 a 4 a la R o S; la prueba 1 a la de rangos móviles.",
};
pub const spdMean: Localized = Localized { en: "Center line (μ)", es: "Línea central (μ)" };
pub const spdWeights: Localized = Localized { en: "Zone scores (zones 1 to 4)", es: "Puntajes de las zonas (zonas 1 a 4)" };
pub const spdWeightsHint: Localized = Localized {
    en: "Four numbers that do not fall, separated by semicolons; a cumulative score of the fourth or more signals.",
    es: "Cuatro números que no bajan, separados por punto y coma; un puntaje acumulado igual al cuarto o mayor señala.",
};
pub const spdWeightsInvalid: Localized = Localized {
    en: "Enter four numbers of at least 0 that do not fall, the last above 0 and at most 1000.",
    es: "Escribe cuatro números de al menos 0 que no bajen, el último mayor que 0 y a lo sumo 1000.",
};
pub const spdReset: Localized =
    Localized { en: "Start the score afresh after a signal", es: "Volver a empezar el puntaje después de una señal" };
pub const bfacAlphaHint: Localized = Localized {
    en: "For the tests of the terms and the critical value on the effects plots.",
    es: "Para las pruebas de los términos y el valor crítico en las gráficas de efectos.",
};
pub const facAlphaHint: Localized = Localized {
    en: "For the tests and for the margins of Lenth's method on the effects plots.",
    es: "Para las pruebas y para los márgenes del método de Lenth en las gráficas de efectos.",
};

/// Every string, in v1's order.
pub const tagArray: Localized = Localized { en: "Orthogonal array", es: "Arreglo ortogonal" };
pub const tagArrayHint: Localized = Localized {
    en: "Each array names its runs, then its columns' levels: L8 (2⁷) is 8 runs of 7 two-level columns.",
    es: "Cada arreglo nombra sus corridas y luego los niveles de sus columnas: L8 (2⁷) son 8 corridas de 7 columnas de dos niveles.",
};
pub const tagFactorCount: Localized = Localized { en: "Number of factors", es: "Número de factores" };
pub const tagFactorCountHint: Localized =
    Localized { en: "From 1 to {max}, the array's columns.", es: "De 1 a {max}, las columnas del arreglo." };
pub const tagFactorCountInvalid: Localized = Localized {
    en: "Choose from 1 to {max} factors: the array has {max} columns.",
    es: "Elige de 1 a {max} factores: el arreglo tiene {max} columnas.",
};
pub const tagFactorTableHint: Localized = Localized {
    en: "Name each factor, list its levels separated by semicolons and choose the array column it goes in; the column decides how many levels it needs.",
    es: "Nombra cada factor, enumera sus niveles separados por punto y coma y elige la columna del arreglo donde va; la columna decide cuántos niveles necesita.",
};
pub const tagColumnN: Localized = Localized { en: "Factor {n}: column", es: "Factor {n}: columna" };
pub const tagRowInvalid: Localized = Localized {
    en: "Factor {n} needs a name no other factor has, a column from 1 to {max} no other factor uses, and as many different levels as its column has ({levels}), separated by semicolons.",
    es: "El factor {n} necesita un nombre que ningún otro factor tenga, una columna de 1 a {max} que ningún otro factor use, y tantos niveles distintos como tiene su columna ({levels}), separados por punto y coma.",
};
pub const tagSummary: Localized = Localized {
    en: "{runs} runs of the {array} array, its columns {columns} holding the factors.",
    es: "{runs} corridas del arreglo {array}, sus columnas {columns} con los factores.",
};
pub const tagSummaryAlias: Localized = Localized {
    en: "Column {column} holds the interaction of {a} and {b}, so the effect of {c} mixes with it.",
    es: "La columna {column} contiene la interacción de {a} y {b}, así que el efecto de {c} se mezcla con ella.",
};
pub const tagSummaryFree: Localized = Localized {
    en: "The interactions of the factors fall in columns no factor uses.",
    es: "Las interacciones de los factores caen en columnas que ningún factor usa.",
};
pub const tagSummarySpread: Localized = Localized {
    en: "This array spreads each interaction thinly over its columns, so it suits main effects only.",
    es: "Este arreglo reparte cada interacción en pequeñas partes entre sus columnas, así que sirve solo para efectos principales.",
};
pub const tagSummaryNext: Localized = Localized {
    en: "Add a column of results for each noise condition, then use Analyze Taguchi design.",
    es: "Agrega una columna de resultados por cada condición de ruido y luego usa Analizar diseño de Taguchi.",
};
pub const tagLog: Localized = Localized {
    en: "Created a Taguchi design on the {array} array: {factors} factors, {runs} runs, in columns {first} to {last}.",
    es: "Se creó un diseño de Taguchi con el arreglo {array}: {factors} factores, {runs} corridas, en las columnas {first} a {last}.",
};
pub const tagaResponses: Localized =
    Localized { en: "Responses (one column for each noise condition)", es: "Respuestas (una columna por cada condición de ruido)" };
pub const tagaResponsesHint: Localized = Localized {
    en: "1 to 50 numeric columns; a nominal-is-best ratio needs at least 2.",
    es: "De 1 a 50 columnas numéricas; una razón nominal es mejor necesita al menos 2.",
};
pub const tagaNoResponse: Localized =
    Localized { en: "Choose at least one response column.", es: "Elige al menos una columna de respuesta." };
pub const tagaNominalNeedsTwo: Localized = Localized {
    en: "A nominal-is-best ratio needs at least 2 response columns.",
    es: "Una razón nominal es mejor necesita al menos 2 columnas de respuesta.",
};
pub const tagaFactors: Localized = Localized { en: "Control factors", es: "Factores de control" };
pub const tagaFactorsHint: Localized = Localized {
    en: "1 to 50 columns of the factors' levels, numbers or words.",
    es: "De 1 a 50 columnas con los niveles de los factores, números o palabras.",
};
pub const tagaNoFactor: Localized = Localized { en: "Choose at least one factor.", es: "Elige al menos un factor." };
pub const tagaTooMany: Localized = Localized { en: "Choose at most {max} columns.", es: "Elige como máximo {max} columnas." };
pub const tagaSignal: Localized = Localized { en: "Signal-to-noise ratio", es: "Razón señal/ruido" };
pub const tagaLarger: Localized = Localized { en: "Larger is better", es: "Más grande es mejor" };
pub const tagaSmaller: Localized = Localized { en: "Smaller is better", es: "Más pequeño es mejor" };
pub const tagaNominal: Localized =
    Localized { en: "Nominal is best: 10·log₁₀(mean²/variance)", es: "Nominal es mejor: 10·log₁₀(media²/varianza)" };
pub const tagaNominalSd: Localized =
    Localized { en: "Nominal is best: −10·log₁₀(variance)", es: "Nominal es mejor: −10·log₁₀(varianza)" };
pub const redGapsColumn: Localized = Localized { en: "Opportunities between events", es: "Oportunidades entre eventos" };
pub const redTimesColumn: Localized = Localized { en: "Times between events", es: "Tiempos entre eventos" };
pub const redBaseline: Localized = Localized { en: "Points that set the lines", es: "Puntos que fijan las líneas" };
pub const redBaselineHint: Localized = Localized {
    en: "The first points, in order; leave empty for every point.",
    es: "Los primeros puntos, en orden; déjalo vacío para todos los puntos.",
};
pub const redBaselineInvalid: Localized =
    Localized { en: "Enter a whole number of at least 2.", es: "Escribe un número entero de al menos 2." };
pub const redChance: Localized = Localized { en: "Chance of an event per opportunity", es: "Probabilidad de un evento por oportunidad" };
pub const redKnownHint: Localized =
    Localized { en: "Leave empty to estimate it from the data.", es: "Déjalo vacío para estimarla con los datos." };
pub const redDistribution: Localized = Localized { en: "Distribution of the times", es: "Distribución de los tiempos" };
pub const redWeibull: Localized = Localized { en: "Weibull (fitted to the data)", es: "Weibull (ajustada a los datos)" };
pub const redExponential: Localized = Localized { en: "Exponential (events at random)", es: "Exponencial (eventos al azar)" };
pub const redShape: Localized = Localized { en: "Weibull shape", es: "Forma de Weibull" };
pub const redScale: Localized = Localized { en: "Weibull scale", es: "Escala de Weibull" };
pub const redMeanTime: Localized = Localized { en: "Mean time between events", es: "Tiempo medio entre eventos" };
pub const redBothShapeScale: Localized =
    Localized { en: "Give both the shape and the scale, or neither.", es: "Da la forma y la escala, o ninguna." };
pub const redWidth: Localized = Localized { en: "Width of the limits K", es: "Ancho de los límites K" };
pub const redWidthHint: Localized = Localized {
    en: "Each tail beyond the limits is a normal chart's beyond K standard deviations; 3 by default.",
    es: "Cada cola más allá de los límites es la de una gráfica normal más allá de K desviaciones estándar; 3 por omisión.",
};
pub const redWidthRange: Localized =
    Localized { en: "Enter a number above 0 and at most 10.", es: "Escribe un número mayor que 0 y como mucho 10." };
pub const redTest1: Localized = Localized { en: "1 point beyond a control limit", es: "1 punto más allá de un límite de control" };
pub const redTest2: Localized =
    Localized { en: "K points in a row on one side of the center line", es: "K puntos seguidos de un lado de la línea central" };
pub const redRun: Localized = Localized { en: "K for the run", es: "K de la racha" };
pub const redRunHint: Localized = Localized { en: "9 by default.", es: "9 por omisión." };
pub const redRunInvalid: Localized = Localized { en: "Enter a whole number from 2 to 100.", es: "Escribe un número entero de 2 a 100." };
pub const mvdNeedTwo: Localized =
    Localized { en: "These charts need at least two numeric columns.", es: "Estas gráficas necesitan al menos dos columnas numéricas." };
pub const mvdVariables: Localized = Localized { en: "Variables (2 to 10 columns)", es: "Variables (2 a 10 columnas)" };
pub const mvdSizeHint: Localized = Localized {
    en: "1 for individual observations; larger for consecutive rows in subgroups of that size.",
    es: "1 para observaciones individuales; más para filas seguidas en subgrupos de ese tamaño.",
};
pub const mvdSizeHintGv: Localized =
    Localized { en: "At least one more than the number of variables.", es: "Al menos uno más que el número de variables." };
pub const mvdBaseline: Localized = Localized { en: "Points that estimate the parameters", es: "Puntos que estiman los parámetros" };
pub const mvdBaselineHint: Localized = Localized {
    en: "The first points (or subgroups), in order; leave empty for every point.",
    es: "Los primeros puntos (o subgrupos), en orden; déjalo vacío para todos los puntos.",
};
pub const mvdMeans: Localized = Localized { en: "Means, one per variable", es: "Medias, una por variable" };
pub const mvdCovariance: Localized = Localized { en: "Covariance matrix, row by row", es: "Matriz de covarianzas, fila por fila" };
pub const mvdGivenHint: Localized = Localized {
    en: "Separate the numbers with semicolons; leave both empty to estimate them.",
    es: "Separa los números con punto y coma; deja ambos vacíos para estimarlos.",
};
pub const mvdGivenInvalid: Localized = Localized {
    en: "Give one mean per variable and a full covariance matrix, or neither.",
    es: "Da una media por variable y una matriz de covarianzas completa, o ninguna.",
};
pub const mvdEstimatedFrom: Localized =
    Localized { en: "Observations behind the given values", es: "Observaciones detrás de los valores dados" };
pub const mvdEstimatedFromHint: Localized = Localized {
    en: "If the given means and covariance came from a baseline, how many points; leave empty if they are known exactly.",
    es: "Si las medias y covarianzas dadas salieron de una base, cuántos puntos; déjalo vacío si se conocen exactamente.",
};
pub const mvdAlpha: Localized = Localized { en: "False-alarm rate α", es: "Tasa de falsas alarmas α" };
pub const mvdAlphaHint: Localized = Localized {
    en: "0.00135 by default: the share a 3-sigma chart leaves above its upper limit, since T² has only an upper limit.",
    es: "0.00135 por omisión: la proporción que una gráfica de 3 sigma deja arriba de su límite superior, ya que T² solo tiene límite superior.",
};
pub const mvdAlphaRange: Localized =
    Localized { en: "Enter a number above 0 and below 0.5.", es: "Escribe un número mayor que 0 y menor que 0.5." };
pub const mvdDeterminant: Localized = Localized { en: "Generalized variance |Σ|", es: "Varianza generalizada |Σ|" };
pub const mvdDeterminantHint: Localized = Localized {
    en: "Leave empty to estimate it from the data or the given covariance.",
    es: "Déjalo vacío para estimarla con los datos o la covarianza dada.",
};
pub const mvdWidthHint: Localized = Localized {
    en: "The limits are K standard deviations of |S| from its center; 3 by default.",
    es: "Los límites están a K desviaciones estándar de |S| de su centro; 3 por omisión.",
};
pub const mvdLambda: Localized = Localized { en: "Weight λ", es: "Peso λ" };
pub const mvdLambdaHint: Localized = Localized {
    en: "The newest point's weight in the running average; 0.1 by default.",
    es: "El peso del punto más nuevo en el promedio continuo; 0.1 por omisión.",
};
pub const mvdLambdaRange: Localized =
    Localized { en: "Enter a number above 0 and at most 1.", es: "Escribe un número mayor que 0 y como mucho 1." };
pub const mvdH: Localized = Localized { en: "Limit h", es: "Límite h" };
pub const mvdHHint: Localized = Localized {
    en: "Leave empty to find it for the average run length below.",
    es: "Déjalo vacío para encontrarlo con la longitud promedio de racha de abajo.",
};
pub const mvdArl: Localized = Localized { en: "In-control average run length", es: "Longitud promedio de racha bajo control" };
pub const mvdArlHint: Localized = Localized {
    en: "How many points a steady process runs on average before a false alarm; 200 by default.",
    es: "Cuántos puntos corre en promedio un proceso estable antes de una falsa alarma; 200 por omisión.",
};
pub const mvdArlRange: Localized = Localized { en: "Enter a number from 2 to 100000.", es: "Escribe un número de 2 a 100000." };
pub const cmdVariable: Localized = Localized { en: "Variable", es: "Variable" };
pub const cmdDistribution: Localized = Localized { en: "Distribution to fit", es: "Distribución por ajustar" };
pub const cmdLognormal: Localized = Localized { en: "Lognormal", es: "Lognormal" };
pub const cmdWeibull: Localized = Localized { en: "Weibull", es: "Weibull" };
pub const cmdGamma: Localized = Localized { en: "Gamma", es: "Gamma" };
pub const cmdExponential: Localized = Localized { en: "Exponential", es: "Exponencial" };
pub const cmdSmallest: Localized = Localized { en: "Smallest extreme value", es: "Valor extremo mínimo" };
pub const cmdLargest: Localized = Localized { en: "Largest extreme value", es: "Valor extremo máximo" };
pub const cmdDistributionHint: Localized = Localized {
    en: "Pick the shape the histogram shows; compare Anderson-Darling's A² between fits, the lower the better.",
    es: "Elige la forma que muestra el histograma; compara la A² de Anderson-Darling entre ajustes, mientras más baja mejor.",
};
pub const cmdLevel: Localized = Localized { en: "Confidence level (%)", es: "Nivel de confianza (%)" };
pub const cmdLevelHint: Localized = Localized {
    en: "For the bound on the share outside the specification.",
    es: "Para el límite de la parte fuera de la especificación.",
};
pub const cmdLevelRateHint: Localized =
    Localized { en: "For the intervals of the estimates.", es: "Para los intervalos de las estimaciones." };
pub const cmdLevelInvalid: Localized = Localized { en: "Enter a level between 50 and 99.99.", es: "Escribe un nivel entre 50 y 99,99." };
pub const cmdLambda: Localized = Localized { en: "λ to use", es: "λ por usar" };
pub const cmdLambdaOptimal: Localized = Localized { en: "The best λ", es: "La mejor λ" };
pub const cmdLambdaRounded: Localized = Localized {
    en: "The best λ rounded to a simple value (0, 0.5, 1, …)",
    es: "La mejor λ redondeada a un valor sencillo (0, 0,5, 1, …)",
};
pub const cmdLambdaGiven: Localized = Localized { en: "A λ of my own", es: "Una λ propia" };
pub const cmdLambdaValue: Localized = Localized { en: "λ", es: "λ" };
pub const cmdLambdaInvalid: Localized = Localized { en: "Enter a λ between −5 and 5.", es: "Escribe una λ entre −5 y 5." };
pub const cmdSpecOptional: Localized =
    Localized { en: "Leave both empty to find λ alone.", es: "Deja ambos vacíos para solo encontrar λ." };
pub const cmdSubgroupsBw: Localized = Localized { en: "Subgroups", es: "Subgrupos" };
pub const cmdBatches: Localized = Localized { en: "Batches", es: "Lotes" };
pub const cmdBatchSize: Localized = Localized { en: "Batch size", es: "Tamaño del lote" };
pub const cmdBatchIds: Localized = Localized { en: "Batch IDs in a column", es: "Identificadores de lote en una columna" };
pub const cmdBatchColumns: Localized = Localized { en: "Columns of the batches", es: "Columnas de los lotes" };
pub const cmdSizeTwo: Localized =
    Localized { en: "Subgroups need at least 2 values each.", es: "Los subgrupos necesitan al menos 2 valores cada uno." };
pub const cmdMethod: Localized =
    Localized { en: "Within-subgroup standard deviation", es: "Desviación estándar dentro de los subgrupos" };
pub const cmdPooled: Localized = Localized { en: "Pooled standard deviation", es: "Desviación estándar combinada" };
pub const cmdRbar: Localized = Localized { en: "Rbar", es: "Rbar" };
pub const cmdSbar: Localized = Localized { en: "Sbar", es: "Sbar" };
pub const cmdDefectives: Localized = Localized { en: "Defectives", es: "Defectuosos" };
pub const cmdDefects: Localized = Localized { en: "Defects", es: "Defectos" };
pub const cmdSampleSize: Localized = Localized { en: "Sample size", es: "Tamaño de muestra" };
pub const cmdSizeConstant: Localized = Localized { en: "The same for every sample", es: "El mismo para todas las muestras" };
pub const cmdSizeColumn: Localized = Localized { en: "In a column", es: "En una columna" };
pub const cmdSizeColumnLabel: Localized = Localized { en: "Sizes column", es: "Columna de tamaños" };
pub const cmdUnits: Localized = Localized { en: "Units inspected", es: "Unidades inspeccionadas" };
pub const cmdSizeInvalid: Localized = Localized { en: "Enter a whole number of 1 or more.", es: "Escribe un número entero de 1 o más." };
pub const cmdUnitsInvalid: Localized = Localized { en: "Enter a number above 0.", es: "Escribe un número mayor que 0." };
pub const cmdOpportunities: Localized =
    Localized { en: "Opportunities for a defect on each unit", es: "Oportunidades de defecto en cada unidad" };
pub const cmdOpportunitiesHint: Localized = Localized {
    en: "For defects per million opportunities; leave empty to skip.",
    es: "Para defectos por millón de oportunidades; déjalo vacío para omitirlo.",
};
pub const tlData: Localized = Localized { en: "Data", es: "Datos" };
pub const tlSamplesHint: Localized = Localized { en: "One interval for each column.", es: "Un intervalo por columna." };
pub const tlTwoSided: Localized = Localized { en: "Two-sided interval", es: "Intervalo bilateral" };
pub const tlLower: Localized = Localized { en: "Lower bound", es: "Límite inferior" };
pub const tlUpper: Localized = Localized { en: "Upper bound", es: "Límite superior" };
pub const tlLevelInvalid: Localized =
    Localized { en: "Enter a percentage between 50 and 99.999.", es: "Escribe un porcentaje entre 50 y 99.999." };
pub const tlSummaryHint: Localized =
    Localized { en: "A summary gives only the normal method's interval.", es: "Un resumen da solo el intervalo del método normal." };
pub const asKind: Localized = Localized { en: "Inspection", es: "Inspección" };
pub const asKindAttributes: Localized =
    Localized { en: "By attributes: count defectives or defects", es: "Por atributos: contar defectuosos o defectos" };
pub const asKindVariables: Localized =
    Localized { en: "By variables: measure each item against a limit", es: "Por variables: medir cada artículo contra un límite" };
pub const asMode: Localized = Localized { en: "Plan", es: "Plan" };
pub const asModeCreate: Localized = Localized { en: "Create a sampling plan", es: "Crear un plan de muestreo" };
pub const asModeCompare: Localized = Localized { en: "Compare plans of my own", es: "Comparar planes propios" };
pub const asDistribution: Localized = Localized { en: "Distribution", es: "Distribución" };
pub const asDistBinomial: Localized =
    Localized { en: "Binomial: defectives in a large lot", es: "Binomial: defectuosos en un lote grande" };
pub const asDistHyper: Localized = Localized {
    en: "Hypergeometric: defectives in a lot of known size",
    es: "Hipergeométrica: defectuosos en un lote de tamaño conocido",
};
pub const asDistPoisson: Localized = Localized { en: "Poisson: defects per unit", es: "Poisson: defectos por unidad" };
pub const asSigma: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const asSigmaUnknown: Localized = Localized { en: "Unknown: estimated from each sample", es: "Desconocida: estimada con cada muestra" };
pub const asSigmaKnown: Localized = Localized { en: "Known", es: "Conocida" };
pub const asAql: Localized = Localized { en: "Acceptable quality level, AQL (%)", es: "Nivel de calidad aceptable, NCA (%)" };
pub const asRql: Localized = Localized { en: "Rejectable quality level, RQL (%)", es: "Nivel de calidad rechazable, NCR (%)" };
pub const asLevelsHint: Localized = Localized {
    en: "Percent defective; defects per 100 units for Poisson.",
    es: "Porcentaje de defectuosos; defectos por 100 unidades para Poisson.",
};
pub const asLevelInvalid: Localized =
    Localized { en: "Enter a percentage from 0.0001 to 99.9.", es: "Escribe un porcentaje de 0.0001 a 99.9." };
pub const asLevelsOrder: Localized = Localized { en: "The AQL must be below the RQL.", es: "El NCA debe ser menor que el NCR." };
pub const asAlpha: Localized = Localized { en: "Producer's risk (α)", es: "Riesgo del productor (α)" };
pub const asBeta: Localized = Localized { en: "Consumer's risk (β)", es: "Riesgo del consumidor (β)" };
pub const asRiskInvalid: Localized = Localized {
    en: "Enter a chance above 0 and below 0.5, such as 0.05.",
    es: "Escribe una probabilidad mayor que 0 y menor que 0.5, como 0.05.",
};
pub const asLot: Localized = Localized { en: "Lot size", es: "Tamaño del lote" };
pub const asLotHint: Localized = Localized {
    en: "Optional: gives the outgoing quality; needed for the hypergeometric distribution.",
    es: "Opcional: da la calidad de salida; necesario para la distribución hipergeométrica.",
};
pub const asLotNeeded: Localized = Localized {
    en: "The hypergeometric distribution needs the lot size.",
    es: "La distribución hipergeométrica necesita el tamaño del lote.",
};
pub const asLotInvalid: Localized =
    Localized { en: "Enter a whole number from 2 to 10,000,000.", es: "Escribe un número entero de 2 a 10,000,000." };
pub const asSizes: Localized = Localized { en: "Sample sizes", es: "Tamaños de muestra" };
pub const asSizesHint: Localized = Localized { en: "Up to 10, separated by spaces.", es: "Hasta 10, separados por espacios." };
pub const asSizeInvalid: Localized = Localized {
    en: "Enter whole numbers of 1 or more (2 or more by variables), within the lot.",
    es: "Escribe números enteros de 1 o más (2 o más por variables), dentro del lote.",
};
pub const asAcceptance: Localized = Localized { en: "Acceptance numbers (c)", es: "Números de aceptación (c)" };
pub const asCritical: Localized = Localized { en: "Critical distances (k)", es: "Distancias críticas (k)" };
pub const asAcceptanceHint: Localized =
    Localized { en: "One for each sample size, in the same order.", es: "Uno por cada tamaño de muestra, en el mismo orden." };
pub const asAcceptanceInvalid: Localized = Localized {
    en: "Enter one whole number of 0 or more for each size, below it.",
    es: "Escribe un número entero de 0 o más por cada tamaño, menor que él.",
};
pub const asCriticalInvalid: Localized =
    Localized { en: "Enter one number of 0 or more for each size.", es: "Escribe un número de 0 o más por cada tamaño." };
pub const vddComponents: Localized = Localized { en: "Uncertainty budget", es: "Presupuesto de incertidumbre" };
pub const vddComponentsHint: Localized = Localized {
    en: "One row for each source of doubt; rows with no value are left out. Of the resolution and repeatability rows, only the largest counts.",
    es: "Una fila por cada fuente de duda; las filas sin valor se omiten. De las filas de resolución y repetibilidad, solo cuenta la mayor.",
};
pub const vddComponentName: Localized = Localized { en: "Component {n}", es: "Componente {n}" };
pub const vddComponentShort: Localized = Localized { en: "Component", es: "Componente" };
pub const vddComponentValue: Localized = Localized { en: "Value of component {n}", es: "Valor del componente {n}" };
pub const vddComponentK: Localized = Localized { en: "k of component {n}", es: "k del componente {n}" };
pub const vddComponentKHint: Localized = Localized {
    en: "The expanded uncertainty's coverage factor; 2 if empty.",
    es: "El factor de cobertura de la incertidumbre expandida; 2 si se deja vacío.",
};
pub const vddStage: Localized = Localized { en: "Stage", es: "Etapa" };
pub const vddStageMs: Localized = Localized { en: "Measurement system (MS)", es: "Sistema de medición (MS)" };
pub const vddStageMp: Localized = Localized { en: "Measurement process (MP)", es: "Proceso de medición (MP)" };
pub const vddKind: Localized = Localized { en: "Found as", es: "Obtenido como" };
pub const vddKindStandard: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const vddKindExpanded: Localized = Localized { en: "Expanded uncertainty U (÷k)", es: "Incertidumbre expandida U (÷k)" };
pub const vddKindRectangular: Localized = Localized { en: "Half-width of limits (÷√3)", es: "Semiancho de límites (÷√3)" };
pub const vddKindResolution: Localized = Localized { en: "Resolution (÷√12)", es: "Resolución (÷√12)" };
pub const vddKindRepeatability: Localized =
    Localized { en: "Repeatability (a standard deviation)", es: "Repetibilidad (una desviación estándar)" };
pub const vddStartCalibration: Localized = Localized { en: "Reference calibration", es: "Calibración del patrón" };
pub const vddStartResolution: Localized = Localized { en: "Resolution", es: "Resolución" };
pub const vddStartRepeatability: Localized = Localized { en: "Repeatability on the reference", es: "Repetibilidad en el patrón" };
pub const vddStartOperators: Localized = Localized { en: "Operators", es: "Operadores" };
pub const vddAddComponent: Localized = Localized { en: "Add a component", es: "Agregar un componente" };
pub const vddReadings: Localized = Localized { en: "Readings of a reference standard", es: "Lecturas de un patrón" };
pub const vddReadingsHint: Localized = Localized {
    en: "Optional: repeated readings of one reference add the system's repeatability and bias.",
    es: "Opcional: lecturas repetidas de un patrón agregan la repetibilidad y el sesgo del sistema.",
};
pub const vddReference: Localized = Localized { en: "Reference value", es: "Valor de referencia" };
pub const vddReferenceHint: Localized =
    Localized { en: "The reference standard's certified value.", es: "El valor certificado del patrón." };
pub const vddNeedsReference: Localized = Localized { en: "Enter the reference standard's value.", es: "Escribe el valor del patrón." };
pub const vddSpec: Localized = Localized { en: "Specification", es: "Especificación" };
pub const vddLsl: Localized = Localized { en: "Lower specification limit", es: "Límite inferior de especificación" };
pub const vddUsl: Localized = Localized { en: "Upper specification limit", es: "Límite superior de especificación" };
pub const vddTolerance: Localized = Localized { en: "Tolerance", es: "Tolerancia" };
pub const vddToleranceHint: Localized = Localized {
    en: "The tolerance's width, when the two limits are not both given.",
    es: "El ancho de la tolerancia, cuando no se dan ambos límites.",
};
pub const vddNeedsSpec: Localized = Localized { en: "Give both limits or the tolerance.", es: "Da ambos límites o la tolerancia." };
pub const vddK: Localized = Localized { en: "Coverage factor k", es: "Factor de cobertura k" };
pub const vddKHint: Localized = Localized { en: "U = k·u; 2 covers about 95%.", es: "U = k·u; 2 cubre cerca de 95%." };
pub const vddKInvalid: Localized = Localized { en: "Enter a number from 0.5 to 10.", es: "Escribe un número de 0.5 a 10." };
pub const vddQMs: Localized = Localized { en: "Largest Q_MS allowed (%)", es: "Q_MS máximo permitido (%)" };
pub const vddQMp: Localized = Localized { en: "Largest Q_MP allowed (%)", es: "Q_MP máximo permitido (%)" };
pub const vddResolutionLimit: Localized =
    Localized { en: "Largest resolution allowed (% of the tolerance)", es: "Resolución máxima permitida (% de la tolerancia)" };
pub const vddLimitHint: Localized = Localized {
    en: "Common limits are 15%, 30% and 5%; use your own criteria where they differ.",
    es: "Los límites comunes son 15%, 30% y 5%; usa tus propios criterios donde difieran.",
};
pub const vddLimitInvalid: Localized = Localized { en: "Enter a percentage from 0.1 to 99.9.", es: "Escribe un porcentaje de 0.1 a 99.9." };
pub const vddValueInvalid: Localized = Localized { en: "Enter a number of 0 or more.", es: "Escribe un número de 0 o más." };
pub const vddPositive: Localized = Localized { en: "Enter a number above 0.", es: "Escribe un número mayor que 0." };
pub const acdLimitsHint: Localized = Localized { en: "Give one limit or both.", es: "Da un límite o ambos." };
pub const acdNeedsLimit: Localized =
    Localized { en: "Give a lower or an upper limit, or both.", es: "Da un límite inferior o superior, o ambos." };
pub const acdP1: Localized =
    Localized { en: "Acceptable fraction beyond a limit p₁ (%)", es: "Fracción aceptable fuera de un límite p₁ (%)" };
pub const acdP1Hint: Localized = Localized {
    en: "The share of parts beyond a limit that is still acceptable, such as 0.1.",
    es: "La parte de piezas fuera de un límite que todavía es aceptable, como 0.1.",
};
pub const acdAlpha: Localized = Localized { en: "Risk of a false alarm α", es: "Riesgo de falsa alarma α" };
pub const acdAlphaHint: Localized = Localized {
    en: "The chance of a signal when the process is at an acceptable level.",
    es: "La probabilidad de una señal cuando el proceso está en un nivel aceptable.",
};
pub const acdP2: Localized =
    Localized { en: "Rejectable fraction beyond a limit p₂ (%)", es: "Fracción rechazable fuera de un límite p₂ (%)" };
pub const acdP2Hint: Localized = Localized {
    en: "Optional: gives the subgroup size that meets both risks.",
    es: "Opcional: da el tamaño de subgrupo que cumple ambos riesgos.",
};
pub const acdP2Order: Localized = Localized {
    en: "The rejectable fraction must be above the acceptable one.",
    es: "La fracción rechazable debe ser mayor que la aceptable.",
};
pub const acdBeta: Localized = Localized { en: "Risk of missing it β", es: "Riesgo de no detectarla β" };
pub const acdBetaHint: Localized = Localized {
    en: "The chance of no signal when the process is at the rejectable level.",
    es: "La probabilidad de que no haya señal cuando el proceso está en el nivel rechazable.",
};
pub const acdRiskInvalid: Localized =
    Localized { en: "Enter a chance above 0 and below 0.5.", es: "Escribe una probabilidad mayor que 0 y menor que 0.5." };
pub const acdPercentInvalid: Localized =
    Localized { en: "Enter a percentage from 0.0001 to 49.9.", es: "Escribe un porcentaje de 0.0001 a 49.9." };
// P5: the multi-vari and variability charts, the measurement agreement plot and the realistic
// tolerance parallelogram.
pub const vrdResponse: Localized = Localized { en: "Response", es: "Respuesta" };
pub const vrdFactors: Localized = Localized { en: "Factors, from the outermost in", es: "Factores, del más externo al más interno" };
pub const vrdFactorsHint: Localized = Localized {
    en: "1 to {max} columns, numbers or text; each factor's levels are nested in the one before it, such as hour, then shaft, then position on the shaft.",
    es: "De 1 a {max} columnas, números o texto; los niveles de cada factor van anidados en el anterior, como hora, luego eje, luego posición en el eje.",
};
pub const vrdFactorsHintVariability: Localized = Localized {
    en: "1 to {max} columns, numbers or text, from the outermost in; the labels under the chart follow this order.",
    es: "De 1 a {max} columnas, números o texto, del más externo al más interno; las etiquetas bajo la gráfica siguen este orden.",
};
pub const vrdTooManyFactors: Localized = Localized { en: "Choose at most {max} factors.", es: "Elige como máximo {max} factores." };
pub const vrdTooManyLevels: Localized = Localized {
    en: "{name} has {count} levels; a factor may have at most {max}.",
    es: "{name} tiene {count} niveles; un factor puede tener como máximo {max}.",
};
pub const vrdCenter: Localized = Localized { en: "Join the groups'", es: "Unir las" };
pub const vrdMeans: Localized = Localized { en: "Means", es: "Medias" };
pub const vrdMedians: Localized = Localized { en: "Medians", es: "Medianas" };
pub const vrdModel: Localized = Localized { en: "How the factors relate", es: "Cómo se relacionan los factores" };
pub const vrdNested: Localized = Localized {
    en: "Nested (each level belongs to one level of the factor before it)",
    es: "Anidados (cada nivel pertenece a un nivel del factor anterior)",
};
pub const vrdCrossed: Localized = Localized {
    en: "Crossed (every level meets every level of the others)",
    es: "Cruzados (cada nivel se combina con cada nivel de los demás)",
};
pub const vrdSdChart: Localized = Localized {
    en: "Chart each combination's standard deviation below",
    es: "Graficar abajo la desviación estándar de cada combinación",
};
pub const mgdFirst: Localized = Localized { en: "First reading", es: "Primera lectura" };
pub const mgdSecond: Localized = Localized { en: "Second reading", es: "Segunda lectura" };
pub const mgdSecondHint: Localized = Localized {
    en: "The same parts measured again, one part a row, in the same order as the first reading.",
    es: "Las mismas piezas medidas otra vez, una pieza por fila, en el mismo orden que la primera lectura.",
};
pub const mgdSame: Localized = Localized { en: "Choose two different columns.", es: "Elige dos columnas diferentes." };
pub const mgdNeedsTwo: Localized =
    Localized { en: "This analysis needs two numeric columns.", es: "Este análisis necesita dos columnas numéricas." };
pub const mgdBand: Localized = Localized { en: "Spread across and along the line", es: "Dispersión a lo ancho y a lo largo de la línea" };
pub const mgdBandRange: Localized =
    Localized { en: "The band enclosing every point (Bhote's method)", es: "La banda que encierra todos los puntos (método de Bhote)" };
pub const mgdBandSd: Localized = Localized { en: "Six standard deviations", es: "Seis desviaciones estándar" };
pub const mgdGuide: Localized = Localized {
    en: "Least ratio of the parts' spread to the measurement's",
    es: "Cociente mínimo de la dispersión de las piezas entre la de la medición",
};
pub const mgdGuideHint: Localized = Localized { en: "Bhote asks for 6 or more.", es: "Bhote pide 6 o más." };
pub const mgdGuideInvalid: Localized = Localized { en: "Enter a number from 1 to 100.", es: "Escribe un número de 1 a 100." };
pub const mgdLevel: Localized = Localized { en: "Confidence level (%)", es: "Nivel de confianza (%)" };
pub const mgdLevelInvalid: Localized = Localized { en: "Enter a number from 50 to 99.99.", es: "Escribe un número de 50 a 99.99." };
pub const tpdCause: Localized = Localized { en: "Cause (X)", es: "Causa (X)" };
pub const tpdOutput: Localized = Localized { en: "Output (Y)", es: "Salida (Y)" };
pub const tpdOutputHint: Localized = Localized {
    en: "The output measured on the same units as the cause, one unit a row.",
    es: "La salida medida en las mismas unidades que la causa, una unidad por fila.",
};
pub const tpdSame: Localized = Localized { en: "Choose two different columns.", es: "Elige dos columnas diferentes." };
pub const tpdLsl: Localized =
    Localized { en: "Output's lower specification limit", es: "Límite inferior de especificación de la salida" };
pub const tpdUsl: Localized =
    Localized { en: "Output's upper specification limit", es: "Límite superior de especificación de la salida" };
pub const tpdSpecHint: Localized = Localized { en: "One limit or both.", es: "Un límite o los dos." };
pub const tpdNeedsLimit: Localized =
    Localized { en: "Enter at least one specification limit.", es: "Escribe al menos un límite de especificación." };
pub const tpdOrder: Localized =
    Localized { en: "The lower limit must be below the upper one.", es: "El límite inferior debe estar abajo del superior." };
pub const tpdBand: Localized = Localized { en: "Band around the line", es: "Banda alrededor de la recta" };
pub const tpdBandSigma: Localized =
    Localized { en: "A multiple of the scatter about the line", es: "Un múltiplo de la dispersión alrededor de la recta" };
pub const tpdBandEnclose: Localized =
    Localized { en: "Enclosing every point (Bhote's method)", es: "Que encierre todos los puntos (método de Bhote)" };
pub const tpdBandPrediction: Localized = Localized { en: "A prediction interval", es: "Un intervalo de predicción" };
pub const tpdK: Localized = Localized { en: "Multiple of the scatter", es: "Múltiplo de la dispersión" };
pub const tpdKHint: Localized = Localized {
    en: "3 takes in nearly every unit when the scatter is normal.",
    es: "3 abarca casi todas las unidades cuando la dispersión es normal.",
};
pub const tpdKInvalid: Localized = Localized { en: "Enter a number from 0.1 to 10.", es: "Escribe un número de 0.1 a 10." };
// P5's dominant-cause tools: components search, variables search and the concentration chart.
pub const dcdStage: Localized = Localized { en: "Stage", es: "Etapa" };
pub const dcdStageHint: Localized = Localized {
    en: "1 for the best and worst as built and rebuilt, 2 for a swap, 3 for the capping run.",
    es: "1 para la mejor y la peor tal como se armaron y rearmaron, 2 para un intercambio, 3 para la corrida de confirmación.",
};
pub const dcdPart: Localized = Localized { en: "Part swapped", es: "Pieza intercambiada" };
pub const dcdSetting: Localized = Localized { en: "Setting swapped", es: "Ajuste intercambiado" };
pub const dcdSwappedHint: Localized = Localized {
    en: "Blank in stage 1; several names separated by commas or + for a group swapped together.",
    es: "Vacía en la etapa 1; varios nombres separados por comas o + para un grupo intercambiado junto.",
};
pub const dcdBestUnit: Localized = Localized { en: "Best unit's result", es: "Resultado de la mejor unidad" };
pub const dcdBestUnitHint: Localized = Localized {
    en: "The best unit as built in stage 1; in a swap, the best unit with the worst unit's part.",
    es: "La mejor unidad tal como se armó en la etapa 1; en un intercambio, la mejor unidad con la pieza de la peor.",
};
pub const dcdWorstUnit: Localized = Localized { en: "Worst unit's result", es: "Resultado de la peor unidad" };
pub const dcdWorstUnitHint: Localized = Localized {
    en: "The worst unit as built in stage 1; in a swap, the worst unit with the best unit's part.",
    es: "La peor unidad tal como se armó en la etapa 1; en un intercambio, la peor unidad con la pieza de la mejor.",
};
pub const dcdBestSettings: Localized = Localized { en: "Best settings' result", es: "Resultado de los ajustes mejores" };
pub const dcdBestSettingsHint: Localized = Localized {
    en: "Every setting at its best level in stage 1; in a swap, the swapped settings at their marginal level.",
    es: "Todos los ajustes en su nivel mejor en la etapa 1; en un intercambio, los ajustes intercambiados en su nivel marginal.",
};
pub const dcdMarginalSettings: Localized = Localized { en: "Marginal settings' result", es: "Resultado de los ajustes marginales" };
pub const dcdMarginalSettingsHint: Localized = Localized {
    en: "Every setting at its marginal level in stage 1; in a swap, the swapped settings at their best level.",
    es: "Todos los ajustes en su nivel marginal en la etapa 1; en un intercambio, los ajustes intercambiados en su nivel mejor.",
};
pub const dcdSearchNote: Localized = Localized {
    en: "Whether higher or lower is better is read from stage 1: the best side is the one whose results are better.",
    es: "Si es mejor más alto o más bajo se lee de la etapa 1: el lado mejor es el que tiene mejores resultados.",
};
pub const dcdLayout: Localized = Localized { en: "Where the defects are", es: "Dónde están los defectos" };
pub const dcdZones: Localized = Localized { en: "By zone", es: "Por zona" };
pub const dcdGrid: Localized = Localized { en: "By position on a grid", es: "Por posición en una cuadrícula" };
pub const dcdZone: Localized = Localized { en: "Zone", es: "Zona" };
pub const dcdZoneHint: Localized = Localized {
    en: "Each defect's zone, or each zone once with its count.",
    es: "La zona de cada defecto, o cada zona una vez con su conteo.",
};
pub const dcdCounts: Localized = Localized { en: "Counts (optional)", es: "Conteos (opcional)" };
pub const dcdCountsHint: Localized = Localized {
    en: "How many defects each row stands for; without it, each row is one defect.",
    es: "Cuántos defectos representa cada fila; sin ella, cada fila es un defecto.",
};
pub const dcdAreas: Localized = Localized { en: "Zone areas (optional)", es: "Áreas de las zonas (opcional)" };
pub const dcdAreasHint: Localized = Localized {
    en: "Each zone's area, so a larger zone is expected to hold more defects; without it, the zones count alike.",
    es: "El área de cada zona, para que se espere que una zona más grande tenga más defectos; sin ella, las zonas cuentan igual.",
};
pub const dcdX: Localized = Localized { en: "X position", es: "Posición X" };
pub const dcdY: Localized = Localized { en: "Y position", es: "Posición Y" };
pub const dcdColumns: Localized = Localized { en: "Grid columns", es: "Columnas de la cuadrícula" };
pub const dcdRows: Localized = Localized { en: "Grid rows", es: "Filas de la cuadrícula" };
pub const dcdCellsHint: Localized = Localized {
    en: "A whole number from 1 to 100; together at least 2 cells.",
    es: "Un número entero de 1 a 100; juntas al menos 2 celdas.",
};
pub const dcdXFrom: Localized = Localized { en: "Part's left edge (optional)", es: "Borde izquierdo de la pieza (opcional)" };
pub const dcdXTo: Localized = Localized { en: "Part's right edge (optional)", es: "Borde derecho de la pieza (opcional)" };
pub const dcdYFrom: Localized = Localized { en: "Part's bottom edge (optional)", es: "Borde inferior de la pieza (opcional)" };
pub const dcdYTo: Localized = Localized { en: "Part's top edge (optional)", es: "Borde superior de la pieza (opcional)" };
pub const dcdExtentHint: Localized = Localized {
    en: "Both edges or neither; without them, the grid spans the positions given.",
    es: "Ambos bordes o ninguno; sin ellos, la cuadrícula abarca las posiciones dadas.",
};
pub const dcdExtentOrder: Localized =
    Localized { en: "Give both edges, the first below the second.", es: "Da ambos bordes, el primero menor que el segundo." };
pub const dcdSeed: Localized = Localized { en: "Seed", es: "Semilla" };
pub const dcdSeedHint: Localized = Localized {
    en: "Any whole number; the same seed gives the same simulated chance.",
    es: "Cualquier número entero; la misma semilla da la misma probabilidad simulada.",
};
pub const dcdSimulations: Localized = Localized { en: "Simulations", es: "Simulaciones" };
pub const dcdSimulationsHint: Localized = Localized {
    en: "Used only when some places expect fewer than 5 defects and there are too many to count every way they can fall: from 100 to 1,000,000.",
    es: "Solo se usan cuando algunos lugares esperan menos de 5 defectos y son demasiados para contar cada forma en que pueden caer: de 100 a 1,000,000.",
};
pub const dcdWholeInvalid: Localized =
    Localized { en: "Enter a whole number in range.", es: "Escribe un número entero dentro del rango." };
pub const dcdNoPicture: Localized = Localized {
    en: "StatLab counts defects by zone or by position; it does not mark them on a picture of the part.",
    es: "StatLab cuenta los defectos por zona o por posición; no los marca sobre una imagen de la pieza.",
};

// Pre-Control and the OEE calculator (P5).
pub const pcdColumn: Localized = Localized { en: "Readings in production order", es: "Lecturas en orden de producción" };
pub const pcdColumnHint: Localized = Localized {
    en: "Single readings while qualifying, then two consecutive pieces at each sample.",
    es: "Lecturas sueltas al calificar, luego dos piezas consecutivas en cada muestra.",
};
pub const pcdSpec: Localized = Localized { en: "Specification", es: "Especificación" };
pub const pcdLsl: Localized = Localized { en: "Lower specification limit", es: "Límite inferior de especificación" };
pub const pcdUsl: Localized = Localized { en: "Upper specification limit", es: "Límite superior de especificación" };
pub const pcdTarget: Localized = Localized { en: "Target (one limit only)", es: "Objetivo (solo con un límite)" };
pub const pcdTargetHint: Localized = Localized {
    en: "With an upper limit alone, the green zone runs from the target (0 if empty) to halfway to the limit; a lower limit alone needs a target.",
    es: "Con solo un límite superior, la zona verde va del objetivo (0 si está vacío) a medio camino al límite; un límite inferior solo necesita un objetivo.",
};
pub const pcdNeedsLimit: Localized =
    Localized { en: "Give a lower or an upper limit, or both.", es: "Da un límite inferior o superior, o ambos." };
pub const pcdTargetBoth: Localized =
    Localized { en: "With both limits, leave the target empty.", es: "Con ambos límites, deja vacío el objetivo." };
pub const pcdTargetNeeded: Localized =
    Localized { en: "With only a lower limit, give a target above it.", es: "Con solo un límite inferior, da un objetivo mayor que él." };
pub const pcdTargetAbove: Localized = Localized {
    en: "With only an upper limit, the target must be below it.",
    es: "Con solo un límite superior, el objetivo debe ser menor que él.",
};
pub const oedEntry: Localized = Localized { en: "Data", es: "Datos" };
pub const oedColumns: Localized =
    Localized { en: "Columns, one row per shift, day or line", es: "Columnas, una fila por turno, día o línea" };
pub const oedNumbers: Localized = Localized { en: "Numbers for one period", es: "Números de un periodo" };
pub const oedLabels: Localized = Localized { en: "Row names (optional)", es: "Nombres de las filas (opcional)" };
pub const oedPlanned: Localized = Localized { en: "Planned production time", es: "Tiempo de producción planificado" };
pub const oedLossesHow: Localized = Localized { en: "Availability losses", es: "Pérdidas de disponibilidad" };
pub const oedDowntimeOne: Localized = Localized { en: "Downtime in one figure", es: "Tiempo de paro en una cifra" };
pub const oedDowntimeSplit: Localized = Localized { en: "Breakdowns and setups apart", es: "Averías y preparaciones por separado" };
pub const oedDowntime: Localized = Localized { en: "Downtime (optional)", es: "Tiempo de paro (opcional)" };
pub const oedBreakdowns: Localized = Localized { en: "Breakdowns (optional)", es: "Averías (opcional)" };
pub const oedSetups: Localized = Localized { en: "Setups and adjustments (optional)", es: "Preparaciones y ajustes (opcional)" };
pub const oedSmallStops: Localized = Localized { en: "Small stops (optional)", es: "Paradas menores (opcional)" };
pub const oedSmallStopsHint: Localized = Localized {
    en: "Time lost to brief stops and idling; the rest of the speed loss is reduced speed.",
    es: "Tiempo perdido en paradas breves y en vacío; el resto de la pérdida de velocidad es velocidad reducida.",
};
pub const oedCycle: Localized = Localized { en: "Ideal cycle time column (optional)", es: "Columna del tiempo de ciclo ideal (opcional)" };
pub const oedCycleValue: Localized = Localized { en: "Ideal cycle time", es: "Tiempo de ciclo ideal" };
pub const oedCycleHint: Localized = Localized {
    en: "The fastest the machine is designed to make one part; one number for every row, or a column above.",
    es: "Lo más rápido que la máquina está diseñada para hacer una pieza; un número para todas las filas, o una columna arriba.",
};
pub const oedTotal: Localized = Localized { en: "Total count", es: "Cantidad total" };
pub const oedGood: Localized = Localized { en: "Good count", es: "Cantidad buena" };
pub const oedStartup: Localized = Localized { en: "Startup rejects (optional)", es: "Rechazos de arranque (opcional)" };
pub const oedTimeUnit: Localized = Localized { en: "Unit of the times", es: "Unidad de los tiempos" };
pub const oedCycleUnit: Localized = Localized { en: "Unit of the ideal cycle time", es: "Unidad del tiempo de ciclo ideal" };
pub const oedMinutes: Localized = Localized { en: "Minutes", es: "Minutos" };
pub const oedHours: Localized = Localized { en: "Hours", es: "Horas" };
pub const oedSeconds: Localized = Localized { en: "Seconds", es: "Segundos" };
pub const oedNeedsCycle: Localized =
    Localized { en: "Give the ideal cycle time: a column or one number.", es: "Da el tiempo de ciclo ideal: una columna o un número." };
pub const oedGoodOver: Localized =
    Localized { en: "The good count must not be above the total.", es: "La cantidad buena no debe ser mayor que la total." };
pub const oedDowntimeOver: Localized =
    Localized { en: "The downtime must be below the planned time.", es: "El tiempo de paro debe ser menor que el planificado." };
pub const oedNotNegative: Localized = Localized { en: "Enter a number of 0 or more.", es: "Escribe un número de 0 o más." };
pub const oedPositive: Localized = Localized { en: "Enter a number above 0.", es: "Escribe un número mayor que 0." };
pub const ecdData: Localized = Localized { en: "Data", es: "Datos" };
pub const ecdTwoColumns: Localized = Localized { en: "Each group in its own column", es: "Cada grupo en su propia columna" };
pub const ecdStacked: Localized = Localized {
    en: "Both groups in one column, with a column naming each row's group",
    es: "Ambos grupos en una columna, con una columna que nombra el grupo de cada fila",
};
pub const ecdFirst: Localized = Localized { en: "First group", es: "Primer grupo" };
pub const ecdSecond: Localized = Localized { en: "Second group", es: "Segundo grupo" };
pub const ecdTwoHint: Localized = Localized {
    en: "The test counts how far one group's values reach past the other's at the top and at the bottom.",
    es: "La prueba cuenta cuánto pasan los valores de un grupo a los del otro arriba y abajo.",
};
pub const ecdSame: Localized = Localized { en: "Choose two different columns.", es: "Elige dos columnas distintas." };
pub const ecdSamples: Localized = Localized { en: "Values", es: "Valores" };
pub const ecdGroups: Localized = Localized { en: "Groups", es: "Grupos" };
pub const ecdGroupsHint: Localized = Localized {
    en: "A column with exactly two values, such as A and B, naming each row's group.",
    es: "Una columna con exactamente dos valores, como A y B, que nombra el grupo de cada fila.",
};
pub const bcdBetter: Localized = Localized { en: "B: units made the better way", es: "B: unidades hechas de la forma mejor" };
pub const bcdCurrent: Localized = Localized { en: "C: units made the current way", es: "C: unidades hechas de la forma actual" };
pub const bcdHint: Localized = Localized {
    en: "Usually 3 of each, made and measured in random order.",
    es: "Normalmente 3 de cada una, hechas y medidas en orden aleatorio.",
};
pub const bcdDirection: Localized = Localized { en: "Better values are", es: "Los valores mejores son" };
pub const bcdHigher: Localized = Localized { en: "Higher", es: "Más altos" };
pub const bcdLower: Localized = Localized { en: "Lower", es: "Más bajos" };
pub const pcdColumns: Localized = Localized { en: "Characteristics", es: "Características" };
pub const pcdColumnsHint: Localized = Localized {
    en: "One column for each characteristic measured, one row for each unit.",
    es: "Una columna por cada característica medida, una fila por cada unidad.",
};
pub const psdColumns: Localized = Localized { en: "Process parameters", es: "Parámetros del proceso" };
pub const psdColumnsHint: Localized = Localized {
    en: "One column for each setting or reading recorded while each unit was made, one row for each unit.",
    es: "Una columna por cada ajuste o lectura registrada al hacer cada unidad, una fila por cada unidad.",
};
pub const pcdStatus: Localized = Localized { en: "Good/bad column", es: "Columna de bueno/malo" };
pub const pcdStatusHint: Localized = Localized {
    en: "A column with two values, one for the good units and one for the bad.",
    es: "Una columna con dos valores, uno para las unidades buenas y otro para las malas.",
};
pub const pcdStatusAmong: Localized =
    Localized { en: "The good/bad column cannot also be compared.", es: "La columna de bueno/malo no puede compararse también." };
pub const pcdGood: Localized = Localized { en: "Value that means good", es: "Valor que significa bueno" };
pub const pcdGoodHint: Localized = Localized {
    en: "As written in the good/bad column ({values}); capitals do not matter.",
    es: "Como está escrito en la columna de bueno/malo ({values}); las mayúsculas no importan.",
};
pub const pcdGoodMissing: Localized =
    Localized { en: "Type the value that marks a good unit.", es: "Escribe el valor que marca una unidad buena." };
// P9: trend analysis and decomposition.
pub const tsdColumn: Localized = Localized { en: "Series", es: "Serie" };
pub const tsdColumnHint: Localized = Localized {
    en: "One value per period, in time order; empty cells are left out and keep their place.",
    es: "Un valor por periodo, en orden de tiempo; las celdas vacías se dejan fuera y conservan su lugar.",
};
pub const tsdModel: Localized = Localized { en: "Model type", es: "Tipo de modelo" };
pub const tsdLinear: Localized = Localized { en: "Linear", es: "Lineal" };
pub const tsdQuadratic: Localized = Localized { en: "Quadratic", es: "Cuadrático" };
pub const tsdExponential: Localized = Localized { en: "Exponential growth", es: "Crecimiento exponencial" };
pub const tsdScurve: Localized = Localized { en: "S-curve (Pearl-Reed logistic)", es: "Curva S (logística de Pearl-Reed)" };
pub const tsdLinearHint: Localized =
    Localized { en: "A straight line: the same change every period.", es: "Una recta: el mismo cambio cada periodo." };
pub const tsdQuadraticHint: Localized = Localized {
    en: "A curve that bends up or down: the change grows or shrinks steadily.",
    es: "Una curva que se dobla hacia arriba o hacia abajo: el cambio crece o se reduce de forma constante.",
};
pub const tsdExponentialHint: Localized = Localized {
    en: "Growth or decline by the same share every period; every value above 0.",
    es: "Crecimiento o descenso en la misma proporción cada periodo; todos los valores mayores que 0.",
};
pub const tsdScurveHint: Localized = Localized {
    en: "A rise or fall that levels off toward a ceiling or floor; every value above 0.",
    es: "Una subida o bajada que se nivela hacia un techo o un piso; todos los valores mayores que 0.",
};
pub const tsdForecasts: Localized = Localized { en: "Number of forecasts", es: "Número de pronósticos" };
pub const tsdForecastsBad: Localized = Localized { en: "A whole number from 0 to 1000.", es: "Un número entero de 0 a 1000." };
pub const tsdOrigin: Localized = Localized { en: "Forecast origin (optional)", es: "Origen del pronóstico (opcional)" };
pub const tsdOriginHint: Localized = Localized {
    en: "The last row to fit; the rows after it show how the forecasts would have done. Empty: every row.",
    es: "La última fila que se ajusta; las filas después muestran cómo habrían salido los pronósticos. Vacío: todas las filas.",
};
pub const tsdOriginBad: Localized = Localized { en: "A whole row number, 1 or more.", es: "Un número de fila entero, 1 o más." };
pub const dcdColumnHint: Localized = Localized {
    en: "One value per period, in time order, with no empty cells within the series.",
    es: "Un valor por periodo, en orden de tiempo, sin celdas vacías dentro de la serie.",
};
pub const dcdLength: Localized = Localized { en: "Seasonal length", es: "Longitud estacional" };
pub const dcdLengthHint: Localized = Localized {
    en: "The periods in one season: 12 for months, 4 for quarters, 7 for days of the week.",
    es: "Los periodos de una estación: 12 para meses, 4 para trimestres, 7 para días de la semana.",
};
pub const dcdLengthBad: Localized = Localized { en: "A whole number from 2 to 1000.", es: "Un número entero de 2 a 1000." };
pub const dcdModel: Localized = Localized { en: "Model type", es: "Tipo de modelo" };
pub const dcdMultiplicative: Localized = Localized {
    en: "Multiplicative: the seasonal swings grow with the level",
    es: "Multiplicativo: las oscilaciones estacionales crecen con el nivel",
};
pub const dcdAdditive: Localized =
    Localized { en: "Additive: the seasonal swings stay the same size", es: "Aditivo: las oscilaciones estacionales mantienen su tamaño" };
pub const dcdComponents: Localized = Localized { en: "Model components", es: "Componentes del modelo" };
pub const dcdTrendSeasonal: Localized = Localized { en: "Trend plus seasonal", es: "Tendencia más estacional" };
pub const dcdSeasonalOnly: Localized = Localized { en: "Seasonal only", es: "Solo estacional" };
pub const dcdFirst: Localized = Localized { en: "First value’s place in the season", es: "Lugar del primer valor en la estación" };
pub const dcdFirstHint: Localized = Localized {
    en: "1 when the series starts at the start of a season, such as January; 4 if it starts in April.",
    es: "1 cuando la serie empieza al inicio de una estación, como enero; 4 si empieza en abril.",
};
pub const dcdFirstBad: Localized = Localized { en: "A whole number, 1 or more.", es: "Un número entero, 1 o más." };
pub const dcdFirstBeyond: Localized = Localized { en: "At most the seasonal length.", es: "Como máximo la longitud estacional." };
// P9: cluster observations and cluster variables.
pub const cldColumns: Localized = Localized { en: "Variables", es: "Variables" };
pub const cldColumnsHint: Localized = Localized {
    en: "2 to 50 numeric columns, one measurement each; a row with a missing value is left out.",
    es: "De 2 a 50 columnas numéricas, una medición cada una; una fila con un valor faltante se deja fuera.",
};
pub const cldColumnsHintVariables: Localized = Localized {
    en: "2 to 50 numeric columns, the variables to group; a row with a missing value is left out.",
    es: "De 2 a 50 columnas numéricas, las variables que agrupar; una fila con un valor faltante se deja fuera.",
};
pub const cldTooMany: Localized = Localized { en: "Choose at most 50 columns.", es: "Elige como máximo 50 columnas." };
pub const cldLabels: Localized = Localized { en: "Observation labels (optional)", es: "Etiquetas de las observaciones (opcional)" };
pub const cldLabelsHint: Localized = Localized {
    en: "A column naming each row, such as a part or a lot; without one, rows go by their numbers.",
    es: "Una columna que nombra cada fila, como una pieza o un lote; sin ella, las filas van por su número.",
};
pub const cldStandardize: Localized = Localized { en: "Standardize the variables", es: "Estandarizar las variables" };
pub const cldDistance: Localized = Localized { en: "Distance", es: "Distancia" };
pub const cldEuclidean: Localized = Localized { en: "Euclidean", es: "Euclidiana" };
pub const cldSquaredEuclidean: Localized = Localized { en: "Squared Euclidean", es: "Euclidiana al cuadrado" };
pub const cldManhattan: Localized = Localized { en: "Manhattan", es: "Manhattan" };
pub const cldPearson: Localized = Localized { en: "Pearson", es: "Pearson" };
pub const cldSquaredPearson: Localized = Localized { en: "Squared Pearson", es: "Pearson al cuadrado" };
pub const cldCorrelation: Localized = Localized { en: "Correlation (1 − r)", es: "Correlación (1 − r)" };
pub const cldAbsolute: Localized = Localized { en: "Absolute correlation (1 − |r|)", es: "Correlación absoluta (1 − |r|)" };
pub const cldLinkage: Localized = Localized { en: "Linkage", es: "Enlace" };
pub const cldSingle: Localized = Localized { en: "Single", es: "Simple" };
pub const cldComplete: Localized = Localized { en: "Complete", es: "Completo" };
pub const cldAverage: Localized = Localized { en: "Average", es: "Promedio" };
pub const cldCentroid: Localized = Localized { en: "Centroid", es: "Centroide" };
pub const cldMedian: Localized = Localized { en: "Median", es: "Mediana" };
pub const cldMcquitty: Localized = Localized { en: "McQuitty", es: "McQuitty" };
pub const cldWard: Localized = Localized { en: "Ward", es: "Ward" };
pub const cldPartition: Localized = Localized { en: "Final partition", es: "Partición final" };
pub const cldByClusters: Localized = Localized { en: "Number of clusters", es: "Número de conglomerados" };
pub const cldBySimilarity: Localized = Localized { en: "Similarity level", es: "Nivel de similitud" };
pub const cldClusters: Localized = Localized { en: "Number of clusters", es: "Número de conglomerados" };
pub const cldClustersInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 2000.", es: "Escribe un número entero de 1 a 2000." };
pub const cldSimilarity: Localized = Localized { en: "Similarity level", es: "Nivel de similitud" };
pub const cldSimilarityHint: Localized = Localized {
    en: "Joins are made in order while their similarity is at least this; 100 means identical items, 0 the farthest pair.",
    es: "Las uniones se hacen en orden mientras su similitud sea al menos esta; 100 significa elementos idénticos y 0 el par más lejano.",
};

// Autocorrelation, partial autocorrelation and cross correlation (P9).
pub const cgdColumn: Localized = Localized { en: "Series, in time order", es: "Serie, en orden de tiempo" };
pub const cgdColumnHint: Localized = Localized {
    en: "Readings taken at even intervals; empty cells at the ends are left out, a gap inside is refused.",
    es: "Lecturas tomadas a intervalos regulares; las celdas vacías en los extremos se dejan fuera y un hueco intermedio se rechaza.",
};
pub const cgdX: Localized = Localized { en: "First series (the one that may lead)", es: "Primera serie (la que puede adelantarse)" };
pub const cgdY: Localized = Localized { en: "Second series", es: "Segunda serie" };
pub const cgdXHint: Localized = Localized {
    en: "A peak at a negative lag means this series leads the second.",
    es: "Un pico en un rezago negativo indica que esta serie se adelanta a la segunda.",
};
pub const cgdLags: Localized = Localized { en: "Number of lags", es: "Número de rezagos" };
pub const cgdLagsHint: Localized = Localized {
    en: "Blank for the default: n/4 for up to 240 values, √n + 45 above. At most n/2 and 1000.",
    es: "En blanco para el de omisión: n/4 hasta 240 valores, √n + 45 por encima. A lo más n/2 y 1000.",
};
pub const cgdCrossLagsHint: Localized = Localized {
    en: "Each way. Blank for the default: √n + 10. At most n/2 and 1000.",
    es: "En cada sentido. En blanco para el de omisión: √n + 10. A lo más n/2 y 1000.",
};
pub const cgdDifference: Localized = Localized { en: "Differences at lag", es: "Diferencias en el rezago" };
pub const cgdDifferenceHint: Localized = Localized {
    en: "0 for none; 1 takes out a trend, 12 a monthly season.",
    es: "0 para ninguna; 1 quita una tendencia, 12 una temporada mensual.",
};
pub const cgdWholeOne: Localized = Localized { en: "Enter a whole number from 1 to 1000.", es: "Escribe un número entero de 1 a 1000." };
pub const cgdWholeZero: Localized =
    Localized { en: "Enter a whole number of 0 or more.", es: "Escribe un número entero de 0 en adelante." };
pub const cgdSame: Localized = Localized { en: "Choose two different columns.", es: "Elige dos columnas distintas." };
// P11: correspondence analysis.
pub const caData: Localized = Localized { en: "Data", es: "Datos" };
pub const caRaw: Localized =
    Localized { en: "Two columns of categories, one row per item", es: "Dos columnas de categorías, una fila por elemento" };
pub const caTable: Localized = Localized { en: "A table typed in columns of counts", es: "Una tabla escrita en columnas de conteos" };
pub const caMultiple: Localized = Localized {
    en: "Several columns of categories (multiple correspondence analysis)",
    es: "Varias columnas de categorías (correspondencia múltiple)",
};
pub const caRows: Localized = Localized { en: "Rows of the table", es: "Filas de la tabla" };
pub const caRowsHint: Localized = Localized {
    en: "The column whose categories are the table's rows, such as the complaint.",
    es: "La columna cuyas categorías son las filas de la tabla, como la queja.",
};
pub const caColumns: Localized = Localized { en: "Columns of the table", es: "Columnas de la tabla" };
pub const caColumnsHint: Localized = Localized {
    en: "The column whose categories are the table's columns, such as the sales channel.",
    es: "La columna cuyas categorías son las columnas de la tabla, como el canal de venta.",
};
pub const caFrequencies: Localized = Localized { en: "Frequencies (optional)", es: "Frecuencias (opcional)" };
pub const caFrequenciesHint: Localized = Localized {
    en: "How many times each row of data counts; without it, each counts once.",
    es: "Cuántas veces cuenta cada fila de datos; sin ella, cada una cuenta una vez.",
};
pub const caNames: Localized = Localized { en: "Names of the rows (optional)", es: "Nombres de las filas (opcional)" };
pub const caNamesHint: Localized = Localized {
    en: "A column with a name for each row of the table; without it, the rows are numbered.",
    es: "Una columna con un nombre por cada fila de la tabla; sin ella, las filas se numeran.",
};
pub const caCounts: Localized = Localized { en: "Columns of counts", es: "Columnas de conteos" };
pub const caCountsHint: Localized = Localized {
    en: "2 to 100 columns, each a column of the table; an empty cell counts as 0.",
    es: "De 2 a 100 columnas, cada una una columna de la tabla; una celda vacía cuenta como 0.",
};
pub const caVariables: Localized = Localized { en: "Variables", es: "Variables" };
pub const caVariablesHint: Localized = Localized {
    en: "2 to 50 columns of categories, 100 categories at most in all; rows with a missing value in any of them are left out.",
    es: "De 2 a 50 columnas de categorías, con 100 categorías como máximo en total; las filas con un valor faltante en cualquiera se dejan fuera.",
};
pub const caExtraVariables: Localized = Localized { en: "Supplementary variables (optional)", es: "Variables suplementarias (opcional)" };
pub const caExtraVariablesHint: Localized = Localized {
    en: "Their categories are placed on the map but do not draw it.",
    es: "Sus categorías se colocan en el mapa, pero no lo trazan.",
};
pub const caExtraRows: Localized = Localized { en: "Supplementary rows (optional)", es: "Filas suplementarias (opcional)" };
pub const caExtraColumns: Localized = Localized { en: "Supplementary columns (optional)", es: "Columnas suplementarias (opcional)" };
pub const caExtraHint: Localized = Localized {
    en: "Their names, separated by semicolons: they are placed on the map but do not draw it.",
    es: "Sus nombres, separados por punto y coma: se colocan en el mapa, pero no lo trazan.",
};
pub const caUnknown: Localized = Localized { en: "The table has nothing called {name}.", es: "La tabla no tiene nada llamado {name}." };
pub const caTooMany: Localized = Localized {
    en: "{name} has {count} categories: choose one with at most {max}.",
    es: "{name} tiene {count} categorías: elige una con {max} como máximo.",
};
pub const caComponents: Localized = Localized { en: "Number of axes", es: "Número de ejes" };
pub const caComponentsHint: Localized = Localized { en: "2 draw one map; 3 or more, three.", es: "2 dibujan un mapa; 3 o más, tres." };
pub const caComponentsRange: Localized = Localized { en: "Give a whole number from 1 to 10.", es: "Da un número entero de 1 a 10." };
pub const caMap: Localized = Localized { en: "Map", es: "Mapa" };
pub const caSymmetric: Localized = Localized { en: "Symmetric", es: "Simétrico" };
pub const caRowMap: Localized = Localized { en: "Rows among the columns", es: "Filas entre las columnas" };
pub const caColumnMap: Localized = Localized { en: "Columns among the rows", es: "Columnas entre las filas" };
pub const caTables: Localized =
    Localized { en: "The table, its expected counts, residuals and profiles", es: "La tabla, sus conteos esperados, residuos y perfiles" };
// P12: the decision tree.
pub const dtNoColumns: Localized = Localized {
    en: "A decision tree needs a column to predict and at least one other to predict it from.",
    es: "Un árbol de decisión necesita una columna que predecir y al menos otra a partir de la cual predecirla.",
};
pub const dtResponse: Localized = Localized { en: "Response", es: "Respuesta" };
pub const dtResponseHint: Localized = Localized {
    en: "The column to predict: a measurement, or the class each row belongs to. A row without one is predicted.",
    es: "La columna que se predice: una medición, o la clase a la que pertenece cada fila. Una fila sin ella se predice.",
};
pub const dtClasses: Localized = Localized { en: "These numbers name classes", es: "Estos números nombran clases" };
pub const dtClassesCount: Localized = Localized {
    en: "A response in classes needs from 2 to {max} of them; this column has {count}.",
    es: "Una respuesta en clases necesita de 2 a {max}; esta columna tiene {count}.",
};
pub const dtTooManyPredictors: Localized = Localized { en: "Choose at most 50 predictors.", es: "Elige como máximo 50 predictores." };
pub const dtCategoricalHint: Localized = Localized {
    en: "Columns whose values are groups, such as a supplier or a shift; a question can send any set of them one way.",
    es: "Columnas cuyos valores son grupos, como un proveedor o un turno; una pregunta puede enviar cualquier conjunto de ellos hacia un lado.",
};
pub const dtPrior: Localized = Localized { en: "How common each class is", es: "Qué tan común es cada clase" };
pub const dtPriors: Localized = Localized { en: "Chances, one for each class", es: "Probabilidades, una por clase" };
pub const dtPriorsCount: Localized =
    Localized { en: "Give one for each of the {count} classes.", es: "Da una por cada una de las {count} clases." };
pub const dtValidation: Localized = Localized { en: "How to judge the tree", es: "Cómo juzgar el árbol" };
pub const dtFoldsChoice: Localized = Localized {
    en: "In turns: each part of the rows judges a tree grown on the rest",
    es: "Por turnos: cada parte de las filas juzga un árbol crecido con las demás",
};
pub const dtHeldChoice: Localized = Localized { en: "By a share of the rows held back", es: "Con una parte de las filas apartada" };
pub const dtNoneChoice: Localized =
    Localized { en: "On the same rows it was grown on (flatters it)", es: "Con las mismas filas con que creció (lo favorece)" };
pub const dtFolds: Localized = Localized { en: "Number of parts (folds)", es: "Número de partes (pliegues)" };
pub const dtFoldsHint: Localized = Localized {
    en: "Each part is also set aside while the size is chosen among the others, so 10 parts grow 56 trees. Rows times predictors can come to about 350,000 with 10 parts and 1,250,000 with 5.",
    es: "Cada parte también se aparta mientras el tamaño se elige entre las demás, así que 10 partes hacen crecer 56 árboles. Las filas por los predictores pueden llegar a unas 350,000 con 10 partes y 1,250,000 con 5.",
};
pub const dtFoldsHeld: Localized =
    Localized { en: "Parts of the other rows that choose the size", es: "Partes de las demás filas que eligen el tamaño" };
pub const dtFoldsHeldHint: Localized = Localized {
    en: "So that the rows held back only judge. Rows times predictors can come to about 1,800,000 with 10 parts.",
    es: "Para que las filas apartadas solo juzguen. Las filas por los predictores pueden llegar a unas 1,800,000 con 10 partes.",
};
pub const dtFoldsInvalid: Localized = Localized { en: "Enter a whole number from 3 to 50.", es: "Escribe un número entero de 3 a 50." };
pub const dtShare: Localized = Localized { en: "Share held back, from 0.05 to 0.9", es: "Parte apartada, de 0.05 a 0.9" };
pub const dtShareInvalid: Localized = Localized { en: "Enter a number between 0.05 and 0.9.", es: "Escribe un número entre 0.05 y 0.9." };
pub const dtGroups: Localized = Localized { en: "Rows that belong together (optional)", es: "Filas que van juntas (opcional)" };
pub const dtGroupsHint: Localized = Localized {
    en: "A batch or part number: all the rows of one stay on the same side, so none judges a tree that has seen its companions.",
    es: "Un lote o número de pieza: todas las filas de uno quedan del mismo lado, para que ninguna juzgue un árbol que ya vio a sus compañeras.",
};
pub const dtSeedHint: Localized = Localized {
    en: "The rows are shared out by chance from this number; the same seed gives the same tree and the same accuracy.",
    es: "Las filas se reparten al azar a partir de este número; la misma semilla da el mismo árbol y la misma exactitud.",
};
pub const dtSize: Localized = Localized { en: "Size of the tree", es: "Tamaño del árbol" };
pub const dtOneSe: Localized = Localized {
    en: "The smallest within one standard error of the best (recommended)",
    es: "El menor a no más de un error estándar del mejor (recomendado)",
};
pub const dtSmallest: Localized = Localized { en: "The one with the smallest error", es: "El de menor error" };
pub const dtLeavesChoice: Localized = Localized { en: "At most this many leaves", es: "Como máximo este número de hojas" };
pub const dtLeaves: Localized = Localized { en: "Leaves", es: "Hojas" };
pub const dtLeavesInvalid: Localized = Localized { en: "Enter a whole number from 1 to 200.", es: "Escribe un número entero de 1 a 200." };
pub const dtDepth: Localized = Localized { en: "Most questions in a row (optional)", es: "Máximo de preguntas seguidas (opcional)" };
pub const dtDepthHint: Localized = Localized { en: "Leave it empty for no limit.", es: "Déjalo vacío para no poner límite." };
pub const dtDepthInvalid: Localized = Localized { en: "Enter a whole number from 1 to 100.", es: "Escribe un número entero de 1 a 100." };
pub const dtSplit: Localized = Localized { en: "Fewest rows to ask a question of", es: "Mínimo de filas para hacer una pregunta" };
pub const dtSplitInvalid: Localized =
    Localized { en: "Enter a whole number from 2 to 100,000.", es: "Escribe un número entero de 2 a 100,000." };
pub const dtLeaf: Localized = Localized { en: "Fewest rows in a leaf", es: "Mínimo de filas en una hoja" };
pub const dtLeafHint: Localized = Localized {
    en: "A leaf is an end of the tree, where a prediction is made.",
    es: "Una hoja es un extremo del árbol, donde se hace una predicción.",
};
pub const dtLeafInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 100,000.", es: "Escribe un número entero de 1 a 100,000." };
// P12: model comparison.
pub const cmpNoColumns: Localized = Localized {
    en: "Comparing models needs a column to predict and at least one other to predict it from.",
    es: "Comparar modelos necesita una columna que predecir y al menos otra a partir de la cual predecirla.",
};
pub const cmpCategoricalHint: Localized = Localized {
    en: "Columns whose values are groups, such as a supplier or a shift, of up to 50 kinds each.",
    es: "Columnas cuyos valores son grupos, como un proveedor o un turno, de hasta 50 tipos cada una.",
};
pub const cmpCandidates: Localized = Localized { en: "Models to compare with guessing", es: "Modelos que se comparan con suponer" };
pub const cmpCandidatesHint: Localized = Localized {
    en: "The regressions need every predictor in a row, so rows with gaps are left out while one is ticked. The last two take the longest; with many rows it can take a minute. With every model and 10 parts there is room for about 6,500 rows of 10 predictors, and fewer with more predictors or classes.",
    es: "Las regresiones necesitan todos los predictores de una fila, así que las filas con huecos quedan fuera mientras una esté marcada. Los dos últimos son los que más tardan; con muchas filas puede tomar un minuto. Con todos los modelos y 10 partes caben unas 6,500 filas de 10 predictores, y menos con más predictores o clases.",
};
pub const cmpNoCandidates: Localized = Localized { en: "Tick at least one model.", es: "Marca al menos un modelo." };
pub const cmpLinear: Localized =
    Localized { en: "Regression: each predictor's own effect", es: "Regresión: el efecto propio de cada predictor" };
pub const cmpInteractions: Localized = Localized {
    en: "Regression with interactions: every pair of predictors too",
    es: "Regresión con interacciones: también cada par de predictores",
};
pub const cmpQuadratic: Localized = Localized {
    en: "Quadratic regression: interactions and the continuous predictors' squares",
    es: "Regresión cuadrática: interacciones y los cuadrados de los predictores continuos",
};
pub const cmpTree: Localized = Localized { en: "Decision tree", es: "Árbol de decisión" };
pub const cmpForest: Localized = Localized { en: "Random forest", es: "Bosque aleatorio" };
pub const cmpBoosting: Localized = Localized { en: "Gradient boosting", es: "Potenciación del gradiente" };
pub const cmpMeasure: Localized = Localized { en: "Rank the models by", es: "Ordenar los modelos por" };
pub const cmpMeasureLoss: Localized = Localized {
    en: "The chance they gave to what happened (log loss)",
    es: "La probabilidad que dieron a lo que pasó (pérdida logarítmica)",
};
pub const cmpMeasureWrong: Localized =
    Localized { en: "The share of rows put in the wrong class", es: "La proporción de filas puestas en la clase equivocada" };
pub const cmpFoldsHint: Localized = Localized {
    en: "The rows are split into this many parts, the same for every model; each is predicted by models that learned from the others.",
    es: "Las filas se dividen en este número de partes, las mismas para todos los modelos; cada una se predice con modelos que aprendieron de las demás.",
};
pub const cmpFoldsInvalid: Localized = Localized { en: "Enter a whole number from 3 to 20.", es: "Escribe un número entero de 3 a 20." };
pub const cmpAlpha: Localized =
    Localized { en: "Significance level for telling models apart", es: "Nivel de significancia para distinguir los modelos" };
pub const cmpAlphaHint: Localized = Localized {
    en: "A smaller one asks for a clearer difference, and leaves more models that cannot be told from the best.",
    es: "Uno menor pide una diferencia más clara, y deja más modelos que no se distinguen del mejor.",
};
pub const cmpAlphaInvalid: Localized = Localized { en: "Enter a number from 0.0001 to 0.4.", es: "Escribe un número de 0.0001 a 0.4." };
pub const cmpSeedHint: Localized = Localized {
    en: "Every draw starts from this number; the same seed gives the same comparison.",
    es: "Todos los sorteos parten de este número; la misma semilla da la misma comparación.",
};
pub const cmpSeedInvalid: Localized =
    Localized { en: "Enter a whole number from 0 to 4,294,967,295.", es: "Escribe un número entero de 0 a 4,294,967,295." };
// P12: gradient boosting.
pub const boostNoColumns: Localized = Localized {
    en: "Gradient boosting needs a column to predict and at least one other to predict it from.",
    es: "La potenciación del gradiente necesita una columna que predecir y al menos otra a partir de la cual predecirla.",
};
pub const boostResponse: Localized = Localized { en: "Response", es: "Respuesta" };
pub const boostResponseHint: Localized = Localized {
    en: "The column to predict: a measurement, or the class each row belongs to. A row without one is predicted.",
    es: "La columna que se predice: una medición, o la clase a la que pertenece cada fila. Una fila sin ella se predice.",
};
pub const boostClasses: Localized = Localized { en: "These numbers name classes", es: "Estos números nombran clases" };
pub const boostClassesCount: Localized = Localized {
    en: "A response in classes needs from 2 to {max} of them; this column has {count}.",
    es: "Una respuesta en clases necesita de 2 a {max}; esta columna tiene {count}.",
};
pub const boostEvent: Localized =
    Localized { en: "Class whose chance is shown (optional)", es: "Clase cuya probabilidad se muestra (opcional)" };
pub const boostEventHint: Localized = Localized {
    en: "Such as Fail or 1, written as in the column. Left empty, the last of the two in order.",
    es: "Como Falla o 1, escrita igual que en la columna. Si queda vacío, la última de las dos en orden.",
};
pub const boostTooManyPredictors: Localized = Localized { en: "Choose at most 50 predictors.", es: "Elige como máximo 50 predictores." };
pub const boostCategoricalHint: Localized = Localized {
    en: "Columns whose values are groups, such as a supplier or a shift; a tree can send any set of them one way.",
    es: "Columnas cuyos valores son grupos, como un proveedor o un turno; un árbol puede enviar cualquier conjunto de ellos hacia un lado.",
};
pub const boostPrior: Localized = Localized { en: "How much each class counts", es: "Cuánto cuenta cada clase" };
pub const boostPriorData: Localized = Localized { en: "As often as it comes in the rows", es: "Según lo frecuente que es en las filas" };
pub const boostPriorEqual: Localized =
    Localized { en: "The same for every class, however rare", es: "Lo mismo para todas, por rara que sea" };
pub const boostValidation: Localized = Localized { en: "How to judge the model", es: "Cómo juzgar el modelo" };
pub const boostAuto: Localized = Localized {
    en: "Let StatLab choose: in turns up to 2,000 rows, by a share held back above that",
    es: "Que StatLab elija: por turnos hasta 2,000 filas, con una parte apartada si hay más",
};
pub const boostFoldsChoice: Localized = Localized {
    en: "In turns: each part of the rows judges a model learned from the rest",
    es: "Por turnos: cada parte de las filas juzga un modelo aprendido de las demás",
};
pub const boostHeldChoice: Localized = Localized { en: "By a share of the rows held back", es: "Con una parte de las filas apartada" };
pub const boostNoneChoice: Localized =
    Localized { en: "On the same rows it learned from (flatters it)", es: "Con las mismas filas de las que aprendió (lo favorece)" };
pub const boostFolds: Localized = Localized { en: "Number of parts (folds)", es: "Número de partes (pliegues)" };
pub const boostFoldsInvalid: Localized = Localized { en: "Enter a whole number from 2 to 20.", es: "Escribe un número entero de 2 a 20." };
pub const boostFoldsChoose: Localized = Localized {
    en: "Choosing the number of trees too needs at least 3 parts.",
    es: "Elegir también el número de árboles necesita al menos 3 partes.",
};
pub const boostShare: Localized = Localized { en: "Share held back, from 0.05 to 0.8", es: "Parte apartada, de 0.05 a 0.8" };
pub const boostShareInvalid: Localized =
    Localized { en: "Enter a number between 0.05 and 0.8.", es: "Escribe un número entre 0.05 y 0.8." };
pub const boostGroups: Localized = Localized { en: "Rows that belong together (optional)", es: "Filas que van juntas (opcional)" };
pub const boostGroupsHint: Localized = Localized {
    en: "A batch or part number: all the rows of one stay on the same side, so none judges a model that has seen its companions.",
    es: "Un lote o número de pieza: todas las filas de uno quedan del mismo lado, para que ninguna juzgue un modelo que ya vio a sus compañeras.",
};
pub const boostTrees: Localized = Localized { en: "Most trees to add", es: "Máximo de árboles por añadir" };
pub const boostTreesHint: Localized = Localized {
    en: "They are added one after another; with three or more classes, one for each class at a time. More trees leave room for fewer rows: 300 take up to 100,000 rows of 23 predictors, judged by a share held back.",
    es: "Se añaden uno tras otro; con tres o más clases, uno por clase cada vez. Con más árboles caben menos filas: 300 admiten hasta 100,000 filas de 23 predictores, juzgadas con una parte apartada.",
};
pub const boostTreesInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 5,000.", es: "Escribe un número entero de 1 a 5,000." };
pub const boostChoose: Localized = Localized {
    en: "Stop at the number that predicts rows held back best",
    es: "Detenerse en el número que mejor predice las filas apartadas",
};
pub const boostChooseNone: Localized = Localized {
    en: "Choosing the number of trees needs rows held back: judge the model another way, or untick this.",
    es: "Elegir el número de árboles necesita filas apartadas: juzga el modelo de otra manera o desmarca esta casilla.",
};
pub const boostRate: Localized = Localized { en: "Learning rate, from 0.001 to 1", es: "Tasa de aprendizaje, de 0.001 a 1" };
pub const boostRateHint: Localized = Localized {
    en: "The share of each tree's correction that is added. Smaller is steadier, and needs more trees.",
    es: "La parte de la corrección de cada árbol que se añade. Menor es más firme y necesita más árboles.",
};
pub const boostRateInvalid: Localized = Localized { en: "Enter a number between 0.001 and 1.", es: "Escribe un número entre 0.001 y 1." };
pub const boostLimit: Localized = Localized { en: "Limit each tree by", es: "Limitar cada árbol por" };
pub const boostDepth: Localized = Localized { en: "Its questions in a row (depth)", es: "Sus preguntas seguidas (profundidad)" };
pub const boostLeaves: Localized = Localized { en: "Its number of leaves", es: "Su número de hojas" };
pub const boostSize: Localized = Localized { en: "Size of each tree", es: "Tamaño de cada árbol" };
pub const boostSizeHint: Localized = Localized {
    en: "From 1 to 10 questions in a row, or 2 to 64 leaves. At 1 question, predictors only add up; at 3, up to three can work together.",
    es: "De 1 a 10 preguntas seguidas, o de 2 a 64 hojas. Con 1 pregunta los predictores solo se suman; con 3, hasta tres pueden actuar juntos.",
};
pub const boostSizeInvalid: Localized = Localized { en: "Enter a whole number from 1 to 64.", es: "Escribe un número entero de 1 a 64." };
pub const boostSizeWrong: Localized = Localized {
    en: "Trees may be 1 to 10 questions deep, or have 2 to 64 leaves.",
    es: "Los árboles pueden tener de 1 a 10 preguntas de profundidad, o de 2 a 64 hojas.",
};
pub const boostLeaf: Localized = Localized { en: "Fewest rows in a leaf", es: "Mínimo de filas en una hoja" };
pub const boostLeafInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 100,000.", es: "Escribe un número entero de 1 a 100,000." };
pub const boostSample: Localized = Localized {
    en: "Share of the rows each tree learns from, from 0.1 to 1",
    es: "Parte de las filas de la que aprende cada árbol, de 0.1 a 1",
};
pub const boostSampleHint: Localized = Localized {
    en: "Drawn at random for each tree. Half usually predicts new rows better than all of them.",
    es: "Se sortea para cada árbol. La mitad suele predecir mejor filas nuevas que todas.",
};
pub const boostSampleInvalid: Localized = Localized { en: "Enter a number between 0.1 and 1.", es: "Escribe un número entre 0.1 y 1." };
pub const boostTries: Localized =
    Localized { en: "Predictors tried at each question (optional)", es: "Predictores probados en cada pregunta (opcional)" };
pub const boostTriesHint: Localized = Localized {
    en: "Leave it empty for all of them; fewer, drawn at random, help when many say the same thing.",
    es: "Déjalo vacío para probarlos todos; menos, al azar, ayudan cuando muchos dicen lo mismo.",
};
pub const boostTriesInvalid: Localized = Localized { en: "Enter a whole number from 1 to 50.", es: "Escribe un número entero de 1 a 50." };
pub const boostTriesMany: Localized = Localized { en: "There are not that many predictors.", es: "No hay tantos predictores." };
pub const boostSeedHint: Localized = Localized {
    en: "Every draw starts from this number; the same seed gives the same model and the same accuracy.",
    es: "Cada sorteo parte de este número; la misma semilla da el mismo modelo y la misma exactitud.",
};

// P11: discriminant analysis.
pub const daGroups: Localized = Localized { en: "Known groups", es: "Grupos conocidos" };
pub const daGroupsHint: Localized = Localized {
    en: "2 to 20 groups, as numbers or text. A row with its predictors but no group is classified.",
    es: "De 2 a 20 grupos, como números o texto. Una fila con sus predictores pero sin grupo se clasifica.",
};
pub const daPredictors: Localized = Localized { en: "Predictors", es: "Predictores" };
pub const daPredictorsHint: Localized = Localized {
    en: "1 to 50 numeric columns that tell the groups apart; rows with a missing value in any of them are left out.",
    es: "De 1 a 50 columnas numéricas que distinguen los grupos; las filas con un valor faltante en cualquiera se dejan fuera.",
};
pub const daTooMany: Localized = Localized { en: "Choose at most 50 columns.", es: "Elige como máximo 50 columnas." };
pub const daMethod: Localized = Localized { en: "Rule", es: "Regla" };
pub const daLinear: Localized =
    Localized { en: "Linear (the groups share one spread)", es: "Lineal (los grupos comparten una dispersión)" };
pub const daQuadratic: Localized =
    Localized { en: "Quadratic (each group its own spread)", es: "Cuadrática (cada grupo con su dispersión)" };
pub const daPrior: Localized = Localized { en: "How common each group is", es: "Qué tan común es cada grupo" };
pub const daEqual: Localized = Localized { en: "All alike", es: "Todos por igual" };
pub const daProportional: Localized = Localized { en: "As in these rows", es: "Como en estas filas" };
pub const daGiven: Localized = Localized { en: "As given", es: "Como se indique" };
pub const daPriors: Localized = Localized { en: "Prior probabilities, one for each group", es: "Probabilidades previas, una por grupo" };
pub const daPriorsHint: Localized = Localized {
    en: "Separate them with spaces or semicolons, in this order: {groups}. They are scaled to add up to 1.",
    es: "Sepáralas con espacios o punto y coma, en este orden: {groups}. Se escalan para sumar 1.",
};
pub const daPriorsCount: Localized =
    Localized { en: "Give one for each of the {count} groups.", es: "Da una por cada uno de los {count} grupos." };
pub const daPriorsPositive: Localized = Localized { en: "Each must be a number above 0.", es: "Cada una debe ser un número mayor que 0." };
pub const daCross: Localized = Localized {
    en: "Cross-validation: judge each row by the rule of all the others",
    es: "Validación cruzada: juzgar cada fila con la regla de todas las demás",
};
pub const daEvery: Localized = Localized {
    en: "List every row, not only those put in another group",
    es: "Listar todas las filas, no solo las puestas en otro grupo",
};
pub const daSummary: Localized = Localized {
    en: "The groups' means, standard deviations and covariance matrices",
    es: "Las medias, desviaciones estándar y matrices de covarianza de los grupos",
};
// P12: the random forest.
pub const rfNoColumns: Localized = Localized {
    en: "A random forest needs a column to predict and at least one other to predict it from.",
    es: "Un bosque aleatorio necesita una columna que predecir y al menos otra a partir de la cual predecirla.",
};
pub const rfResponse: Localized = Localized { en: "Response", es: "Respuesta" };
pub const rfResponseHint: Localized = Localized {
    en: "The column to predict: a measurement, or the class each row belongs to. A row without one is predicted.",
    es: "La columna que se predice: una medición, o la clase a la que pertenece cada fila. Una fila sin ella se predice.",
};
pub const rfClasses: Localized = Localized { en: "These numbers name classes", es: "Estos números nombran clases" };
pub const rfClassesCount: Localized = Localized {
    en: "A response in classes needs from 2 to {max} of them; this column has {count}.",
    es: "Una respuesta en clases necesita de 2 a {max}; esta columna tiene {count}.",
};
pub const rfEvent: Localized = Localized { en: "Class to look for", es: "Clase que se busca" };
pub const rfEventHint: Localized = Localized {
    en: "The graphs show how likely this one is. Left empty, {class}.",
    es: "Las gráficas muestran qué tan probable es esta. Vacío, {class}.",
};
pub const rfEventInvalid: Localized =
    Localized { en: "Enter one of the two classes: {classes}.", es: "Escribe una de las dos clases: {classes}." };
pub const rfTooManyPredictors: Localized = Localized { en: "Choose at most 200 predictors.", es: "Elige como máximo 200 predictores." };
pub const rfCategoricalHint: Localized = Localized {
    en: "Columns whose values are groups, such as a supplier or a shift; a question can send any set of them one way.",
    es: "Columnas cuyos valores son grupos, como un proveedor o un turno; una pregunta puede enviar cualquier conjunto de ellos hacia un lado.",
};
pub const rfPrior: Localized = Localized { en: "What counts the same", es: "Qué cuenta igual" };
pub const rfPriorData: Localized = Localized { en: "Every row", es: "Cada fila" };
pub const rfPriorEqual: Localized = Localized {
    en: "Every class, however few rows it has, to look harder for a rare one (give the leaves about a twentieth of the rows)",
    es: "Cada clase, por pocas filas que tenga, para buscar más una rara (da a las hojas cerca de una vigésima parte de las filas)",
};
pub const rfTrees: Localized = Localized { en: "Number of trees", es: "Número de árboles" };
pub const rfTreesHint: Localized = Localized {
    en: "More trees never hurt the predictions, they only take longer; the error chart shows when to stop.",
    es: "Más árboles nunca empeoran las predicciones, solo tardan más; la gráfica del error muestra cuándo parar.",
};
pub const rfTreesInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 3000.", es: "Escribe un número entero de 1 a 3000." };
pub const rfTries: Localized =
    Localized { en: "Predictors tried at each split (optional)", es: "Predictores que prueba cada división (opcional)" };
pub const rfTriesHint: Localized = Localized {
    en: "Left empty, {count} of them, drawn at random each time. Fewer make the trees more different from each other.",
    es: "Vacío, {count} de ellos, sorteados cada vez. Con menos, los árboles se parecen menos entre sí.",
};
pub const rfTriesHintNone: Localized = Localized {
    en: "Left empty, a third of them for a number and their square root for classes.",
    es: "Vacío, un tercio de ellos para un número y su raíz cuadrada para clases.",
};
pub const rfTriesInvalid: Localized = Localized {
    en: "Enter a whole number from 1 to the number of predictors.",
    es: "Escribe un número entero de 1 al número de predictores.",
};
pub const rfLeaf: Localized = Localized { en: "Fewest rows in a leaf (optional)", es: "Mínimo de filas en una hoja (opcional)" };
pub const rfLeafHint: Localized = Localized {
    en: "A leaf is an end of a tree, where a prediction is made. Left empty, 5 for a number and 1 for classes.",
    es: "Una hoja es un extremo de un árbol, donde se hace una predicción. Vacío, 5 para un número y 1 para clases.",
};
pub const rfLeafInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 100,000.", es: "Escribe un número entero de 1 a 100,000." };
pub const rfValidation: Localized = Localized { en: "How to judge the forest", es: "Cómo juzgar el bosque" };
pub const rfOobChoice: Localized = Localized {
    en: "Each row by the trees that never saw it (recommended)",
    es: "Cada fila con los árboles que nunca la vieron (recomendado)",
};
pub const rfFoldsChoice: Localized = Localized {
    en: "In turns: each part of the rows judges a forest grown on the rest (slower)",
    es: "Por turnos: cada parte de las filas juzga un bosque crecido con las demás (más lento)",
};
pub const rfHeldChoice: Localized = Localized { en: "By a share of the rows held back", es: "Con una parte de las filas apartada" };
pub const rfFolds: Localized = Localized { en: "Number of parts (folds)", es: "Número de partes (pliegues)" };
pub const rfFoldsInvalid: Localized = Localized { en: "Enter a whole number from 2 to 50.", es: "Escribe un número entero de 2 a 50." };
pub const rfShare: Localized = Localized { en: "Share held back, from 0.05 to 0.9", es: "Parte apartada, de 0.05 a 0.9" };
pub const rfShareInvalid: Localized = Localized { en: "Enter a number between 0.05 and 0.9.", es: "Escribe un número entre 0.05 y 0.9." };
pub const rfGroups: Localized = Localized { en: "Rows that belong together (optional)", es: "Filas que van juntas (opcional)" };
pub const rfGroupsHint: Localized = Localized {
    en: "A batch or part number: a tree draws or leaves out all the rows of one, so none is judged by a tree that has seen its companions.",
    es: "Un lote o número de pieza: un árbol sortea o deja fuera todas las filas de uno, para que ninguna la juzgue un árbol que ya vio a sus compañeras.",
};
pub const rfSeedHint: Localized = Localized {
    en: "Every draw comes from this number; the same seed gives the same forest.",
    es: "Todos los sorteos salen de este número; la misma semilla da el mismo bosque.",
};
pub const rfSeedInvalid: Localized =
    Localized { en: "Enter a whole number from 0 to 4,294,967,295.", es: "Escribe un número entero de 0 a 4,294,967,295." };
// P11: factor analysis.
pub const faColumnsHint: Localized = Localized {
    en: "3 to 50 numeric columns; rows with a missing value in any of them are left out.",
    es: "De 3 a 50 columnas numéricas; las filas con un valor faltante en cualquiera se dejan fuera.",
};
pub const faThreeColumns: Localized = Localized { en: "Choose 3 to 50 columns.", es: "Elige de 3 a 50 columnas." };
pub const faSource: Localized = Localized { en: "The columns hold", es: "Las columnas contienen" };
pub const faData: Localized = Localized { en: "Rows of data", es: "Filas de datos" };
pub const faTyped: Localized = Localized {
    en: "A correlation or covariance matrix (one row for each column; half of it is enough)",
    es: "Una matriz de correlación o covarianza (una fila por cada columna; basta la mitad)",
};
pub const faN: Localized =
    Localized { en: "Rows of data behind the matrix (optional)", es: "Filas de datos detrás de la matriz (opcional)" };
pub const faNHint: Localized =
    Localized { en: "For the test that the factors are enough.", es: "Para la prueba de que los factores bastan." };
pub const faNInvalid: Localized = Localized { en: "Type a whole number of 3 or more.", es: "Escribe un número entero de 3 en adelante." };
pub const faMethod: Localized = Localized { en: "Extraction", es: "Extracción" };
pub const faPrincipal: Localized = Localized { en: "Principal components", es: "Componentes principales" };
pub const faMl: Localized = Localized {
    en: "Maximum likelihood (tests whether the factors are enough)",
    es: "Máxima verosimilitud (prueba si los factores bastan)",
};
pub const faFactors: Localized = Localized { en: "Number of factors (optional)", es: "Número de factores (opcional)" };
pub const faFactorsHint: Localized = Localized {
    en: "Empty for one factor for each eigenvalue above the average.",
    es: "Vacío para un factor por cada valor propio por encima del promedio.",
};
pub const faFactorsInvalid: Localized =
    Localized { en: "Type a whole number from 1 to the number of columns.", es: "Escribe un número entero de 1 al número de columnas." };
pub const faFactorsMl: Localized = Localized {
    en: "Maximum likelihood can fit at most {most} factors to {p} columns.",
    es: "La máxima verosimilitud puede ajustar como máximo {most} factores a {p} columnas.",
};
pub const faRotation: Localized = Localized { en: "Rotation", es: "Rotación" };
pub const faNone: Localized = Localized { en: "None", es: "Ninguna" };
pub const faVarimax: Localized = Localized { en: "Varimax", es: "Varimax" };
pub const faQuartimax: Localized = Localized { en: "Quartimax", es: "Quartimax" };
pub const faEquimax: Localized = Localized { en: "Equimax", es: "Equimax" };
pub const faOrthomax: Localized = Localized { en: "Orthomax with gamma", es: "Orthomax con gamma" };
pub const faGamma: Localized = Localized { en: "Gamma (0 to 10)", es: "Gamma (0 a 10)" };
pub const faGammaInvalid: Localized = Localized { en: "Type a number from 0 to 10.", es: "Escribe un número de 0 a 10." };
pub const faNormalize: Localized = Localized {
    en: "Weigh every column alike in the rotation (Kaiser's normalization)",
    es: "Pesar igual todas las columnas en la rotación (normalización de Kaiser)",
};
pub const faSort: Localized =
    Localized { en: "Sort the columns by the factor they load on most", es: "Ordenar las columnas por el factor en el que más cargan" };
pub const faResiduals: Localized =
    Localized { en: "The matrix, and what the factors leave of it", es: "La matriz, y lo que los factores dejan de ella" };
// P9: principal components and item analysis.
pub const pcaColumns: Localized = Localized { en: "Columns", es: "Columnas" };
pub const pcaColumnsHint: Localized = Localized {
    en: "2 to 50 numeric columns; rows with a missing value in any of them are left out.",
    es: "De 2 a 50 columnas numéricas; las filas con un valor faltante en cualquiera se dejan fuera.",
};
pub const pcaTwoColumns: Localized = Localized { en: "Choose 2 to 50 columns.", es: "Elige de 2 a 50 columnas." };
pub const pcaMatrix: Localized = Localized { en: "Matrix", es: "Matriz" };
pub const pcaCorrelation: Localized =
    Localized { en: "Correlation (columns on the same footing)", es: "Correlación (columnas en pie de igualdad)" };
pub const pcaCovariance: Localized =
    Localized { en: "Covariance (columns in the same units)", es: "Covarianza (columnas en las mismas unidades)" };
pub const pcaComponents: Localized = Localized { en: "Number of components (optional)", es: "Número de componentes (opcional)" };
pub const pcaComponentsHint: Localized = Localized {
    en: "How many components to give eigenvectors for; empty for all.",
    es: "Cuántos componentes dar con sus vectores propios; vacío para todos.",
};
pub const pcaComponentsInvalid: Localized =
    Localized { en: "Type a whole number from 1 to the number of columns.", es: "Escribe un número entero de 1 al número de columnas." };
pub const pcaScores: Localized = Localized { en: "List every row's scores", es: "Listar las puntuaciones de cada fila" };
pub const itemColumns: Localized = Localized { en: "Items", es: "Ítems" };
pub const itemColumnsHint: Localized = Localized {
    en: "2 to 50 item columns, one row per person or part; rows with a missing answer are left out.",
    es: "De 2 a 50 columnas de ítems, una fila por persona o pieza; las filas con una respuesta faltante se dejan fuera.",
};
pub const itemTwoColumns: Localized = Localized { en: "Choose 2 to 50 items.", es: "Elige de 2 a 50 ítems." };
pub const itemStandardize: Localized = Localized {
    en: "Standardize each item first (for items on different scales)",
    es: "Estandarizar cada ítem primero (para ítems en escalas distintas)",
};
// Moving average, single and double exponential smoothing (P9).
pub const smdSeries: Localized = Localized { en: "Series", es: "Serie" };
pub const smdSeriesHint: Localized = Localized {
    en: "One value a period, in time order, with none missing.",
    es: "Un valor por periodo, en orden de tiempo, sin faltantes.",
};
pub const smdLength: Localized = Localized { en: "Length", es: "Longitud" };
pub const smdLengthHint: Localized = Localized { en: "How many values each average takes.", es: "Cuántos valores toma cada promedio." };
pub const smdCentered: Localized = Localized { en: "Center the moving averages", es: "Centrar los promedios móviles" };
pub const smdWeights: Localized = Localized { en: "Weights", es: "Ponderaciones" };
pub const smdOptimal: Localized = Localized {
    en: "Optimal: the smallest squared errors one period ahead",
    es: "Óptimas: los menores errores al cuadrado un periodo adelante",
};
pub const smdGiven: Localized = Localized { en: "Given", es: "Dadas" };
pub const smdAlpha: Localized = Localized { en: "Level (alpha)", es: "Nivel (alfa)" };
pub const smdGamma: Localized = Localized { en: "Trend (gamma)", es: "Tendencia (gamma)" };
pub const smdForecasts: Localized = Localized { en: "Number of forecasts", es: "Número de pronósticos" };
pub const smdForecastsHint: Localized = Localized { en: "Leave empty for none.", es: "Déjalo vacío para ninguno." };
pub const smdOrigin: Localized = Localized { en: "Forecasts from period", es: "Pronósticos desde el periodo" };
pub const smdOriginHint: Localized =
    Localized { en: "Leave empty to start from the last period.", es: "Déjalo vacío para empezar desde el último periodo." };
pub const smdWhole: Localized = Localized { en: "Enter a whole number of 1 or more.", es: "Escribe un número entero de 1 o más." };
pub const smdForecastsRange: Localized =
    Localized { en: "Enter a whole number from 0 to 1000.", es: "Escribe un número entero de 0 a 1000." };
pub const smdWeightRange: Localized = Localized { en: "Enter a number from 0 to 1.", es: "Escribe un número de 0 a 1." };

// P11: distribution identification, Johnson and automated capability.
pub const fitNormal: Localized = Localized { en: "Normal", es: "Normal" };
pub const fitLognormal3: Localized = Localized { en: "3-parameter lognormal", es: "Lognormal de 3 parámetros" };
pub const fitExponential2: Localized = Localized { en: "2-parameter exponential", es: "Exponencial de 2 parámetros" };
pub const fitWeibull3: Localized = Localized { en: "3-parameter Weibull", es: "Weibull de 3 parámetros" };
pub const fitGamma3: Localized = Localized { en: "3-parameter gamma", es: "Gamma de 3 parámetros" };
pub const fitLogistic: Localized = Localized { en: "Logistic", es: "Logística" };
pub const fitLoglogistic: Localized = Localized { en: "Loglogistic", es: "Loglogística" };
pub const fitLoglogistic3: Localized = Localized { en: "3-parameter loglogistic", es: "Loglogística de 3 parámetros" };
pub const fitBoxCox: Localized = Localized { en: "Box-Cox transformation", es: "Transformación de Box-Cox" };
pub const fitJohnson: Localized = Localized { en: "Johnson transformation", es: "Transformación de Johnson" };
pub const fitColumns: Localized = Localized { en: "Data", es: "Datos" };
pub const fitColumnsHint: Localized = Localized {
    en: "One column, or several columns that hold the subgroups across rows: all their values are taken together. Hold Ctrl (or ⌘) to choose several.",
    es: "Una columna, o varias que tienen los subgrupos por filas: todos sus valores se toman juntos. Mantén presionada Ctrl (o ⌘) para elegir varias.",
};
pub const fitFamilies: Localized = Localized { en: "Distributions and transformations", es: "Distribuciones y transformaciones" };
pub const fitFamiliesMissing: Localized = Localized { en: "Choose at least one.", es: "Elige al menos una." };
pub const fitAll: Localized = Localized { en: "Choose all", es: "Elegir todas" };
pub const fitNone: Localized = Localized { en: "Clear", es: "Quitar todas" };
pub const fitPercents: Localized = Localized { en: "Percentiles (%)", es: "Percentiles (%)" };
pub const fitPercentsHint: Localized = Localized {
    en: "The percents to give the values for, separated by semicolons; leave it empty for none.",
    es: "Los porcentajes para los que se dan los valores, separados por punto y coma; déjalo vacío para no darlos.",
};
pub const fitPercentsInvalid: Localized = Localized {
    en: "Enter up to 50 numbers between 0 and 100, separated by semicolons.",
    es: "Escribe hasta 50 números entre 0 y 100, separados por punto y coma.",
};
pub const fitLevelHint: Localized =
    Localized { en: "From 50 to 99.99. The level of the intervals.", es: "De 50 a 99,99. El nivel de los intervalos." };
pub const fitLambda: Localized = Localized { en: "λ of the Box-Cox transformation", es: "λ de la transformación de Box-Cox" };
pub const fitCriterion: Localized =
    Localized { en: "P-value a Johnson curve must pass", es: "Valor p que debe pasar una curva de Johnson" };
pub const fitCriterionHint: Localized = Localized {
    en: "0.1 is usual. If no curve gives a larger one, no transformation is used.",
    es: "0,1 es lo usual. Si ninguna curva da uno mayor, no se usa ninguna transformación.",
};
pub const fitCriterionInvalid: Localized = Localized { en: "Enter a number between 0 and 1.", es: "Escribe un número entre 0 y 1." };
pub const fitStore: Localized =
    Localized { en: "Write the transformed values into a new column", es: "Escribir los valores transformados en una columna nueva" };
pub const fitAlpha: Localized = Localized { en: "α for choosing the method", es: "α para elegir el método" };
pub const fitAlphaHint: Localized = Localized {
    en: "0.05 is usual. The first method whose p-value is above it is used.",
    es: "0,05 es lo usual. Se usa el primer método cuyo valor p sea mayor.",
};
pub const fitAlphaInvalid: Localized =
    Localized { en: "Enter a number between 0.001 and 0.5.", es: "Escribe un número entre 0,001 y 0,5." };
pub const fitSizeHint: Localized =
    Localized { en: "1 for values taken one at a time, in time order.", es: "1 para valores tomados uno a la vez, en orden de tiempo." };

// P9: Winters' method.
pub const windColumn: Localized = Localized { en: "Series in time order", es: "Serie en orden temporal" };
pub const windColumnHint: Localized = Localized {
    en: "One value a period, oldest first, with no gaps; empty cells after the last value are left out.",
    es: "Un valor por periodo, del más antiguo al más reciente, sin huecos; las celdas vacías después del último valor se omiten.",
};
pub const windLength: Localized = Localized { en: "Seasonal length", es: "Longitud estacional" };
pub const windLengthHint: Localized = Localized {
    en: "Periods in one cycle: 12 for months in a year, 4 for quarters, 7 for days in a week.",
    es: "Periodos de un ciclo: 12 para los meses de un año, 4 para trimestres, 7 para los días de una semana.",
};
pub const windLengthInvalid: Localized =
    Localized { en: "Enter a whole number of 2 or more.", es: "Escribe un número entero de 2 o más." };
pub const windModel: Localized = Localized { en: "Model", es: "Modelo" };
pub const windMultiplicative: Localized =
    Localized { en: "Multiplicative: the swings grow with the level", es: "Multiplicativo: las oscilaciones crecen con el nivel" };
pub const windAdditive: Localized =
    Localized { en: "Additive: the swings keep the same size", es: "Aditivo: las oscilaciones conservan su tamaño" };
pub const windWeights: Localized = Localized { en: "Weights", es: "Pesos" };
pub const windLevel: Localized = Localized { en: "Level (α)", es: "Nivel (α)" };
pub const windTrend: Localized = Localized { en: "Trend (γ)", es: "Tendencia (γ)" };
pub const windSeasonal: Localized = Localized { en: "Seasonal (δ)", es: "Estacional (δ)" };
pub const windWeightHint: Localized = Localized {
    en: "From 0 to 1: near 1 follows new values almost at once, near 0 barely moves.",
    es: "De 0 a 1: cerca de 1 sigue los valores nuevos casi al instante; cerca de 0 apenas se mueve.",
};
pub const windWeightInvalid: Localized = Localized { en: "Enter a number from 0 to 1.", es: "Escribe un número de 0 a 1." };
pub const windOptimize: Localized = Localized {
    en: "Find the weights that make the one-step errors smallest",
    es: "Buscar los pesos que hacen menores los errores a un paso",
};
pub const windOptimizeHint: Localized = Localized {
    en: "The weights above are then left aside; this is StatLab's own option.",
    es: "Entonces los pesos de arriba se dejan de lado; es una opción propia de StatLab.",
};
pub const windForecasts: Localized = Localized { en: "Number of forecasts", es: "Número de pronósticos" };
pub const windForecastsHint: Localized = Localized {
    en: "Periods to forecast beyond the origin; 0 for none.",
    es: "Periodos a pronosticar después del origen; 0 para ninguno.",
};
pub const windForecastsInvalid: Localized =
    Localized { en: "Enter a whole number from 0 to 10000.", es: "Escribe un número entero de 0 a 10000." };
pub const windOrigin: Localized = Localized { en: "Origin", es: "Origen" };
pub const windOriginHint: Localized = Localized {
    en: "The row the forecasts start from; empty for the last value.",
    es: "La fila desde la que parten los pronósticos; vacío para el último valor.",
};
pub const windOriginInvalid: Localized =
    Localized { en: "Enter a whole number of 1 or more.", es: "Escribe un número entero de 1 o más." };
pub const windLevelInvalid: Localized =
    Localized { en: "Enter a percentage between 50 and 99.99.", es: "Escribe un porcentaje entre 50 y 99.99." };
// P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
pub const arimaModel: Localized = Localized { en: "Terms", es: "Términos" };
pub const arimaAr: Localized = Localized { en: "Autoregressive (p)", es: "Autorregresivo (p)" };
pub const arimaDifference: Localized = Localized { en: "Differences (d)", es: "Diferencias (d)" };
pub const arimaMa: Localized = Localized { en: "Moving average (q)", es: "Promedio móvil (q)" };
pub const arimaModelHint: Localized = Localized {
    en: "Autoregressive terms tie a value to the values before it, moving average terms to the surprises before it; differences are taken first.",
    es: "Los términos autorregresivos atan un valor a los valores anteriores; los de promedio móvil, a las sorpresas anteriores; las diferencias se toman primero.",
};
pub const arimaSeason: Localized = Localized { en: "Seasonal terms", es: "Términos estacionales" };
pub const arimaSeasonHint: Localized =
    Localized { en: "The same ties, one or more whole cycles back.", es: "Los mismos vínculos, uno o más ciclos completos atrás." };
pub const arimaPeriod: Localized = Localized { en: "Seasonal length", es: "Longitud estacional" };
pub const arimaPeriodHint: Localized = Localized {
    en: "Periods in one cycle: 12 for months in a year; 1 for no season.",
    es: "Periodos de un ciclo: 12 para los meses de un año; 1 si no hay estaciones.",
};
pub const arimaPeriodInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 366.", es: "Escribe un número entero de 1 a 366." };
pub const arimaPeriodNeeded: Localized =
    Localized { en: "Seasonal terms need a length of 2 or more.", es: "Los términos estacionales necesitan una longitud de 2 o más." };
pub const arimaSeasonalAr: Localized = Localized { en: "Seasonal autoregressive (P)", es: "Autorregresivo estacional (P)" };
pub const arimaSeasonalDifference: Localized = Localized { en: "Seasonal differences (D)", es: "Diferencias estacionales (D)" };
pub const arimaSeasonalMa: Localized = Localized { en: "Seasonal moving average (Q)", es: "Promedio móvil estacional (Q)" };
pub const arimaConstant: Localized = Localized { en: "Include a constant", es: "Incluir una constante" };
pub const arimaConstantHint: Localized = Localized {
    en: "The level of a series with no differences; with one difference, a steady rise or fall in every period.",
    es: "El nivel de una serie sin diferencias; con una diferencia, una subida o bajada constante en cada periodo.",
};
pub const arimaMethod: Localized = Localized { en: "Estimates", es: "Estimaciones" };
pub const arimaLikelihood: Localized = Localized { en: "Maximum likelihood, exact", es: "Máxima verosimilitud, exacta" };
pub const arimaLeastSquares: Localized = Localized { en: "Least squares, exact", es: "Mínimos cuadrados, exactos" };
pub const arimaStart: Localized = Localized { en: "Starting values", es: "Valores iniciales" };
pub const arimaStartHint: Localized = Localized {
    en: "One for each term, separated by semicolons: autoregressive, moving average, seasonal autoregressive, seasonal moving average. Blank: StatLab looks for its own.",
    es: "Uno por término, separados por punto y coma: autorregresivos, de promedio móvil, autorregresivos estacionales y de promedio móvil estacionales. En blanco: StatLab busca los suyos.",
};
pub const arimaStartCount: Localized =
    Localized { en: "Give one starting value for each term of the model.", es: "Da un valor inicial por cada término del modelo." };
pub const arimaForecastsHint: Localized = Localized {
    en: "Periods to forecast after the origin; 0 for none.",
    es: "Periodos a pronosticar después del origen; 0 para ninguno.",
};
pub const arimaForecastsInvalid: Localized =
    Localized { en: "Enter a whole number from 0 to 1000.", es: "Escribe un número entero de 0 a 1000." };
pub const arimaResiduals: Localized = Localized { en: "Residual plots", es: "Gráficas de los residuos" };
pub const arimaMostAr: Localized = Localized { en: "Most autoregressive terms (p)", es: "Máximo de términos autorregresivos (p)" };
pub const arimaMostMa: Localized = Localized { en: "Most moving average terms (q)", es: "Máximo de términos de promedio móvil (q)" };
pub const arimaMostSeasonalAr: Localized =
    Localized { en: "Most seasonal autoregressive terms (P)", es: "Máximo de autorregresivos estacionales (P)" };
pub const arimaMostSeasonalMa: Localized =
    Localized { en: "Most seasonal moving average terms (Q)", es: "Máximo de promedios móviles estacionales (Q)" };
pub const arimaMostTerms: Localized =
    Localized { en: "Most terms in all (p + q + P + Q)", es: "Máximo de términos en total (p + q + P + Q)" };
pub const arimaDifferences: Localized = Localized { en: "Differences", es: "Diferencias" };
pub const arimaDifferencesHint: Localized = Localized {
    en: "The same for every model, since models are compared on the same differences: one for a series that wanders, a seasonal one when a cycle repeats.",
    es: "Las mismas en todos los modelos, porque se comparan con las mismas diferencias: una si la serie deambula, una estacional si se repite un ciclo.",
};
pub const arimaLimits: Localized = Localized { en: "Models to try", es: "Modelos a probar" };
pub const arimaLimitsHint: Localized = Localized {
    en: "Every model up to these limits is fitted; more terms take longer.",
    es: "Se ajustan todos los modelos hasta estos límites; con más términos se tarda más.",
};
pub const arimaConstants: Localized = Localized { en: "Constant", es: "Constante" };
pub const arimaConstantWith: Localized = Localized { en: "In every model", es: "En todos los modelos" };
pub const arimaConstantWithout: Localized = Localized { en: "In none", es: "En ninguno" };
pub const arimaConstantBoth: Localized = Localized { en: "Try each model with and without", es: "Probar cada modelo con y sin ella" };
pub const arimaCriterion: Localized = Localized { en: "Choose the model by", es: "Elegir el modelo por" };
pub const arimaAicc: Localized = Localized { en: "AICc, the usual choice", es: "AICc, lo habitual" };
pub const arimaAic: Localized = Localized { en: "AIC", es: "AIC" };
pub const arimaBic: Localized = Localized { en: "BIC, which prefers fewer terms", es: "BIC, que prefiere menos términos" };
pub const dfuTerms: Localized =
    Localized { en: "What the series may have besides its wandering", es: "Lo que la serie puede tener además de su deambular" };
pub const dfuNone: Localized = Localized { en: "Nothing: it moves about 0", es: "Nada: se mueve alrededor de 0" };
pub const dfuConstant: Localized = Localized { en: "A constant level", es: "Un nivel constante" };
pub const dfuTrend: Localized = Localized { en: "A level and a straight trend", es: "Un nivel y una tendencia recta" };
pub const dfuQuadratic: Localized = Localized { en: "A level and a curved trend", es: "Un nivel y una tendencia curva" };
pub const dfuChoice: Localized = Localized { en: "Lagged changes in the regression", es: "Cambios anteriores en la regresión" };
pub const dfuAic: Localized = Localized { en: "As many as AIC chooses", es: "Los que elija el AIC" };
pub const dfuBic: Localized = Localized { en: "As many as BIC chooses", es: "Los que elija el BIC" };
pub const dfuT: Localized =
    Localized { en: "Down to the first one that matters, by its t test", es: "Hasta el primero que importe, por su prueba t" };
pub const dfuGiven: Localized = Localized { en: "A number I give", es: "Un número que yo doy" };
pub const dfuMost: Localized = Localized { en: "Most lagged changes to try", es: "Máximo de cambios anteriores a probar" };
pub const dfuMostHint: Localized = Localized {
    en: "Blank: Schwert's rule, 12·(n/100)^¼, or fewer when the series is short.",
    es: "En blanco: la regla de Schwert, 12·(n/100)^¼, o menos si la serie es corta.",
};
pub const dfuLags: Localized = Localized { en: "Number of lagged changes", es: "Número de cambios anteriores" };
pub const dfuLagsInvalid: Localized =
    Localized { en: "Enter a whole number from 0 to 5000.", es: "Escribe un número entero de 0 a 5000." };
pub const dfuLagsNeeded: Localized =
    Localized { en: "Enter how many lagged changes to keep.", es: "Escribe cuántos cambios anteriores conservar." };
pub const dfuDifference: Localized = Localized { en: "Differences to take first", es: "Diferencias que se toman primero" };
pub const dfuDifferenceHint: Localized = Localized {
    en: "1 tests the changes from one period to the next instead of the series.",
    es: "1 prueba los cambios de un periodo al siguiente en lugar de la serie.",
};
pub const dfuAlpha: Localized = Localized { en: "Significance level (α)", es: "Nivel de significancia (α)" };
pub const dfuAlphaHint: Localized = Localized {
    en: "0.05 is usual; 0.01, 0.05 and 0.10 have critical values of their own.",
    es: "0.05 es lo habitual; 0.01, 0.05 y 0.10 tienen valores críticos propios.",
};
pub const dfuAlphaInvalid: Localized = Localized { en: "Enter a number between 0 and 1.", es: "Escribe un número entre 0 y 1." };
// P11: the distribution analysis of life data.
pub const lddQuestion: Localized = Localized { en: "What do you want to know?", es: "¿Qué quieres saber?" };
pub const lddFit: Localized = Localized { en: "How long units last", es: "Cuánto duran las unidades" };
pub const lddCompare: Localized = Localized { en: "Which distribution fits best", es: "Qué distribución se ajusta mejor" };
pub const lddSurvival: Localized = Localized {
    en: "The share still running over time, with no distribution assumed",
    es: "La parte que sigue funcionando con el tiempo, sin suponer una distribución",
};
pub const lddModes: Localized =
    Localized { en: "How much each way of failing shortens life", es: "Cuánto acorta la vida cada forma de fallar" };
pub const lddTime: Localized = Localized { en: "Time to failure, or time on test", es: "Tiempo hasta la falla, o tiempo en prueba" };
pub const lddTimeHint: Localized = Localized {
    en: "One row a unit: when it failed, or how long it ran if it had not.",
    es: "Una fila por unidad: cuándo falló, o cuánto funcionó si no había fallado.",
};
pub const lddFollowed: Localized = Localized { en: "How were the units followed?", es: "¿Cómo se siguieron las unidades?" };
pub const lddExact: Localized = Localized { en: "Each time was recorded as it happened", es: "Cada tiempo se registró cuando ocurrió" };
pub const lddLooks: Localized = Localized { en: "They were looked at now and then", es: "Se revisaron de vez en cuando" };
pub const lddSeen: Localized = Localized { en: "Last seen running", es: "Vista por última vez funcionando" };
pub const lddSeenHint: Localized = Localized {
    en: "Blank for a unit already failed at the first look.",
    es: "Vacío para una unidad que ya había fallado en la primera revisión.",
};
pub const lddEnd: Localized = Localized { en: "First found failed", es: "Encontrada con falla por primera vez" };
pub const lddEndHint: Localized = Localized {
    en: "Blank for a unit still running at the last look.",
    es: "Vacío para una unidad que seguía funcionando en la última revisión.",
};
pub const lddStatus: Localized =
    Localized { en: "Which units were still running (optional)", es: "Qué unidades seguían funcionando (opcional)" };
pub const lddStatusHint: Localized = Localized {
    en: "A column that says, on each row, whether the unit failed or was still running. Without one, every time is a failure.",
    es: "Una columna que dice, en cada fila, si la unidad falló o seguía funcionando. Sin ella, todos los tiempos son fallas.",
};
pub const lddWord: Localized = Localized { en: "The word for still running", es: "La palabra que significa que seguía funcionando" };
pub const lddWordTell: Localized = Localized { en: "Let StatLab tell", es: "Que StatLab la reconozca" };
pub const lddWordTold: Localized =
    Localized { en: "StatLab takes these as still running: {words}.", es: "StatLab toma como todavía funcionando: {words}." };
pub const lddWordNone: Localized = Localized { en: "StatLab takes every row as failed.", es: "StatLab toma todas las filas como fallas." };
pub const lddWordUnsure: Localized = Localized {
    en: "StatLab cannot tell which word means still running; choose it.",
    es: "StatLab no reconoce qué palabra significa que seguía funcionando; elígela.",
};
pub const lddStopTime: Localized =
    Localized { en: "The test stopped at time (optional)", es: "La prueba se detuvo en el tiempo (opcional)" };
pub const lddStopTimeHint: Localized = Localized {
    en: "A unit with this time or a longer one counts as still running then.",
    es: "Una unidad con este tiempo o uno mayor cuenta como todavía funcionando entonces.",
};
pub const lddStopFailures: Localized = Localized {
    en: "The test stopped after this many failures (optional)",
    es: "La prueba se detuvo después de este número de fallas (opcional)",
};
pub const lddStopFailuresHint: Localized = Localized {
    en: "In each group: every later time counts as still running at that failure.",
    es: "En cada grupo: todo tiempo posterior cuenta como todavía funcionando en esa falla.",
};
pub const lddStopFailuresInvalid: Localized =
    Localized { en: "Enter a whole number from 1 to 50000.", es: "Escribe un número entero de 1 a 50000." };
pub const lddFrequencies: Localized =
    Localized { en: "How many units each row stands for (optional)", es: "Cuántas unidades representa cada fila (opcional)" };
pub const lddFrequenciesHint: Localized = Localized { en: "Without it, each row is one unit.", es: "Sin ella, cada fila es una unidad." };
pub const lddGroup: Localized = Localized { en: "Compare groups by (optional)", es: "Comparar grupos según (opcional)" };
pub const lddGroupHint: Localized = Localized {
    en: "Such as the design, the supplier or the temperature; up to 12 groups.",
    es: "Como el diseño, el proveedor o la temperatura; hasta 12 grupos.",
};
pub const lddMode: Localized = Localized { en: "What failed", es: "Qué falló" };
pub const lddModeHint: Localized = Localized {
    en: "The part or cause behind each failure, up to 12; blank for a unit still running.",
    es: "La pieza o causa de cada falla, hasta 12; vacío para una unidad que seguía funcionando.",
};
pub const lddDistribution: Localized = Localized { en: "Distribution", es: "Distribución" };
pub const lddDistributionHint: Localized = Localized {
    en: "Weibull suits most parts that wear; Which distribution fits best compares them.",
    es: "La Weibull conviene a la mayoría de las piezas que se desgastan; Qué distribución se ajusta mejor las compara.",
};
pub const lddDistributions: Localized = Localized { en: "Distributions to compare", es: "Distribuciones por comparar" };
pub const lddDistributionsNone: Localized = Localized { en: "Choose at least one distribution.", es: "Elige al menos una distribución." };
pub const lddAssumed: Localized = Localized { en: "Shape to assume (optional)", es: "Forma supuesta (opcional)" };
pub const lddAssumedHint: Localized = Localized {
    en: "Known from earlier tests of the same failure, it lets a test with few failures, or none, say something.",
    es: "Conocida por pruebas anteriores de la misma falla, permite que una prueba con pocas fallas, o ninguna, diga algo.",
};
pub const lddAssumedScale: Localized = Localized { en: "Scale to assume (optional)", es: "Escala supuesta (opcional)" };
pub const lddAssumedInvalid: Localized = Localized { en: "Enter a number from 0.001 to 1000.", es: "Escribe un número de 0.001 a 1000." };
pub const lddMethod: Localized = Localized { en: "Fit by", es: "Ajustar por" };
pub const lddMl: Localized = Localized { en: "Maximum likelihood", es: "Máxima verosimilitud" };
pub const lddLs: Localized =
    Localized { en: "Least squares on the probability plot", es: "Mínimos cuadrados en la gráfica de probabilidad" };
pub const lddPositions: Localized = Localized { en: "Points of the probability plot", es: "Puntos de la gráfica de probabilidad" };
pub const lddMedianRank: Localized = Localized { en: "Median rank", es: "Rango mediano" };
pub const lddHerdJohnson: Localized = Localized { en: "Herd-Johnson", es: "Herd-Johnson" };
pub const lddModifiedKm: Localized = Localized { en: "Modified Kaplan-Meier", es: "Kaplan-Meier modificado" };
pub const lddKm: Localized = Localized { en: "Kaplan-Meier", es: "Kaplan-Meier" };
pub const lddEstimate: Localized = Localized { en: "Estimate by", es: "Estimar por" };
pub const lddEstimateKm: Localized =
    Localized { en: "Kaplan-Meier: a step at each failure", es: "Kaplan-Meier: un escalón en cada falla" };
pub const lddEstimateLife: Localized =
    Localized { en: "Actuarial: a table by stretches of time", es: "Actuarial: una tabla por tramos de tiempo" };
pub const lddCuts: Localized = Localized { en: "Where the stretches end", es: "Dónde terminan los tramos" };
pub const lddCutsHint: Localized = Localized {
    en: "Times apart by spaces or semicolons; empty for StatLab to choose.",
    es: "Tiempos separados por espacios o punto y coma; vacío para que StatLab los elija.",
};
pub const lddCutsInvalid: Localized = Localized { en: "Enter times of 0 or more.", es: "Escribe tiempos de 0 o más." };
pub const lddTimes: Localized =
    Localized { en: "Share still running at times (optional)", es: "Parte que sigue funcionando en los tiempos (opcional)" };
pub const lddTimesHint: Localized = Localized {
    en: "Such as the end of the warranty; apart by spaces or semicolons.",
    es: "Como el fin de la garantía; separados por espacios o punto y coma.",
};
pub const lddPercents: Localized = Localized { en: "Times by which these percents fail", es: "Tiempos en que falla cada porcentaje" };
pub const lddPercentsInvalid: Localized =
    Localized { en: "Enter percents between 0.0001 and 99.9999.", es: "Escribe porcentajes entre 0.0001 y 99.9999." };
pub const lddLevelInvalid: Localized =
    Localized { en: "Enter a percentage between 50 and 99.99.", es: "Escribe un porcentaje entre 50 y 99.99." };
pub const lddSame: Localized =
    Localized { en: "Choose a different column in each place.", es: "Elige una columna distinta en cada lugar." };
pub const lddNote: Localized = Localized {
    en: "A unit still running counts too: it says that life is at least that long. Leaving it out would make lives look too short.",
    es: "Una unidad que sigue funcionando también cuenta: dice que la vida es al menos esa. Dejarla fuera haría ver las vidas demasiado cortas.",
};
// P11: accelerated life testing, regression with life data and probit analysis.
pub const lstTimesField: Localized = Localized { en: "Times", es: "Tiempos" };
pub const lstTimesHint: Localized = Localized {
    en: "Each unit's time to failure; for a unit still working, the time it has run so far.",
    es: "El tiempo hasta la falla de cada unidad; para una que sigue funcionando, el tiempo que lleva.",
};
pub const lstTimesHintLooks: Localized = Localized {
    en: "The last time each unit was seen working (blank: it had failed by its first look).",
    es: "La última vez que se vio funcionando cada unidad (en blanco: ya había fallado en su primera revisión).",
};
pub const lstStatusField: Localized = Localized { en: "Status", es: "Estado" };
pub const lstStatusHint: Localized = Localized {
    en: "Optional: a column that says which units failed and which were still working. With none, all of them failed.",
    es: "Opcional: una columna que dice qué unidades fallaron y cuáles seguían funcionando. Sin ella, todas fallaron.",
};
pub const lstFailedField: Localized = Localized { en: "Status that means failed", es: "Estado que significa que falló" };
pub const lstFailedHint: Localized = Localized { en: "Leave it empty for {value}.", es: "Déjalo vacío para {value}." };
pub const lstFailedMissing: Localized =
    Localized { en: "Say which one means failed: {values}.", es: "Indica cuál significa que falló: {values}." };
pub const lstFailedUnknown: Localized = Localized {
    en: "The status column has no {value}; it holds {values}.",
    es: "La columna de estado no tiene {value}; contiene {values}.",
};
pub const lstEndsField: Localized = Localized { en: "Seen failed by", es: "Vista fallada al llegar a" };
pub const lstEndsHint: Localized = Localized {
    en: "Optional, for units looked at only now and then: the first time each was seen failed (blank: still working at the last look).",
    es: "Opcional, para unidades revisadas solo de vez en cuando: la primera vez que cada una se vio fallada (en blanco: seguía funcionando en la última revisión).",
};
pub const lstFrequencyField: Localized = Localized { en: "Number of units", es: "Número de unidades" };
pub const lstFrequencyHint: Localized =
    Localized { en: "Optional: how many units each row stands for.", es: "Opcional: cuántas unidades representa cada fila." };
pub const lstFamilyField: Localized = Localized { en: "Distribution", es: "Distribución" };
pub const lstFamilyWeibull: Localized =
    Localized { en: "Weibull (wear and most failures)", es: "Weibull (desgaste y la mayoría de las fallas)" };
pub const lstFamilyLognormal: Localized =
    Localized { en: "Lognormal (fatigue, corrosion, electronics)", es: "Lognormal (fatiga, corrosión, electrónica)" };
pub const lstFamilyExponential: Localized = Localized { en: "Exponential (failures at random)", es: "Exponencial (fallas al azar)" };
pub const lstFamilyLoglogistic: Localized = Localized { en: "Loglogistic", es: "Loglogística" };
pub const lstFamilyNormal: Localized = Localized { en: "Normal", es: "Normal" };
pub const lstFamilyLogistic: Localized = Localized { en: "Logistic", es: "Logística" };
pub const lstFamilySmallest: Localized = Localized { en: "Smallest extreme value", es: "De valor extremo mínimo" };
pub const lstFamilyLargest: Localized = Localized { en: "Largest extreme value", es: "De valor extremo máximo" };
pub const lstGivenShape: Localized = Localized { en: "Shape, if known", es: "Forma, si se conoce" };
pub const lstGivenScale: Localized = Localized { en: "Scale, if known", es: "Escala, si se conoce" };
pub const lstGivenHint: Localized = Localized {
    en: "Leave it empty to estimate it. With few failures, the value earlier tests of the same failure gave narrows the ranges.",
    es: "Déjalo vacío para estimarla. Con pocas fallas, el valor que dieron pruebas anteriores de la misma falla estrecha los rangos.",
};
pub const lstGivenInvalid: Localized = Localized { en: "Enter a number greater than 0.", es: "Escribe un número mayor que 0." };
pub const lstPercentsField: Localized =
    Localized { en: "Percents to give the time of failure of", es: "Porcentajes cuyo tiempo de falla se da" };
pub const lstPercentsHint: Localized =
    Localized { en: "10 gives the B10 life, and 50 the median.", es: "10 da la vida B10, y 50 la mediana." };
pub const lstPercentsInvalid: Localized = Localized { en: "Enter percents between 0 and 100.", es: "Escribe porcentajes entre 0 y 100." };
pub const lstTimesAskedField: Localized =
    Localized { en: "Times to give the chance of lasting past", es: "Tiempos cuya probabilidad de superarse se da" };
pub const lstTimesAskedHint: Localized =
    Localized { en: "Optional, such as the end of the warranty.", es: "Opcional, como el fin de la garantía." };
pub const lstTimesAskedInvalid: Localized =
    Localized { en: "Enter times greater than 0 for this distribution.", es: "Escribe tiempos mayores que 0 para esta distribución." };
pub const lstResidualsField: Localized =
    Localized { en: "Probability plots of the residuals", es: "Gráficas de probabilidad de los residuos" };
pub const altStressField: Localized = Localized { en: "Stress", es: "Esfuerzo" };
pub const altStressHint: Localized = Localized {
    en: "The stress each unit ran under, such as its temperature in °C or its voltage.",
    es: "El esfuerzo bajo el que trabajó cada unidad, como su temperatura en °C o su voltaje.",
};
pub const altRelationField: Localized = Localized { en: "How life goes with the stress", es: "Cómo va la vida con el esfuerzo" };
pub const altRelArrhenius: Localized = Localized {
    en: "Arrhenius: a temperature in °C, giving the activation energy",
    es: "Arrhenius: una temperatura en °C, que da la energía de activación",
};
pub const altRelInverse: Localized =
    Localized { en: "Inverse temperature: 1 over the absolute temperature", es: "Temperatura inversa: 1 sobre la temperatura absoluta" };
pub const altRelPower: Localized =
    Localized { en: "Power: a voltage, load, pressure or speed", es: "Potencia: un voltaje, carga, presión o velocidad" };
pub const altRelLinear: Localized = Localized { en: "Linear: the stress as it is", es: "Lineal: el esfuerzo tal como es" };
pub const altDesignField: Localized = Localized { en: "Stress in ordinary use", es: "Esfuerzo en el uso normal" };
pub const altDesignHint: Localized = Localized {
    en: "One value or more: the life there is what the test is for.",
    es: "Uno o más valores: la vida ahí es para lo que se hace la prueba.",
};
pub const altDesignInvalid: Localized = Localized {
    en: "Enter numbers this relation can take: temperatures above -273.15, or values greater than 0 for the power relation.",
    es: "Escribe números que esta relación pueda tomar: temperaturas mayores que -273.15, o valores mayores que 0 para la relación de potencia.",
};
pub const altSecondField: Localized = Localized { en: "Second stress", es: "Segundo esfuerzo" };
pub const altSecondHint: Localized = Localized {
    en: "Optional: another stress that changed between the units, such as humidity or voltage.",
    es: "Opcional: otro esfuerzo que cambió entre las unidades, como la humedad o el voltaje.",
};
pub const altRelation2Field: Localized =
    Localized { en: "How life goes with the second stress", es: "Cómo va la vida con el segundo esfuerzo" };
pub const altDesign2Field: Localized = Localized { en: "Second stress in ordinary use", es: "Segundo esfuerzo en el uso normal" };
pub const altDesign2Hint: Localized = Localized {
    en: "As many values as the first stress: the first of one goes with the first of the other.",
    es: "Tantos valores como el primer esfuerzo: el primero de uno va con el primero del otro.",
};
pub const altDesignPairs: Localized =
    Localized { en: "Give both stresses the same number of values.", es: "Da el mismo número de valores para los dos esfuerzos." };
pub const altInteractionField: Localized =
    Localized { en: "The effect of one stress depends on the other", es: "El efecto de un esfuerzo depende del otro" };
pub const lrPredictField: Localized = Localized {
    en: "Give the times for the rows that have every predictor but no life",
    es: "Dar los tiempos de las filas que tienen todos los predictores pero no la vida",
};
pub const prbResponseField: Localized = Localized { en: "Units that gave way", es: "Unidades que cedieron" };
pub const prbResponseHint: Localized = Localized {
    en: "How many units broke, tripped or failed at each stress; or one unit's outcome a row, with no column of units tried.",
    es: "Cuántas unidades se rompieron, se dispararon o fallaron en cada esfuerzo; o el resultado de una unidad por fila, sin columna de unidades probadas.",
};
pub const prbTrialsField: Localized = Localized { en: "Units tried", es: "Unidades probadas" };
pub const prbTrialsHint: Localized = Localized {
    en: "How many units were tried at each stress. With none, each row is one unit.",
    es: "Cuántas unidades se probaron en cada esfuerzo. Sin ella, cada fila es una unidad.",
};
pub const prbEventField: Localized = Localized { en: "Outcome that means it gave way", es: "Resultado que significa que cedió" };
pub const prbEventHint: Localized = Localized { en: "Leave it empty for {value}.", es: "Déjalo vacío para {value}." };
pub const prbStressField: Localized = Localized { en: "Stress", es: "Esfuerzo" };
pub const prbStressHint: Localized = Localized {
    en: "What each unit was put through: a drop height, a voltage, a force, a dose.",
    es: "A lo que se sometió cada unidad: una altura de caída, un voltaje, una fuerza, una dosis.",
};
pub const prbGroupField: Localized = Localized { en: "Groups", es: "Grupos" };
pub const prbGroupHint: Localized = Localized {
    en: "Optional: a column that tells kinds of unit apart, such as two suppliers, to compare how strong they are.",
    es: "Opcional: una columna que distingue tipos de unidad, como dos proveedores, para comparar qué tan resistentes son.",
};
pub const prbTooManyGroups: Localized =
    Localized { en: "{name} has {count} groups; compare at most {max}.", es: "{name} tiene {count} grupos; compara como máximo {max}." };
pub const prbFamilyNormal: Localized = Localized { en: "Normal (the classic probit)", es: "Normal (el probit clásico)" };
pub const prbFamilyLognormal: Localized = Localized { en: "Lognormal", es: "Lognormal" };
pub const prbFamilyWeibull: Localized = Localized { en: "Weibull", es: "Weibull" };
pub const prbNaturalField: Localized =
    Localized { en: "Units that give way with no stress at all", es: "Unidades que ceden sin ningún esfuerzo" };
pub const prbNaturalNone: Localized = Localized { en: "None", es: "Ninguna" };
pub const prbNaturalKnown: Localized = Localized { en: "A known share", es: "Una proporción conocida" };
pub const prbNaturalEstimate: Localized = Localized {
    en: "Estimate it (needs units tried at no stress, or very little)",
    es: "Estimarla (necesita unidades probadas sin esfuerzo, o con muy poco)",
};
pub const prbNaturalShare: Localized = Localized { en: "Share, from 0 to below 1", es: "Proporción, de 0 a menos de 1" };
pub const prbNaturalInvalid: Localized = Localized {
    en: "Enter a share from 0 to below 1, such as 0.05 for 5%.",
    es: "Escribe una proporción de 0 a menos de 1, como 0.05 para 5 %.",
};
pub const prbPercentsField: Localized = Localized { en: "Percents to give the stress of", es: "Porcentajes cuyo esfuerzo se da" };
pub const prbPercentsHint: Localized = Localized {
    en: "1 gives the stress at which 1 unit in 100 gives way, and 50 the median strength.",
    es: "1 da el esfuerzo en que cede 1 unidad de cada 100, y 50 la resistencia mediana.",
};
pub const prbStressesField: Localized =
    Localized { en: "Stresses to give the chance of holding at", es: "Esfuerzos cuya probabilidad de aguantar se da" };
pub const prbStressesHint: Localized = Localized {
    en: "Optional, such as the stress the product must take.",
    es: "Opcional, como el esfuerzo que el producto debe aguantar.",
};
pub const prbStressesInvalid: Localized = Localized {
    en: "Enter stresses not below 0 for this distribution.",
    es: "Escribe esfuerzos no menores que 0 para esta distribución.",
};

// P11: test plans.
pub const rpKind: Localized = Localized { en: "Kind of plan", es: "Tipo de plan" };
pub const rpDemonstration: Localized = Localized {
    en: "Demonstrate a requirement: pass with few or no failures",
    es: "Demostrar un requisito: pasar con pocas o ninguna falla",
};
pub const rpEstimation: Localized = Localized { en: "Estimate a life within a precision", es: "Estimar una vida con cierta precisión" };
pub const rpAccelerated: Localized =
    Localized { en: "Estimate it from harder stresses (accelerated)", es: "Estimarla con esfuerzos más severos (acelerada)" };
pub const rpFamily: Localized = Localized { en: "Distribution of the lives", es: "Distribución de las vidas" };
pub const rpWeibull: Localized = Localized { en: "Weibull", es: "Weibull" };
pub const rpExponential: Localized = Localized { en: "Exponential", es: "Exponencial" };
pub const rpLognormal: Localized = Localized { en: "Lognormal", es: "Lognormal" };
pub const rpLoglogistic: Localized = Localized { en: "Loglogistic", es: "Loglogística" };
pub const rpNormal: Localized = Localized { en: "Normal", es: "Normal" };
pub const rpLogistic: Localized = Localized { en: "Logistic", es: "Logística" };
pub const rpSmallest: Localized = Localized { en: "Smallest extreme value", es: "Valor extremo más pequeño" };
pub const rpLargest: Localized = Localized { en: "Largest extreme value", es: "Valor extremo más grande" };
pub const rpShape: Localized = Localized { en: "Shape expected (Weibull)", es: "Forma esperada (Weibull)" };
pub const rpShapeHint: Localized = Localized {
    en: "From earlier tests of the same way of failing: below 1 early failures, 1 random ones, above 1 wear.",
    es: "De pruebas anteriores de la misma manera de fallar: menor que 1 fallas tempranas, 1 fallas al azar, mayor que 1 desgaste.",
};
pub const rpSigma: Localized = Localized { en: "Scale σ expected", es: "Escala σ esperada" };
pub const rpSigmaHint: Localized = Localized {
    en: "The spread of the lives (of their natural logarithm for the lognormal and the loglogistic).",
    es: "La dispersión de las vidas (de su logaritmo natural en la lognormal y la loglogística).",
};
pub const rpGoal: Localized = Localized { en: "What to show", es: "Qué demostrar" };
pub const rpGoalReliability: Localized = Localized { en: "A reliability at a time", es: "Una confiabilidad en un tiempo" };
pub const rpGoalPercentile: Localized = Localized { en: "The time by which a percent fail", es: "El tiempo en que falla un porcentaje" };
pub const rpGoalMean: Localized = Localized { en: "The mean life", es: "La vida media" };
pub const rpGoalScale: Localized = Localized {
    en: "The scale (characteristic life, median or location)",
    es: "La escala (vida característica, mediana o localización)",
};
pub const rpReliability: Localized = Localized { en: "Reliability (% that last)", es: "Confiabilidad (% que dura)" };
pub const rpPercent: Localized = Localized { en: "Percent that fail (%)", es: "Porcentaje que falla (%)" };
pub const rpValueTime: Localized = Localized { en: "At this time", es: "En este tiempo" };
pub const rpValueLife: Localized = Localized { en: "At least this long", es: "Al menos esta duración" };
pub const rpFailures: Localized = Localized { en: "Failures allowed", es: "Fallas permitidas" };
pub const rpFailuresHint: Localized = Localized {
    en: "0 needs the fewest units; 1 or 2 give a good product a better chance.",
    es: "0 pide las menos unidades; 1 o 2 le dan más oportunidad a un producto bueno.",
};
pub const rpFailuresInvalid: Localized =
    Localized { en: "Enter whole numbers from 0 to 1,000.", es: "Escribe números enteros de 0 a 1,000." };
pub const rpEither: Localized = Localized {
    en: "Fill in sample sizes or test times, separated by spaces; StatLab works out the other.",
    es: "Llena tamaños de muestra o tiempos de prueba, separados por espacios; StatLab calcula el otro.",
};
pub const rpTimes: Localized = Localized { en: "Test times of each unit", es: "Tiempos de prueba de cada unidad" };
pub const rpTimeInvalid: Localized = Localized {
    en: "Enter times this distribution can have (above 0 for all but the normal, logistic and extreme values).",
    es: "Escribe tiempos que esta distribución pueda tener (mayores que 0 salvo en la normal, la logística y las de valores extremos).",
};
pub const rpTarget: Localized = Localized { en: "What to estimate", es: "Qué estimar" };
pub const rpTargetReliability: Localized = Localized { en: "The reliability at a time", es: "La confiabilidad en un tiempo" };
pub const rpAtTime: Localized = Localized { en: "Time", es: "Tiempo" };
pub const rpPercentInvalid: Localized = Localized { en: "Enter a percent between 0 and 100.", es: "Escribe un porcentaje entre 0 y 100." };
pub const rpPlanning: Localized = Localized { en: "The life you expect", es: "La vida que esperas" };
pub const rpPlanningHint: Localized = Localized {
    en: "From earlier data or experience: the sizes lean on it.",
    es: "De datos anteriores o de experiencia: los tamaños se apoyan en ella.",
};
pub const rpByParameters: Localized = Localized { en: "By its scale and shape", es: "Por su escala y su forma" };
pub const rpByPercentiles: Localized =
    Localized { en: "By two points: a percent failed at a time", es: "Por dos puntos: un porcentaje de fallas en un tiempo" };
pub const rpByPercentile: Localized = Localized { en: "By one point and the shape", es: "Por un punto y la forma" };
pub const rpScale: Localized = Localized {
    en: "Scale expected (characteristic life, mean, median or location)",
    es: "Escala esperada (vida característica, media, mediana o localización)",
};
pub const rpPoint1: Localized = Localized { en: "First point", es: "Primer punto" };
pub const rpPoint2: Localized = Localized { en: "Second point", es: "Segundo punto" };
pub const rpPoint: Localized = Localized { en: "Point", es: "Punto" };
pub const rpPointPercent: Localized = Localized { en: "Percent failed (%)", es: "Porcentaje de fallas (%)" };
pub const rpPointTime: Localized = Localized { en: "by this time", es: "en este tiempo" };
pub const rpPointStress: Localized = Localized { en: "at this stress", es: "a este esfuerzo" };
pub const rpKnown: Localized =
    Localized { en: "Take the shape as known when the life is estimated", es: "Tomar la forma como conocida al estimar la vida" };
pub const rpEnd: Localized = Localized { en: "The test ends", es: "La prueba termina" };
pub const rpEndNone: Localized = Localized { en: "When every unit has failed", es: "Cuando todas las unidades fallaron" };
pub const rpEndTime: Localized = Localized { en: "At a time", es: "En un tiempo" };
pub const rpEndPercent: Localized =
    Localized { en: "Once a percent of the units have failed", es: "Cuando ha fallado un porcentaje de las unidades" };
pub const rpEndInspections: Localized = Localized { en: "At the last of several inspections", es: "En la última de varias inspecciones" };
pub const rpStopTime: Localized = Localized { en: "It ends at", es: "Termina en" };
pub const rpStopTimesHint: Localized = Localized {
    en: "One time, or one for each stress level separated by spaces.",
    es: "Un tiempo, o uno para cada nivel de esfuerzo separados por espacios.",
};
pub const rpStopPercent: Localized = Localized { en: "Percent failed at the end (%)", es: "Porcentaje de fallas al final (%)" };
pub const rpStopInspections: Localized = Localized { en: "Inspection times, in order", es: "Tiempos de inspección, en orden" };
pub const rpEitherPrecision: Localized = Localized {
    en: "Fill in precisions or sample sizes, separated by spaces; StatLab works out the other.",
    es: "Llena precisiones o tamaños de muestra, separados por espacios; StatLab calcula el otro.",
};
pub const rpPrecisions: Localized =
    Localized { en: "Precision: distance from the estimate to the bound", es: "Precisión: distancia de la estimación al límite" };
pub const rpPrecisionsHint: Localized = Localized {
    en: "In the units of the times, or a difference of reliability such as 0.05.",
    es: "En las unidades de los tiempos, o una diferencia de confiabilidad como 0.05.",
};
pub const rpPrecisionInvalid: Localized = Localized { en: "Enter precisions above 0.", es: "Escribe precisiones mayores que 0." };
pub const rpBound: Localized = Localized { en: "The bound that matters", es: "El límite que importa" };
pub const rpBoundLower: Localized = Localized { en: "The lower one", es: "El inferior" };
pub const rpBoundUpper: Localized = Localized { en: "The upper one", es: "El superior" };
pub const rpSides: Localized = Localized { en: "Interval", es: "Intervalo" };
pub const rpOneSided: Localized = Localized { en: "One-sided: that bound alone", es: "Unilateral: solo ese límite" };
pub const rpTwoSided: Localized = Localized { en: "Two-sided: both bounds", es: "Bilateral: ambos límites" };
pub const rpRelation: Localized = Localized { en: "Life and stress", es: "Vida y esfuerzo" };
pub const rpArrhenius: Localized = Localized { en: "Arrhenius: temperature in °C", es: "Arrhenius: temperatura en °C" };
pub const rpInverse: Localized = Localized { en: "Inverse temperature, in °C", es: "Temperatura inversa, en °C" };
pub const rpLog: Localized = Localized { en: "Power law: the logarithm of the stress", es: "Ley de potencia: el logaritmo del esfuerzo" };
pub const rpLinear: Localized = Localized { en: "Linear in the stress", es: "Lineal en el esfuerzo" };
pub const rpDesign: Localized = Localized { en: "Design stress (normal use)", es: "Esfuerzo de diseño (uso normal)" };
pub const rpStresses: Localized = Localized { en: "Stress levels of the test", es: "Niveles de esfuerzo de la prueba" };
pub const rpStressesHint: Localized = Localized {
    en: "2 to 10, separated by spaces, all harder than normal use.",
    es: "De 2 a 10, separados por espacios, todos más severos que el uso normal.",
};
pub const rpStressesInvalid: Localized = Localized {
    en: "Enter 2 to 10 different stresses, on the same side of the design stress.",
    es: "Escribe de 2 a 10 esfuerzos distintos, del mismo lado que el de diseño.",
};
pub const rpByTwo: Localized = Localized { en: "By two points at different stresses", es: "Por dos puntos a esfuerzos distintos" };
pub const rpByEnergy: Localized = Localized { en: "By one point and the slope", es: "Por un punto y la pendiente" };
pub const rpEnergy: Localized = Localized { en: "Activation energy (eV)", es: "Energía de activación (eV)" };
pub const rpEnergyHint: Localized = Localized {
    en: "Typical ones run from 0.4 to 1.2 eV; take the one of your way of failing.",
    es: "Las habituales van de 0.4 a 1.2 eV; toma la de tu manera de fallar.",
};
pub const rpSlope: Localized = Localized { en: "Slope on the stress", es: "Pendiente sobre el esfuerzo" };
pub const rpAllocation: Localized = Localized { en: "Units at each level", es: "Unidades en cada nivel" };
pub const rpOptimal: Localized = Localized { en: "The best shares, worked out", es: "Las mejores partes, calculadas" };
pub const rpEqual: Localized = Localized { en: "Equal shares", es: "Partes iguales" };
pub const rpGiven: Localized = Localized { en: "Shares you give", es: "Partes que indicas" };
pub const rpWeights: Localized = Localized { en: "Shares, one for each level", es: "Partes, una para cada nivel" };
pub const rpWeightsHint: Localized = Localized {
    en: "Any numbers: 4 2 1 gives the first level four of every seven units.",
    es: "Números cualesquiera: 4 2 1 le da al primer nivel cuatro de cada siete unidades.",
};
pub const rpWeightsInvalid: Localized = Localized {
    en: "Enter one share for each stress level, at least two above 0.",
    es: "Escribe una parte para cada nivel de esfuerzo, al menos dos mayores que 0.",
};
pub const rpLevelInvalid: Localized = Localized { en: "Enter a level between 50 and 99.99.", es: "Escribe un nivel entre 50 y 99.99." };
pub const rpOrder: Localized = Localized { en: "Enter numbers in rising order.", es: "Escribe números en orden creciente." };

// P11: warranty analysis.
pub const rwLayout: Localized = Localized { en: "How the data are arranged", es: "Cómo están los datos" };
pub const rwTriangle: Localized = Localized {
    en: "A row per batch: units shipped and their returns, period by period",
    es: "Una fila por lote: unidades enviadas y sus devoluciones, periodo a periodo",
};
pub const rwIntervals: Localized = Localized {
    en: "A row per group of units: the ages between which they came back",
    es: "Una fila por grupo de unidades: las edades entre las que volvieron",
};
pub const rwShipments: Localized = Localized { en: "Units shipped", es: "Unidades enviadas" };
pub const rwReturns: Localized = Localized { en: "Returns, one column per period", es: "Devoluciones, una columna por periodo" };
pub const rwReturnsHint: Localized = Localized {
    en: "In worksheet order, at least as many columns as batches. The batches go one period apart, the oldest first. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "En el orden de la hoja, al menos tantas columnas como lotes. Los lotes van a un periodo de distancia, el más viejo primero. Mantén Ctrl (⌘ en Mac) para elegir varias.",
};
pub const rwCells: Localized = Localized { en: "The first column of returns is", es: "La primera columna de devoluciones es" };
pub const rwByAge: Localized = Localized { en: "each batch's first period in service", es: "el primer periodo en servicio de cada lote" };
pub const rwByCalendar: Localized =
    Localized { en: "the period the first batch was shipped in", es: "el periodo en que se envió el primer lote" };
pub const rwStart: Localized = Localized { en: "Came back after this age", es: "Volvieron después de esta edad" };
pub const rwStartHint: Localized = Localized {
    en: "Empty from the start of their lives. For units still in use, their age.",
    es: "Vacía si es desde el principio de su vida. Para las unidades aún en uso, su edad.",
};
pub const rwEnd: Localized = Localized { en: "and by this age", es: "y para esta edad" };
pub const rwEndHint: Localized = Localized { en: "Empty for units still in use.", es: "Vacía para las unidades aún en uso." };
pub const rwFrequency: Localized =
    Localized { en: "How many units each row stands for (optional)", es: "Cuántas unidades representa cada fila (opcional)" };
pub const rwFamily: Localized = Localized { en: "Life distribution", es: "Distribución de vida" };
pub const rwGiven: Localized = Localized {
    en: "Give the distribution rather than fit it (as when nothing has come back yet)",
    es: "Dar la distribución en vez de ajustarla (como cuando aún no vuelve nada)",
};
pub const rwShapeGiven: Localized = Localized { en: "Shape (Weibull)", es: "Forma (Weibull)" };
pub const rwSigmaGiven: Localized = Localized { en: "Scale σ of ln life", es: "Escala σ del ln de la vida" };
pub const rwScaleWeibull: Localized = Localized { en: "Characteristic life, in periods", es: "Vida característica, en periodos" };
pub const rwScaleMean: Localized = Localized { en: "Mean life, in periods", es: "Vida media, en periodos" };
pub const rwScaleMedian: Localized = Localized { en: "Median life, in periods", es: "Vida mediana, en periodos" };
pub const rwUnit: Localized = Localized { en: "A period is a", es: "Un periodo es" };
pub const rwPeriod: Localized = Localized { en: "period", es: "un periodo" };
pub const rwDay: Localized = Localized { en: "day", es: "un día" };
pub const rwWeek: Localized = Localized { en: "week", es: "una semana" };
pub const rwMonth: Localized = Localized { en: "month", es: "un mes" };
pub const rwQuarter: Localized = Localized { en: "quarter", es: "un trimestre" };
pub const rwYear: Localized = Localized { en: "year", es: "un año" };
pub const rwWarranty: Localized =
    Localized { en: "Length of the warranty, in periods (optional)", es: "Duración de la garantía, en periodos (opcional)" };
pub const rwWarrantyHint: Localized = Localized { en: "No unit counts past it.", es: "Ninguna unidad cuenta después de ella." };
pub const rwAges: Localized =
    Localized { en: "Other ages to give the share returned by (optional)", es: "Otras edades para dar la proporción devuelta (opcional)" };
pub const rwAgesHint: Localized = Localized { en: "Separate several with spaces.", es: "Separa varias con espacios." };
pub const rwPeriods: Localized = Localized { en: "Periods to forecast", es: "Periodos por pronosticar" };
pub const rwPeriodsInvalid: Localized = Localized { en: "Give a whole number from 0 to 240.", es: "Indica un número entero de 0 a 240." };
pub const rwProduction: Localized =
    Localized { en: "Units to be shipped in each of them (optional)", es: "Unidades por enviar en cada uno (opcional)" };
pub const rwProductionHint: Localized = Localized {
    en: "One number for every period, or one for each, separated by spaces.",
    es: "Un número para todos los periodos, o uno para cada uno, separados por espacios.",
};
pub const rwProductionInvalid: Localized = Localized { en: "Each must be 0 or more.", es: "Cada una debe ser 0 o más." };
pub const rwCost: Localized = Localized { en: "Cost of a return (optional)", es: "Costo de una devolución (opcional)" };

// P11: stability study.
pub const rsResponse: Localized = Localized { en: "What was measured (the response)", es: "Lo que se midió (la respuesta)" };
pub const rsTime: Localized = Localized { en: "Time in storage", es: "Tiempo de almacenamiento" };
pub const rsBatch: Localized = Localized { en: "Batch (optional)", es: "Lote (opcional)" };
pub const rsUnit: Localized = Localized { en: "The times are in", es: "Los tiempos están en" };
pub const rsBatches: Localized = Localized { en: "The batches are", es: "Los lotes son" };
pub const rsFixed: Localized = Localized {
    en: "the ones the shelf life is for: each has its own, and the shortest counts",
    es: "aquellos para los que es la vida útil: cada uno tiene la suya, y cuenta la más corta",
};
pub const rsRandom: Localized = Localized {
    en: "a sample of all the batches to come (best with six or more)",
    es: "una muestra de todos los lotes por venir (mejor con seis o más)",
};
pub const rsRandomNeeds: Localized = Localized {
    en: "A sample of batches needs the batch column and the percent of the units to keep within the limits.",
    es: "Una muestra de lotes necesita la columna de lote y el porcentaje de las unidades que debe quedar dentro de los límites.",
};
pub const rsLower: Localized = Localized { en: "Lower limit (optional)", es: "Límite inferior (opcional)" };
pub const rsUpper: Localized = Localized { en: "Upper limit (optional)", es: "Límite superior (opcional)" };
pub const rsLimitsNeeded: Localized = Localized {
    en: "Give at least one limit, the lower one below the upper one.",
    es: "Indica al menos un límite, el inferior por debajo del superior.",
};
pub const rsLimitInvalid: Localized = Localized { en: "Enter a number.", es: "Escribe un número." };
pub const rsChange: Localized = Localized { en: "With time, the response", es: "Con el tiempo, la respuesta" };
pub const rsEither: Localized = Localized { en: "may fall or rise", es: "puede bajar o subir" };
pub const rsFalls: Localized = Localized { en: "can only fall", es: "solo puede bajar" };
pub const rsRises: Localized = Localized { en: "can only rise", es: "solo puede subir" };
pub const rsPercent: Localized = Localized {
    en: "Percent of the units to keep within the limits (optional)",
    es: "Porcentaje de las unidades que debe quedar dentro de los límites (opcional)",
};
pub const rsPercentHint: Localized = Localized {
    en: "Above 50 and below 100, such as 95. Leave it empty for each batch's mean.",
    es: "Mayor que 50 y menor que 100, como 95. Déjalo vacío para la media de cada lote.",
};
pub const rsPercentInvalid: Localized =
    Localized { en: "Enter a percent above 50 and below 100.", es: "Escribe un porcentaje mayor que 50 y menor que 100." };
pub const rsAlpha: Localized =
    Localized { en: "Significance level (α) for pooling the batches", es: "Nivel de significancia (α) para agrupar los lotes" };
pub const rsAlphaInvalid: Localized = Localized { en: "Enter a number from 0 to 1.", es: "Escribe un número de 0 a 1." };

// P11: stability study worksheet.
pub const ssBatches: Localized = Localized { en: "Number of batches", es: "Número de lotes" };
pub const ssBatchesHint: Localized = Localized {
    en: "At least 3; with 6 or more they can stand for every batch to come.",
    es: "Al menos 3; con 6 o más pueden representar a todos los lotes por venir.",
};
pub const ssNames: Localized = Localized { en: "Batches' names (optional)", es: "Nombres de los lotes (opcional)" };
pub const ssNamesHint: Localized = Localized {
    en: "Separated by commas; left empty, the batches are A, B, C and on.",
    es: "Separados por comas; si lo dejas vacío, los lotes son A, B, C y así.",
};
pub const ssNamesCount: Localized =
    Localized { en: "Give {count} names, one for each batch, or none.", es: "Escribe {count} nombres, uno por lote, o ninguno." };
pub const ssTimes: Localized = Localized { en: "Times to measure them at", es: "Tiempos en que se miden" };
pub const ssTimesHint: Localized = Localized {
    en: "In rising order from 0, separated by spaces. More of them early on and at the end tell the line best.",
    es: "En orden creciente desde 0, separados por espacios. Más al principio y al final dibujan mejor la recta.",
};
pub const ssTests: Localized = Localized { en: "Measurements of each batch at each time", es: "Mediciones de cada lote en cada tiempo" };
pub const ssResponse: Localized = Localized { en: "Name of the response's column", es: "Nombre de la columna de la respuesta" };
pub const ssResponseDefault: Localized = Localized { en: "Response", es: "Respuesta" };
pub const ssShuffle: Localized = Localized { en: "Shuffle the batches within each time", es: "Barajar los lotes dentro de cada tiempo" };
pub const ssInvalid: Localized = Localized {
    en: "Give 1 to {batches} batches, 2 to {times} times in rising order from 0, and 1 to {tests} measurements.",
    es: "Indica de 1 a {batches} lotes, de 2 a {times} tiempos en orden creciente desde 0, y de 1 a {tests} mediciones.",
};
pub const ssPreview: Localized = Localized { en: "{rows} rows. The first: {first}", es: "{rows} filas. Las primeras: {first}" };
pub const ssPreviewRow: Localized = Localized { en: "batch {batch} at {time}", es: "lote {batch} en {time}" };
pub const ssColumnRun: Localized = Localized { en: "Run order", es: "Orden de corrida" };
pub const ssColumnBatch: Localized = Localized { en: "Batch", es: "Lote" };
pub const ssColumnTime: Localized = Localized { en: "Time", es: "Tiempo" };
pub const ssLog: Localized = Localized {
    en: "Created a stability study worksheet: {batches} batches × {times} times × {tests} measurements, {rows} rows in columns {first} to {last} (seed {seed}).",
    es: "Se creó la hoja de un estudio de estabilidad: {batches} lotes × {times} tiempos × {tests} mediciones, {rows} filas en las columnas {first} a {last} (semilla {seed}).",
};

// P10: the Assistant.
pub const asstProgress: Localized = Localized { en: "Question {n} of up to {total}", es: "Pregunta {n} de hasta {total}" };
pub const asstLast: Localized = Localized { en: "Your data", es: "Tus datos" };
pub const asstReady: Localized = Localized { en: "Ready to open", es: "Listo para abrir" };
pub const asstNext: Localized = Localized { en: "Next", es: "Siguiente" };
pub const asstChoose: Localized = Localized { en: "Choose an answer to go on.", es: "Elige una respuesta para seguir." };
pub const asstBack: Localized = Localized { en: "Back", es: "Atrás" };
pub const asstRun: Localized = Localized { en: "Run", es: "Ejecutar" };
pub const asstRunCard: Localized = Localized { en: "Run with a report card", es: "Ejecutar con boleta de revisión" };
pub const asstOpen: Localized = Localized { en: "Open it", es: "Abrirlo" };
pub const asstAnswers: Localized = Localized { en: "Your answers", es: "Tus respuestas" };
pub const asstSuggests: Localized = Localized { en: "StatLab suggests: {command}", es: "StatLab sugiere: {command}" };
pub const asstCard: Localized = Localized {
    en: "A report card goes with the result: it checks whether your data can bear it, says what it found, why it matters and what to do.",
    es: "Con el resultado va una boleta de revisión: revisa si tus datos lo sostienen, dice qué encontró, por qué importa y qué hacer.",
};
pub const asstFix: Localized = Localized { en: "Put these right first:", es: "Corrige esto primero:" };
pub const asstFixOne: Localized = Localized { en: "{field}: {problem}", es: "{field}: {problem}" };
pub const asstNoData: Localized = Localized {
    en: "The worksheet is empty. Type, paste or import your data first, then come back; or open Help › Examples to try one.",
    es: "La hoja está vacía. Primero escribe, pega o importa tus datos y luego regresa; o abre Ayuda › Ejemplos para probar uno.",
};
pub const asstSame: Localized = Localized { en: "The same number every time", es: "El mismo número cada vez" };
pub const asstHowMany: Localized = Localized { en: "How many", es: "Cuántos" };

// P11: the expanded gage R&R.
pub const gxFactors: Localized = Localized { en: "Other factors", es: "Otros factores" };
pub const gxFactorsHint: Localized = Localized {
    en: "Optional, up to 8: gages, fixtures, stations, labs or days that changed in the study.",
    es: "Opcional, hasta 8: instrumentos, sujeciones, estaciones, laboratorios o días que cambiaron en el estudio.",
};
pub const gxFixedHint: Localized = Localized {
    en: "Optional: factors whose levels here are all there are, such as the plant's only two stations. The others count as a random sample of many.",
    es: "Opcional: factores cuyos niveles aquí son todos los que hay, como las únicas dos estaciones de la planta. Los demás cuentan como una muestra al azar de muchos.",
};
pub const gxProcess: Localized = Localized { en: "Factors of the process", es: "Factores del proceso" };
pub const gxProcessHint: Localized = Localized {
    en: "Optional: factors whose differences belong to the parts rather than to the measuring, such as a mold's cavities.",
    es: "Opcional: factores cuyas diferencias son de las piezas y no de la medición, como las cavidades de un molde.",
};
pub const gxMain: Localized = Localized { en: "Main effects: each factor alone", es: "Efectos principales: cada factor por sí solo" };
pub const gxTermsHint: Localized = Localized {
    en: "Keep the parts alone among them. Leave out the interaction of every factor when each combination was read only once.",
    es: "Deja las piezas solas entre ellos. Quita la interacción de todos los factores cuando cada combinación se leyó una sola vez.",
};
pub const gxAlphaHint: Localized = Localized {
    en: "An interaction whose p-value is at least this is left out; 1 keeps them all.",
    es: "Una interacción cuyo valor p sea al menos este se deja fuera; con 1 se quedan todas.",
};
pub const gxAlphaInvalid: Localized =
    Localized { en: "Enter a level above 0 and at most 1.", es: "Escribe un nivel mayor que 0 y como máximo 1." };
// P11: the mixed effects model.
pub const mmFixed: Localized = Localized { en: "Fixed factors", es: "Factores fijos" };
pub const mmFixedHint: Localized = Localized {
    en: "Optional: factors whose own levels you want to compare, such as settings or methods.",
    es: "Opcional: factores cuyos propios niveles quieres comparar, como ajustes o métodos.",
};
pub const mmRandom: Localized = Localized { en: "Random factors", es: "Factores aleatorios" };
pub const mmRandomHint: Localized = Localized {
    en: "Factors whose levels stand for many more, such as batches, days or operators; how much they scatter is measured.",
    es: "Factores cuyos niveles representan a muchos más, como lotes, días u operadores; se mide cuánto se dispersan.",
};
pub const mmNoRandom: Localized = Localized {
    en: "Choose at least one random factor; with fixed factors alone, use the general linear model.",
    es: "Elige al menos un factor aleatorio; con solo factores fijos, usa el modelo lineal general.",
};
pub const mmNested: Localized = Localized { en: "Nested factors", es: "Factores anidados" };
pub const mmNestedHint: Localized = Localized {
    en: "Optional: when each level of a factor belongs to one level of another, such as lots within suppliers.",
    es: "Opcional: cuando cada nivel de un factor pertenece a un solo nivel de otro, como los lotes dentro de los proveedores.",
};
pub const mmNestedCircle: Localized = Localized {
    en: "A factor cannot be nested in itself, directly or through another.",
    es: "Un factor no puede estar anidado en sí mismo, directamente ni a través de otro.",
};
pub const mmNestedFactor: Localized = Localized { en: "Factor {n}", es: "Factor {n}" };
pub const mmNestedWithin: Localized = Localized { en: "Factor {n} is nested in", es: "El factor {n} está anidado en" };
pub const mmAddNested: Localized = Localized { en: "Add a nested factor", es: "Agregar un factor anidado" };
pub const mmChosen: Localized = Localized { en: "Choose the terms one by one", es: "Elegir los términos uno por uno" };
pub const mmTerms: Localized = Localized { en: "Terms", es: "Términos" };
pub const mmTermsHint: Localized = Localized {
    en: "A term that holds a random factor is random. Leave out one whose every combination has a single row.",
    es: "Un término que contiene un factor aleatorio es aleatorio. Deja fuera el que tenga una sola fila en cada combinación.",
};
pub const mmTermsNone: Localized = Localized { en: "Tick at least one term.", es: "Marca al menos un término." };
pub const mmMethod: Localized = Localized { en: "Estimate the variances by", es: "Estimar las varianzas por" };
pub const mmReml: Localized = Localized { en: "Restricted maximum likelihood (REML)", es: "Máxima verosimilitud restringida (REML)" };
pub const mmMl: Localized = Localized { en: "Maximum likelihood (ML)", es: "Máxima verosimilitud (ML)" };
pub const mmTest: Localized = Localized { en: "Test the fixed terms by", es: "Probar los términos fijos por" };
pub const mmKenwardRoger: Localized = Localized { en: "Kenward and Roger's method", es: "El método de Kenward y Roger" };
pub const mmSatterthwaite: Localized = Localized { en: "Satterthwaite's method", es: "El método de Satterthwaite" };
pub const mmMeans: Localized = Localized { en: "Fitted means of the fixed terms", es: "Medias ajustadas de los términos fijos" };
pub const mmComparisons: Localized =
    Localized { en: "Tukey's comparisons of each fixed factor's means", es: "Comparaciones de Tukey de las medias de cada factor fijo" };

// P11: Cox regression.
pub const coxTime: Localized = Localized { en: "Time", es: "Tiempo" };
pub const coxTimeHint: Localized = Localized {
    en: "When each unit failed or was last seen still running, in any unit of use: hours, cycles, kilometres.",
    es: "Cuándo falló cada unidad o se vio por última vez funcionando, en cualquier unidad de uso: horas, ciclos, kilómetros.",
};
pub const coxStatus: Localized = Localized { en: "How it ended (optional)", es: "Cómo terminó (opcional)" };
pub const coxStatusHint: Localized = Localized {
    en: "A column that tells the units that failed from those still running. With none, every row is a failure.",
    es: "Una columna que distingue las unidades que fallaron de las que seguían funcionando. Sin ella, cada fila es una falla.",
};
pub const coxCensored: Localized = Localized { en: "Value for still running", es: "Valor para seguía funcionando" };
pub const coxCensoredHint: Localized = Localized { en: "Left empty, StatLab takes {value}.", es: "Si queda vacío, StatLab toma {value}." };
pub const coxCensoredAsk: Localized = Localized {
    en: "Type the value that means a unit was still running.",
    es: "Escribe el valor que significa que una unidad seguía funcionando.",
};
pub const coxCensoredTooMany: Localized = Localized {
    en: "That column has {count} different values; it needs two, failed and still running.",
    es: "Esa columna tiene {count} valores distintos; necesita dos, falló y seguía funcionando.",
};
pub const coxStart: Localized = Localized { en: "Start time (optional)", es: "Tiempo de inicio (opcional)" };
pub const coxStartHint: Localized = Localized {
    en: "When each row came under watch, if later than 0: for units already used, or a row for each stretch in which a predictor stayed the same.",
    es: "Cuándo empezó a observarse cada fila, si fue después de 0: para unidades ya usadas, o una fila por cada tramo en que un predictor no cambió.",
};
pub const coxContinuousHint: Localized =
    Localized { en: "Numbers such as a load, a temperature or a speed.", es: "Números como una carga, una temperatura o una velocidad." };
pub const coxStrata: Localized = Localized { en: "Strata (up to 2, optional)", es: "Estratos (hasta 2, opcional)" };
pub const coxStrataHint: Localized = Localized {
    en: "Groups that may wear out each at its own pace, so units are compared only within them; no relative risk is given between them.",
    es: "Grupos que pueden desgastarse cada uno a su paso, así que las unidades se comparan solo dentro de ellos; no se da riesgo relativo entre ellos.",
};
pub const coxStrataMany: Localized = Localized { en: "Choose at most 2 columns.", es: "Elige como máximo 2 columnas." };
pub const coxCluster: Localized = Localized { en: "Clusters (optional)", es: "Conglomerados (opcional)" };
pub const coxClusterHint: Localized = Localized {
    en: "Rows of the same unit, lot or site: the standard errors then allow for their being alike.",
    es: "Filas de la misma unidad, lote o sitio: los errores estándar toman en cuenta que se parecen.",
};
pub const coxTies: Localized = Localized { en: "Failures at the same time", es: "Fallas al mismo tiempo" };
pub const coxTiesEfron: Localized = Localized { en: "Efron's method", es: "Método de Efron" };
pub const coxTiesBreslow: Localized = Localized { en: "Breslow's method", es: "Método de Breslow" };
pub const coxTiesExact: Localized = Localized { en: "Exact (slower)", es: "Exacto (más lento)" };
pub const coxTiesHint: Localized = Localized {
    en: "Efron's is close to the exact fit; choose Breslow's to compare with results that use it.",
    es: "El de Efron queda cerca del ajuste exacto; elige el de Breslow para comparar con resultados que lo usan.",
};
pub const coxTransform: Localized =
    Localized { en: "Time scale of the test of proportional hazards", es: "Escala de tiempo de la prueba de riesgos proporcionales" };
pub const coxTransformKm: Localized = Localized { en: "1 − Kaplan-Meier survival", es: "1 − supervivencia de Kaplan-Meier" };
pub const coxTransformIdentity: Localized = Localized { en: "Time", es: "Tiempo" };
pub const coxTransformLog: Localized = Localized { en: "ln(time)", es: "ln(tiempo)" };
pub const coxTransformRank: Localized = Localized { en: "Rank of time", es: "Rango del tiempo" };
pub const coxTransformHint: Localized = Localized {
    en: "The usual scale spreads the failures evenly, so a few late ones do not decide the test.",
    es: "La escala usual reparte las fallas de manera pareja, para que unas pocas tardías no decidan la prueba.",
};
pub const coxTimes: Localized =
    Localized { en: "Give the survival at these times (optional)", es: "Dar la supervivencia en estos tiempos (opcional)" };
pub const coxTimesHint: Localized = Localized {
    en: "Up to 50 numbers separated by spaces or semicolons. With none, at the times of failure.",
    es: "Hasta 50 números separados por espacios o punto y coma. Sin ninguno, en los tiempos de falla.",
};
pub const coxTimesInvalid: Localized = Localized { en: "Give up to 50 numbers of at least 0.", es: "Da hasta 50 números de 0 o más." };
pub const coxResiduals: Localized = Localized { en: "Residual plots", es: "Gráficas de residuos" };
pub const coxPredict: Localized = Localized {
    en: "Give the relative risk of the rows that have every predictor but no time",
    es: "Dar el riesgo relativo de las filas que tienen todos los predictores pero no el tiempo",
};

// P11: Repairable systems.
pub const repairTime: Localized = Localized { en: "Age at each repair", es: "Edad en cada reparación" };
pub const repairTimeHint: Localized = Localized {
    en: "How much use the system had when it was repaired, counted from new: hours, kilometres, cycles. Not the time since the last repair.",
    es: "Cuánto uso tenía el sistema cuando se reparó, contado desde nuevo: horas, kilómetros, ciclos. No el tiempo desde la última reparación.",
};
pub const repairStatus: Localized =
    Localized { en: "Repair or end of watch (optional)", es: "Reparación o fin de la observación (opcional)" };
pub const repairStatusHint: Localized = Localized {
    en: "A column that tells the repairs from the row that says how far each system was followed. With none, each system is taken as followed until its last repair.",
    es: "Una columna que distingue las reparaciones de la fila que dice hasta cuándo se siguió cada sistema. Sin ella, cada sistema se toma como seguido hasta su última reparación.",
};
pub const repairEnded: Localized = Localized { en: "Value for the end of a watch", es: "Valor para el fin de la observación" };
pub const repairEndedAsk: Localized = Localized {
    en: "Type the value that means the watch ended there.",
    es: "Escribe el valor que significa que la observación terminó ahí.",
};
pub const repairEndedTooMany: Localized = Localized {
    en: "That column has {count} different values; it needs two, a repair and the end of a watch.",
    es: "Esa columna tiene {count} valores distintos; necesita dos, una reparación y el fin de la observación.",
};
pub const repairSystem: Localized = Localized { en: "System (optional)", es: "Sistema (opcional)" };
pub const repairSystemHint: Localized = Localized {
    en: "Which machine each row is about. With none, all the rows are one machine's.",
    es: "De qué máquina es cada fila. Sin ella, todas las filas son de una sola máquina.",
};
pub const repairGroup: Localized = Localized { en: "Groups to compare (optional)", es: "Grupos a comparar (opcional)" };
pub const repairGroupHint: Localized = Localized {
    en: "A maker, a site or a design; two groups are tested against each other.",
    es: "Un fabricante, un sitio o un diseño; dos grupos se prueban uno contra otro.",
};
pub const repairGroupsMany: Localized = Localized {
    en: "That column has {count} groups; choose one with at most {max}.",
    es: "Esa columna tiene {count} grupos; elige una con {max} como máximo.",
};
pub const repairCost: Localized = Localized { en: "Cost of each repair (optional)", es: "Costo de cada reparación (opcional)" };
pub const repairCostHint: Localized = Localized {
    en: "Money, hours lost or parts used: the mean then adds these up instead of counting repairs.",
    es: "Dinero, horas perdidas o piezas usadas: la media suma esto en lugar de contar reparaciones.",
};
pub const repairModel: Localized = Localized { en: "Pace of the repairs", es: "Paso de las reparaciones" };
pub const repairModelPower: Localized = Localized { en: "Changes with age (power law)", es: "Cambia con la edad (ley de potencia)" };
pub const repairModelPoisson: Localized = Localized { en: "Constant (Poisson process)", es: "Constante (proceso de Poisson)" };
pub const repairMethod: Localized = Localized { en: "Method", es: "Método" };
pub const repairMethodMl: Localized = Localized { en: "Maximum likelihood", es: "Máxima verosimilitud" };
pub const repairMethodConditional: Localized =
    Localized { en: "Conditional on the number of repairs", es: "Condicional al número de reparaciones" };
pub const repairMethodLs: Localized = Localized { en: "Least squares", es: "Mínimos cuadrados" };
pub const repairMethodHint: Localized = Localized {
    en: "The conditional method lets each system have a rate of its own when it works out the shape; least squares gives no limits.",
    es: "El método condicional deja que cada sistema tenga su propia tasa al calcular la forma; mínimos cuadrados no da límites.",
};
pub const repairAt: Localized =
    Localized { en: "Give the estimates at these ages (optional)", es: "Dar las estimaciones a estas edades (opcional)" };
pub const repairAtHint: Localized = Localized {
    en: "Up to 50 numbers separated by spaces or semicolons. With none, at the longest watch.",
    es: "Hasta 50 números separados por espacios o punto y coma. Sin ninguno, en la observación más larga.",
};
pub const repairAtInvalid: Localized = Localized { en: "Give up to 50 numbers above 0.", es: "Da hasta 50 números mayores que 0." };
pub const repairAhead: Localized =
    Localized { en: "Expect the repairs of the next (optional)", es: "Esperar las reparaciones de los próximos (opcional)" };
pub const repairAheadHint: Localized = Localized {
    en: "A stretch of use, in the unit of the ages: 1000 for the next 1000 hours.",
    es: "Un tramo de uso, en la unidad de las edades: 1000 para las próximas 1000 horas.",
};
pub const repairAheadInvalid: Localized = Localized { en: "Give a number above 0.", es: "Da un número mayor que 0." };

// P11: nonlinear regression.
pub const nldPredictors: Localized = Localized { en: "Predictors (X)", es: "Predictores (X)" };
pub const nldPredictorsHint: Localized = Localized {
    en: "1 to 10 numeric columns; every curve but your own formula takes one.",
    es: "De 1 a 10 columnas numéricas; toda curva que no sea tu propia fórmula toma una.",
};
pub const nldNoPredictor: Localized = Localized { en: "Choose at least one predictor.", es: "Elige al menos un predictor." };
pub const nldOnePredictor: Localized = Localized {
    en: "This curve takes one predictor: choose only one, or type your own formula.",
    es: "Esta curva toma un predictor: elige solo uno, o escribe tu propia fórmula.",
};
pub const nldCurve: Localized = Localized { en: "Curve", es: "Curva" };
pub const nldFormula: Localized = Localized { en: "What the response equals", es: "A qué es igual la respuesta" };
pub const nldFormulaHint: Localized = Localized {
    en: "Such as a*(1 - exp(-b*x)), where x is the predictor and every other name a number to find. With several predictors, write their columns’ names, 'in quotes' when they are more than one word, or C1, C2… Functions: exp, ln, log10, sqrt, abs, sin, cos, tan, asin, acos, atan, sinh, cosh and tanh.",
    es: "Como a*(1 - exp(-b*x)), donde x es el predictor y cualquier otro nombre un número por encontrar. Con varios predictores, escribe los nombres de sus columnas, 'entre comillas' si tienen más de una palabra, o C1, C2… Funciones: exp, ln, log10, sqrt, abs, sin, cos, tan, asin, acos, atan, sinh, cosh y tanh.",
};
pub const nldMore: Localized = Localized { en: "Starting values and limits (optional)", es: "Valores iniciales y límites (opcional)" };
pub const nldMoreHint: Localized = Localized {
    en: "Leave a start blank and StatLab finds it from the data. Limits keep a value within what makes sense; a locked one stays at its start.",
    es: "Deja un inicio en blanco y StatLab lo encuentra en los datos. Los límites mantienen un valor dentro de lo que tiene sentido; uno fijo se queda en su inicio.",
};
pub const nldStart: Localized = Localized { en: "Start of {name}", es: "Inicio de {name}" };
pub const nldLeast: Localized = Localized { en: "Least {name}", es: "Mínimo de {name}" };
pub const nldMost: Localized = Localized { en: "Largest {name}", es: "Máximo de {name}" };
pub const nldLock: Localized = Localized { en: "Lock {name} at its start", es: "Dejar {name} fijo en su inicio" };
pub const nldBad: Localized = Localized {
    en: "Check {name}: numbers only, the least below the largest, and a start when it is locked.",
    es: "Revisa {name}: solo números, el mínimo por debajo del máximo, y un inicio cuando está fijo.",
};
pub const nldMethod: Localized = Localized { en: "Method", es: "Método" };
pub const nldGauss: Localized = Localized { en: "Gauss-Newton", es: "Gauss-Newton" };
pub const nldMarquardt: Localized =
    Localized { en: "Levenberg-Marquardt (steadier from poor starts)", es: "Levenberg-Marquardt (más estable desde malos inicios)" };
pub const nldPredictRows: Localized = Localized {
    en: "Predict the rows that have every predictor but no response",
    es: "Predecir las filas que tienen todos los predictores pero no la respuesta",
};

// P11: orthogonal regression.
pub const ordResponse: Localized =
    Localized { en: "Readings of the instrument to judge (Y)", es: "Lecturas del instrumento por juzgar (Y)" };
pub const ordPredictor: Localized =
    Localized { en: "Readings of the one to compare it with (X)", es: "Lecturas de aquel con el que se compara (X)" };
pub const ordColumnsHint: Localized = Localized {
    en: "The same parts in the same rows: one numeric column, or up to 10, one for each repeat.",
    es: "Las mismas piezas en las mismas filas: una columna numérica, o hasta 10, una por cada repetición.",
};
pub const ordSource: Localized = Localized { en: "How much each one errs", es: "Cuánto se equivoca cada uno" };
pub const ordGiven: Localized = Localized { en: "I know the error variance ratio", es: "Conozco la razón de varianzas del error" };
pub const ordRepeats: Localized = Localized { en: "Estimate it from the repeated readings", es: "Estimarla con las lecturas repetidas" };
pub const ordRepeatsHint: Localized = Localized {
    en: "From the spread between each part’s readings by the same instrument.",
    es: "Con la dispersión entre las lecturas de cada pieza con el mismo instrumento.",
};
pub const ordTooFew: Localized = Localized {
    en: "Choose at least two columns of readings for each instrument.",
    es: "Elige al menos dos columnas de lecturas para cada instrumento.",
};
pub const ordRatio: Localized = Localized { en: "Error variance ratio (Y over X)", es: "Razón de varianzas del error (Y entre X)" };
pub const ordRatioHint: Localized = Localized {
    en: "1 when the two err alike; else (standard deviation of Y’s error ÷ that of X’s)², such as 4 when Y’s is twice X’s. Repeatability studies give them.",
    es: "1 cuando los dos se equivocan igual; si no, (desviación estándar del error de Y ÷ la del error de X)², como 4 cuando la de Y es el doble de la de X. Los estudios de repetibilidad las dan.",
};
pub const ordRatioBad: Localized = Localized { en: "Type a number above 0.", es: "Escribe un número mayor que 0." };
pub const ordCompare: Localized = Localized {
    en: "Both measure the same thing in the same units: compare them with equal readings",
    es: "Los dos miden lo mismo en las mismas unidades: compararlos con lecturas iguales",
};
pub const ordAt: Localized =
    Localized { en: "Read the line at these values of X (optional)", es: "Leer la recta en estos valores de X (opcional)" };
pub const ordAtHint: Localized =
    Localized { en: "Separate values with spaces or semicolons.", es: "Separa los valores con espacios o punto y coma." };
pub const ordLeastSquares: Localized =
    Localized { en: "Draw the least-squares line beside it", es: "Trazar a su lado la recta de mínimos cuadrados" };
// P11: partial least squares.
pub const pldResponses: Localized = Localized { en: "Responses (Y)", es: "Respuestas (Y)" };
pub const pldResponsesHint: Localized = Localized {
    en: "From 1 to 10 numeric columns, predicted together from the same components.",
    es: "De 1 a 10 columnas numéricas, que se predicen juntas con los mismos componentes.",
};
pub const pldContinuousHint: Localized = Localized {
    en: "Numeric columns; they may move together, and be more than the rows. Hold Ctrl (⌘ on a Mac) to choose several.",
    es: "Columnas numéricas; pueden moverse juntas y ser más que las filas. Mantén Ctrl (⌘ en Mac) para elegir varias.",
};
pub const pldValidation: Localized =
    Localized { en: "To choose the number of components, leave out", es: "Para elegir el número de componentes, apartar" };
pub const pldOne: Localized = Localized { en: "One row at a time", es: "Una fila a la vez" };
pub const pldRuns: Localized = Localized { en: "Runs of rows", es: "Tramos de filas" };
pub const pldGroups: Localized =
    Localized { en: "The groups of a column (a batch, a day)", es: "Los grupos de una columna (un lote, un día)" };
pub const pldNone: Localized = Localized { en: "Nothing: use the number given", es: "Nada: usar el número dado" };
pub const pldSize: Localized = Localized { en: "Rows in each run", es: "Filas en cada tramo" };
pub const pldSizeBad: Localized = Localized {
    en: "Give a whole number of 1 or more, at most half the rows.",
    es: "Da un número entero de 1 o más, como máximo la mitad de las filas.",
};
pub const pldGroupsColumn: Localized = Localized { en: "Column of the groups", es: "Columna de los grupos" };
pub const pldGroupsHint: Localized = Localized {
    en: "The rows of each group are left out together and predicted from the others.",
    es: "Las filas de cada grupo se apartan juntas y se predicen con las demás.",
};
pub const pldNoGroups: Localized = Localized {
    en: "Choose the column that says which rows are left out together.",
    es: "Elige la columna que dice qué filas se apartan juntas.",
};
pub const pldMost: Localized = Localized { en: "Most components to try (optional)", es: "Máximo de componentes por probar (opcional)" };
pub const pldMostHint: Localized = Localized {
    en: "From 1 to 50; blank for 10, or as many as the data allow.",
    es: "De 1 a 50; en blanco, 10 o los que permitan los datos.",
};
pub const pldComponents: Localized = Localized { en: "Components to use (optional)", es: "Componentes por usar (opcional)" };
pub const pldComponentsHint: Localized = Localized {
    en: "From 1 to 50; blank for 10, or as many as the data allow. Nothing tests them: leave rows out for that.",
    es: "De 1 a 50; en blanco, 10 o los que permitan los datos. Nada los pone a prueba: aparta filas para eso.",
};
pub const pldComponentsBad: Localized =
    Localized { en: "Give a whole number from 1 to 50, or leave it blank.", es: "Da un número entero de 1 a 50, o déjalo en blanco." };
pub const pldPredict: Localized = Localized {
    en: "Predict the rows that have every predictor but no response",
    es: "Predecir las filas que tienen todos los predictores pero ninguna respuesta",
};
pub const pldListed: Localized =
    Localized { en: "List every row's scores, fits and residuals", es: "Listar las puntuaciones, los ajustes y los residuos de cada fila" };

pub const DIALOGS: &[(&str, Localized)] = &[
    ("analysisVariables", analysisVariables),
    ("analysisNoNumeric", analysisNoNumeric),
    ("normalityTest", normalityTest),
    ("confidenceLevel", confidenceLevel),
    ("graphFitNormal", graphFitNormal),
    ("graphGroups", graphGroups),
    ("graphGroupsHint", graphGroupsHint),
    ("graphTooManyGroups", graphTooManyGroups),
    ("graphShowMean", graphShowMean),
    ("graphStamp", graphStamp),
    ("graphStampHint", graphStampHint),
    ("graphOverlay", graphOverlay),
    ("graphBars", graphBars),
    ("graphBarsCi", graphBarsCi),
    ("graphBarsSe", graphBarsSe),
    ("graphPooled", graphPooled),
    ("graphPooledHint", graphPooledHint),
    ("graphShowData", graphShowData),
    ("graphNeedColumns", graphNeedColumns),
    ("graphYVariables", graphYVariables),
    ("graphYVariable", graphYVariable),
    ("graphXVariable", graphXVariable),
    ("graphYHint", graphYHint),
    ("graphColorGroupsHint", graphColorGroupsHint),
    ("graphLine", graphLine),
    ("graphLineNone", graphLineNone),
    ("graphLineLinear", graphLineLinear),
    ("graphLineConnect", graphLineConnect),
    ("graphMatrixHint", graphMatrixHint),
    ("graphMatrixTooMany", graphMatrixTooMany),
    ("graphMatrixLayout", graphMatrixLayout),
    ("graphMatrixFull", graphMatrixFull),
    ("graphMatrixLower", graphMatrixLower),
    ("graphMatrixLines", graphMatrixLines),
    ("graphSurfaceZ", graphSurfaceZ),
    ("graphSurfaceY", graphSurfaceY),
    ("graphSurfaceX", graphSurfaceX),
    ("graphSurfaceZHint", graphSurfaceZHint),
    ("graphSurfaceMesh", graphSurfaceMesh),
    ("graphSurfaceMeshHint", graphSurfaceMeshHint),
    ("graphSurfaceLevels", graphSurfaceLevels),
    ("graphSurfaceLevelsHint", graphSurfaceLevelsHint),
    ("graphSurfaceWholeError", graphSurfaceWholeError),
    ("advColumns", advColumns),
    ("advColumnsHint", advColumnsHint),
    ("advTwoAxes", advTwoAxes),
    ("advAxes", advAxes),
    ("advAxesHint", advAxesHint),
    ("advAxisLeft", advAxisLeft),
    ("advAxisRight", advAxisRight),
    ("advFlip", advFlip),
    ("advFlipAxis", advFlipAxis),
    ("advAxisScale", advAxisScale),
    ("advScaleRange", advScaleRange),
    ("advScaleZ", advScaleZ),
    ("advScaleCommon", advScaleCommon),
    ("advGroupsHint", advGroupsHint),
    ("advTop", advTop),
    ("advTopHint", advTopHint),
    ("advShape", advShape),
    ("advRectangles", advRectangles),
    ("advHexagons", advHexagons),
    ("advBins", advBins),
    ("advBinsAuto", advBinsAuto),
    ("advBinsCount", advBinsCount),
    ("advBinsWidth", advBinsWidth),
    ("advXBins", advXBins),
    ("advYBins", advYBins),
    ("advBinsInvalid", advBinsInvalid),
    ("advXWidth", advXWidth),
    ("advYWidth", advYWidth),
    ("advWidthInvalid", advWidthInvalid),
    ("advXStart", advXStart),
    ("advYStart", advYStart),
    ("advStartHint", advStartHint),
    ("advCountScale", advCountScale),
    ("advLinear", advLinear),
    ("advLog", advLog),
    ("advMeans", advMeans),
    ("advWaferX", advWaferX),
    ("advWaferXHint", advWaferXHint),
    ("advWaferY", advWaferY),
    ("advMeasure", advMeasure),
    ("advMeasureValue", advMeasureValue),
    ("advMeasureCode", advMeasureCode),
    ("advWaferValue", advWaferValue),
    ("advPass", advPass),
    ("advPassHint", advPassHint),
    ("advWaferColumn", advWaferColumn),
    ("advWaferColumnHint", advWaferColumnHint),
    ("advTooManyWafers", advTooManyWafers),
    ("advLayout", advLayout),
    ("advLayoutEach", advLayoutEach),
    ("advLayoutStack", advLayoutStack),
    ("advDiameter", advDiameter),
    ("advDiameterHint", advDiameterHint),
    ("advDiameterInvalid", advDiameterInvalid),
    ("advNotch", advNotch),
    ("advNotchBottom", advNotchBottom),
    ("advNotchTop", advNotchTop),
    ("advNotchLeft", advNotchLeft),
    ("advNotchRight", advNotchRight),
    ("advExclusion", advExclusion),
    ("advExclusionHint", advExclusionHint),
    ("advExclusionInvalid", advExclusionInvalid),
    ("advRings", advRings),
    ("advRingsHint", advRingsHint),
    ("advRingsInvalid", advRingsInvalid),
    ("advColors", advColors),
    ("advSequential", advSequential),
    ("advDiverging", advDiverging),
    ("advTarget", advTarget),
    ("advTargetHint", advTargetHint),
    ("advSmooth", advSmooth),
    ("graphBubbleSize", graphBubbleSize),
    ("graphBubbleSizeHint", graphBubbleSizeHint),
    ("graphBubbleGroupsHint", graphBubbleGroupsHint),
    ("graphBubbleLabel", graphBubbleLabel),
    ("graphBubbleLabelHint", graphBubbleLabelHint),
    ("ppPositiveHint", ppPositiveHint),
    ("ppIntervals", ppIntervals),
    ("dpDistributionN", dpDistributionN),
    ("dpRemove", dpRemove),
    ("dpAdd", dpAdd),
    ("dpShade", dpShade),
    ("dpAreaNone", dpAreaNone),
    ("dpAreaRight", dpAreaRight),
    ("dpAreaLeft", dpAreaLeft),
    ("dpAreaBoth", dpAreaBoth),
    ("dpAreaMiddle", dpAreaMiddle),
    ("dpShadeBy", dpShadeBy),
    ("dpByProbability", dpByProbability),
    ("dpByX", dpByX),
    ("dpProbabilityField", dpProbabilityField),
    ("dpProbabilityTailHint", dpProbabilityTailHint),
    ("dpProbabilityBothHint", dpProbabilityBothHint),
    ("dpProbabilityMiddleHint", dpProbabilityMiddleHint),
    ("dpX", dpX),
    ("dpXLow", dpXLow),
    ("dpXHigh", dpXHigh),
    ("dpDiscreteXHint", dpDiscreteXHint),
    ("dpDiscreteProbabilityHint", dpDiscreteProbabilityHint),
    ("dpShadeOne", dpShadeOne),
    ("dpProbabilityInvalid", dpProbabilityInvalid),
    ("dpXInvalid", dpXInvalid),
    ("dpXOrder", dpXOrder),
    ("ccTestsLegend", ccTestsLegend),
    ("ccTestsSubgroupHint", ccTestsSubgroupHint),
    ("ccTestsIndividualsHint", ccTestsIndividualsHint),
    ("ccLayout", ccLayout),
    ("ccLayoutColumn", ccLayoutColumn),
    ("ccLayoutRows", ccLayoutRows),
    ("ccRowColumns", ccRowColumns),
    ("ccSubgroups", ccSubgroups),
    ("ccSubgroupSize", ccSubgroupSize),
    ("ccSubgroupSizeHint", ccSubgroupSizeHint),
    ("ccSubgroupIds", ccSubgroupIds),
    ("ccIdColumn", ccIdColumn),
    ("ccIdColumnHint", ccIdColumnHint),
    ("ccSizes", ccSizes),
    ("ccSizesSame", ccSizesSame),
    ("ccSizesColumn", ccSizesColumn),
    ("ccSizesUHint", ccSizesUHint),
    ("ccDefectives", ccDefectives),
    ("ccDefects", ccDefects),
    ("ccSigmaMethod", ccSigmaMethod),
    ("ccSigmaRbar", ccSigmaRbar),
    ("ccSigmaSbar", ccSigmaSbar),
    ("ccSigmaPooled", ccSigmaPooled),
    ("ccStages", ccStages),
    ("ccStagesHint", ccStagesHint),
    ("ccKnown", ccKnown),
    ("ccKnownMean", ccKnownMean),
    ("ccKnownSigma", ccKnownSigma),
    ("ccKnownProportion", ccKnownProportion),
    ("ccKnownCount", ccKnownCount),
    ("ccKnownCountU", ccKnownCountU),
    ("ccKnownHint", ccKnownHint),
    ("ccKnownInvalid", ccKnownInvalid),
    ("ccKnownStages", ccKnownStages),
    ("ccKnownRange", ccKnownRange),
    ("ccKnownPositive", ccKnownPositive),
    ("ccSizeInvalid", ccSizeInvalid),
    ("capVariable", capVariable),
    ("capSubgroupSizeHint", capSubgroupSizeHint),
    ("capSpecsField", capSpecsField),
    ("capLslField", capLslField),
    ("capUslField", capUslField),
    ("capTargetField", capTargetField),
    ("capSpecHint", capSpecHint),
    ("capTargetHint", capTargetHint),
    ("capNumberInvalid", capNumberInvalid),
    ("capSpecMissing", capSpecMissing),
    ("capSpecOrder", capSpecOrder),
    ("capMethods", capMethods),
    ("capSubgroupMethod", capSubgroupMethod),
    ("capIndividualMethod", capIndividualMethod),
    ("capAverageMr", capAverageMr),
    ("capMedianMr", capMedianMr),
    ("capMssd", capMssd),
    ("capUnbiased", capUnbiased),
    ("capHistoricalField", capHistoricalField),
    ("capHistoricalHint", capHistoricalHint),
    ("capTolerance", capTolerance),
    ("capToleranceHint", capToleranceHint),
    ("capAlsoShow", capAlsoShow),
    ("capConfidence", capConfidence),
    ("capLevel", capLevel),
    ("capLevelInvalid", capLevelInvalid),
    ("capSides", capSides),
    ("capTwoSided", capTwoSided),
    ("capLowerBoundField", capLowerBoundField),
    ("capZValues", capZValues),
    ("capTestsHint", capTestsHint),
    ("qtPlot", qtPlot),
    ("qtPlotMean", qtPlotMean),
    ("qtPlotMedian", qtPlotMedian),
    ("qtNoColumns", qtNoColumns),
    ("qtDefects", qtDefects),
    ("qtDefectsHint", qtDefectsHint),
    ("qtFrequencies", qtFrequencies),
    ("qtFrequenciesHint", qtFrequenciesHint),
    ("qtBy", qtBy),
    ("qtByHint", qtByHint),
    ("qtCombine", qtCombine),
    ("qtCombineAfter", qtCombineAfter),
    ("qtCombineHint", qtCombineHint),
    ("qtCombineInvalid", qtCombineInvalid),
    ("qtEffect", qtEffect),
    ("qtEffectHint", qtEffectHint),
    ("qtBranches", qtBranches),
    ("qtBranchesHint", qtBranchesHint),
    ("qtBranchName", qtBranchName),
    ("qtBranchColumn", qtBranchColumn),
    ("qtAddBranch", qtAddBranch),
    ("qtDropEmpty", qtDropEmpty),
    ("qtIncrement", qtIncrement),
    ("qtIncrementHint", qtIncrementHint),
    ("qtIncrementInvalid", qtIncrementInvalid),
    ("barShows", barShows),
    ("barCounts", barCounts),
    ("barFunction", barFunction),
    ("barTable", barTable),
    ("barVariablesHint", barVariablesHint),
    ("barTooManyVariables", barTooManyVariables),
    ("barValues", barValues),
    ("barValuesHint", barValuesHint),
    ("barStat", barStat),
    ("barStatSum", barStatSum),
    ("barStatMean", barStatMean),
    ("barStatMedian", barStatMedian),
    ("barStatMinimum", barStatMinimum),
    ("barStatMaximum", barStatMaximum),
    ("barStatStdev", barStatStdev),
    ("barStatCount", barStatCount),
    ("barStatMissing", barStatMissing),
    ("barCategory", barCategory),
    ("barCategoryHint", barCategoryHint),
    ("barCategoryOptional", barCategoryOptional),
    ("barCategoryRows", barCategoryRows),
    ("barGroups", barGroups),
    ("barGroupsHint", barGroupsHint),
    ("barGroupsYs", barGroupsYs),
    ("barTooManyGroups", barTooManyGroups),
    ("barLayout", barLayout),
    ("barCluster", barCluster),
    ("barStack", barStack),
    ("barPercent", barPercent),
    ("barPercentNone", barPercentNone),
    ("barPercentTotal", barPercentTotal),
    ("barPercentCategory", barPercentCategory),
    ("barPercentHint", barPercentHint),
    ("categoryOrder", categoryOrder),
    ("categoryOrderAlphabetical", categoryOrderAlphabetical),
    ("categoryOrderWorksheet", categoryOrderWorksheet),
    ("categoryOrderIncreasing", categoryOrderIncreasing),
    ("categoryOrderDecreasing", categoryOrderDecreasing),
    ("barLabels", barLabels),
    ("pieShows", pieShows),
    ("pieColumns", pieColumns),
    ("pieColumnsHint", pieColumnsHint),
    ("pieValuesHint", pieValuesHint),
    ("pieTooManyColumns", pieTooManyColumns),
    ("pieLabelColumn", pieLabelColumn),
    ("pieLabelColumnHint", pieLabelColumnHint),
    ("pieByHint", pieByHint),
    ("pieTooManyGroups", pieTooManyGroups),
    ("pieCombine", pieCombine),
    ("pieCombineUnder", pieCombineUnder),
    ("pieCombineHint", pieCombineHint),
    ("pieLabels", pieLabels),
    ("pieLabelsPercent", pieLabelsPercent),
    ("pieLabelsCount", pieLabelsCount),
    ("pieLabelsBoth", pieLabelsBoth),
    ("meansData", meansData),
    ("meansColumns", meansColumns),
    ("meansSummarized", meansSummarized),
    ("meansStacked", meansStacked),
    ("meansStackedSamples", meansStackedSamples),
    ("meansStackedGroups", meansStackedGroups),
    ("meansStackedHint", meansStackedHint),
    ("meansStackedSame", meansStackedSame),
    ("meansSamples", meansSamples),
    ("meansSamplesHint", meansSamplesHint),
    ("meansSample1", meansSample1),
    ("meansSample2", meansSample2),
    ("meansPairedHint", meansPairedHint),
    ("meansSameColumns", meansSameColumns),
    ("meansDifferences", meansDifferences),
    ("meansSize", meansSize),
    ("meansMean", meansMean),
    ("meansStdev", meansStdev),
    ("meansSigmaField", meansSigmaField),
    ("meansSigmaHint", meansSigmaHint),
    ("meansHypothesizedMean", meansHypothesizedMean),
    ("meansHypothesizedHint", meansHypothesizedHint),
    ("meansHypothesizedDifference", meansHypothesizedDifference),
    ("meansAlternative", meansAlternative),
    ("meansNotEqual", meansNotEqual),
    ("meansLess", meansLess),
    ("meansGreater", meansGreater),
    ("meansLevelField", meansLevelField),
    ("meansLevelInvalid", meansLevelInvalid),
    ("meansPooledField", meansPooledField),
    ("basicEvent", basicEvent),
    ("basicEventHint", basicEventHint),
    ("basicProportionColumns", basicProportionColumns),
    ("basicEvents", basicEvents),
    ("basicTrials", basicTrials),
    ("basicEventsInvalid", basicEventsInvalid),
    ("basicTotal", basicTotal),
    ("basicCountsN", basicCountsN),
    ("basicCountsInvalid", basicCountsInvalid),
    ("basicPoissonColumns", basicPoissonColumns),
    ("basicLength", basicLength),
    ("basicLengthHint", basicLengthHint),
    ("basicSigmaSize", basicSigmaSize),
    ("basicSizeInvalid", basicSizeInvalid),
    ("basicPositiveInvalid", basicPositiveInvalid),
    ("basicHypProportion", basicHypProportion),
    ("basicHypProportionInvalid", basicHypProportionInvalid),
    ("basicHypRate", basicHypRate),
    ("basicHypSigma", basicHypSigma),
    ("basicHypRatio", basicHypRatio),
    ("basicHypDifference", basicHypDifference),
    ("basicDifferenceInvalid", basicDifferenceInvalid),
    ("basicOptionalHint", basicOptionalHint),
    ("basicMethod", basicMethod),
    ("basicExact", basicExact),
    ("basicExactRate", basicExactRate),
    ("basicWilson", basicWilson),
    ("basicAgresti", basicAgresti),
    ("basicNormal", basicNormal),
    ("basicPooledProportion", basicPooledProportion),
    ("basicPooledRate", basicPooledRate),
    ("basicNormalData", basicNormalData),
    ("assocColumnsHint", assocColumnsHint),
    ("assocTwoColumns", assocTwoColumns),
    ("assocPearson", assocPearson),
    ("assocSpearman", assocSpearman),
    ("assocCovarianceHint", assocCovarianceHint),
    ("outlierColumnsHint", outlierColumnsHint),
    ("outlierSide", outlierSide),
    ("outlierEither", outlierEither),
    ("outlierSmallest", outlierSmallest),
    ("outlierLargest", outlierLargest),
    ("poissonCounts", poissonCounts),
    ("poissonCountsHint", poissonCountsHint),
    ("poissonFrequencies", poissonFrequencies),
    ("poissonFrequenciesHint", poissonFrequenciesHint),
    ("poissonSameColumns", poissonSameColumns),
    ("poissonHistorical", poissonHistorical),
    ("poissonHistoricalHint", poissonHistoricalHint),
    ("anovaResponses", anovaResponses),
    ("anovaResponsesHint", anovaResponsesHint),
    ("anovaOneResponse", anovaOneResponse),
    ("anovaTwoColumns", anovaTwoColumns),
    ("anovaFactor", anovaFactor),
    ("anovaFactorHint", anovaFactorHint),
    ("anovaTooManyLevels", anovaTooManyLevels),
    ("anovaEqualVariances", anovaEqualVariances),
    ("anovaEqualVariancesHint", anovaEqualVariancesHint),
    ("anovaComparisons", anovaComparisons),
    ("anovaTukey", anovaTukey),
    ("anovaFisher", anovaFisher),
    ("anovaGamesHowell", anovaGamesHowell),
    ("anovaDunnett", anovaDunnett),
    ("anovaHsu", anovaHsu),
    ("anovaControl", anovaControl),
    ("anovaControlHint", anovaControlHint),
    ("anovaControlLooks", anovaControlLooks),
    ("anovaAnyDifference", anovaAnyDifference),
    ("anovaAboveControl", anovaAboveControl),
    ("anovaBelowControl", anovaBelowControl),
    ("anovaBest", anovaBest),
    ("anovaBestLargest", anovaBestLargest),
    ("anovaBestSmallest", anovaBestSmallest),
    ("evTooManyLevels", evTooManyLevels),
    ("evNormal", evNormal),
    ("evNormalHint", evNormalHint),
    ("fpResponses", fpResponses),
    ("fpResponsesHint", fpResponsesHint),
    ("fpFactors", fpFactors),
    ("fpFactorsHintMain", fpFactorsHintMain),
    ("fpFactorsHintPairs", fpFactorsHintPairs),
    ("fpTooManyFactors", fpTooManyFactors),
    ("fpTwoFactors", fpTwoFactors),
    ("fpTooManyLevels", fpTooManyLevels),
    ("fpFull", fpFull),
    ("fpFullHint", fpFullHint),
    ("anomDistribution", anomDistribution),
    ("anomNormal", anomNormal),
    ("anomBinomial", anomBinomial),
    ("anomPoisson", anomPoisson),
    ("anomResponse", anomResponse),
    ("anomCounts", anomCounts),
    ("anomCountsHint", anomCountsHint),
    ("anomFactor", anomFactor),
    ("anomFactorHint", anomFactorHint),
    ("anomFactor2", anomFactor2),
    ("anomFactor2Hint", anomFactor2Hint),
    ("anomTooMany", anomTooMany),
    ("anomSize", anomSize),
    ("anomSizeHint", anomSizeHint),
    ("anomSizeInvalid", anomSizeInvalid),
    ("anomAlpha", anomAlpha),
    ("anomAlphaInvalid", anomAlphaInvalid),
    ("gageWsParts", gageWsParts),
    ("gageWsPartsHint", gageWsPartsHint),
    ("gageWsOperators", gageWsOperators),
    ("gageWsTrials", gageWsTrials),
    ("gageWsTrialsHint", gageWsTrialsHint),
    ("gageWsNames", gageWsNames),
    ("gageWsNamesHint", gageWsNamesHint),
    ("gageWsNamesCount", gageWsNamesCount),
    ("gageWsMeasurement", gageWsMeasurement),
    ("gageWsMeasurementDefault", gageWsMeasurementDefault),
    ("gageWsOrder", gageWsOrder),
    ("gageWsWithin", gageWsWithin),
    ("gageWsAll", gageWsAll),
    ("gageWsStandard", gageWsStandard),
    ("gageWsSizeInvalid", gageWsSizeInvalid),
    ("gageWsPreview", gageWsPreview),
    ("gageWsPreviewRun", gageWsPreviewRun),
    ("gageWsColumnRun", gageWsColumnRun),
    ("gageWsColumnStandard", gageWsColumnStandard),
    ("gageWsColumnPart", gageWsColumnPart),
    ("gageWsColumnOperator", gageWsColumnOperator),
    ("gageWsColumnTrial", gageWsColumnTrial),
    ("gageWsLog", gageWsLog),
    ("gagePart", gagePart),
    ("gagePartHint", gagePartHint),
    ("gageRunPartHint", gageRunPartHint),
    ("gageOperator", gageOperator),
    ("gageOperatorHint", gageOperatorHint),
    ("gagePartNestedHint", gagePartNestedHint),
    ("gageOperatorNested", gageOperatorNested),
    ("gageOperatorNestedHint", gageOperatorNestedHint),
    ("empOperatorHint", empOperatorHint),
    ("empDecision", empDecision),
    ("empDecisionHint", empDecisionHint),
    ("empIncrement", empIncrement),
    ("empIncrementHint", empIncrementHint),
    ("gageMeasurement", gageMeasurement),
    ("gageMethod", gageMethod),
    ("gageAnova", gageAnova),
    ("gageXbarR", gageXbarR),
    ("gageXbarRNeedsOperator", gageXbarRNeedsOperator),
    ("gageAlpha", gageAlpha),
    ("gageAlphaInvalid", gageAlphaInvalid),
    ("gageMultiplier", gageMultiplier),
    ("gageMultiplierHint", gageMultiplierHint),
    ("gageSpecs", gageSpecs),
    ("gageLower", gageLower),
    ("gageUpper", gageUpper),
    ("gageTolerance", gageTolerance),
    ("gageSpecsHint", gageSpecsHint),
    ("gageSpecsOrder", gageSpecsOrder),
    ("gageToleranceAndLimits", gageToleranceAndLimits),
    ("gageHistorical", gageHistorical),
    ("gageHistoricalHint", gageHistoricalHint),
    ("gageNumberInvalid", gageNumberInvalid),
    ("gagePositive", gagePositive),
    ("gageLinReference", gageLinReference),
    ("gageLinReferenceHint", gageLinReferenceHint),
    ("gageLinReadings", gageLinReadings),
    ("gageLinReadingsHint", gageLinReadingsHint),
    ("gageVariation", gageVariation),
    ("gageVariationHint", gageVariationHint),
    ("gageLinMethod", gageLinMethod),
    ("gageLinMethodRange", gageLinMethodRange),
    ("gageLinMethodSd", gageLinMethodSd),
    ("gageT1Readings", gageT1Readings),
    ("gageT1ReadingsHint", gageT1ReadingsHint),
    ("gageT1Reference", gageT1Reference),
    ("gageT1ReferenceHint", gageT1ReferenceHint),
    ("gageT1Specs", gageT1Specs),
    ("gageT1SpecsHint", gageT1SpecsHint),
    ("gageT1NeedsTolerance", gageT1NeedsTolerance),
    ("gageT1Percent", gageT1Percent),
    ("gageT1PercentHint", gageT1PercentHint),
    ("gageT1PercentInvalid", gageT1PercentInvalid),
    ("gageT1Multiplier", gageT1Multiplier),
    ("gageT1MultiplierHint", gageT1MultiplierHint),
    ("gageT1Resolution", gageT1Resolution),
    ("gageT1ResolutionHint", gageT1ResolutionHint),
    ("gageAgData", gageAgData),
    ("gageAgSummarized", gageAgSummarized),
    ("gageAgRaw", gageAgRaw),
    ("gageAgReference", gageAgReference),
    ("gageAgReferenceHint", gageAgReferenceHint),
    ("gageAgCounts", gageAgCounts),
    ("gageAgCountsHint", gageAgCountsHint),
    ("gageAgAnswers", gageAgAnswers),
    ("gageAgAnswersHint", gageAgAnswersHint),
    ("gageAgTrials", gageAgTrials),
    ("gageAgTrialsHint", gageAgTrialsHint),
    ("gageAgTrialsInvalid", gageAgTrialsInvalid),
    ("gageAgAccept", gageAgAccept),
    ("gageAgAcceptHint", gageAgAcceptHint),
    ("gageAgAcceptMissing", gageAgAcceptMissing),
    ("gageAgSide", gageAgSide),
    ("gageAgLowerSide", gageAgLowerSide),
    ("gageAgUpperSide", gageAgUpperSide),
    ("gageAgLimit", gageAgLimit),
    ("gageAgLimitHint", gageAgLimitHint),
    ("gageAgMethod", gageAgMethod),
    ("gageAgAiag", gageAgAiag),
    ("gageAgRegression", gageAgRegression),
    ("agreeRating", agreeRating),
    ("agreeRatingHint", agreeRatingHint),
    ("agreeSample", agreeSample),
    ("agreeSampleHint", agreeSampleHint),
    ("agreeAppraiser", agreeAppraiser),
    ("agreeAppraiserHint", agreeAppraiserHint),
    ("agreeStandard", agreeStandard),
    ("agreeStandardHint", agreeStandardHint),
    ("agreeOrdered", agreeOrdered),
    ("mapRows", mapRows),
    ("mapColumns", mapColumns),
    ("mapRowsHint", mapRowsHint),
    ("mapColumnsHint", mapColumnsHint),
    ("tabVariablesHint", tabVariablesHint),
    ("mapSame", mapSame),
    ("mapValue", mapValue),
    ("mapValueHint", mapValueHint),
    ("mapStatistic", mapStatistic),
    ("mapScale", mapScale),
    ("mapSequential", mapSequential),
    ("mapDiverging", mapDiverging),
    ("mapCenter", mapCenter),
    ("mapCenterHint", mapCenterHint),
    ("mapLow", mapLow),
    ("mapHigh", mapHigh),
    ("mapCapsHint", mapCapsHint),
    ("mapCapsOrder", mapCapsOrder),
    ("mapRowOrder", mapRowOrder),
    ("mapColumnOrder", mapColumnOrder),
    ("mapOrderData", mapOrderData),
    ("mapOrderNatural", mapOrderNatural),
    ("mapOrderMean", mapOrderMean),
    ("mapOrderCluster", mapOrderCluster),
    ("mapShow", mapShow),
    ("corrTooMany", corrTooMany),
    ("corrOrder", corrOrder),
    ("corrGiven", corrGiven),
    ("corrCluster", corrCluster),
    ("corrShape", corrShape),
    ("corrTriangle", corrTriangle),
    ("corrSquare", corrSquare),
    ("tabLayer", tabLayer),
    ("tabLayerHint", tabLayerHint),
    ("tabColumnsOptional", tabColumnsOptional),
    ("tabVariables", tabVariables),
    ("tabStatistics", tabStatistics),
    ("tabNoStatistics", tabNoStatistics),
    ("tabStatCount", tabStatCount),
    ("tabStatMissing", tabStatMissing),
    ("tabStatSum", tabStatSum),
    ("tabStatMean", tabStatMean),
    ("tabStatStdev", tabStatStdev),
    ("tabStatVariance", tabStatVariance),
    ("tabStatMinimum", tabStatMinimum),
    ("tabStatQ1", tabStatQ1),
    ("tabStatMedian", tabStatMedian),
    ("tabStatQ3", tabStatQ3),
    ("tabStatMaximum", tabStatMaximum),
    ("tabStatRowPercent", tabStatRowPercent),
    ("tabStatColumnPercent", tabStatColumnPercent),
    ("tabStatTotalPercent", tabStatTotalPercent),
    ("tablesVariables", tablesVariables),
    ("tablesVariablesHint", tablesVariablesHint),
    ("tablesPercents", tablesPercents),
    ("tablesCumulative", tablesCumulative),
    ("tablesRows", tablesRows),
    ("tablesRowsHint", tablesRowsHint),
    ("tablesColumns", tablesColumns),
    ("tablesColumnsHint", tablesColumnsHint),
    ("tablesFrequencies", tablesFrequencies),
    ("tablesFrequenciesHint", tablesFrequenciesHint),
    ("tablesSame", tablesSame),
    ("tablesTooManyLevels", tablesTooManyLevels),
    ("tablesTooManyCells", tablesTooManyCells),
    ("tablesShowPercents", tablesShowPercents),
    ("tablesPercentsNone", tablesPercentsNone),
    ("tablesPercentsRow", tablesPercentsRow),
    ("tablesPercentsColumn", tablesPercentsColumn),
    ("tablesPercentsTotal", tablesPercentsTotal),
    ("tablesExpected", tablesExpected),
    ("tablesContributions", tablesContributions),
    ("tablesResiduals", tablesResiduals),
    ("tablesFitData", tablesFitData),
    ("tablesFitSummarized", tablesFitSummarized),
    ("tablesFitRaw", tablesFitRaw),
    ("tablesObserved", tablesObserved),
    ("tablesCategories", tablesCategories),
    ("tablesNames", tablesNames),
    ("tablesNamesHint", tablesNamesHint),
    ("tablesTest", tablesTest),
    ("tablesTestEqual", tablesTestEqual),
    ("tablesTestSpecific", tablesTestSpecific),
    ("tablesTestHistorical", tablesTestHistorical),
    ("tablesProportions", tablesProportions),
    ("tablesProportionsHint", tablesProportionsHint),
    ("tablesProportionsNeeded", tablesProportionsNeeded),
    ("npHypothesizedMedian", npHypothesizedMedian),
    ("npMannWhitneyHint", npMannWhitneyHint),
    ("npResponse", npResponse),
    ("npResponseHint", npResponseHint),
    ("npFactor", npFactor),
    ("npFactorHint", npFactorHint),
    ("npTreatment", npTreatment),
    ("npTreatmentHint", npTreatmentHint),
    ("npBlock", npBlock),
    ("npBlockHint", npBlockHint),
    ("npAbove", npAbove),
    ("npAboveHint", npAboveHint),
    ("eqSample", eqSample),
    ("eqTestColumn", eqTestColumn),
    ("eqReferenceColumn", eqReferenceColumn),
    ("eqPairedHint", eqPairedHint),
    ("eqTarget", eqTarget),
    ("eqTargetHint", eqTargetHint),
    ("eqMultiply", eqMultiply),
    ("eqTargetPositive", eqTargetPositive),
    ("eqForm", eqForm),
    ("eqFormDifference", eqFormDifference),
    ("eqFormRatio", eqFormRatio),
    ("eqFormLog", eqFormLog),
    ("eqLogNeedsData", eqLogNeedsData),
    ("eqHypothesis", eqHypothesis),
    ("eqBetween", eqBetween),
    ("eqGreater", eqGreater),
    ("eqLess", eqLess),
    ("eqLower", eqLower),
    ("eqUpper", eqUpper),
    ("eqLimitsHint", eqLimitsHint),
    ("eqRatioLimitsHint", eqRatioLimitsHint),
    ("eqLimitsOrder", eqLimitsOrder),
    ("eqLimitPositive", eqLimitPositive),
    ("eqLevelInvalid", eqLevelInvalid),
    ("eqSubject", eqSubject),
    ("eqSubjectHint", eqSubjectHint),
    ("eqPeriod", eqPeriod),
    ("eqPeriodHint", eqPeriodHint),
    ("eqTreatment", eqTreatment),
    ("eqTreatmentHint", eqTreatmentHint),
    ("eqTestLevel", eqTestLevel),
    ("eqTestLevelHint", eqTestLevelHint),
    ("eqTestLevelInvalid", eqTestLevelInvalid),
    ("eqDifferent", eqDifferent),
    ("pwSizes", pwSizes),
    ("pwSizesEach", pwSizesEach),
    ("pwDifferences", pwDifferences),
    ("pwDifferencesHint", pwDifferencesHint),
    ("pwDifferencesTwoHint", pwDifferencesTwoHint),
    ("pwDifferencesPairedHint", pwDifferencesPairedHint),
    ("pwLargest", pwLargest),
    ("pwLargestHint", pwLargestHint),
    ("pwProportions", pwProportions),
    ("pwProportionsHint", pwProportionsHint),
    ("pwProportions1", pwProportions1),
    ("pwProportions1Hint", pwProportions1Hint),
    ("pwRatiosSd", pwRatiosSd),
    ("pwRatiosVar", pwRatiosVar),
    ("pwRatioOneHint", pwRatioOneHint),
    ("pwRatioTwoHint", pwRatioTwoHint),
    ("pwPowers", pwPowers),
    ("pwPowersHint", pwPowersHint),
    ("pwTwoOfThree", pwTwoOfThree),
    ("pwListInvalid", pwListInvalid),
    ("pwTooMany", pwTooMany),
    ("pwSizeInvalid1", pwSizeInvalid1),
    ("pwSizeInvalid2", pwSizeInvalid2),
    ("pwPowerInvalid", pwPowerInvalid),
    ("pwProportionInvalid", pwProportionInvalid),
    ("pwRatioInvalid", pwRatioInvalid),
    ("pwDifferenceInvalid", pwDifferenceInvalid),
    ("pwSigmaPaired", pwSigmaPaired),
    ("pwSigmaHint", pwSigmaHint),
    ("pwHypothesized", pwHypothesized),
    ("pwBaseline", pwBaseline),
    ("pwOneProportionInvalid", pwOneProportionInvalid),
    ("pwLevels", pwLevels),
    ("pwLevelsInvalid", pwLevelsInvalid),
    ("pwScale", pwScale),
    ("pwScaleSd", pwScaleSd),
    ("pwScaleVar", pwScaleVar),
    ("pwMethod", pwMethod),
    ("pwMethodF", pwMethodF),
    ("pwMethodLevene", pwMethodLevene),
    ("pwAlpha", pwAlpha),
    ("pwAlphaInvalid", pwAlphaInvalid),
    ("dpTwoOfThree", dpTwoOfThree),
    ("dpReplicates", dpReplicates),
    ("dpReplicatesHint", dpReplicatesHint),
    ("dpReplicatesInvalid", dpReplicatesInvalid),
    ("dpEffects", dpEffects),
    ("dpEffectsHint", dpEffectsHint),
    ("dpEffectInvalid", dpEffectInvalid),
    ("dpCenters", dpCenters),
    ("dpCentersInvalid", dpCentersInvalid),
    ("dpBlocks", dpBlocks),
    ("dpCurvature", dpCurvature),
    ("dpSigmaHint", dpSigmaHint),
    ("dpTerms", dpTerms),
    ("ssParameter", ssParameter),
    ("ssMean", ssMean),
    ("ssProportion", ssProportion),
    ("ssRate", ssRate),
    ("ssStdev", ssStdev),
    ("ssVariance", ssVariance),
    ("ssPlanningSigma", ssPlanningSigma),
    ("ssPlanningProportion", ssPlanningProportion),
    ("ssPlanningRate", ssPlanningRate),
    ("ssPlanningVariance", ssPlanningVariance),
    ("ssPlanningHint", ssPlanningHint),
    ("ssProportionInvalid", ssProportionInvalid),
    ("ssKnown", ssKnown),
    ("ssLength", ssLength),
    ("ssLengthHint", ssLengthHint),
    ("ssEitherList", ssEitherList),
    ("ssMargins", ssMargins),
    ("ssMarginsHint", ssMarginsHint),
    ("ssMarginInvalid", ssMarginInvalid),
    ("ssUnitsField", ssUnitsField),
    ("ssInterval", ssInterval),
    ("ssTwoSided", ssTwoSided),
    ("ssLowerBound", ssLowerBound),
    ("ssUpperBound", ssUpperBound),
    ("ssLevelInvalid", ssLevelInvalid),
    ("tiCoverage", tiCoverage),
    ("tiCoverageInvalid", tiCoverageInvalid),
    ("tiEitherList", tiEitherList),
    ("tiTargets", tiTargets),
    ("tiTargetsHint", tiTargetsHint),
    ("tiTargetInvalid", tiTargetInvalid),
    ("tiSizeInvalid", tiSizeInvalid),
    ("tiInterval", tiInterval),
    ("tiTwoSided", tiTwoSided),
    ("tiOneSided", tiOneSided),
    ("tiChance", tiChance),
    ("tiChanceInvalid", tiChanceInvalid),
    ("rsStatistic", rsStatistic),
    ("rsMean", rsMean),
    ("rsMedian", rsMedian),
    ("rsStdev", rsStdev),
    ("rsVariance", rsVariance),
    ("rsSum", rsSum),
    ("rsMinimum", rsMinimum),
    ("rsMaximum", rsMaximum),
    ("rsSamplesHint", rsSamplesHint),
    ("rsDifferenceHint", rsDifferenceHint),
    ("rsResamples", rsResamples),
    ("rsResamplesHint", rsResamplesHint),
    ("rsResamplesInvalid", rsResamplesInvalid),
    ("rsSeed", rsSeed),
    ("rsSeedHint", rsSeedHint),
    ("rsSeedInvalid", rsSeedInvalid),
    ("rsLevelInvalid", rsLevelInvalid),
    ("rsMethod", rsMethod),
    ("rsAuto", rsAuto),
    ("rsSampled", rsSampled),
    ("flResponse", flResponse),
    ("flResponseHint", flResponseHint),
    ("flPredictor", flPredictor),
    ("flPredictorHint", flPredictorHint),
    ("flModel", flModel),
    ("flLinear", flLinear),
    ("flQuadratic", flQuadratic),
    ("flCubic", flCubic),
    ("flPredict", flPredict),
    ("flPredictHint", flPredictHint),
    ("flShowCi", flShowCi),
    ("flShowPi", flShowPi),
    ("flResiduals", flResiduals),
    ("flSameColumns", flSameColumns),
    ("frResponseHint", frResponseHint),
    ("frContinuous", frContinuous),
    ("frContinuousHint", frContinuousHint),
    ("frCategorical", frCategorical),
    ("frCategoricalHint", frCategoricalHint),
    ("frNoPredictor", frNoPredictor),
    ("frTooManyLevels", frTooManyLevels),
    ("frLinear", frLinear),
    ("frInteractions", frInteractions),
    ("frQuadratic", frQuadratic),
    ("frWeights", frWeights),
    ("frWeightsHint", frWeightsHint),
    ("frSelection", frSelection),
    ("frSelectionNone", frSelectionNone),
    ("frStepwise", frStepwise),
    ("frForward", frForward),
    ("frBackward", frBackward),
    ("frForwardAicc", frForwardAicc),
    ("frForwardBic", frForwardBic),
    ("frSelectionHint", frSelectionHint),
    ("frAlphaEnter", frAlphaEnter),
    ("frAlphaRemove", frAlphaRemove),
    ("frAlphaInvalid", frAlphaInvalid),
    ("frAlphaOrder", frAlphaOrder),
    ("frHierarchical", frHierarchical),
    ("frPredict", frPredict),
    ("gmFactors", gmFactors),
    ("gmFactorsHint", gmFactorsHint),
    ("gmNoFactor", gmNoFactor),
    ("gmCovariates", gmCovariates),
    ("gmCovariatesHint", gmCovariatesHint),
    ("gmMain", gmMain),
    ("gmTwoWay", gmTwoWay),
    ("gmFull", gmFull),
    ("gmMeans", gmMeans),
    ("gmComparisons", gmComparisons),
    ("gmControlFactor", gmControlFactor),
    ("gmControlFactorHint", gmControlFactorHint),
    ("opResponses", opResponses),
    ("opResponsesHint", opResponsesHint),
    ("opResponseN", opResponseN),
    ("opGoal", opGoal),
    ("opMaximize", opMaximize),
    ("opMinimize", opMinimize),
    ("opTarget", opTarget),
    ("opLowerN", opLowerN),
    ("opTargetN", opTargetN),
    ("opUpperN", opUpperN),
    ("opWeightN", opWeightN),
    ("opImportanceN", opImportanceN),
    ("opAddResponse", opAddResponse),
    ("opNoResponse", opNoResponse),
    ("opBadGoal", opBadGoal),
    ("opContinuousHint", opContinuousHint),
    ("bsFree", bsFree),
    ("bsFreeHint", bsFreeHint),
    ("bsNoFree", bsNoFree),
    ("bsTooMany", bsTooMany),
    ("bsAlways", bsAlways),
    ("bsAlwaysHint", bsAlwaysHint),
    ("bsBest", bsBest),
    ("bsBestInvalid", bsBestInvalid),
    ("glResponseBinaryHint", glResponseBinaryHint),
    ("glTrials", glTrials),
    ("glTrialsHint", glTrialsHint),
    ("glEvent", glEvent),
    ("glEventHint", glEventHint),
    ("glLink", glLink),
    ("glLogit", glLogit),
    ("glNormit", glNormit),
    ("glGompit", glGompit),
    ("glResponseCountHint", glResponseCountHint),
    ("glExposure", glExposure),
    ("glExposureHint", glExposureHint),
    ("crResponseOrdinalHint", crResponseOrdinalHint),
    ("crResponseNominalHint", crResponseNominalHint),
    ("crCategoryCount", crCategoryCount),
    ("crOrder", crOrder),
    ("crOrderHint", crOrderHint),
    ("crOrderTwice", crOrderTwice),
    ("crOrderLeavesOut", crOrderLeavesOut),
    ("crReference", crReference),
    ("crReferenceLast", crReferenceLast),
    ("crReferenceHint", crReferenceHint),
    ("crFrequencies", crFrequencies),
    ("crFrequenciesHint", crFrequenciesHint),
    ("doeFactors", doeFactors),
    ("doeFactorsHint", doeFactorsHint),
    ("doeRuns", doeRuns),
    ("doeRunsFull", doeRunsFull),
    ("doeRunsFraction", doeRunsFraction),
    ("doeRunsPb", doeRunsPb),
    ("doeRunsHint", doeRunsHint),
    ("doeRunsPbHint", doeRunsPbHint),
    ("doeReplicates", doeReplicates),
    ("doeCenterPoints", doeCenterPoints),
    ("doeCenterPointsHint", doeCenterPointsHint),
    ("doeBlocks", doeBlocks),
    ("doeOneBlock", doeOneBlock),
    ("doeBlocksCount", doeBlocksCount),
    ("doeBlocksHint", doeBlocksHint),
    ("doeFactorTable", doeFactorTable),
    ("doeFactorTableHint", doeFactorTableHint),
    ("doeNameN", doeNameN),
    ("doeLowN", doeLowN),
    ("doeHighN", doeHighN),
    ("doeRandomize", doeRandomize),
    ("doeFactorsInvalid", doeFactorsInvalid),
    ("doeReplicatesInvalid", doeReplicatesInvalid),
    ("doeCenterInvalid", doeCenterInvalid),
    ("doeLevelsInvalid", doeLevelsInvalid),
    ("doeCenterText", doeCenterText),
    ("doeTooManyRuns", doeTooManyRuns),
    ("doeSummary", doeSummary),
    ("doeSummaryFull", doeSummaryFull),
    ("doeSummaryGenerators", doeSummaryGenerators),
    ("doeSummaryAliases", doeSummaryAliases),
    ("doeSummaryBlocks", doeSummaryBlocks),
    ("doeSummaryPb", doeSummaryPb),
    ("doeMoreWords", doeMoreWords),
    ("doeMoreChains", doeMoreChains),
    ("doeLogFactorial", doeLogFactorial),
    ("doeLogPb", doeLogPb),
    ("doeLogRandom", doeLogRandom),
    ("doeLogStandard", doeLogStandard),
    ("doeColumnStandard", doeColumnStandard),
    ("doeColumnRun", doeColumnRun),
    ("doeColumnCenter", doeColumnCenter),
    ("doeColumnBlocks", doeColumnBlocks),
    ("genReplicates", genReplicates),
    ("genFactorTableHint", genFactorTableHint),
    ("genLevelsN", genLevelsN),
    ("genLevelsInvalid", genLevelsInvalid),
    ("genSummary", genSummary),
    ("genSummaryAnalyze", genSummaryAnalyze),
    ("genLog", genLog),
    ("rsaFactorsHint", rsaFactorsHint),
    ("rsaTooFew", rsaTooFew),
    ("rsaOneValue", rsaOneValue),
    ("rsaModel", rsaModel),
    ("rsaModelFull", rsaModelFull),
    ("rsaModelLinear", rsaModelLinear),
    ("rsaModelSquares", rsaModelSquares),
    ("rsaModelInteractions", rsaModelInteractions),
    ("rsaAlphaHint", rsaAlphaHint),
    ("rsmType", rsmType),
    ("rsmComposite", rsmComposite),
    ("rsmBoxBehnken", rsmBoxBehnken),
    ("rsmFactorsHint", rsmFactorsHint),
    ("rsmFactorsInvalid", rsmFactorsInvalid),
    ("rsmCube", rsmCube),
    ("rsmCubeHint", rsmCubeHint),
    ("rsmBlocks2", rsmBlocks2),
    ("rsmBlocksSplit", rsmBlocksSplit),
    ("rsmBlocksHint", rsmBlocksHint),
    ("rsmBlockReplicates", rsmBlockReplicates),
    ("rsmAlpha", rsmAlpha),
    ("rsmAlphaRotatable", rsmAlphaRotatable),
    ("rsmAlphaOrthogonal", rsmAlphaOrthogonal),
    ("rsmAlphaFace", rsmAlphaFace),
    ("rsmAlphaCustom", rsmAlphaCustom),
    ("rsmAlphaValue", rsmAlphaValue),
    ("rsmAlphaHint", rsmAlphaHint),
    ("rsmAlphaInvalid", rsmAlphaInvalid),
    ("rsmOrthogonalUnblocked", rsmOrthogonalUnblocked),
    ("rsmInscribed", rsmInscribed),
    ("rsmCenters", rsmCenters),
    ("rsmCubeCenters", rsmCubeCenters),
    ("rsmAxialCenters", rsmAxialCenters),
    ("rsmCentersHint", rsmCentersHint),
    ("rsmFactorTableHint", rsmFactorTableHint),
    ("rsmFactorTableHintBb", rsmFactorTableHintBb),
    ("rsmLevelsInvalid", rsmLevelsInvalid),
    ("rsmSummaryComposite", rsmSummaryComposite),
    ("rsmSummaryBoxBehnken", rsmSummaryBoxBehnken),
    ("rsmSummaryRanges", rsmSummaryRanges),
    ("rsmRange", rsmRange),
    ("rsmSummaryAnalyze", rsmSummaryAnalyze),
    ("rsmLogComposite", rsmLogComposite),
    ("rsmLogBoxBehnken", rsmLogBoxBehnken),
    ("rsmColumnPoint", rsmColumnPoint),
    ("mixType", mixType),
    ("mixLattice", mixLattice),
    ("mixCentroid", mixCentroid),
    ("mixExtreme", mixExtreme),
    ("mixComponents", mixComponents),
    ("mixComponentsInvalid", mixComponentsInvalid),
    ("mixDegree", mixDegree),
    ("mixDegreeHint", mixDegreeHint),
    ("mixDegreeEv", mixDegreeEv),
    ("mixDegreeEvHint", mixDegreeEvHint),
    ("mixDegreeInvalid", mixDegreeInvalid),
    ("mixTotal", mixTotal),
    ("mixTotalHint", mixTotalHint),
    ("mixTotalInvalid", mixTotalInvalid),
    ("mixComponentTable", mixComponentTable),
    ("mixComponentTableHint", mixComponentTableHint),
    ("mixComponentTableHintEv", mixComponentTableHintEv),
    ("mixNameN", mixNameN),
    ("mixLowerN", mixLowerN),
    ("mixUpperN", mixUpperN),
    ("mixLimitsInvalid", mixLimitsInvalid),
    ("mixNoRegion", mixNoRegion),
    ("mixCenter", mixCenter),
    ("mixAxial", mixAxial),
    ("mixReplicates", mixReplicates),
    ("mixSummary", mixSummary),
    ("mixSummaryPseudo", mixSummaryPseudo),
    ("mixLogLattice", mixLogLattice),
    ("mixLogCentroid", mixLogCentroid),
    ("mixLogExtreme", mixLogExtreme),
    ("mixaComponents", mixaComponents),
    ("mixaComponentsHint", mixaComponentsHint),
    ("mixaTooFew", mixaTooFew),
    ("mixaTooMany", mixaTooMany),
    ("mixaModel", mixaModel),
    ("mixaLinear", mixaLinear),
    ("mixaQuadratic", mixaQuadratic),
    ("mixaSpecialCubic", mixaSpecialCubic),
    ("mixaFullCubic", mixaFullCubic),
    ("mixaSpecialNeedsThree", mixaSpecialNeedsThree),
    ("mixaPseudo", mixaPseudo),
    ("mixaTrace", mixaTrace),
    ("facFactors", facFactors),
    ("facFactorsHint", facFactorsHint),
    ("facNoFactor", facNoFactor),
    ("facTooManyFactors", facTooManyFactors),
    ("facNotTwoLevels", facNotTwoLevels),
    ("facLevels", facLevels),
    ("facLevelsHint", facLevelsHint),
    ("facLevelsInvalid", facLevelsInvalid),
    ("facBlocks", facBlocks),
    ("facBlocksHint", facBlocksHint),
    ("facOrder", facOrder),
    ("facOrder1", facOrder1),
    ("facOrder2", facOrder2),
    ("facOrder3", facOrder3),
    ("facOrderAll", facOrderAll),
    ("facCurvature", facCurvature),
    ("facAlpha", facAlpha),
    ("facAlphaHint", facAlphaHint),
    ("bfacAlphaHint", bfacAlphaHint),
    ("twdColumn", twdColumn),
    ("twdSizeHint", twdSizeHint),
    ("twdSpan", twdSpan),
    ("twdSpanHint", twdSpanHint),
    ("twdSpanInvalid", twdSpanInvalid),
    ("twdLambda", twdLambda),
    ("twdLambdaHint", twdLambdaHint),
    ("twdLambdaInvalid", twdLambdaInvalid),
    ("twdWidth", twdWidth),
    ("twdWidthHint", twdWidthHint),
    ("twdWidthInvalid", twdWidthInvalid),
    ("twdK", twdK),
    ("twdKHint", twdKHint),
    ("twdKInvalid", twdKInvalid),
    ("twdH", twdH),
    ("twdHHint", twdHHint),
    ("twdHInvalid", twdHInvalid),
    ("twdTarget", twdTarget),
    ("twdTargetHint", twdTargetHint),
    ("twdSigma", twdSigma),
    ("twdSigmaHint", twdSigmaHint),
    ("twdPositive", twdPositive),
    ("twdMethodHint", twdMethodHint),
    ("spdSigmaZ", spdSigmaZ),
    ("spdSigmaZHint", spdSigmaZHint),
    ("spdPart", spdPart),
    ("spdPartHint", spdPartHint),
    ("spdSigmaBy", spdSigmaBy),
    ("spdByConstant", spdByConstant),
    ("spdByRelative", spdByRelative),
    ("spdByParts", spdByParts),
    ("spdByRuns", spdByRuns),
    ("spdRelativeKnown", spdRelativeKnown),
    ("spdMeans", spdMeans),
    ("spdSigmas", spdSigmas),
    ("spdKnownHint", spdKnownHint),
    ("spdZmrTestsHint", spdZmrTestsHint),
    ("spdWithin", spdWithin),
    ("spdWithinR", spdWithinR),
    ("spdWithinS", spdWithinS),
    ("spdBwTestsHint", spdBwTestsHint),
    ("spdMean", spdMean),
    ("spdWeights", spdWeights),
    ("spdWeightsHint", spdWeightsHint),
    ("spdWeightsInvalid", spdWeightsInvalid),
    ("spdReset", spdReset),
    ("tagArray", tagArray),
    ("tagArrayHint", tagArrayHint),
    ("tagFactorCount", tagFactorCount),
    ("tagFactorCountHint", tagFactorCountHint),
    ("tagFactorCountInvalid", tagFactorCountInvalid),
    ("tagFactorTableHint", tagFactorTableHint),
    ("tagColumnN", tagColumnN),
    ("tagRowInvalid", tagRowInvalid),
    ("tagSummary", tagSummary),
    ("tagSummaryAlias", tagSummaryAlias),
    ("tagSummaryFree", tagSummaryFree),
    ("tagSummarySpread", tagSummarySpread),
    ("tagSummaryNext", tagSummaryNext),
    ("tagLog", tagLog),
    ("tagaResponses", tagaResponses),
    ("tagaResponsesHint", tagaResponsesHint),
    ("tagaNoResponse", tagaNoResponse),
    ("tagaNominalNeedsTwo", tagaNominalNeedsTwo),
    ("tagaFactors", tagaFactors),
    ("tagaFactorsHint", tagaFactorsHint),
    ("tagaNoFactor", tagaNoFactor),
    ("tagaTooMany", tagaTooMany),
    ("tagaSignal", tagaSignal),
    ("tagaLarger", tagaLarger),
    ("tagaSmaller", tagaSmaller),
    ("tagaNominal", tagaNominal),
    ("tagaNominalSd", tagaNominalSd),
    ("redGapsColumn", redGapsColumn),
    ("redTimesColumn", redTimesColumn),
    ("redBaseline", redBaseline),
    ("redBaselineHint", redBaselineHint),
    ("redBaselineInvalid", redBaselineInvalid),
    ("redChance", redChance),
    ("redKnownHint", redKnownHint),
    ("redDistribution", redDistribution),
    ("redWeibull", redWeibull),
    ("redExponential", redExponential),
    ("redShape", redShape),
    ("redScale", redScale),
    ("redMeanTime", redMeanTime),
    ("redBothShapeScale", redBothShapeScale),
    ("redWidth", redWidth),
    ("redWidthHint", redWidthHint),
    ("redWidthRange", redWidthRange),
    ("redTest1", redTest1),
    ("redTest2", redTest2),
    ("redRun", redRun),
    ("redRunHint", redRunHint),
    ("redRunInvalid", redRunInvalid),
    ("mvdNeedTwo", mvdNeedTwo),
    ("mvdVariables", mvdVariables),
    ("mvdSizeHint", mvdSizeHint),
    ("mvdSizeHintGv", mvdSizeHintGv),
    ("mvdBaseline", mvdBaseline),
    ("mvdBaselineHint", mvdBaselineHint),
    ("mvdMeans", mvdMeans),
    ("mvdCovariance", mvdCovariance),
    ("mvdGivenHint", mvdGivenHint),
    ("mvdGivenInvalid", mvdGivenInvalid),
    ("mvdEstimatedFrom", mvdEstimatedFrom),
    ("mvdEstimatedFromHint", mvdEstimatedFromHint),
    ("mvdAlpha", mvdAlpha),
    ("mvdAlphaHint", mvdAlphaHint),
    ("mvdAlphaRange", mvdAlphaRange),
    ("mvdDeterminant", mvdDeterminant),
    ("mvdDeterminantHint", mvdDeterminantHint),
    ("mvdWidthHint", mvdWidthHint),
    ("mvdLambda", mvdLambda),
    ("mvdLambdaHint", mvdLambdaHint),
    ("mvdLambdaRange", mvdLambdaRange),
    ("mvdH", mvdH),
    ("mvdHHint", mvdHHint),
    ("mvdArl", mvdArl),
    ("mvdArlHint", mvdArlHint),
    ("mvdArlRange", mvdArlRange),
    ("cmdVariable", cmdVariable),
    ("cmdDistribution", cmdDistribution),
    ("cmdLognormal", cmdLognormal),
    ("cmdWeibull", cmdWeibull),
    ("cmdGamma", cmdGamma),
    ("cmdExponential", cmdExponential),
    ("cmdSmallest", cmdSmallest),
    ("cmdLargest", cmdLargest),
    ("cmdDistributionHint", cmdDistributionHint),
    ("cmdLevel", cmdLevel),
    ("cmdLevelHint", cmdLevelHint),
    ("cmdLevelRateHint", cmdLevelRateHint),
    ("cmdLevelInvalid", cmdLevelInvalid),
    ("cmdLambda", cmdLambda),
    ("cmdLambdaOptimal", cmdLambdaOptimal),
    ("cmdLambdaRounded", cmdLambdaRounded),
    ("cmdLambdaGiven", cmdLambdaGiven),
    ("cmdLambdaValue", cmdLambdaValue),
    ("cmdLambdaInvalid", cmdLambdaInvalid),
    ("cmdSpecOptional", cmdSpecOptional),
    ("cmdSubgroupsBw", cmdSubgroupsBw),
    ("cmdBatches", cmdBatches),
    ("cmdBatchSize", cmdBatchSize),
    ("cmdBatchIds", cmdBatchIds),
    ("cmdBatchColumns", cmdBatchColumns),
    ("cmdSizeTwo", cmdSizeTwo),
    ("cmdMethod", cmdMethod),
    ("cmdPooled", cmdPooled),
    ("cmdRbar", cmdRbar),
    ("cmdSbar", cmdSbar),
    ("cmdDefectives", cmdDefectives),
    ("cmdDefects", cmdDefects),
    ("cmdSampleSize", cmdSampleSize),
    ("cmdSizeConstant", cmdSizeConstant),
    ("cmdSizeColumn", cmdSizeColumn),
    ("cmdSizeColumnLabel", cmdSizeColumnLabel),
    ("cmdUnits", cmdUnits),
    ("cmdSizeInvalid", cmdSizeInvalid),
    ("cmdUnitsInvalid", cmdUnitsInvalid),
    ("cmdOpportunities", cmdOpportunities),
    ("cmdOpportunitiesHint", cmdOpportunitiesHint),
    ("tlData", tlData),
    ("tlSamplesHint", tlSamplesHint),
    ("tlTwoSided", tlTwoSided),
    ("tlLower", tlLower),
    ("tlUpper", tlUpper),
    ("tlLevelInvalid", tlLevelInvalid),
    ("tlSummaryHint", tlSummaryHint),
    ("asKind", asKind),
    ("asKindAttributes", asKindAttributes),
    ("asKindVariables", asKindVariables),
    ("asMode", asMode),
    ("asModeCreate", asModeCreate),
    ("asModeCompare", asModeCompare),
    ("asDistribution", asDistribution),
    ("asDistBinomial", asDistBinomial),
    ("asDistHyper", asDistHyper),
    ("asDistPoisson", asDistPoisson),
    ("asSigma", asSigma),
    ("asSigmaUnknown", asSigmaUnknown),
    ("asSigmaKnown", asSigmaKnown),
    ("asAql", asAql),
    ("asRql", asRql),
    ("asLevelsHint", asLevelsHint),
    ("asLevelInvalid", asLevelInvalid),
    ("asLevelsOrder", asLevelsOrder),
    ("asAlpha", asAlpha),
    ("asBeta", asBeta),
    ("asRiskInvalid", asRiskInvalid),
    ("asLot", asLot),
    ("asLotHint", asLotHint),
    ("asLotNeeded", asLotNeeded),
    ("asLotInvalid", asLotInvalid),
    ("asSizes", asSizes),
    ("asSizesHint", asSizesHint),
    ("asSizeInvalid", asSizeInvalid),
    ("asAcceptance", asAcceptance),
    ("asCritical", asCritical),
    ("asAcceptanceHint", asAcceptanceHint),
    ("asAcceptanceInvalid", asAcceptanceInvalid),
    ("asCriticalInvalid", asCriticalInvalid),
    ("vddComponents", vddComponents),
    ("vddComponentsHint", vddComponentsHint),
    ("vddComponentName", vddComponentName),
    ("vddComponentShort", vddComponentShort),
    ("vddComponentValue", vddComponentValue),
    ("vddComponentK", vddComponentK),
    ("vddComponentKHint", vddComponentKHint),
    ("vddStage", vddStage),
    ("vddStageMs", vddStageMs),
    ("vddStageMp", vddStageMp),
    ("vddKind", vddKind),
    ("vddKindStandard", vddKindStandard),
    ("vddKindExpanded", vddKindExpanded),
    ("vddKindRectangular", vddKindRectangular),
    ("vddKindResolution", vddKindResolution),
    ("vddKindRepeatability", vddKindRepeatability),
    ("vddStartCalibration", vddStartCalibration),
    ("vddStartResolution", vddStartResolution),
    ("vddStartRepeatability", vddStartRepeatability),
    ("vddStartOperators", vddStartOperators),
    ("vddAddComponent", vddAddComponent),
    ("vddReadings", vddReadings),
    ("vddReadingsHint", vddReadingsHint),
    ("vddReference", vddReference),
    ("vddReferenceHint", vddReferenceHint),
    ("vddNeedsReference", vddNeedsReference),
    ("vddSpec", vddSpec),
    ("vddLsl", vddLsl),
    ("vddUsl", vddUsl),
    ("vddTolerance", vddTolerance),
    ("vddToleranceHint", vddToleranceHint),
    ("vddNeedsSpec", vddNeedsSpec),
    ("vddK", vddK),
    ("vddKHint", vddKHint),
    ("vddKInvalid", vddKInvalid),
    ("vddQMs", vddQMs),
    ("vddQMp", vddQMp),
    ("vddResolutionLimit", vddResolutionLimit),
    ("vddLimitHint", vddLimitHint),
    ("vddLimitInvalid", vddLimitInvalid),
    ("vddValueInvalid", vddValueInvalid),
    ("vddPositive", vddPositive),
    ("acdLimitsHint", acdLimitsHint),
    ("acdNeedsLimit", acdNeedsLimit),
    ("acdP1", acdP1),
    ("acdP1Hint", acdP1Hint),
    ("acdAlpha", acdAlpha),
    ("acdAlphaHint", acdAlphaHint),
    ("acdP2", acdP2),
    ("acdP2Hint", acdP2Hint),
    ("acdP2Order", acdP2Order),
    ("acdBeta", acdBeta),
    ("acdBetaHint", acdBetaHint),
    ("acdRiskInvalid", acdRiskInvalid),
    ("acdPercentInvalid", acdPercentInvalid),
    // P5: the charts of variation and two dominant-cause tools.
    ("vrdResponse", vrdResponse),
    ("vrdFactors", vrdFactors),
    ("vrdFactorsHint", vrdFactorsHint),
    ("vrdFactorsHintVariability", vrdFactorsHintVariability),
    ("vrdTooManyFactors", vrdTooManyFactors),
    ("vrdTooManyLevels", vrdTooManyLevels),
    ("vrdCenter", vrdCenter),
    ("vrdMeans", vrdMeans),
    ("vrdMedians", vrdMedians),
    ("vrdModel", vrdModel),
    ("vrdNested", vrdNested),
    ("vrdCrossed", vrdCrossed),
    ("vrdSdChart", vrdSdChart),
    ("mgdFirst", mgdFirst),
    ("mgdSecond", mgdSecond),
    ("mgdSecondHint", mgdSecondHint),
    ("mgdSame", mgdSame),
    ("mgdNeedsTwo", mgdNeedsTwo),
    ("mgdBand", mgdBand),
    ("mgdBandRange", mgdBandRange),
    ("mgdBandSd", mgdBandSd),
    ("mgdGuide", mgdGuide),
    ("mgdGuideHint", mgdGuideHint),
    ("mgdGuideInvalid", mgdGuideInvalid),
    ("mgdLevel", mgdLevel),
    ("mgdLevelInvalid", mgdLevelInvalid),
    ("tpdCause", tpdCause),
    ("tpdOutput", tpdOutput),
    ("tpdOutputHint", tpdOutputHint),
    ("tpdSame", tpdSame),
    ("tpdLsl", tpdLsl),
    ("tpdUsl", tpdUsl),
    ("tpdSpecHint", tpdSpecHint),
    ("tpdNeedsLimit", tpdNeedsLimit),
    ("tpdOrder", tpdOrder),
    ("tpdBand", tpdBand),
    ("tpdBandSigma", tpdBandSigma),
    ("tpdBandEnclose", tpdBandEnclose),
    ("tpdBandPrediction", tpdBandPrediction),
    ("tpdK", tpdK),
    ("tpdKHint", tpdKHint),
    ("tpdKInvalid", tpdKInvalid),
    // P5's dominant-cause tools.
    ("dcdStage", dcdStage),
    ("dcdStageHint", dcdStageHint),
    ("dcdPart", dcdPart),
    ("dcdSetting", dcdSetting),
    ("dcdSwappedHint", dcdSwappedHint),
    ("dcdBestUnit", dcdBestUnit),
    ("dcdBestUnitHint", dcdBestUnitHint),
    ("dcdWorstUnit", dcdWorstUnit),
    ("dcdWorstUnitHint", dcdWorstUnitHint),
    ("dcdBestSettings", dcdBestSettings),
    ("dcdBestSettingsHint", dcdBestSettingsHint),
    ("dcdMarginalSettings", dcdMarginalSettings),
    ("dcdMarginalSettingsHint", dcdMarginalSettingsHint),
    ("dcdSearchNote", dcdSearchNote),
    ("dcdLayout", dcdLayout),
    ("dcdZones", dcdZones),
    ("dcdGrid", dcdGrid),
    ("dcdZone", dcdZone),
    ("dcdZoneHint", dcdZoneHint),
    ("dcdCounts", dcdCounts),
    ("dcdCountsHint", dcdCountsHint),
    ("dcdAreas", dcdAreas),
    ("dcdAreasHint", dcdAreasHint),
    ("dcdX", dcdX),
    ("dcdY", dcdY),
    ("dcdColumns", dcdColumns),
    ("dcdRows", dcdRows),
    ("dcdCellsHint", dcdCellsHint),
    ("dcdXFrom", dcdXFrom),
    ("dcdXTo", dcdXTo),
    ("dcdYFrom", dcdYFrom),
    ("dcdYTo", dcdYTo),
    ("dcdExtentHint", dcdExtentHint),
    ("dcdExtentOrder", dcdExtentOrder),
    ("dcdSeed", dcdSeed),
    ("dcdSeedHint", dcdSeedHint),
    ("dcdSimulations", dcdSimulations),
    ("dcdSimulationsHint", dcdSimulationsHint),
    ("dcdWholeInvalid", dcdWholeInvalid),
    ("dcdNoPicture", dcdNoPicture),
    ("pcdColumn", pcdColumn),
    ("pcdColumnHint", pcdColumnHint),
    ("pcdSpec", pcdSpec),
    ("pcdLsl", pcdLsl),
    ("pcdUsl", pcdUsl),
    ("pcdTarget", pcdTarget),
    ("pcdTargetHint", pcdTargetHint),
    ("pcdNeedsLimit", pcdNeedsLimit),
    ("pcdTargetBoth", pcdTargetBoth),
    ("pcdTargetNeeded", pcdTargetNeeded),
    ("pcdTargetAbove", pcdTargetAbove),
    ("oedEntry", oedEntry),
    ("oedColumns", oedColumns),
    ("oedNumbers", oedNumbers),
    ("oedLabels", oedLabels),
    ("oedPlanned", oedPlanned),
    ("oedLossesHow", oedLossesHow),
    ("oedDowntimeOne", oedDowntimeOne),
    ("oedDowntimeSplit", oedDowntimeSplit),
    ("oedDowntime", oedDowntime),
    ("oedBreakdowns", oedBreakdowns),
    ("oedSetups", oedSetups),
    ("oedSmallStops", oedSmallStops),
    ("oedSmallStopsHint", oedSmallStopsHint),
    ("oedCycle", oedCycle),
    ("oedCycleValue", oedCycleValue),
    ("oedCycleHint", oedCycleHint),
    ("oedTotal", oedTotal),
    ("oedGood", oedGood),
    ("oedStartup", oedStartup),
    ("oedTimeUnit", oedTimeUnit),
    ("oedCycleUnit", oedCycleUnit),
    ("oedMinutes", oedMinutes),
    ("oedHours", oedHours),
    ("oedSeconds", oedSeconds),
    ("oedNeedsCycle", oedNeedsCycle),
    ("oedGoodOver", oedGoodOver),
    ("oedDowntimeOver", oedDowntimeOver),
    ("oedNotNegative", oedNotNegative),
    ("oedPositive", oedPositive),
    ("ecdData", ecdData),
    ("ecdTwoColumns", ecdTwoColumns),
    ("ecdStacked", ecdStacked),
    ("ecdFirst", ecdFirst),
    ("ecdSecond", ecdSecond),
    ("ecdTwoHint", ecdTwoHint),
    ("ecdSame", ecdSame),
    ("ecdSamples", ecdSamples),
    ("ecdGroups", ecdGroups),
    ("ecdGroupsHint", ecdGroupsHint),
    ("bcdBetter", bcdBetter),
    ("bcdCurrent", bcdCurrent),
    ("bcdHint", bcdHint),
    ("bcdDirection", bcdDirection),
    ("bcdHigher", bcdHigher),
    ("bcdLower", bcdLower),
    ("pcdColumns", pcdColumns),
    ("pcdColumnsHint", pcdColumnsHint),
    ("psdColumns", psdColumns),
    ("psdColumnsHint", psdColumnsHint),
    ("pcdStatus", pcdStatus),
    ("pcdStatusHint", pcdStatusHint),
    ("pcdStatusAmong", pcdStatusAmong),
    ("pcdGood", pcdGood),
    ("pcdGoodHint", pcdGoodHint),
    ("pcdGoodMissing", pcdGoodMissing),
    // P9: trend analysis and decomposition.
    ("tsdColumn", tsdColumn),
    ("tsdColumnHint", tsdColumnHint),
    ("tsdModel", tsdModel),
    ("tsdLinear", tsdLinear),
    ("tsdQuadratic", tsdQuadratic),
    ("tsdExponential", tsdExponential),
    ("tsdScurve", tsdScurve),
    ("tsdLinearHint", tsdLinearHint),
    ("tsdQuadraticHint", tsdQuadraticHint),
    ("tsdExponentialHint", tsdExponentialHint),
    ("tsdScurveHint", tsdScurveHint),
    ("tsdForecasts", tsdForecasts),
    ("tsdForecastsBad", tsdForecastsBad),
    ("tsdOrigin", tsdOrigin),
    ("tsdOriginHint", tsdOriginHint),
    ("tsdOriginBad", tsdOriginBad),
    ("dcdColumnHint", dcdColumnHint),
    ("dcdLength", dcdLength),
    ("dcdLengthHint", dcdLengthHint),
    ("dcdLengthBad", dcdLengthBad),
    ("dcdModel", dcdModel),
    ("dcdMultiplicative", dcdMultiplicative),
    ("dcdAdditive", dcdAdditive),
    ("dcdComponents", dcdComponents),
    ("dcdTrendSeasonal", dcdTrendSeasonal),
    ("dcdSeasonalOnly", dcdSeasonalOnly),
    ("dcdFirst", dcdFirst),
    ("dcdFirstHint", dcdFirstHint),
    ("dcdFirstBad", dcdFirstBad),
    ("dcdFirstBeyond", dcdFirstBeyond),
    // P9: cluster observations and cluster variables.
    ("cldColumns", cldColumns),
    ("cldColumnsHint", cldColumnsHint),
    ("cldColumnsHintVariables", cldColumnsHintVariables),
    ("cldTooMany", cldTooMany),
    ("cldLabels", cldLabels),
    ("cldLabelsHint", cldLabelsHint),
    ("cldStandardize", cldStandardize),
    ("cldDistance", cldDistance),
    ("cldEuclidean", cldEuclidean),
    ("cldSquaredEuclidean", cldSquaredEuclidean),
    ("cldManhattan", cldManhattan),
    ("cldPearson", cldPearson),
    ("cldSquaredPearson", cldSquaredPearson),
    ("cldCorrelation", cldCorrelation),
    ("cldAbsolute", cldAbsolute),
    ("cldLinkage", cldLinkage),
    ("cldSingle", cldSingle),
    ("cldComplete", cldComplete),
    ("cldAverage", cldAverage),
    ("cldCentroid", cldCentroid),
    ("cldMedian", cldMedian),
    ("cldMcquitty", cldMcquitty),
    ("cldWard", cldWard),
    ("cldPartition", cldPartition),
    ("cldByClusters", cldByClusters),
    ("cldBySimilarity", cldBySimilarity),
    ("cldClusters", cldClusters),
    ("cldClustersInvalid", cldClustersInvalid),
    ("cldSimilarity", cldSimilarity),
    ("cldSimilarityHint", cldSimilarityHint),
    ("cgdColumn", cgdColumn),
    ("cgdColumnHint", cgdColumnHint),
    ("cgdX", cgdX),
    ("cgdY", cgdY),
    ("cgdXHint", cgdXHint),
    ("cgdLags", cgdLags),
    ("cgdLagsHint", cgdLagsHint),
    ("cgdCrossLagsHint", cgdCrossLagsHint),
    ("cgdDifference", cgdDifference),
    ("cgdDifferenceHint", cgdDifferenceHint),
    ("cgdWholeOne", cgdWholeOne),
    ("cgdWholeZero", cgdWholeZero),
    ("cgdSame", cgdSame),
    // P11: MANOVA.
    ("mvResponses", mvResponses),
    ("mvResponsesHint", mvResponsesHint),
    ("mvTwoResponses", mvTwoResponses),
    ("mvMeans", mvMeans),
    ("mvAnovas", mvAnovas),
    ("mvMatrices", mvMatrices),
    // P11: correspondence analysis.
    ("caData", caData),
    ("caRaw", caRaw),
    ("caTable", caTable),
    ("caMultiple", caMultiple),
    ("caRows", caRows),
    ("caRowsHint", caRowsHint),
    ("caColumns", caColumns),
    ("caColumnsHint", caColumnsHint),
    ("caFrequencies", caFrequencies),
    ("caFrequenciesHint", caFrequenciesHint),
    ("caNames", caNames),
    ("caNamesHint", caNamesHint),
    ("caCounts", caCounts),
    ("caCountsHint", caCountsHint),
    ("caVariables", caVariables),
    ("caVariablesHint", caVariablesHint),
    ("caExtraVariables", caExtraVariables),
    ("caExtraVariablesHint", caExtraVariablesHint),
    ("caExtraRows", caExtraRows),
    ("caExtraColumns", caExtraColumns),
    ("caExtraHint", caExtraHint),
    ("caUnknown", caUnknown),
    ("caTooMany", caTooMany),
    ("caComponents", caComponents),
    ("caComponentsHint", caComponentsHint),
    ("caComponentsRange", caComponentsRange),
    ("caMap", caMap),
    ("caSymmetric", caSymmetric),
    ("caRowMap", caRowMap),
    ("caColumnMap", caColumnMap),
    ("caTables", caTables),
    // P12: the decision tree.
    ("dtNoColumns", dtNoColumns),
    ("dtResponse", dtResponse),
    ("dtResponseHint", dtResponseHint),
    ("dtClasses", dtClasses),
    ("dtClassesCount", dtClassesCount),
    ("dtTooManyPredictors", dtTooManyPredictors),
    ("dtCategoricalHint", dtCategoricalHint),
    ("dtPrior", dtPrior),
    ("dtPriors", dtPriors),
    ("dtPriorsCount", dtPriorsCount),
    ("dtValidation", dtValidation),
    ("dtFoldsChoice", dtFoldsChoice),
    ("dtHeldChoice", dtHeldChoice),
    ("dtNoneChoice", dtNoneChoice),
    ("dtFolds", dtFolds),
    ("dtFoldsHint", dtFoldsHint),
    ("dtFoldsHeld", dtFoldsHeld),
    ("dtFoldsHeldHint", dtFoldsHeldHint),
    ("dtFoldsInvalid", dtFoldsInvalid),
    ("dtShare", dtShare),
    ("dtShareInvalid", dtShareInvalid),
    ("dtGroups", dtGroups),
    ("dtGroupsHint", dtGroupsHint),
    ("dtSeedHint", dtSeedHint),
    ("dtSize", dtSize),
    ("dtOneSe", dtOneSe),
    ("dtSmallest", dtSmallest),
    ("dtLeavesChoice", dtLeavesChoice),
    ("dtLeaves", dtLeaves),
    ("dtLeavesInvalid", dtLeavesInvalid),
    ("dtDepth", dtDepth),
    ("dtDepthHint", dtDepthHint),
    ("dtDepthInvalid", dtDepthInvalid),
    ("dtSplit", dtSplit),
    ("dtSplitInvalid", dtSplitInvalid),
    ("dtLeaf", dtLeaf),
    ("dtLeafHint", dtLeafHint),
    ("dtLeafInvalid", dtLeafInvalid),
    // P11: discriminant analysis.
    // P12: model comparison.
    ("cmpNoColumns", cmpNoColumns),
    ("cmpCategoricalHint", cmpCategoricalHint),
    ("cmpCandidates", cmpCandidates),
    ("cmpCandidatesHint", cmpCandidatesHint),
    ("cmpNoCandidates", cmpNoCandidates),
    ("cmpLinear", cmpLinear),
    ("cmpInteractions", cmpInteractions),
    ("cmpQuadratic", cmpQuadratic),
    ("cmpTree", cmpTree),
    ("cmpForest", cmpForest),
    ("cmpBoosting", cmpBoosting),
    ("cmpMeasure", cmpMeasure),
    ("cmpMeasureLoss", cmpMeasureLoss),
    ("cmpMeasureWrong", cmpMeasureWrong),
    ("cmpFoldsHint", cmpFoldsHint),
    ("cmpFoldsInvalid", cmpFoldsInvalid),
    ("cmpAlpha", cmpAlpha),
    ("cmpAlphaHint", cmpAlphaHint),
    ("cmpAlphaInvalid", cmpAlphaInvalid),
    ("cmpSeedHint", cmpSeedHint),
    ("cmpSeedInvalid", cmpSeedInvalid),
    // P12: gradient boosting.
    ("boostNoColumns", boostNoColumns),
    ("boostResponse", boostResponse),
    ("boostResponseHint", boostResponseHint),
    ("boostClasses", boostClasses),
    ("boostClassesCount", boostClassesCount),
    ("boostEvent", boostEvent),
    ("boostEventHint", boostEventHint),
    ("boostTooManyPredictors", boostTooManyPredictors),
    ("boostCategoricalHint", boostCategoricalHint),
    ("boostPrior", boostPrior),
    ("boostPriorData", boostPriorData),
    ("boostPriorEqual", boostPriorEqual),
    ("boostValidation", boostValidation),
    ("boostAuto", boostAuto),
    ("boostFoldsChoice", boostFoldsChoice),
    ("boostHeldChoice", boostHeldChoice),
    ("boostNoneChoice", boostNoneChoice),
    ("boostFolds", boostFolds),
    ("boostFoldsInvalid", boostFoldsInvalid),
    ("boostFoldsChoose", boostFoldsChoose),
    ("boostShare", boostShare),
    ("boostShareInvalid", boostShareInvalid),
    ("boostGroups", boostGroups),
    ("boostGroupsHint", boostGroupsHint),
    ("boostTrees", boostTrees),
    ("boostTreesHint", boostTreesHint),
    ("boostTreesInvalid", boostTreesInvalid),
    ("boostChoose", boostChoose),
    ("boostChooseNone", boostChooseNone),
    ("boostRate", boostRate),
    ("boostRateHint", boostRateHint),
    ("boostRateInvalid", boostRateInvalid),
    ("boostLimit", boostLimit),
    ("boostDepth", boostDepth),
    ("boostLeaves", boostLeaves),
    ("boostSize", boostSize),
    ("boostSizeHint", boostSizeHint),
    ("boostSizeInvalid", boostSizeInvalid),
    ("boostSizeWrong", boostSizeWrong),
    ("boostLeaf", boostLeaf),
    ("boostLeafInvalid", boostLeafInvalid),
    ("boostSample", boostSample),
    ("boostSampleHint", boostSampleHint),
    ("boostSampleInvalid", boostSampleInvalid),
    ("boostTries", boostTries),
    ("boostTriesHint", boostTriesHint),
    ("boostTriesInvalid", boostTriesInvalid),
    ("boostTriesMany", boostTriesMany),
    ("boostSeedHint", boostSeedHint),
    ("daGroups", daGroups),
    ("daGroupsHint", daGroupsHint),
    ("daPredictors", daPredictors),
    ("daPredictorsHint", daPredictorsHint),
    ("daTooMany", daTooMany),
    ("daMethod", daMethod),
    ("daLinear", daLinear),
    ("daQuadratic", daQuadratic),
    ("daPrior", daPrior),
    ("daEqual", daEqual),
    ("daProportional", daProportional),
    ("daGiven", daGiven),
    ("daPriors", daPriors),
    ("daPriorsHint", daPriorsHint),
    ("daPriorsCount", daPriorsCount),
    ("daPriorsPositive", daPriorsPositive),
    ("daCross", daCross),
    ("daEvery", daEvery),
    ("daSummary", daSummary),
    // P12: the random forest.
    ("rfNoColumns", rfNoColumns),
    ("rfResponse", rfResponse),
    ("rfResponseHint", rfResponseHint),
    ("rfClasses", rfClasses),
    ("rfClassesCount", rfClassesCount),
    ("rfEvent", rfEvent),
    ("rfEventHint", rfEventHint),
    ("rfEventInvalid", rfEventInvalid),
    ("rfTooManyPredictors", rfTooManyPredictors),
    ("rfCategoricalHint", rfCategoricalHint),
    ("rfPrior", rfPrior),
    ("rfPriorData", rfPriorData),
    ("rfPriorEqual", rfPriorEqual),
    ("rfTrees", rfTrees),
    ("rfTreesHint", rfTreesHint),
    ("rfTreesInvalid", rfTreesInvalid),
    ("rfTries", rfTries),
    ("rfTriesHint", rfTriesHint),
    ("rfTriesHintNone", rfTriesHintNone),
    ("rfTriesInvalid", rfTriesInvalid),
    ("rfLeaf", rfLeaf),
    ("rfLeafHint", rfLeafHint),
    ("rfLeafInvalid", rfLeafInvalid),
    ("rfValidation", rfValidation),
    ("rfOobChoice", rfOobChoice),
    ("rfFoldsChoice", rfFoldsChoice),
    ("rfHeldChoice", rfHeldChoice),
    ("rfFolds", rfFolds),
    ("rfFoldsInvalid", rfFoldsInvalid),
    ("rfShare", rfShare),
    ("rfShareInvalid", rfShareInvalid),
    ("rfGroups", rfGroups),
    ("rfGroupsHint", rfGroupsHint),
    ("rfSeedHint", rfSeedHint),
    ("rfSeedInvalid", rfSeedInvalid),
    // P11: factor analysis.
    ("faColumnsHint", faColumnsHint),
    ("faThreeColumns", faThreeColumns),
    ("faSource", faSource),
    ("faData", faData),
    ("faTyped", faTyped),
    ("faN", faN),
    ("faNHint", faNHint),
    ("faNInvalid", faNInvalid),
    ("faMethod", faMethod),
    ("faPrincipal", faPrincipal),
    ("faMl", faMl),
    ("faFactors", faFactors),
    ("faFactorsHint", faFactorsHint),
    ("faFactorsInvalid", faFactorsInvalid),
    ("faFactorsMl", faFactorsMl),
    ("faRotation", faRotation),
    ("faNone", faNone),
    ("faVarimax", faVarimax),
    ("faQuartimax", faQuartimax),
    ("faEquimax", faEquimax),
    ("faOrthomax", faOrthomax),
    ("faGamma", faGamma),
    ("faGammaInvalid", faGammaInvalid),
    ("faNormalize", faNormalize),
    ("faSort", faSort),
    ("faResiduals", faResiduals),
    // P9: principal components and item analysis.
    ("pcaColumns", pcaColumns),
    ("pcaColumnsHint", pcaColumnsHint),
    ("pcaTwoColumns", pcaTwoColumns),
    ("pcaMatrix", pcaMatrix),
    ("pcaCorrelation", pcaCorrelation),
    ("pcaCovariance", pcaCovariance),
    ("pcaComponents", pcaComponents),
    ("pcaComponentsHint", pcaComponentsHint),
    ("pcaComponentsInvalid", pcaComponentsInvalid),
    ("pcaScores", pcaScores),
    ("itemColumns", itemColumns),
    ("itemColumnsHint", itemColumnsHint),
    ("itemTwoColumns", itemTwoColumns),
    ("itemStandardize", itemStandardize),
    // Moving average, single and double exponential smoothing (P9).
    ("smdSeries", smdSeries),
    ("smdSeriesHint", smdSeriesHint),
    ("smdLength", smdLength),
    ("smdLengthHint", smdLengthHint),
    ("smdCentered", smdCentered),
    ("smdWeights", smdWeights),
    ("smdOptimal", smdOptimal),
    ("smdGiven", smdGiven),
    ("smdAlpha", smdAlpha),
    ("smdGamma", smdGamma),
    ("smdForecasts", smdForecasts),
    ("smdForecastsHint", smdForecastsHint),
    ("smdOrigin", smdOrigin),
    ("smdOriginHint", smdOriginHint),
    ("smdWhole", smdWhole),
    ("smdForecastsRange", smdForecastsRange),
    ("smdWeightRange", smdWeightRange),
    // P11: distribution identification, Johnson and automated capability.
    ("fitNormal", fitNormal),
    ("fitLognormal3", fitLognormal3),
    ("fitExponential2", fitExponential2),
    ("fitWeibull3", fitWeibull3),
    ("fitGamma3", fitGamma3),
    ("fitLogistic", fitLogistic),
    ("fitLoglogistic", fitLoglogistic),
    ("fitLoglogistic3", fitLoglogistic3),
    ("fitBoxCox", fitBoxCox),
    ("fitJohnson", fitJohnson),
    ("fitColumns", fitColumns),
    ("fitColumnsHint", fitColumnsHint),
    ("fitFamilies", fitFamilies),
    ("fitFamiliesMissing", fitFamiliesMissing),
    ("fitAll", fitAll),
    ("fitNone", fitNone),
    ("fitPercents", fitPercents),
    ("fitPercentsHint", fitPercentsHint),
    ("fitPercentsInvalid", fitPercentsInvalid),
    ("fitLevelHint", fitLevelHint),
    ("fitLambda", fitLambda),
    ("fitCriterion", fitCriterion),
    ("fitCriterionHint", fitCriterionHint),
    ("fitCriterionInvalid", fitCriterionInvalid),
    ("fitStore", fitStore),
    ("fitAlpha", fitAlpha),
    ("fitAlphaHint", fitAlphaHint),
    ("fitAlphaInvalid", fitAlphaInvalid),
    ("fitSizeHint", fitSizeHint),
    // P9: Winters' method.
    ("windColumn", windColumn),
    ("windColumnHint", windColumnHint),
    ("windLength", windLength),
    ("windLengthHint", windLengthHint),
    ("windLengthInvalid", windLengthInvalid),
    ("windModel", windModel),
    ("windMultiplicative", windMultiplicative),
    ("windAdditive", windAdditive),
    ("windWeights", windWeights),
    ("windLevel", windLevel),
    ("windTrend", windTrend),
    ("windSeasonal", windSeasonal),
    ("windWeightHint", windWeightHint),
    ("windWeightInvalid", windWeightInvalid),
    ("windOptimize", windOptimize),
    ("windOptimizeHint", windOptimizeHint),
    ("windForecasts", windForecasts),
    ("windForecastsHint", windForecastsHint),
    ("windForecastsInvalid", windForecastsInvalid),
    ("windOrigin", windOrigin),
    ("windOriginHint", windOriginHint),
    ("windOriginInvalid", windOriginInvalid),
    ("windLevelInvalid", windLevelInvalid),
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    ("arimaModel", arimaModel),
    ("arimaAr", arimaAr),
    ("arimaDifference", arimaDifference),
    ("arimaMa", arimaMa),
    ("arimaModelHint", arimaModelHint),
    ("arimaSeason", arimaSeason),
    ("arimaSeasonHint", arimaSeasonHint),
    ("arimaPeriod", arimaPeriod),
    ("arimaPeriodHint", arimaPeriodHint),
    ("arimaPeriodInvalid", arimaPeriodInvalid),
    ("arimaPeriodNeeded", arimaPeriodNeeded),
    ("arimaSeasonalAr", arimaSeasonalAr),
    ("arimaSeasonalDifference", arimaSeasonalDifference),
    ("arimaSeasonalMa", arimaSeasonalMa),
    ("arimaConstant", arimaConstant),
    ("arimaConstantHint", arimaConstantHint),
    ("arimaMethod", arimaMethod),
    ("arimaLikelihood", arimaLikelihood),
    ("arimaLeastSquares", arimaLeastSquares),
    ("arimaStart", arimaStart),
    ("arimaStartHint", arimaStartHint),
    ("arimaStartCount", arimaStartCount),
    ("arimaForecastsHint", arimaForecastsHint),
    ("arimaForecastsInvalid", arimaForecastsInvalid),
    ("arimaResiduals", arimaResiduals),
    ("arimaMostAr", arimaMostAr),
    ("arimaMostMa", arimaMostMa),
    ("arimaMostSeasonalAr", arimaMostSeasonalAr),
    ("arimaMostSeasonalMa", arimaMostSeasonalMa),
    ("arimaMostTerms", arimaMostTerms),
    ("arimaDifferences", arimaDifferences),
    ("arimaDifferencesHint", arimaDifferencesHint),
    ("arimaLimits", arimaLimits),
    ("arimaLimitsHint", arimaLimitsHint),
    ("arimaConstants", arimaConstants),
    ("arimaConstantWith", arimaConstantWith),
    ("arimaConstantWithout", arimaConstantWithout),
    ("arimaConstantBoth", arimaConstantBoth),
    ("arimaCriterion", arimaCriterion),
    ("arimaAicc", arimaAicc),
    ("arimaAic", arimaAic),
    ("arimaBic", arimaBic),
    ("dfuTerms", dfuTerms),
    ("dfuNone", dfuNone),
    ("dfuConstant", dfuConstant),
    ("dfuTrend", dfuTrend),
    ("dfuQuadratic", dfuQuadratic),
    ("dfuChoice", dfuChoice),
    ("dfuAic", dfuAic),
    ("dfuBic", dfuBic),
    ("dfuT", dfuT),
    ("dfuGiven", dfuGiven),
    ("dfuMost", dfuMost),
    ("dfuMostHint", dfuMostHint),
    ("dfuLags", dfuLags),
    ("dfuLagsInvalid", dfuLagsInvalid),
    ("dfuLagsNeeded", dfuLagsNeeded),
    ("dfuDifference", dfuDifference),
    ("dfuDifferenceHint", dfuDifferenceHint),
    ("dfuAlpha", dfuAlpha),
    ("dfuAlphaHint", dfuAlphaHint),
    ("dfuAlphaInvalid", dfuAlphaInvalid),
    // P11: Cox regression.
    ("coxTime", coxTime),
    ("coxTimeHint", coxTimeHint),
    ("coxStatus", coxStatus),
    ("coxStatusHint", coxStatusHint),
    ("coxCensored", coxCensored),
    ("coxCensoredHint", coxCensoredHint),
    ("coxCensoredAsk", coxCensoredAsk),
    ("coxCensoredTooMany", coxCensoredTooMany),
    ("coxStart", coxStart),
    ("coxStartHint", coxStartHint),
    ("coxContinuousHint", coxContinuousHint),
    ("coxStrata", coxStrata),
    ("coxStrataHint", coxStrataHint),
    ("coxStrataMany", coxStrataMany),
    ("coxCluster", coxCluster),
    ("coxClusterHint", coxClusterHint),
    ("coxTies", coxTies),
    ("coxTiesEfron", coxTiesEfron),
    ("coxTiesBreslow", coxTiesBreslow),
    ("coxTiesExact", coxTiesExact),
    ("coxTiesHint", coxTiesHint),
    ("coxTransform", coxTransform),
    ("coxTransformKm", coxTransformKm),
    ("coxTransformIdentity", coxTransformIdentity),
    ("coxTransformLog", coxTransformLog),
    ("coxTransformRank", coxTransformRank),
    ("coxTransformHint", coxTransformHint),
    ("coxTimes", coxTimes),
    ("coxTimesHint", coxTimesHint),
    ("coxTimesInvalid", coxTimesInvalid),
    ("coxResiduals", coxResiduals),
    ("coxPredict", coxPredict),
    // P11: Repairable systems.
    ("repairTime", repairTime),
    ("repairTimeHint", repairTimeHint),
    ("repairStatus", repairStatus),
    ("repairStatusHint", repairStatusHint),
    ("repairEnded", repairEnded),
    ("repairEndedAsk", repairEndedAsk),
    ("repairEndedTooMany", repairEndedTooMany),
    ("repairSystem", repairSystem),
    ("repairSystemHint", repairSystemHint),
    ("repairGroup", repairGroup),
    ("repairGroupHint", repairGroupHint),
    ("repairGroupsMany", repairGroupsMany),
    ("repairCost", repairCost),
    ("repairCostHint", repairCostHint),
    ("repairModel", repairModel),
    ("repairModelPower", repairModelPower),
    ("repairModelPoisson", repairModelPoisson),
    ("repairMethod", repairMethod),
    ("repairMethodMl", repairMethodMl),
    ("repairMethodConditional", repairMethodConditional),
    ("repairMethodLs", repairMethodLs),
    ("repairMethodHint", repairMethodHint),
    ("repairAt", repairAt),
    ("repairAtHint", repairAtHint),
    ("repairAtInvalid", repairAtInvalid),
    ("repairAhead", repairAhead),
    ("repairAheadHint", repairAheadHint),
    ("repairAheadInvalid", repairAheadInvalid),
    // P11: the distribution analysis of life data.
    ("lddQuestion", lddQuestion),
    ("lddFit", lddFit),
    ("lddCompare", lddCompare),
    ("lddSurvival", lddSurvival),
    ("lddModes", lddModes),
    ("lddTime", lddTime),
    ("lddTimeHint", lddTimeHint),
    ("lddFollowed", lddFollowed),
    ("lddExact", lddExact),
    ("lddLooks", lddLooks),
    ("lddSeen", lddSeen),
    ("lddSeenHint", lddSeenHint),
    ("lddEnd", lddEnd),
    ("lddEndHint", lddEndHint),
    ("lddStatus", lddStatus),
    ("lddStatusHint", lddStatusHint),
    ("lddWord", lddWord),
    ("lddWordTell", lddWordTell),
    ("lddWordTold", lddWordTold),
    ("lddWordNone", lddWordNone),
    ("lddWordUnsure", lddWordUnsure),
    ("lddStopTime", lddStopTime),
    ("lddStopTimeHint", lddStopTimeHint),
    ("lddStopFailures", lddStopFailures),
    ("lddStopFailuresHint", lddStopFailuresHint),
    ("lddStopFailuresInvalid", lddStopFailuresInvalid),
    ("lddFrequencies", lddFrequencies),
    ("lddFrequenciesHint", lddFrequenciesHint),
    ("lddGroup", lddGroup),
    ("lddGroupHint", lddGroupHint),
    ("lddMode", lddMode),
    ("lddModeHint", lddModeHint),
    ("lddDistribution", lddDistribution),
    ("lddDistributionHint", lddDistributionHint),
    ("lddDistributions", lddDistributions),
    ("lddDistributionsNone", lddDistributionsNone),
    ("lddAssumed", lddAssumed),
    ("lddAssumedHint", lddAssumedHint),
    ("lddAssumedScale", lddAssumedScale),
    ("lddAssumedInvalid", lddAssumedInvalid),
    ("lddMethod", lddMethod),
    ("lddMl", lddMl),
    ("lddLs", lddLs),
    ("lddPositions", lddPositions),
    ("lddMedianRank", lddMedianRank),
    ("lddHerdJohnson", lddHerdJohnson),
    ("lddModifiedKm", lddModifiedKm),
    ("lddKm", lddKm),
    ("lddEstimate", lddEstimate),
    ("lddEstimateKm", lddEstimateKm),
    ("lddEstimateLife", lddEstimateLife),
    ("lddCuts", lddCuts),
    ("lddCutsHint", lddCutsHint),
    ("lddCutsInvalid", lddCutsInvalid),
    ("lddTimes", lddTimes),
    ("lddTimesHint", lddTimesHint),
    ("lddPercents", lddPercents),
    ("lddPercentsInvalid", lddPercentsInvalid),
    ("lddLevelInvalid", lddLevelInvalid),
    ("lddSame", lddSame),
    ("lddNote", lddNote),
    // P11: accelerated life testing, regression with life data and probit analysis.
    ("lstTimesField", lstTimesField),
    ("lstTimesHint", lstTimesHint),
    ("lstTimesHintLooks", lstTimesHintLooks),
    ("lstStatusField", lstStatusField),
    ("lstStatusHint", lstStatusHint),
    ("lstFailedField", lstFailedField),
    ("lstFailedHint", lstFailedHint),
    ("lstFailedMissing", lstFailedMissing),
    ("lstFailedUnknown", lstFailedUnknown),
    ("lstEndsField", lstEndsField),
    ("lstEndsHint", lstEndsHint),
    ("lstFrequencyField", lstFrequencyField),
    ("lstFrequencyHint", lstFrequencyHint),
    ("lstFamilyField", lstFamilyField),
    ("lstFamilyWeibull", lstFamilyWeibull),
    ("lstFamilyLognormal", lstFamilyLognormal),
    ("lstFamilyExponential", lstFamilyExponential),
    ("lstFamilyLoglogistic", lstFamilyLoglogistic),
    ("lstFamilyNormal", lstFamilyNormal),
    ("lstFamilyLogistic", lstFamilyLogistic),
    ("lstFamilySmallest", lstFamilySmallest),
    ("lstFamilyLargest", lstFamilyLargest),
    ("lstGivenShape", lstGivenShape),
    ("lstGivenScale", lstGivenScale),
    ("lstGivenHint", lstGivenHint),
    ("lstGivenInvalid", lstGivenInvalid),
    ("lstPercentsField", lstPercentsField),
    ("lstPercentsHint", lstPercentsHint),
    ("lstPercentsInvalid", lstPercentsInvalid),
    ("lstTimesAskedField", lstTimesAskedField),
    ("lstTimesAskedHint", lstTimesAskedHint),
    ("lstTimesAskedInvalid", lstTimesAskedInvalid),
    ("lstResidualsField", lstResidualsField),
    ("altStressField", altStressField),
    ("altStressHint", altStressHint),
    ("altRelationField", altRelationField),
    ("altRelArrhenius", altRelArrhenius),
    ("altRelInverse", altRelInverse),
    ("altRelPower", altRelPower),
    ("altRelLinear", altRelLinear),
    ("altDesignField", altDesignField),
    ("altDesignHint", altDesignHint),
    ("altDesignInvalid", altDesignInvalid),
    ("altSecondField", altSecondField),
    ("altSecondHint", altSecondHint),
    ("altRelation2Field", altRelation2Field),
    ("altDesign2Field", altDesign2Field),
    ("altDesign2Hint", altDesign2Hint),
    ("altDesignPairs", altDesignPairs),
    ("altInteractionField", altInteractionField),
    ("lrPredictField", lrPredictField),
    ("prbResponseField", prbResponseField),
    ("prbResponseHint", prbResponseHint),
    ("prbTrialsField", prbTrialsField),
    ("prbTrialsHint", prbTrialsHint),
    ("prbEventField", prbEventField),
    ("prbEventHint", prbEventHint),
    ("prbStressField", prbStressField),
    ("prbStressHint", prbStressHint),
    ("prbGroupField", prbGroupField),
    ("prbGroupHint", prbGroupHint),
    ("prbTooManyGroups", prbTooManyGroups),
    ("prbFamilyNormal", prbFamilyNormal),
    ("prbFamilyLognormal", prbFamilyLognormal),
    ("prbFamilyWeibull", prbFamilyWeibull),
    ("prbNaturalField", prbNaturalField),
    ("prbNaturalNone", prbNaturalNone),
    ("prbNaturalKnown", prbNaturalKnown),
    ("prbNaturalEstimate", prbNaturalEstimate),
    ("prbNaturalShare", prbNaturalShare),
    ("prbNaturalInvalid", prbNaturalInvalid),
    ("prbPercentsField", prbPercentsField),
    ("prbPercentsHint", prbPercentsHint),
    ("prbStressesField", prbStressesField),
    ("prbStressesHint", prbStressesHint),
    ("prbStressesInvalid", prbStressesInvalid),
    // P11: test plans.
    ("rpKind", rpKind),
    ("rpDemonstration", rpDemonstration),
    ("rpEstimation", rpEstimation),
    ("rpAccelerated", rpAccelerated),
    ("rpFamily", rpFamily),
    ("rpWeibull", rpWeibull),
    ("rpExponential", rpExponential),
    ("rpLognormal", rpLognormal),
    ("rpLoglogistic", rpLoglogistic),
    ("rpNormal", rpNormal),
    ("rpLogistic", rpLogistic),
    ("rpSmallest", rpSmallest),
    ("rpLargest", rpLargest),
    ("rpShape", rpShape),
    ("rpShapeHint", rpShapeHint),
    ("rpSigma", rpSigma),
    ("rpSigmaHint", rpSigmaHint),
    ("rpGoal", rpGoal),
    ("rpGoalReliability", rpGoalReliability),
    ("rpGoalPercentile", rpGoalPercentile),
    ("rpGoalMean", rpGoalMean),
    ("rpGoalScale", rpGoalScale),
    ("rpReliability", rpReliability),
    ("rpPercent", rpPercent),
    ("rpValueTime", rpValueTime),
    ("rpValueLife", rpValueLife),
    ("rpFailures", rpFailures),
    ("rpFailuresHint", rpFailuresHint),
    ("rpFailuresInvalid", rpFailuresInvalid),
    ("rpEither", rpEither),
    ("rpTimes", rpTimes),
    ("rpTimeInvalid", rpTimeInvalid),
    ("rpTarget", rpTarget),
    ("rpTargetReliability", rpTargetReliability),
    ("rpAtTime", rpAtTime),
    ("rpPercentInvalid", rpPercentInvalid),
    ("rpPlanning", rpPlanning),
    ("rpPlanningHint", rpPlanningHint),
    ("rpByParameters", rpByParameters),
    ("rpByPercentiles", rpByPercentiles),
    ("rpByPercentile", rpByPercentile),
    ("rpScale", rpScale),
    ("rpPoint1", rpPoint1),
    ("rpPoint2", rpPoint2),
    ("rpPoint", rpPoint),
    ("rpPointPercent", rpPointPercent),
    ("rpPointTime", rpPointTime),
    ("rpPointStress", rpPointStress),
    ("rpKnown", rpKnown),
    ("rpEnd", rpEnd),
    ("rpEndNone", rpEndNone),
    ("rpEndTime", rpEndTime),
    ("rpEndPercent", rpEndPercent),
    ("rpEndInspections", rpEndInspections),
    ("rpStopTime", rpStopTime),
    ("rpStopTimesHint", rpStopTimesHint),
    ("rpStopPercent", rpStopPercent),
    ("rpStopInspections", rpStopInspections),
    ("rpEitherPrecision", rpEitherPrecision),
    ("rpPrecisions", rpPrecisions),
    ("rpPrecisionsHint", rpPrecisionsHint),
    ("rpPrecisionInvalid", rpPrecisionInvalid),
    ("rpBound", rpBound),
    ("rpBoundLower", rpBoundLower),
    ("rpBoundUpper", rpBoundUpper),
    ("rpSides", rpSides),
    ("rpOneSided", rpOneSided),
    ("rpTwoSided", rpTwoSided),
    ("rpRelation", rpRelation),
    ("rpArrhenius", rpArrhenius),
    ("rpInverse", rpInverse),
    ("rpLog", rpLog),
    ("rpLinear", rpLinear),
    ("rpDesign", rpDesign),
    ("rpStresses", rpStresses),
    ("rpStressesHint", rpStressesHint),
    ("rpStressesInvalid", rpStressesInvalid),
    ("rpByTwo", rpByTwo),
    ("rpByEnergy", rpByEnergy),
    ("rpEnergy", rpEnergy),
    ("rpEnergyHint", rpEnergyHint),
    ("rpSlope", rpSlope),
    ("rpAllocation", rpAllocation),
    ("rpOptimal", rpOptimal),
    ("rpEqual", rpEqual),
    ("rpGiven", rpGiven),
    ("rpWeights", rpWeights),
    ("rpWeightsHint", rpWeightsHint),
    ("rpWeightsInvalid", rpWeightsInvalid),
    ("rpLevelInvalid", rpLevelInvalid),
    ("rpOrder", rpOrder),
    // P11: warranty analysis.
    ("rwLayout", rwLayout),
    ("rwTriangle", rwTriangle),
    ("rwIntervals", rwIntervals),
    ("rwShipments", rwShipments),
    ("rwReturns", rwReturns),
    ("rwReturnsHint", rwReturnsHint),
    ("rwCells", rwCells),
    ("rwByAge", rwByAge),
    ("rwByCalendar", rwByCalendar),
    ("rwStart", rwStart),
    ("rwStartHint", rwStartHint),
    ("rwEnd", rwEnd),
    ("rwEndHint", rwEndHint),
    ("rwFrequency", rwFrequency),
    ("rwFamily", rwFamily),
    ("rwGiven", rwGiven),
    ("rwShapeGiven", rwShapeGiven),
    ("rwSigmaGiven", rwSigmaGiven),
    ("rwScaleWeibull", rwScaleWeibull),
    ("rwScaleMean", rwScaleMean),
    ("rwScaleMedian", rwScaleMedian),
    ("rwUnit", rwUnit),
    ("rwPeriod", rwPeriod),
    ("rwDay", rwDay),
    ("rwWeek", rwWeek),
    ("rwMonth", rwMonth),
    ("rwQuarter", rwQuarter),
    ("rwYear", rwYear),
    ("rwWarranty", rwWarranty),
    ("rwWarrantyHint", rwWarrantyHint),
    ("rwAges", rwAges),
    ("rwAgesHint", rwAgesHint),
    ("rwPeriods", rwPeriods),
    ("rwPeriodsInvalid", rwPeriodsInvalid),
    ("rwProduction", rwProduction),
    ("rwProductionHint", rwProductionHint),
    ("rwProductionInvalid", rwProductionInvalid),
    ("rwCost", rwCost),
    // P11: stability study.
    ("rsResponse", rsResponse),
    ("rsTime", rsTime),
    ("rsBatch", rsBatch),
    ("rsUnit", rsUnit),
    ("rsBatches", rsBatches),
    ("rsFixed", rsFixed),
    ("rsRandom", rsRandom),
    ("rsRandomNeeds", rsRandomNeeds),
    ("rsLower", rsLower),
    ("rsUpper", rsUpper),
    ("rsLimitsNeeded", rsLimitsNeeded),
    ("rsLimitInvalid", rsLimitInvalid),
    ("rsChange", rsChange),
    ("rsEither", rsEither),
    ("rsFalls", rsFalls),
    ("rsRises", rsRises),
    ("rsPercent", rsPercent),
    ("rsPercentHint", rsPercentHint),
    ("rsPercentInvalid", rsPercentInvalid),
    ("rsAlpha", rsAlpha),
    ("rsAlphaInvalid", rsAlphaInvalid),
    // P11: stability study worksheet.
    ("ssBatches", ssBatches),
    ("ssBatchesHint", ssBatchesHint),
    ("ssNames", ssNames),
    ("ssNamesHint", ssNamesHint),
    ("ssNamesCount", ssNamesCount),
    ("ssTimes", ssTimes),
    ("ssTimesHint", ssTimesHint),
    ("ssTests", ssTests),
    ("ssResponse", ssResponse),
    ("ssResponseDefault", ssResponseDefault),
    ("ssShuffle", ssShuffle),
    ("ssInvalid", ssInvalid),
    ("ssPreview", ssPreview),
    ("ssPreviewRow", ssPreviewRow),
    ("ssColumnRun", ssColumnRun),
    ("ssColumnBatch", ssColumnBatch),
    ("ssColumnTime", ssColumnTime),
    ("ssLog", ssLog),
    // P10: the Assistant.
    ("asstProgress", asstProgress),
    ("asstLast", asstLast),
    ("asstReady", asstReady),
    ("asstNext", asstNext),
    ("asstChoose", asstChoose),
    ("asstBack", asstBack),
    ("asstRun", asstRun),
    ("asstRunCard", asstRunCard),
    ("asstOpen", asstOpen),
    ("asstAnswers", asstAnswers),
    ("asstSuggests", asstSuggests),
    ("asstCard", asstCard),
    ("asstFix", asstFix),
    ("asstFixOne", asstFixOne),
    ("asstNoData", asstNoData),
    ("asstSame", asstSame),
    ("asstHowMany", asstHowMany),
    // P11: the expanded gage R&R.
    ("gxFactors", gxFactors),
    ("gxFactorsHint", gxFactorsHint),
    ("gxFixedHint", gxFixedHint),
    ("gxProcess", gxProcess),
    ("gxProcessHint", gxProcessHint),
    ("gxMain", gxMain),
    ("gxTermsHint", gxTermsHint),
    ("gxAlphaHint", gxAlphaHint),
    ("gxAlphaInvalid", gxAlphaInvalid),
    // P11: the mixed effects model.
    ("mmFixed", mmFixed),
    ("mmFixedHint", mmFixedHint),
    ("mmRandom", mmRandom),
    ("mmRandomHint", mmRandomHint),
    ("mmNoRandom", mmNoRandom),
    ("mmNested", mmNested),
    ("mmNestedHint", mmNestedHint),
    ("mmNestedCircle", mmNestedCircle),
    ("mmNestedFactor", mmNestedFactor),
    ("mmNestedWithin", mmNestedWithin),
    ("mmAddNested", mmAddNested),
    ("mmChosen", mmChosen),
    ("mmTerms", mmTerms),
    ("mmTermsHint", mmTermsHint),
    ("mmTermsNone", mmTermsNone),
    ("mmMethod", mmMethod),
    ("mmReml", mmReml),
    ("mmMl", mmMl),
    ("mmTest", mmTest),
    ("mmKenwardRoger", mmKenwardRoger),
    ("mmSatterthwaite", mmSatterthwaite),
    ("mmMeans", mmMeans),
    ("mmComparisons", mmComparisons),
    // P11: nonlinear regression.
    ("nldPredictors", nldPredictors),
    ("nldPredictorsHint", nldPredictorsHint),
    ("nldNoPredictor", nldNoPredictor),
    ("nldOnePredictor", nldOnePredictor),
    ("nldCurve", nldCurve),
    ("nldFormula", nldFormula),
    ("nldFormulaHint", nldFormulaHint),
    ("nldMore", nldMore),
    ("nldMoreHint", nldMoreHint),
    ("nldStart", nldStart),
    ("nldLeast", nldLeast),
    ("nldMost", nldMost),
    ("nldLock", nldLock),
    ("nldBad", nldBad),
    ("nldMethod", nldMethod),
    ("nldGauss", nldGauss),
    ("nldMarquardt", nldMarquardt),
    ("nldPredictRows", nldPredictRows),
    // P11: orthogonal regression.
    ("ordResponse", ordResponse),
    ("ordPredictor", ordPredictor),
    ("ordColumnsHint", ordColumnsHint),
    ("ordSource", ordSource),
    ("ordGiven", ordGiven),
    ("ordRepeats", ordRepeats),
    ("ordRepeatsHint", ordRepeatsHint),
    ("ordTooFew", ordTooFew),
    ("ordRatio", ordRatio),
    ("ordRatioHint", ordRatioHint),
    ("ordRatioBad", ordRatioBad),
    ("ordCompare", ordCompare),
    ("ordAt", ordAt),
    ("ordAtHint", ordAtHint),
    ("ordLeastSquares", ordLeastSquares),
];
