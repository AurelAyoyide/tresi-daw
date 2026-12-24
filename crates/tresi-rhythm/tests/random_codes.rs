//! Des codes de rythme tirés au hasard : n'importe quel texte est lu sans planter, et n'importe quel code valide
//! donne une boucle bien formée, toujours la même, dont le code se relit à l'identique (sauf la drill 1, réécrite en
//! drill 2).

use proptest::prelude::*;
use tresi_core::rng::SEED_MAX;
use tresi_rhythm::{Rhythm, Style, format_code, generate, parse_code};

/// Les plus fortes et plus faibles vélocités MIDI permises.
const VELOCITIES: std::ops::RangeInclusive<u8> = 1..=127;

/// Un code valide : un style, l'une de ses versions, une graine de 0 à 2^53 − 1, un tempo de sa plage, une
/// Énergie et une tonalité.
fn valid_code() -> impl Strategy<Value = String> {
    (
        0..Style::ALL.len(),
        any::<prop::sample::Index>(),
        0..=SEED_MAX,
        0..=100_u32,
        0..12_u32,
    )
        .prop_flat_map(|(style, version, seed, energy, key)| {
            let style = Style::ALL[style];
            let version = *version.get(style.accepted_versions());
            (style.tempo().min..=style.tempo().max)
                .prop_map(move |tempo| format!("{}-{version}-{seed}-{tempo}-{energy}-{key}", style.id()))
        })
}

/// Ce qui doit tenir pour toute boucle : chaque note commence dans la boucle, dure, et a une vélocité MIDI.
fn well_formed(rhythm: &Rhythm) -> Result<(), TestCaseError> {
    prop_assert_eq!(rhythm.loop_ticks, rhythm.bars * 4 * rhythm.ppq);
    for (track, notes) in &rhythm.tracks {
        for note in notes {
            prop_assert!(
                note.start_tick < rhythm.loop_ticks,
                "{track:?} commence hors de la boucle"
            );
            prop_assert!(note.duration_ticks > 0, "{track:?} a une note sans durée");
            prop_assert!(
                VELOCITIES.contains(&note.velocity),
                "{track:?} a une vélocité hors MIDI"
            );
            prop_assert!((0..=127).contains(&note.midi), "{track:?} a une hauteur hors MIDI");
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn any_text_is_read_without_panicking(text in "\\PC{0,40}") {
        let _ = parse_code(&text);
    }

    #[test]
    fn any_dashed_numbers_are_read_without_panicking(text in "[a-z]{0,10}(-[0-9]{0,22}){0,7}") {
        let _ = parse_code(&text);
    }

    #[test]
    fn a_valid_code_reads_back_the_same(text in valid_code()) {
        let code = parse_code(&text).map_err(|e| TestCaseError::fail(format!("{text} : {e}")))?;
        // Un code de drill 1 se réécrit en drill 2 (`Settings::validate`) ; tout autre code se réécrit tel quel.
        let expected = text.strip_prefix("drill-1-").map_or_else(|| text.clone(), |rest| format!("drill-2-{rest}"));
        prop_assert_eq!(format_code(&code), expected);
        prop_assert_eq!(parse_code(&format_code(&code)).ok(), Some(code));
    }

    #[test]
    fn a_valid_code_gives_a_well_formed_loop_every_time(text in valid_code()) {
        let code = parse_code(&text).map_err(|e| TestCaseError::fail(format!("{text} : {e}")))?;
        let rhythm = generate(&code);
        well_formed(&rhythm)?;
        prop_assert_eq!(generate(&code), rhythm);
    }
}
