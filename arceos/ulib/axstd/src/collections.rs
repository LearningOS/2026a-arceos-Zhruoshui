pub use alloc::collections::*;

use alloc::vec::Vec;
use core::hash::{Hash, Hasher};

struct SimpleHasher(u64);

impl SimpleHasher {
    fn new() -> Self {
        Self(0xcbf29ce484222325)
    }
}

impl Hasher for SimpleHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

fn hash_key<K: Hash>(key: &K) -> usize {
    let mut hasher = SimpleHasher::new();
    key.hash(&mut hasher);
    hasher.finish() as usize
}

pub struct HashMap<K, V> {
    buckets: Vec<Vec<(K, V)>>,
    len: usize,
}

impl<K, V> HashMap<K, V> {
    pub fn new() -> Self {
        Self {
            buckets: Vec::new(),
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.buckets
            .iter()
            .flat_map(|bucket| bucket.iter().map(|(k, v)| (k, v)))
    }
}

impl<K: Hash + Eq, V> HashMap<K, V> {
    fn resize(&mut self, new_cap: usize) {
        let mut new_buckets = Vec::with_capacity(new_cap);
        for _ in 0..new_cap {
            new_buckets.push(Vec::new());
        }
        for bucket in self.buckets.drain(..) {
            for (k, v) in bucket {
                let idx = hash_key(&k) % new_cap;
                new_buckets[idx].push((k, v));
            }
        }
        self.buckets = new_buckets;
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if self.buckets.is_empty() {
            self.resize(16);
        } else if (self.len + 1) * 4 > self.buckets.len() * 3 {
            self.resize(self.buckets.len() * 2);
        }

        let idx = hash_key(&key) % self.buckets.len();
        for (k, v) in &mut self.buckets[idx] {
            if *k == key {
                return Some(core::mem::replace(v, value));
            }
        }
        self.buckets[idx].push((key, value));
        self.len += 1;
        None
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        if self.buckets.is_empty() {
            return None;
        }
        let idx = hash_key(key) % self.buckets.len();
        for (k, v) in &self.buckets[idx] {
            if k == key {
                return Some(v);
            }
        }
        None
    }
}
