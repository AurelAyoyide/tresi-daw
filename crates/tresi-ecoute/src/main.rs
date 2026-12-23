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

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().unwrap_or_else(|| "ecoute".to_owned()));
    let loops: u64 = args.next().and_then(|n| n.parse().ok()).unwrap_or(6);
    if let Err(error) = std::fs::create_dir_all(&folder) {
        eprintln!("impossible de créer {} : {error}", folder.display());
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
