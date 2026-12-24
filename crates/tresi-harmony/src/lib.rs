//! L'harmonie d'une session : la tonalité, la suite d'accords placée sur la boucle, et la gamme de la mélodie.
//!
//! - Accords automatiques : la suite est tirée dans la fiche du style, l'ambiance penche vers les gammes sombres ou
//!   lumineuses ([`mood`]), et chaque accord dure ce que la fiche tire ([`place`]).
//! - Accords écrits par l'utilisateur : ils sont joués tels quels ; seule la gamme de la mélodie est choisie.
//!
//! La gamme de la mélodie est une couleur de la fiche qui contient toutes les notes des accords (hors accords
//! empruntés) ; sinon, c'est la gamme de la suite.

mod choose;
pub mod mood;
pub mod place;

use tresi_core::rng::{Rng, mix_seed};
use tresi_session::error::SessionError;
use tresi_session::groove::Groove;
use tresi_session::harmony::{ChordEvent, Harmony};
use tresi_session::request::{ChordSource, Request};
use tresi_style::Style;
use tresi_theory::scale::ScaleId;

/// L'harmonie choisie et ce qui l'explique.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarmonyPlan {
    /// La tonique, la gamme de la suite et les accords placés.
    pub harmony: Harmony,
    /// La gamme de la mélodie, sur la même tonique.
    pub melody_scale: ScaleId,
    /// Le nom de la suite tirée dans la fiche, ou rien pour des accords écrits par l'utilisateur.
    pub progression: Option<&'static str>,
}

/// Les sels du hasard de l'harmonie, un par décision.
const KEY_SALT: u32 = 0x4b45;
const PROGRESSION_SALT: u32 = 0x5052;
const SCALE_SALT: u32 = 0x5343;
const PACE_SALT: u32 = 0x5041;

/// L'harmonie de `request` dans `style`, sur `groove`.
///
/// # Errors
///
/// [`SessionError::InvalidChord`] si des accords écrits par l'utilisateur sont mal placés pour ce groove.
pub fn plan(style: &Style, request: &Request, groove: Groove) -> Result<HarmonyPlan, SessionError> {
    let rng = |salt| Rng::new(mix_seed(request.seed, salt));
    let ambiance = request.ambiance;
    match &request.chords {
        ChordSource::Automatic => {
            let tonic = request.key.unwrap_or_else(|| choose::tonic(&mut rng(KEY_SALT)));
            let progression = choose::progression(&mut rng(PROGRESSION_SALT), style, ambiance);
            let pace = choose::pace(&mut rng(PACE_SALT), style);
            let events = place::progression(progression, tonic, groove, pace);
            let melody_scale =
                choose::melody_scale(&mut rng(SCALE_SALT), style, ambiance, tonic, &events, progression.scale);
            let harmony = Harmony::new(groove, tonic, progression.scale, events)?;
            Ok(HarmonyPlan {
                harmony,
                melody_scale,
                progression: Some(progression.name),
            })
        }
        ChordSource::Manual(events) => manual(style, request, groove, events),
    }
}

fn manual(
    style: &Style,
    request: &Request,
    groove: Groove,
    events: &[ChordEvent],
) -> Result<HarmonyPlan, SessionError> {
    let first = events.first().ok_or(SessionError::InvalidChord)?;
    let tonic = request.key.unwrap_or(first.chord.root);
    let fallback = style.scales.first().map_or(ScaleId::Minor, |&(id, _)| id);
    let mut rng = Rng::new(mix_seed(request.seed, SCALE_SALT));
    let melody_scale = choose::melody_scale(&mut rng, style, request.ambiance, tonic, events, fallback);
    let harmony = Harmony::new(groove, tonic, melody_scale, events.to_vec())?;
    Ok(HarmonyPlan {
        harmony,
        melody_scale,
        progression: None,
    })
}
