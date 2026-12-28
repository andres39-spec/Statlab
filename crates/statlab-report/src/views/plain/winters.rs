//! In plain words and The details for Winters' method (P9), with the words of its tables, chart and
//! readings.

use serde_json::{Value, json};

use super::{join, m, num, p, share};

words! {
    // Tables.
    winWeights: "Weights", "Ponderaciones";
    winWeightsOptimized: "Weights (chosen for the least squared one-step errors)", "Ponderaciones (elegidas por los menores errores cuadrados a un paso)";
    winItem: "Item", "Elemento";
    winValue: "Value", "Valor";
    winMeasure: "Accuracy measure", "Medida de exactitud";
    winAccuracy: "Accuracy of the one-step fits", "Exactitud de los ajustes a un paso";
    winLevel: "Level", "Nivel";
    winTrend: "Trend", "Tendencia";
    winSeasonal: "Seasonal", "Estacional";
    winStartMult: "Starting values (seasonal indices as ratios to the level)", "Valores iniciales (índices estacionales como razones al nivel)";
    winStartAdd: "Starting values (seasonal indices as amounts added to the level)", "Valores iniciales (índices estacionales como cantidades sumadas al nivel)";
    winStartLevel: "Level L₀", "Nivel L₀";
    winStartTrend: "Trend T₀", "Tendencia T₀";
    winStartSeason: "Seasonal index, season {season}", "Índice estacional, temporada {season}";
    winForecasts: "Forecasts from period {origin}, with {level} prediction limits", "Pronósticos desde el periodo {origin}, con límites de predicción del {level}";
    winPeriod: "Period", "Periodo";
    winForecast: "Forecast", "Pronóstico";
    winLower: "Lower", "Inferior";
    winUpper: "Upper", "Superior";
    winPeriods: "Each period", "Cada periodo";
    winSmooth: "Smoothed", "Suavizado";
    winFit: "Fit", "Ajuste";
    winError: "Error", "Error";
    // The chart.
    winPlotTitle: "Winters' method for {name}", "Método de Winters de {name}";
    winFits: "Fits", "Ajustes";
    winForecastsLine: "Forecasts", "Pronósticos";
    winLowerLine: "Lower prediction limit", "Límite inferior de predicción";
    winUpperLine: "Upper prediction limit", "Límite superior de predicción";
    // Glossary.
    winTermMethod: "Winters' method", "Método de Winters";
    winTermWeight: "Weight", "Ponderación";
    winTermSeasonal: "Seasonal index", "Índice estacional";
    winTermAccuracy: "MAPE, MAD and MSD", "MAPE, MAD y MSD";
    winTermLimits: "Prediction limits", "Límites de predicción";
    glossaryWinMethod: "triple exponential smoothing: a level, a trend and a seasonal component, each updated period by period as a weighted average of what the new value says and what it said before (Winters, 1960).", "suavizamiento exponencial triple: un nivel, una tendencia y un componente estacional, cada uno actualizado periodo a periodo como un promedio ponderado de lo que dice el nuevo valor y lo que decía antes (Winters, 1960).";
    glossaryWinWeight: "a number from 0 to 1 that sets how much each new value moves a component: near 1 it follows the latest values, near 0 it holds to the past.", "un número de 0 a 1 que fija cuánto mueve cada nuevo valor a un componente: cerca de 1 sigue a los valores recientes, cerca de 0 se apega al pasado.";
    glossaryWinSeasonal: "how far each period of the cycle sits from the level: a ratio (multiplicative model) or an amount (additive model).", "qué tan lejos está cada periodo del ciclo del nivel: una razón (modelo multiplicativo) o una cantidad (modelo aditivo).";
    glossaryWinAccuracy: "the mean absolute percentage error, the mean absolute deviation and the mean squared deviation of the one-step fits from the data.", "el error porcentual absoluto medio, la desviación absoluta media y la desviación cuadrática media de los ajustes a un paso respecto de los datos.";
    glossaryWinLimits: "a range around each forecast that widens with the horizon, after Brown (1963): the forecast ± z·dₘ times the mean absolute one-step error.", "un rango alrededor de cada pronóstico que se ensancha con el horizonte, según Brown (1963): el pronóstico ± z·dₘ veces el error absoluto medio a un paso.";
    // Readings.
    winPlotKey: "The data and the forecasts beyond the origin are solid lines; the one-step fits and the prediction limits are dashed.", "Los datos y los pronósticos después del origen son líneas continuas; los ajustes a un paso y los límites de predicción van con guiones.";
    winReadAccuracy: "One period ahead, the fits missed by {mape}% of the value on average (MAPE) and by {mad} in the data's units (MAD); MSD {msd}.", "Un periodo adelante, los ajustes fallaron en promedio por {mape}% del valor (MAPE) y por {mad} en las unidades de los datos (MAD); MSD {msd}.";
    winReadAccuracyNoMape: "One period ahead, the fits missed by {mad} on average (MAD); MSD {msd}. Every value is 0, so there is no MAPE.", "Un periodo adelante, los ajustes fallaron en promedio por {mad} (MAD); MSD {msd}. Todos los valores son 0, así que no hay MAPE.";
    winReadState: "At period {origin} the level is {level} and the trend {trend} a period.", "En el periodo {origin} el nivel es {level} y la tendencia {trend} por periodo.";
    winReadSeasonMult: "Season {hi} runs highest, at {hiShare}% of the level, and season {lo} lowest, at {loShare}%.", "La estación {hi} es la más alta, al {hiShare}% del nivel, y la estación {lo} la más baja, al {loShare}%.";
    winReadSeasonAdd: "Season {hi} runs highest and season {lo} lowest, {gap} apart.", "La estación {hi} es la más alta y la estación {lo} la más baja, a {gap} de distancia.";
    winReadForecast: "The {count} forecasts add up to {total}; for period {period}, {forecast}, with {level} prediction limits from {lower} to {upper}.", "Los {count} pronósticos suman {total}; para el periodo {period}, {forecast}, con límites de predicción del {level} de {lower} a {upper}.";

    // In plain words.
    plainWinIntro: "Winters' method follows a series that drifts up or down and repeats a pattern every {p} periods, here {name}. It keeps three running figures: the current level, how much the level changes from one period to the next, and how far each period of the cycle usually sits above or below the level. After each new value it nudges each figure toward what it just saw, and from the three it guesses what comes next.", "El método de Winters sigue una serie que sube o baja y repite un patrón cada {p} periodos, aquí {name}. Lleva tres cifras al día: el nivel actual, cuánto cambia el nivel de un periodo al siguiente y qué tan arriba o abajo del nivel suele quedar cada periodo del ciclo. Tras cada nuevo valor acerca cada cifra a lo que acaba de ver, y con las tres adivina lo que sigue.";
    plainWinMult: "The pattern is taken as a share of the level, so the swings grow as the series grows.", "El patrón se toma como una proporción del nivel, así que las oscilaciones crecen cuando la serie crece.";
    plainWinAdd: "The pattern is taken as a fixed amount added to or taken from the level, so the swings keep the same size as the series grows.", "El patrón se toma como una cantidad fija que se suma o se resta al nivel, así que las oscilaciones conservan su tamaño cuando la serie crece.";
    plainWinFit: "Looking back, each guess one period ahead, made before the value was known, missed by {mape}% of the actual value on average, about {mad} in the units of the data.", "En retrospectiva, cada adivinanza de un periodo adelante, hecha antes de conocer el valor, falló en promedio por el {mape}% del valor real, unas {mad} en las unidades de los datos.";
    plainWinFitNoShare: "Looking back, each guess one period ahead, made before the value was known, missed by about {mad} on average, in the units of the data.", "En retrospectiva, cada adivinanza de un periodo adelante, hecha antes de conocer el valor, falló en promedio por unas {mad}, en las unidades de los datos.";
    plainWinRising: "At period {origin} the level stood at {level} and was rising by about {trend} a period.", "En el periodo {origin} el nivel estaba en {level} y subía unas {trend} por periodo.";
    plainWinFalling: "At period {origin} the level stood at {level} and was falling by about {trend} a period.", "En el periodo {origin} el nivel estaba en {level} y bajaba unas {trend} por periodo.";
    plainWinFlat: "At period {origin} the level stood at {level} and was holding steady.", "En el periodo {origin} el nivel estaba en {level} y se mantenía estable.";
    plainWinSeasonMult: "Counting the first row as season 1, season {hi} of the cycle runs highest, at about {hiShare}% of the level, and season {lo} lowest, at about {loShare}%.", "Contando la primera fila como temporada 1, la temporada {hi} del ciclo es la más alta, cerca del {hiShare}% del nivel, y la temporada {lo} la más baja, cerca del {loShare}%.";
    plainWinSeasonAdd: "Counting the first row as season 1, season {hi} of the cycle runs highest and season {lo} lowest, about {gap} apart.", "Contando la primera fila como temporada 1, la temporada {hi} del ciclo es la más alta y la temporada {lo} la más baja, a unas {gap} de distancia.";
    plainWinNoForecasts: "No forecasts were asked for; ask for some to see where the series is heading.", "No se pidieron pronósticos; pide algunos para ver hacia dónde va la serie.";
    plainWinForecasts: "From period {origin} it forecasts the next {count} periods, adding up to about {total}.", "Desde el periodo {origin} pronostica los siguientes {count} periodos, que suman unas {total}.";
    plainWinForecastOne: "From period {origin} it forecasts the next period.", "Desde el periodo {origin} pronostica el periodo siguiente.";
    plainWinLast: "For period {period} it expects {forecast}, and the range from {lower} to {upper} should catch the actual value about {share} times.", "Para el periodo {period} espera {forecast}, y el rango de {lower} a {upper} debería atrapar el valor real unas {share} veces.";
    plainWinWiden: "The ranges widen the further ahead they look, and they assume the pattern of the past carries on: a change such as a new product, a lost customer or a price rise would break them.", "Los rangos se ensanchan cuanto más adelante miran, y suponen que el patrón del pasado sigue: un cambio como un producto nuevo, un cliente perdido o una subida de precio los rompería.";
    plainWinHeld: "The forecasts start before the last value, so the {count} values after period {origin} show how they would have done: {inside} of them fall inside their ranges.", "Los pronósticos empiezan antes del último valor, así que los {count} valores después del periodo {origin} muestran cómo les habría ido: {inside} de ellos caen dentro de sus rangos.";
    plainWinHeldOne: "The forecasts start one period before the last value, so that value shows how they would have done: it falls {where} its range.", "Los pronósticos empiezan un periodo antes del último valor, así que ese valor muestra cómo les habría ido: cae {where} de su rango.";
    plainWinInside: "inside", "dentro";
    plainWinOutside: "outside", "fuera";
    plainWinWeights: "The weights, {a} for the level, {g} for its change and {d} for the cycle, set how quickly each figure follows new values: near 1 it follows almost at once and jumps with every bump, near 0 it barely moves.", "Las ponderaciones, {a} para el nivel, {g} para su cambio y {d} para el ciclo, fijan qué tan rápido sigue cada cifra a los nuevos valores: cerca de 1 sigue casi de inmediato y salta con cada tropiezo, cerca de 0 apenas se mueve.";
    plainWinOptimized: "The weights, {a} for the level, {g} for its change and {d} for the cycle, were chosen to make the misses one period ahead as small as they can be for this series. That follows the past as closely as the method allows, but it can chase bumps that will not come again, so the forecasts may look surer than they are.", "Las ponderaciones, {a} para el nivel, {g} para su cambio y {d} para el ciclo, se eligieron para que los fallos de un periodo adelante sean tan pequeños como se pueda en esta serie. Así sigue al pasado tan de cerca como el método permite, pero puede perseguir tropiezos que no se repetirán, de modo que los pronósticos pueden parecer más seguros de lo que son.";
    plainWinWeightsNoLevel: "The weight for the level is 0, so the level never follows new values: it only moves on by the change per period it started with, and that change never moves either, so its weight, {g}, makes no difference. The weight for the cycle, {d}, sets how quickly the cycle follows new values: near 1 it follows almost at once and jumps with every bump, near 0 it barely moves.", "La ponderación del nivel es 0, así que el nivel nunca sigue a los nuevos valores: solo avanza por el cambio por periodo con el que empezó, y ese cambio tampoco se mueve nunca, de modo que su ponderación, {g}, no hace ninguna diferencia. La ponderación del ciclo, {d}, fija qué tan rápido sigue el ciclo a los nuevos valores: cerca de 1 sigue casi de inmediato y salta con cada tropiezo, cerca de 0 apenas se mueve.";
    plainWinOptimizedNoLevel: "The weights were chosen to make the misses one period ahead as small as they can be for this series, and the best weight for the level came out as 0: the level never follows new values and only moves on by the change per period it started with, which never moves either, so the weight for that change makes no difference and is shown as 0. The weight for the cycle came out as {d}. That follows the past as closely as the method allows, but it can chase bumps that will not come again, so the forecasts may look surer than they are.", "Las ponderaciones se eligieron para que los fallos de un periodo adelante sean tan pequeños como se pueda en esta serie, y la mejor ponderación del nivel resultó ser 0: el nivel nunca sigue a los nuevos valores y solo avanza por el cambio por periodo con el que empezó, que tampoco se mueve nunca, así que la ponderación de ese cambio no hace ninguna diferencia y se muestra como 0. La ponderación del ciclo resultó ser {d}. Así sigue al pasado tan de cerca como el método permite, pero puede perseguir tropiezos que no se repetirán, de modo que los pronósticos pueden parecer más seguros de lo que son.";
    plainWinNext: "Next: compare each new value with its forecast as it arrives, and run the method again when values start falling outside their ranges.", "Siguiente: compara cada nuevo valor con su pronóstico cuando llegue, y vuelve a correr el método cuando los valores empiecen a caer fuera de sus rangos.";

    // The details.
    detailsWinMult: "Winters' (1960) multiplicative model, seasonal length p = {p}, n = {n}, weights α = {a} (level), γ = {g} (trend), δ = {d} (seasonal): fitₜ = (Lₜ₋₁ + Tₜ₋₁)·Sₜ₋ₚ, Lₜ = α·yₜ/Sₜ₋ₚ + (1 − α)(Lₜ₋₁ + Tₜ₋₁), Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁, Sₜ = δ·yₜ/Lₜ + (1 − δ)Sₜ₋ₚ; the smoothed value is Lₜ·Sₜ.", "Modelo multiplicativo de Winters (1960), longitud estacional p = {p}, n = {n}, ponderaciones α = {a} (nivel), γ = {g} (tendencia), δ = {d} (estacional): ajusteₜ = (Lₜ₋₁ + Tₜ₋₁)·Sₜ₋ₚ, Lₜ = α·yₜ/Sₜ₋ₚ + (1 − α)(Lₜ₋₁ + Tₜ₋₁), Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁, Sₜ = δ·yₜ/Lₜ + (1 − δ)Sₜ₋ₚ; el valor suavizado es Lₜ·Sₜ.";
    detailsWinAdd: "Winters' (1960) additive model, seasonal length p = {p}, n = {n}, weights α = {a} (level), γ = {g} (trend), δ = {d} (seasonal): fitₜ = Lₜ₋₁ + Tₜ₋₁ + Sₜ₋ₚ, Lₜ = α(yₜ − Sₜ₋ₚ) + (1 − α)(Lₜ₋₁ + Tₜ₋₁), Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁, Sₜ = δ(yₜ − Lₜ) + (1 − δ)Sₜ₋ₚ; the smoothed value is Lₜ + Sₜ.", "Modelo aditivo de Winters (1960), longitud estacional p = {p}, n = {n}, ponderaciones α = {a} (nivel), γ = {g} (tendencia), δ = {d} (estacional): ajusteₜ = Lₜ₋₁ + Tₜ₋₁ + Sₜ₋ₚ, Lₜ = α(yₜ − Sₜ₋ₚ) + (1 − α)(Lₜ₋₁ + Tₜ₋₁), Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁, Sₜ = δ(yₜ − Lₜ) + (1 − δ)Sₜ₋ₚ; el valor suavizado es Lₜ + Sₜ.";
    detailsWinStartMult: "Starting values as common quality software's help describes them: L₀ = {l0} and T₀ = {t0}, the intercept and slope of the least-squares line of the first {p} values on 1, …, {p}, and each seasonal index the mean, season by season, of every value divided by the least-squares line of the whole series on 1, …, {n}. That help does not say how it forms the multiplicative indices; StatLab takes the ratios to the line, as the additive model takes the differences.", "Valores iniciales como los describe la ayuda del software de calidad habitual: L₀ = {l0} y T₀ = {t0}, la ordenada y la pendiente de la recta de mínimos cuadrados de los primeros {p} valores sobre 1, …, {p}, y cada índice estacional la media, temporada por temporada, de cada valor dividido entre la recta de mínimos cuadrados de toda la serie sobre 1, …, {n}. Esa ayuda no dice cómo forma los índices multiplicativos; StatLab toma las razones a la recta, como el modelo aditivo toma las diferencias.";
    detailsWinStartAdd: "Starting values as common quality software's help describes them: L₀ = {l0} and T₀ = {t0}, the intercept and slope of the least-squares line of the first {p} values on 1, …, {p}, and each seasonal index the mean, season by season, of every value less the least-squares line of the whole series on 1, …, {n}.", "Valores iniciales como los describe la ayuda del software de calidad habitual: L₀ = {l0} y T₀ = {t0}, la ordenada y la pendiente de la recta de mínimos cuadrados de los primeros {p} valores sobre 1, …, {p}, y cada índice estacional la media, temporada por temporada, de cada valor menos la recta de mínimos cuadrados de toda la serie sobre 1, …, {n}.";
    detailsWinOptimized: "The weights minimize the sum of squared one-step errors, {sse}, over [0, 1]³: a grid of step 0.1, then Newton's method on the sum's exact gradient and Hessian from the grid's two best points and the best on each of its six faces, a weight at 0 or 1 held there while the sum falls outward, so the weights meet the conditions for a least on the cube's faces as well as inside it. Common quality software takes the weights as given (0.2 each by default); weights fitted to the same data the accuracy measures are taken on make those measures optimistic.", "Las ponderaciones minimizan la suma de los errores cuadrados a un paso, {sse}, sobre [0, 1]³: una malla de paso 0.1 y luego el método de Newton con el gradiente y la hessiana exactos de la suma desde los dos mejores puntos de la malla y el mejor de cada una de sus seis caras, con una ponderación en 0 o en 1 retenida allí mientras la suma baja hacia fuera, de modo que las ponderaciones cumplen las condiciones de un mínimo en las caras del cubo además de en su interior. El software de calidad habitual toma las ponderaciones dadas (0.2 cada una por omisión); ponderaciones ajustadas a los mismos datos en que se calculan las medidas de exactitud hacen esas medidas optimistas.";
    detailsWinNoLevelOptimized: "With α = 0, Lₜ = Lₜ₋₁ + Tₜ₋₁, so Tₜ = Tₜ₋₁ = T₀ whatever γ: γ has no effect on the fits, and the search gives it as 0.", "Con α = 0, Lₜ = Lₜ₋₁ + Tₜ₋₁, así que Tₜ = Tₜ₋₁ = T₀ sea cual sea γ: γ no influye en los ajustes, y la búsqueda la da como 0.";
    detailsWinNoLevel: "With α = 0, Lₜ = Lₜ₋₁ + Tₜ₋₁, so Tₜ = Tₜ₋₁ = T₀ whatever γ: γ = {g} has no effect on the fits and enters only θ, the largest weight, in the prediction limits.", "Con α = 0, Lₜ = Lₜ₋₁ + Tₜ₋₁, así que Tₜ = Tₜ₋₁ = T₀ sea cual sea γ: γ = {g} no influye en los ajustes y solo entra en θ, la mayor ponderación, en los límites de predicción.";
    detailsWinAccuracy: "Over the {n} one-step errors eₜ = yₜ − fitₜ: MAPE = 100·mean |eₜ/yₜ| = {mape}, MAD = mean |eₜ| = {mad}, MSD = mean eₜ² = {msd}.", "Sobre los {n} errores a un paso eₜ = yₜ − ajusteₜ: MAPE = 100·media |eₜ/yₜ| = {mape}, MAD = media |eₜ| = {mad}, MSD = media eₜ² = {msd}.";
    detailsWinAccuracyZeros: "Over the {n} one-step errors eₜ = yₜ − fitₜ: MAPE = 100·mean |eₜ/yₜ| = {mape}, over the {kept} values that are not 0 (where common quality software's help does not say what it does with a 0), MAD = mean |eₜ| = {mad}, MSD = mean eₜ² = {msd}.", "Sobre los {n} errores a un paso eₜ = yₜ − ajusteₜ: MAPE = 100·media |eₜ/yₜ| = {mape}, sobre los {kept} valores que no son 0 (la ayuda del software de calidad habitual no dice qué hace con un 0), MAD = media |eₜ| = {mad}, MSD = media eₜ² = {msd}.";
    detailsWinAccuracyNoMape: "Over the {n} one-step errors eₜ = yₜ − fitₜ: every value is 0, so there is no MAPE; MAD = mean |eₜ| = {mad}, MSD = mean eₜ² = {msd}.", "Sobre los {n} errores a un paso eₜ = yₜ − ajusteₜ: todos los valores son 0, así que no hay MAPE; MAD = media |eₜ| = {mad}, MSD = media eₜ² = {msd}.";
    detailsWinLimitsMult: "From the origin, period {origin} (L = {lo}, T = {to}), the forecast m periods ahead is (L + m·T)·S, S the latest seasonal index of its season, within ± z·dₘ·ΔW, after Brown (1963) as common quality software's help gives them: z = {z} for {level}, θ = {theta} the largest weight, ν = 1 − θ, dₘ = 1.25·√((1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²))), so d₁ = 1.25 and dₘ = {dLast} at m = {last}, and ΔW = {dw}, the mean over periods 1 to {origin} of |yₜ/Sₜ₋ₚ − (Lₜ₋₁ + Tₜ₋₁)|, the error in deseasonalized units; as that help gives them, the limits are not scaled by the seasonal index.", "Desde el origen, el periodo {origin} (L = {lo}, T = {to}), el pronóstico m periodos adelante es (L + m·T)·S, S el último índice estacional de su temporada, dentro de ± z·dₘ·ΔW, según Brown (1963) como los da la ayuda del software de calidad habitual: z = {z} para el {level}, θ = {theta} la mayor ponderación, ν = 1 − θ, dₘ = 1.25·√((1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²))), así que d₁ = 1.25 y dₘ = {dLast} en m = {last}, y ΔW = {dw}, la media de los periodos 1 a {origin} de |yₜ/Sₜ₋ₚ − (Lₜ₋₁ + Tₜ₋₁)|, el error en unidades desestacionalizadas; como los da esa ayuda, los límites no se escalan por el índice estacional.";
    detailsWinLimitsAdd: "From the origin, period {origin} (L = {lo}, T = {to}), the forecast m periods ahead is L + m·T + S, S the latest seasonal index of its season, within ± z·dₘ·ΔW, after Brown (1963) as common quality software's help gives them: z = {z} for {level}, θ = {theta} the largest weight, ν = 1 − θ, dₘ = 1.25·√((1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²))), so d₁ = 1.25 and dₘ = {dLast} at m = {last}, and ΔW = {dw}, the mean of |eₜ| over periods 1 to {origin}.", "Desde el origen, el periodo {origin} (L = {lo}, T = {to}), el pronóstico m periodos adelante es L + m·T + S, S el último índice estacional de su temporada, dentro de ± z·dₘ·ΔW, según Brown (1963) como los da la ayuda del software de calidad habitual: z = {z} para el {level}, θ = {theta} la mayor ponderación, ν = 1 − θ, dₘ = 1.25·√((1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²))), así que d₁ = 1.25 y dₘ = {dLast} en m = {last}, y ΔW = {dw}, la media de |eₜ| de los periodos 1 a {origin}.";
    detailsWinAssume: "These limits are a rule of thumb rather than an exact interval: they take the one-step errors as independent and the model as right, and widen only through dₘ; the e-Handbook (section 6.4.3.5) recommends judging the weights by the mean squared error and checking the forecasts against new data.", "Estos límites son una regla práctica más que un intervalo exacto: toman los errores a un paso como independientes y el modelo como correcto, y se ensanchan solo por dₘ; el e-Handbook (sección 6.4.3.5) recomienda juzgar las ponderaciones por el error cuadrático medio y comparar los pronósticos con datos nuevos.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn sig(value: &Value) -> Value {
    num("sig6", f(value))
}

