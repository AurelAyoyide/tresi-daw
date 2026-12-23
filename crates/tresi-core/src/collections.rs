//! Ensemble et table qui gardent l'ordre d'insertion, comme `Set` et `Map` du JavaScript.
//!
//! L'ordre d'un `Set` change la suite des tirages qui le parcourent : un `HashSet` ne le garde pas. Les ensembles du
//! moteur ont au plus une trentaine d'éléments : une recherche linéaire suffit.

/// Un ensemble ordonné par insertion (`Set` du JavaScript).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrderedSet<T> {
    items: Vec<T>,
}

impl<T: Copy + PartialEq> OrderedSet<T> {
    /// Un ensemble vide.
    #[must_use]
    pub const fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// `set.add(value)` : ajoute à la fin si la valeur n'y est pas.
    pub fn insert(&mut self, value: T) {
        if !self.contains(value) {
            self.items.push(value);
        }
    }

    /// `set.delete(value)`.
    pub fn remove(&mut self, value: T) {
        self.items.retain(|&v| v != value);
    }

    /// `set.has(value)`.
    #[must_use]
    pub fn contains(&self, value: T) -> bool {
        self.items.contains(&value)
    }

    /// `set.size`.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// `set.size === 0`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Les valeurs, dans l'ordre d'insertion.
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.items
    }
}

impl<T: Copy + PartialEq> FromIterator<T> for OrderedSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut set = Self::new();
        for value in iter {
            set.insert(value);
        }
        set
    }
}

/// Une table ordonnée par insertion (`Map` du JavaScript) : remplacer une valeur garde sa place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrderedMap<K, V> {
    entries: Vec<(K, V)>,
}

impl<K: Copy + PartialEq, V> OrderedMap<K, V> {
    /// Une table vide.
    #[must_use]
    pub const fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// `map.set(key, value)`.
    pub fn insert(&mut self, key: K, value: V) {
        match self.entries.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value,
            None => self.entries.push((key, value)),
        }
    }

    /// `map.get(key)`.
    #[must_use]
    pub fn get(&self, key: K) -> Option<&V> {
        self.entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    /// `map.has(key)`.
    #[must_use]
    pub fn contains_key(&self, key: K) -> bool {
        self.get(key).is_some()
    }

    /// `map.delete(key)`.
    pub fn remove(&mut self, key: K) {
        self.entries.retain(|(k, _)| *k != key);
    }

    /// `map.size`.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// `map.size === 0`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Les clés, dans l'ordre d'insertion.
    pub fn keys(&self) -> impl Iterator<Item = K> + '_ {
        self.entries.iter().map(|(k, _)| *k)
    }

    /// Les paires, dans l'ordre d'insertion.
    pub fn iter(&self) -> impl Iterator<Item = (K, &V)> + '_ {
        self.entries.iter().map(|(k, v)| (*k, v))
    }
}

#[cfg(test)]
mod tests {
    use super::{OrderedMap, OrderedSet};

    #[test]
    fn set_keeps_insertion_order() {
        let mut set: OrderedSet<i32> = [5, 1, 5, 3].into_iter().collect();
        assert_eq!(set.as_slice(), &[5, 1, 3]);
        set.remove(1);
        set.insert(0);
        assert_eq!(set.as_slice(), &[5, 3, 0]);
    }

    #[test]
    fn map_replacement_keeps_place() {
        let mut map = OrderedMap::new();
        map.insert(4, 'a');
        map.insert(2, 'b');
        map.insert(4, 'c');
        assert_eq!(map.iter().collect::<Vec<_>>(), vec![(4, &'c'), (2, &'b')]);
    }
}
