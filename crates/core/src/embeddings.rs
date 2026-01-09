//! Semantic embeddings using ONNX Runtime
//!
//! This module provides embedding generation and similarity search
//! using the all-MiniLM-L6-v2 model via ONNX Runtime.
//!
//! Enable with the `embeddings` feature flag.

use crate::error::{Error, Result};
use hf_hub::api::sync::ApiBuilder;
use ndarray::{Array1, Array2, Array3};
use ort::session::{builder::GraphOptimizationLevel, Session};
use ort::value::Tensor;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;
use std::sync::Once;
use tokenizers::Tokenizer;

/// ONNX Runtime version to download (compatible with ort 2.0.0-rc.8)
const ORT_VERSION: &str = "1.19.2";

/// Ensure ONNX Runtime is initialized exactly once
static ORT_INIT: Once = Once::new();
static mut ORT_INIT_ERROR: Option<String> = None;

/// Get the platform-specific ONNX Runtime download URL and library filename
fn get_ort_download_info() -> Result<(&'static str, &'static str, &'static str)> {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Ok((
            "https://github.com/microsoft/onnxruntime/releases/download/v1.19.2/onnxruntime-win-x64-1.19.2.zip",
            "onnxruntime.dll",
            "zip",
        ))
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Ok((
            "https://github.com/microsoft/onnxruntime/releases/download/v1.19.2/onnxruntime-linux-x64-1.19.2.tgz",
            "libonnxruntime.so.1.19.2",
            "tgz",
        ))
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        Ok((
            "https://github.com/microsoft/onnxruntime/releases/download/v1.19.2/onnxruntime-osx-x86_64-1.19.2.tgz",
            "libonnxruntime.1.19.2.dylib",
            "tgz",
        ))
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Ok((
            "https://github.com/microsoft/onnxruntime/releases/download/v1.19.2/onnxruntime-osx-arm64-1.19.2.tgz",
            "libonnxruntime.1.19.2.dylib",
            "tgz",
        ))
    }
    #[cfg(not(any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
    )))]
    {
        Err(Error::EmbeddingError(
            "Unsupported platform for automatic ONNX Runtime download".to_string(),
        ))
    }
}

/// Get the cache directory for ONNX Runtime
fn get_ort_cache_dir() -> Result<PathBuf> {
    let cache_dir = dirs_next::cache_dir()
        .or_else(|| dirs_next::home_dir().map(|h| h.join(".cache")))
        .ok_or_else(|| Error::EmbeddingError("Could not determine cache directory".to_string()))?;

    let ort_dir = cache_dir.join("branedb").join("onnxruntime").join(ORT_VERSION);
    Ok(ort_dir)
}

/// Download and extract ONNX Runtime if not already present
fn ensure_ort_available() -> Result<PathBuf> {
    let (download_url, lib_filename, archive_type) = get_ort_download_info()?;
    let cache_dir = get_ort_cache_dir()?;
    let lib_path = cache_dir.join(lib_filename);

    // Check if already downloaded
    if lib_path.exists() {
        return Ok(lib_path);
    }

    // Create cache directory
    std::fs::create_dir_all(&cache_dir)
        .map_err(|e| Error::EmbeddingError(format!("Failed to create cache directory: {}", e)))?;

    eprintln!("Downloading ONNX Runtime {} ...", ORT_VERSION);

    // Download the archive using ureq (blocking, doesn't conflict with tokio)
    let response = ureq::get(download_url)
        .call()
        .map_err(|e| Error::EmbeddingError(format!("Failed to download ONNX Runtime: {}", e)))?;

    // Read the response body into bytes
    let mut bytes = Vec::new();
    response
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| Error::EmbeddingError(format!("Failed to read download response: {}", e)))?;

    eprintln!("Extracting ONNX Runtime...");

    // Extract based on archive type
    if archive_type == "zip" {
        extract_zip(&bytes, &cache_dir, lib_filename)?;
    } else {
        extract_tgz(&bytes, &cache_dir, lib_filename)?;
    }

    if !lib_path.exists() {
        return Err(Error::EmbeddingError(format!(
            "ONNX Runtime library not found after extraction: {}",
            lib_path.display()
        )));
    }

    eprintln!("ONNX Runtime {} ready", ORT_VERSION);
    Ok(lib_path)
}

