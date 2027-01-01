//! Le dessin de la fenêtre : la liste des boucles à gauche, le séquenceur au centre, l'avis en bas.

use eframe::egui::{self, Color32, CornerRadius, Key, Panel, RichText, ScrollArea, Sense, Slider, Ui, Vec2};

use crate::app::App;
use crate::loops;
use crate::song::Song;

/// La largeur du nom du son d'une piste, et d'une flèche qui le change.
const SOUND: f32 = 150.0;
const ARROW: f32 = 22.0;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if ui.input(|i| i.key_pressed(Key::Space)) && !ui.memory(|m| m.focused().is_some()) {
            self.toggle();
        }
        Panel::left("boucles").default_size(300.0).show(ui, |ui| self.list(ui));
        Panel::bottom("avis").show(ui, |ui| self.feedback(ui));
        egui::CentralPanel::default().show(ui, |ui| self.sequencer(ui));
        if self.player.as_ref().is_some_and(crate::audio::Player::playing) {
            ui.ctx().request_repaint();
        }
    }
}

impl App {
    fn toggle(&mut self) {
        if let Some(p) = &self.player {
            p.play(!p.playing());
        }
    }

    fn list(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.heading("Boucles");
            if ui.button("Relire").clicked() {
                self.rescan();
            }
        });
        let Some(dir) = self.ecoute.clone() else {
            ui.label("Aucun dossier « ecoute » : lance d'abord tresi-ecoute.");
            return;
        };
        ui.small(dir.display().to_string());
        let chosen = ScrollArea::vertical().show(ui, |ui| self.groups(ui)).inner;
        if let Some(i) = chosen {
            self.open(i);
        }
    }

    /// La liste des boucles, un volet par dossier de style ; rend celle qu'on vient de cliquer.
    fn groups(&self, ui: &mut Ui) -> Option<usize> {
        let mut chosen = None;
        let mut start = 0;
        for group in self.loops.chunk_by(|a, b| loops::style(a) == loops::style(b)) {
            let style = loops::style(&group[0]);
            let clicked = if style.is_empty() {
                self.rows(ui, start, group)
            } else {
                egui::CollapsingHeader::new(format!("{style} ({})", group.len()))
                    .id_salt(style)
                    .show(ui, |ui| self.rows(ui, start, group))
                    .body_returned
                    .flatten()
            };
            chosen = chosen.or(clicked);
            start += group.len();
        }
        chosen
    }

    fn rows(&self, ui: &mut Ui, start: usize, group: &[String]) -> Option<usize> {
        let mut chosen = None;
        for (i, name) in (start..).zip(group) {
            let short = name.rsplit('/').next().unwrap_or(name);
            if ui.selectable_label(self.current == Some(i), short).clicked() {
                chosen = Some(i);
            }
        }
        chosen
    }

    fn sequencer(&mut self, ui: &mut Ui) {
        if self.packs.is_none() {
            ui.colored_label(
                Color32::LIGHT_RED,
                "Sons de FL Studio introuvables : donne leur dossier dans TRESI_PACKS.",
            );
        }
        let Some(song) = self.song.clone() else {
            ui.label("Choisis une boucle à gauche.");
            return;
        };
        self.transport(ui);
        ui.separator();
        let progress = self.player.as_ref().map_or(0.0, crate::audio::Player::progress);
        let mut changed = false;
        ScrollArea::vertical().show(ui, |ui| {
            for i in 0..self.tracks.len() {
                changed |= self.row(ui, &song, i, progress);
            }
        });
        if changed {
            self.refresh();
        }
    }

    fn transport(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let playing = self.player.as_ref().is_some_and(crate::audio::Player::playing);
            if ui
                .button(RichText::new(if playing { "Stop" } else { "Lecture" }).size(18.0))
                .clicked()
            {
                self.toggle();
            }
            ui.label("(barre d'espace)");
            ui.label(&self.status);
        });
    }

    /// Une piste : son nom, son son (à changer), muet, solo, volume, et ses notes sur la boucle.
    fn row(&mut self, ui: &mut Ui, song: &Song, i: usize, progress: f64) -> bool {
        let mut changed = false;
        let mut shift = 0;
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = 72.0;
            let t = &mut self.tracks[i];
            ui.add_sized([96.0, 20.0], egui::Label::new(RichText::new(&t.name).strong()))
                .on_hover_text(format!("{} notes", t.notes));
            changed |= ui.toggle_value(&mut t.muted, "M").on_hover_text("muet").changed();
            changed |= ui.toggle_value(&mut t.solo, "S").on_hover_text("solo").changed();
            changed |= ui
                .add(Slider::new(&mut t.voice.gain, 0.0..=1.0).show_value(false))
                .drag_stopped();
            shift = arrows(ui);
            ui.add_sized([SOUND, 20.0], egui::Label::new(t.sound()).truncate());
            lane(ui, song, i, progress);
        });
        if shift != 0 {
            self.shift(i, shift);
        }
        changed
    }

    fn feedback(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Ton avis :");
            ui.add(
                egui::TextEdit::singleline(&mut self.note)
                    .hint_text("ce qui sonne bien ou pas")
                    .desired_width(460.0),
            );
            let open = self.current.is_some();
            if ui
                .add_enabled(
                    open,
                    egui::Button::new(RichText::new("C'est bon").color(Color32::from_rgb(40, 150, 70))),
                )
                .clicked()
            {
                self.review(true);
            }
            if ui
                .add_enabled(
                    open,
                    egui::Button::new(RichText::new("Pas bon").color(Color32::from_rgb(200, 60, 50))),
                )
                .clicked()
            {
                self.review(false);
            }
        });
        ui.add_space(4.0);
    }
}

