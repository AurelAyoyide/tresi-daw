//! Les boucles figées du moteur commun : pour chaque style du catalogue, deux codes et l'empreinte SHA-256 de leur
//! fichier MIDI (`world_frozen.txt`). Un code donné à l'utilisateur rejoue sa boucle octet par octet ; changer une
//! fiche demande une nouvelle version du style.
//!
//! Pour écrire le fichier après l'ajout d'un style (et seulement alors) : `TRESI_FREEZE=1 cargo test -p tresi-rhythm
//! --test world_frozen`.

mod common;

use std::fmt::Write as _;

use common::sha256;
use tresi_rhythm::{Style, generate, parse_code, rhythm_midi};

const FROZEN: &str = include_str!("world_frozen.txt");

/// Les codes figés d'un style : son tempo par défaut, puis le haut de sa plage.
fn codes(style: Style) -> [String; 2] {
    let (id, v, t) = (style.id(), style.version(), style.tempo());
    [
        format!("{id}-{v}-1-{}-50-0", t.default),
        format!("{id}-{v}-118743-{}-80-7", t.max),
    ]
}

fn midi_hash(code: &str) -> String {
    let r = generate(&parse_code(code).unwrap_or_else(|e| panic!("{code} : {e}")));
    sha256(&rhythm_midi(&r, None).expect("midi"))
}

fn catalogue() -> impl Iterator<Item = Style> {
    Style::ALL.into_iter().filter(|s| matches!(s, Style::World(_)))
}

#[test]
fn every_catalogue_code_replays_its_loop() {
    if std::env::var_os("TRESI_FREEZE").is_some() {
        let mut out = String::new();
        for code in catalogue().flat_map(codes) {
            let _ = writeln!(out, "{code} {}", midi_hash(&code));
        }
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/world_frozen.txt"), out).expect("écrire");
        return;
    }
    for line in FROZEN.lines() {
        let (code, expected) = line.trim_end().split_once(' ').expect("code empreinte");
        assert_eq!(midi_hash(code), expected, "{code}");
    }
}

#[test]
fn every_catalogue_style_is_frozen() {
    for code in catalogue().flat_map(codes) {
        assert!(
            FROZEN.lines().any(|l| l.starts_with(&format!("{code} "))),
            "{code} n'est pas figé"
        );
    }
}
