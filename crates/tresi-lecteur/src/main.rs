//! Tresi lecteur : une fenêtre pour écouter les boucles de `ecoute/` avec de vrais sons.
//!
//! Lancer depuis le dossier du projet : `cargo run -p tresi-lecteur`. Les sons viennent du dossier `Packs`
//! de FL Studio (ou de `TRESI_PACKS`) ; la mélodie et les couches jouent sur un petit synthé intégré.

#![windows_subsystem = "windows"]

mod app;
mod audio;
mod instrument;
mod kind;
mod library;
mod loops;
mod pitch;
mod render;
mod song;
mod synth;
mod view;
mod vorbis;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([980.0, 640.0])
            .with_title("Tresi — écoute"),
        ..Default::default()
    };
    eframe::run_native("tresi-lecteur", options, Box::new(|_| Ok(Box::new(app::App::new()))))
}
