use anyhow::Result;
use rusqlite::{params, OptionalExtension};

impl super::Database {
    // ── App Settings (SQLite-based persistence, works on Android) ──

    /// 获取单个设置项（文件库走无锁 WAL 并发只读连接，避免批量导库期间读取设置项阻塞）
    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        self.with_read_conn(|c| {
            let result = c
                .query_row(
                    "SELECT value FROM app_settings WHERE key = ?1",
                    params![key],
                    |r| r.get(0),
                )
                .optional()?;
            Ok(result)
        })
    }

    /// 保存设置项（插入或更新）
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        let c = self.conn();
        c.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value],
        )?;
        Ok(())
    }

    /// Batch-save settings. Any failed write rolls back the entire batch.
    pub fn set_settings_batch(&self, settings: &[(&str, &str)]) -> Result<()> {
        let mut c = self.conn();
        let transaction = c.transaction()?;

        for (key, value) in settings {
            transaction.execute(
                "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                params![key, value],
            )?;
        }

        transaction.commit()?;
        Ok(())
    }

    /// 获取所有设置项（文件库走无锁 WAL 并发只读连接，单次读全表替代多次开连接）
    pub fn get_all_settings(&self) -> Result<std::collections::HashMap<String, String>> {
        self.with_read_conn(|c| {
            let mut stmt = c.prepare("SELECT key, value FROM app_settings")?;
            let rows =
                stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            let mut map = std::collections::HashMap::new();
            for row in rows {
                let (k, v) = row?;
                map.insert(k, v);
            }
            Ok(map)
        })
    }

    /// 按需读取指定键集合的设置项（避免拉取无关的大体积设置值），文件库走无锁 WAL 并发只读连接
    pub fn get_settings_subset(
        &self,
        keys: &[&str],
    ) -> anyhow::Result<std::collections::HashMap<String, String>> {
        if keys.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        self.with_read_conn(|c| {
            let placeholders = (1..=keys.len())
                .map(|i| format!("?{i}"))
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!("SELECT key, value FROM app_settings WHERE key IN ({placeholders})");
            let mut stmt = c.prepare(&sql)?;
            let rows = stmt.query_map(rusqlite::params_from_iter(keys.iter().copied()), |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            let mut map = std::collections::HashMap::with_capacity(keys.len());
            for row in rows {
                let (k, v) = row?;
                map.insert(k, v);
            }
            Ok(map)
        })
    }

    // ── 搜索结果缓存 / Search Cache ──

    /// 查询缓存（未过期才返回）/ Get cached search results if not expired
    pub fn get_search_cache(&self, query_hash: &str) -> Result<Option<String>> {
        let c = self.conn();
        let mut stmt = c.prepare(
            "SELECT results_json FROM search_cache \
             WHERE query_hash = ?1 AND expires_at > datetime('now')",
        )?;
        let result = stmt
            .query_row(params![query_hash], |r| r.get::<_, String>(0))
            .ok();
        Ok(result)
    }

    /// 写入搜索缓存（TTL 24h）/ Write search cache with 24h TTL
    pub fn set_search_cache(
        &self,
        query_hash: &str,
        query_text: &str,
        results_json: &str,
        source: &str,
    ) -> Result<()> {
        let c = self.conn();
        c.execute(
            "INSERT OR REPLACE INTO search_cache (query_hash, query_text, results_json, source, created_at, expires_at) \
             VALUES (?1, ?2, ?3, ?4, datetime('now'), datetime('now', '+24 hours'))",
            params![query_hash, query_text, results_json, source],
        )?;
        Ok(())
    }

    /// 清理过期缓存 / Purge expired cache entries
    pub fn purge_expired_cache(&self) -> Result<usize> {
        let c = self.conn();
        let deleted = c.execute(
            "DELETE FROM search_cache WHERE expires_at <= datetime('now')",
            [],
        )?;
        Ok(deleted)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Database;

    #[test]
    fn set_settings_batch_persists_all_values_together() {
        let db = Database::init(":memory:").expect("test database should initialize");
        db.set_setting("AI_BASE_URL", "https://old.example.com")
            .expect("initial setting should save");

        db.set_settings_batch(&[
            ("AI_BASE_URL", "https://api.example.com"),
            ("AI_MODEL", "example-model"),
            ("GEMINI_CLI_ENABLED", "true"),
        ])
        .expect("settings batch should save");

        assert_eq!(
            db.get_setting("AI_BASE_URL")
                .expect("saved setting should be readable"),
            Some("https://api.example.com".to_string())
        );
        assert_eq!(
            db.get_setting("AI_MODEL")
                .expect("saved setting should be readable"),
            Some("example-model".to_string())
        );
        assert_eq!(
            db.get_setting("GEMINI_CLI_ENABLED")
                .expect("saved setting should be readable"),
            Some("true".to_string())
        );
    }

    #[test]
    fn get_settings_subset_fetches_requested_keys_and_skips_unrelated() {
        let db = Database::init(":memory:").expect("test database should initialize");
        let large_blob = "x".repeat(65_536);
        db.set_settings_batch(&[
            ("AI_BASE_URL", "https://api.example.com"),
            ("AI_MODEL", "example-model"),
            ("UNRELATED_LARGE_HISTORY", &large_blob),
            ("OTHER_KEY", "ignored"),
        ])
        .expect("settings batch should save");

        let empty = db
            .get_settings_subset(&[])
            .expect("empty subset should succeed");
        assert!(empty.is_empty());

        let subset = db
            .get_settings_subset(&["AI_BASE_URL", "AI_MODEL", "MISSING_KEY"])
            .expect("subset query should succeed");
        assert_eq!(subset.len(), 2);
        assert_eq!(
            subset.get("AI_BASE_URL").map(String::as_str),
            Some("https://api.example.com")
        );
        assert_eq!(
            subset.get("AI_MODEL").map(String::as_str),
            Some("example-model")
        );
        assert!(!subset.contains_key("UNRELATED_LARGE_HISTORY"));
        assert!(!subset.contains_key("OTHER_KEY"));
        assert!(!subset.contains_key("MISSING_KEY"));
    }
}
