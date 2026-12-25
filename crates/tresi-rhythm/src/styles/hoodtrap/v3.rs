//! Le hood trap 3, mesuré sur les 6 boucles audio « Hoodtrapper Drum Loop » de `JSewell` Beats (158 à 167 BPM,
//! `docs/rythmes/HOOD-TRAP.md`) : toute la batterie frappe ensemble, seulement sur le rebond. Le kick, la 808 et la
//! snare se superposent en un seul coup ; pas de charleston, pas de roulement, pas de note fantôme. Dans deux boucles
//! sur six, un coup doux tombe sur le 3 des mesures impaires.

use tresi_core::rng::Rng;

use super::bounce::{self, Bounce};
use crate::draft::Draft;
use crate::note::TrackKey;
use crate::settings::Settings;
use crate::styles::common::{BARS, CLAP, chance, stream, vel};

/// Le coup qui ouvre une mesure, ou celui du rebond de base (0, 6, 12, puis 4, 10) : les autres coups d'une figure
/// sont des ajouts, joués plus doux dans les boucles du kit.
fn on_bounce(step: i32) -> bool {
    let bar_step = step % 16;
    if (step / 16) % 2 == 0 {
        [0, 6, 12].contains(&bar_step)
    } else {
        [4, 10].contains(&bar_step)
    }
}

/// Les coups d'une piste qui suit le rebond : forts sur le rebond, plus doux sur les ajouts.
pub(super) fn hits(rng: &mut Rng, steps: &[i32], loud: (i32, i32), soft: (i32, i32)) -> Vec<Draft> {
    steps
        .iter()
        .map(|&s| {
            let (lo, hi) = if on_bounce(s) { loud } else { soft };
            Draft::hit(f64::from(s), vel(rng, lo, hi))
        })
        .collect()
}

/// Le coup doux sur le 3 des mesures impaires, dans une boucle sur trois (2 boucles du kit sur 6).
pub(super) fn soft_three(rng: &mut Rng) -> Vec<Draft> {
    if !chance(rng, 1.0 / 3.0) {
        return Vec::new();
    }
    (0..BARS)
        .step_by(2)
        .map(|bar| Draft::hit(f64::from(bar * 16 + CLAP), vel(rng, 48, 72)))
        .collect()
}

/// Les quatre pistes du hood trap 3.
pub fn tracks(settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x4833);
    let (mut rk, mut rb, mut rs, mut rc) = (rng(0x4b48), rng(0x4248), rng(0x5348), rng(0x4348));
    let Bounce { kicks, bass } = bounce::generate(&mut rk, &mut rb, e, settings.root());
    vec![
        (TrackKey::Kick, hits(&mut rk, &kicks, (112, 127), (84, 108))),
        (TrackKey::Snare, hits(&mut rs, &kicks, (108, 124), (72, 100))),
        (TrackKey::Clap, soft_three(&mut rc)),
        (TrackKey::Bass808, bass),
    ]
}
