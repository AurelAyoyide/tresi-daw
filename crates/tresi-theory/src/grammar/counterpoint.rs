//! Les règles de conduite des voix de l'harmonie classique, que les arrangeurs suivent encore dans les accords tenus.
//!
//! - deux voix ne vont pas en quintes ou en octaves parallèles (dans le même sens) : elles perdent leur indépendance,
//!   l'accord sonne creux ; les quintes par mouvement contraire, tolérées en arrangement, ne sont pas comptées ;
//! - la sensible monte vers la tonique quand la dominante se résout.

use crate::pitch::{OCTAVE, Pitch, PitchClass};

/// Le sens d'un mouvement : −1, 0 ou 1.
fn direction(from: Pitch, to: Pitch) -> i8 {
    match to.cmp(&from) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// Les paires de voix (rangées du grave à l'aigu) qui vont en quintes ou en octaves parallèles de `previous` à
/// `next`. Vide si les deux accords n'ont pas le même nombre de voix.
#[must_use]
pub fn parallel_perfects(previous: &[Pitch], next: &[Pitch]) -> Vec<(usize, usize)> {
    let (mut a, mut b) = (previous.to_vec(), next.to_vec());
    a.sort_unstable();
    b.sort_unstable();
    if a.len() != b.len() {
        return Vec::new();
    }
    let interval = |low: Pitch, high: Pitch| high.distance(low) % OCTAVE;
    let mut pairs = Vec::new();
    for low in 0..a.len() {
        for high in low + 1..a.len() {
            let before = interval(a[low], a[high]);
            let moved = direction(a[low], b[low]);
            let perfect = matches!(before, 0 | 7) && before == interval(b[low], b[high]);
            if perfect && moved != 0 && moved == direction(a[high], b[high]) {
                pairs.push((low, high));
            }
        }
    }
    pairs
}

/// Vrai si chaque sensible de `previous` (la note un demi-ton sous `tonic`) monte d'un demi-ton dans `next`, voix
/// par voix. Rien si `previous` n'a pas de sensible ou si les deux accords n'ont pas le même nombre de voix.
#[must_use]
pub fn leading_tone_resolves(previous: &[Pitch], next: &[Pitch], tonic: PitchClass) -> Option<bool> {
    let (mut a, mut b) = (previous.to_vec(), next.to_vec());
    a.sort_unstable();
    b.sort_unstable();
    let leading = tonic.transpose(-1);
    let voices: Vec<usize> = (0..a.len()).filter(|&i| a[i].class() == leading).collect();
    if voices.is_empty() || a.len() != b.len() {
        return None;
    }
    Some(voices.iter().all(|&i| a[i].transpose(1) == Some(b[i])))
}
