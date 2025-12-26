//! BraneDB - Embedded search engine with native graph support
//!
//! "Query the surface. Access the bulk."

pub mod collection;
pub mod document;
pub mod error;
pub mod storage;

pub use collection::{CollectionInfo, CollectionSchema, FieldDef};
pub use document::Document;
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

    // Collection operations

    pub fn create_collection(&self, schema: CollectionSchema) -> Result<()> {
        self.storage.create_collection(&schema)
    }

    pub fn get_collection(&self, name: &str) -> Result<CollectionInfo> {
        self.storage.get_collection(name)
    }

    pub fn list_collections(&self) -> Result<Vec<CollectionInfo>> {
        self.storage.list_collections()
    }

    pub fn delete_collection(&self, name: &str) -> Result<()> {
        self.storage.delete_collection(name)
    }

    // Document operations

    pub fn insert_document(&self, collection: &str, doc: Document) -> Result<()> {
        self.storage.insert_document(collection, &doc)
    }

    pub fn upsert_document(&self, collection: &str, doc: Document) -> Result<()> {
        self.storage.upsert_document(collection, &doc)
    }

    pub fn get_document(&self, collection: &str, id: &str) -> Result<Document> {
        self.storage.get_document(collection, id)
    }

    pub fn delete_document(&self, collection: &str, id: &str) -> Result<()> {
        self.storage.delete_document(collection, id)
    }

    pub fn get_edges(&self, collection: &str, source: &str) -> Result<Vec<(String, String)>> {
        self.storage.get_edges(collection, source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
            ],
            default_sorting_field: None,
        };

        db.create_collection(schema).unwrap();

        let info = db.get_collection("companies").unwrap();
        assert_eq!(info.name, "companies");
        assert_eq!(info.num_documents, 0);
    }

    #[test]
    fn test_insert_and_get_document() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "companies".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        let doc = Document {
            id: "company:123".to_string(),
            data: json!({
                "name": "Acme Oy",
                "type": "company",
                "status": "active"
            }),
        };

        db.insert_document("companies", doc).unwrap();

        let retrieved = db.get_document("companies", "company:123").unwrap();
        assert_eq!(retrieved.id, "company:123");
        assert_eq!(retrieved.data["name"], "Acme Oy");
    }

    #[test]
    fn test_document_with_edges() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        let company = Document {
            id: "company:123".to_string(),
            data: json!({
                "name": "Acme Oy",
                "owns": ["domain:acme.fi", "domain:acme.com"],
                "classified_as": ["tol:62010"]
            }),
        };

        db.insert_document("entities", company).unwrap();

        let edges = db.get_edges("entities", "company:123").unwrap();
        assert_eq!(edges.len(), 3);

        // Check edge types
        let owns_edges: Vec<_> = edges.iter().filter(|(_, t)| t == "owns").collect();
        assert_eq!(owns_edges.len(), 2);
    }

    #[test]
    fn test_upsert_document() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "companies".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        let doc1 = Document {
            id: "company:123".to_string(),
            data: json!({ "name": "Acme Oy", "status": "active" }),
        };
        db.upsert_document("companies", doc1).unwrap();

        let doc2 = Document {
            id: "company:123".to_string(),
            data: json!({ "name": "Acme Oy Updated", "status": "inactive" }),
        };
        db.upsert_document("companies", doc2).unwrap();

        let retrieved = db.get_document("companies", "company:123").unwrap();
        assert_eq!(retrieved.data["name"], "Acme Oy Updated");
        assert_eq!(retrieved.data["status"], "inactive");
    }

    #[test]
    fn test_delete_document() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "companies".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        let doc = Document {
            id: "company:123".to_string(),
            data: json!({ "name": "Acme Oy" }),
        };
        db.insert_document("companies", doc).unwrap();
        db.delete_document("companies", "company:123").unwrap();

        let result = db.get_document("companies", "company:123");
        assert!(result.is_err());
    }
}