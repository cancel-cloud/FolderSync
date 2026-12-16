use crate::*;
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};
pub struct Index {
    pub db: Connection,
    pub storage: PathBuf,
}

impl Index {
    /// Existing database only: never migrate, mark runs interrupted, or clean
    /// another worker's live staging/displacement journal.
    pub(crate) fn worker(storage: &Path) -> Result<Self> {
        let db = Connection::open_with_flags(
            storage.join("foldersync.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
        )?;
        db.busy_timeout(std::time::Duration::from_secs(30))?;
        db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
        anyhow::ensure!(
            db.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))? == 5,
            "Transfer worker requires initialized schema"
        );
        Ok(Self {
            db,
            storage: storage.to_path_buf(),
        })
    }
    pub fn open(storage: &Path) -> Result<Self> {
        std::fs::create_dir_all(storage.join("versions"))?;
        let db = Connection::open(storage.join("foldersync.sqlite3"))?;
        db.create_scalar_function(
            "foldersync_fold",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8
                | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |context| Ok(context.get::<String>(0)?.to_lowercase()),
        )?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        anyhow::ensure!(
            version <= 5,
            "Database schema is newer than this application; refusing downgrade"
        );
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; BEGIN IMMEDIATE;
 CREATE TABLE IF NOT EXISTS tasks(id TEXT PRIMARY KEY,json TEXT NOT NULL,root_a TEXT NOT NULL,root_b TEXT NOT NULL,generation INTEGER NOT NULL DEFAULT 0);
 CREATE TABLE IF NOT EXISTS entries(task TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,side TEXT NOT NULL,path TEXT NOT NULL,parent TEXT NOT NULL,json TEXT NOT NULL,digest TEXT NOT NULL,PRIMARY KEY(task,side,path));
 CREATE INDEX IF NOT EXISTS entries_parent ON entries(task,side,parent);
 CREATE INDEX IF NOT EXISTS entries_parent_path ON entries(task,side,parent,path);
 CREATE TABLE IF NOT EXISTS baseline(task TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,path TEXT NOT NULL,digest TEXT,PRIMARY KEY(task,path));
 CREATE TABLE IF NOT EXISTS merkle(task TEXT NOT NULL,side TEXT NOT NULL,path TEXT NOT NULL,digest TEXT NOT NULL,PRIMARY KEY(task,side,path));
 CREATE TABLE IF NOT EXISTS runs(id TEXT PRIMARY KEY,task TEXT NOT NULL,json TEXT NOT NULL,status TEXT NOT NULL,created INTEGER NOT NULL);
 CREATE INDEX IF NOT EXISTS runs_task ON runs(task,created DESC);
 CREATE TABLE IF NOT EXISTS journal(run TEXT NOT NULL,path TEXT NOT NULL,json TEXT NOT NULL,status TEXT NOT NULL,error TEXT,PRIMARY KEY(run,path));
 CREATE TABLE IF NOT EXISTS versions(id TEXT PRIMARY KEY,task TEXT NOT NULL,json TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS dirty(task TEXT NOT NULL,side TEXT NOT NULL,path TEXT NOT NULL,PRIMARY KEY(task,side,path));
 CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY,json TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS version_intents(id TEXT PRIMARY KEY,json TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS staging(path TEXT PRIMARY KEY,task TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS displaced(path TEXT PRIMARY KEY,task TEXT NOT NULL,relative TEXT NOT NULL,side TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS conflicts(task TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,path TEXT NOT NULL,json TEXT NOT NULL,PRIMARY KEY(task,path));
 CREATE TABLE IF NOT EXISTS baseline_reviews(task TEXT PRIMARY KEY REFERENCES tasks(id) ON DELETE CASCADE,json TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS recovery_tasks(id TEXT PRIMARY KEY,json TEXT NOT NULL,root_a TEXT NOT NULL,root_b TEXT NOT NULL,generation INTEGER NOT NULL,archived_at INTEGER NOT NULL);
 CREATE TABLE IF NOT EXISTS baseline_identity(task TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,side TEXT NOT NULL,path TEXT NOT NULL,file_id TEXT NOT NULL,json TEXT NOT NULL,PRIMARY KEY(task,side,path));
 CREATE INDEX IF NOT EXISTS baseline_identity_id ON baseline_identity(task,side,file_id);
 CREATE TABLE IF NOT EXISTS rename_links(task TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,origin TEXT NOT NULL,target TEXT NOT NULL,digest TEXT NOT NULL DEFAULT '',PRIMARY KEY(task,origin,target));
 CREATE INDEX IF NOT EXISTS rename_links_target ON rename_links(task,target);
 CREATE INDEX IF NOT EXISTS rename_links_digest ON rename_links(task,digest,origin);
 ")?;
        if version < 2 {
            db.execute_batch("ALTER TABLE entries ADD COLUMN index_generation INTEGER NOT NULL DEFAULT 0; ALTER TABLE entries ADD COLUMN file_id TEXT;")?;
        }
        db.execute_batch(
            "CREATE INDEX IF NOT EXISTS entries_identity ON entries(task,side,file_id);",
        )?;
        if version < 5 {
            db.execute_batch("INSERT OR IGNORE INTO baseline_identity SELECT e.task,e.side,e.path,COALESCE(e.file_id,''),e.json FROM entries e JOIN baseline b ON b.task=e.task AND b.path=e.path WHERE e.digest=b.digest AND e.digest!='directory'; UPDATE tasks SET generation=generation+1;")?;
        }
        db.execute_batch("PRAGMA user_version=5; COMMIT; UPDATE runs SET status='Interrupted' WHERE status='Applying';")?;
        Ok(Self {
            db,
            storage: storage.to_path_buf(),
        })
    }
    pub fn tasks(&self) -> Result<Vec<Task>> {
        let mut s = self.db.prepare("SELECT json FROM tasks ORDER BY id")?;
        let rows = s.query_map([], |r| r.get::<_, String>(0))?;
        rows.map(|r| Ok(serde_json::from_str(&r?)?)).collect()
    }
    pub fn task(&self, id: &str) -> Result<Task> {
        Ok(serde_json::from_str(&self.db.query_row(
            "SELECT json FROM tasks WHERE id=?",
            [id],
            |r| r.get::<_, String>(0),
        )?)?)
    }
    pub fn generation(&self, id: &str) -> Result<i64> {
        Ok(self
            .db
            .query_row("SELECT generation FROM tasks WHERE id=?", [id], |r| {
                r.get(0)
            })?)
    }
    pub fn recovery_context(&self, id: &str) -> Result<(Task, bool, i64, String, String)> {
        let (json,archived,generation,a,b):(String,bool,i64,String,String)=self.db.query_row(
            "SELECT json,0,generation,root_a,root_b FROM tasks WHERE id=?1 UNION ALL SELECT json,1,generation,root_a,root_b FROM recovery_tasks WHERE id=?1 LIMIT 1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
        Ok((serde_json::from_str(&json)?, archived, generation, a, b))
    }
    pub fn roots(&self, id: &str) -> Result<(String, String)> {
        Ok(self
            .db
            .query_row("SELECT root_a,root_b FROM tasks WHERE id=?", [id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?)
    }
    pub fn entry(&self, task: &str, side: &str, path: &str) -> Result<Option<Entry>> {
        let json: Option<String> = self
            .db
            .prepare_cached("SELECT json FROM entries WHERE task=? AND side=? AND path=?")?
            .query_row(params![task, side, path], |r| r.get(0))
            .optional()?;
        json.map(|j| Ok(serde_json::from_str(&j)?)).transpose()
    }
    pub fn descendants(&self, task: &str, side: &str, path: &str) -> Result<Vec<String>> {
        let prefix = format!("{path}/");
        let mut s = self
            .db
            .prepare("SELECT path FROM entries WHERE task=? AND side=? AND path>=? AND path<?")?;
        let rows = s.query_map(params![task, side, prefix, format!("{path}0")], |r| {
            r.get(0)
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn put_entry(
        &self,
        task: &str,
        side: &str,
        key: &str,
        entry: Option<&Entry>,
    ) -> Result<()> {
        if let Some(e) = entry {
            let parent = key.rsplit_once('/').map(|p| p.0).unwrap_or("");
            self.db.execute(
                "INSERT OR REPLACE INTO entries VALUES(?,?,?,?,?,?,(SELECT generation FROM tasks WHERE id=?),?)",
                params![task, side, key, parent, serde_json::to_string(e)?, e.digest,task,e.file_id],
            )?;
        } else {
            self.db.execute(
                "DELETE FROM entries WHERE task=? AND side=? AND path=?",
                params![task, side, key],
            )?;
        }
        Ok(())
    }
    pub fn put_tree(&mut self, task: &str, side: &str, tree: &Tree) -> Result<()> {
        let tx = self.db.transaction()?;
        // A full verification has already hashed every file. Avoid deleting
        // and reinserting a whole side if every stored file attribute still matches.
        let unchanged = {
            let mut stmt = tx.prepare("SELECT path,parent,json,digest,file_id FROM entries WHERE task=? AND side=? ORDER BY path")?;
            let mut rows = stmt.query(params![task, side])?;
            let mut matches = true;
            for (key, entry) in tree {
                let Some(row) = rows.next()? else {
                    matches = false;
                    break;
                };
                if row.get_ref(0)?.as_str()? != key
                    || row.get_ref(1)?.as_str()? != key.rsplit_once('/').map_or("", |p| p.0)
                    || row.get_ref(2)?.as_str()? != serde_json::to_string(entry)?
                    || row.get_ref(3)?.as_str()? != entry.digest
                    || row.get_ref(4)?.as_str_or_null()? != entry.file_id.as_deref()
                {
                    matches = false;
                    break;
                }
            }
            matches && rows.next()?.is_none()
        };
        if unchanged {
            tx.execute("UPDATE entries SET index_generation=(SELECT generation FROM tasks WHERE id=?1) WHERE task=?1 AND side=?2 AND index_generation != (SELECT generation FROM tasks WHERE id=?1)",params![task,side])?;
        } else {
            tx.execute(
                "DELETE FROM entries WHERE task=? AND side=?",
                params![task, side],
            )?;
            {
                let mut s = tx.prepare("INSERT INTO entries VALUES(?,?,?,?,?,?,(SELECT generation FROM tasks WHERE id=?),?)")?;
                for (k, e) in tree {
                    s.execute(params![
                        task,
                        side,
                        k,
                        k.rsplit_once('/').map(|p| p.0).unwrap_or(""),
                        serde_json::to_string(e)?,
                        e.digest,
                        task,
                        e.file_id
                    ])?;
                }
            }
        }
        tx.commit()?;
        let keys = tree.keys().cloned().collect();
        self.update_ancestors(task, side, &keys)
    }
    pub fn update_ancestors(&self, task: &str, side: &str, keys: &BTreeSet<String>) -> Result<()> {
        // Directory digests are derived index data. Persist the complete update
        // atomically rather than flushing once for every parent directory.
        let transaction = self.db.unchecked_transaction()?;
        let mut parents = BTreeSet::from([String::new()]);
        for key in keys {
            if self.entry(task, side, key)?.is_some_and(|e| e.directory) {
                parents.insert(key.clone());
            } else {
                self.db.execute(
                    "DELETE FROM merkle WHERE task=? AND side=? AND path=?",
                    params![task, side, key],
                )?;
            }
            let mut p = key.as_str();
            while let Some((parent, _)) = p.rsplit_once('/') {
                parents.insert(parent.to_string());
                p = parent;
            }
        }
        let mut parents: Vec<_> = parents.into_iter().collect();
        parents.sort_by_key(|p| {
            std::cmp::Reverse(p.matches('/').count() + usize::from(!p.is_empty()))
        });
        for parent in parents {
            let mut h = blake3::Hasher::new();
            let mut s=self.db.prepare_cached("SELECT path,digest,json FROM entries WHERE task=? AND side=? AND parent=? ORDER BY path")?;
            let rows = s.query_map(params![task, side, parent], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?;
            for row in rows {
                let (path, mut digest, json) = row?;
                let e: Entry = serde_json::from_str(&json)?;
                if e.directory {
                    digest = self
                        .db
                        .query_row(
                            "SELECT digest FROM merkle WHERE task=? AND side=? AND path=?",
                            params![task, side, path],
                            |r| r.get(0),
                        )
                        .optional()?
                        .unwrap_or(digest);
                }
                h.update(path.as_bytes());
                h.update(&[0]);
                h.update(digest.as_bytes());
                h.update(&[0]);
            }
            self.db.execute(
                "INSERT OR REPLACE INTO merkle VALUES(?,?,?,?)",
                params![task, side, parent, h.finalize().to_hex().to_string()],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }
    pub fn baseline(
        &self,
        task: &str,
    ) -> Result<std::collections::BTreeMap<String, Option<String>>> {
        let mut s = self
            .db
            .prepare("SELECT path,digest FROM baseline WHERE task=?")?;
        let rows = s.query_map([task], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn conflict_paths(&self, task: &str) -> Result<Vec<String>> {
        let mut statement = self
            .db
            .prepare("SELECT path FROM conflicts WHERE task=? ORDER BY path")?;
        let rows = statement.query_map([task], |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn plan(&self, id: &str) -> Result<Plan> {
        let (json, status): (String, String) =
            self.db
                .query_row("SELECT json,status FROM runs WHERE id=?", [id], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
        let mut plan: Plan = serde_json::from_str(&json)?;
        plan.status = status;
        Ok(plan)
    }
    pub fn put_plan(&self, p: &Plan) -> Result<()> {
        let tx = self.db.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO runs VALUES(?,?,?,?,?)",
            params![
                p.id,
                p.task.id,
                serde_json::to_string(p)?,
                p.status,
                p.created_at as i64
            ],
        )?;
        // Retain the latest 100 ordinary plans plus every recovery/in-flight run.
        // This never prunes baselines, dirty work or protected version catalogs.
        tx.execute("DELETE FROM journal WHERE run IN (SELECT id FROM runs WHERE task=? AND status NOT IN ('Applying','Interrupted') ORDER BY rowid DESC LIMIT -1 OFFSET 100)",[&p.task.id])?;
        tx.execute("DELETE FROM runs WHERE id IN (SELECT id FROM runs WHERE task=? AND status NOT IN ('Applying','Interrupted') ORDER BY rowid DESC LIMIT -1 OFFSET 100)",[&p.task.id])?;
        tx.commit()?;
        Ok(())
    }
    pub fn history(&self, task: &str) -> Result<Vec<Plan>> {
        let mut s = self.db.prepare(
            "SELECT json,status FROM runs WHERE task=? ORDER BY created DESC,rowid DESC LIMIT 100",
        )?;
        let rows = s.query_map([task], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        rows.map(|r| {
            let (j, status) = r?;
            let mut p: Plan = serde_json::from_str(&j)?;
            p.status = status;
            Ok(p)
        })
        .collect()
    }
    pub fn versions(&self, task: &str) -> Result<Vec<Version>> {
        let mut s = self
            .db
            .prepare("SELECT json FROM versions WHERE task=? ORDER BY rowid DESC")?;
        let rows = s.query_map([task], |r| r.get::<_, String>(0))?;
        rows.map(|r| Ok(serde_json::from_str(&r?)?)).collect()
    }
}

#[cfg(test)]
mod performance_tests {
    use super::*;

    #[test]
    fn ordered_children_query_work_scales_with_children_instead_of_the_entire_tree() {
        let dir = tempfile::tempdir().unwrap();
        let index = Index::open(dir.path()).unwrap();
        index
            .db
            .execute("INSERT INTO tasks VALUES('task','{}','A','B',0)", [])
            .unwrap();
        let tx = index.db.unchecked_transaction().unwrap();
        for i in 0..10_000 {
            let parent = format!("group-{:03}", i / 100);
            let path = format!("{parent}/f{i:05}");
            tx.execute(
                "INSERT INTO entries VALUES('task','A',?,?,'{}','digest',0,NULL)",
                params![path, parent],
            )
            .unwrap();
        }
        tx.commit().unwrap();
        let mut statement = index.db.prepare("SELECT path,digest,json FROM entries WHERE task=? AND side=? AND parent=? ORDER BY path").unwrap();
        let rows: Vec<String> = statement
            .query_map(params!["task", "A", "group-099"], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(rows.len(), 100);
        let steps = statement.get_status(rusqlite::StatementStatus::VmStep);
        assert!(
            steps < 2_000,
            "Reading 100 ordered children must not inspect 10,000 siblings; executed {steps} SQL VM steps"
        );
    }
}