/// Extract library from zip archive (Windows)
fn extract_zip(data: &[u8], cache_dir: &PathBuf, lib_filename: &str) -> Result<()> {
    use std::io::Cursor;

    let cursor = Cursor::new(data);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| Error::EmbeddingError(format!("Failed to open zip archive: {}", e)))?;

    // Find and extract the library file
    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| Error::EmbeddingError(format!("Failed to read zip entry: {}", e)))?;

        let name = file.name().to_string();
        if name.ends_with(lib_filename) || name.ends_with("onnxruntime.dll") {
            let mut contents = Vec::new();
            file.read_to_end(&mut contents)
                .map_err(|e| Error::EmbeddingError(format!("Failed to read library from zip: {}", e)))?;

            let dest_path = cache_dir.join(lib_filename);
            std::fs::write(&dest_path, &contents)
                .map_err(|e| Error::EmbeddingError(format!("Failed to write library: {}", e)))?;

            return Ok(());
        }
    }

    Err(Error::EmbeddingError(format!(
        "Library {} not found in zip archive",
        lib_filename
    )))
}

/// Extract library from tgz archive (Linux/macOS)
fn extract_tgz(data: &[u8], cache_dir: &PathBuf, lib_filename: &str) -> Result<()> {
    use std::io::Cursor;

    let cursor = Cursor::new(data);
    let gz = flate2::read::GzDecoder::new(cursor);
    let mut archive = tar::Archive::new(gz);

    let entries = archive
        .entries()
        .map_err(|e| Error::EmbeddingError(format!("Failed to read tar archive: {}", e)))?;

    for entry in entries {
        let mut entry = entry
            .map_err(|e| Error::EmbeddingError(format!("Failed to read tar entry: {}", e)))?;

        let path = entry
            .path()
            .map_err(|e| Error::EmbeddingError(format!("Failed to get entry path: {}", e)))?;

        let path_str = path.to_string_lossy();
        // Match the versioned library file
        if path_str.contains("libonnxruntime.so") || path_str.contains("libonnxruntime.1") || path_str.contains("libonnxruntime.dylib") {
            let mut contents = Vec::new();
            entry
                .read_to_end(&mut contents)
                .map_err(|e| Error::EmbeddingError(format!("Failed to read library from tar: {}", e)))?;

            let dest_path = cache_dir.join(lib_filename);
            std::fs::write(&dest_path, &contents)
                .map_err(|e| Error::EmbeddingError(format!("Failed to write library: {}", e)))?;

            return Ok(());
        }
    }

    Err(Error::EmbeddingError(format!(
        "Library {} not found in tar archive",
        lib_filename
    )))
}

/// Initialize ONNX Runtime with auto-download support
/// Must be called before creating any ONNX sessions
pub fn init_onnx_runtime() -> Result<()> {
    // Check if already set via environment
    if std::env::var("ORT_DYLIB_PATH").is_ok() {
        return Ok(());
    }

    let lib_path = ensure_ort_available()?;

    // Set the environment variable for ort to find the library
    std::env::set_var("ORT_DYLIB_PATH", &lib_path);

    Ok(())
}

/// Initialize ONNX Runtime once, returning any error that occurred
pub fn ensure_onnx_runtime_initialized() -> Result<()> {
    ORT_INIT.call_once(|| {
        if let Err(e) = init_onnx_runtime() {
            unsafe {
                ORT_INIT_ERROR = Some(e.to_string());
            }
        }
    });

    // Check if initialization failed
    unsafe {
        if let Some(ref err) = ORT_INIT_ERROR {
            return Err(Error::EmbeddingError(err.clone()));
        }
    }

    Ok(())
}

/// Default embedding model from HuggingFace
const DEFAULT_MODEL_REPO: &str = "sentence-transformers/all-MiniLM-L6-v2";
const ONNX_MODEL_FILE: &str = "model.onnx";
const TOKENIZER_FILE: &str = "tokenizer.json";

/// Embedding vector dimension for all-MiniLM-L6-v2
pub const EMBEDDING_DIM: usize = 384;

/// Maximum sequence length for tokenization
const MAX_SEQ_LENGTH: usize = 256;

/// Embedding mode for automatic embedding generation
#[derive(Debug, Clone, Default, PartialEq)]
pub enum EmbeddingMode {
    /// Block until embedding is computed (real-time, small datasets)
    #[default]
    Sync,
    /// Queue for background processing (large imports)
    Background,
    /// Disable automatic embedding generation
    Off,
}

