//! Fade gain curves. Custom curves are drawn as points and joined by a monotone cubic
//! (Fritsch-Carlson PCHIP), so the curve never overshoots the points it passes through.
//! `app/src/lib/fades.ts` mirrors this file for drawing; keep the two in step.

use crate::project::{Fade, FadeCurve};

/// Points closer than this in time are treated as one.
pub const MIN_GAP: f64 = 1e-4;

/// A fade's gain curve ready to evaluate, with a custom curve's tangents worked out once.
#[derive(Debug, Clone, PartialEq)]
pub struct FadeShape {
    curve: FadeCurve,
    xs: Vec<f64>,
    ys: Vec<f64>,
    ds: Vec<f64>,
}

impl FadeShape {
    pub fn new(fade: &Fade) -> Self {
        let (xs, ys, ds) = if fade.curve == FadeCurve::Custom {
            let (xs, ys) = knots(&fade.points);
            let ds = tangents(&xs, &ys);
            (xs, ys, ds)
        } else {
            Default::default()
        };
        Self {
            curve: fade.curve,
            xs,
            ys,
            ds,
        }
    }

    /// Gain for position `t` in 0..=1 of a fade-in; a fade-out reads it from its silent end.
    pub fn gain(&self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        if self.curve != FadeCurve::Custom {
            return self.curve.gain(t);
        }
        let n = self.xs.len();
        let k = self.xs[1..n - 1].partition_point(|&x| x <= t);
        let (x0, x1) = (self.xs[k], self.xs[k + 1]);
        let h = x1 - x0;
        let s = (t - x0) / h;
        let (s2, s3) = (s * s, s * s * s);
        let y = (2.0 * s3 - 3.0 * s2 + 1.0) * self.ys[k]
            + (s3 - 2.0 * s2 + s) * h * self.ds[k]
            + (3.0 * s2 - 2.0 * s3) * self.ys[k + 1]
            + (s3 - s2) * h * self.ds[k + 1];
        y.clamp(0.0, 1.0)
    }
}

/// The knots of a custom curve: the inner points sorted and clamped, with points at the ends
/// or too close to a neighbour dropped, framed by (0, 0) and (1, 1).
pub fn knots(points: &[[f64; 2]]) -> (Vec<f64>, Vec<f64>) {
    let mut inner: Vec<[f64; 2]> = points
        .iter()
        .filter(|p| p[0].is_finite() && p[1].is_finite())
        .map(|p| [p[0], p[1].clamp(0.0, 1.0)])
        .filter(|p| p[0] >= MIN_GAP && p[0] <= 1.0 - MIN_GAP)
        .collect();
    inner.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (mut xs, mut ys) = (vec![0.0], vec![0.0]);
    for [x, y] in inner {
        if x - xs[xs.len() - 1] >= MIN_GAP {
            xs.push(x);
            ys.push(y);
        }
    }
    xs.push(1.0);
    ys.push(1.0);
    (xs, ys)
}

/// Fritsch-Carlson tangents: zero at a local extremum, otherwise a weighted harmonic mean of the
/// neighbouring slopes, with shape-preserving three-point estimates at the ends.
fn tangents(xs: &[f64], ys: &[f64]) -> Vec<f64> {
    let n = xs.len();
    let h: Vec<f64> = xs.windows(2).map(|w| w[1] - w[0]).collect();
    let d: Vec<f64> = (0..n - 1).map(|k| (ys[k + 1] - ys[k]) / h[k]).collect();
    if n == 2 {
        return vec![d[0], d[0]];
    }
    let mut m = vec![0.0; n];
    for k in 1..n - 1 {
        if d[k - 1] * d[k] > 0.0 {
            let w1 = 2.0 * h[k] + h[k - 1];
            let w2 = h[k] + 2.0 * h[k - 1];
            m[k] = (w1 + w2) / (w1 / d[k - 1] + w2 / d[k]);
        }
    }
    m[0] = end_tangent(h[0], h[1], d[0], d[1]);
    m[n - 1] = end_tangent(h[n - 2], h[n - 3], d[n - 2], d[n - 3]);
    m
}

