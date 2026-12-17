#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod color;
mod config;
mod input;
mod models;
mod theme;
mod ui;

use api::ApiClient;
use color::{decode_render_image, extract_dominant_color};
use config::ClientConfig;
use gpui::{prelude::*, *};
use input::Editor;
use models::*;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use theme::{Icons, Palette, format_size};
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewTab {
    Products,
    Exports,
    Queue,
    Logs,
    Outputs,
    Layers,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ActiveField {
    ConnectUrl,
    ConnectToken,
    ProductName,
    RenameName,
    SkuName,
    SkuColor(String),
    LayerKey,
    LayerLabel,
    LayerTarget,
    LayerAliases,
    LayerDefaultColor,
    LayerAutoFrom,
    LayerPresets,
}

#[derive(Clone, Debug)]
pub enum Modal {
    Connect {
        url: String,
        token: String,
        error: Option<String>,
        busy: bool,
    },
    ProductDraft {
        product_id: String,
        name: String,
        detail: Option<ProductDetail>,
        error: Option<String>,
        busy: bool,
    },
    AddSku {
        product_id: String,
        product_name: String,
        sku_id: String,
        sku_name: String,
        template: String,
        colors: HashMap<String, String>,
        auto_color: HashMap<String, bool>,
        files: HashMap<String, PathBuf>,
        previews: HashMap<String, Arc<RenderImage>>,
        error: Option<String>,
        busy: bool,
    },
    RenameProduct {
        product_id: String,
        name: String,
        error: Option<String>,
        busy: bool,
    },
    ConfirmDeleteProduct {
        product_id: String,
        name: String,
        busy: bool,
    },
    ConfirmClearStorage {
        error: Option<String>,
        busy: bool,
    },
    EditLayer {
        index: Option<usize>,
        key: String,
        label: String,
        target: String,
        aliases: String,
        kind: String,
        required: bool,
        default_color: String,
        auto_color_from: String,
        presets_text: String,
        error: Option<String>,
    },
    ImagePreview {
        job_id: String,
        title: String,
        slices: Vec<String>,
        current_slice: Option<String>,
        image: Option<Arc<RenderImage>>,
        loading: bool,
        error: Option<String>,
    },
}

pub struct StudioApp {
    pub config: ClientConfig,
    pub focus: FocusHandle,
    pub font: SharedString,
    pub connected: bool,
    pub server_version: String,
    pub queue_name: String,
    pub templates: Vec<String>,
    pub detail_template: Option<String>,
    pub layers: Vec<LayerSpec>,
    pub max_upload_bytes: u64,

    pub tab: ViewTab,
    pub offset: usize,
    pub limit: usize,
    pub total: usize,

    pub products: Vec<ProductSummary>,
    pub exports: Vec<ExportRecord>,
    pub jobs: Vec<JobRecord>,
    pub logs: Vec<LogRecord>,
    pub outputs: Vec<OutputRecord>,
    pub storage: Option<StorageInfo>,

    pub selected_products: HashSet<String>,
    pub thumbs: HashMap<String, Arc<RenderImage>>,
    pub loading_thumbs: HashSet<String>,

    pub modal: Option<Modal>,
    pub active_field: Option<ActiveField>,
    pub editor: Editor,
    pub notice: Option<(String, bool)>,
    pub busy_list: bool,
    pub saving_layers: bool,
}

impl StudioApp {
    pub fn palette(&self) -> Palette {
        Palette::new(self.config.dark_mode)
    }

    pub fn api(&self) -> ApiClient {
        ApiClient::new(self.config.server_url.clone(), self.config.token.clone())
    }

    pub fn notify_ok(&mut self, msg: impl Into<String>) {
        self.notice = Some((msg.into(), false));
    }

    pub fn notify_err(&mut self, msg: impl Into<String>) {
        self.notice = Some((msg.into(), true));
    }

    pub fn focus_field(&mut self, field: ActiveField, value: String, window: &mut Window) {
        self.active_field = Some(field);
        self.editor.reset(value);
        window.focus(&self.focus);
    }

    pub fn sync_editor_to_modal(&mut self) {
        let Some(field) = self.active_field.clone() else {
            return;
        };
        let text = self.editor.text.clone();
        match (&mut self.modal, field) {
            (Some(Modal::Connect { url, .. }), ActiveField::ConnectUrl) => *url = text,
            (Some(Modal::Connect { token, .. }), ActiveField::ConnectToken) => *token = text,
            (Some(Modal::ProductDraft { name, .. }), ActiveField::ProductName) => *name = text,
            (Some(Modal::RenameProduct { name, .. }), ActiveField::RenameName) => *name = text,
            (Some(Modal::AddSku { sku_name, .. }), ActiveField::SkuName) => *sku_name = text,
            (Some(Modal::AddSku { colors, auto_color, .. }), ActiveField::SkuColor(k)) => {
                colors.insert(k.clone(), text);
                auto_color.insert(k, false);
            }
            (Some(Modal::EditLayer { key, .. }), ActiveField::LayerKey) => *key = text,
            (Some(Modal::EditLayer { label, .. }), ActiveField::LayerLabel) => *label = text,
            (Some(Modal::EditLayer { target, .. }), ActiveField::LayerTarget) => *target = text,
            (Some(Modal::EditLayer { aliases, .. }), ActiveField::LayerAliases) => *aliases = text,
            (Some(Modal::EditLayer { default_color, .. }), ActiveField::LayerDefaultColor) => {
                *default_color = text
            }
            (Some(Modal::EditLayer { auto_color_from, .. }), ActiveField::LayerAutoFrom) => {
                *auto_color_from = text
            }
            (Some(Modal::EditLayer { presets_text, .. }), ActiveField::LayerPresets) => {
                *presets_text = text
            }
            _ => {}
        }
    }

    pub fn open_connect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let url = self.config.server_url.clone();
        let token = self.config.token.clone();
        self.modal = Some(Modal::Connect {
            url: url.clone(),
            token,
            error: None,
            busy: false,
        });
        self.focus_field(ActiveField::ConnectUrl, url, window);
        cx.notify();
    }

    pub fn connect_server(&mut self, url: String, token: String, cx: &mut Context<Self>) {
        if let Some(Modal::Connect { busy, error, .. }) = &mut self.modal {
            *busy = true;
            *error = None;
        }
        cx.notify();

        let api = ApiClient::new(url.clone(), token.clone());
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    let _ = api.health()?;
                    let cfg = api.get_config()?;
                    let storage = api.get_storage().ok();
                    anyhow::Ok((cfg, storage))
                })
                .await;

            let _ = this.update(cx, |app, cx| match res {
                Ok((cfg, storage)) => {
                    app.config.server_url = url.trim().trim_end_matches('/').to_string();
                    app.config.token = token.trim().to_string();
                    let _ = app.config.save();
                    app.connected = true;
                    app.server_version = cfg.version;
                    app.queue_name = cfg.queue;
                    app.templates = cfg.templates;
                    app.detail_template = cfg.detail_template;
                    app.layers = cfg.layers;
                    app.max_upload_bytes = cfg.max_upload_bytes;
                    app.storage = storage;
                    if matches!(app.modal, Some(Modal::Connect { .. })) {
                        app.modal = None;
                        app.active_field = None;
                    }
                    app.notify_ok("已连接到 Windows 样机服务端");
                    app.refresh_current_tab(cx);
                    cx.notify();
                }
                Err(err) => {
                    app.connected = false;
                    if let Some(Modal::Connect { busy, error, .. }) = &mut app.modal {
                        *busy = false;
                        *error = Some(format!("{err}"));
                    } else {
                        app.notify_err(format!("{err}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn switch_tab(&mut self, tab: ViewTab, cx: &mut Context<Self>) {
        if self.tab != tab {
            self.tab = tab;
            self.offset = 0;
            self.refresh_current_tab(cx);
            cx.notify();
        }
    }

    pub fn refresh_current_tab(&mut self, cx: &mut Context<Self>) {
        if !self.connected {
            return;
        }
        let api = self.api();
        let tab = self.tab;
        let offset = self.offset;
        let limit = self.limit;
        self.busy_list = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            enum TabData {
                Products(PageResponse<ProductSummary>),
                Exports(PageResponse<ExportRecord>),
                Queue(PageResponse<JobRecord>),
                Logs(PageResponse<LogRecord>),
                Outputs(PageResponse<OutputRecord>),
                Layers(LayerConfig),
            }
            let res = cx
                .background_spawn(async move {
                    match tab {
                        ViewTab::Products => anyhow::Ok(TabData::Products(api.list_products(offset, limit)?)),
                        ViewTab::Exports => anyhow::Ok(TabData::Exports(api.list_exports(offset, limit)?)),
                        ViewTab::Queue => anyhow::Ok(TabData::Queue(api.list_jobs(offset, limit)?)),
                        ViewTab::Logs => anyhow::Ok(TabData::Logs(api.list_logs(offset, limit)?)),
                        ViewTab::Outputs => anyhow::Ok(TabData::Outputs(api.list_outputs(offset, limit)?)),
                        ViewTab::Layers => anyhow::Ok(TabData::Layers(api.get_layers()?)),
                    }
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.busy_list = false;
                if app.tab != tab {
                    return;
                }
                match res {
                    Ok(TabData::Products(page)) => {
                        app.total = page.total;
                        let thumb_ids: Vec<String> = page
                            .items
                            .iter()
                            .filter_map(|p| p.thumbnail_job_id.clone())
                            .collect();
                        app.products = page.items;
                        app.selected_products.retain(|id| {
                            app.products
                                .iter()
                                .any(|p| p.id == *id && p.downloadable)
                        });
                        for id in thumb_ids {
                            app.ensure_thumb(id, cx);
                        }
                    }
                    Ok(TabData::Exports(page)) => {
                        app.total = page.total;
                        app.exports = page.items;
                    }
                    Ok(TabData::Queue(page)) => {
                        app.total = page.total;
                        app.jobs = page.items;
                    }
                    Ok(TabData::Logs(page)) => {
                        app.total = page.total;
                        app.logs = page.items;
                    }
                    Ok(TabData::Outputs(page)) => {
                        app.total = page.total;
                        let ids: Vec<String> = page.items.iter().map(|o| o.id.clone()).collect();
                        app.outputs = page.items;
                        for id in ids {
                            app.ensure_thumb(id, cx);
                        }
                    }
                    Ok(TabData::Layers(cfg)) => {
                        app.layers = cfg.layers;
                        app.total = app.layers.len();
                    }
                    Err(err) => {
                        app.notify_err(format!("{err}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn refresh_storage(&mut self, cx: &mut Context<Self>) {
        if !self.connected {
            return;
        }
        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx.background_spawn(async move { api.get_storage() }).await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(info) = res {
                    app.storage = Some(info);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn refresh_draft_if_open(&mut self, cx: &mut Context<Self>) {
        if !self.connected {
            return;
        }
        let product_id = match &self.modal {
            Some(Modal::ProductDraft {
                detail: Some(d),
                busy: false,
                ..
            }) => d.id.clone(),
            _ => return,
        };
        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.get_product(&product_id) })
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(next) = res
                    && let Some(Modal::ProductDraft {
                        detail: Some(cur), ..
                    }) = &mut app.modal
                    && cur.id == next.id
                {
                    *cur = next;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn ensure_thumb(&mut self, job_id: String, cx: &mut Context<Self>) {
        if self.thumbs.contains_key(&job_id) || self.loading_thumbs.contains(&job_id) {
            return;
        }
        self.loading_thumbs.insert(job_id.clone());
        let api = self.api();
        let id_clone = job_id.clone();
        cx.spawn(async move |this, cx| {
            let img = cx
                .background_spawn(async move {
                    let bytes = api.fetch_output_bytes(&id_clone, "thumbnail", None).ok()?;
                    decode_render_image(&bytes, Some(240))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.loading_thumbs.remove(&job_id);
                if let Some(render_img) = img {
                    app.thumbs.insert(job_id, render_img);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn open_new_product(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.connected {
            return self.open_connect(window, cx);
        }
        self.modal = Some(Modal::ProductDraft {
            product_id: Uuid::new_v4().simple().to_string(),
            name: String::new(),
            detail: None,
            error: None,
            busy: false,
        });
        self.focus_field(ActiveField::ProductName, String::new(), window);
        cx.notify();
    }

    pub fn open_existing_draft(
        &mut self,
        product_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let api = self.api();
        self.modal = Some(Modal::ProductDraft {
            product_id: product_id.clone(),
            name: String::new(),
            detail: None,
            error: None,
            busy: true,
        });
        cx.notify();

        let _ = window;
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.get_product(&product_id) })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(detail) => {
                    let name = detail.name.clone();
                    app.modal = Some(Modal::ProductDraft {
                        product_id: detail.id.clone(),
                        name: name.clone(),
                        detail: Some(detail),
                        error: None,
                        busy: false,
                    });
                    app.active_field = Some(ActiveField::ProductName);
                    app.editor.reset(name);
                    cx.notify();
                }
                Err(err) => {
                    app.modal = None;
                    app.notify_err(format!("{err}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn begin_add_sku(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (product_id, product_name, has_detail) = match &mut self.modal {
            Some(Modal::ProductDraft {
                product_id,
                name,
                detail,
                error,
                busy,
            }) => {
                let trimmed = name.trim().to_string();
                if trimmed.is_empty() {
                    *error = Some("请先输入产品名".into());
                    cx.notify();
                    return;
                }
                *busy = true;
                *error = None;
                (product_id.clone(), trimmed, detail.is_some())
            }
            _ => return,
        };
        cx.notify();

        let api = self.api();
        let _ = window;
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    let cfg = api.get_config()?;
                    let detail = if has_detail {
                        api.get_product(&product_id)?
                    } else {
                        api.create_draft(&product_id, &product_name)?
                    };
                    anyhow::Ok((cfg, detail))
                })
                .await;

            let _ = this.update(cx, |app, cx| match res {
                Ok((cfg, detail)) => {
                    app.templates = cfg.templates;
                    app.detail_template = cfg.detail_template;
                    app.layers = cfg.layers;
                    let mut colors = HashMap::new();
                    let mut auto_color = HashMap::new();
                    for layer in &app.layers {
                        if layer.kind == "color" {
                            let def = layer
                                .default_color
                                .clone()
                                .or_else(|| layer.presets.first().map(|p| p.color.clone()))
                                .unwrap_or_else(|| "#ffffff".to_string());
                            colors.insert(layer.key.clone(), def);
                            auto_color
                                .insert(layer.key.clone(), layer.auto_color_from.is_some());
                        }
                    }
                    app.modal = Some(Modal::AddSku {
                        product_id: detail.id,
                        product_name: detail.name,
                        sku_id: Uuid::new_v4().simple().to_string(),
                        sku_name: String::new(),
                        template: "random".to_string(),
                        colors,
                        auto_color,
                        files: HashMap::new(),
                        previews: HashMap::new(),
                        error: None,
                        busy: false,
                    });
                    app.active_field = Some(ActiveField::SkuName);
                    app.editor.reset(String::new());
                    cx.notify();
                }
                Err(err) => {
                    if let Some(Modal::ProductDraft { busy, error, .. }) = &mut app.modal {
                        *busy = false;
                        *error = Some(format!("{err}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn pick_image_for_layer(&mut self, layer_key: String, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择 PNG 或 JPEG 图片".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let path_clone = path.clone();
            let loaded = cx
                .background_spawn(async move {
                    let bytes = std::fs::read(&path_clone)?;
                    let preview = decode_render_image(&bytes, Some(180));
                    let dominant = extract_dominant_color(&path_clone).ok().flatten();
                    anyhow::Ok((preview, dominant))
                })
                .await;

            let _ = this.update(cx, |app, cx| match loaded {
                Ok((preview, dominant)) => {
                    let layers = app.layers.clone();
                    if let Some(Modal::AddSku {
                        files,
                        previews,
                        colors,
                        auto_color,
                        error,
                        ..
                    }) = &mut app.modal
                    {
                        *error = None;
                        files.insert(layer_key.clone(), path);
                        if let Some(img) = preview {
                            previews.insert(layer_key.clone(), img);
                        }
                        if let Some(hex) = dominant {
                            for layer in &layers {
                                if layer.kind == "color"
                                    && layer.auto_color_from.as_deref() == Some(layer_key.as_str())
                                    && auto_color.get(&layer.key).copied().unwrap_or(false)
                                {
                                    colors.insert(layer.key.clone(), hex.clone());
                                }
                            }
                        }
                    }
                    cx.notify();
                }
                Err(err) => {
                    if let Some(Modal::AddSku { error, .. }) = &mut app.modal {
                        *error = Some(format!("无法读取图片：{err}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn submit_current_sku(&mut self, cx: &mut Context<Self>) {
        let (product_id, product_name, sku_id, sku_name, template, colors, files) =
            match &mut self.modal {
                Some(Modal::AddSku {
                    product_id,
                    product_name,
                    sku_id,
                    sku_name,
                    template,
                    colors,
                    files,
                    error,
                    busy,
                    ..
                }) => {
                    if *busy {
                        return;
                    }
                    let trimmed = sku_name.trim().to_string();
                    if trimmed.is_empty() {
                        *error = Some("请输入 SKU 名".into());
                        cx.notify();
                        return;
                    }
                    *busy = true;
                    *error = None;
                    (
                        product_id.clone(),
                        product_name.clone(),
                        sku_id.clone(),
                        trimmed,
                        template.clone(),
                        colors.clone(),
                        files.clone(),
                    )
                }
                _ => return,
            };
        cx.notify();

        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    api.submit_sku(&product_id, &sku_id, &sku_name, &template, &colors, &files)
                })
                .await;

            let _ = this.update(cx, |app, cx| match res {
                Ok(detail) => {
                    app.modal = Some(Modal::ProductDraft {
                        product_id: detail.id.clone(),
                        name: product_name.clone(),
                        detail: Some(detail),
                        error: None,
                        busy: false,
                    });
                    app.active_field = Some(ActiveField::ProductName);
                    app.editor.reset(product_name);
                    app.notify_ok("SKU 已提交并加入出图队列");
                    cx.notify();
                }
                Err(err) => {
                    if let Some(Modal::AddSku { busy, error, .. }) = &mut app.modal {
                        *busy = false;
                        *error = Some(format!("{err}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn save_current_product(&mut self, cx: &mut Context<Self>) {
        let (product_id, name) = match &mut self.modal {
            Some(Modal::ProductDraft {
                product_id,
                name,
                detail,
                error,
                busy,
            }) => {
                if *busy {
                    return;
                }
                if detail.as_ref().is_none_or(|d| d.skus.is_empty()) {
                    *error = Some("请先添加至少一个 SKU".into());
                    cx.notify();
                    return;
                }
                let trimmed = name.trim().to_string();
                if trimmed.is_empty() {
                    *error = Some("请输入产品名".into());
                    cx.notify();
                    return;
                }
                *busy = true;
                *error = None;
                (product_id.clone(), trimmed)
            }
            _ => return,
        };
        cx.notify();

        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.save_product(&product_id, &name) })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(_) => {
                    app.modal = None;
                    app.active_field = None;
                    app.notify_ok("产品已保存，开始自动生成透明图和详情页");
                    app.refresh_current_tab(cx);
                    cx.notify();
                }
                Err(err) => {
                    if let Some(Modal::ProductDraft { busy, error, .. }) = &mut app.modal {
                        *busy = false;
                        *error = Some(format!("{err}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn submit_export(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.submit_export(&ids) })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(_) => {
                    app.selected_products.clear();
                    app.notify_ok("导出已提交，打包完成后可在「导出记录」下载");
                    app.tab = ViewTab::Exports;
                    app.offset = 0;
                    app.refresh_current_tab(cx);
                    cx.notify();
                }
                Err(err) => {
                    app.notify_err(format!("{err}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn confirm_rename_product(&mut self, cx: &mut Context<Self>) {
        let (product_id, name) = match &mut self.modal {
            Some(Modal::RenameProduct {
                product_id,
                name,
                error,
                busy,
            }) => {
                if *busy {
                    return;
                }
                let trimmed = name.trim().to_string();
                if trimmed.is_empty() {
                    *error = Some("请输入产品名".into());
                    cx.notify();
                    return;
                }
                *busy = true;
                *error = None;
                (product_id.clone(), trimmed)
            }
            _ => return,
        };
        cx.notify();

        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.rename_product(&product_id, &name) })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(_) => {
                    app.modal = None;
                    app.active_field = None;
                    app.notify_ok("产品名已更新");
                    app.refresh_current_tab(cx);
                    cx.notify();
                }
                Err(err) => {
                    if let Some(Modal::RenameProduct { busy, error, .. }) = &mut app.modal {
                        *busy = false;
                        *error = Some(format!("{err}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn confirm_delete_product(&mut self, cx: &mut Context<Self>) {
        let product_id = match &mut self.modal {
            Some(Modal::ConfirmDeleteProduct {
                product_id, busy, ..
            }) => {
                if *busy {
                    return;
                }
                *busy = true;
                product_id.clone()
            }
            _ => return,
        };
        cx.notify();

        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.delete_product(&product_id) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.modal = None;
                match res {
                    Ok(r) => {
                        app.notify_ok(if r.cleanup_pending {
                            "产品已删除，占用中的文件将在服务重启后自动清理"
                        } else {
                            "产品已删除"
                        });
                        app.refresh_current_tab(cx);
                        app.refresh_storage(cx);
                    }
                    Err(err) => app.notify_err(format!("{err}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn confirm_clear_storage(&mut self, cx: &mut Context<Self>) {
        if let Some(Modal::ConfirmClearStorage { busy, error }) = &mut self.modal {
            if *busy {
                return;
            }
            *busy = true;
            *error = None;
        } else {
            return;
        }
        cx.notify();

        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.clear_storage() })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(r) => {
                    app.storage = Some(StorageInfo {
                        drive: r.drive,
                        total: r.total,
                        free: r.free,
                        project_used: r.project_used,
                    });
                    app.selected_products.clear();
                    app.thumbs.clear();
                    if r.remaining.is_empty() {
                        app.modal = None;
                        app.notify_ok(format!("工作台已清理，释放 {}", format_size(r.released_bytes)));
                    } else if let Some(Modal::ConfirmClearStorage { busy, error }) = &mut app.modal
                    {
                        *busy = false;
                        *error = Some(format!(
                            "记录已清空，以下内容未完全清理：{}",
                            r.remaining.join("、")
                        ));
                    }
                    app.refresh_current_tab(cx);
                    cx.notify();
                }
                Err(err) => {
                    if let Some(Modal::ConfirmClearStorage { busy, error }) = &mut app.modal {
                        *busy = false;
                        *error = Some(format!("{err}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn download_export(&mut self, export_id: String, filename: String, cx: &mut Context<Self>) {
        let dir = self.config.default_download_dir();
        let rx = cx.prompt_for_new_path(&dir, Some(&filename));
        let api = self.api();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(dest))) = rx.await else {
                return;
            };
            let dest_clone = dest.clone();
            let res = cx
                .background_spawn(async move { api.download_export(&export_id, &dest_clone) })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(_) => {
                    if let Some(parent) = dest.parent() {
                        app.config.download_dir = Some(parent.to_string_lossy().into_owned());
                        let _ = app.config.save();
                    }
                    app.notify_ok(format!("已下载到 {}", dest.display()));
                    app.refresh_current_tab(cx);
                    cx.notify();
                }
                Err(err) => {
                    app.notify_err(format!("{err}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn download_output(
        &mut self,
        job_id: String,
        kind: String,
        suggested: String,
        cx: &mut Context<Self>,
    ) {
        let dir = self.config.default_download_dir();
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        let api = self.api();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(dest))) = rx.await else {
                return;
            };
            let dest_clone = dest.clone();
            let res = cx
                .background_spawn(async move { api.download_output(&job_id, &kind, &dest_clone) })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(_) => {
                    if let Some(parent) = dest.parent() {
                        app.config.download_dir = Some(parent.to_string_lossy().into_owned());
                        let _ = app.config.save();
                    }
                    app.notify_ok(format!("已保存到 {}", dest.display()));
                    cx.notify();
                }
                Err(err) => {
                    app.notify_err(format!("{err}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn delete_output(&mut self, job_id: String, cx: &mut Context<Self>) {
        let api = self.api();
        let id_clone = job_id.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.delete_output(&id_clone) })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(_) => {
                    app.thumbs.remove(&job_id);
                    app.notify_ok("已删除输出图");
                    app.refresh_current_tab(cx);
                    app.refresh_storage(cx);
                    cx.notify();
                }
                Err(err) => {
                    app.notify_err(format!("{err}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn open_preview(
        &mut self,
        job_id: String,
        title: String,
        slices: Vec<String>,
        slice: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let chosen = slice.or_else(|| slices.first().cloned());
        self.modal = Some(Modal::ImagePreview {
            job_id: job_id.clone(),
            title,
            slices,
            current_slice: chosen.clone(),
            image: None,
            loading: true,
            error: None,
        });
        cx.notify();

        let api = self.api();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    let bytes = api.fetch_output_bytes(&job_id, "image", chosen.as_deref())?;
                    decode_render_image(&bytes, Some(1600))
                        .ok_or_else(|| anyhow::anyhow!("无法解码图片"))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Some(Modal::ImagePreview {
                    image,
                    loading,
                    error,
                    ..
                }) = &mut app.modal
                {
                    *loading = false;
                    match res {
                        Ok(img) => *image = Some(img),
                        Err(err) => *error = Some(format!("{err}")),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn persist_layers(&mut self, next_layers: Vec<LayerSpec>, cx: &mut Context<Self>) {
        self.saving_layers = true;
        cx.notify();
        let api = self.api();
        let payload = LayerConfig {
            layers: next_layers,
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { api.put_layers(&payload) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.saving_layers = false;
                match res {
                    Ok(saved) => {
                        app.layers = saved.layers;
                        app.modal = None;
                        app.active_field = None;
                        app.notify_ok("全局图层配置已保存到服务端并生效");
                    }
                    Err(err) => {
                        if let Some(Modal::EditLayer { error, .. }) = &mut app.modal {
                            *error = Some(format!("{err}"));
                        } else {
                            app.notify_err(format!("{err}"));
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn save_edited_layer(&mut self, cx: &mut Context<Self>) {
        let modal_data = match &self.modal {
            Some(Modal::EditLayer {
                index,
                key,
                label,
                target,
                aliases,
                kind,
                required,
                default_color,
                auto_color_from,
                presets_text,
                ..
            }) => (
                *index,
                key.trim().to_string(),
                label.trim().to_string(),
                target.trim().to_string(),
                aliases.clone(),
                kind.clone(),
                *required,
                default_color.trim().to_string(),
                auto_color_from.trim().to_string(),
                presets_text.clone(),
            ),
            _ => return,
        };
        let (
            index,
            key,
            label,
            target,
            aliases_raw,
            kind,
            required,
            default_color,
            auto_from,
            presets_raw,
        ) = modal_data;

        let aliases: Vec<String> = aliases_raw
            .split([',', '，'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let mut presets = Vec::new();
        if kind == "color" {
            for item in presets_raw.split([',', '，']) {
                let s = item.trim();
                if s.is_empty() {
                    continue;
                }
                let (name, color) = if let Some((n, c)) = s.rsplit_once(':') {
                    (n.trim().to_string(), c.trim().to_lowercase())
                } else {
                    (s.to_string(), s.to_lowercase())
                };
                presets.push(ColorPreset {
                    name: if name.is_empty() { color.clone() } else { name },
                    color,
                });
            }
        }

        let spec = LayerSpec {
            key,
            label,
            target,
            aliases,
            kind: kind.clone(),
            required,
            default_color: if kind == "color" && !default_color.is_empty() {
                Some(default_color.to_lowercase())
            } else {
                None
            },
            presets,
            auto_color_from: if kind == "color" && !auto_from.is_empty() {
                Some(auto_from)
            } else {
                None
            },
        };

        let mut next = self.layers.clone();
        if let Some(i) = index {
            if i < next.len() {
                next[i] = spec;
            }
        } else {
            next.push(spec);
        }
        self.persist_layers(next, cx);
    }

    pub fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            if self.modal.is_some() {
                self.modal = None;
                self.active_field = None;
                cx.notify();
            }
            return;
        }
        if self.active_field.is_some() {
            if event.keystroke.key == "enter" {
                match &self.modal {
                    Some(Modal::Connect { url, token, .. }) => {
                        let (u, t) = (url.clone(), token.clone());
                        self.connect_server(u, t, cx);
                    }
                    Some(Modal::RenameProduct { .. }) => self.confirm_rename_product(cx),
                    Some(Modal::AddSku { .. }) => self.submit_current_sku(cx),
                    Some(Modal::EditLayer { .. }) => self.save_edited_layer(cx),
                    _ => {}
                }
                return;
            }
            if self.editor.key(&event.keystroke, cx) {
                self.sync_editor_to_modal();
                cx.notify();
            }
        }
        let _ = window;
    }
}

impl EntityInputHandler for StudioApp {
    fn text_for_range(
        &mut self,
        r: std::ops::Range<usize>,
        actual: &mut Option<std::ops::Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let r = self.editor.bytes(r);
        *actual = Some(self.editor.units(r.clone()));
        Some(self.editor.text[r].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.editor.units(self.editor.selection.clone()),
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<std::ops::Range<usize>> {
        self.editor.marked.clone().map(|r| self.editor.units(r))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.editor.marked = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        r: Option<std::ops::Range<usize>>,
        s: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_field.is_none() {
            return;
        }
        self.editor.update(r, s, false, None);
        self.sync_editor_to_modal();
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<std::ops::Range<usize>>,
        s: &str,
        c: Option<std::ops::Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_field.is_none() {
            return;
        }
        self.editor.update(r, s, true, c);
        self.sync_editor_to_modal();
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: std::ops::Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

fn main() {
    Application::new().with_assets(Icons).run(|cx| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let display = cx
            .primary_display()
            .map(|d| d.bounds().size)
            .unwrap_or(size(px(1440.), px(900.)));
        let bounds = Bounds::centered(
            None,
            size(
                (display.width - px(100.)).clamp(px(1040.), px(1460.)),
                (display.height - px(120.)).clamp(px(680.), px(940.)),
            ),
            cx,
        );

        let fonts = cx.text_system().all_font_names();
        let font = [
            "Microsoft YaHei UI",
            "微软雅黑",
            "PingFang SC",
            "Segoe UI",
            ".SystemUIFont",
        ]
        .into_iter()
        .find(|name| fonts.iter().any(|f| f.eq_ignore_ascii_case(name)))
        .unwrap_or(".SystemUIFont");

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(960.), px(640.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Photoshop 样机工作台 · GPUI".into()),
                ..Default::default()
            }),
            ..Default::default()
        };

        cx.open_window(options, move |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                window.focus(&focus);
                let cfg = ClientConfig::load();
                let auto_connect = !cfg.token.is_empty();
                let mut app = StudioApp {
                    config: cfg,
                    focus,
                    font: font.into(),
                    connected: false,
                    server_version: String::new(),
                    queue_name: String::new(),
                    templates: Vec::new(),
                    detail_template: None,
                    layers: Vec::new(),
                    max_upload_bytes: 50 * 1024 * 1024,
                    tab: ViewTab::Products,
                    offset: 0,
                    limit: 24,
                    total: 0,
                    products: Vec::new(),
                    exports: Vec::new(),
                    jobs: Vec::new(),
                    logs: Vec::new(),
                    outputs: Vec::new(),
                    storage: None,
                    selected_products: HashSet::new(),
                    thumbs: HashMap::new(),
                    loading_thumbs: HashSet::new(),
                    modal: None,
                    active_field: None,
                    editor: Editor::default(),
                    notice: None,
                    busy_list: false,
                    saving_layers: false,
                };

                if auto_connect {
                    let u = app.config.server_url.clone();
                    let t = app.config.token.clone();
                    app.connect_server(u, t, cx);
                } else {
                    app.open_connect(window, cx);
                }

                // 5 秒自动刷新列表与草稿，60 秒刷新磁盘空间
                cx.spawn(async move |this, cx| {
                    let mut ticks: u64 = 0;
                    loop {
                        cx.background_executor().timer(Duration::from_secs(5)).await;
                        ticks += 1;
                        let ok = this.update(cx, |app, cx| {
                            if !app.connected {
                                return;
                            }
                            if !matches!(
                                app.modal,
                                Some(Modal::ConfirmClearStorage { .. } | Modal::EditLayer { .. })
                            ) {
                                if !matches!(app.tab, ViewTab::Outputs | ViewTab::Layers) {
                                    app.refresh_current_tab(cx);
                                }
                                app.refresh_draft_if_open(cx);
                            }
                            if ticks % 12 == 0 {
                                app.refresh_storage(cx);
                            }
                        });
                        if ok.is_err() {
                            break;
                        }
                    }
                })
                .detach();

                app
            })
        })
        .expect("创建 GPUI 窗口失败");
        cx.activate(true);
    });
}
