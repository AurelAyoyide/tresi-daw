//! Le coupé-décalé (Côte d'Ivoire, années 2000, revenu en France en 2025-2026 avec « Mélo Décalé » de Tiakola) :
//! kick à chaque temps, rim et caisses claires sur la clave doublée (0, 3, 6, 7, 10, 12), congas et claquements en
//! croches pointées (le « roulement », une double croche et demie), une roulade toutes les huit mesures. Voir
//! `docs/rythmes/AFRO.md`.
//!
//! Sources :
//! - SKT KOSMO, « Faire une prod coupé décalé » (`CDsNLJACdlU`, 37 k vues, 134 BPM, « 130 à 150 ») : « un kick tous
//!   les temps » ; rim, caisse claire « London » 0, 3, 6, 7, 10, 12 à chaque mesure, caisse claire « Rachel » 3, 6,
//!   7, 10 puis 3, 6, 7, 10, 12 ; « des roulades » toutes les huit mesures ; bongos, toms, shaker ;
//! - Baris Beats, « Comment faire une batterie pro coupé décalé à la Elvis Second » (`8WcH_bwOdlQ`, 9,7 k, 135 BPM) :
//!   caisse claire appuyée sur 0, 3, 6 (un peu tôt), 7, 10 (un peu tôt), 12, des notes douces entre ; conga 0, 1½,
//!   3, 5½, 8, 9½, 11, 13½ à chaque mesure ; claquement 0, 1¾, 3, 9¾, 12.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Conga, Kick, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, part, two};

/// La clave doublée : le cœur du coupé-décalé, aux deux sources.
const CLAVE: [u8; 16] = at(&[0, 3, 6, 7, 10, 12], 100);

/// Le coupé-décalé.
pub const COUPE_DECALE: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Conga, Perc, Shaker, Bass808],
    parts: &[
        Part {
            vary: 0,
            ..part(Kick, FOUR, LOUD, MID)
        },
        Part {
            vary: 0,
            ..part(Rim, CLAVE, MID, SOFT)
        },
        Part {
            vary: 50,
            fill: Fill::PhraseEnd,
            steps: two(
                plus(plus(CLAVE, &[0, 12], 70), &[8, 9, 11, 13, 15], 20),
                plus(CLAVE, &[8, 9, 11, 13, 15], 20),
            ),
            ..part(Snare, [0; 16], LOUD, GHOST)
        },
        Part {
            vary: 30,
            presence: 85,
            push: [0, 50, 0, 0],
            ..part(Conga, plus(at(&[0, 3, 8, 11], 100), &[1, 5, 9, 13], 85), MID, SOFT)
        },
        Part {
            vary: 40,
            presence: 60,
            push: [0, 75, 0, 0],
            ..part(Perc, plus(plus(at(&[0, 3], 100), &[1], 80), &[9, 12], 60), MID, SOFT)
        },
        Part {
            presence: 60,
            ..part(Shaker, SHAKER, SOFT, GHOST)
        },
    ],
    bass: Bass::Own {
        steps: two(plus(at(&[0], 100), &[6, 8], 50), plus(at(&[0], 100), &[8, 14], 50)),
        len: 4,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 0, 5, 7, -2],
};

/// Le coupé-décalé.
pub const COUPE_DECALE_META: Meta = Meta {
    id: "coupedecale",
    label: "coupé-décalé",
    family: "afro",
    tempo: bpm(128, 135, 150),
    feel: Feel::Normal,
    specs: &[&COUPE_DECALE],
    missing: "écoute de l'utilisateur ; deux projets lus (SKT KOSMO, Baris Beats), la basse supposée, les roulades \
              approchées par des doubles croches de fin de phrase",
    doc: "docs/rythmes/AFRO.md",
    bass_name: "Bass",
    validated_on: None,
};
