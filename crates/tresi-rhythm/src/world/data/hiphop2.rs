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
//!
//! Le fichier tient aussi le G-funk des années 90, version 2 (voir [`GFUNK2`]).

use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Shaker};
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

/// Le G-funk des années 90, version 2, d'après trois tutos (2026-12-27) :
///
/// - `BroBeatzTV`, « Smooth G-funk melodies » (`Ur6brlxs4AA`, 86 k, 95 BPM), grille lue au canvas : kick 0, 6, 8 ;
///   claps et caisse claire 4, 12 ; charleston « une case sur deux », une sur deux baissée, avec du groove ; une
///   charleston forte 0, 8, 12 ; ouvertes sur 2 et 8 ; caisse claire inversée juste avant le clap (3, 11) ;
/// - Servida, « West Coast beats are in » (`DSF-3BLoHpQ`, 135 k, « 90 à 95 ») : kick 0, 6, 8 lu dans la playlist ;
///   « de gros claps vivants sur le 2 et le 4 » ; charleston en croches, beaucoup de swing ; quelques percussions ;
/// - Prod. by `IIInfinite`, « Ultimate guide to G-funk » (`S7u9yvhc6_4`, 43 k) : charleston en croches poussée en
///   retard, la deuxième plus que la première ; clap un peu en avance ; kick sur la grille ; une cymbale tout du
///   long ; cloche et tambourin en ornement ; une basse de synthé « en trois coups espacés », qui glisse.
///
/// Laissés de côté : la caisse claire inversée (le moteur ne joue pas de son à l'envers), la cymbale (pas de piste),
/// le clap en avance (une seule source, et le plus petit décalage permis, un quart de pas, est déjà grand).
pub const GFUNK2: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Cowbell, Bass808],
    parts: &[
        Part {
            vary: 60,
            ..cell(
                Kick,
                two(
                    plus(plus(plus(at(&[0], 100), &[8], 80), &[6], 70), &[10], 20),
                    plus(plus(at(&[0], 100), &[6, 8], 70), &[10], 25),
                ),
                LOUD,
                MID,
            )
        },
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        part(
            Hat,
            [100, 0, 99, 0, 100, 0, 99, 0, 100, 0, 99, 0, 100, 0, 99, 0],
            MID,
            SOFT,
        ),
        Part {
            presence: 60,
            ..cell(OpenHat, two(at(&[2], 25), at(&[8], 35)), MID, SOFT)
        },
        Part {
            presence: 50,
            ..cell(Cowbell, two(at(&[14], 20), plus(at(&[14], 40), &[10], 20)), SOFT, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(
            plus(plus(plus(at(&[0], 100), &[8], 55), &[6, 14], 40), &[3, 11], 25),
            plus(plus(at(&[0], 100), &[6, 8], 60), &[3, 10, 14], 35),
        ),
        len: 2,
        glide: 35,
    },
    swing: 58,
    degrees: &[0, 0, 7, 10, 5, 3, 12],
};
