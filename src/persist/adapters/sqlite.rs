use std::sync::{Arc, Mutex};

use crate::persist::adapters::adapter::PersistAdapter;
use rusqlite::Connection;

pub struct PersistAdaptSQLLite {
    connection: Arc<Mutex<Connection>>,
}

struct Note {
    name: String,
    content: String,
}

impl PersistAdaptSQLLite {
    pub fn new() -> Self {
        let connection = Arc::new(Mutex::new(
            Connection::open("store/notes.db").unwrap_or_else(|_| {
                Connection::open_in_memory().expect("Failed to work with SQLLite")
            }),
        ));

        {
            connection
                .lock()
                .expect("Failed to lock connection mutex")
                .execute(
                    "CREATE TABLE IF NOT EXISTS note (
                        name     TEXT NOT NULL,
                        content  TEXT NOT NULL
                    )",
                    (), // empty list of parameters.
                )
                .expect("Failed to create table in SQLLite");
        }

        Self { connection }
    }
}

impl PersistAdapter for PersistAdaptSQLLite {
    fn insert(&mut self, name: String, content: String) {
        let note = Note {
            name: name.clone(),
            content: content.clone(),
        };

        self.connection
            .lock()
            .expect("Failed to lock connection mutex")
            .execute(
                "INSERT INTO note (name, content) VALUES (?1, ?2)",
                (note.name, note.content),
            )
            .expect("Failed to insert note into SQLLite");
    }

    fn get(&mut self, name: String) -> Option<String> {
        let safe_connection = self
            .connection
            .lock()
            .expect("Failed to lock connection mutex");

        let mut stmt = safe_connection
            .prepare("SELECT content FROM note WHERE name = ?1")
            .ok()?;

        let mut rows = stmt
            .query_map([name], |row| {
                let content: String = row.get(0)?;
                Ok(content)
            })
            .ok()?;

        if let Some(result) = rows.next() {
            return result.ok();
        }

        None
    }

    fn delete(&mut self, name: String) -> bool {
        let affected = self
            .connection
            .lock()
            .expect("Failed to lock connection mutex")
            .execute("DELETE FROM note WHERE name = ?1", [name])
            .expect("Failed to delete note from SQLLite");

        affected > 0
    }

    fn list_keys(&self) -> Vec<String> {
        let safe_connection = self
            .connection
            .lock()
            .expect("Failed to lock connection mutex");

        let mut stmt = safe_connection
            .prepare("SELECT name FROM note")
            .expect("Failed to prepare statement for listing keys");
        
        let note_iter = stmt
            .query_map([], |row| {
                let name: String = row.get(0)?;
                Ok(name)
            })
            .expect("Failed to query map for listing keys");

        let mut keys = Vec::new();
        
        for note in note_iter {
            if let Ok(name) = note {
                keys.push(name);
            }
        }

        keys
    }
}
