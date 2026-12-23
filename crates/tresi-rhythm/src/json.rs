//! La boucle en JSON, octet pour octet comme `JSON.stringify` du JavaScript (pour la parité et la liaison WASM).

use std::fmt::Write;

use crate::note::{Extras, Note, Rhythm};

/// `JSON.stringify(rhythm)` : mêmes clés, même ordre, mêmes champs facultatifs.
#[must_use]
pub fn rhythm_json(r: &Rhythm) -> String {
    let mut out = String::with_capacity(16 * 1024);
    let _ = write!(
        out,
        r#"{{"style":"{}","engineVersion":{},"seed":{},"tempo":{},"energy":{},"key":{}"#,
        r.style.id(),
        r.engine_version,
        r.seed,
        r.tempo,
        r.energy,
        r.key
    );
    if let Extras::BoomBap { swing } = r.extras {
        let _ = write!(out, r#","swing":{swing}"#);
    }
    let _ = write!(
        out,
        r#","bars":{},"ppq":{},"loopTicks":{}"#,
        r.bars, r.ppq, r.loop_ticks
    );
    match r.extras {
        Extras::Drill { snare_skip } => {
            let _ = write!(out, r#","snareSkip":{snare_skip}"#);
        }
        Extras::BoomBap { .. } => out.push_str(r#","bassVoice":"upright""#),
        Extras::Rage { hat_mode } => {
            let _ = write!(out, r#","hatMode":{hat_mode}"#);
        }
        Extras::Trap => {}
    }
    out.push_str(r#","tracks":{"#);
    for (i, (key, notes)) in r.tracks.iter().enumerate() {
        let _ = write!(out, r#"{}"{}":["#, if i == 0 { "" } else { "," }, key.id());
        for (j, note) in notes.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            write_note(&mut out, note);
        }
        out.push(']');
    }
    out.push_str("}}");
    out
}

fn write_note(out: &mut String, n: &Note) {
    let _ = write!(
        out,
        r#"{{"startTick":{},"durationTicks":{},"midi":{},"velocity":{}"#,
        n.start_tick, n.duration_ticks, n.midi, n.velocity
    );
    if n.open {
        out.push_str(r#","open":true"#);
    }
    if let Some(from) = n.glide_from {
        let _ = write!(out, r#","glideFrom":{from}"#);
    }
    out.push('}');
}
