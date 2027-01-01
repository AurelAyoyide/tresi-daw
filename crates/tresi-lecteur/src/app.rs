//! L'état de la fenêtre : les boucles du dossier `ecoute/`, celle qu'on écoute, et comment joue chaque piste.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::audio::Player;
use crate::instrument::{self, Instrument};
use crate::kind::Kind;
use crate::library::{self, Sample};
use crate::loops;
use crate::render::{Voice, render};
use crate::song::Song;

/// Une piste de la boucle ouverte, telle que la fenêtre la règle.
pub struct Track {
    pub name: String,
    pub notes: usize,
    pub voice: Voice,
    /// L'échantillon choisi, parmi les fichiers de son genre.
    pub pick: usize,
    pub solo: bool,
    pub muted: bool,
}

impl Track {
    /// Le nom de ce qui joue la piste : son échantillon, son instrument, ou le synthé intégré.
    pub fn sound(&self) -> String {
        match (&self.voice.sample, &self.voice.instrument) {
            (Some(s), _) => s.name.clone(),
            (None, Some(i)) => i.name.clone(),
            (None, None) if self.voice.kind.sampled() => "aucun son".into(),
            (None, None) => "synthé intégré".into(),
        }
    }
}

/// Tout ce que montre la fenêtre.
pub struct App {
    pub ecoute: Option<PathBuf>,
    pub packs: Option<PathBuf>,
    pub loops: Vec<String>,
    pub current: Option<usize>,
    pub song: Option<Song>,
    pub tracks: Vec<Track>,
    pub note: String,
    pub status: String,
    pub player: Option<Player>,
    files: HashMap<(Kind, bool), Vec<PathBuf>>,
    cache: HashMap<PathBuf, Arc<Sample>>,
    instruments: HashMap<usize, Option<Arc<Instrument>>>,
    /// Le nom de la boucle en cours d'ouverture ou ouverte.
    opening: String,
}

impl App {
    /// Trouve le dossier `ecoute/`, les sons de FL Studio et la carte son.
    pub fn new() -> Self {
        let (player, status) = match Player::open() {
            Ok(p) => (Some(p), String::new()),
            Err(e) => (None, format!("Pas de son : {e}")),
        };
        let mut app = Self {
            ecoute: loops::find_ecoute(),
            packs: library::find_packs(),
            loops: Vec::new(),
            current: None,
            song: None,
            tracks: Vec::new(),
            note: String::new(),
            status,
            player,
            files: HashMap::new(),
            cache: HashMap::new(),
            instruments: HashMap::new(),
            opening: String::new(),
        };
        app.rescan();
        app
    }

    /// Relit la liste des boucles.
    pub fn rescan(&mut self) {
        self.loops = self.ecoute.as_deref().map_or_else(Vec::new, loops::list);
    }

    /// Ouvre une boucle et lui donne ses sons : le même son pour la même boucle, d'une écoute à l'autre.
    pub fn open(&mut self, index: usize) {
        let Some(name) = self.loops.get(index).cloned() else {
            return;
        };
        let Some(dir) = self.ecoute.clone() else { return };
        self.opening.clone_from(&name);
        let song = match std::fs::read(dir.join(&name).join("complet.mid"))
            .map_err(|e| e.to_string())
            .and_then(|b| Song::parse(&b))
        {
            Ok(song) => song,
            Err(e) => return self.status = format!("{name} : {e}"),
        };
        self.tracks = song
            .parts
            .iter()
            .map(|p| self.track(&name, &p.name, p.notes.len()))
            .collect();
        self.current = Some(index);
        self.note.clear();
        self.status = format!("{name} : {:.0} BPM, {} mesures", song.bpm, song.ticks / (4 * song.ppq));
        self.song = Some(song);
        self.refresh();
    }

    fn track(&mut self, song: &str, name: &str, notes: usize) -> Track {
        let kind = Kind::of(name);
        let count = self.choices(kind).len();
        let pick = if let Kind::Tone(t) = kind {
            instrument::default_for(t)
        } else if count == 0 {
            0
        } else {
            usize::try_from(hash(&format!("{song}/{name}")) % u64::try_from(count).unwrap_or(1)).unwrap_or(0)
        };
        let voice = Voice {
            kind,
            sample: None,
            instrument: None,
            gain: if kind.sampled() { 0.8 } else { 0.6 },
            audible: true,
        };
        let mut track = Track {
            name: name.into(),
            notes,
            voice,
            pick,
            solo: false,
            muted: false,
        };
        track.voice.sample = self.sample(kind, pick);
        track.voice.instrument = self.instrument(kind, pick);
        track
    }

