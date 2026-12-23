//! Les fonctions vues par le JavaScript (`wasm-bindgen`). Une erreur devient une exception avec le message du moteur.

use wasm_bindgen::prelude::{JsError, wasm_bindgen};

use crate::api;

/// La boucle d'un code, en JSON.
///
/// # Errors
///
/// Une exception avec le message du moteur.
#[wasm_bindgen(js_name = generateRhythm)]
pub fn generate_rhythm(code: &str) -> Result<String, JsError> {
    api::rhythm(code).map_err(|e| JsError::new(&e.to_string()))
}

/// Le code canonique.
///
/// # Errors
///
/// Une exception avec le message du moteur.
#[wasm_bindgen(js_name = formatRhythmCode)]
pub fn format_rhythm_code(code: &str) -> Result<String, JsError> {
    api::canonical_code(code).map_err(|e| JsError::new(&e.to_string()))
}

/// Le fichier MIDI d'un code (toutes les pistes, ou celles nommées).
///
/// # Errors
///
/// Une exception avec le message du moteur.
#[allow(clippy::needless_pass_by_value)] // wasm-bindgen ne sait passer ces valeurs du JavaScript que possédées
#[wasm_bindgen(js_name = rhythmMidi)]
pub fn rhythm_midi(code: &str, tracks: Option<Vec<String>>) -> Result<Vec<u8>, JsError> {
    api::midi(code, tracks.as_deref()).map_err(|e| JsError::new(&e.to_string()))
}

/// Le nom du fichier MIDI.
///
/// # Errors
///
/// Une exception avec le message du moteur.
#[allow(clippy::needless_pass_by_value)] // wasm-bindgen ne sait passer ces valeurs du JavaScript que possédées
#[wasm_bindgen(js_name = rhythmFileName)]
pub fn rhythm_file_name(code: &str, track: Option<String>) -> Result<String, JsError> {
    api::file_name(code, track.as_deref()).map_err(|e| JsError::new(&e.to_string()))
}

/// Les styles, leurs plages de tempo, leurs pistes et leur état (fini ou pas fini), en JSON.
#[must_use]
#[wasm_bindgen(js_name = rhythmStyles)]
pub fn rhythm_styles() -> String {
    api::styles()
}
