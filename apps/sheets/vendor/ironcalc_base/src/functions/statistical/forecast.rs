use crate::expressions::types::CellReferenceIndex;
use crate::{
    calc_result::CalcResult, expressions::parser::Node, expressions::token::Error, model::Model,
};

impl<'a> Model<'a> {
    // FORECAST(x, known_y's, known_x's) / FORECAST.LINEAR(x, known_y's, known_x's)
    // Returns the predicted y value for a given x using simple linear regression.
    fn fn_forecast_linear_impl(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 3 {
            return CalcResult::new_args_number_error(cell);
        }

        let x = match self.get_number(&args[0], cell) {
            Ok(v) => v,
            Err(e) => return e,
        };

        let (_, _, values_y, values_x) = match self.fn_get_two_matrices(&args[1..], cell) {
            Ok(s) => s,
            Err(e) => return e,
        };

        let mut n = 0.0_f64;
        let mut sum_x = 0.0_f64;
        let mut sum_y = 0.0_f64;
        let mut sum_x2 = 0.0_f64;
        let mut sum_xy = 0.0_f64;

        let len = values_y.len().min(values_x.len());
        for i in 0..len {
            if let (Some(y), Some(xi)) = (values_y[i], values_x[i]) {
                n += 1.0;
                sum_x += xi;
                sum_y += y;
                sum_x2 += xi * xi;
                sum_xy += xi * y;
            }
        }

        if n < 2.0 {
            return CalcResult::new_error(
                Error::DIV,
                cell,
                "FORECAST requires at least two numeric data points".to_string(),
            );
        }

        let denom = n * sum_x2 - sum_x * sum_x;
        if denom == 0.0 || !denom.is_finite() {
            return CalcResult::new_error(
                Error::DIV,
                cell,
                "Division by zero in FORECAST: all x values are equal".to_string(),
            );
        }

        let slope = (n * sum_xy - sum_x * sum_y) / denom;
        let intercept = (sum_y - slope * sum_x) / n;
        let result = intercept + slope * x;

        if !result.is_finite() {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Numerical error in FORECAST".to_string(),
            );
        }

