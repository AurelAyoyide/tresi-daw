//! Les numéros de version qu'un style accepte.

/// Les numéros de version, sans celui qui ne joue rien (`Style::hole`), jusqu'à `newest` compris.
pub const fn numbers(hole: u32, newest: u32) -> &'static [u32] {
    let all: &'static [u32] = match hole {
        3 => &[1, 2, 4, 5, 6, 7, 8, 9],
        5 => &[1, 2, 3, 4, 6, 7, 8, 9],
        8 => &[1, 2, 3, 4, 5, 6, 7, 9],
        _ => &[1, 2, 3, 4, 5, 6, 7, 8, 9],
    };
    let missing = if 0 < hole && hole <= newest { 1 } else { 0 };
    all.split_at((newest - missing) as usize).0
}

#[cfg(test)]
mod tests {
    use super::numbers;

    #[test]
    fn a_number_that_plays_nothing_is_never_read() {
        assert_eq!(numbers(0, 3), [1, 2, 3]);
        assert_eq!(numbers(3, 2), [1, 2]);
        assert_eq!(numbers(3, 5), [1, 2, 4, 5]);
        assert_eq!(numbers(5, 4), [1, 2, 3, 4]);
        assert_eq!(numbers(5, 7), [1, 2, 3, 4, 6, 7]);
        assert_eq!(numbers(8, 9), [1, 2, 3, 4, 5, 6, 7, 9]);
    }
}
