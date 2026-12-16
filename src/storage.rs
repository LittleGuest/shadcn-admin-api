
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use async_trait::async_trait;
use moka::{
    Expiry,
    future::Cache,
    ops::compute::{CompResult, Op},
};
use sa_token_plugin_axum::sa_token_adapter::storage::{SaStorage, ScanPage, StorageResult};

const DEFAULT_CAPACITY: u64 = 100_000;

#[derive(Clone, Debug)]
enum StoredValue {
    Scalar(String),
    List(Vec<String>),
}

#[derive(Clone, Debug)]
struct CachedValue {
    value: StoredValue,
    expire_at: Option<Instant>,
}

impl CachedValue {
    fn scalar(value: impl Into<String>, ttl: Option<Duration>) -> Self {
        Self::new(StoredValue::Scalar(value.into()), ttl)
    }

    fn list(values: Vec<String>, ttl: Option<Duration>) -> Self {
        Self::new(StoredValue::List(values), ttl)
    }

    fn new(value: StoredValue, ttl: Option<Duration>) -> Self {
        Self {
            value,
            expire_at: ttl.and_then(|ttl| Instant::now().checked_add(ttl)),
        }
    }

    fn is_expired(&self) -> bool {
        self.expire_at
            .is_some_and(|deadline| deadline <= Instant::now())
    }

    fn touch(&mut self, ttl: Option<Duration>) {
        self.expire_at = ttl.and_then(|ttl| Instant::now().checked_add(ttl));
    }

    fn remaining(&self, now: Instant) -> Option<Duration> {
        self.expire_at
            .map(|deadline| deadline.saturating_duration_since(now))
    }
}

struct EntryExpiry;

impl Expiry<String, CachedValue> for EntryExpiry {
    fn expire_after_create(
        &self,
        _key: &String,
        value: &CachedValue,
        created_at: Instant,
    ) -> Option<Duration> {
        value.remaining(created_at)
    }

    fn expire_after_read(
        &self,
        _key: &String,
        value: &CachedValue,
        read_at: Instant,
        _duration_until_expiry: Option<Duration>,
        _last_modified_at: Instant,
    ) -> Option<Duration> {
        value.remaining(read_at)
    }

    fn expire_after_update(
        &self,
        _key: &String,
        value: &CachedValue,
        updated_at: Instant,
        _duration_until_expiry: Option<Duration>,
    ) -> Option<Duration> {
        value.remaining(updated_at)
    }
}

#[derive(Clone, Debug)]
pub struct MokaStorage {
    cache: Cache<String, CachedValue>,
}

impl MokaStorage {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    pub fn with_capacity(capacity: u64) -> Self {
        let cache = Cache::builder()
            .max_capacity(capacity)
            .expire_after(EntryExpiry)
            .build();
        Self { cache }
    }

    async fn bump(&self, key: &str, delta: i64) -> StorageResult<i64> {
        let result = self
            .cache
            .entry(key.to_owned())
            .and_compute_with(|maybe| async move {
                let mut current = 0;
                let expire_at = match maybe.filter(|entry| !entry.value().is_expired()) {
                    Some(entry) => {
                        let cached = entry.into_value();
                        if let StoredValue::Scalar(text) = &cached.value {
                            current = text.parse::<i64>().unwrap_or(0);
                        }
                        cached.expire_at
                    }
                    None => None,
                };
                Op::Put(CachedValue {
                    value: StoredValue::Scalar((current + delta).to_string()),
                    expire_at,
                })
            })
            .await;

        Ok(match result.into_entry() {
            Some(entry) => match entry.into_value().value {
                StoredValue::Scalar(text) => text.parse::<i64>().unwrap_or(0),
                StoredValue::List(_) => 0,
            },
            None => 0,
        })
    }

    async fn current(&self, key: &str) -> Option<CachedValue> {
        self.cache.get(key).await.filter(|value| !value.is_expired())
    }
}

impl Default for MokaStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SaStorage for MokaStorage {
    async fn get(&self, key: &str) -> StorageResult<Option<String>> {
        Ok(match self.current(key).await.map(|value| value.value) {
            Some(StoredValue::Scalar(text)) => Some(text),
            _ => None,
        })
    }

    async fn set(&self, key: &str, value: &str, ttl: Option<Duration>) -> StorageResult<()> {
        self.cache
            .insert(key.to_owned(), CachedValue::scalar(value, ttl))
            .await;
        Ok(())
    }

    async fn delete(&self, key: &str) -> StorageResult<()> {
        self.cache.remove(key).await;
        Ok(())
    }

    async fn exists(&self, key: &str) -> StorageResult<bool> {
        Ok(match self.current(key).await.map(|value| value.value) {
            Some(StoredValue::Scalar(_)) => true,
            Some(StoredValue::List(members)) => !members.is_empty(),
            None => false,
        })
    }

