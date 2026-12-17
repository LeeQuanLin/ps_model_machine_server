use crate::models::*;
use anyhow::{Context, Result, anyhow, bail};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct ApiClient {
    base_url: String,
    token: String,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>, token: impl Into<String>) -> Self {
        let base = base_url.into().trim().trim_end_matches('/').to_string();
        Self {
            base_url: base,
            token: token.into().trim().to_string(),
        }
    }

    fn agent(&self, timeout_secs: u64) -> ureq::Agent {
        ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(5))
            .timeout(Duration::from_secs(timeout_secs))
            .build()
    }

    fn auth(&self, req: ureq::Request) -> ureq::Request {
        if self.token.is_empty() {
            req
        } else {
            req.set("Authorization", &format!("Bearer {}", self.token))
        }
    }

    fn map_err(err: ureq::Error) -> anyhow::Error {
        match err {
            ureq::Error::Status(code, resp) => {
                let text = resp.into_string().unwrap_or_default();
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text)
                    && let Some(detail) = v.get("detail").and_then(|d| d.as_str())
                {
                    return anyhow!("{detail}");
                }
                anyhow!("请求失败（HTTP {code}）")
            }
            ureq::Error::Transport(t) => anyhow!("连接服务端失败：{t}"),
        }
    }

    fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{path}", self.base_url);
        let resp = self
            .auth(self.agent(20).get(&url))
            .call()
            .map_err(Self::map_err)?;
        resp.into_json::<T>().context("解析服务端 JSON 失败")
    }

    fn send_json<B: serde::Serialize, T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let url = format!("{}{path}", self.base_url);
        let resp = self
            .auth(self.agent(30).request(method, &url))
            .send_json(body)
            .map_err(Self::map_err)?;
        resp.into_json::<T>().context("解析服务端 JSON 失败")
    }

    pub fn health(&self) -> Result<HealthResponse> {
        let url = format!("{}/health", self.base_url);
        let resp = self.agent(5).get(&url).call().map_err(Self::map_err)?;
        resp.into_json::<HealthResponse>()
            .context("解析 /health 响应失败")
    }

    pub fn get_config(&self) -> Result<BootstrapConfig> {
        self.get_json("/api/config")
    }

    pub fn get_layers(&self) -> Result<LayerConfig> {
        self.get_json("/api/layers")
    }

    pub fn put_layers(&self, config: &LayerConfig) -> Result<LayerConfig> {
        self.send_json("PUT", "/api/layers", config)
    }

    pub fn get_storage(&self) -> Result<StorageInfo> {
        self.get_json("/api/storage")
    }

    pub fn clear_storage(&self) -> Result<StorageClearResult> {
        self.send_json(
            "POST",
            "/api/storage/clear",
            &serde_json::json!({ "confirm": "clear-all" }),
        )
    }

    pub fn list_products(&self, offset: usize, limit: usize) -> Result<PageResponse<ProductSummary>> {
        self.get_json(&format!("/api/products?offset={offset}&limit={limit}"))
    }

    pub fn get_product(&self, product_id: &str) -> Result<ProductDetail> {
        self.get_json(&format!("/api/products/{product_id}"))
    }

    pub fn create_draft(&self, product_id: &str, name: &str) -> Result<ProductDetail> {
        self.send_json(
            "PUT",
            &format!("/api/products/{product_id}/draft"),
            &serde_json::json!({ "name": name }),
        )
    }

    pub fn rename_product(&self, product_id: &str, name: &str) -> Result<()> {
        let _: serde_json::Value = self.send_json(
            "PATCH",
            &format!("/api/products/{product_id}"),
            &serde_json::json!({ "name": name }),
        )?;
        Ok(())
    }

    pub fn delete_product(&self, product_id: &str) -> Result<DeleteProductResult> {
        let url = format!("{}/api/products/{product_id}", self.base_url);
        let resp = self
            .auth(self.agent(20).delete(&url))
            .call()
            .map_err(Self::map_err)?;
        resp.into_json::<DeleteProductResult>()
            .context("解析删除响应失败")
    }

    pub fn save_product(&self, product_id: &str, name: &str) -> Result<ProductDetail> {
        self.send_json(
            "PUT",
            &format!("/api/products/{product_id}/save"),
            &serde_json::json!({ "name": name }),
        )
    }

    pub fn submit_sku(
        &self,
        product_id: &str,
        sku_id: &str,
        sku_name: &str,
        template: &str,
        colors: &HashMap<String, String>,
        files: &HashMap<String, PathBuf>,
    ) -> Result<ProductDetail> {
        let boundary = format!("----MockupStudio{}", Uuid::new_v4().simple());
        let mut body: Vec<u8> = Vec::new();

        fn push_field(buf: &mut Vec<u8>, boundary: &str, name: &str, value: &str) {
            let _ = write!(
                buf,
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            );
        }

        push_field(&mut body, &boundary, "sku_name", sku_name);
        push_field(&mut body, &boundary, "template", template);
        if !colors.is_empty() {
            let colors_json = serde_json::to_string(colors)?;
            push_field(&mut body, &boundary, "colors", &colors_json);
        }

        for (layer_key, path) in files {
            let bytes = std::fs::read(path)
                .with_context(|| format!("读取图片失败：{}", path.display()))?;
            let filename = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("image.png")
                .replace(['"', '\r', '\n'], "_");
            let content_type = match path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .as_deref()
            {
                Some("jpg" | "jpeg") => "image/jpeg",
                _ => "image/png",
            };
            let _ = write!(
                body,
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file:{layer_key}\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
            );
            body.extend_from_slice(&bytes);
            body.extend_from_slice(b"\r\n");
        }
        let _ = write!(body, "--{boundary}--\r\n");

        let url = format!("{}/api/products/{product_id}/skus/{sku_id}", self.base_url);
        let resp = self
            .auth(self.agent(120).post(&url))
            .set(
                "Content-Type",
                &format!("multipart/form-data; boundary={boundary}"),
            )
            .send_bytes(&body)
            .map_err(Self::map_err)?;
        resp.into_json::<ProductDetail>()
            .context("解析 SKU 提交响应失败")
    }

    pub fn list_exports(&self, offset: usize, limit: usize) -> Result<PageResponse<ExportRecord>> {
        self.get_json(&format!("/api/exports?offset={offset}&limit={limit}"))
    }

    pub fn submit_export(&self, ids: &[String]) -> Result<()> {
        let _: serde_json::Value = self.send_json(
            "POST",
            "/api/exports",
            &serde_json::json!({ "ids": ids }),
        )?;
        Ok(())
    }

    pub fn download_export(&self, export_id: &str, dest: &Path) -> Result<()> {
        let url = format!("{}/api/exports/{export_id}/download", self.base_url);
        self.download_to_file(&url, dest)
    }

    pub fn list_jobs(&self, offset: usize, limit: usize) -> Result<PageResponse<JobRecord>> {
        self.get_json(&format!("/api/jobs?offset={offset}&limit={limit}"))
    }

    pub fn list_logs(&self, offset: usize, limit: usize) -> Result<PageResponse<LogRecord>> {
        self.get_json(&format!("/api/logs?offset={offset}&limit={limit}"))
    }

    pub fn list_outputs(&self, offset: usize, limit: usize) -> Result<PageResponse<OutputRecord>> {
        self.get_json(&format!("/api/outputs?offset={offset}&limit={limit}"))
    }

    pub fn delete_output(&self, job_id: &str) -> Result<()> {
        let url = format!("{}/api/outputs/{job_id}", self.base_url);
        self.auth(self.agent(20).delete(&url))
            .call()
            .map_err(Self::map_err)?;
        Ok(())
    }

    pub fn fetch_output_bytes(
        &self,
        job_id: &str,
        kind: &str,
        slice_name: Option<&str>,
    ) -> Result<Vec<u8>> {
        let mut url = format!("{}/api/outputs/{job_id}/{kind}", self.base_url);
        if let Some(slice) = slice_name {
            url.push_str("?slice_name=");
            url.push_str(slice);
        }
        let resp = self
            .auth(self.agent(60).get(&url))
            .call()
            .map_err(Self::map_err)?;
        let mut buf = Vec::new();
        resp.into_reader().read_to_end(&mut buf)?;
        Ok(buf)
    }

    pub fn download_output(&self, job_id: &str, kind: &str, dest: &Path) -> Result<()> {
        let url = format!("{}/api/outputs/{job_id}/{kind}", self.base_url);
        self.download_to_file(&url, dest)
    }

    fn download_to_file(&self, url: &str, dest: &Path) -> Result<()> {
        let resp = self
            .auth(self.agent(600).get(url))
            .call()
            .map_err(Self::map_err)?;
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temp = dest.with_extension("part");
        let mut reader = resp.into_reader();
        let copy_res = (|| -> Result<()> {
            let mut file = File::create(&temp)?;
            std::io::copy(&mut reader, &mut file)?;
            file.flush()?;
            Ok(())
        })();
        if let Err(err) = copy_res {
            let _ = std::fs::remove_file(&temp);
            bail!("下载文件失败：{err}");
        }
        if dest.exists() {
            let _ = std::fs::remove_file(dest);
        }
        std::fs::rename(&temp, dest)?;
        Ok(())
    }
}
