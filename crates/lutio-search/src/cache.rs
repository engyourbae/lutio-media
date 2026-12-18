use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
struct CacheEntry<V> {
    value: V,
    expires_at_ms: i64,
    last_access_seq: u64,
}

/// Bounded in-memory LRU/TTL cache preventing unbounded RAM growth during heavy searching.
#[derive(Debug)]
pub struct BoundedTtlCache<V: Clone> {
    max_entries: usize,
    ttl_ms: i64,
    seq: Mutex<u64>,
    map: Mutex<HashMap<String, CacheEntry<V>>>,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl<V: Clone> BoundedTtlCache<V> {
    pub fn new(max_entries: usize, ttl_ms: i64) -> Self {
        Self {
            max_entries: max_entries.clamp(8, 500),
            ttl_ms: ttl_ms.max(1_000),
            seq: Mutex::new(0),
            map: Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&self, key: &str) -> Option<V> {
        let now = now_ms();
        let mut map = self.map.lock().ok()?;
        let next_seq = {
            let mut s = self.seq.lock().ok()?;
            *s = s.wrapping_add(1);
            *s
        };
        if let Some(entry) = map.get_mut(key) {
            if entry.expires_at_ms > now {
                entry.last_access_seq = next_seq;
                return Some(entry.value.clone());
            }
            map.remove(key);
        }
        None
    }

    pub fn insert(&self, key: String, value: V) {
        let now = now_ms();
        let Ok(mut map) = self.map.lock() else { return };
        let next_seq = {
            let Ok(mut s) = self.seq.lock() else { return };
            *s = s.wrapping_add(1);
            *s
        };
        map.retain(|_, entry| entry.expires_at_ms > now);
        if map.len() >= self.max_entries && !map.contains_key(&key) {
            if let Some(oldest_key) = map
                .iter()
                .min_by_key(|(_, entry)| entry.last_access_seq)
                .map(|(k, _)| k.clone())
            {
                map.remove(&oldest_key);
            }
        }
        map.insert(
            key,
            CacheEntry {
                value,
                expires_at_ms: now.saturating_add(self.ttl_ms),
                last_access_seq: next_seq,
            },
        );
    }

    pub fn clear(&self) {
        if let Ok(mut map) = self.map.lock() {
            map.clear();
        }
    }

    pub fn len(&self) -> usize {
        self.map.lock().map(|m| m.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
