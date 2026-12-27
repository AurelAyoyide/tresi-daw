//! La West Coast des années 2000, version 2 : les poids lus pas par pas dans les 20 MIDI du kit « IMPERIUM II
//! COMPTON 2000s » (`JSewell` Beats ; 5 kicks, 5 claps et caisses claires, 5 shakers et charlestons, 5 808, de 8
//! mesures chacun), au lieu des moyennes de la version 1. Aucun motif recopié : chaque poids est la part des mesures
//! du kit où le pas joue (mesure impaire, puis paire). Voir `docs/rythmes/RAP-2000.md`.
//!
//! - kick : 0 toujours, 10 dans 3 mesures sur 4 (1 sur 2 en mesure paire), 3 dans 4 sur 10 ; en mesure paire, 8,
//!   13, 14 ;
//! - clap : 4 et 12 toujours, le « a » du 2 (7) une mesure sur deux ; un coup doux sur 14 en fin de cellule ;
//! - shaker : pas de doubles croches continues, des grappes : 0-1-2 et 10-11 en mesure impaire, 3-4 et 14-15 en
//!   mesure paire ;
//! - charleston : le kit n'en a pas à part ; le tuto de Jay Cactus « early 2000's hip-hop like Dr Dre & Eminem »
//!   (`ulkZoz7mzh4`, 204 k) dit « une case sur deux, en jouant sur la vélocité » : des croches douces, dans 4
//!   boucles sur 10 seulement, faute d'accord entre les deux sources ;
//! - 808 : une note longue à 0, une reprise sur 10 ou 13, en mesure paire 8 et 12 ; la fondamentale, la quinte et
//!   la sixte mineure (notes du kit) ;
//! - droit : les MIDI du kit sont sur la grille (swing 50).

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Shaker};
use crate::world::data::grid::{EIGHTHS, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Le kick du kit, mesure impaire puis paire.
const KICK: [u8; 32] = two(
    plus(plus(plus(at(&[0], 100), &[10], 75), &[3], 40), &[6, 13], 20),
    plus(plus(plus(at(&[0], 100), &[3, 10], 50), &[8], 40), &[13, 14], 25),
);

/// Le shaker du kit : des grappes.
const SHAKER: [u8; 32] = two(
    plus(plus(at(&[0, 1, 10, 11], 70), &[2], 45), &[5, 14], 25),
    plus(plus(at(&[10, 11, 14], 70), &[3, 4], 45), &[0, 1, 15], 35),
);

/// La West Coast des années 2000, version 2.
pub const COMPTON2: Spec = Spec {
    tracks: &[Kick, Clap, Shaker, Hat, Bass808],
    parts: &[
        Part {
            vary: 40,
            ..cell(Kick, KICK, LOUD, MID)
        },
        cell(
            Clap,
            two(
                plus(at(&[4, 12], 100), &[7], 45),
                plus(plus(at(&[4, 12], 100), &[7], 50), &[14], 30),
            ),
            LOUD,
            SOFT,
        ),
        Part {
            vary: 50,
            ..cell(Shaker, SHAKER, MID, SOFT)
        },
        Part {
            presence: 40,
            ..part(Hat, EIGHTHS, SOFT, GHOST)
        },
    ],
    bass: Bass::Own {
        steps: two(
            plus(at(&[0], 100), &[10, 13], 25),
            plus(plus(at(&[0], 70), &[8, 12], 40), &[10], 30),
        ),
        len: 6,
        glide: 15,
    },
    swing: 50,
    degrees: &[0, 0, 0, 7, 8],
};
