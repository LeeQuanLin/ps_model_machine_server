use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
    pub queue: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorPreset {
    pub name: String,
    pub color: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerSpec {
    pub key: String,
    pub label: String,
    pub target: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    /// "image" or "color"
    pub kind: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default_color: Option<String>,
    #[serde(default)]
    pub presets: Vec<ColorPreset>,
    #[serde(default)]
    pub auto_color_from: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerConfig {
    pub layers: Vec<LayerSpec>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BootstrapConfig {
    pub version: String,
    pub queue: String,
    pub templates: Vec<String>,
    pub detail_template: Option<String>,
    pub layers: Vec<LayerSpec>,
    pub max_upload_bytes: u64,
    pub detail_page_slice_height: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct StorageInfo {
    pub drive: String,
    pub total: u64,
    pub free: u64,
    pub project_used: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct StorageClearResult {
    pub drive: String,
    pub total: u64,
    pub free: u64,
    pub project_used: u64,
    pub released_bytes: u64,
    #[serde(default)]
    pub remaining: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PageResponse<T> {
    pub items: Vec<T>,
    pub total: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProductSummary {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub saved_at: Option<String>,
    pub downloaded_at: Option<String>,
    pub status: String,
    pub sku_count: usize,
    pub sku_done: usize,
    pub downloadable: bool,
    pub thumbnail_job_id: Option<String>,
    #[serde(default)]
    pub message: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SkuSummary {
    pub id: String,
    pub name: String,
    pub template: String,
    pub status: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProductDetail {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub saved_at: Option<String>,
    pub downloaded_at: Option<String>,
    pub status: String,
    pub sku_count: usize,
    pub sku_done: usize,
    pub downloadable: bool,
    pub thumbnail_job_id: Option<String>,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub skus: Vec<SkuSummary>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ExportRecord {
    pub id: String,
    pub filename: String,
    pub product_count: usize,
    pub status: String,
    pub created_at: String,
    pub finished_at: Option<String>,
    pub downloaded_at: Option<String>,
    pub size: Option<u64>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct JobRecord {
    pub id: String,
    pub template: String,
    pub kind: String,
    pub status: String,
    #[serde(default)]
    pub detail: String,
    pub created_at: String,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub sku_name: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LogRecord {
    pub at: String,
    pub level: String,
    #[serde(default)]
    pub job_id: String,
    pub message: String,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OutputRecord {
    pub id: String,
    pub template: String,
    pub kind: String,
    pub updated_at: String,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub download_name: Option<String>,
    #[serde(default)]
    pub has_transparent: bool,
    #[serde(default)]
    pub can_delete: bool,
    #[serde(default)]
    pub slices: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DeleteProductResult {
    pub deleted: bool,
    pub cleanup_pending: bool,
}