fn end_tangent(h0: f64, h1: f64, d0: f64, d1: f64) -> f64 {
    let m = ((2.0 * h0 + h1) * d0 - h0 * d1) / (h0 + h1);
    if m * d0 <= 0.0 {
        0.0
    } else if d0 * d1 <= 0.0 && m.abs() > 3.0 * d0.abs() {
        3.0 * d0
    } else {
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRESETS: [FadeCurve; 8] = [
        FadeCurve::Linear,
        FadeCurve::EqualPower,
        FadeCurve::Exponential,
        FadeCurve::Logarithmic,
        FadeCurve::SCurve,
        FadeCurve::Cosine,
        FadeCurve::ExponentialSteep,
        FadeCurve::LogarithmicSteep,
    ];

    fn custom(points: &[[f64; 2]]) -> FadeShape {
        FadeShape::new(&Fade {
            length: 1000,
            curve: FadeCurve::Custom,
            points: points.to_vec(),
        })
    }

    fn samples(s: &FadeShape) -> Vec<f64> {
        (0..=1000).map(|i| s.gain(i as f64 / 1000.0)).collect()
    }

    #[test]
    fn every_curve_runs_from_silence_to_unity() {
        let mut shapes: Vec<FadeShape> = PRESETS
            .iter()
            .map(|&curve| {
                FadeShape::new(&Fade {
                    length: 1000,
                    curve,
                    points: Vec::new(),
                })
            })
            .collect();
        shapes.push(custom(&[]));
        shapes.push(custom(&[[0.3, 0.8], [0.6, 0.2]]));
        for s in &shapes {
            assert!(s.gain(0.0).abs() < 1e-12, "{s:?}");
            assert!((s.gain(1.0) - 1.0).abs() < 1e-12, "{s:?}");
            assert!(s.gain(-1.0).abs() < 1e-12 && (s.gain(2.0) - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn presets_are_monotonic() {
        for curve in PRESETS {
            let s = FadeShape::new(&Fade {
                length: 1000,
                curve,
                points: Vec::new(),
            });
            let g = samples(&s);
            assert!(g.windows(2).all(|w| w[1] >= w[0] - 1e-12), "{curve:?}");
        }
    }

    #[test]
    fn original_presets_are_unchanged() {
        use std::f64::consts::{FRAC_PI_2, PI};
        for i in 0..=20 {
            let t = i as f64 / 20.0;
            assert_eq!(FadeCurve::Linear.gain(t), t);
            assert_eq!(FadeCurve::EqualPower.gain(t), (t * FRAC_PI_2).sin());
            assert_eq!(FadeCurve::Exponential.gain(t), t * t);
            assert_eq!(FadeCurve::Logarithmic.gain(t), 1.0 - (1.0 - t) * (1.0 - t));
            assert_eq!(FadeCurve::SCurve.gain(t), (1.0 - (t * PI).cos()) / 2.0);
        }
    }

    #[test]
    fn equal_power_crossfade_keeps_constant_power() {
        for i in 0..=100 {
            let t = i as f64 / 100.0;
            let a = FadeCurve::EqualPower.gain(t);
            let b = FadeCurve::EqualPower.gain(1.0 - t);
            assert!((a * a + b * b - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn custom_curve_passes_through_its_points() {
        let s = custom(&[[0.25, 0.6], [0.5, 0.7], [0.8, 0.95]]);
        for [t, g] in [[0.25, 0.6], [0.5, 0.7], [0.8, 0.95]] {
            assert!((s.gain(t) - g).abs() < 1e-12);
        }
    }

    #[test]
    fn custom_curve_with_rising_points_rises_without_overshoot() {
        let s = custom(&[[0.1, 0.5], [0.15, 0.9], [0.7, 0.92], [0.9, 0.99]]);
        let g = samples(&s);
        assert!(g.windows(2).all(|w| w[1] >= w[0] - 1e-12));
        assert!(g.iter().all(|&v| (0.0..=1.0).contains(&v)));
        // Flat stretches stay flat: no bulge above the plateau between close values.
        let plateau = (150..=700).map(|i| g[i]).fold(0.0, f64::max);
        assert!(plateau <= 0.92 + 1e-12);
    }

    #[test]
    fn custom_curve_never_leaves_the_range_of_its_neighbours() {
        let s = custom(&[[0.2, 1.0], [0.4, 0.0], [0.6, 1.0], [0.8, 0.0]]);
        for (i, g) in samples(&s).iter().enumerate() {
            assert!((0.0..=1.0).contains(g), "{i} {g}");
        }
    }

    #[test]
    fn knots_are_cleaned() {
        let (xs, ys) = knots(&[
            [0.5, 1.4],
            [0.2, 0.3],
            [0.0, 0.5],
            [0.20001, 0.9],
            [1.0, 0.1],
            [f64::NAN, 0.5],
        ]);
        assert_eq!(xs, vec![0.0, 0.2, 0.5, 1.0]);
        assert_eq!(ys, vec![0.0, 0.3, 1.0, 1.0]);
    }

    #[test]
    fn custom_without_points_is_linear() {
        let s = custom(&[]);
        for i in 0..=10 {
            let t = i as f64 / 10.0;
            assert!((s.gain(t) - t).abs() < 1e-12);
        }
    }
}
