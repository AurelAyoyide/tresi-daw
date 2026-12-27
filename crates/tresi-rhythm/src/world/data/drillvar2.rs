//! Les versions 2 des drills hors du Royaume-Uni, refaites d'après des projets de producteurs lus sur `YouTube`
//! (2026-12-27) : aucun motif recopié, des pas croisés entre trois sources par style. Voir `docs/rythmes/DRILL.md`.
//!
//! - New York : Jay Cactus « NY drill pour Fivio Foreign et Pop Smoke » (`pi_ypsKZhcw`, 161 k, 143 BPM : snare 8,
//!   28 ; kick 0, 3, 12 puis 0 ; deux pistes de contre-snares), Prod. JG (`54fAphj2zsE`, 66 k, 145 BPM : snare 8,
//!   28 ; 808 et kick 0, 20, 24 ; charleston « deux sautées, une posée »), `JSewell` (`EIHnWbSWTWU` : charleston
//!   0, 3, 6, 8 par demi-mesure, contre-snare « juste avant la snare »).
//! - Sexy drill : Jay Cactus et Lifestyle « pour Cash Cobain » (`IbLTp8aVsr4`, 60 k : pas de kick, charleston 0, 3,
//!   6, 8 avec un trou, rim 8), `SlipperyHaze` (`Uaa5h4qJ0Dk`, 52 k, 158 BPM : clap 8, 28 et un clap d'accent 14 ;
//!   le « stomp » tient lieu de kick, 0, 12 ; basse tenue, trous remplis de « spins »), Jay Cactus « Ice Spice et
//!   Cash Cobain » (`QZh_6JxuaCc`, 105 k : « spins » 0, 6, 12 puis 2, 4, 8 ; peu de kicks).
//! - Chicago : Young Chop lui-même deux fois (LANDR `iEo5Di926hM`, 210 k, 160 BPM : clap 8, 24, snare 2, 18,
//!   charleston en croches ; `cPYE39pxtog`, 143 k, 122 BPM : clap 8, 24, cloche 0, 8, 16, 24), Jay Cactus
//!   (`XtQywJyr1Ok`, 116 k, « 126 à 140 » : snare 8, 24 et 18 ; kick 0, 10, 12, 20 ; contre-snares 14, 22, 28, 30 ;
//!   crash « Lex Luger » 0, 12, 24 ; charleston « une case sur deux » et roulements ; 808 tenue presque partout).
//! - Afro-drill : Jay Cactus deux fois (`9-jzn4zGhs8`, 62 k, 140 BPM : bongos 0, 3, puis 6, 14, congas 7, 8, 10,
//!   12 ; `TgSZ4LWF88M`, 51 k, 145 BPM : kick 0, 10 puis 10, perc 3, 6, « peu de charleston, surtout des
//!   percussions », 808 dans certaines parties seulement). Les tutos ghanéens trouvés ont moins de 3 000 vues.