        CalcResult::Number(result)
    }

    pub(crate) fn fn_forecast(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        self.fn_forecast_linear_impl(args, cell)
    }

    pub(crate) fn fn_forecast_linear(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        self.fn_forecast_linear_impl(args, cell)
    }

    pub(crate) fn fn_forecast_ets(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        self.ets(args, cell, Request::Forecast)
            .unwrap_or_else(|e| e)
    }
    pub(crate) fn fn_forecast_ets_stat(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        self.ets(args, cell, Request::Stat).unwrap_or_else(|e| e)
    }
    pub(crate) fn fn_forecast_ets_confint(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        self.ets(args, cell, Request::Confidence)
            .unwrap_or_else(|e| e)
    }
    pub(crate) fn fn_forecast_ets_seasonality(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        self.ets(args, cell, Request::Period).unwrap_or_else(|e| e)
    }
    fn ets(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
        request: Request,
    ) -> Result<CalcResult, CalcResult> {
        use crate::expressions::parser::ArrayNode;
        let fail = |e| CalcResult::new_error(e, cell, "Invalid ETS series or argument".into());
        let (start, min, max, mode) = match request {
            Request::Forecast => (1, 3, 6, 3),
            Request::Confidence => (1, 3, 7, 4),
            Request::Stat => (0, 3, 6, 3),
            Request::Period => (0, 2, 4, 1),
        };
        if !(min..=max).contains(&args.len()) {
            return Err(CalcResult::new_args_number_error(cell));
        }
        let mut vector = |i: usize| -> Result<Vec<Option<f64>>, CalcResult> {
            let arr = self.bounded_array(&args[i], cell)?;
            if arr.len() > 1 && arr.iter().any(|r| r.len() != 1) {
                return Err(fail(Error::NA));
            }
            arr.into_iter()
                .flatten()
                .map(|a| match a {
                    ArrayNode::Number(n) if n.is_finite() => Ok(Some(n)),
                    ArrayNode::Empty => Ok(None),
                    ArrayNode::Error(e) => Err(fail(e)),
                    _ => Err(fail(Error::VALUE)),
                })
                .collect()
        };
        let mut y = vector(start)?;
        let mut x = vector(start + 1)?;
        if x.len() != y.len() {
            return Err(fail(Error::NA));
        }
        // A copied range may extend into unused rows. Never turn a blank
        // timestamp into day zero, or drop a value lacking a timestamp.
        while matches!((x.last(), y.last()), (Some(None), Some(None))) {
            x.pop();
            y.pop();
        }
        let first = x
            .iter()
            .zip(&y)
            .take_while(|(a, b)| a.is_none() && b.is_none())
            .count();
        let x = x
            .into_iter()
            .skip(first)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| fail(Error::VALUE))?;
        let y = y.into_iter().skip(first);
        if x.len() < 2 || x.len() > 100000 {
            return Err(fail(Error::NUM));
        }
        let mut option = |i, default| match args.get(i) {
            None | Some(Node::EmptyArgKind) => Ok(default),
            Some(arg) => self.get_number(arg, cell),
        };
        let season = if request == Request::Period {
            1.
        } else {
            option(mode, 1.)?
        };
        let completion = option(mode + 1, 1.)?;
        let aggregation = option(mode + 2, 0.)?;
        if !(0.0..=8760.).contains(&season)
            || season.fract() != 0.
            || !matches!(completion, 0. | 1.)
            || !(0.0..=7.).contains(&aggregation)
            || aggregation.fract() != 0.
        {
            return Err(fail(Error::NUM));
        }
        let mut pairs = x.into_iter().zip(y).collect::<Vec<_>>();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut unique = Vec::new();
        let mut missing = std::collections::BTreeSet::new();
        for batch in pairs.chunk_by(|a, b| a.0 == b.0) {
            let mut vals = batch.iter().filter_map(|v| v.1).collect::<Vec<_>>();
            vals.sort_by(f64::total_cmp);
            let n = vals.len();
            if n == 0 {
                missing.insert(unique.len());
                unique.push((batch[0].0, 0.));
                continue;
            }
            let value = match aggregation as u8 {
                2 | 3 => n as f64,
                4 => vals[n - 1],
                5 => (vals[n / 2] + vals[(n - 1) / 2]) / 2.,
                6 => vals[0],
                7 => vals.iter().sum(),
                _ => vals.iter().sum::<f64>() / n as f64,
            };
            unique.push((batch[0].0, value));
        }
        if unique.len() - missing.len() < 2 {
            return Err(fail(Error::NUM));
        }
        let mut target = if start == 1 {
            Some(option(0, 0.)?)
        } else {
            None
        };
        let raw_step = unique[1].0 - unique[0].0;
        let mut monthly = false;
        // For a calendar series, month boundaries have unequal day counts.
        // Keep regularly spaced numeric axes on their original scale.
        if unique.len() >= 3
            && (unique
                .windows(2)
                .any(|w| w[1].0 - w[0].0 != unique[1].0 - unique[0].0)
                || target.is_some_and(|t| {
                    ((t - unique.last().unwrap().0) / (unique[1].0 - unique[0].0)).fract() != 0.
                }))
        {
            if let Some(months) = calendar_axis(&unique, target) {
                monthly = true;
                if start == 1 {
                    target = months.last().copied()
                }
                for (point, month) in unique.iter_mut().zip(months) {
                    point.0 = month
                }
            }
        }
        let step = unique
            .windows(2)
            .map(|w| w[1].0 - w[0].0)
            .fold(f64::INFINITY, f64::min);
        if !step.is_finite() || step <= 0. {
            return Err(fail(Error::NUM));
        }
        // Empty values and absent timestamps share the same completion budget.
        let mut data = Vec::new();
        let mut previous = None;
        for (i, &(stamp, v)) in unique.iter().enumerate() {
            let offset = (stamp - unique[0].0) / step;
            if !offset.is_finite()
                || (offset - offset.round()).abs() > 1e-6
                || offset.round() as usize >= (unique.len() - missing.len()) * 10 / 7
            {
                return Err(fail(Error::NUM));
            }
            if missing.contains(&i) {
                continue;
            }
            let pos = offset.round() as usize;
            if pos < data.len() {
                return Err(fail(Error::NUM));
            }
            let length = pos - data.len();
            let left = previous.unwrap_or(v);
            for j in 1..=length {
                data.push(if completion == 0. {
                    0.
                } else {
                    left + (v - left) * j as f64 / (length + 1) as f64
                });
            }
            data.push(v);
            previous = Some(v);
        }
        let length = ((unique.last().unwrap().0 - unique[0].0) / step).round() as usize + 1;
        data.resize(
            length,
            if completion == 0. {
                0.
            } else {
                previous.unwrap()
            },
        );
        let period = if season == 1. {
            detect(&data)
        } else {
            season as usize
        };
        if period * 2 > data.len() {
            return Err(fail(Error::NUM));
        }
        if request == Request::Period {
            return Ok(CalcResult::Number(period.max(1) as f64));
        }
        let stat = if request == Request::Stat {
            option(2, 0.)?
        } else {
            0.
        };
        let horizon = if let Some(t) = target {
            (t - unique[unique.len() - 1].0) / step
        } else {
            1.
        };
        if horizon < 0. || !horizon.is_finite() {
            return Err(fail(Error::NUM));
        }
        if stat == 8. {
            return Ok(CalcResult::Number(if monthly { raw_step } else { step }));
        }
        let mut model = fit(&data, period);
        if season == 1. && period >= 3 && data.len() < 3 * period && !model.windowed {
            shrink_phases(&mut model.season, model.rmse, data.len());
        }
        // Approximate deleted-phase residuals for diagnostics. A seasonal mean
        // fitted on all cycles absorbs p/n of each innovation. The prediction
        // interval already accounts for fitted parameters independently.
        let correction = if period > 0 && model.phase_scatter.is_some() {
            // Discount incomplete cycles. Centered moving windows only use
            // interior observations to estimate the phase template.
            let n = data.len() as f64;
            let coverage = (data.len() / period * period) as f64 / n;
            let leverage = period as f64 / n * coverage;
            1. / (1.
                - if model.windowed {
                    leverage * 0.5
                } else {
                    leverage
                })
        } else {
            1.
        };
        let [a, b, g] = model.coeffs;
        let result = match request {
            Request::Stat => match stat {
                1. => a,
                2. => b,
                3. => g,
                4. => {
                    let lag = 1;
                    let naive = data
                        .iter()
                        .skip(lag)
                        .zip(&data)
                        .map(|(x, y)| (x - y).abs())
                        .sum::<f64>()
                        / (data.len() - lag) as f64;
                    if naive == 0. {
                        return Err(fail(Error::DIV));
                    }
                    model.mae * correction / naive
                }
                5. => (model.smape * if model.windowed { correction } else { 1. }).min(2.),
                6. => model.mae * correction,
                7. => model.rmse * correction,
                _ => return Err(fail(Error::NUM)),
            },
            Request::Confidence => {
                use statrs::distribution::{ContinuousCDF, Normal};
                let confidence = option(3, 0.95)?;
                if confidence <= 0. || confidence >= 1. {
                    return Err(fail(Error::NUM));
                }
                let z = Normal::new(0., 1.)
                    .map_err(|_| fail(Error::NUM))?
                    .inverse_cdf((1. + confidence) / 2.);
                // Variance of future innovations for the additive state equations.
                let k = (horizon.ceil() - 1.).max(0.);
                let m = if period > 0 {
                    (k / period as f64).floor()
                } else {
                    0.
                };
                let variance = 1.
                    + k * a * a
                    + a * b * k * (k + 1.)
                    + b * b * k * (k + 1.) * (2. * k + 1.) / 6.
                    + m * g * (2. * a + g)
                    + b * g * period as f64 * m * (m + 1.);
                // Account for the fitted initial level, trend and seasonal phases.
                let observations = (data.len() - 1) as f64;
                let residual_df = if model.windowed {
                    observations
                } else {
                    (observations - (if period == 0 { 2 } else { period }) as f64).max(1.)
                };
                // For seasonal regression, approximate the uncertainty of the
                // initial phase means and slope by their average prediction
                // leverage. Smoothing reduces dependence on the initial fit.
                let leverage = model.phase_scatter.map_or(0., |scatter| {
                    (1. - a).powi(2)
                        * (period.max(1) as f64 / data.len() as f64
                            + (horizon + observations / 2.).powi(2) / scatter)
                });
                z * model.rmse * ((variance + leverage) * observations / residual_df).sqrt()
            }
            _ => {
                let phase = if period > 0 {
                    ((data.len() - 1) as f64 + horizon).rem_euclid(period as f64)
                } else {
                    0.
                };
                let index = phase.floor() as usize % model.season.len();
                let delta = model.season[(index + 1) % model.season.len()] - model.season[index];
                model.level + horizon * model.trend + model.season[index] + phase.fract() * delta
            }
        };
        if !result.is_finite() {
            return Err(fail(Error::NUM));
        }
        Ok(CalcResult::Number(result))
    }
}
// With fewer than three complete cycles, estimated phase offsets can
// mostly consist of noise. Leave two-phase cycles alone (only one
// independent contrast for estimating signal power). Shrink centered effects by their reliability,
// preserving the mean forecast. Explicit seasonal periods bypass this step.
fn shrink_phases(phases: &mut [f64], rmse: f64, n: usize) {
    if rmse <= 0. || phases.is_empty() {
        return;
    }
    let p = phases.len() as f64;
    let mean = phases.iter().sum::<f64>() / p;
    let energy = phases
        .iter()
        .map(|v| ((v - mean) / rmse).powi(2))
        .sum::<f64>()
        / p;
    let weight = 1. - (p / n as f64) / (energy + p / n as f64);
    for v in phases {
        *v = mean + weight * (*v - mean);
    }
}
#[cfg(test)]
#[test]
fn seasonal_shrinkage_preserves_mean_and_scale() {
    let mut a = [-2., 4., 7.];
    let mut b = a.map(|v| v * 10.);
    shrink_phases(&mut a, 5., 8);
    shrink_phases(&mut b, 50., 8);
    assert!((a.iter().sum::<f64>() - 9.).abs() < 1e-10 && a[0] > -2. && a[2] < 7.);
    for (v, w) in a.into_iter().zip(b) {
        assert!((v * 10. - w).abs() < 1e-10);
    }
}
#[derive(PartialEq)]
enum Request {
    Forecast,
    Period,
    Stat,
    Confidence,
}
struct Fit {
    level: f64,
    trend: f64,
    season: Vec<f64>,
    coeffs: [f64; 3],
    phase_scatter: Option<f64>,
    windowed: bool,
    rmse: f64,
    mae: f64,
    smape: f64,
}

