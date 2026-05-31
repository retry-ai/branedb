use crate::{Error, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use crate::storage::Storage;

/// Field definition within a type schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDef {
    pub name: String,
    #[serde(rename = "type", default)]
    pub field_type: FieldType,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub facet: bool,
    #[serde(default, alias = "sort")]
    pub sortable: bool,
    #[serde(default)]
    pub searchable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Supported field types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Number,
    Boolean,
    Array,
    Object,
    /// Reference to another document (edge)
    Reference,
    /// Any type (no validation)
    Any,
}

impl Default for FieldType {
    fn default() -> Self {
        FieldType::Any
    }
}

// Support deserializing from legacy string format
impl From<&str> for FieldType {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "string" => FieldType::String,
            "number" | "int" | "integer" | "float" => FieldType::Number,
            "boolean" | "bool" => FieldType::Boolean,
            "array" => FieldType::Array,
            "object" => FieldType::Object,
            "reference" | "ref" => FieldType::Reference,
            _ => FieldType::Any,
        }
    }
}

/// Type definition - a schema for documents with a specific _type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDef {
    pub name: String,
    #[serde(default)]
    pub fields: Vec<FieldDef>,
    /// If true, documents of this type are validated against the schema
    #[serde(default)]
    pub strict: bool,
    /// If true (and strict), allow fields not defined in schema
    #[serde(default = "default_true")]
    pub allow_extra_fields: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// If true, include document ID in full-text search index
    #[serde(default)]
    pub search_document_id: bool,
}

fn default_true() -> bool {
    true
}

impl Default for TypeDef {
    fn default() -> Self {
        TypeDef {
            name: "_default".to_string(),
            fields: vec![],
            strict: false,
            allow_extra_fields: true,
            description: None,
            search_document_id: false,
        }
    }
}

/// Collection configuration with type-based schemas
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionSchema {
    pub name: String,
    /// Type definitions for this collection
    #[serde(default)]
    pub types: HashMap<String, TypeDef>,
    /// Default type for documents without _type field
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_type: Option<String>,
    /// Whether to automatically extract edges from array fields
    #[serde(default = "default_true")]
    pub auto_extract_edges: bool,
    /// Default sorting field for searches
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_sorting_field: Option<String>,
    /// Legacy field support for backwards compatibility
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<FieldDef>,
    /// Whether temporal features (snapshots) are enabled for this collection
    #[serde(default)]
    pub temporal_enabled: bool,
}

impl Default for CollectionSchema {
    fn default() -> Self {
        CollectionSchema {
            name: String::new(),
            types: HashMap::new(),
            default_type: None,
            auto_extract_edges: true,
            default_sorting_field: None,
            fields: vec![],
            temporal_enabled: false,
        }
    }
}

/// Collection info returned by list/get operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionInfo {
    pub name: String,
    pub num_documents: u64,
    #[serde(default)]
    pub num_types: usize,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Validation error details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual: Option<String>,
}

/// Result of document validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc_type: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<ValidationError>,
}

impl CollectionSchema {
    /// Get the type definition for a document based on its _type field
    pub fn get_type_for_doc(&self, doc: &Value) -> Option<&TypeDef> {
        let type_name = doc
            .get("_type")
            .and_then(|v| v.as_str())
            .or(self.default_type.as_deref());

        type_name.and_then(|name| self.types.get(name))
    }

    /// Validate a document against its type schema
    pub fn validate_document(&self, doc: &Value) -> ValidationResult {
        let type_name = doc
            .get("_type")
            .and_then(|v| v.as_str())
            .map(String::from)
            .or_else(|| self.default_type.clone());

        let type_def = type_name
            .as_ref()
            .and_then(|name| self.types.get(name));

        // No type definition or not strict - always valid
        let Some(type_def) = type_def else {
            return ValidationResult {
                valid: true,
                doc_type: type_name,
                errors: vec![],
            };
        };

        if !type_def.strict {
            return ValidationResult {
                valid: true,
                doc_type: Some(type_def.name.clone()),
                errors: vec![],
            };
        }

        let mut errors = Vec::new();
        let obj = match doc.as_object() {
            Some(o) => o,
            None => {
                errors.push(ValidationError {
                    field: "_root".to_string(),
                    message: "Document must be an object".to_string(),
                    expected: Some("object".to_string()),
                    actual: Some(value_type_name(doc).to_string()),
                });
                return ValidationResult {
                    valid: false,
                    doc_type: Some(type_def.name.clone()),
                    errors,
                };
            }
        };

        // Check required fields
        for field in &type_def.fields {
            let value = obj.get(&field.name);

            if value.is_none() || value == Some(&Value::Null) {
                if !field.optional {
                    errors.push(ValidationError {
                        field: field.name.clone(),
                        message: format!("Required field '{}' is missing", field.name),
                        expected: Some(format!("{:?}", field.field_type).to_lowercase()),
                        actual: None,
                    });
                }
                continue;
            }

            // Type check
            let value = value.unwrap();
            if !validate_field_type(value, &field.field_type) {
                errors.push(ValidationError {
                    field: field.name.clone(),
                    message: format!("Field '{}' has wrong type", field.name),
                    expected: Some(format!("{:?}", field.field_type).to_lowercase()),
                    actual: Some(value_type_name(value).to_string()),
                });
            }
        }

        // Check for extra fields if not allowed
        if !type_def.allow_extra_fields {
            let defined_fields: std::collections::HashSet<_> =
                type_def.fields.iter().map(|f| f.name.as_str()).collect();

            for key in obj.keys() {
                // Skip special fields
                if key == "id" || key == "_type" {
                    continue;
                }
                if !defined_fields.contains(key.as_str()) {
                    errors.push(ValidationError {
                        field: key.clone(),
                        message: format!("Unexpected field '{}' not in schema", key),
                        expected: None,
                        actual: Some(value_type_name(&obj[key]).to_string()),
                    });
                }
            }
        }

        ValidationResult {
            valid: errors.is_empty(),
            doc_type: Some(type_def.name.clone()),
            errors,
        }
    }