/// Configuration for embedding generation
#[derive(Debug, Clone)]
pub struct EmbeddingConfig {
    /// How embeddings are generated on document insert/update
    pub mode: EmbeddingMode,
    /// Custom model path (None = download default model)
    pub model_path: Option<String>,
    /// Batch size for background processing
    pub batch_size: usize,
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self {
            mode: EmbeddingMode::Sync,
            model_path: None,
            batch_size: 32,
        }
    }
}

/// Options for semantic search
#[derive(Debug, Clone, Default)]
pub struct SemanticSearchOptions {
    /// Maximum number of results to return
    pub limit: Option<usize>,
    /// Number of results to skip
    pub offset: Option<usize>,
    /// Filter expression (same syntax as FTS filter_by)
    pub filter_by: Option<String>,
    /// Minimum similarity score (0.0 to 1.0)
    pub min_score: Option<f32>,
    /// Search at a specific snapshot (None = current state)
    pub snapshot_id: Option<String>,
}

/// Embedding model wrapper using ONNX Runtime
pub struct Embedder {
    session: Session,
    tokenizer: Tokenizer,
    has_token_type_ids: bool,
}

impl Embedder {
    /// Create a new embedder, downloading the model if needed
    ///
    /// If `model_path` is None, downloads all-MiniLM-L6-v2 from HuggingFace Hub
    /// to the default cache directory (~/.cache/huggingface/hub/).
    pub fn new(model_path: Option<&str>) -> Result<Self> {
        // Ensure ONNX Runtime is available (auto-download if needed)
        ensure_onnx_runtime_initialized()?;

        let (onnx_path, tokenizer_path) = match model_path {
            Some(path) => {
                let base = PathBuf::from(path);
                (base.join(ONNX_MODEL_FILE), base.join(TOKENIZER_FILE))
            }
            None => Self::download_model()?,
        };

        Self::load_from_paths(&onnx_path, &tokenizer_path)
    }

    /// Download model from HuggingFace Hub
    fn download_model() -> Result<(PathBuf, PathBuf)> {
        // Use ApiBuilder with explicit endpoint to avoid URL parsing issues
        let api = ApiBuilder::new()
            .with_progress(true)
            .build()
            .map_err(|e| Error::EmbeddingError(format!("HF Hub API error: {}", e)))?;

        let repo = api.model(DEFAULT_MODEL_REPO.to_string());

        let onnx_path = repo
            .get("onnx/model.onnx")
            .map_err(|e| Error::EmbeddingError(format!("Failed to download ONNX model: {}", e)))?;

        let tokenizer_path = repo
            .get(TOKENIZER_FILE)
            .map_err(|e| Error::EmbeddingError(format!("Failed to download tokenizer: {}", e)))?;

        Ok((onnx_path, tokenizer_path))
    }

    /// Load embedder from specific file paths
    fn load_from_paths(onnx_path: &PathBuf, tokenizer_path: &PathBuf) -> Result<Self> {
        // Initialize ONNX Runtime session
        let session = Session::builder()
            .map_err(|e| Error::EmbeddingError(format!("Failed to create ONNX session builder: {}", e)))?
            .with_optimization_level(GraphOptimizationLevel::Level3)
            .map_err(|e| Error::EmbeddingError(format!("Failed to set optimization level: {}", e)))?
            .with_intra_threads(4)
            .map_err(|e| Error::EmbeddingError(format!("Failed to set thread count: {}", e)))?
            .commit_from_file(onnx_path)
            .map_err(|e| Error::EmbeddingError(format!("Failed to load ONNX model: {}", e)))?;

        // Check if model expects token_type_ids input
        let has_token_type_ids = session
            .inputs()
            .iter()
            .any(|i| i.name() == "token_type_ids");

        // Load tokenizer
        let tokenizer = Tokenizer::from_file(tokenizer_path)
            .map_err(|e| Error::EmbeddingError(format!("Failed to load tokenizer: {}", e)))?;

        Ok(Self { session, tokenizer, has_token_type_ids })
    }

    /// Encode a single text into an embedding vector
    pub fn encode(&mut self, text: &str) -> Result<Vec<f32>> {
        let embeddings = self.encode_batch(&[text])?;
        Ok(embeddings.into_iter().next().unwrap())
    }

