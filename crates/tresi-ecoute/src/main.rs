//! `tresi-ecoute [dossier] [boucles]` : écrit, pour la drill, le boom bap et la trap, des boucles complètes en
//! fichiers MIDI (batterie, basse partagée, accords tenus, mélodie principale), pour juger la mélodie à l'écoute.
//!
//! Les accords y sont tenus, un par accord de la suite, à la disposition la plus proche de la précédente : c'est un
//! support d'écoute, pas encore le compositeur d'accords du style (étape 8).

mod midi;
mod session;
mod tracks;

use std::path::PathBuf;
use std::process::ExitCode;

use tresi_style::StyleId;

/// Le guide posé dans le dossier d'écoute.
const GUIDE: &str = "Chaque dossier est une boucle de 8 mesures.

complet.mid : toute la boucle, une piste par instrument, pour l'écouter tout de suite avec les sons General MIDI.

Les fichiers numérotés (01-kick.mid, ..., 808.mid, accords.mid, melodie.mid) : un instrument chacun, avec le tempo.
Dans FL Studio, glisse chaque fichier sur le canal du son choisi (un sample de kick sur le kick, etc.) : les coups
de batterie sont au do central (C5 dans FL), la note où un sample sonne a sa hauteur d'origine. La 808 est écrite
pour un sample de 808 accordé sur do : si elle sonne trop haut ou trop bas, transpose-la d'une octave.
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
