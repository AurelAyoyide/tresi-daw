//! Les nombres du JavaScript : tout est en `f64`.

/// `Math.round` : l'entier le plus proche, une égalité allant vers +∞ (`2.5` donne 3, `-2.5` donne −2).
///
/// `f64::round` de Rust envoie les égalités loin de zéro (`-2.5` donne −3) : il ne faut jamais l'utiliser ici.
#[must_use]
pub fn round(x: f64) -> f64 {
    let floor = x.floor();
    // `x - floor` est exact pour tout f64 fini : pas d'erreur d'arrondi comme avec `(x + 0.5).floor()`.
    if x - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// [`round`] converti en `i32` (les valeurs du moteur sont petites : vélocités, ticks, hauteurs).
#[must_use]
pub fn round_i32(x: f64) -> i32 {
    round(x) as i32
}

/// `Math.max(lo, Math.min(hi, x))`.
#[must_use]
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    lo.max(hi.min(x))
}

/// `x || 1` du JavaScript pour un nombre : 0 devient 1.
#[must_use]
pub fn or_one(x: f64) -> f64 {
    if x == 0.0 { 1.0 } else { x }
}

#[cfg(test)]
mod tests {
    use super::{clamp, or_one, round};

    #[test]
    fn ties_go_up_like_math_round() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(-3.5), -3.0);
        assert_eq!(round(-0.5), 0.0);
        assert_eq!(round(0.499_999_999_999_999_94), 0.0);
        assert_eq!(round(1.499_999_999_999_999_8), 1.0);
        assert_eq!(round(4_503_599_627_370_497.0), 4_503_599_627_370_497.0);
    }

    #[test]
    fn clamp_and_or_one() {
        assert_eq!(clamp(5.0, 1.0, 4.0), 4.0);
        assert_eq!(clamp(-1.0, 1.0, 4.0), 1.0);
        assert_eq!(or_one(0.0), 1.0);
        assert_eq!(or_one(0.5), 0.5);
    }
}
