//! La zone idéale d'une mesure : 1 dedans, puis une pente jusqu'à 0 aux bornes de ce qui reste acceptable.

/// Une zone idéale : `best` est la plage parfaite, `bounds` celle au-delà de laquelle la note tombe à 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sweet {
    /// La plage parfaite, bornes comprises.
    pub best: (f64, f64),
    /// Les valeurs où la note tombe à 0.
    pub bounds: (f64, f64),
}

impl Sweet {
    /// La note de `value` : 1 dans la plage parfaite, une pente linéaire jusqu'à 0 aux bornes, 0 au-delà.
    #[must_use]
    pub fn of(self, value: f64) -> f64 {
        let ((low, high), (floor, ceiling)) = (self.best, self.bounds);
        if value < low {
            ramp(value, floor, low)
        } else if value > high {
            ramp(value, ceiling, high)
        } else {
            1.0
        }
    }
}

/// De 0 en `zero` à 1 en `one`, borné entre 0 et 1.
fn ramp(value: f64, zero: f64, one: f64) -> f64 {
    if (one - zero).abs() < f64::EPSILON {
        return 0.0;
    }
    ((value - zero) / (one - zero)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::Sweet;

    #[test]
    fn inside_is_perfect_and_the_slopes_fall_to_zero() {
        let s = Sweet {
            best: (4.0, 8.0),
            bounds: (2.0, 12.0),
        };
        let notes: Vec<f64> = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0, 12.0, 20.0]
            .map(|v| s.of(v))
            .to_vec();
        assert_eq!(notes, vec![0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 0.5, 0.0, 0.0]);
    }
}
