//! The time map of an offline stretch.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    reason = "frame positions convert between sample counts and f64 time maps"
)]

/// Piecewise-linear map from input frames to output frames, through the warp key frames.
/// Positions past either end follow the slope of the segment there.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OutputMap {
    points: Vec<(f64, f64)>,
}

impl OutputMap {
    pub(crate) fn new(input_frames: usize, time_ratio: f64, key_frames: &[(usize, usize)]) -> Self {
        let total_in = input_frames as f64;
        let total_out = (total_in * time_ratio).round();
        let mut points = vec![(0.0, 0.0)];
        for &(input, output) in key_frames {
            let point = (input as f64, output as f64);
            let after_last = points
                .last()
                .is_some_and(|last| point.0 > last.0 && point.1 > last.1);
            if after_last && point.0 < total_in && point.1 < total_out {
                points.push(point);
            }
        }
        points.push((total_in, total_out));
        Self { points }
    }

    /// Output frames in total.
    pub(crate) fn total(&self) -> usize {
        self.points.last().map_or(0, |last| last.1 as usize)
    }

    /// Output position of input frame `input`.
    pub(crate) fn at(&self, input: f64) -> f64 {
        Self::interpolate(&self.points, input, |point| point.0, |point| point.1)
    }

    /// Input position that lands on output frame `output`.
    pub(crate) fn input_at(&self, output: f64) -> f64 {
        Self::interpolate(&self.points, output, |point| point.1, |point| point.0)
    }

    fn interpolate(
        points: &[(f64, f64)],
        value: f64,
        from: impl Fn(&(f64, f64)) -> f64,
        to: impl Fn(&(f64, f64)) -> f64,
    ) -> f64 {
        let upper = points
            .partition_point(|point| from(point) <= value)
            .clamp(1, points.len().saturating_sub(1).max(1));
        let (Some(a), Some(b)) = (points.get(upper - 1), points.get(upper)) else {
            return value;
        };
        let span = from(b) - from(a);
        if span <= 0.0 {
            return to(a);
        }
        to(a) + (value - from(a)) / span * (to(b) - to(a))
    }
}

#[cfg(test)]
mod tests {
    use super::OutputMap;

    #[test]
    fn output_map_interpolates_through_key_frames_and_inverts() {
        let map = OutputMap::new(1_000, 2.0, &[(500, 600)]);
        assert_eq!(map.total(), 2_000);
        assert!((map.at(250.0) - 300.0).abs() < 1e-9);
        assert!((map.at(750.0) - 1_300.0).abs() < 1e-9);
        assert!((map.input_at(1_300.0) - 750.0).abs() < 1e-9);
        let plain = OutputMap::new(1_000, 1.5, &[]);
        assert!((plain.at(400.0) - 600.0).abs() < 1e-9);
    }
}
