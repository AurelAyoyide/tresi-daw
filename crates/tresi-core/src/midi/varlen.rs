//! Les quantités de longueur variable du MIDI (7 bits par octet, bit haut = « la suite arrive »).

use crate::convert::narrow;

/// Ajoute `value` en longueur variable à la fin de `out` (norme MIDI).
pub fn write_varlen(out: &mut Vec<u8>, value: u32) {
    let mut groups = [0u8; 5];
    let mut count = 0;
    let mut rest = value;
    loop {
        groups[count] = narrow(rest & 0x7f);
        count += 1;
        rest >>= 7;
        if rest == 0 {
            break;
        }
    }
    for i in (0..count).rev() {
        out.push(if i == 0 { groups[i] } else { groups[i] | 0x80 });
    }
}

#[cfg(test)]
mod tests {
    use super::write_varlen;

    fn encode(value: u32) -> Vec<u8> {
        let mut out = Vec::new();
        write_varlen(&mut out, value);
        out
    }

    #[test]
    fn standard_examples() {
        assert_eq!(encode(0), [0x00]);
        assert_eq!(encode(0x7f), [0x7f]);
        assert_eq!(encode(0x80), [0x81, 0x00]);
        assert_eq!(encode(0x3fff), [0xff, 0x7f]);
        assert_eq!(encode(0x4000), [0x81, 0x80, 0x00]);
        assert_eq!(encode(0x0fff_ffff), [0xff, 0xff, 0xff, 0x7f]);
    }
}