use crate::note::TrackKey::{Bass808, Conga, Hat, Kick, Perc, Snare};
use crate::world::data::grid::{EIGHTHS, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// La charleston par demi-mesure « 3 + 3 + 2 » : 0, 3, 6, 8, 11, 14, la seconde de chaque groupe plus douce.
const HAT_332: [u8; 16] = [100, 0, 0, 99, 0, 0, 100, 0, 100, 0, 0, 99, 0, 0, 100, 0];

/// La drill de New York, version 2 : la charleston 3 + 3 + 2, des contre-snares moins serrées.
pub const NY2: Spec = Spec {
    tracks: &[Kick, Snare, Perc, Hat, Bass808],
    parts: &[
        Part {
            vary: 40,
            ..cell(
                Kick,
                two(
                    plus(plus(at(&[0], 100), &[3, 6], 25), &[12], 15),
                    plus(plus(at(&[4], 35), &[8], 50), &[0, 10, 14], 25),
                ),
                LOUD,
                MID,
            )
        },
        cell(Snare, two(at(&[8], 100), at(&[12], 100)), LOUD, MID),
        Part {
            vary: 50,
            presence: 85,
            ..cell(
                Perc,
                two(
                    plus(plus(at(&[3], 35), &[6, 14], 45), &[7], 30),
                    plus(plus(at(&[3], 35), &[6], 45), &[9, 11], 30),
                ),
                MID,
                SOFT,
            )
        },
        Part {
            fill: Fill::Rolls { most: 3, triplet: true },
            ..part(Hat, HAT_332, MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(
            plus(at(&[0], 100), &[6], 20),
            plus(plus(at(&[8], 70), &[4], 50), &[10, 14], 35),
        ),
        len: 6,
        glide: 45,
    },
    swing: 50,
    degrees: &[0, 0, 1, -2, 3, 5, 7],
};

/// La sexy drill, version 2 : le « stomp » rare à la place du kick, le clap et son accent, les « spins » qui
/// rebondissent, une basse longue qui glisse peu.
pub const SEXY2: Spec = Spec {
    tracks: &[Kick, Snare, Perc, Hat, Bass808],
    parts: &[
        Part {
            vary: 40,
            presence: 80,
            ..cell(
                Kick,
                two(plus(at(&[0], 90), &[12], 55), plus(at(&[8], 40), &[6], 30)),
                LOUD,
                MID,
            )
        },
        Part {
            vary: 40,
            ..cell(Snare, two(plus(at(&[8], 100), &[14], 45), at(&[12], 100)), LOUD, GHOST)
        },
        Part {
            vary: 50,
            presence: 75,
            ..cell(
                Perc,
                two(plus(at(&[0], 50), &[6, 12], 55), plus(at(&[2], 40), &[4, 8], 45)),
                MID,
                SOFT,
            )
        },
        Part {
            fill: Fill::Rolls { most: 2, triplet: true },
            ..cell(
                Hat,
                two(plus(at(&[0, 3, 6, 8], 100), &[11, 14], 40), HAT_332),
                MID,
                SOFT,
            )
        },
    ],
    bass: Bass::Own {
        steps: two(plus(at(&[0], 100), &[10], 30), plus(at(&[4], 45), &[8], 40)),
        len: 8,
        glide: 20,
    },
    swing: 50,
    degrees: &[0, 0, 3, 5, 7, 10],
};

/// La drill de Chicago, version 2 : la snare sur le 3 de chaque mesure, une snare d'appel sur le pas 2, la
/// charleston en croches qui roule, la crash tous les 12 pas, une 808 longue.
pub const CHICAGO2: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    parts: &[
        Part {
            vary: 40,
            ..cell(
                Kick,
                two(
                    plus(plus(at(&[0], 100), &[10], 55), &[12], 40),
                    plus(plus(at(&[4], 50), &[10], 30), &[0, 14], 25),
                ),
                LOUD,
                MID,
            )
        },
        Part {
            vary: 40,
            ..cell(
                Snare,
                two(
                    plus(plus(at(&[8], 100), &[2], 25), &[14], 20),
                    plus(plus(at(&[8], 100), &[2], 50), &[6, 12, 14], 20),
                ),
                LOUD,
                GHOST,
            )
        },
        Part {
            fill: Fill::Rolls { most: 3, triplet: true },
            ..part(Hat, EIGHTHS, MID, SOFT)
        },
        Part {
            vary: 40,
            presence: 70,
            ..cell(Perc, two(plus(at(&[0], 70), &[12], 40), at(&[8], 40)), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 12, glide: 20 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 1],
};

/// L'afro-drill, version 2 : le squelette de la drill, des bongos et des congas qui s'emboîtent partout, peu de
/// charleston, une 808 simple qui glisse en fin de phrase.
pub const AFRODRILL2: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Conga, Bass808],
    parts: &[
        Part {
            vary: 40,
            ..cell(
                Kick,
                two(plus(at(&[0], 100), &[10], 60), plus(at(&[10], 60), &[0, 3], 25)),
                LOUD,
                MID,
            )
        },
        cell(Snare, two(at(&[8], 100), at(&[12], 100)), LOUD, MID),
        Part {
            presence: 60,
            fill: Fill::Rolls { most: 2, triplet: true },
            ..part(Hat, [70, 0, 0, 60, 0, 0, 70, 0, 0, 0, 50, 0, 60, 0, 0, 0], MID, SOFT)
        },
        Part {
            vary: 40,
            ..part(Perc, plus(plus(at(&[0], 70), &[3], 80), &[6, 14], 50), MID, SOFT)
        },
        Part {
            vary: 50,
            ..part(Conga, plus(plus(at(&[7], 55), &[10], 60), &[12, 15], 35), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0], 100), plus(at(&[10], 60), &[14], 35)),
        len: 6,
        glide: 35,
    },
    swing: 50,
    degrees: &[0, 0, 1, -2, 3, 7],
};