// Compare first differences to remove linear trend. Bound the search for long inputs.
fn detect(y: &[f64]) -> usize {
    let differences = y.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>();
    let mean = differences.iter().sum::<f64>() / differences.len() as f64;
    let var = differences.iter().map(|d| (d - mean).powi(2)).sum::<f64>();
    if var <= f64::EPSILON * mean.powi(2) {
        return 0;
    }
    let mut best = 0;
    // Compare detrended cycles directly. Penalize long harmonics and short overlaps.
    // Sample evenly across long series instead of ignoring all longer periods.
    let mut score = 0.;
    let limit = (y.len() / 2).min(8760);
    let count = y.len() as f64;
    let mid = (count - 1.) / 2.;
    let avg = y.iter().map(|v| v - y[0]).sum::<f64>() / count;
    let slope = y
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f64 - mid) * (v - y[0]))
        .sum::<f64>()
        * 12.
        / (count * (count * count - 1.));
    let energy = y
        .iter()
        .enumerate()
        .map(|(i, v)| (v - y[0] - avg - slope * (i as f64 - mid)).powi(2))
        .sum::<f64>()
        / y.len() as f64;
    if energy <= f64::EPSILON * var / y.len() as f64 {
        return 0;
    }
    for lag in 2..=limit {
        let n = y.len() - lag;
        let samples = n.min(4_000_000 / limit);
        let (mut avg, mut m2) = (0., 0.);
        for k in 0..samples {
            let i = k * n / samples;
            let d = y[i + lag] - y[i];
            let delta = d - avg;
            avg += delta / (k + 1) as f64;
            m2 += delta * (d - avg);
        }
        // Use a separate acceptance threshold and ranking penalty. A longer
        // harmonic must explain materially more variance than its fundamental.
        let explained = 1. - m2 / (2. * samples as f64 * energy);
        let complexity = lag as f64 / n as f64;
        if explained - 0.08 * complexity <= 0.52 {
            continue;
        }
        let quality = explained - 0.25 * complexity;
        if quality > score + 1e-8 {
            score = quality;
            best = lag;
        }
    }
    // For short histories the lag test has little overlap. Compare additive
    // seasonal regressions to a straight line with the Bayesian information
    // criterion. Require two complete cycles and two residual degrees of
    // freedom. Never override strong cycles found above or explicit periods.
    if best == 0 && (5..=32).contains(&y.len()) {
        let mut criterion = 0.0;
        for lag in 2..=limit.min(y.len() - 3) {
            let (b, _) = phase_trend(y, lag);
            let mut residual = 0.;
            for phase in 0..lag {
                let mut mean = 0.;
                for (i, v) in y[phase..].iter().step_by(lag).enumerate() {
                    let value = (v - y[phase]) - b * (i * lag) as f64;
                    let delta = value - mean;
                    mean += delta / (i + 1) as f64;
                    residual += delta * (value - mean);
                }
            }
            let bic = count * (residual.max(f64::MIN_POSITIVE) / (count * energy)).ln()
                + (lag - 1) as f64 * count.ln();
            if bic < criterion {
                criterion = bic;
                best = lag;
            }
        }
    }
    best
}