    /// L'instrument `pick` de [`instrument::CHOICES`] pour une piste mélodique, chargé une fois ; le synthé intégré
    /// (aucun) au-delà de la liste ou si l'instrument ne se charge pas.
    fn instrument(&mut self, kind: Kind, pick: usize) -> Option<Arc<Instrument>> {
        let (Kind::Tone(_), Some(packs)) = (kind, self.packs.clone()) else {
            return None;
        };
        let folder = *instrument::CHOICES.get(pick)?;
        let loaded = self
            .instruments
            .entry(pick)
            .or_insert_with(|| Instrument::load(&packs, folder).map(Arc::new));
        loaded.clone()
    }

    /// Les échantillons d'un genre de son, lus une fois.
    pub fn choices(&mut self, kind: Kind) -> &[PathBuf] {
        let packs = self.packs.clone();
        let boom_bap = self.boom_bap();
        self.files
            .entry((kind, boom_bap))
            .or_insert_with(|| packs.map_or_else(Vec::new, |p| library::files(&p, kind, boom_bap)))
    }

    /// Vrai si la boucle ouverte est du boom bap : elle prend alors le kit boom bap.
    fn boom_bap(&self) -> bool {
        self.opening
            .rsplit('/')
            .next()
            .is_some_and(|n| n.starts_with("boombap"))
    }

    fn sample(&mut self, kind: Kind, pick: usize) -> Option<Arc<Sample>> {
        let path = self.choices(kind).get(pick)?.clone();
        if let Some(s) = self.cache.get(&path) {
            return Some(Arc::clone(s));
        }
        match library::load(&path) {
            Ok(s) => Some(Arc::clone(self.cache.entry(path).or_insert_with(|| Arc::new(s)))),
            Err(e) => {
                self.status = e;
                None
            }
        }
    }

    /// Passe une piste à l'échantillon suivant (`step` = 1) ou précédent (`step` = -1).
    pub fn shift(&mut self, track: usize, step: isize) {
        let Some(kind) = self.tracks.get(track).map(|t| t.voice.kind) else {
            return;
        };
        // Une piste mélodique passe d'un instrument à l'autre, puis au synthé intégré (le rang qui suit la liste).
        let count = if kind.sampled() {
            self.choices(kind).len()
        } else {
            instrument::CHOICES.len() + 1
        };
        if count == 0 {
            return;
        }
        let pick = self.tracks[track].pick.checked_add_signed(step).unwrap_or(count - 1) % count;
        self.tracks[track].pick = pick;
        self.tracks[track].voice.sample = self.sample(kind, pick);
        self.tracks[track].voice.instrument = self.instrument(kind, pick);
        self.refresh();
    }

    /// Refait le rendu après un réglage ; la lecture continue où elle en était.
    pub fn refresh(&mut self) {
        let solo = self.tracks.iter().any(|t| t.solo);
        for t in &mut self.tracks {
            t.voice.audible = !t.muted && (!solo || t.solo);
        }
        let (Some(song), Some(player)) = (&self.song, &self.player) else {
            return;
        };
        let voices: Vec<Voice> = self.tracks.iter().map(|t| t.voice.clone()).collect();
        player.set(render(song, &voices, player.rate));
    }

    /// Le nom du son de chaque piste échantillonnée, pour l'avis.
    pub fn sounds(&self) -> String {
        let named = self.tracks.iter().map(|t| format!("{} = {}", t.name, t.sound()));
        named.collect::<Vec<_>>().join(", ")
    }

    /// Écrit l'avis sur la boucle ouverte dans `ecoute/AVIS.md`.
    pub fn review(&mut self, good: bool) {
        let (Some(dir), Some(name)) = (
            self.ecoute.clone(),
            self.current.and_then(|i| self.loops.get(i).cloned()),
        ) else {
            return;
        };
        self.status = match loops::review(&dir, &name, good, &self.note, &self.sounds()) {
            Ok(path) => format!("Avis enregistré dans {}", path.display()),
            Err(e) => format!("Avis non enregistré : {e}"),
        };
        self.note.clear();
    }
}

/// Un hachage stable (FNV-1a) : le même nom donne toujours le même son.
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}
