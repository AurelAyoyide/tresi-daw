//! La mélodie et la batterie, dans un sens ou dans l'autre (`Request::start`).
//!
//! - **La batterie d'abord** : la boucle du code de rythme est jouée telle quelle, puis la mélodie l'entend
//!   (elle s'appuie sur les kicks et laisse la place aux snares, [`crate::lead::grid::loop_weights`]).
//! - **La mélodie d'abord** : la mélodie s'écrit seule, puis la batterie qui va le mieux avec elle est choisie parmi
//!   [`DRUM_CANDIDATES`] boucles du même style, du même tempo et du même groove : celle dont les kicks tombent le plus
//!   avec ses attaques et les snares le moins. Le moteur de rythme ne change pas : chaque boucle candidate est celle
//!   d'un vrai code, que [`Rhythm::seed`] donne.
//!
//! Les deux sens jugent l'accord avec la même règle ([`fit`]) ; ses poids sont une convention d'arrangement, pas
//! encore mesurée : **pas finie**.

use tresi_core::convert::narrow;
use tresi_core::rng::mix_seed;
use tresi_core::time::STEP_TICKS;
use tresi_rhythm::{Rhythm, RhythmCode, Settings, generate};
use tresi_session::drums::Drums;
use tresi_session::error::SessionError;
use tresi_session::harmony::Harmony;
use tresi_session::layer::Layer;
use tresi_session::request::{Request, StartFrom};
use tresi_style::Style;
use tresi_theory::scale::ScaleId;

use crate::lead::lead;

/// Le nombre de batteries essayées sous une mélodie écrite d'abord (celle du code comprise).
pub const DRUM_CANDIDATES: u32 = 8;

/// Le sel des graines des batteries candidates.
const DRUM_SALT: u32 = 0x4452_554d;

/// Combien `drums` va avec `lead` : par attaque de la mélodie, un point si un kick frappe au même pas, un point de
/// moins si c'est une snare ou un clap ; divisé par le nombre d'attaques (0 sans attaque).
#[must_use]
pub fn fit(drums: &Drums, lead: &Layer) -> f64 {
    let notes = lead.notes();
    if notes.is_empty() {
        return 0.0;
    }
    let total: i32 = notes
        .iter()
        .map(|n| {
            let step = (n.start + STEP_TICKS / 2) / STEP_TICKS;
            let kick = i32::from(drums.kicks_in(step, step + 1) > 0);
            let snare = i32::from(drums.snares_in(step, step + 1) > 0);
            kick - snare
        })
        .sum();
    f64::from(total) / f64::from(narrow::<u32, usize>(notes.len()))
}

/// La batterie qui va le mieux avec `lead` : la boucle de `code` ou l'une des autres graines tirées de la sienne,
/// parmi celles qui gardent le groove de `code` (la mélodie est écrite dessus) ; à égalité, la boucle de `code`.
#[must_use]
pub fn drums_for(code: &RhythmCode, lead: &Layer) -> Rhythm {
    let base = generate(code);
    let mut best = (fit(&base.drums(), lead), base);
    for i in 1..DRUM_CANDIDATES {
        let settings = Settings {
            seed: mix_seed(code.settings.seed, DRUM_SALT.wrapping_add(i)),
            ..code.settings
        };
        let rhythm = generate(&RhythmCode { settings, ..*code });
        if rhythm.groove != best.1.groove {
            continue;
        }
        let score = fit(&rhythm.drums(), lead);
        if score > best.0 {
            best = (score, rhythm);
        }
    }
    best.1
}

/// La batterie et la mélodie principale de `request`, dans l'ordre qu'elle demande. `code` donne le style, le tempo
/// et l'Énergie de la batterie ; `harmony` et `melody_scale` sont écrits sur le groove de sa boucle.
///
/// # Errors
///
/// Comme [`lead`].
pub fn pair(
    style: &Style,
    request: &Request,
    code: &RhythmCode,
    harmony: &Harmony,
    melody_scale: ScaleId,
) -> Result<(Rhythm, Layer), SessionError> {
    let groove = generate(code).groove;
    match request.start {
        StartFrom::Rhythm => {
            let rhythm = generate(code);
            let melody = lead(style, request, groove, &rhythm.drums(), harmony, melody_scale)?;
            Ok((rhythm, melody))
        }
        StartFrom::Melody => {
            let melody = lead(style, request, groove, &Drums::none(), harmony, melody_scale)?;
            Ok((drums_for(code, &melody), melody))
        }
    }
}
