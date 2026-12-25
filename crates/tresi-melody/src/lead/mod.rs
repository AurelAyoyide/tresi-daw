//! La mélodie principale.
//!
//! Elle s'écrit comme une topline : une accroche, sa réponse, l'accroche qui revient, une fin qui conclut, selon la
//! forme tirée dans la fiche du style. Sa vitesse vient du ressenti mesuré du style (attaques par seconde, part de
//! notes piquées), sur une grille deux fois plus lente en mi-vitesse ; l'Énergie la pousse ou la retient.
//!
//! Elle est écrite plusieurs fois, avec des hasards différents, et la version la mieux notée est gardée (le tri de
//! candidats) : plus de mouvement par degrés, un vrai sommet, assez de notes différentes.

pub mod form;
pub mod grid;
mod notes;
mod ostinato;
pub mod pitch;
mod replay;
pub mod rhythm;
mod run;
pub mod shape;
pub mod tension;
mod write;

use tresi_checks::feel::Feel;
use tresi_checks::score::score;
use tresi_core::rng::{Rng, mix_seed};
use tresi_core::weights::pick_index;
use tresi_session::drums::Drums;
use tresi_session::error::SessionError;
use tresi_session::groove::Groove;
use tresi_session::harmony::Harmony;
use tresi_session::layer::{Layer, Role};
use tresi_session::request::Request;
use tresi_style::Style;
use tresi_style::record::PhraseForm;
use tresi_theory::pitch::Pitch;
use tresi_theory::scale::ScaleId;

use self::grid::Grid;
use self::pitch::Palette;

/// Ce qui ne change pas d'une phrase à l'autre.
struct Context<'a> {
    style: &'a Style,
    request: &'a Request,
    groove: Groove,
    harmony: &'a Harmony,
    grid: Grid,
    weights: Vec<f64>,
    palette: Palette,
    /// Vrai si la mélodie est jouée en arrière du temps : tiré une fois de la demande, pas de chaque version, pour que
    /// le tri ne choisisse pas entre une version en arrière et une version à l'heure.
    laid_back: bool,
}

/// Le nombre de versions écrites avant d'en garder une.
pub const CANDIDATES: u32 = 8;

/// Le sel des versions : la première est écrite avec la graine de la demande, la version `i` avec cette graine
/// mêlée à `CANDIDATE_SALT + i`.
const CANDIDATE_SALT: u32 = 0x4341_4e44;

/// La mélodie principale de `request` dans `style`, sur `harmony`, dans la gamme `melody_scale`, avec la batterie
/// `drums` (elle s'appuie un peu sur ses kicks ; [`Drums::none`] l'écrit seule) : la mieux notée de
/// [`CANDIDATES`] versions (à égalité, la première), notées par [`tresi_checks::score`] face au ressenti du style.
/// Une mélodie rapide (l'ostinato de UK drill, à la part de la fiche) s'écrit seule, sans tri : le tri juge le
/// ressenti d'une mélodie lente. Toutes les versions ont la forme que tire la graine de la demande : les formes sont mesurées sur les vrais kits,
/// et le tri, qui préfère une mélodie qui monte vers un sommet, écartait les boucles qui reprennent leur phrase.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si le style n'a pas de mélodie principale, ou si son registre ne contient aucune
/// note de la gamme.
pub fn lead(
    style: &Style,
    request: &Request,
    groove: Groove,
    drums: &Drums,
    harmony: &Harmony,
    melody_scale: ScaleId,
) -> Result<Layer, SessionError> {
    let input = Input {
        style,
        groove,
        drums,
        harmony,
        melody_scale,
        laid_back: notes::laid_back(style, request),
    };
    if ostinato::wanted(style, request) {
        return written(&input, request, None);
    }
    let (target, form) = (target(style, request), form(style, request));
    let mut best: Option<(f64, Layer)> = None;
    for i in 0..CANDIDATES {
        let version = Request {
            seed: if i == 0 {
                request.seed
            } else {
                mix_seed(request.seed, CANDIDATE_SALT.wrapping_add(i))
            },
            ..request.clone()
        };
        let layer = written(&input, &version, Some(form))?;
        let total = score(&layer, groove, target).total;
        if best.as_ref().is_none_or(|(b, _)| total > *b) {
            best = Some((total, layer));
        }
    }
    best.map(|(_, layer)| layer).ok_or(SessionError::InvalidNote)
}

