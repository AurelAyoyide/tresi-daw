//! La sortie son : la carte son par défaut joue en boucle le rendu courant. Changer le rendu (un volume, un son)
//! garde la position de lecture.

use std::sync::{Arc, Mutex, PoisonError};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};

/// Ce que partagent la fenêtre et la carte son.
#[derive(Default)]
struct Shared {
    buffer: Arc<Vec<f64>>,
    pos: usize,
    playing: bool,
}

/// La lecture en cours ; le flux s'arrête quand on la lâche.
pub struct Player {
    shared: Arc<Mutex<Shared>>,
    _stream: Stream,
    /// Échantillons par seconde de la carte son.
    pub rate: u32,
}

impl Player {
    /// Ouvre la carte son par défaut.
    pub fn open() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("aucune sortie son")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, &config, &shared),
            SampleFormat::I16 => build::<i16>(&device, &config, &shared),
            SampleFormat::U16 => build::<u16>(&device, &config, &shared),
            SampleFormat::I32 => build::<i32>(&device, &config, &shared),
            other => Err(format!("format de sortie non pris en charge : {other}")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            shared,
            _stream: stream,
            rate: config.sample_rate,
        })
    }

    fn with<R>(&self, f: impl FnOnce(&mut Shared) -> R) -> R {
        f(&mut self.shared.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Remplace le rendu ; la position reste la même si elle tient dans le nouveau.
    pub fn set(&self, buffer: Vec<f64>) {
        self.with(|s| {
            s.pos = if s.pos < buffer.len() { s.pos } else { 0 };
            s.buffer = Arc::new(buffer);
        });
    }

    /// Lance ou arrête la lecture ; l'arrêt revient au début.
    pub fn play(&self, on: bool) {
        self.with(|s| {
            s.playing = on;
            if !on {
                s.pos = 0;
            }
        });
    }

    pub fn playing(&self) -> bool {
        self.with(|s| s.playing)
    }

    /// Où en est la lecture, de 0 à 1.
    pub fn progress(&self) -> f64 {
        self.with(|s| {
            if s.buffer.is_empty() {
                0.0
            } else {
                ratio(s.pos, s.buffer.len())
            }
        })
    }
}

fn ratio(a: usize, b: usize) -> f64 {
    let real = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    real(a) / real(b)
}

fn build<T>(device: &cpal::Device, config: &StreamConfig, shared: &Arc<Mutex<Shared>>) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f64>,
{
    let channels = usize::from(config.channels.max(1));
    let shared = Arc::clone(shared);
    let fill = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
        let mut s = shared.lock().unwrap_or_else(PoisonError::into_inner);
        let len = s.buffer.len();
        for frame in data.chunks_mut(channels) {
            let x = if s.playing && len > 0 { s.buffer[s.pos] } else { 0.0 };
            if s.playing && len > 0 {
                s.pos = (s.pos + 1) % len;
            }
            frame.fill(T::from_sample(x));
        }
    };
    device
        .build_output_stream(*config, fill, |e| eprintln!("son : {e}"), None)
        .map_err(|e| e.to_string())
}
