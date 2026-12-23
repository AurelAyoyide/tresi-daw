//! Un évènement MIDI daté, et leur ordre dans une piste.

/// Un évènement placé à un tick ; `order` départage les évènements d'un même tick (le plus petit d'abord).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimedEvent {
    /// Tick absolu.
    pub tick: u32,
    /// Rang à tick égal : à rang égal, l'ordre d'ajout est gardé (tri stable).
    pub order: u8,
    /// Les octets de l'évènement (statut et données).
    pub bytes: Vec<u8>,
}

impl TimedEvent {
    /// Un évènement de trois octets (statut, donnée 1, donnée 2).
    #[must_use]
    pub fn short(tick: u32, order: u8, status: u8, data1: u8, data2: u8) -> Self {
        Self {
            tick,
            order,
            bytes: vec![status, data1, data2],
        }
    }
}

/// Trie par tick puis par rang, en gardant l'ordre d'ajout à égalité (comme `Array.prototype.sort`).
pub fn sort_events(events: &mut [TimedEvent]) {
    events.sort_by_key(|e| (e.tick, e.order));
}

#[cfg(test)]
mod tests {
    use super::{TimedEvent, sort_events};

    #[test]
    fn stable_by_tick_then_order() {
        let mut events = vec![
            TimedEvent::short(10, 2, 1, 0, 0),
            TimedEvent::short(10, 0, 2, 0, 0),
            TimedEvent::short(0, 1, 3, 0, 0),
            TimedEvent::short(10, 0, 4, 0, 0),
        ];
        sort_events(&mut events);
        let statuses: Vec<u8> = events.iter().map(|e| e.bytes[0]).collect();
        assert_eq!(statuses, [3, 2, 4, 1]);
    }
}
