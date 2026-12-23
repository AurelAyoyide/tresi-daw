//! La mélodie principale.
//!
//! Elle s'écrit comme une topline : une accroche, sa réponse, l'accroche qui revient, une fin qui conclut, selon la
//! forme tirée dans la fiche du style. Sa vitesse vient du ressenti mesuré du style (attaques par seconde, part de
//! notes piquées), sur une grille deux fois plus lente en mi-vitesse ; l'Énergie la pousse ou la retient.

pub mod form;
pub mod grid;
pub mod pitch;
pub mod rhythm;
mod write;

use tresi_core::rng::{Rng, mix_seed};
use tresi_core::weights::pick_index;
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
}

/// La mélodie principale de `request` dans `style`, sur `harmony`, dans la gamme `melody_scale`.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si le style n'a pas de mélodie principale, ou si son registre ne contient aucune
/// note de la gamme.
pub fn lead(
    style: &Style,
    request: &Request,
    groove: Groove,
    harmony: &Harmony,
    melody_scale: ScaleId,
) -> Result<Layer, SessionError> {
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
    let weights = grid::weights(style.phrasing.pulse, grid.bar_cells);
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
    };
    let notes = write::loop_notes(&context, form(style, request));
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
