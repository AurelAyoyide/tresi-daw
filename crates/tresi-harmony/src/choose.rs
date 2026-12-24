//! Les choix tirés au hasard : la tonique, la suite d'accords, la gamme de la mélodie.

use tresi_core::convert::int;
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;
use tresi_session::harmony::ChordEvent;
use tresi_session::request::Amount;
use tresi_style::Style;
use tresi_style::record::{ChordPace, Progression};
use tresi_theory::pitch::{OCTAVE, PitchClass};
use tresi_theory::scale::ScaleId;

use crate::mood::leaned;

/// Une tonique, chacune des douze avec la même chance.
pub fn tonic(rng: &mut Rng) -> PitchClass {
    let draw = (rng.next_f64() * f64::from(OCTAVE)).floor();
    PitchClass::wrap(int(draw))
}

/// Une suite d'accords de la fiche, selon son poids penché par l'ambiance (par la gamme où elle se lit).
pub fn progression<'a>(rng: &mut Rng, style: &'a Style, ambiance: Amount) -> &'a Progression {
    let weights: Vec<f64> = style
        .progressions
        .iter()
        .map(|p| leaned(f64::from(p.weight), p.scale, ambiance))
        .collect();
    let index = pick_index(rng, &weights).unwrap_or(0);
    &style.progressions[index]
}

/// La durée des accords, tirée dans la fiche ; une mesure de mélodie si la fiche n'en dit rien.
pub fn pace(rng: &mut Rng, style: &Style) -> ChordPace {
    let weights: Vec<f64> = style.chord_pace.iter().map(|&(_, w)| f64::from(w)).collect();
    pick_index(rng, &weights).map_or(ChordPace::MelodyBar, |i| style.chord_pace[i].0)
}

/// La gamme de la mélodie : une couleur de la fiche qui contient toutes les notes des accords non empruntés, tirée
/// selon son poids penché par l'ambiance ; `fallback` si aucune ne convient.
pub fn melody_scale(
    rng: &mut Rng,
    style: &Style,
    ambiance: Amount,
    tonic: PitchClass,
    events: &[ChordEvent],
    fallback: ScaleId,
) -> ScaleId {
    let fits = |scale: ScaleId| {
        let classes = scale.scale().classes(tonic);
        events
            .iter()
            .filter(|e| !borrowed(e, fallback, tonic))
            .all(|e| e.chord.classes().iter().all(|c| classes.contains(c)))
    };
    let candidates: Vec<(ScaleId, f64)> = style
        .scales
        .iter()
        .filter(|&&(scale, _)| fits(scale))
        .map(|&(scale, weight)| (scale, leaned(f64::from(weight), scale, ambiance)))
        .collect();
    let weights: Vec<f64> = candidates.iter().map(|c| c.1).collect();
    pick_index(rng, &weights).map_or(fallback, |i| candidates[i].0)
}

/// Un accord qui sort de la gamme de la suite est un emprunt : il ne contraint pas la couleur de la mélodie.
fn borrowed(event: &ChordEvent, scale: ScaleId, tonic: PitchClass) -> bool {
    let classes = scale.scale().classes(tonic);
    !event.chord.classes().iter().all(|c| classes.contains(c))
}
