//! Le temps du moteur : 480 ticks par noire, une grille de doubles croches.

/// Ticks par noire de tous les fichiers MIDI de Tresi.
pub const PPQ: u32 = 480;
/// Ticks par pas de la grille (une double croche).
pub const STEP_TICKS: u32 = PPQ / 4;
/// Pas par mesure de 4/4.
pub const STEPS_PER_BAR: u32 = 16;
/// Le temps d'un glissé de basse, de la note d'avant à la note écrite.
pub const GLIDE_TICKS: u32 = 90;
/// Hauteur des sons d'un coup : C5 (60), comme les kits pour FL Studio (le son joue à sa hauteur).
pub const ONE_SHOT_NOTE: i32 = 60;

/// Le tick d'un pas (fractionnaire pour les triolets et les roulements), arrondi par [`crate::num::round_half_up`].
#[must_use]
pub fn step_to_tick(step: f64) -> u32 {
    crate::convert::tick(crate::num::round_half_up(step * f64::from(STEP_TICKS)))
}

/// Vrai si deux positions en pas sont la même.
///
/// Une comparaison exacte est juste ici : les pas sont des entiers, des moitiés, des tiers ou des quarts, toujours
/// obtenus par les mêmes calculs ; une tolérance ferait se confondre deux coups de roulement voisins.
#[must_use]
#[expect(clippy::float_cmp, reason = "pas calculés de façon identique, voir la doc")]
pub fn same_step(a: f64, b: f64) -> bool {
    a == b
}

#[cfg(test)]
mod tests {
    use super::step_to_tick;

    #[test]
    fn fractional_steps() {
        assert_eq!(step_to_tick(1.0), 120);
        assert_eq!(step_to_tick(1.0 / 3.0), 40);
        assert_eq!(step_to_tick(0.5), 60);
    }
}
