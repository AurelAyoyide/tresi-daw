//! Le brega funk (Recife), version 2 : un modèle par base, tuto ou morceau, grille lue dans le son comme le funk de
//! Rio (`brasil2`) : flux de la page enregistré, énergie en trois bandes repliée sur 32 pas. La version 1 venait de
//! guides écrits (kick en tresillo, snare 2 et 4) : aucune source ne la montre.
//!
//! Ce que les sources disent ensemble (voir `docs/rythmes/FUNK-BRESILIEN.md`) :
//! - 165 à 174 BPM (170 dans six sources sur neuf, « Me Separei » à 187), toutes les frappes sur les croches ;
//! - le kick sur 0 et 8 de chaque mesure (les temps d'un 85 BPM), une montée 10-12-14 ou un 14 en fin de cellule ;
//! - la caisse en deux familles : « 6 et 12 » (tuto `MaxPlay`, boucle de batteur, « Tome Empurradão », « Me
//!   Separei », deux bases) ou « 4 et 8 » (batterie seule, « Tome na Pepeka ») ; « Envolvimento » met la sienne sur 4 et 12 ;
//! - la bande aiguë suit la caisse : aucune charleston régulière.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, Snare};
use crate::world::data::brasil2::{kick, light, off, same};
use crate::world::data::grid::{LOUD, MID, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, two};

/// Les pistes du brega funk, celles de la version 1.
const BREGA_TRACKS: &[TrackKey] = &[Kick, Snare, Clap, Hat, Bass808];

/// Un modèle du brega funk : la 808 sur les kicks, droit.
const fn brega(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: BREGA_TRACKS,
        parts,
        bass: Bass::OnKicks { most: 4, glide: 15 },
        swing: 50,
        degrees: &[0, 0, 7, 5, 3],
    }
}

/// La caisse de deux mesures d'une source, sûre.
const fn snare(steps: [u8; 32]) -> Part {
    Part {
        vary: 30,
        ..cell(Snare, steps, LOUD, MID)
    }
}

/// « Como fazer brega funk pelo celular » (`MaxPlay`, `60Wbsiluk2s`, 33 k, réglé sur 170, grille lue dans le
/// séquenceur) : kick 0 et 8, puis 0, 8, 10, 12 et un 14 doux ; caisse 6 et 12, puis 0, 2, 8, 10.
pub const TUTO: Spec = brega(&[
    kick(two(at(&[0, 8], 100), plus(at(&[0, 8, 10, 12], 100), &[14], 60))),
    snare(two(at(&[6, 12], 100), at(&[0, 2, 8, 10], 100))),
    off(Clap),
    off(Hat),
]);

/// « Loop de brega funk para tocar e compor » (boucle de batteur, `YWPR--l_MSw`, 10,7 k, 87 = 174 BPM, très net) :
/// kick 0, 8 et 12 (plus doux dans la deuxième mesure) ; caisse 6 et 12.
const BATERISTA: Spec = brega(&[
    kick(two(
        plus(at(&[0, 8], 100), &[12], 85),
        plus(at(&[0, 8], 100), &[12], 50),
    )),
    snare(same(at(&[6, 12], 100))),
    off(Clap),
    off(Hat),
]);

/// « Tome Empurradão » (Shevchenko e Elloco, MC Balakinha ; 21 M, instrumentale officielle `9aBWrwmdb9Y`, 122 k,
/// 170 BPM) : kick 0 et 8, un grave doux sur 4 ; caisse 6 et 12, doublée dans l'aigu.
const EMPURRADAO: Spec = brega(&[
    kick(same(plus(at(&[0, 8], 100), &[4], 45))),
    snare(same(at(&[6, 12], 100))),
    light(Clap, same(at(&[12], 70)), 50),
    off(Hat),
]);

/// « Base de brega funk diferenciado #01 » (`d-mQmvZzG90`, 723 k, 170,00 BPM, très net) : kick 0 et 8 avec des
/// graves doux sur 4 et 6, un 12 dans la deuxième mesure ; caisse 6 et 12, un 4 plus doux, un 14 en fin de cellule.
const DIFERENCIADO: Spec = brega(&[
    kick(two(
        plus(at(&[0, 8], 100), &[4, 6], 40),
        plus(plus(at(&[0, 8], 100), &[12], 70), &[4, 6], 40),
    )),
    snare(two(
        plus(at(&[6, 12], 100), &[4], 60),
        plus(plus(at(&[6, 12], 100), &[4], 60), &[14], 45),
    )),
    off(Clap),
    off(Hat),
]);

