//! Les WAV compressés de FL Studio : un en-tête WAV dont le morceau `data` contient un flux Ogg Vorbis complet (format
//! 0x674F). Les sons des dossiers `Drums` et `Instruments` sont rangés ainsi.

use std::io::Cursor;

/// Le flux Ogg d'un fichier WAV compressé, s'il en a un : le contenu du morceau `data`, à sa longueur exacte (ce qui
/// suit n'est pas du son).
fn ogg_stream(bytes: &[u8]) -> Option<&[u8]> {
    let at = bytes.windows(4).position(|w| w == b"data")?;
    let size = bytes.get(at + 4..at + 8)?;
    let size = usize::try_from(u32::from_le_bytes(size.try_into().ok()?)).ok()?;
    let stream = bytes.get(at + 8..)?;
    let stream = stream.get(..size).unwrap_or(stream);
    stream.starts_with(b"OggS").then_some(stream)
}

/// Vrai si le fichier est un WAV compressé en Ogg Vorbis.
pub fn is_vorbis(bytes: &[u8]) -> bool {
    bytes.starts_with(b"RIFF") && ogg_stream(bytes).is_some()
}

/// Le son mono (moyenne des canaux, de -1 à 1) et sa fréquence d'un WAV compressé en Ogg Vorbis.
pub fn decode(bytes: &[u8]) -> Result<(Vec<f64>, u32), String> {
    let stream = ogg_stream(bytes).ok_or("pas de flux Ogg")?;
    let mut reader = lewton::inside_ogg::OggStreamReader::new(Cursor::new(stream)).map_err(|e| e.to_string())?;
    let channels = usize::from(reader.ident_hdr.audio_channels.max(1));
    let rate = reader.ident_hdr.audio_sample_rate;
    let scale = 1.0 / (32_768.0 * f64::from(reader.ident_hdr.audio_channels.max(1)));
    let mut out = Vec::new();
    // Les fichiers de FL Studio finissent par une page que le décodeur prend pour un nouvel en-tête : le son lu
    // jusque-là est complet, on s'y arrête.
    loop {
        match reader.read_dec_packet_itl() {
            Ok(Some(packet)) => out.extend(
                packet
                    .chunks(channels)
                    .map(|frame| frame.iter().map(|&s| f64::from(s)).sum::<f64>() * scale),
            ),
            Err(e) if out.is_empty() => return Err(e.to_string()),
            Ok(None) | Err(_) => break,
        }
    }
    Ok((out, rate))
}

#[cfg(test)]
mod tests {
    use super::is_vorbis;

    #[test]
    fn only_a_wav_carrying_an_ogg_stream_is_vorbis() {
        let mut file = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0".to_vec();
        file.extend(b"data\x04\0\0\0OggS then other bytes");
        assert!(is_vorbis(&file));
        assert!(!is_vorbis(b"RIFF\0\0\0\0WAVEdata\0\0\0\0\x01\x02"));
        assert!(!is_vorbis(b"OggS without a wav header"));
    }
}