    async fn expire(&self, key: &str, ttl: Duration) -> StorageResult<()> {
        let Some(deadline) = Instant::now().checked_add(ttl) else {
            return Ok(());
        };
        let _ = self
            .cache
            .entry(key.to_owned())
            .and_compute_with(|maybe| async move {
                match maybe.filter(|entry| !entry.value().is_expired()) {
                    Some(entry) => {
                        let mut value = entry.into_value();
                        value.expire_at = Some(deadline);
                        Op::Put(value)
                    }
                    None => Op::Nop,
                }
            })
            .await;
        Ok(())
    }

    async fn ttl(&self, key: &str) -> StorageResult<Option<Duration>> {
        Ok(self
            .current(key)
            .await
            .and_then(|value| value.remaining(Instant::now())))
    }

    async fn incr(&self, key: &str) -> StorageResult<i64> {
        self.bump(key, 1).await
    }

    async fn decr(&self, key: &str) -> StorageResult<i64> {
        self.bump(key, -1).await
    }

    async fn clear(&self) -> StorageResult<()> {
        self.cache.invalidate_all();
        self.cache.run_pending_tasks().await;
        Ok(())
    }

    async fn set_if_absent(
        &self,
        key: &str,
        value: &str,
        ttl: Option<Duration>,
    ) -> StorageResult<bool> {
        let result = self
            .cache
            .entry(key.to_owned())
            .and_compute_with(|maybe| {
                let occupied = maybe.is_some_and(|entry| !entry.value().is_expired());
                async move {
                    if occupied {
                        Op::Nop
                    } else {
                        Op::Put(CachedValue::scalar(value, ttl))
                    }
                }
            })
            .await;
        Ok(matches!(result, CompResult::Inserted(_)))
    }

    async fn get_del(&self, key: &str) -> StorageResult<Option<String>> {
        let result = self
            .cache
            .entry(key.to_owned())
            .and_compute_with(|maybe| {
                let removable = maybe.as_ref().is_some_and(|entry| {
                    !entry.value().is_expired()
                        && matches!(entry.value().value, StoredValue::Scalar(_))
                });
                async move {
                    if removable {
                        Op::Remove
                    } else {
                        Op::Nop
                    }
                }
            })
            .await;
        Ok(match result {
            CompResult::Removed(entry) => match entry.into_value().value {
                StoredValue::Scalar(text) => Some(text),
                StoredValue::List(_) => None,
            },
            _ => None,
        })
    }

    async fn compare_and_swap(
        &self,
        key: &str,
        expected: Option<&str>,
        new_value: &str,
        ttl: Option<Duration>,
    ) -> StorageResult<bool> {
        let result = self
            .cache
            .entry(key.to_owned())
            .and_compute_with(|maybe| {
                let current = maybe.filter(|entry| !entry.value().is_expired());
                let matched = match (&current, expected) {
                    (None, None) => true,
                    (Some(entry), Some(expected)) => matches!(
                        &entry.value().value,
                        StoredValue::Scalar(text) if text.as_str() == expected
                    ),
                    _ => false,
                };
                async move {
                    if matched {
                        Op::Put(CachedValue::scalar(new_value, ttl))
                    } else {
                        Op::Nop
                    }
                }
            })
            .await;
        Ok(matches!(
            result,
            CompResult::Inserted(_) | CompResult::ReplacedWith(_)
        ))
    }

    async fn compare_and_delete(&self, key: &str, expected: &str) -> StorageResult<bool> {
        let result = self
            .cache
            .entry(key.to_owned())
            .and_compute_with(|maybe| {
                let matched = maybe.is_some_and(|entry| {
                    !entry.value().is_expired()
                        && matches!(
                            &entry.value().value,
                            StoredValue::Scalar(text) if text.as_str() == expected
                        )
                });
                async move {
                    if matched {
                        Op::Remove
                    } else {
                        Op::Nop
                    }
                }
            })
            .await;
        Ok(matches!(result, CompResult::Removed(_)))
    }

    async fn list_push(
        &self,
        key: &str,
        member: &str,
        unique: bool,
        ttl: Option<Duration>,
    ) -> StorageResult<usize> {
        let result = self
            .cache
            .entry(key.to_owned())
            .and_compute_with(|maybe| {
                let current = maybe
                    .filter(|entry| !entry.value().is_expired())
                    .map(|entry| entry.into_value());
                async move {
                    let Some(mut cached) = current else {
                        return Op::Put(CachedValue::list(vec![member.to_owned()], ttl));
                    };
                    match &mut cached.value {
                        StoredValue::List(members) => {
                            if !(unique && members.iter().any(|existing| existing == member)) {
                                members.push(member.to_owned());
                            }
                            cached.touch(ttl);
                            Op::Put(cached)
                        }
                        StoredValue::Scalar(_) => Op::Nop,
                    }
                }
            })
            .await;

        Ok(match result.into_entry() {
            Some(entry) => match entry.into_value().value {
                StoredValue::List(members) => members.len(),
                StoredValue::Scalar(_) => 0,
            },
            None => 0,
        })
    }

