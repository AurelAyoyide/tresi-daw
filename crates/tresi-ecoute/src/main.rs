//! `tresi-ecoute [dossier] [boucles]` : écrit, pour la drill, le boom bap, la trap et la rage, des boucles complètes en
//! fichiers MIDI (batterie, basse partagée, mélodie principale, accords et couches du style), pour les juger à
//! l'écoute.

mod midi;
mod session;
mod tracks;

use std::path::PathBuf;
use std::process::ExitCode;

use tresi_style::StyleId;

/// Le guide posé dans le dossier d'écoute.
const GUIDE: &str = "Chaque dossier est une boucle de 8 mesures.

complet.mid : toute la boucle, une piste par instrument.

Les fichiers numérotés : un instrument chacun, avec le tempo. La batterie (kick, snare ou clap, hihat...), la 808
ou la basse, la melodie, les accords, puis les couches qui jouent dans cette boucle : contre-melodie, nappe, arpege,
doublure (selon le style et l'Energie, toutes ne jouent pas). Dans FL Studio, glisse chaque fichier sur le canal du
son choisi.

Partout, chaque coup de batterie est au C5 (do central), la note où un one-shot sonne à sa hauteur d'origine. La 808
(ou la basse du boom bap) est écrite pour un sample accordé sur do : si elle sonne trop haut ou trop bas avec ton
sample, transpose-la d'une octave.

Les glisses de la 808 (drill, trap, rage) sont ecrits comme dans FL : la note d'ou la 808 glisse se prolonge sous la
suivante (les deux notes se chevauchent). Pour les entendre, regle le canal de la 808 en Mono et coche Porta (FL :
reglages du canal, onglet des fonctions diverses, zone Polyphony) ; le bouton du temps de portamento regle la duree
du glisse. Sans ca, les notes qui se chevauchent sonnent ensemble. La melodie reste droite, sans glisse ni vibrato,
comme le veut le style.
";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().unwrap_or_else(|| "ecoute".to_owned()));
    let loops: u64 = args.next().and_then(|n| n.parse().ok()).unwrap_or(6);
    if let Err(error) = std::fs::create_dir_all(&folder) {
        eprintln!("impossible de créer {} : {error}", folder.display());
        return ExitCode::FAILURE;
    }
    if let Err(error) = std::fs::write(folder.join("LISEZMOI.txt"), GUIDE) {
        eprintln!("impossible d'écrire le guide : {error}");
        return ExitCode::FAILURE;
    }
    for id in StyleId::ALL {
        for index in 0..loops {
            match session::write(id, index, &folder) {
                Ok(path) => println!("{}", path.display()),
                Err(error) => {
                    eprintln!("{} {index} : {error}", id.style().name);
                    return ExitCode::FAILURE;
                }
            }
        }
    }
    ExitCode::SUCCESS
}
