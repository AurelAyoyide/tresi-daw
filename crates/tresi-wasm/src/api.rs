//! Les fonctions exposées au navigateur, sans `wasm-bindgen` : erreurs en texte, boucles en JSON.

use tresi_rhythm::{Maturity, RhythmError, Style, TrackKey, format_code, generate, parse_code, rhythm_json};

/// La boucle d'un code, en JSON (même forme que l'objet du moteur JavaScript).
///
/// # Errors
///
/// Le message du moteur si le code est refusé.
pub fn rhythm(code: &str) -> Result<String, RhythmError> {
    Ok(rhythm_json(&generate(&parse_code(code)?)))
}

/// Le code canonique (sans espace ni zéro de tête).
///
/// # Errors
///
/// Le message du moteur si le code est refusé.
pub fn canonical_code(code: &str) -> Result<String, RhythmError> {
    Ok(format_code(&parse_code(code)?))
}

/// Le fichier MIDI d'un code : toutes les pistes, ou celles nommées (`kick`, `openhat`, `bass808`…).
///
/// # Errors
///
/// Code refusé, ou piste inconnue de ce style.
pub fn midi(code: &str, tracks: Option<&[String]>) -> Result<Vec<u8>, RhythmError> {
    let rhythm = generate(&parse_code(code)?);
    let keys = tracks.map(parse_tracks).transpose()?;
    tresi_rhythm::rhythm_midi(&rhythm, keys.as_deref())
}

/// Le nom du fichier MIDI d'un code (d'une piste seule si `track` est donné).
///
/// # Errors
///
/// Code refusé, ou piste inconnue de ce style.
pub fn file_name(code: &str, track: Option<&str>) -> Result<String, RhythmError> {
    let rhythm = generate(&parse_code(code)?);
    let key = track.map(|t| parse_tracks(&[t.to_owned()]).map(|k| k[0])).transpose()?;
    if key.is_some_and(|k| rhythm.track(k).is_none()) {
        return Err(RhythmError::UnknownTrack);
    }
    Ok(tresi_rhythm::rhythm_file_name(&rhythm, key))
}

/// Les styles en JSON : identifiant, version, tempo, pistes, et l'état du genre (fini ou pas fini).
#[must_use]
pub fn styles() -> String {
    let items: Vec<String> = Style::ALL.iter().map(|&s| style_json(s)).collect();
    format!("[{}]", items.join(","))
}

fn style_json(s: Style) -> String {
    let t = s.tempo();
    let tracks: Vec<String> = s.tracks().iter().map(|k| format!("\"{}\"", k.id())).collect();
    let state = match s.maturity() {
        Maturity::Finished { validated_on, .. } => format!(r#""finished":true,"validatedOn":"{validated_on}""#),
        Maturity::Unfinished { doc, .. } => format!(r#""finished":false,"doc":"{doc}""#),
    };
    format!(
        r#"{{"id":"{}","version":{},"tempo":{{"min":{},"max":{},"default":{}}},"tracks":[{}],{state}}}"#,
        s.id(),
        s.version(),
        t.min,
        t.max,
        t.default,
        tracks.join(",")
    )
}

fn parse_tracks(names: &[String]) -> Result<Vec<TrackKey>, RhythmError> {
    names
        .iter()
        .map(|n| TrackKey::from_id(n).ok_or(RhythmError::UnknownTrack))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{file_name, midi, rhythm, styles};

    #[test]
    fn thin_layer_over_the_engine() {
        assert!(rhythm("drill-2-1-140-50-0").is_ok_and(|j| j.starts_with(r#"{"style":"drill""#)));
        assert!(midi("trap-4-1-140-50-0", Some(&["clap".to_owned()])).is_ok());
        assert!(midi("drill-2-1-140-50-0", Some(&["clap".to_owned()])).is_err());
        assert_eq!(
            file_name("boombap-2-7-90-50-0", Some("perc")).as_deref(),
            Ok("tresi-boom-bap-7-90bpm-shaker.mid")
        );
        assert!(styles().contains(r#""id":"rage","version":1"#) && styles().contains(r#""finished":false"#));
    }
}
