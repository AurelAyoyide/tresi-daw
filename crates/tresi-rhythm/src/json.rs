//! La boucle en JSON compact, dans un ordre de clés fixé (sorties de référence, échanges avec une application).

use std::fmt::{Display, Write};

use crate::note::{Extras, Note, Rhythm};

/// La boucle en JSON : clés dans l'ordre fixé, champs facultatifs seulement s'ils existent.
#[must_use]
pub fn rhythm_json(r: &Rhythm) -> String {
    let mut out = String::with_capacity(16 * 1024);
    let mut o = Object::open(&mut out);
    settings(&mut o, r);
    extras(&mut o, r);
    tracks(o.key("tracks"), r);
    o.close();
    out
}

/// Les réglages : le swing du boom bap se place entre la tonalité et le nombre de mesures.
fn settings(o: &mut Object<'_>, r: &Rhythm) {
    o.string("style", r.style.id());
    o.number("engineVersion", r.engine_version);
    o.number("seed", r.seed);
    o.number("tempo", r.tempo);
    o.number("energy", r.energy);
    o.number("key", r.key);
    if let Extras::BoomBap { swing } = r.extras {
        o.number("swing", swing);
    }
    o.number("bars", r.bars);
    o.number("ppq", r.ppq);
    o.number("loopTicks", r.loop_ticks);
}

/// Ce que chaque style ajoute après la grille.
fn extras(o: &mut Object<'_>, r: &Rhythm) {
    match r.extras {
        Extras::Drill { snare_skip } => o.number("snareSkip", snare_skip),
        Extras::BoomBap { .. } => o.string("bassVoice", "upright"),
        Extras::Rage { hat_mode } => o.number("hatMode", hat_mode),
        Extras::Trap | Extras::HoodTrap | Extras::SuperTrap | Extras::World => {}
    }
}

fn tracks(out: &mut String, r: &Rhythm) {
    let mut o = Object::open(out);
    for (key, notes) in &r.tracks {
        let out = o.key(key.id());
        out.push('[');
        for (i, n) in notes.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            note(out, n);
        }
        out.push(']');
    }
    o.close();
}

fn note(out: &mut String, n: &Note) {
    let mut o = Object::open(out);
    o.number("startTick", n.start_tick);
    o.number("durationTicks", n.duration_ticks);
    o.number("midi", n.midi);
    o.number("velocity", n.velocity);
    if n.open {
        o.raw("open", "true");
    }
    if let Some(from) = n.glide_from {
        o.number("glideFrom", from);
    }
    o.close();
}

/// Un objet JSON écrit clé après clé, dans l'ordre des appels. Les clés et les textes du moteur sont en ASCII simple,
/// sans guillemet ni barre oblique inverse : rien à échapper (vérifié en mode débogage).
struct Object<'a> {
    out: &'a mut String,
    empty: bool,
}

impl<'a> Object<'a> {
    fn open(out: &'a mut String) -> Self {
        out.push('{');
        Self { out, empty: true }
    }

    /// Écrit `"clé":` et rend la sortie, pour y écrire la valeur.
    fn key(&mut self, key: &str) -> &mut String {
        debug_assert!(is_plain(key), "clé à échapper : {key}");
        if !self.empty {
            self.out.push(',');
        }
        self.empty = false;
        self.out.push('"');
        self.out.push_str(key);
        self.out.push_str("\":");
        self.out
    }

    fn number(&mut self, key: &str, value: impl Display) {
        // Écrire dans une `String` ne peut pas échouer.
        let _ = write!(self.key(key), "{value}");
    }

    fn string(&mut self, key: &str, value: &str) {
        debug_assert!(is_plain(value), "texte à échapper : {value}");
        let out = self.key(key);
        out.push('"');
        out.push_str(value);
        out.push('"');
    }

    fn raw(&mut self, key: &str, value: &str) {
        self.key(key).push_str(value);
    }

    fn close(self) {
        self.out.push('}');
    }
}

fn is_plain(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\')
}