/// Brown's factor for the m-th forecast, as the engine's `dₘ`.
fn d_m(theta: f64, m: f64) -> f64 {
    let nu = 1.0 - theta;
    let k = theta / ((1.0 + nu) * (1.0 + nu) * (1.0 + nu));
    let base = 1.0 + 4.0 * nu + 5.0 * nu * nu;
    let top = 1.0 + k * (base + 2.0 * theta * (1.0 + 3.0 * nu) * m + 2.0 * theta * theta * m * m);
    let bottom = 1.0 + k * (base + 2.0 * theta * (1.0 + 3.0 * nu) + 2.0 * theta * theta);
    1.25 * (top / bottom).sqrt()
}

/// The highest and lowest season of the latest indices, when they differ.
fn extremes(seasons: &[f64]) -> Option<(usize, usize)> {
    let hi = (0..seasons.len()).reduce(|b, i| if seasons[i] > seasons[b] { i } else { b })?;
    let lo = (0..seasons.len()).reduce(|b, i| if seasons[i] < seasons[b] { i } else { b })?;
    (hi != lo).then_some((hi, lo))
}

/// The readings of Winters' method, with In plain words' rounding, so that every number In plain
/// words gives is shown.
pub fn winters_readings(_meta: &Value, value: &Value) -> Vec<Value> {
    let acc = &value["accuracy"];
    let mut out = vec![if acc["mape"].is_number() {
        m(
            "winReadAccuracy",
            &[("mape", num("sig3", f(&acc["mape"]))), ("mad", num("sig4", f(&acc["mad"]))), ("msd", num("sig4", f(&acc["msd"])))],
        )
    } else {
        m("winReadAccuracyNoMape", &[("mad", num("sig4", f(&acc["mad"]))), ("msd", num("sig4", f(&acc["msd"])))])
    }];
    let fin = &value["final"];
    out.push(m(
        "winReadState",
        &[
            ("origin", num("count", f(&value["origin"]))),
            ("level", num("sig4", f(&fin["level"]))),
            ("trend", num("sig3", f(&fin["trend"]))),
        ],
    ));
    let seasons: Vec<f64> = fin["seasonal"].as_array().map(|s| s.iter().map(f).collect()).unwrap_or_default();
    if let Some((hi, lo)) = extremes(&seasons) {
        let (hi_season, lo_season) = (("hi", num("count", (hi + 1) as f64)), ("lo", num("count", (lo + 1) as f64)));
        out.push(if value["model"] == json!("multiplicative") {
            m(
                "winReadSeasonMult",
                &[hi_season, ("hiShare", num("sig3", seasons[hi] * 100.0)), lo_season, ("loShare", num("sig3", seasons[lo] * 100.0))],
            )
        } else {
            m("winReadSeasonAdd", &[hi_season, lo_season, ("gap", num("sig3", seasons[hi] - seasons[lo]))])
        });
    }
    let forecasts = value["forecasts"].as_array().cloned().unwrap_or_default();
    if let Some(last) = forecasts.last() {
        let total: f64 = forecasts.iter().map(|r| f(&r["forecast"])).sum();
        out.push(m(
            "winReadForecast",
            &[
                ("count", num("count", forecasts.len() as f64)),
                ("total", num("sig4", total)),
                ("period", num("count", f(&last["period"]))),
                ("forecast", num("sig4", f(&last["forecast"]))),
                ("level", num("percent", f(&value["confidence"]))),
                ("lower", num("sig4", f(&last["lower"]))),
                ("upper", num("sig4", f(&last["upper"]))),
            ],
        ));
    }
    out
}