/// Le ressenti visé par la mélodie du style à l'Énergie de `request`, tel que [`tresi_checks`] le compare : celui
/// de la fiche, pressé ou retenu par l'Énergie comme l'écriture le fait.
#[must_use]
pub fn target(style: &Style, request: &Request) -> Feel {
    let (m, lean) = (&style.melody, (f64::from(request.energy.get()) - 50.0) / 50.0);
    let pace = 1.0 + write::ENERGY_PACE * lean;
    Feel {
        attacks_per_second: m.attacks_per_second * pace,
        median_seconds: m.median_seconds / pace,
        short_percent: (f64::from(m.short_percent) + 100.0 * write::ENERGY_STACCATO * lean).clamp(0.0, 100.0),
        long_percent: f64::from(m.long_percent),
    }
}

/// Vrai si la mélodie principale de `request` est la mélodie rapide (l'ostinato de UK drill) plutôt qu'une mélodie
/// en phrases.
#[must_use]
pub fn fast(style: &Style, request: &Request) -> bool {
    ostinato::wanted(style, request)
}

/// Une version de la mélodie principale, sans tri : celle que la graine de `request` écrit.
///
/// # Errors
///
/// Comme [`lead`].
pub fn draft(
    style: &Style,
    request: &Request,
    groove: Groove,
    drums: &Drums,
    harmony: &Harmony,
    melody_scale: ScaleId,
) -> Result<Layer, SessionError> {
    let plan = (!ostinato::wanted(style, request)).then(|| form(style, request));
    let input = Input {
        style,
        groove,
        drums,
        harmony,
        melody_scale,
        laid_back: notes::laid_back(style, request),
    };
    written(&input, request, plan)
}

/// Ce que chaque version de la mélodie lit, la demande mise à part.
#[derive(Clone, Copy)]
struct Input<'a> {
    style: &'a Style,
    groove: Groove,
    drums: &'a Drums,
    harmony: &'a Harmony,
    melody_scale: ScaleId,
    laid_back: bool,
}

/// La version de la mélodie que la graine de `request` écrit dans la forme `form`, ou la mélodie rapide sans forme.
fn written(input: &Input<'_>, request: &Request, form: Option<PhraseForm>) -> Result<Layer, SessionError> {
    let Input {
        style,
        groove,
        drums,
        harmony,
        melody_scale,
        laid_back,
    } = *input;
    let spec = style
        .roles
        .iter()
        .find(|r| r.role == Role::Lead)
        .ok_or(SessionError::InvalidNote)?;
    let (low, high) = (Pitch::new(spec.register.min), Pitch::new(spec.register.max));
    let (low, high) = low.zip(high).ok_or(SessionError::InvalidNote)?;
    let pool = melody_scale.scale().pitches_between(harmony.tonic(), low, high);
    if pool.len() < 3 {
        return Err(SessionError::InvalidNote);
    }
    let grid = Grid::of(groove, &style.melody);
    let weights = grid::loop_weights(&grid::weights(style.phrasing.pulse, grid.bar_cells), grid, drums);
    let palette = Palette {
        pool,
        tonic: harmony.tonic(),
    };
    let context = Context {
        style,
        request,
        groove,
        harmony,
        grid,
        weights,
        palette,
        laid_back,
    };
    let notes = form.map_or_else(|| ostinato::notes(&context), |f| write::loop_notes(&context, f));
    Layer::new(groove, Role::Lead, notes)
}

/// Le sel du hasard de la mélodie principale.
const LEAD_SALT: u32 = 0x4c45_4144;

fn rng(request: &Request, salt: u32) -> Rng {
    Rng::new(mix_seed(request.seed, LEAD_SALT.wrapping_add(salt)))
}

fn form(style: &Style, request: &Request) -> PhraseForm {
    let weights: Vec<f64> = style.phrasing.forms.iter().map(|&(_, w)| f64::from(w)).collect();
    let index = pick_index(&mut rng(request, 0), &weights).unwrap_or(0);
    style
        .phrasing
        .forms
        .get(index)
        .map_or(PhraseForm::AbAbClose, |&(f, _)| f)
}