fn phase_trend(y: &[f64], lag: usize) -> (f64, f64) {
    // Fit a common within-phase slope. Center each phase separately so a
    // partial last cycle contributes without giving early phases extra trend.
    let mut covariance = 0.;
    let mut scatter = 0.;
    for phase in 0..lag {
        let points = y.iter().enumerate().skip(phase).step_by(lag);
        let center = (points.len() - 1) as f64 * lag as f64 / 2.;
        for (k, v) in points {
            let dt = (k - phase) as f64 - center;
            covariance += dt * (v - y[phase]);
            scatter += dt * dt;
        }
    }
    (covariance / scatter, scatter)
}
fn fit(y: &[f64], period: usize) -> Fit {
    let lag = period.max(1);
    let initial_trend = if period == 0 {
        y[1] - y[0]
    } else {
        y.iter()
            .take(lag)
            .zip(y.iter().skip(lag))
            .map(|(a, b)| b - a)
            .sum::<f64>()
            / (lag * lag) as f64
    };
    let initial_level =
        y[..lag].iter().sum::<f64>() / lag as f64 - initial_trend * (lag - 1) as f64 / 2.;
    let base = (0..lag)
        .map(|i| y[i] - initial_level - initial_trend * i as f64)
        .collect::<Vec<_>>();
    let (mut slope, scatter) = phase_trend(y, lag);

    let intercepts = |slope: f64| {
        (0..lag)
            .map(|i| {
                let vals = y.iter().enumerate().skip(i).step_by(lag);
                let count = vals.len();
                vals.map(|(k, v)| v - slope * k as f64).sum::<f64>() / count as f64
            })
            .collect::<Vec<_>>()
    };
    // For short seasonal histories compare aligned changes only. Require
    // three cycles before taking the median of consecutive cycle slopes.
    if (4..=32).contains(&y.len()) && y.len() >= 3 * lag {
        let mut slopes = Vec::new();
        if period > 0 {
            slopes.extend(y.iter().zip(&y[lag..]).map(|(a, b)| (b - a) / lag as f64));
        } else {
            for (i, v) in y.iter().enumerate() {
                for (j, w) in y[..i].iter().enumerate() {
                    slopes.push((v - w) / (i - j) as f64);
                }
            }
        }
        slopes.sort_by(f64::total_cmp);
        let robust = (slopes[slopes.len() / 2] + slopes[(slopes.len() - 1) / 2]) / 2.;
        let loss = |b: f64| {
            let intercept = intercepts(b);
            y.iter()
                .enumerate()
                .skip(1)
                .fold((0., 0.), |(abs, sq), (i, v)| {
                    let e = v - (intercept[i % lag] + b * i as f64);
                    (abs + e.abs(), sq + e * e)
                })
        };
        let (abs, sq) = loss(slope);
        let (ra, rs) = loss(robust);
        if ra < abs && rs < sq {
            // With only four points both middle pair slopes may be driven by
            // the same observation. Pool the robust and least-squares slopes.
            slope = if period == 0 && y.len() == 4 {
                (robust + slope) * 0.5
            } else {
                robust
            };
        }
    }
    let phases = intercepts(slope);
    let level = phases.iter().sum::<f64>() / lag as f64;
    let seasonal = phases.iter().map(|v| v - level).collect::<Vec<_>>();
    // With two full cycles and a substantial unfinished third one, avoid
    // fitting the last observations twice (phase template and current level).
    // End the template at the last complete cycle. Detrend with a full
    // moving window, centering even periods between adjacent windows.
    let partial = period >= 4 && y.len() / lag == 2 && y.len() % lag > lag / 2;
    let seasonal = if partial {
        let mut sums = vec![0.; lag];
        let mut counts = vec![0; lag];
        let start = 3 * lag - y.len() - usize::from(lag % 2 == 1);
        let mut window = y[..lag].iter().sum::<f64>();
        for (j, i) in (start..2 * lag).enumerate() {
            let mut total = window;
            if lag % 2 == 0 {
                total += (y[j + lag] - y[j]) * 0.5;
            }
            sums[i % lag] += y[i] - total / lag as f64;
            counts[i % lag] += 1;
            if j + lag < y.len() {
                window += y[j + lag] - y[j];
            }
        }
        for (x, k) in sums.iter_mut().zip(counts) {
            *x /= k as f64;
        }
        let mean = sums.iter().sum::<f64>() / lag as f64;
        sums.iter_mut().for_each(|x| *x -= mean);
        sums
    } else {
        seasonal
    };
    let simulate = |[a, b, g]: [f64; 3], regression: bool, early: bool| {
        let (mut level, mut trend, mut season) = if early {
            (
                initial_level,
                slope,
                (0..lag)
                    .map(|i| y[i] - slope * i as f64 - initial_level)
                    .collect(),
            )
        } else if regression {
            (level, slope, seasonal.clone())
        } else {
            (initial_level, initial_trend, base.clone())
        };
        let (mut squared, mut absolute, mut symmetric) = (0., 0., 0.);
        for (i, &v) in y.iter().enumerate().skip(1) {
            let predicted = level + trend + season[i % lag];
            let error = v - predicted;
            level += trend + a * error;
            trend += b * error;
            season[i % lag] += g * error;
            squared += error * error;
            absolute += error.abs();
            let denom = v.abs() + predicted.abs();
            if denom > 0. {
                // Normalize each relative residual by the observations in its own phase.
                let count = (y.len() - i % lag).div_ceil(lag);
                let adjust = if regression && !partial && period > 0 && count > 1 {
                    if y.len() % lag == 0 {
                        count as f64 / (count - 1) as f64
                    } else {
                        // Unequal phase sizes give end points extra slope leverage.
                        // Use the diagonal of the within-phase regression hat matrix.
                        let center = (i % lag) as f64 + ((count - 1) * lag) as f64 * 0.5;
                        (1. - 1. / count as f64 - (i as f64 - center).powi(2) / scatter)
                            .max(1. / y.len() as f64)
                            .recip()
                    }
                } else {
                    1.
                };
                symmetric += 2. * error.abs() * adjust / denom
            }
        }
        let n = (y.len() - 1) as f64;
        Fit {
            level,
            trend,
            season,
            coeffs: [a, b, g],
            phase_scatter: regression.then_some(scatter),
            windowed: regression && partial,
            rmse: (squared / n).sqrt(),
            mae: absolute / n,
            smape: symmetric / n,
        }
    };
    let run = |c, r| simulate(c, r, false);
    let mut best = run([0.25, 0.05, if period > 0 { 0.1 } else { 0. }], false);
    if best.rmse == 0. {
        return best;
    }
    let mut regression = false;
    for params in [
        [0.001, 0., 0.],
        best.coeffs,
        [0.85, 0.15, 0.],
        [0.1, 0.01, if period > 0 { 0.8 } else { 0. }],
    ] {
        for init in [true, false] {
            let candidate = run(params, init);
            if candidate.rmse < best.rmse {
                best = candidate;
                regression = init;
            }
        }
    }
    for scale in [0.25, 0.1, 0.03, 0.01, 0.003, 0.001] {
        for _ in 0..3 {
            for i in 0..if period == 0 { 2 } else { 3 } {
                for direction in [-scale, scale] {
                    let mut params = best.coeffs;
                    params[i] += direction;
                    if params[0] < 0.001
                        || params[0] > 0.999
                        || params[1] < 0.
                        || params[1] > params[0]
                        || params[2] < 0.
                        || params[2] > 1. - params[0]
                    {
                        continue;
                    }
                    let trial = run(params, regression);
                    if trial.rmse < best.rmse {
                        best = trial
                    }
                }
            }
        }
    }
    // Prefer moderate smoothing if the optimized seasonal fit improves
    // RMSE by less than the approximate sampling uncertainty. Count
    // complete cycles, since errors within a cycle can be correlated.
    if period > 0 {
        let neutral = run([0.501, 0.001, 0.001], true);
        let df = (y.len() / period - 1) as f64;
        if neutral.rmse <= best.rmse * (1. + (2. * df).sqrt().recip()) {
            best = neutral;
        }
    }
    // Before a third full cycle, the unfinished phases have disproportionate
    // leverage on the regression slope. Blend it with the aligned change
    // between the two complete cycles, retaining the smoothed innovations.
    if period > 0
        && y.len() > 2 * lag
        && y.len() < 3 * lag
        && best.phase_scatter.is_some()
        && !best.windowed
    {
        // Rotate the trend around the sample midpoint, preserving the fitted
        // mean. Discount the first two cycles if the slopes disagree.
        let scale = initial_trend.abs().max(slope.abs());
        if scale > 0. {
            let x = initial_trend / scale;
            let z = slope / scale;
            // The geometric-to-arithmetic mean ratio tolerates noisy magnitudes
            // while smoothly rejecting flat or opposing slopes.
            let agreement = 2. * (x * z).max(0.).sqrt() / (x.abs() + z.abs());
            let delta = (initial_trend - slope) * agreement * lag as f64 / (y.len() - lag) as f64;
            best.trend += delta;
            best.level += delta * (y.len() - 1) as f64 / 2.;
        }
    }
    // When at least three complete cycles are available, average the
    // regression forecast with a first-cycle initialization. Decay the
    // latter's weight with the number of observations per phase. Keep
    // in-sample diagnostics and uncertainty on the fitted model.
    if period > 0 && y.len() >= 3 * period && best.phase_scatter.is_some() {
        let early = simulate(best.coeffs, true, true);
        // Reduce the influence of the first cycle when the seasonal signal
        // dominates the residuals. Compare RMSE with phase RMS / sqrt(period).
        let rms = (best.season.iter().map(|v| v * v).sum::<f64>()).sqrt() / period as f64;
        let weight =
            period as f64 / y.len() as f64 * if rms > best.rmse { best.rmse / rms } else { 1. };
        // The initial cycle supplies the phase estimates and the trend consumes
        // one more degree of freedom. Bound the level blend for very short series.
        // Phase and slope estimates still use the entire series.
        let level_weight = (weight / (1. - weight - 1. / y.len() as f64)).min(1.);
        best.level += level_weight * (early.level - best.level);
        best.trend += weight * (early.trend - best.trend);
        for (v, w) in best.season.iter_mut().zip(early.season) {
            *v += weight * (w - *v);
        }
    }
    best
}

