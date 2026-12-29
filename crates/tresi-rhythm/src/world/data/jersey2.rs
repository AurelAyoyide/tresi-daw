//! Le jersey club et le jersey drill, version 2 : des modèles lus dans les tutos de producteurs (grilles lues dans
//! les pixels de la vidéo, pas par pas) et un tempo mesuré dans le son d'un morceau. La version 1 venait d'un kit
//! (HELLSCAPE) et de guides écrits ; à l'écoute (2026-12-29), les deux styles se ressemblaient trop : l'utilisateur
//! prenait le jersey club pour du jersey drill.
//!
//! Ce que les sources disent ensemble :
//! - le kick du jersey, 0, 4, 8, 11, 14 (« 4-4-3-3-2 »), revient À CHAQUE MESURE (quatre tutos sur quatre : `ColdF1sh`
//!   740 k, « How to ACTUALLY make Jersey Club » 453 k, Jay Cactus jersey drill 98 k et « Sampled Jersey Club » 241 k,
//!   fait pour Bandmanrill) ; la version 1 l'affaiblissait une mesure sur deux, d'où le manque d'élan ;
//! - jersey club : le clap sur 10 et 12, une mesure sur deux (`ColdF1sh` et Jay Cactus) ; la charleston sur les
//!   contretemps ; le grincement de lit (« rocking chair FX ») sur chaque temps, sur la piste perc ; 135 à 165 BPM
//!   (tuto 453 k à 165, « Just Wanna Rock » vers 150) ;
//! - jersey drill : la partie jersey (kick du jersey, charleston ouverte 0 et 8, snap 10 et 12) alterne avec une
//!   partie drill (kick 0, 3, 6, 8, 11, 14, charleston serrée en triolets, caisse claire sur le 3), toujours sur une
//!   808 qui glisse ; « Notti Bop » (Kyle Richh, Jenn Carter, `TaTa`) mesuré à 142 BPM.
//!
//! Voir `docs/rythmes/CLUB.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};
use crate::world::data::grid::{GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Le kick du jersey, le même à chaque mesure.
const JERSEY_BAR: [u8; 16] = [100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 0, 100, 0, 0, 100, 0];

/// Le kick du jersey sur deux mesures, presque fixe : c'est lui qui fait le style.
pub(super) const fn bounce() -> Part {
    Part {
        vary: 10,
        ..cell(Kick, two(JERSEY_BAR, JERSEY_BAR), LOUD, MID)
    }
}

/// Une piste de deux mesures, présente dans `presence` % des boucles.
pub(super) const fn light(key: TrackKey, steps: [u8; 32], presence: u8) -> Part {
    Part {
        presence,
        vary: 40,
        ..cell(key, steps, MID, SOFT)
    }
}

/// Une piste qui ne joue pas dans ce modèle.
pub(super) const fn off(key: TrackKey) -> Part {
    Part {
        presence: 0,
        ..part(key, [0; 16], SOFT, GHOST)
    }
}

/// Les pistes du jersey club, version 2.
const CLUB_TRACKS: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Perc, Bass808];

/// Un modèle de jersey club : la 808 courte sur les kicks, sans glisse ; droit.
pub(super) const fn club(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: CLUB_TRACKS,
        parts,
        bass: Bass::OnKicks { most: 3, glide: 5 },
        swing: 50,
        degrees: &[0, 0, -2, 3, 5],
    }
}

/// `ColdF1sh`, « How to make Jersey Club drums » (`2Y9syeyV_3k`, 740 k) : kick du jersey ; clap 10 et 12 dans la
/// première mesure ; charleston sur les contretemps (2, 6, 10, 14) avec des coups en plus ; le grincement sur chaque
/// temps.
pub const COLDFISH: Spec = club(&[
    bounce(),
    light(Clap, two(at(&[10, 12], 100), [0; 16]), 100),
    light(
        Hat,
        two(
            plus(at(&[2, 6, 10, 14], 100), &[7, 12], 60),
            plus(at(&[2, 6, 10, 14], 100), &[3, 11, 12], 50),
        ),
        100,
    ),
    off(OpenHat),
    light(Perc, two(at(&[0, 4, 8, 12], 100), at(&[0, 4, 8, 12], 100)), 100),
]);

/// Jay Cactus, la partie jersey de « Sampled Jersey Drill » (`bvh_1aNzLiQ`, 98 k, grille lue dans le séquenceur) :
/// kick du jersey ; snap 10 et 12 dans la deuxième mesure ; charleston ouverte sur 0 et 8 ; pas de charleston
/// fermée. Quelques coups rares en plus (snap 14, ouverte 12) pour que les huit mesures ne se copient pas.
pub(super) const JAYCLUB: Spec = club(&[
    bounce(),
    light(Clap, two(at(&[14], 25), at(&[10, 12], 100)), 100),
    off(Hat),
    light(OpenHat, two(at(&[0, 8], 100), plus(at(&[0, 8], 100), &[12], 30)), 100),
    light(Perc, two(at(&[0, 4, 8, 12], 60), at(&[0, 4, 8, 12], 60)), 100),
]);

/// Native Instruments, « Jersey club » (le guide déjà lu pour la version 1) : kick du jersey ; la caisse claire suit
/// le kick sur 8 et 11, avec un 10 une mesure sur deux ; charleston fermée sur 4 et 12 ; ornements sur 2 et 6.
pub(super) const GUIDE: Spec = club(&[
    bounce(),
    light(Clap, two(at(&[8, 11], 100), plus(at(&[8, 11], 100), &[10], 70)), 100),
    light(Hat, two(at(&[4, 12], 100), at(&[4, 12], 100)), 100),
    off(OpenHat),
    light(Perc, two(at(&[2, 6], 70), at(&[2, 3, 6], 60)), 70),
]);