    /// Migrate from legacy field-based schema to type-based
    pub fn migrate_legacy(&mut self) {
        if !self.fields.is_empty() && self.types.is_empty() {
            // Convert legacy fields to a _default type
            let default_type = TypeDef {
                name: "_default".to_string(),
                fields: self.fields.clone(),
                strict: false,
                allow_extra_fields: true,
                description: Some("Migrated from legacy schema".to_string()),
                search_document_id: false,
            };
            self.types.insert("_default".to_string(), default_type);
            self.default_type = Some("_default".to_string());
        }
    }
}

/// Check if a value matches the expected field type
fn validate_field_type(value: &Value, expected: &FieldType) -> bool {
    match expected {
        FieldType::Any => true,
        FieldType::String => value.is_string(),
        FieldType::Number => value.is_number(),
        FieldType::Boolean => value.is_boolean(),
        FieldType::Array => value.is_array(),
        FieldType::Object => value.is_object(),
        FieldType::Reference => {
            // Reference can be string (single) or array of strings
            value.is_string()
                || (value.is_array()
                    && value
                        .as_array()
                        .map(|a| a.iter().all(|v| v.is_string()))
                        .unwrap_or(false))
        }
    }
}

/// Get a human-readable type name for a JSON value
fn value_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

impl Storage {
    pub fn create_collection(&self, schema: &CollectionSchema) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        let schema_json = serde_json::to_string(schema)?;