fn calendar_axis(points: &[(f64, f64)], target: Option<f64>) -> Option<Vec<f64>> {
    use chrono::Datelike;
    let mut months = Vec::new();
    let mut day = None;
    let mut same_day = true;
    let mut month_end = true;
    for serial in points.iter().map(|p| p.0).chain(target) {
        if serial.fract() != 0. || serial < 61. {
            return None;
        }
        let date = crate::formatter::dates::from_excel_date(serial as i64).ok()?;
        if *day.get_or_insert(date.day()) != date.day() {
            same_day = false
        }
        month_end &= date.succ_opt()?.day() == 1;
        if !same_day && !month_end {
            return None;
        }
        let index = (date.year() * 12 + date.month0() as i32) as f64;
        if months.last().is_some_and(|last| *last >= index) {
            return None;
        }
        months.push(index);
    }
    Some(months)
}

#[cfg(test)]
mod calibration_tests {
    use super::*;

    #[test]
    fn partial_cycles_preserve_scale_and_phase() {
        for lag in 4..=12 {
            for n in (2 * lag + lag / 2 + 1)..3 * lag {
                let y = (0..n)
                    .map(|i| (100 + 2 * i + 10 * (i % lag)) as f64)
                    .collect::<Vec<_>>();
                let model = fit(&y, lag);
                let forecast = model.level + model.trend + model.season[n % lag];
                assert!((forecast - (100 + 2 * n + 10 * (n % lag)) as f64).abs() < 1e-7);
                let noisy = y
                    .iter()
                    .enumerate()
                    .map(|(i, v)| v + ((i * 3) % 7) as f64)
                    .collect::<Vec<_>>();
                let a = fit(&noisy, lag);
                let b = fit(&noisy.iter().map(|v| 2. * v - 50.).collect::<Vec<_>>(), lag);
                assert!((b.level - (2. * a.level - 50.)).abs() < 1e-6);
                assert!((b.rmse - 2. * a.rmse).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn short_cycle_trend_preserves_exact_series() {
        for lag in 2..=10 {
            let y = (0..2 * lag + 1)
                .map(|i| 50. + 3. * i as f64 + 7. * (i % lag) as f64)
                .collect::<Vec<_>>();
            let model = fit(&y, lag);
            assert!((model.trend - 3.).abs() < 1e-8);
            let noisy = y
                .iter()
                .enumerate()
                .map(|(i, &v)| v + (i % 3) as f64)
                .collect::<Vec<_>>();
            let a = fit(&noisy, lag);
            let b = fit(
                &noisy.iter().map(|v| v * 4. + 600.).collect::<Vec<_>>(),
                lag,
            );
            assert!((b.trend - 4. * a.trend).abs() < 1e-7);
        }
        assert!((fit(&[1., 3., 5., 7.], 0).trend - 2.).abs() < 1e-8);
    }

    #[test]
    fn short_series_selection_is_scale_independent() {
        let y = [12., 3., 11., 16., 21., 20.];
        assert_eq!(detect(&y), 2);
        assert_eq!(detect(&y.map(|v| v * 4. + 300.)), 2);
        assert_eq!(detect(&[1., 2., 3., 4., 5., 6.]), 0);
        assert_eq!(detect(&[1., 2., 1., 2., 1., 2.]), 2);
    }

    #[test]
    fn short_trend_resists_an_atypical_start() {
        let y = [10., 2., 4., 6., 8., 10.];
        let model = fit(&y, 0);
        assert!((model.trend - 2.).abs() < 0.1);
        let shifted = fit(&y.map(|v| 7. * v + 100.), 0);
        assert!((shifted.trend - 7. * model.trend).abs() < 1e-8);
        assert!((shifted.level - (7. * model.level + 100.)).abs() < 1e-8);
    }
}