    async fn list_remove(&self, key: &str, member: &str) -> StorageResult<bool> {
        let removed = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&removed);
        let _ = self
            .cache
            .entry(key.to_owned())
            .and_compute_with(move |maybe| {
                let flag = Arc::clone(&flag);
                let current = maybe
                    .filter(|entry| !entry.value().is_expired())
                    .map(|entry| entry.into_value());
                async move {
                    let Some(mut cached) = current else {
                        return Op::Nop;
                    };
                    match &mut cached.value {
                        StoredValue::List(members) => {
                            let before = members.len();
                            members.retain(|existing| existing != member);
                            if members.len() == before {
                                Op::Nop
                            } else {
                                flag.store(true, Ordering::SeqCst);
                                Op::Put(cached)
                            }
                        }
                        StoredValue::Scalar(_) => Op::Nop,
                    }
                }
            })
            .await;
        Ok(removed.load(Ordering::SeqCst))
    }

    async fn list_range(
        &self,
        key: &str,
        start: usize,
        limit: Option<usize>,
    ) -> StorageResult<Vec<String>> {
        Ok(match self.current(key).await.map(|value| value.value) {
            Some(StoredValue::List(members)) => members
                .into_iter()
                .skip(start)
                .take(limit.unwrap_or(usize::MAX))
                .collect(),
            _ => Vec::new(),
        })
    }

    async fn list_len(&self, key: &str) -> StorageResult<usize> {
        Ok(match self.current(key).await.map(|value| value.value) {
            Some(StoredValue::List(members)) => members.len(),
            _ => 0,
        })
    }

    async fn scan(&self, pattern: &str, cursor: u64, limit: usize) -> StorageResult<ScanPage> {
        let mut keys: Vec<String> = self
            .cache
            .iter()
            .filter(|(_, value)| !value.is_expired())
            .filter(|(_, value)| matches!(&value.value, StoredValue::Scalar(_)))
            .map(|(key, _)| key.as_ref().clone())
            .filter(|key| glob_matches(pattern, key))
            .collect();
        keys.sort();

        let start = cursor as usize;
        if start >= keys.len() || limit == 0 {
            return Ok(ScanPage {
                keys: Vec::new(),
                next_cursor: 0,
            });
        }
        let end = (start + limit).min(keys.len());
        let next_cursor = if end >= keys.len() { 0 } else { end as u64 };
        Ok(ScanPage {
            keys: keys.get(start..end).unwrap_or_default().to_vec(),
            next_cursor,
        })
    }
}