/// In plain words and The details of Winters' method.
pub fn winters_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let multiplicative = value["model"] == json!("multiplicative");
    let n = f(&value["n"]);
    let length = f(&value["length"]);
    let origin = f(&value["origin"]);
    let name = json!(meta["name"].as_str().unwrap_or(""));
    let w = &value["weights"];
    let weights = [("a", sig(&w["level"])), ("g", sig(&w["trend"])), ("d", sig(&w["seasonal"]))];
    let acc = &value["accuracy"];
    let mut plain = Vec::new();

    // What the method does, and how well it followed the series.
    plain.push(join(vec![
        m("plainWinIntro", &[("p", num("count", length)), ("name", name.clone())]),
        p(if multiplicative { "plainWinMult" } else { "plainWinAdd" }),
    ]));
    let fit = if acc["mape"].is_number() {
        m("plainWinFit", &[("mape", num("sig3", f(&acc["mape"]))), ("mad", num("sig4", f(&acc["mad"])))])
    } else {
        m("plainWinFitNoShare", &[("mad", num("sig4", f(&acc["mad"])))])
    };
    let optimized = value["optimized"] == json!(true);
    // With the level's weight at 0 the trend never changes, so its weight has no effect.
    let no_level = f(&w["level"]) == 0.0;
    let story = match (optimized, no_level) {
        (true, true) => "plainWinOptimizedNoLevel",
        (true, false) => "plainWinOptimized",
        (false, true) => "plainWinWeightsNoLevel",
        (false, false) => "plainWinWeights",
    };
    plain.push(join(vec![fit, m(story, &weights)]));

    // Where the series stands.
    let fin = &value["final"];
    let (level, trend) = (f(&fin["level"]), f(&fin["trend"]));
    let standing = if trend.is_nan() || trend.abs() <= 1e-9 * level.abs() {
        m("plainWinFlat", &[("origin", num("count", origin)), ("level", num("sig4", level))])
    } else {
        m(
            if trend > 0.0 { "plainWinRising" } else { "plainWinFalling" },
            &[("origin", num("count", origin)), ("level", num("sig4", level)), ("trend", num("sig3", trend.abs()))],
        )
    };
    let seasons: Vec<f64> = value["final"]["seasonal"].as_array().map(|s| s.iter().map(f).collect()).unwrap_or_default();
    let mut parts = vec![standing];
    if let Some((hi, lo)) = extremes(&seasons) {
        parts.push(if multiplicative {
            m(
                "plainWinSeasonMult",
                &[
                    ("hi", num("count", (hi + 1) as f64)),
                    ("hiShare", num("sig3", seasons[hi] * 100.0)),
                    ("lo", num("count", (lo + 1) as f64)),
                    ("loShare", num("sig3", seasons[lo] * 100.0)),
                ],
            )
        } else {
            m(
                "plainWinSeasonAdd",
                &[
                    ("hi", num("count", (hi + 1) as f64)),
                    ("lo", num("count", (lo + 1) as f64)),
                    ("gap", num("sig3", seasons[hi] - seasons[lo])),
                ],
            )
        });
    }
    plain.push(join(parts));

    // The forecasts.
    let forecasts = value["forecasts"].as_array().cloned().unwrap_or_default();
    let confidence = f(&value["confidence"]);
    if let Some(last) = forecasts.last() {
        let total: f64 = forecasts.iter().map(|r| f(&r["forecast"])).sum();
        let opening = if forecasts.len() == 1 {
            m("plainWinForecastOne", &[("origin", num("count", origin))])
        } else {
            m(
                "plainWinForecasts",
                &[("origin", num("count", origin)), ("count", num("count", forecasts.len() as f64)), ("total", num("sig4", total))],
            )
        };
        plain.push(join(vec![
            opening,
            m(
                "plainWinLast",
                &[
                    ("period", num("count", f(&last["period"]))),
                    ("forecast", num("sig4", f(&last["forecast"]))),
                    ("lower", num("sig4", f(&last["lower"]))),
                    ("upper", num("sig4", f(&last["upper"]))),
                    ("share", share(confidence)),
                ],
            ),
            p("plainWinWiden"),
        ]));
        // Forecasts from an origin before the end, held against the values after it.
        let fits = value["fits"].as_array().cloned().unwrap_or_default();
        let residuals = value["residuals"].as_array().cloned().unwrap_or_default();
        let checked: Vec<bool> = forecasts
            .iter()
            .filter_map(|r| {
                let t = r["period"].as_u64()? as usize;
                let y = fits.get(t - 1).map(f)? + residuals.get(t - 1).map(f)?;
                Some(y >= f(&r["lower"]) && y <= f(&r["upper"]))
            })
            .collect();
        match checked.len() {
            0 => {}
            1 => plain.push(m("plainWinHeldOne", &[("where", p(if checked[0] { "plainWinInside" } else { "plainWinOutside" }))])),
            count => plain.push(m(
                "plainWinHeld",
                &[
                    ("count", num("count", count as f64)),
                    ("origin", num("count", origin)),
                    ("inside", num("count", checked.iter().filter(|c| **c).count() as f64)),
                ],
            )),
        }
    } else {
        plain.push(p("plainWinNoForecasts"));
    }
    plain.push(p("plainWinNext"));

    // The details.
    let mut values = vec![("p", num("count", length)), ("n", num("count", n))];
    values.extend(weights.iter().cloned());
    let mut details = vec![m(if multiplicative { "detailsWinMult" } else { "detailsWinAdd" }, &values)];
    let initial = &value["initial"];
    details.push(m(
        if multiplicative { "detailsWinStartMult" } else { "detailsWinStartAdd" },
        &[("l0", sig(&initial["level"])), ("t0", sig(&initial["trend"])), ("p", num("count", length)), ("n", num("count", n))],
    ));
    if optimized {
        details.push(m("detailsWinOptimized", &[("sse", num("sig6", f(&acc["msd"]) * n))]));
    }
    if no_level {
        details.push(if optimized { p("detailsWinNoLevelOptimized") } else { m("detailsWinNoLevel", &[("g", sig(&w["trend"]))]) });
    }
    let zeros = value["fits"]
        .as_array()
        .zip(value["residuals"].as_array())
        .map_or(0, |(fits, residuals)| fits.iter().zip(residuals).filter(|(a, b)| f(a) + f(b) == 0.0).count());
    let (mad, msd) = (sig(&acc["mad"]), sig(&acc["msd"]));
    details.push(if !acc["mape"].is_number() {
        m("detailsWinAccuracyNoMape", &[("n", num("count", n)), ("mad", mad), ("msd", msd)])
    } else if zeros > 0 {
        m(
            "detailsWinAccuracyZeros",
            &[("n", num("count", n)), ("mape", sig(&acc["mape"])), ("kept", num("count", n - zeros as f64)), ("mad", mad), ("msd", msd)],
        )
    } else {
        m("detailsWinAccuracy", &[("n", num("count", n)), ("mape", sig(&acc["mape"])), ("mad", mad), ("msd", msd)])
    });
    if !forecasts.is_empty() {
        let theta = [&w["level"], &w["trend"], &w["seasonal"]].iter().map(|x| f(x)).fold(0.0, f64::max);
        details.push(m(
            if multiplicative { "detailsWinLimitsMult" } else { "detailsWinLimitsAdd" },
            &[
                ("origin", num("count", origin)),
                ("lo", sig(&fin["level"])),
                ("to", sig(&fin["trend"])),
                ("z", num("sig6", f(&value["z"]))),
                ("level", num("percent", confidence)),
                ("theta", num("sig6", theta)),
                ("last", num("count", forecasts.len() as f64)),
                ("dLast", num("sig6", d_m(theta, forecasts.len() as f64))),
                ("dw", sig(&value["deltaW"])),
            ],
        ));
        details.push(p("detailsWinAssume"));
    }
    (plain, details)
}