/// « Beat de brega funk » (`JOPOJogebT4`, 83 k, 170,00 BPM, net) : kick 0 et 8, un 12 dans la deuxième mesure ;
/// caisse 6 et 12, un 0 dans la deuxième mesure.
const BEAT: Spec = brega(&[
    kick(two(at(&[0, 8], 100), plus(at(&[0, 8], 100), &[12], 60))),
    snare(two(at(&[6, 12], 100), plus(at(&[6, 12], 100), &[0], 70))),
    off(Clap),
    off(Hat),
]);

/// « Me Separei » (Shevchenko e Elloco, MC Biel Xcamoso ; `jhN8fgmJ7fU`, 33 M, 187 BPM, net) : kick 0 et 8 ; caisse 6
/// et 12, puis 2, 6, 8 et 12 dans la deuxième mesure.
const SEPAREI: Spec = brega(&[
    kick(same(at(&[0, 8], 100))),
    snare(two(at(&[6, 12], 100), plus(at(&[6, 8, 12], 100), &[2], 55))),
    off(Clap),
    off(Hat),
]);

/// « Só batida bregafunk » (batterie seule, `brgVrMlgoXM`, 68 k, 170 BPM) : kick 0 et 8, un 14 dans la deuxième
/// mesure ; caisse 4, 8 et 14 ; un coup aigu sur le 1.
const BATIDA: Spec = brega(&[
    kick(two(at(&[0, 8], 100), plus(at(&[0, 8], 100), &[14], 45))),
    snare(same(at(&[4, 8, 14], 100))),
    off(Clap),
    light(Hat, two(at(&[0], 60), at(&[0], 50)), 60),
]);

/// « Tome na Pepeka » (MC Lucy, Biel Xcamoso, Shevchenko e Elloco ; `VXJMq-eBrOY`, 71 M sur le clip, 170,00 BPM) :
/// kick 0, 8 et un 14 doux ; caisse 4, 8, 10 puis 4, 8, 12.
const PEPEKA: Spec = brega(&[
    kick(same(plus(at(&[0, 8], 100), &[14], 45))),
    snare(two(at(&[4, 8, 10], 100), at(&[4, 8, 12], 100))),
    light(Clap, same(at(&[4], 70)), 50),
    off(Hat),
]);

/// « Envolvimento » (MC Loma e as Gêmeas Lacração ; 305 M, audio `DSoQFuUd0Qk`, 165 BPM) : kick 0 et 8 ; caisse 4
/// et 12, une frappe douce sur 2, un 14 doux dans la deuxième mesure.
const ENVOLVIMENTO: Spec = brega(&[
    kick(same(at(&[0, 8], 100))),
    snare(two(
        plus(at(&[4, 12], 100), &[2], 60),
        plus(plus(at(&[4, 12], 100), &[2], 60), &[14], 40),
    )),
    off(Clap),
    off(Hat),
]);

/// Les modèles du brega funk, version 2 ; le premier est la fiche de la version.
pub const BREGA_MODELS: &[&Spec] = &[
    &TUTO,
    &BATERISTA,
    &EMPURRADAO,
    &DIFERENCIADO,
    &BEAT,
    &SEPAREI,
    &BATIDA,
    &PEPEKA,
    &ENVOLVIMENTO,
];

#[cfg(test)]
mod tests {
    use super::{BREGA_MODELS, TUTO, brega, snare};
    use crate::note::TrackKey::Snare;

    #[test]
    fn every_model_keeps_the_tracks_of_the_first() {
        assert_eq!(brega(TUTO.parts).tracks, TUTO.tracks);
        assert_eq!(snare([0; 32]).key, Snare);
        assert!(
            BREGA_MODELS
                .iter()
                .all(|m| m.tracks == TUTO.tracks && m.parts.len() == TUTO.parts.len())
        );
    }
}