fn glob_matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    let (mut star, mut resume) = (None, 0);

    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            resume = t;
            p += 1;
        } else if let Some(star_index) = star {
            p = star_index + 1;
            resume += 1;
            t = resume;
        } else {
            return false;
        }
    }

    pattern[p..].iter().all(|ch| *ch == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn set_get_delete() {
        let storage = MokaStorage::new();
        storage.set("k", "v", None).await.unwrap();
        assert_eq!(storage.get("k").await.unwrap(), Some("v".into()));
        assert!(storage.exists("k").await.unwrap());
        storage.delete("k").await.unwrap();
        assert_eq!(storage.get("k").await.unwrap(), None);
        assert!(!storage.exists("k").await.unwrap());
    }

    #[tokio::test]
    async fn entries_expire_after_ttl() {
        let storage = MokaStorage::new();
        storage
            .set("short", "v", Some(Duration::from_millis(50)))
            .await
            .unwrap();
        storage.set("long", "v", Some(Duration::from_secs(60))).await.unwrap();
        assert_eq!(storage.get("short").await.unwrap(), Some("v".into()));

        tokio::time::sleep(Duration::from_millis(120)).await;
        assert_eq!(storage.get("short").await.unwrap(), None);
        let ttl = storage.ttl("long").await.unwrap().unwrap();
        assert!(ttl > Duration::from_secs(50) && ttl <= Duration::from_secs(60));
    }

    #[tokio::test]
    async fn expire_updates_ttl_on_existing_key() {
        let storage = MokaStorage::new();
        storage.set("k", "v", None).await.unwrap();
        assert_eq!(storage.ttl("k").await.unwrap(), None);
        storage.expire("k", Duration::from_secs(30)).await.unwrap();
        let ttl = storage.ttl("k").await.unwrap().unwrap();
        assert!(ttl > Duration::from_secs(20) && ttl <= Duration::from_secs(30));
    }

    #[tokio::test]
    async fn set_if_absent_and_get_del() {
        let storage = MokaStorage::new();
        assert!(storage.set_if_absent("n1", "v", None).await.unwrap());
        assert!(!storage.set_if_absent("n1", "v2", None).await.unwrap());
        assert_eq!(storage.get("n1").await.unwrap(), Some("v".into()));
        assert_eq!(storage.get_del("n1").await.unwrap(), Some("v".into()));
        assert_eq!(storage.get_del("n1").await.unwrap(), None);
    }

    #[tokio::test]
    async fn compare_and_swap_and_delete() {
        let storage = MokaStorage::new();
        storage.set("k", "old", None).await.unwrap();
        assert!(
            !storage
                .compare_and_swap("k", Some("wrong"), "new", None)
                .await
                .unwrap()
        );
        assert_eq!(storage.get("k").await.unwrap(), Some("old".into()));
        assert!(
            storage
                .compare_and_swap("k", Some("old"), "new", None)
                .await
                .unwrap()
        );
        assert_eq!(storage.get("k").await.unwrap(), Some("new".into()));
        assert!(!storage.compare_and_delete("k", "wrong").await.unwrap());
        assert!(storage.compare_and_delete("k", "new").await.unwrap());
        assert!(!storage.exists("k").await.unwrap());
    }

    #[tokio::test]
    async fn incr_and_decr_are_atomic() {
        let storage = Arc::new(MokaStorage::new());
        let mut handles = Vec::new();
        for _ in 0..50 {
            let storage = Arc::clone(&storage);
            handles.push(tokio::spawn(async move { storage.incr("count").await.unwrap() }));
        }
        for handle in handles {
            handle.await.unwrap();
        }
        assert_eq!(storage.get("count").await.unwrap(), Some("50".into()));
        assert_eq!(storage.decr("count").await.unwrap(), 49);
    }

    #[tokio::test]
    async fn list_push_remove_range_len() {
        let storage = MokaStorage::new();
        assert_eq!(storage.list_push("list", "a", true, None).await.unwrap(), 1);
        assert_eq!(storage.list_push("list", "a", true, None).await.unwrap(), 1);
        assert_eq!(storage.list_push("list", "b", false, None).await.unwrap(), 2);
        assert_eq!(
            storage.list_range("list", 0, None).await.unwrap(),
            vec!["a".to_string(), "b".to_string()]
        );
        assert_eq!(storage.list_len("list").await.unwrap(), 2);
        assert!(storage.list_remove("list", "a").await.unwrap());
        assert!(!storage.list_remove("list", "missing").await.unwrap());
        assert_eq!(storage.list_len("list").await.unwrap(), 1);
    }

    #[tokio::test]
    async fn scan_pages_glob_matches() {
        let storage = MokaStorage::new();
        for index in 0..5 {
            storage
                .set(&format!("sa:token:{index}"), "v", None)
                .await
                .unwrap();
        }
        storage.set("x-sa:token:y", "v", None).await.unwrap();

        let first = storage.scan("sa:token:*", 0, 2).await.unwrap();
        assert_eq!(first.keys.len(), 2);
        assert_ne!(first.next_cursor, 0);

        let rest = storage
            .scan("sa:token:*", first.next_cursor, 10)
            .await
            .unwrap();
        assert_eq!(rest.next_cursor, 0);
        let mut all = first.keys;
        all.extend(rest.keys);
        assert_eq!(all.len(), 5);

        let question = storage.scan("sa:token:?", 0, 10).await.unwrap();
        assert_eq!(question.keys.len(), 5);
        assert_eq!(storage.scan("sa:token:?", 0, 10).await.unwrap().next_cursor, 0);
    }

    #[tokio::test]
    async fn clear_removes_everything() {
        let storage = MokaStorage::new();
        storage.set("a", "1", None).await.unwrap();
        storage.list_push("b", "x", false, None).await.unwrap();
        storage.clear().await.unwrap();
        assert!(!storage.exists("a").await.unwrap());
        assert!(!storage.exists("b").await.unwrap());
    }

    #[test]
    fn glob_supports_star_and_question_mark() {
        assert!(glob_matches("sa:token:*", "sa:token:abc"));
        assert!(!glob_matches("sa:token:*", "x-sa:token:abc"));
        assert!(glob_matches("sa:token:?", "sa:token:a"));
        assert!(!glob_matches("sa:token:?", "sa:token:ab"));
        assert!(glob_matches("*", "anything"));
    }
}