/// Les modèles du jersey club, version 2 ; le premier est la fiche de la version.
pub const CLUB_MODELS: &[&Spec] = &[&COLDFISH, &JAYCLUB, &GUIDE];

/// Les pistes du jersey drill, version 2.
const DRILL_TRACKS: &[TrackKey] = &[Kick, Snare, Hat, OpenHat, Perc, Bass808];

/// Un modèle de jersey drill : la 808 longue sur les kicks, qui glisse souvent ; droit.
pub(super) const fn drill(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: DRILL_TRACKS,
        parts,
        bass: Bass::OnKicks { most: 8, glide: 50 },
        swing: 50,
        degrees: &[0, 0, 1, -2, 3, 5],
    }
}

/// La charleston serrée de la drill : 3-3-2 et des roulements en triolets (le 0, 3, 6, 8, 11, 14 se lit aussi dans
/// le son de « Breaking The Code » de Kyle Richh, 145 BPM).
const fn drill_hat(presence: u8) -> Part {
    Part {
        presence,
        vary: 40,
        fill: Fill::Rolls { most: 3, triplet: true },
        ..cell(
            Hat,
            two(
                plus(at(&[0, 3, 6, 8, 11, 14], 100), &[2, 10], 40),
                plus(at(&[0, 3, 6, 8, 11, 14], 100), &[5, 13], 40),
            ),
            MID,
            SOFT,
        )
    }
}

/// Jay Cactus, la partie jersey de « Sampled Jersey Drill » (`bvh_1aNzLiQ`, 98 k) : kick du jersey ; snap 10 et 12
/// dans la deuxième mesure ; charleston ouverte sur 0 et 8 ; la 808 qui glisse.
pub const JAYJERSEY: Spec = drill(&[
    bounce(),
    light(Snare, two(at(&[14], 25), at(&[10, 12], 100)), 100),
    off(Hat),
    light(OpenHat, two(at(&[0, 8], 100), plus(at(&[0, 8], 100), &[12], 30)), 100),
    light(Perc, two(at(&[6], 35), at(&[3, 15], 35)), 100),
]);

/// Jay Cactus, la partie drill du même tuto (lue dans le rouleau de notes) : kick 0, 3, 6, 8, 11, 14 ; charleston
/// serrée avec des roulements ; caisse claire sur le 3 (celle de la drill, comme la version 1).
pub(super) const JAYDRILL: Spec = drill(&[
    Part {
        vary: 20,
        ..cell(
            Kick,
            two(at(&[0, 3, 6, 8, 11, 14], 100), at(&[0, 3, 6, 8, 11, 14], 100)),
            LOUD,
            MID,
        )
    },
    light(Snare, two(at(&[8], 100), plus(at(&[8], 100), &[14], 30)), 100),
    drill_hat(100),
    off(OpenHat),
    light(Perc, two(at(&[7], 40), at(&[15], 40)), 50),
]);

/// Jay Cactus, « Sampled Jersey Club » fait pour Bandmanrill (`i3JJNeBdmRM`, 241 k) : le kick du jersey sous la
/// charleston serrée de la drill et une 808 qui glisse ; la caisse claire de la drill, rare.
pub(super) const BANDMAN: Spec = drill(&[
    bounce(),
    light(Snare, two(at(&[8], 100), at(&[8], 100)), 60),
    drill_hat(100),
    light(OpenHat, two(at(&[0], 60), at(&[8], 50)), 50),
    off(Perc),
]);

/// Les modèles du jersey drill, version 2 ; le premier est la fiche de la version.
pub const DRILL_MODELS: &[&Spec] = &[&JAYJERSEY, &JAYDRILL, &BANDMAN];

#[cfg(test)]
mod tests {
    use super::{CLUB_MODELS, COLDFISH, DRILL_MODELS, JAYJERSEY, bounce, club, drill, drill_hat, light, off};
    use crate::note::TrackKey::{Clap, OpenHat, Perc};

    #[test]
    fn the_builders_give_the_first_models() {
        let parts = [
            bounce(),
            light(Clap, COLDFISH.parts[1].steps, 100),
            drill_hat(100),
            off(OpenHat),
            light(Perc, COLDFISH.parts[4].steps, 100),
        ];
        assert_eq!(parts[0].steps, COLDFISH.parts[0].steps);
        assert_eq!(parts[3].presence, 0);
        let leaked: &'static [_] = Box::leak(Box::new(parts));
        assert_eq!(club(leaked).tracks, COLDFISH.tracks);
        assert_eq!(drill(leaked).tracks, JAYJERSEY.tracks);
        assert!(
            CLUB_MODELS
                .iter()
                .all(|m| m.tracks == COLDFISH.tracks && m.parts.len() == 5)
        );
        assert!(
            DRILL_MODELS
                .iter()
                .all(|m| m.tracks == JAYJERSEY.tracks && m.parts.len() == 5)
        );
    }

    #[test]
    fn the_jersey_kick_plays_every_bar() {
        let k = COLDFISH.parts[0].steps;
        for bar in [0, 16] {
            for s in [0, 4, 8, 11, 14] {
                assert_eq!(k[bar + s], 100);
            }
        }
    }
}
