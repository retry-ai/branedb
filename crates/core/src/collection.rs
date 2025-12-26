use crate::{Error, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::storage::Storage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDef {
    pub name: String,
    #[serde(rename = "type")]
    pub field_type: String,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub facet: bool,
    #[serde(default)]
    pub sort: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionSchema {
    pub name: String,
    pub fields: Vec<FieldDef>,
    #[serde(default)]
    pub default_sorting_field: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionInfo {
    pub name: String,
    pub num_documents: u64,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Storage {
    pub fn create_collection(&self, schema: &CollectionSchema) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        let schema_json = serde_json::to_string(schema)?;

        self.conn().execute(
            "INSERT INTO _collections (name, schema, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
            params![schema.name, schema_json, now, now],
        ).map_err(|e| {
            if let rusqlite::Error::SqliteFailure(err, _) = &e {
                if err.code == rusqlite::ErrorCode::ConstraintViolation {
                    return Error::InvalidSchema(format!("Collection '{}' already exists", schema.name));
                }
            }
            Error::Database(e)
        })?;

        Ok(())
    }

    pub fn get_collection(&self, name: &str) -> Result<CollectionInfo> {
        let mut stmt = self.conn().prepare(
            "SELECT name, schema, created_at, updated_at FROM _collections WHERE name = ?1",
        )?;

        let mut rows = stmt.query(params![name])?;

        if let Some(row) = rows.next()? {
            let num_docs: u64 = self.conn().query_row(
                "SELECT COUNT(*) FROM _documents WHERE collection = ?1",
                params![name],
                |r| r.get(0),
            )?;

            Ok(CollectionInfo {
                name: row.get(0)?,
                num_documents: num_docs,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        } else {
            Err(Error::NotFound(format!("Collection '{}' not found", name)))
        }
    }

    pub fn list_collections(&self) -> Result<Vec<CollectionInfo>> {
        let mut stmt = self
            .conn()
            .prepare("SELECT name, created_at, updated_at FROM _collections ORDER BY name")?;

        let mut collections = Vec::new();
        let mut rows = stmt.query([])?;

        while let Some(row) = rows.next()? {
            let name: String = row.get(0)?;
            let num_docs: u64 = self.conn().query_row(
                "SELECT COUNT(*) FROM _documents WHERE collection = ?1",
                params![&name],
                |r| r.get(0),
            )?;

            collections.push(CollectionInfo {
                name,
                num_documents: num_docs,
                created_at: row.get(1)?,
                updated_at: row.get(2)?,
            });
        }

        Ok(collections)
    }

    pub fn delete_collection(&self, name: &str) -> Result<()> {
        let changes = self
            .conn()
            .execute("DELETE FROM _collections WHERE name = ?1", params![name])?;

        if changes == 0 {
            return Err(Error::NotFound(format!("Collection '{}' not found", name)));
        }

        // Delete associated documents and edges
        self.conn().execute(
            "DELETE FROM _documents WHERE collection = ?1",
            params![name],
        )?;
        self.conn()
            .execute("DELETE FROM _edges WHERE collection = ?1", params![name])?;

        Ok(())
    }
}
