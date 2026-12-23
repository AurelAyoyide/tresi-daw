//! Le fichier MIDI : en-tête `MThd` de type 1, puis les pistes.

/// Assemble un fichier MIDI de type 1 à partir de pistes déjà enveloppées (`MTrk`).
///
/// # Panics
///
/// S'il y a plus de 65 535 pistes (le moteur en écrit au plus huit).
#[must_use]
pub fn smf_type1(ppq: u16, tracks: &[Vec<u8>]) -> Vec<u8> {
    let count = u16::try_from(tracks.len()).expect("trop de pistes MIDI");
    let mut out = Vec::with_capacity(14 + tracks.iter().map(Vec::len).sum::<usize>());
    out.extend_from_slice(b"MThd");
    out.extend_from_slice(&[0, 0, 0, 6, 0, 1]);
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(&ppq.to_be_bytes());
    for track in tracks {
        out.extend_from_slice(track);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::smf_type1;

    #[test]
    fn header() {
        let file = smf_type1(480, &[b"MTrk\0\0\0\0".to_vec()]);
        assert_eq!(
            &file[..14],
            &[b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 1, 0, 1, 0x01, 0xe0]
        );
        assert_eq!(file.len(), 22);
    }
}