        self.conn()
            .execute(
                "INSERT INTO _collections (name, schema, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
                params![schema.name, schema_json, now, now],
            )
            .map_err(|e| {
                if let rusqlite::Error::SqliteFailure(err, _) = &e {
                    if err.code == rusqlite::ErrorCode::ConstraintViolation {
                        return Error::InvalidSchema(format!(
                            "Collection '{}' already exists",
                            schema.name
                        ));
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
            let schema_json: String = row.get(1)?;
            let schema: CollectionSchema = serde_json::from_str(&schema_json).unwrap_or_default();

            let num_docs: u64 = self.conn().query_row(
                "SELECT COUNT(*) FROM _documents WHERE collection = ?1",
                params![name],
                |r| r.get(0),
            )?;

            Ok(CollectionInfo {
                name: row.get(0)?,
                num_documents: num_docs,
                num_types: schema.types.len(),
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        } else {
            Err(Error::NotFound(format!("Collection '{}' not found", name)))
        }
    }

    pub fn get_collection_schema(&self, name: &str) -> Result<CollectionSchema> {
        let schema_json: String = self
            .conn()
            .query_row(
                "SELECT schema FROM _collections WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .map_err(|_| Error::NotFound(format!("Collection '{}' not found", name)))?;

        let mut schema: CollectionSchema = serde_json::from_str(&schema_json)?;
        schema.migrate_legacy();
        Ok(schema)
    }

    pub fn update_collection_schema(&self, name: &str, schema: &CollectionSchema) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        let schema_json = serde_json::to_string(schema)?;

        let changes = self.conn().execute(
            "UPDATE _collections SET schema = ?1, updated_at = ?2 WHERE name = ?3",
            params![schema_json, now, name],
        )?;

        if changes == 0 {
            return Err(Error::NotFound(format!("Collection '{}' not found", name)));
        }

        Ok(())
    }

    pub fn list_collections(&self) -> Result<Vec<CollectionInfo>> {
        let mut stmt = self.conn().prepare(
            "SELECT name, schema, created_at, updated_at FROM _collections ORDER BY name",
        )?;

        let mut collections = Vec::new();
        let mut rows = stmt.query([])?;

        while let Some(row) = rows.next()? {
            let name: String = row.get(0)?;
            let schema_json: String = row.get(1)?;
            let schema: CollectionSchema = serde_json::from_str(&schema_json).unwrap_or_default();

            let num_docs: u64 = self.conn().query_row(
                "SELECT COUNT(*) FROM _documents WHERE collection = ?1",
                params![&name],
                |r| r.get(0),
            )?;

            collections.push(CollectionInfo {
                name,
                num_documents: num_docs,
                num_types: schema.types.len(),
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            });
        }

        Ok(collections)
    }

    pub fn delete_collection(&self, name: &str) -> Result<()> {
        // Drop the collection and its associated rows atomically so a failure
        // can't leave documents/edges orphaned without their collection record.
        self.in_transaction(|s| {
            let changes = s
                .conn()
                .execute("DELETE FROM _collections WHERE name = ?1", params![name])?;

            if changes == 0 {
                return Err(Error::NotFound(format!("Collection '{}' not found", name)));
            }

            // Delete associated documents and edges
            s.conn().execute(
                "DELETE FROM _documents WHERE collection = ?1",
                params![name],
            )?;
            s.conn()
                .execute("DELETE FROM _edges WHERE collection = ?1", params![name])?;

            Ok(())
        })?;

        // Drop any cached semantic index for the now-deleted collection.
        self.invalidate_semantic_index(name);

        Ok(())
    }

    /// Validate a document against the collection's schema
    pub fn validate_document(&self, collection: &str, doc: &Value) -> Result<ValidationResult> {
        let schema = self.get_collection_schema(collection)?;
        Ok(schema.validate_document(doc))
    }

    /// Get type statistics for a collection
    pub fn get_type_stats(&self, collection: &str) -> Result<HashMap<String, u64>> {
        let mut stmt = self
            .conn()
            .prepare("SELECT data FROM _documents WHERE collection = ?1")?;

        let mut stats: HashMap<String, u64> = HashMap::new();
        let mut rows = stmt.query(params![collection])?;

        while let Some(row) = rows.next()? {
            let data_str: String = row.get(0)?;
            if let Ok(data) = serde_json::from_str::<Value>(&data_str) {
                let type_name = data
                    .get("_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("_untyped");
                *stats.entry(type_name.to_string()).or_insert(0) += 1;
            }
        }

        Ok(stats)
    }

    /// Analyze documents to suggest types based on field patterns
    pub fn analyze_types(&self, collection: &str, sample_size: usize) -> Result<Vec<TypeDef>> {
        let docs = self.list_documents(collection, sample_size, 0)?;

        // Group documents by their _type field
        let mut type_fields: HashMap<String, HashMap<String, Vec<Value>>> = HashMap::new();

        for doc in &docs {
            let type_name = doc
                .data
                .get("_type")
                .and_then(|v| v.as_str())
                .unwrap_or("_untyped")
                .to_string();

            let fields = type_fields.entry(type_name).or_default();

            if let Some(obj) = doc.data.as_object() {
                for (key, value) in obj {
                    if key != "id" && key != "_type" {
                        fields.entry(key.clone()).or_default().push(value.clone());
                    }
                }
            }
        }

        // Convert to type definitions
        let mut types = Vec::new();

        for (type_name, fields) in type_fields {
            let mut field_defs = Vec::new();

            for (field_name, values) in fields {
                let value_refs: Vec<&Value> = values.iter().collect();
                let (field_type, optional) = infer_field_type(&value_refs);

                // Only String and Array fields are searchable by default
                // Number/Boolean fields are better for faceting/sorting
                let searchable = matches!(field_type, FieldType::String | FieldType::Array);

                field_defs.push(FieldDef {
                    name: field_name,
                    field_type,
                    optional,
                    facet: false,
                    sortable: false,
                    searchable,
                    description: None,
                });
            }

            // Sort fields alphabetically for consistency
            field_defs.sort_by(|a, b| a.name.cmp(&b.name));

            types.push(TypeDef {
                name: type_name,
                fields: field_defs,
                strict: false,
                allow_extra_fields: true,
                description: Some("Auto-generated from document analysis".to_string()),
                search_document_id: false,
            });
        }

        Ok(types)
    }
}

/// Infer field type from a sample of values
fn infer_field_type(values: &[&Value]) -> (FieldType, bool) {
    let total = values.len();
    let non_null: Vec<_> = values.iter().filter(|v| !v.is_null()).collect();
    let optional = non_null.len() < total;

    if non_null.is_empty() {
        return (FieldType::Any, true);
    }

    // Check if all non-null values have the same type
    let first = non_null[0];
    let consistent = non_null.iter().all(|v| {
        matches!(
            (first, v),
            (Value::String(_), Value::String(_))
                | (Value::Number(_), Value::Number(_))
                | (Value::Bool(_), Value::Bool(_))
                | (Value::Array(_), Value::Array(_))
                | (Value::Object(_), Value::Object(_))
        )
    });

    if !consistent {
        return (FieldType::Any, optional);
    }

    let field_type = match first {
        Value::String(_) => FieldType::String,
        Value::Number(_) => FieldType::Number,
        Value::Bool(_) => FieldType::Boolean,
        Value::Array(arr) => {
            // Check if it looks like a reference (array of strings)
            if arr.iter().all(|v| v.is_string()) {
                FieldType::Reference
            } else {
                FieldType::Array
            }
        }
        Value::Object(_) => FieldType::Object,
        _ => FieldType::Any,
    };

    (field_type, optional)
}
