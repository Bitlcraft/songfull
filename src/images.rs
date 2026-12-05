//! Cover / artist picture loader with disk cache.

use poll_promise::Promise;
use std::collections::HashMap;
use std::sync::Arc;

use crate::storage::cache_dir;
use crate::util::{get_bytes, hash_str};

pub type ImgBytes = Arc<[u8]>;

#[derive(Default)]
pub struct Images {
    map: HashMap<String, Promise<Option<ImgBytes>>>,
    in_flight: usize,
}

impl Images {
    /// Returns the image bytes if loaded; starts loading otherwise.
    pub fn get(&mut self, key: &str) -> Option<ImgBytes> {
        if let Some(p) = self.map.get(key) {
            return p.ready().cloned().flatten();
        }
        if self.in_flight > 24 {
            self.in_flight = self.map.values().filter(|p| p.ready().is_none()).count();
            if self.in_flight > 24 {
                return None;
            }
        }
        self.in_flight += 1;
        let k = key.to_string();
        let p = Promise::spawn_thread("img", move || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| load(&k))).ok().flatten()
        });
        self.map.insert(key.to_string(), p);
        None
    }
}

fn load(key: &str) -> Option<ImgBytes> {
    if let Some(path) = key.strip_prefix("embedded:") {
        return crate::providers::local::embedded_cover(std::path::Path::new(path)).map(Into::into);
    }
    let cp = cache_dir("img").join(format!("{:016x}", hash_str(key)));
    if let Ok(b) = std::fs::read(&cp) {
        return Some(b.into());
    }
    let b = get_bytes(key).ok()?;
    if b.len() < 100 {
        return None;
    }
    let _ = std::fs::write(&cp, &b);
    Some(b.into())
}

pub fn uri(key: &str) -> String {
    format!("bytes://img/{:016x}", hash_str(key))
}