/// Les flèches qui changent de son : -1, 0 ou 1.
fn arrows(ui: &mut Ui) -> isize {
    let back = ui
        .add_sized([ARROW, 20.0], egui::Button::new("<"))
        .on_hover_text("son précédent")
        .clicked();
    let next = ui
        .add_sized([ARROW, 20.0], egui::Button::new(">"))
        .on_hover_text("son suivant")
        .clicked();
    isize::from(next) - isize::from(back)
}

/// Les notes d'une piste sur toute la boucle, avec la tête de lecture.
fn lane(ui: &mut Ui, song: &Song, i: usize, progress: f64) {
    let width = ui.available_width().max(100.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    let paint = ui.painter();
    paint.rect_filled(rect, CornerRadius::same(2), Color32::from_gray(30));
    let total = f64::from(song.ticks.max(1));
    let x = |tick: f64| rect.left() + narrow(tick / total) * rect.width();
    for bar in 1..(song.ticks / (4 * song.ppq)) {
        let at = x(f64::from(bar * 4 * song.ppq));
        paint.vline(at, rect.y_range(), (1.0, Color32::from_gray(60)));
    }
    for n in &song.parts[i].notes {
        let left = x(f64::from(n.start));
        let right = x(f64::from(n.start + n.len)).max(left + 2.0);
        let shade = u8::try_from(80 + u32::from(n.vel)).unwrap_or(u8::MAX);
        let note = egui::Rect::from_x_y_ranges(left..=right, (rect.top() + 3.0)..=(rect.bottom() - 3.0));
        paint.rect_filled(note, CornerRadius::ZERO, Color32::from_rgb(shade / 2, shade, shade));
    }
    let head = rect.left() + narrow(progress) * rect.width();
    paint.vline(head, rect.y_range(), (2.0, Color32::from_rgb(255, 170, 40)));
}

/// Une fraction (0 à 1) en coordonnée d'écran, au dix-millième près.
fn narrow(x: f64) -> f32 {
    let parts = u16::try_from(tresi_core::convert::count((x.clamp(0.0, 1.0) * 10_000.0).floor())).unwrap_or(10_000);
    f32::from(parts) / 10_000.0
}
