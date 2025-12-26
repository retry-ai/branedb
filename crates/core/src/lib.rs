//! BraneDB - Embedded search engine with native graph support
//!
//! "Query the surface. Access the bulk."

pub mod collection;
pub mod error;
pub mod storage;

pub use collection::{CollectionInfo, CollectionSchema, FieldDef};
pub use error::{Error, Result};

/// BraneDB database instance
pub struct Brane {
    storage: storage::Storage,
}

impl Brane {
    /// Open a database at the given path
    pub fn open(path: &str) -> Result<Self> {
        let storage = if path == ":memory:" {
            storage::Storage::memory()?
        } else {
            storage::Storage::open(path)?
        };
        Ok(Self { storage })
    }

    /// Create a new collection
    pub fn create_collection(&self, schema: CollectionSchema) -> Result<()> {
        self.storage.create_collection(&schema)
    }

    /// Get collection info
    pub fn get_collection(&self, name: &str) -> Result<CollectionInfo> {
        self.storage.get_collection(name)
    }

    /// List all collections
    pub fn list_collections(&self) -> Result<Vec<CollectionInfo>> {
        self.storage.list_collections()
    }

    /// Delete a collection
    pub fn delete_collection(&self, name: &str) -> Result<()> {
        self.storage.delete_collection(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_collection() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "companies".to_string(),
            fields: vec![
                FieldDef {
                    name: "name".to_string(),
                    field_type: "string".to_string(),
                    optional: false,
                    facet: false,
                    sort: false,
                },
                FieldDef {
                    name: "type".to_string(),
                    field_type: "string".to_string(),
                    optional: false,
                    facet: true,
                    sort: false,
                },
            ],
            default_sorting_field: None,
        };

        db.create_collection(schema).unwrap();

        let info = db.get_collection("companies").unwrap();
        assert_eq!(info.name, "companies");
        assert_eq!(info.num_documents, 0);
    }

    #[test]
    fn test_list_collections() {
        let db = Brane::open(":memory:").unwrap();

        let schema1 = CollectionSchema {
            name: "companies".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };

        let schema2 = CollectionSchema {
            name: "domains".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };

        db.create_collection(schema1).unwrap();
        db.create_collection(schema2).unwrap();

        let collections = db.list_collections().unwrap();
        assert_eq!(collections.len(), 2);
    }

    #[test]
    fn test_delete_collection() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "test".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };

        db.create_collection(schema).unwrap();
        db.delete_collection("test").unwrap();

        let result = db.get_collection("test");
        assert!(result.is_err());
    }
}