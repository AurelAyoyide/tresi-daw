//! Les reprises transposées, comparées aux kits (`docs/mesures/MELODIES-REPRISES.md`) : une phrase de même rythme
//! dont toutes les notes bougent d'un même nombre de degrés se trouve dans 6 mélodies de trap sur 100 et 2 de UK drill
//! sur 27. Avant la reprise transposée, le moteur en écrivait dans 1 % de ses mélodies de trap et aucune de UK drill ;
//! le 2026-12-24, 7 % et 7 %.

mod common;

use common::{Case, phrased, top_line};
use tresi_style::StyleId;

/// Vrai si deux phrases de la ligne du dessus ont le même rythme et des notes toutes décalées d'un même nombre de
/// degrés de la gamme, sans être les mêmes.
fn transposed(c: &Case, a: &[(u32, u8)], b: &[(u32, u8)]) -> bool {
    let rhythm = |p: &[(u32, u8)]| p.iter().map(|n| n.0).collect::<Vec<_>>();
    if a.len() < 3 || rhythm(a) != rhythm(b) || a == b {
        return false;
    }
    let scale: Vec<u8> = c
        .plan
        .melody_scale
        .scale()
        .classes(c.plan.harmony.tonic())
        .iter()
        .map(tresi_theory::pitch::PitchClass::value)
        .collect();
    let degree = |pitch: u8| -> Option<i32> {
        let octave = i32::from(pitch / 12);
        let index = scale.iter().position(|&pc| pc == pitch % 12)?;
        Some(octave * i32::try_from(scale.len()).expect("petit") + i32::try_from(index).expect("petit"))
    };
    let shifts: Option<Vec<i32>> = a
        .iter()
        .zip(b)
        .map(|(x, y)| Some(degree(y.1)? - degree(x.1)?))
        .collect();
    shifts.is_some_and(|s| s[0] != 0 && s.iter().all(|&d| d == s[0]))
}

fn share(id: StyleId) -> f64 {
    let all: Vec<Case> = phrased(50, 300)
        .into_iter()
        .filter(|c| c.style.name == id.style().name)
        .collect();
    let with = all
        .iter()
        .filter(|c| {
            let (_, phrases) = top_line(c);
            (0..phrases.len()).any(|i| (i + 1..phrases.len()).any(|j| transposed(c, &phrases[i], &phrases[j])))
        })
        .count();
    100.0 * f64::from(u32::try_from(with).expect("petit")) / f64::from(u32::try_from(all.len()).expect("petit"))
}

#[test]
fn a_few_melodies_replay_a_phrase_transposed_as_in_the_kits() {
    for (id, low, high) in [(StyleId::Trap, 3.0, 12.0), (StyleId::UkDrill, 3.0, 12.0)] {
        let got = share(id);
        assert!(
            (low..=high).contains(&got),
            "{id:?} : {got:.0} % des mélodies ont une reprise transposée"
        );
    }
}