    /// Encode multiple texts into embedding vectors (batch processing)
    pub fn encode_batch(&mut self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        // Tokenize all texts
        let encodings = self
            .tokenizer
            .encode_batch(texts.to_vec(), true)
            .map_err(|e| Error::EmbeddingError(format!("Tokenization failed: {}", e)))?;

        let batch_size = encodings.len();

        // Find max length for padding (capped at MAX_SEQ_LENGTH)
        let max_len = encodings
            .iter()
            .map(|e| e.get_ids().len().min(MAX_SEQ_LENGTH))
            .max()
            .unwrap_or(0);

        // Prepare input tensors with padding
        let mut input_ids = vec![0i64; batch_size * max_len];
        let mut attention_mask = vec![0i64; batch_size * max_len];
        let token_type_ids = vec![0i64; batch_size * max_len];

        for (i, encoding) in encodings.iter().enumerate() {
            let ids = encoding.get_ids();
            let mask = encoding.get_attention_mask();
            let len = ids.len().min(max_len);

            for j in 0..len {
                input_ids[i * max_len + j] = ids[j] as i64;
                attention_mask[i * max_len + j] = mask[j] as i64;
                // token_type_ids stays 0 for single-sequence tasks
            }
        }

        // Create tensors for ONNX
        let input_ids_tensor = Tensor::from_array(([batch_size, max_len], input_ids.clone()))
            .map_err(|e| Error::EmbeddingError(format!("Failed to create input tensor: {}", e)))?;

        let attention_mask_tensor = Tensor::from_array(([batch_size, max_len], attention_mask.clone()))
            .map_err(|e| Error::EmbeddingError(format!("Failed to create attention mask tensor: {}", e)))?;

        let token_type_ids_tensor = Tensor::from_array(([batch_size, max_len], token_type_ids))
            .map_err(|e| Error::EmbeddingError(format!("Failed to create token type tensor: {}", e)))?;

        // Run inference
        let outputs = if self.has_token_type_ids {
            self.session
                .run(ort::inputs![
                    "input_ids" => input_ids_tensor,
                    "attention_mask" => attention_mask_tensor,
                    "token_type_ids" => token_type_ids_tensor,
                ])
                .map_err(|e| Error::EmbeddingError(format!("ONNX inference failed: {}", e)))?
        } else {
            self.session
                .run(ort::inputs![
                    "input_ids" => input_ids_tensor,
                    "attention_mask" => attention_mask_tensor,
                ])
                .map_err(|e| Error::EmbeddingError(format!("ONNX inference failed: {}", e)))?
        };

        // Extract output tensor (last_hidden_state)
        // Shape: [batch_size, seq_len, hidden_size]
        // First try "last_hidden_state", then fall back to first output
        let output_array: Array3<f32> = if let Some(output) = outputs.get("last_hidden_state") {
            let (shape, data) = output
                .try_extract_tensor::<f32>()
                .map_err(|e| Error::EmbeddingError(format!("Failed to extract output tensor: {}", e)))?;
            let dims: Vec<usize> = shape.iter().map(|&d| d as usize).collect();
            if dims.len() != 3 {
                return Err(Error::EmbeddingError(format!(
                    "Expected 3D output tensor, got {}D",
                    dims.len()
                )));
            }
            ndarray::ArrayD::from_shape_vec(ndarray::IxDyn(&dims), data.to_vec())
                .map_err(|e| Error::EmbeddingError(format!("Failed to create array: {}", e)))?
                .into_dimensionality()
                .map_err(|e| Error::EmbeddingError(format!("Failed to reshape output: {}", e)))?
        } else {
            // Fall back to first output
            let (_, first_output) = outputs
                .iter()
                .next()
                .ok_or_else(|| Error::EmbeddingError("No output from model".to_string()))?;
            let (shape, data) = first_output
                .try_extract_tensor::<f32>()
                .map_err(|e| Error::EmbeddingError(format!("Failed to extract output tensor: {}", e)))?;
            let dims: Vec<usize> = shape.iter().map(|&d| d as usize).collect();
            if dims.len() != 3 {
                return Err(Error::EmbeddingError(format!(
                    "Expected 3D output tensor, got {}D",
                    dims.len()
                )));
            }
            ndarray::ArrayD::from_shape_vec(ndarray::IxDyn(&dims), data.to_vec())
                .map_err(|e| Error::EmbeddingError(format!("Failed to create array: {}", e)))?
                .into_dimensionality()
                .map_err(|e| Error::EmbeddingError(format!("Failed to reshape output: {}", e)))?
        };

        // Mean pooling with attention mask
        let attention_mask_2d =
            Array2::from_shape_vec((batch_size, max_len), attention_mask)
                .map_err(|e| Error::EmbeddingError(format!("Failed to reshape attention mask: {}", e)))?;

        let mut embeddings = Vec::with_capacity(batch_size);

        for i in 0..batch_size {
            let hidden_states = output_array.slice(ndarray::s![i, .., ..]).to_owned();
            let mask = attention_mask_2d.row(i).to_owned();

            // Mean pooling: sum(hidden * mask) / sum(mask)
            let pooled = mean_pool(&hidden_states, &mask);

            // L2 normalize
            let normalized = l2_normalize(&pooled);

            embeddings.push(normalized.to_vec());
        }

        Ok(embeddings)
    }
}

