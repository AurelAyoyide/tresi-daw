//! Le hood trap 4 : le rebond du hood trap 3, plus deux choses que le genre ajoute autour de la batterie
//! (`docs/rythmes/HOOD-TRAP.md`). Un roulement de snare rare et court, en fin de phrase : les boucles de `JSewell`
//! n'en ont pas, mais son pack vend un « Snare Roll FX » et le kit de `JayStacks` en joue. Et une piste d'effets : un
//! impact sur le 1 de la boucle, parfois un second au milieu, là où le pack place ses impacts et ses vox. Les deux
//! fréquences sont des choix, pas des mesures.

use tresi_core::rng::Rng;

use super::bounce::{self, Bounce};
use super::roll;
use super::v3::{hits, soft_three};
use crate::draft::{Draft, sort_by_step};
use crate::note::TrackKey;
use crate::settings::Settings;
use crate::styles::common::{chance, stream, vel};

/// Pas d'une mesure.
const BAR: f64 = 16.0;

/// Un roulement court de snare à la fin de la mesure `bar` (0 à 7) : des triples croches sur les deux derniers pas,
/// parfois sur les quatre. Il remplace les coups de snare qui s'y trouvaient.
fn roll_at(rng: &mut Rng, snare: &mut Vec<Draft>, bar: i32) {
    let span = if chance(rng, 0.3) { 4.0 } else { 2.0 };
    let end = f64::from(bar + 1) * BAR;
    let start = end - span;
    snare.retain(|n| n.step < start || n.step >= end);
    snare.extend(roll::hits(rng, start, span, 0.5));
    sort_by_step(snare);
}

/// Les roulements d'une boucle : à la fin de la 8e mesure dans une boucle sur quatre, de la 4e dans une sur dix.
fn rolls(rng: &mut Rng, snare: &mut Vec<Draft>) {
    if chance(rng, 0.25) {
        roll_at(rng, snare, 7);
    }
    if chance(rng, 0.1) {
        roll_at(rng, snare, 3);
    }
}

/// Les impacts : sur le 1 de la boucle, et sur le 1 de la 5e mesure dans une boucle sur deux.
fn effects(rng: &mut Rng) -> Vec<Draft> {
    let mut out = vec![Draft::hit(0.0, vel(rng, 100, 116))];
    if chance(rng, 0.5) {
        out.push(Draft::hit(4.0 * BAR, vel(rng, 92, 110)));
    }
    out
}

/// Les cinq pistes du hood trap 4.
pub fn tracks(settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x4834);
    let (mut rk, mut rb, mut rs, mut rc, mut rf) = (rng(0x4b48), rng(0x4248), rng(0x5348), rng(0x4348), rng(0x4648));
    let Bounce { kicks, bass } = bounce::generate(&mut rk, &mut rb, e, settings.root());
    let mut snare = hits(&mut rs, &kicks, (108, 124), (72, 100));
    rolls(&mut rs, &mut snare);
    vec![
        (TrackKey::Kick, hits(&mut rk, &kicks, (112, 127), (84, 108))),
        (TrackKey::Snare, snare),
        (TrackKey::Clap, soft_three(&mut rc)),
        (TrackKey::Perc, effects(&mut rf)),
        (TrackKey::Bass808, bass),
    ]
}