/// Mean pooling with attention mask
fn mean_pool(hidden_states: &Array2<f32>, attention_mask: &Array1<i64>) -> Array1<f32> {
    let seq_len = hidden_states.nrows();
    let hidden_size = hidden_states.ncols();

    let mut sum = Array1::<f32>::zeros(hidden_size);
    let mut count = 0.0f32;

    for i in 0..seq_len {
        if attention_mask[i] > 0 {
            sum = sum + hidden_states.row(i).to_owned();
            count += 1.0;
        }
    }

    if count > 0.0 {
        sum / count
    } else {
        sum
    }
}

/// L2 normalize a vector
fn l2_normalize(v: &Array1<f32>) -> Array1<f32> {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        v / norm
    } else {
        v.clone()
    }
}

/// Compute cosine similarity between two vectors
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if norm_a > 0.0 && norm_b > 0.0 {
        dot / (norm_a * norm_b)
    } else {
        0.0
    }
}

/// Compute SHA-256 hash of content for change detection
pub fn content_hash(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    hex::encode(hasher.finalize())
}

/// Serialize embedding vector to bytes for storage
pub fn serialize_embedding(embedding: &[f32]) -> Vec<u8> {
    embedding
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect()
}

/// Deserialize embedding vector from bytes
pub fn deserialize_embedding(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity_identical() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!((sim - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_orthogonal() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![0.0, 1.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!(sim.abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_opposite() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![-1.0, 0.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!((sim + 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_embedding_serialization_roundtrip() {
        let original = vec![0.1, 0.2, 0.3, 0.4, -0.5];
        let bytes = serialize_embedding(&original);
        let recovered = deserialize_embedding(&bytes);

        assert_eq!(original.len(), recovered.len());
        for (a, b) in original.iter().zip(recovered.iter()) {
            assert!((a - b).abs() < 1e-7);
        }
    }

    #[test]
    fn test_content_hash_deterministic() {
        let text = "Hello, world!";
        let hash1 = content_hash(text);
        let hash2 = content_hash(text);
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_content_hash_different_for_different_text() {
        let hash1 = content_hash("Hello");
        let hash2 = content_hash("World");
        assert_ne!(hash1, hash2);
    }

    // Integration tests that require model download are marked ignore
    // Run with: cargo test --features embeddings -- --ignored

    #[test]
    #[ignore]
    fn test_embedder_encode_single() {
        let mut embedder = Embedder::new(None).expect("Failed to create embedder");
        let embedding = embedder.encode("Hello, world!").expect("Failed to encode");

        assert_eq!(embedding.len(), EMBEDDING_DIM);

        // Check it's normalized (L2 norm ≈ 1)
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 0.01);
    }

    #[test]
    #[ignore]
    fn test_embedder_encode_batch() {
        let mut embedder = Embedder::new(None).expect("Failed to create embedder");
        let texts = ["Hello world", "How are you?", "Machine learning is great"];
        let embeddings = embedder.encode_batch(&texts).expect("Failed to encode batch");

        assert_eq!(embeddings.len(), 3);
        for emb in &embeddings {
            assert_eq!(emb.len(), EMBEDDING_DIM);
        }
    }

    #[test]
    #[ignore]
    fn test_semantic_similarity() {
        let mut embedder = Embedder::new(None).expect("Failed to create embedder");

        let emb1 = embedder.encode("The cat sat on the mat").unwrap();
        let emb2 = embedder.encode("A cat was sitting on a mat").unwrap();
        let emb3 = embedder.encode("Python is a programming language").unwrap();

        let sim_similar = cosine_similarity(&emb1, &emb2);
        let sim_different = cosine_similarity(&emb1, &emb3);

        // Similar sentences should have higher similarity
        assert!(
            sim_similar > sim_different,
            "Similar sentences should have higher similarity: {} vs {}",
            sim_similar,
            sim_different
        );

        // Similar sentences should have high similarity (> 0.7)
        assert!(
            sim_similar > 0.7,
            "Similar sentences should have similarity > 0.7, got {}",
            sim_similar
        );
    }
}
