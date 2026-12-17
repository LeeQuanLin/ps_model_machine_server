use crate::color::parse_hex_rgb;
use crate::theme::*;
use crate::{ActiveField, Modal, StudioApp, ViewTab};
use gpui::{prelude::*, *};

impl StudioApp {
    fn status_badge(&self, status: &str) -> Div {
        let p = self.palette();
        let (fg, bg) = match status {
            "done" | "info" => (p.success, p.success_bg),
            "failed" | "error" => (p.danger, p.danger_bg),
            "skipped" | "warning" | "blocked" | "cancelled" | "removed" => (p.warn, p.warn_bg),
            "running" | "mockups" | "subject" | "detail" => (p.accent, p.accent_bg),
            _ => (p.muted, p.sub),
        };
        div()
            .px(px(8.))
            .py(px(2.))
            .rounded(px(99.))
            .bg(bg)
            .text_color(fg)
            .text_size(px(12.))
            .whitespace_nowrap()
            .child(status_label(status))
    }

    fn text_field(
        &self,
        id: impl Into<ElementId>,
        field: ActiveField,
        value: &str,
        placeholder: &'static str,
        mask: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette();
        let active = self.active_field.as_ref() == Some(&field);
        let value_owned = value.to_string();
        let field_click = field.clone();

        let content: Div = if active {
            let handle = self.focus.clone();
            let entity = cx.entity();
            let raw = &self.editor.text;
            let display: String = if mask {
                "•".repeat(raw.chars().count())
            } else {
                raw.clone()
            };
            let r = self.editor.selection.clone();
            let (before, sel, after) = if mask {
                let start_chars = raw[..r.start.min(raw.len())].chars().count();
                let end_chars = raw[..r.end.min(raw.len())].chars().count();
                let total = display.chars().count();
                let b: String = display.chars().take(start_chars).collect();
                let s: String = display
                    .chars()
                    .skip(start_chars)
                    .take(end_chars.saturating_sub(start_chars))
                    .collect();
                let a: String = display
                    .chars()
                    .skip(end_chars)
                    .take(total.saturating_sub(end_chars))
                    .collect();
                (b, s, a)
            } else {
                let s0 = r.start.min(raw.len());
                let s1 = r.end.min(raw.len());
                (
                    raw[..s0].to_string(),
                    raw[s0..s1].to_string(),
                    raw[s1..].to_string(),
                )
            };

            row()
                .w_full()
                .overflow_hidden()
                .child(label(before, 14.))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, win, cx| {
                            win.handle_input(&handle, ElementInputHandler::new(bounds, entity), cx);
                        },
                    )
                    .w(px(1.5))
                    .h(px(18.))
                    .flex_none()
                    .bg(p.accent),
                )
                .when(!sel.is_empty(), |v| {
                    v.child(label(sel, 14.).bg(p.accent_bg))
                })
                .child(label(after, 14.))
        } else if value.is_empty() {
            row().child(label(placeholder, 14.).text_color(p.muted))
        } else {
            let shown = if mask {
                "•".repeat(value.chars().count().min(32))
            } else {
                value.to_string()
            };
            row().overflow_hidden().child(label(shown, 14.))
        };

        row()
            .id(id)
            .w_full()
            .h(px(36.))
            .px(px(10.))
            .rounded(px(6.))
            .bg(p.field)
            .border_1()
            .border_color(if active { p.accent } else { p.border })
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, _, window, cx| {
                    cx.stop_propagation();
                    app.focus_field(field_click.clone(), value_owned.clone(), window);
                    cx.notify();
                }),
            )
            .child(content)
    }

    fn action_btn(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        glyph: Option<&'static str>,
        primary: bool,
        danger: bool,
        disabled: bool,
        on_click: impl Fn(&mut Self, &ClickEvent, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette();
        let (bg, fg, border) = if primary {
            (p.button, p.on_button, p.button)
        } else if danger {
            (p.danger_bg, p.danger, p.danger_bg)
        } else {
            (p.sub, p.ink, p.border)
        };
        row()
            .id(id)
            .flex_none()
            .h(px(32.))
            .px(px(12.))
            .gap(px(6.))
            .rounded(px(6.))
            .bg(bg)
            .border_1()
            .border_color(border)
            .text_color(fg)
            .when_some(glyph, |v, g| v.child(icon(g, 15.).text_color(fg)))
            .child(label(text, 13.))
            .when(disabled, |v| v.opacity(0.45))
            .when(!disabled, |v| {
                v.cursor_pointer()
                    .hover(move |s| s.opacity(0.88))
                    .on_click(cx.listener(move |app, ev, win, cx| {
                        cx.stop_propagation();
                        on_click(app, ev, win, cx);
                    }))
            })
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let nav_items = [
            (ViewTab::Products, "products", "产品列表"),
            (ViewTab::Exports, "exports", "导出记录"),
            (ViewTab::Queue, "queue", "任务队列"),
            (ViewTab::Logs, "logs", "运行日志"),
            (ViewTab::Outputs, "outputs", "输出图管理"),
            (ViewTab::Layers, "layers", "图层配置"),
        ];

        let mut nav = col().gap(px(4.)).px(px(12.));
        for (tab, glyph, title) in nav_items {
            let active = self.tab == tab;
            nav = nav.child(
                row()
                    .id(SharedString::from(format!("nav-{tab:?}")))
                    .h(px(38.))
                    .px(px(12.))
                    .gap(px(10.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .bg(if active { p.accent_bg } else { rgba(0) })
                    .text_color(if active { p.accent } else { p.ink })
                    .hover(move |s| s.bg(if active { p.accent_bg } else { p.sub }))
                    .on_click(cx.listener(move |app, _, _, cx| app.switch_tab(tab, cx)))
                    .child(icon(glyph, 17.).text_color(if active { p.accent } else { p.muted }))
                    .child(label(title, 14.)),
            );
        }

        // 磁盘空间卡片
        let (drive, total_str, free_str, used_str, pct) = if let Some(s) = &self.storage {
            let ratio = if s.total > 0 {
                (s.free as f32 / s.total as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (
                s.drive.clone(),
                format_size(s.total),
                format_size(s.free),
                format_size(s.project_used),
                ratio,
            )
        } else {
            (
                String::new(),
                "—".into(),
                "—".into(),
                "—".into(),
                0.0,
            )
        };

        let storage_card = col()
            .mx(px(12.))
            .p(px(12.))
            .gap(px(8.))
            .rounded(px(10.))
            .bg(p.sub)
            .border_1()
            .border_color(p.border)
            .child(
                row()
                    .justify_between()
                    .child(
                        row()
                            .gap(px(6.))
                            .child(icon("drive", 15.).text_color(p.muted))
                            .child(strong("磁盘空间", 13.)),
                    )
                    .child(label(drive, 12.).text_color(p.muted)),
            )
            .child(
                div()
                    .w_full()
                    .h(px(6.))
                    .rounded(px(99.))
                    .bg(p.border)
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative(pct))
                            .rounded(px(99.))
                            .bg(p.accent),
                    ),
            )
            .child(
                col()
                    .gap(px(3.))
                    .child(
                        row()
                            .justify_between()
                            .child(label("可用 / 总容量", 12.).text_color(p.muted))
                            .child(label(format!("{free_str} / {total_str}"), 12.)),
                    )
                    .child(
                        row()
                            .justify_between()
                            .child(label("工作台占用", 12.).text_color(p.muted))
                            .child(label(used_str, 12.)),
                    ),
            )
            .child(
                self.action_btn(
                    "open-clear-storage",
                    "释放空间",
                    Some("trash"),
                    false,
                    true,
                    !self.connected,
                    |app, _, _, cx| {
                        app.modal = Some(Modal::ConfirmClearStorage {
                            error: None,
                            busy: false,
                        });
                        cx.notify();
                    },
                    cx,
                )
                .w_full()
                .justify_center(),
            );

        col()
            .w(px(236.))
            .flex_none()
            .h_full()
            .bg(p.panel)
            .border_r_1()
            .border_color(p.border)
            .py(px(16.))
            .gap(px(14.))
            .child(
                col()
                    .px(px(16.))
                    .gap(px(4.))
                    .child(strong("样机工作台", 18.))
                    .child(
                        label(
                            if self.connected {
                                format!("服务端 v{}", self.server_version)
                            } else {
                                "未连接服务端".into()
                            },
                            12.,
                        )
                        .text_color(p.muted),
                    ),
            )
            .child(
                div().px(px(12.)).child(
                    row()
                        .id("connect-btn")
                        .w_full()
                        .h(px(36.))
                        .px(px(10.))
                        .gap(px(8.))
                        .rounded(px(8.))
                        .bg(if self.connected {
                            p.success_bg
                        } else {
                            p.accent_bg
                        })
                        .text_color(if self.connected { p.success } else { p.accent })
                        .cursor_pointer()
                        .on_click(cx.listener(|app, _, win, cx| app.open_connect(win, cx)))
                        .child(icon("link", 15.).text_color(if self.connected {
                            p.success
                        } else {
                            p.accent
                        }))
                        .child(label(
                            if self.connected {
                                "已连接 · 设置"
                            } else {
                                "连接服务端"
                            },
                            13.,
                        )),
                ),
            )
            .child(nav)
            .child(div().flex_1())
            .child(storage_card)
            .child(
                row()
                    .px(px(12.))
                    .justify_between()
                    .child(label("外观", 12.).text_color(p.muted))
                    .child(self.action_btn(
                        "toggle-theme",
                        if self.config.dark_mode { "浅色" } else { "深色" },
                        Some(if self.config.dark_mode { "sun" } else { "moon" }),
                        false,
                        false,
                        false,
                        |app, _, _, cx| {
                            app.config.dark_mode = !app.config.dark_mode;
                            let _ = app.config.save();
                            cx.notify();
                        },
                        cx,
                    )),
            )
    }

    fn render_header(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let title = match self.tab {
            ViewTab::Products => "产品列表",
            ViewTab::Exports => "导出记录",
            ViewTab::Queue => "任务队列",
            ViewTab::Logs => "运行日志",
            ViewTab::Outputs => "输出图管理",
            ViewTab::Layers => "全局图层配置",
        };

        let mut actions = row().gap(px(8.));
        match self.tab {
            ViewTab::Products => {
                let sel_count = self.selected_products.len();
                let batch_label = if sel_count > 0 {
                    format!("批量导出（{sel_count}）")
                } else {
                    "批量导出".into()
                };
                actions = actions
                    .child(self.action_btn(
                        "batch-export",
                        batch_label,
                        Some("download"),
                        false,
                        false,
                        !self.connected || sel_count == 0,
                        |app, _, _, cx| {
                            let ids: Vec<String> = app.selected_products.iter().cloned().collect();
                            app.submit_export(ids, cx);
                        },
                        cx,
                    ))
                    .child(self.action_btn(
                        "new-product",
                        "新增产品",
                        Some("plus"),
                        true,
                        false,
                        !self.connected,
                        |app, _, win, cx| app.open_new_product(win, cx),
                        cx,
                    ));
            }
            ViewTab::Layers => {
                actions = actions.child(self.action_btn(
                    "add-layer",
                    "新增图层",
                    Some("plus"),
                    true,
                    false,
                    !self.connected || self.saving_layers,
                    |app, _, win, cx| {
                        app.modal = Some(Modal::EditLayer {
                            index: None,
                            key: String::new(),
                            label: String::new(),
                            target: String::new(),
                            aliases: String::new(),
                            kind: "image".into(),
                            required: false,
                            default_color: "#a4b6c9".into(),
                            auto_color_from: String::new(),
                            presets_text: String::new(),
                            error: None,
                        });
                        app.focus_field(ActiveField::LayerKey, String::new(), win);
                        cx.notify();
                    },
                    cx,
                ));
            }
            _ => {}
        }

        actions = actions.child(self.action_btn(
            "refresh-tab",
            "刷新",
            Some("refresh"),
            false,
            false,
            !self.connected,
            |app, _, _, cx| {
                app.refresh_current_tab(cx);
                app.refresh_storage(cx);
            },
            cx,
        ));

        row()
            .h(px(60.))
            .flex_none()
            .px(px(20.))
            .bg(p.panel)
            .border_b_1()
            .border_color(p.border)
            .justify_between()
            .child(
                row()
                    .gap(px(12.))
                    .child(strong(title, 18.))
                    .when(self.connected && self.tab != ViewTab::Layers, |v| {
                        v.child(label(format!("共 {} 条", self.total), 13.).text_color(p.muted))
                    }),
            )
            .child(actions)
    }

    fn render_products(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        if self.products.is_empty() {
            return col()
                .flex_1()
                .items_center()
                .justify_center()
                .child(label("暂无产品，点击右上角「新增产品」开始配置。", 14.).text_color(p.muted));
        }

        let mut list = col().gap(px(8.));
        for item in &self.products {
            let pid = item.id.clone();
            let pname = item.name.clone();
            let is_draft = item.status == "draft";
            let downloadable = item.downloadable;
            let checked = self.selected_products.contains(&pid);
            let thumb = item
                .thumbnail_job_id
                .as_ref()
                .and_then(|jid| self.thumbs.get(jid).cloned());

            let pid_chk = pid.clone();
            let pid_act = pid.clone();
            let pid_ren = pid.clone();
            let pname_ren = pname.clone();
            let pid_del = pid.clone();
            let pname_del = pname.clone();

            list = list.child(
                row()
                    .w_full()
                    .p(px(12.))
                    .gap(px(14.))
                    .rounded(px(10.))
                    .bg(p.panel)
                    .border_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .id(SharedString::from(format!("chk-{pid}")))
                            .w(px(20.))
                            .h(px(20.))
                            .rounded(px(4.))
                            .border_1()
                            .border_color(if checked { p.button } else { p.border })
                            .bg(if checked { p.button } else { p.field })
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(!downloadable, |v| v.opacity(0.35))
                            .when(downloadable, |v| {
                                v.cursor_pointer().on_click(cx.listener(move |app, _, _, cx| {
                                    if !app.selected_products.remove(&pid_chk) {
                                        app.selected_products.insert(pid_chk.clone());
                                    }
                                    cx.notify();
                                }))
                            })
                            .when(checked, |v| v.child(icon("check", 13.).text_color(p.on_button))),
                    )
                    .child(
                        div()
                            .w(px(52.))
                            .h(px(52.))
                            .flex_none()
                            .rounded(px(6.))
                            .bg(p.sub)
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .justify_center()
                            .map(|v| {
                                if let Some(t) = thumb {
                                    v.child(img(t).size_full().object_fit(ObjectFit::Cover))
                                } else {
                                    v.child(label("无图", 11.).text_color(p.muted))
                                }
                            }),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(
                                row()
                                    .gap(px(8.))
                                    .child(strong(pname.clone(), 15.).truncate())
                                    .child(self.status_badge(&item.status)),
                            )
                            .child(
                                row()
                                    .gap(px(14.))
                                    .child(
                                        label(
                                            format!("SKU 进度：{} / {}", item.sku_done, item.sku_count),
                                            12.,
                                        )
                                        .text_color(p.muted),
                                    )
                                    .child(
                                        label(format!("创建：{}", format_time(&item.created_at)), 12.)
                                            .text_color(p.muted),
                                    )
                                    .when_some(item.downloaded_at.as_ref(), |v, dt| {
                                        v.child(
                                            label(format!("下载：{}", format_time(dt)), 12.)
                                                .text_color(p.muted),
                                        )
                                    }),
                            )
                            .when(!item.message.is_empty(), |v| {
                                v.child(label(item.message.clone(), 12.).text_color(p.danger))
                            }),
                    )
                    .child(
                        row()
                            .gap(px(6.))
                            .child(self.action_btn(
                                SharedString::from(format!("act-{pid}")),
                                if is_draft { "继续配置" } else { "导出" },
                                Some(if is_draft { "pencil" } else { "download" }),
                                is_draft,
                                false,
                                !is_draft && !downloadable,
                                move |app, _, win, cx| {
                                    if is_draft {
                                        app.open_existing_draft(pid_act.clone(), win, cx);
                                    } else {
                                        app.submit_export(vec![pid_act.clone()], cx);
                                    }
                                },
                                cx,
                            ))
                            .child(self.action_btn(
                                SharedString::from(format!("ren-{pid}")),
                                "改名",
                                None,
                                false,
                                false,
                                false,
                                move |app, _, win, cx| {
                                    app.modal = Some(Modal::RenameProduct {
                                        product_id: pid_ren.clone(),
                                        name: pname_ren.clone(),
                                        error: None,
                                        busy: false,
                                    });
                                    app.focus_field(
                                        ActiveField::RenameName,
                                        pname_ren.clone(),
                                        win,
                                    );
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.action_btn(
                                SharedString::from(format!("del-{pid}")),
                                "删除",
                                None,
                                false,
                                true,
                                false,
                                move |app, _, _, cx| {
                                    app.modal = Some(Modal::ConfirmDeleteProduct {
                                        product_id: pid_del.clone(),
                                        name: pname_del.clone(),
                                        busy: false,
                                    });
                                    cx.notify();
                                },
                                cx,
                            )),
                    ),
            );
        }
        list
    }

    fn render_exports(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        if self.exports.is_empty() {
            return col()
                .flex_1()
                .items_center()
                .justify_center()
                .child(label("暂无导出记录。", 14.).text_color(p.muted));
        }

        let mut list = col().gap(px(8.));
        for item in &self.exports {
            let eid = item.id.clone();
            let filename = item.filename.clone();
            let can_dl = item.status == "done";
            let eid_dl = eid.clone();
            let fname_dl = filename.clone();

            list = list.child(
                row()
                    .w_full()
                    .p(px(12.))
                    .gap(px(14.))
                    .rounded(px(10.))
                    .bg(p.panel)
                    .border_1()
                    .border_color(p.border)
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(
                                row()
                                    .gap(px(8.))
                                    .child(strong(filename, 14.).truncate())
                                    .child(self.status_badge(&item.status))
                                    .child(
                                        label(format!("{} 个产品", item.product_count), 12.)
                                            .text_color(p.muted),
                                    ),
                            )
                            .child(
                                row()
                                    .gap(px(14.))
                                    .child(
                                        label(format!("提交：{}", format_time(&item.created_at)), 12.)
                                            .text_color(p.muted),
                                    )
                                    .when_some(item.size, |v, sz| {
                                        v.child(
                                            label(format!("大小：{}", format_size(sz)), 12.)
                                                .text_color(p.muted),
                                        )
                                    })
                                    .when_some(item.downloaded_at.as_ref(), |v, dt| {
                                        v.child(
                                            label(format!("已下载：{}", format_time(dt)), 12.)
                                                .text_color(p.muted),
                                        )
                                    }),
                            )
                            .when_some(item.error.as_ref(), |v, err| {
                                v.child(label(err.clone(), 12.).text_color(p.danger))
                            }),
                    )
                    .child(self.action_btn(
                        SharedString::from(format!("dl-{eid}")),
                        "下载 ZIP",
                        Some("download"),
                        can_dl,
                        false,
                        !can_dl,
                        move |app, _, _, cx| {
                            app.download_export(eid_dl.clone(), fname_dl.clone(), cx);
                        },
                        cx,
                    )),
            );
        }
        list
    }

    fn render_queue(&self) -> Div {
        let p = self.palette();
        if self.jobs.is_empty() {
            return col()
                .flex_1()
                .items_center()
                .justify_center()
                .child(label("暂无排队或历史任务。", 14.).text_color(p.muted));
        }

        let mut list = col().gap(px(6.));
        for job in &self.jobs {
            let title = match &job.sku_name {
                Some(s) if !s.is_empty() => format!("{} · {s}", kind_label(&job.kind)),
                _ => kind_label(&job.kind).to_string(),
            };
            list = list.child(
                row()
                    .w_full()
                    .p(px(10.))
                    .gap(px(12.))
                    .rounded(px(8.))
                    .bg(p.panel)
                    .border_1()
                    .border_color(p.border)
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(3.))
                            .child(
                                row()
                                    .gap(px(8.))
                                    .child(strong(
                                        job.product_name.clone().unwrap_or_else(|| "独立任务".into()),
                                        14.,
                                    ))
                                    .child(label(title, 13.).text_color(p.muted))
                                    .child(self.status_badge(&job.status)),
                            )
                            .child(
                                row()
                                    .gap(px(12.))
                                    .child(label(format!("模板：{}", job.template), 12.).text_color(p.muted))
                                    .child(
                                        label(format!("时间：{}", format_time(&job.created_at)), 12.)
                                            .text_color(p.muted),
                                    ),
                            )
                            .when(!job.detail.is_empty(), |v| {
                                v.child(label(job.detail.clone(), 12.).text_color(p.muted))
                            }),
                    ),
            );
        }
        list
    }

    fn render_logs(&self) -> Div {
        let p = self.palette();
        if self.logs.is_empty() {
            return col()
                .flex_1()
                .items_center()
                .justify_center()
                .child(label("暂无运行日志。", 14.).text_color(p.muted));
        }

        let mut list = col().gap(px(5.));
        for entry in &self.logs {
            list = list.child(
                row()
                    .w_full()
                    .px(px(10.))
                    .py(px(8.))
                    .gap(px(10.))
                    .rounded(px(6.))
                    .bg(p.panel)
                    .border_1()
                    .border_color(p.border)
                    .child(label(format_time(&entry.at), 12.).text_color(p.muted))
                    .child(self.status_badge(&entry.level))
                    .when_some(entry.product_name.as_ref(), |v, pn| {
                        v.child(strong(pn.clone(), 12.))
                    })
                    .child(div().flex_1().min_w_0().text_size(px(13.)).child(entry.message.clone())),
            );
        }
        list
    }

    fn render_outputs(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        if self.outputs.is_empty() {
            return col()
                .flex_1()
                .items_center()
                .justify_center()
                .child(label("任务完成后，输出图将显示在这里。", 14.).text_color(p.muted));
        }

        let mut grid = div().flex().flex_wrap().gap(px(12.));
        for out in &self.outputs {
            let jid = out.id.clone();
            let name = out
                .download_name
                .clone()
                .unwrap_or_else(|| out.template.clone());
            let thumb = self.thumbs.get(&jid).cloned();

            let jid_prev = jid.clone();
            let title_prev = name.clone();
            let slices_prev = out.slices.clone();

            let jid_dl = jid.clone();
            let name_dl = name.clone();
            let is_detail = out.kind == "detail";

            let jid_tr = jid.clone();
            let name_tr = format!("{}-透明图.png", name.trim_end_matches(".png"));

            let jid_del = jid.clone();

            grid = grid.child(
                col()
                    .w(px(238.))
                    .p(px(10.))
                    .gap(px(8.))
                    .rounded(px(10.))
                    .bg(p.panel)
                    .border_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .id(SharedString::from(format!("prev-{jid}")))
                            .w_full()
                            .h(px(164.))
                            .rounded(px(6.))
                            .bg(p.sub)
                            .overflow_hidden()
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(cx.listener(move |app, _, _, cx| {
                                app.open_preview(
                                    jid_prev.clone(),
                                    title_prev.clone(),
                                    slices_prev.clone(),
                                    None,
                                    cx,
                                );
                            }))
                            .map(|v| {
                                if let Some(t) = thumb {
                                    v.child(img(t).size_full().object_fit(ObjectFit::Contain))
                                } else {
                                    v.child(label("加载中…", 12.).text_color(p.muted))
                                }
                            }),
                    )
                    .child(strong(name.clone(), 13.).truncate())
                    .child(
                        label(
                            format!(
                                "{} · {}",
                                out.product_name.clone().unwrap_or_else(|| "独立".into()),
                                kind_label(&out.kind)
                            ),
                            12.,
                        )
                        .text_color(p.muted)
                        .truncate(),
                    )
                    .child(
                        row()
                            .gap(px(6.))
                            .flex_wrap()
                            .child(self.action_btn(
                                SharedString::from(format!("odl-{jid}")),
                                if is_detail { "下载切片" } else { "下载" },
                                None,
                                false,
                                false,
                                false,
                                move |app, _, _, cx| {
                                    app.download_output(
                                        jid_dl.clone(),
                                        "download".into(),
                                        name_dl.clone(),
                                        cx,
                                    );
                                },
                                cx,
                            ))
                            .when(out.has_transparent, |v| {
                                v.child(self.action_btn(
                                    SharedString::from(format!("otr-{jid}")),
                                    "透明图",
                                    None,
                                    false,
                                    false,
                                    false,
                                    move |app, _, _, cx| {
                                        app.download_output(
                                            jid_tr.clone(),
                                            "transparent".into(),
                                            name_tr.clone(),
                                            cx,
                                        );
                                    },
                                    cx,
                                ))
                            })
                            .child(self.action_btn(
                                SharedString::from(format!("odel-{jid}")),
                                "删除",
                                None,
                                false,
                                true,
                                !out.can_delete,
                                move |app, _, _, cx| {
                                    app.delete_output(jid_del.clone(), cx);
                                },
                                cx,
                            )),
                    ),
            );
        }
        grid
    }

    fn render_layers(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let mut list = col().gap(px(10.)).child(
            div()
                .p(px(12.))
                .rounded(px(8.))
                .bg(p.sub)
                .text_size(px(13.))
                .text_color(p.muted)
                .child("所有样机共用此图层配置（保存在服务端 templates/layers.json）。修改后立即生效，前端添加 SKU 时会直接按此处配置生成表单。"),
        );

        for (idx, layer) in self.layers.iter().enumerate() {
            let count = self.layers.len();
            let layer_edit = layer.clone();
            list = list.child(
                row()
                    .w_full()
                    .p(px(12.))
                    .gap(px(12.))
                    .rounded(px(10.))
                    .bg(p.panel)
                    .border_1()
                    .border_color(p.border)
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(
                                row()
                                    .gap(px(8.))
                                    .child(strong(layer.label.clone(), 15.))
                                    .child(
                                        div()
                                            .px(px(6.))
                                            .py(px(1.))
                                            .rounded(px(4.))
                                            .bg(p.sub)
                                            .text_size(px(12.))
                                            .text_color(p.muted)
                                            .child(layer.key.clone()),
                                    )
                                    .child(
                                        div()
                                            .px(px(7.))
                                            .py(px(1.))
                                            .rounded(px(99.))
                                            .bg(p.accent_bg)
                                            .text_size(px(12.))
                                            .text_color(p.accent)
                                            .child(kind_label(&layer.kind)),
                                    )
                                    .when(layer.required, |v| {
                                        v.child(label("必填", 12.).text_color(p.danger))
                                    }),
                            )
                            .child(
                                row()
                                    .gap(px(14.))
                                    .child(
                                        label(format!("PSD 目标图层：{}", layer.target), 12.)
                                            .text_color(p.muted),
                                    )
                                    .when(!layer.aliases.is_empty(), |v| {
                                        v.child(
                                            label(
                                                format!("备用名：{}", layer.aliases.join("、")),
                                                12.,
                                            )
                                            .text_color(p.muted),
                                        )
                                    })
                                    .when_some(layer.auto_color_from.as_ref(), |v, src| {
                                        v.child(
                                            label(format!("自动取色源：{src}"), 12.)
                                                .text_color(p.muted),
                                        )
                                    }),
                            )
                            .when(layer.kind == "color" && !layer.presets.is_empty(), |v| {
                                let mut sw = row().gap(px(6.)).pt(px(2.));
                                for preset in &layer.presets {
                                    let bg = parse_hex_rgb(&preset.color).unwrap_or(p.sub);
                                    sw = sw.child(
                                        row()
                                            .gap(px(4.))
                                            .px(px(6.))
                                            .py(px(2.))
                                            .rounded(px(4.))
                                            .bg(p.sub)
                                            .child(
                                                div()
                                                    .w(px(12.))
                                                    .h(px(12.))
                                                    .rounded(px(3.))
                                                    .bg(bg)
                                                    .border_1()
                                                    .border_color(p.border),
                                            )
                                            .child(label(preset.name.clone(), 11.)),
                                    );
                                }
                                v.child(sw)
                            }),
                    )
                    .child(
                        row()
                            .gap(px(6.))
                            .child(self.action_btn(
                                SharedString::from(format!("lup-{idx}")),
                                "",
                                Some("up"),
                                false,
                                false,
                                idx == 0 || self.saving_layers,
                                move |app, _, _, cx| {
                                    let mut next = app.layers.clone();
                                    next.swap(idx, idx - 1);
                                    app.persist_layers(next, cx);
                                },
                                cx,
                            ))
                            .child(self.action_btn(
                                SharedString::from(format!("ldown-{idx}")),
                                "",
                                Some("down"),
                                false,
                                false,
                                idx + 1 >= count || self.saving_layers,
                                move |app, _, _, cx| {
                                    let mut next = app.layers.clone();
                                    next.swap(idx, idx + 1);
                                    app.persist_layers(next, cx);
                                },
                                cx,
                            ))
                            .child(self.action_btn(
                                SharedString::from(format!("ledit-{idx}")),
                                "编辑",
                                Some("pencil"),
                                false,
                                false,
                                self.saving_layers,
                                move |app, _, win, cx| {
                                    let presets_text = layer_edit
                                        .presets
                                        .iter()
                                        .map(|pr| format!("{}:{}", pr.name, pr.color))
                                        .collect::<Vec<_>>()
                                        .join(", ");
                                    let key = layer_edit.key.clone();
                                    app.modal = Some(Modal::EditLayer {
                                        index: Some(idx),
                                        key: key.clone(),
                                        label: layer_edit.label.clone(),
                                        target: layer_edit.target.clone(),
                                        aliases: layer_edit.aliases.join(", "),
                                        kind: layer_edit.kind.clone(),
                                        required: layer_edit.required,
                                        default_color: layer_edit
                                            .default_color
                                            .clone()
                                            .unwrap_or_else(|| "#a4b6c9".into()),
                                        auto_color_from: layer_edit
                                            .auto_color_from
                                            .clone()
                                            .unwrap_or_default(),
                                        presets_text,
                                        error: None,
                                    });
                                    app.focus_field(ActiveField::LayerKey, key, win);
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.action_btn(
                                SharedString::from(format!("ldel-{idx}")),
                                "删除",
                                None,
                                false,
                                true,
                                count <= 1 || self.saving_layers,
                                move |app, _, _, cx| {
                                    let mut next = app.layers.clone();
                                    next.remove(idx);
                                    app.persist_layers(next, cx);
                                },
                                cx,
                            )),
                    ),
            );
        }
        list
    }

    fn render_pager(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.connected || self.tab == ViewTab::Layers || self.total <= self.limit {
            return None;
        }
        let p = self.palette();
        let page = 1 + self.offset / self.limit;
        let pages = self.total.div_ceil(self.limit).max(1);
        Some(
            row()
                .pt(px(12.))
                .justify_center()
                .gap(px(12.))
                .child(self.action_btn(
                    "pager-prev",
                    "上一页",
                    None,
                    false,
                    false,
                    self.offset == 0,
                    |app, _, _, cx| {
                        app.offset = app.offset.saturating_sub(app.limit);
                        app.refresh_current_tab(cx);
                    },
                    cx,
                ))
                .child(label(format!("{page} / {pages}"), 13.).text_color(p.muted))
                .child(self.action_btn(
                    "pager-next",
                    "下一页",
                    None,
                    false,
                    false,
                    self.offset + self.limit >= self.total,
                    |app, _, _, cx| {
                        app.offset += app.limit;
                        app.refresh_current_tab(cx);
                    },
                    cx,
                )),
        )
    }

    fn render_modal(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let modal = self.modal.as_ref()?;
        let p = self.palette();
        let mut wide = false;

        let (title, body): (&'static str, Div) = match modal {
            Modal::Connect {
                url,
                token,
                error,
                busy,
            } => {
                let url_c = url.clone();
                let tok_c = token.clone();
                (
                    "连接 Windows 样机服务端",
                    col()
                        .gap(px(10.))
                        .child(label("服务端地址（本机或局域网 LAN API URL）", 13.).text_color(p.muted))
                        .child(self.text_field(
                            "f-connect-url",
                            ActiveField::ConnectUrl,
                            url,
                            "http://127.0.0.1:8765",
                            false,
                            cx,
                        ))
                        .child(label("访问令牌（PHOTOSHOP_API_TOKEN）", 13.).text_color(p.muted))
                        .child(self.text_field(
                            "f-connect-token",
                            ActiveField::ConnectToken,
                            token,
                            "输入 .env 中的访问令牌",
                            true,
                            cx,
                        ))
                        .when_some(error.as_ref(), |v, e| {
                            v.child(label(e.clone(), 13.).text_color(p.danger))
                        })
                        .child(
                            row()
                                .justify_end()
                                .gap(px(8.))
                                .pt(px(6.))
                                .child(self.action_btn(
                                    "do-connect",
                                    if *busy { "连接中…" } else { "连接" },
                                    Some("link"),
                                    true,
                                    false,
                                    *busy,
                                    move |app, _, _, cx| {
                                        app.connect_server(url_c.clone(), tok_c.clone(), cx);
                                    },
                                    cx,
                                )),
                        ),
                )
            }
            Modal::ProductDraft {
                name,
                detail,
                error,
                busy,
                ..
            } => {
                wide = true;
                let skus = detail.as_ref().map(|d| d.skus.as_slice()).unwrap_or(&[]);
                let mut sku_box = col().gap(px(6.));
                if skus.is_empty() {
                    sku_box = sku_box.child(
                        label("还没有添加产品图，点击「添加产品图」开始。", 13.).text_color(p.muted),
                    );
                } else {
                    for sku in skus {
                        sku_box = sku_box.child(
                            row()
                                .p(px(8.))
                                .rounded(px(6.))
                                .bg(p.sub)
                                .justify_between()
                                .child(
                                    col()
                                        .child(strong(sku.name.clone(), 13.))
                                        .child(label(sku.template.clone(), 12.).text_color(p.muted)),
                                )
                                .child(self.status_badge(&sku.status)),
                        );
                    }
                }
                (
                    if detail.is_some() {
                        "继续配置产品"
                    } else {
                        "新增产品"
                    },
                    col()
                        .gap(px(10.))
                        .child(label("产品名称", 13.).text_color(p.muted))
                        .child(self.text_field(
                            "f-product-name",
                            ActiveField::ProductName,
                            name,
                            "例如：春日碎花四件套",
                            false,
                            cx,
                        ))
                        .child(
                            row()
                                .justify_between()
                                .child(strong(format!("已添加 SKU（{}）", skus.len()), 14.))
                                .child(self.action_btn(
                                    "draft-add-sku",
                                    "添加产品图",
                                    Some("plus"),
                                    false,
                                    false,
                                    *busy,
                                    |app, _, win, cx| app.begin_add_sku(win, cx),
                                    cx,
                                )),
                        )
                        .child(sku_box)
                        .when_some(error.as_ref(), |v, e| {
                            v.child(label(e.clone(), 13.).text_color(p.danger))
                        })
                        .child(
                            row()
                                .justify_end()
                                .gap(px(8.))
                                .pt(px(6.))
                                .child(self.action_btn(
                                    "draft-save",
                                    if *busy { "保存中…" } else { "保存产品" },
                                    Some("check"),
                                    true,
                                    false,
                                    *busy || skus.is_empty(),
                                    |app, _, _, cx| app.save_current_product(cx),
                                    cx,
                                )),
                        ),
                )
            }
            Modal::AddSku {
                sku_name,
                template,
                colors,
                auto_color,
                files,
                previews,
                error,
                busy,
                ..
            } => {
                wide = true;
                // 模板选项（随机 / 顺序 / 具体模板）
                let mut tpl_row = row().gap(px(6.)).flex_wrap();
                let mut choices: Vec<(String, String)> = vec![
                    ("random".into(), "随机样机".into()),
                    ("sequential".into(), "顺序循环".into()),
                ];
                for t in &self.templates {
                    choices.push((t.clone(), t.clone()));
                }
                for (val, text) in choices {
                    let selected = template == &val;
                    let val_c = val.clone();
                    tpl_row = tpl_row.child(
                        div()
                            .id(SharedString::from(format!("tpl-{val}")))
                            .px(px(10.))
                            .py(px(5.))
                            .rounded(px(6.))
                            .text_size(px(12.))
                            .cursor_pointer()
                            .bg(if selected { p.button } else { p.sub })
                            .text_color(if selected { p.on_button } else { p.ink })
                            .on_click(cx.listener(move |app, _, _, cx| {
                                if let Some(Modal::AddSku { template, .. }) = &mut app.modal {
                                    *template = val_c.clone();
                                }
                                cx.notify();
                            }))
                            .child(text),
                    );
                }

                // 动态图层表单
                let mut layer_cards = col().gap(px(10.));
                for layer in &self.layers {
                    let key = layer.key.clone();
                    if layer.kind == "image" {
                        let picked = files.get(&key);
                        let preview = previews.get(&key).cloned();
                        let key_pick = key.clone();
                        let key_clr = key.clone();
                        let fname = picked
                            .and_then(|p| p.file_name())
                            .and_then(|n| n.to_str())
                            .unwrap_or("未选择（留空沿用样机原图）")
                            .to_string();

                        layer_cards = layer_cards.child(
                            row()
                                .p(px(10.))
                                .gap(px(12.))
                                .rounded(px(8.))
                                .bg(p.sub)
                                .child(
                                    div()
                                        .w(px(48.))
                                        .h(px(48.))
                                        .rounded(px(6.))
                                        .bg(p.field)
                                        .border_1()
                                        .border_color(p.border)
                                        .overflow_hidden()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .map(|v| {
                                            if let Some(img_arc) = preview {
                                                v.child(
                                                    img(img_arc)
                                                        .size_full()
                                                        .object_fit(ObjectFit::Cover),
                                                )
                                            } else {
                                                v.child(icon("upload", 18.).text_color(p.muted))
                                            }
                                        }),
                                )
                                .child(
                                    col()
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            row()
                                                .gap(px(6.))
                                                .child(strong(layer.label.clone(), 14.))
                                                .when(layer.required, |v| {
                                                    v.child(label("必填", 11.).text_color(p.danger))
                                                }),
                                        )
                                        .child(label(fname, 12.).text_color(p.muted).truncate()),
                                )
                                .child(self.action_btn(
                                    SharedString::from(format!("pick-{key}")),
                                    "选图",
                                    Some("upload"),
                                    false,
                                    false,
                                    *busy,
                                    move |app, _, _, cx| {
                                        app.pick_image_for_layer(key_pick.clone(), cx);
                                    },
                                    cx,
                                ))
                                .when(picked.is_some(), |v| {
                                    v.child(self.action_btn(
                                        SharedString::from(format!("clr-{key}")),
                                        "清除",
                                        None,
                                        false,
                                        true,
                                        *busy,
                                        move |app, _, _, cx| {
                                            if let Some(Modal::AddSku {
                                                files, previews, ..
                                            }) = &mut app.modal
                                            {
                                                files.remove(&key_clr);
                                                previews.remove(&key_clr);
                                            }
                                            cx.notify();
                                        },
                                        cx,
                                    ))
                                }),
                        );
                    } else {
                        let cur_hex = colors
                            .get(&key)
                            .cloned()
                            .or_else(|| layer.default_color.clone())
                            .unwrap_or_else(|| "#ffffff".into());
                        let swatch_bg = parse_hex_rgb(&cur_hex).unwrap_or(p.field);
                        let is_auto = auto_color.get(&key).copied().unwrap_or(false);
                        let has_auto = layer.auto_color_from.is_some();

                        let mut presets_row = row().gap(px(6.)).flex_wrap();
                        for pr in &layer.presets {
                            let bg = parse_hex_rgb(&pr.color).unwrap_or(p.sub);
                            let active = cur_hex.eq_ignore_ascii_case(&pr.color);
                            let key_pr = key.clone();
                            let col_pr = pr.color.clone();
                            presets_row = presets_row.child(
                                row()
                                    .id(SharedString::from(format!("sw-{key}-{}", pr.color)))
                                    .px(px(7.))
                                    .py(px(3.))
                                    .gap(px(5.))
                                    .rounded(px(5.))
                                    .bg(if active { p.accent_bg } else { p.field })
                                    .border_1()
                                    .border_color(if active { p.accent } else { p.border })
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |app, _, _, cx| {
                                        if let Some(Modal::AddSku {
                                            colors, auto_color, ..
                                        }) = &mut app.modal
                                        {
                                            colors.insert(key_pr.clone(), col_pr.clone());
                                            auto_color.insert(key_pr.clone(), false);
                                        }
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .w(px(13.))
                                            .h(px(13.))
                                            .rounded(px(3.))
                                            .bg(bg)
                                            .border_1()
                                            .border_color(p.border),
                                    )
                                    .child(label(pr.name.clone(), 12.)),
                            );
                        }

                        let key_auto = key.clone();
                        layer_cards = layer_cards.child(
                            col()
                                .p(px(10.))
                                .gap(px(8.))
                                .rounded(px(8.))
                                .bg(p.sub)
                                .child(
                                    row()
                                        .justify_between()
                                        .child(
                                            row()
                                                .gap(px(8.))
                                                .child(
                                                    div()
                                                        .w(px(20.))
                                                        .h(px(20.))
                                                        .rounded(px(4.))
                                                        .bg(swatch_bg)
                                                        .border_1()
                                                        .border_color(p.border),
                                                )
                                                .child(strong(layer.label.clone(), 14.))
                                                .when(has_auto, |v| {
                                                    v.child(
                                                        label(
                                                            if is_auto {
                                                                "自动取色"
                                                            } else {
                                                                "手动色值"
                                                            },
                                                            11.,
                                                        )
                                                        .text_color(p.muted),
                                                    )
                                                }),
                                        )
                                        .child(
                                            row()
                                                .gap(px(6.))
                                                .when(has_auto, |v| {
                                                    v.child(self.action_btn(
                                                        SharedString::from(format!("auto-{key}")),
                                                        if is_auto { "切手动" } else { "自动取色" },
                                                        None,
                                                        false,
                                                        false,
                                                        *busy,
                                                        move |app, _, _, cx| {
                                                            if let Some(Modal::AddSku {
                                                                auto_color, ..
                                                            }) = &mut app.modal
                                                            {
                                                                let cur = auto_color
                                                                    .get(&key_auto)
                                                                    .copied()
                                                                    .unwrap_or(false);
                                                                auto_color
                                                                    .insert(key_auto.clone(), !cur);
                                                            }
                                                            cx.notify();
                                                        },
                                                        cx,
                                                    ))
                                                })
                                                .child(div().w(px(120.)).child(self.text_field(
                                                    SharedString::from(format!("hex-{key}")),
                                                    ActiveField::SkuColor(key.clone()),
                                                    &cur_hex,
                                                    "#rrggbb",
                                                    false,
                                                    cx,
                                                ))),
                                        ),
                                )
                                .when(!layer.presets.is_empty(), |v| v.child(presets_row)),
                        );
                    }
                }

                (
                    "添加产品图（SKU）",
                    col()
                        .gap(px(10.))
                        .child(label("SKU 名称", 13.).text_color(p.muted))
                        .child(self.text_field(
                            "f-sku-name",
                            ActiveField::SkuName,
                            sku_name,
                            "例如：蓝碎花",
                            false,
                            cx,
                        ))
                        .child(label("样机模板", 13.).text_color(p.muted))
                        .child(tpl_row)
                        .child(label("替换图层（按服务端配置生成）", 13.).text_color(p.muted))
                        .child(layer_cards)
                        .when_some(error.as_ref(), |v, e| {
                            v.child(label(e.clone(), 13.).text_color(p.danger))
                        })
                        .child(
                            row()
                                .justify_end()
                                .gap(px(8.))
                                .pt(px(6.))
                                .child(self.action_btn(
                                    "submit-sku",
                                    if *busy { "提交中…" } else { "提交并开始出图" },
                                    Some("check"),
                                    true,
                                    false,
                                    *busy,
                                    |app, _, _, cx| app.submit_current_sku(cx),
                                    cx,
                                )),
                        ),
                )
            }
            Modal::RenameProduct {
                name, error, busy, ..
            } => (
                "修改产品名称",
                col()
                    .gap(px(10.))
                    .child(self.text_field(
                        "f-rename",
                        ActiveField::RenameName,
                        name,
                        "输入新产品名",
                        false,
                        cx,
                    ))
                    .when_some(error.as_ref(), |v, e| {
                        v.child(label(e.clone(), 13.).text_color(p.danger))
                    })
                    .child(
                        row().justify_end().child(self.action_btn(
                            "do-rename",
                            if *busy { "保存中…" } else { "确认修改" },
                            Some("check"),
                            true,
                            false,
                            *busy,
                            |app, _, _, cx| app.confirm_rename_product(cx),
                            cx,
                        )),
                    ),
            ),
            Modal::ConfirmDeleteProduct { name, busy, .. } => (
                "删除产品",
                col()
                    .gap(px(12.))
                    .child(div().text_size(px(14.)).child(format!(
                        "确定删除「{name}」？排队任务将被取消，已生成的输出图会被删除，此操作无法撤销。"
                    )))
                    .child(
                        row().justify_end().gap(px(8.)).child(self.action_btn(
                            "do-del-prod",
                            if *busy { "删除中…" } else { "确认删除" },
                            Some("trash"),
                            false,
                            true,
                            *busy,
                            |app, _, _, cx| app.confirm_delete_product(cx),
                            cx,
                        )),
                    ),
            ),
            Modal::ConfirmClearStorage { error, busy } => (
                "释放工作台空间",
                col()
                    .gap(px(12.))
                    .child(div().text_size(px(14.)).child(
                        "将清理所有上传缓存、生成图片、导出 ZIP、产品与队列记录，并压缩数据库（模板和配置保留）。确定继续？",
                    ))
                    .when_some(error.as_ref(), |v, e| {
                        v.child(label(e.clone(), 13.).text_color(p.danger))
                    })
                    .child(
                        row().justify_end().gap(px(8.)).child(self.action_btn(
                            "do-clear-storage",
                            if *busy { "正在清理…" } else { "确认清理" },
                            Some("trash"),
                            false,
                            true,
                            *busy,
                            |app, _, _, cx| app.confirm_clear_storage(cx),
                            cx,
                        )),
                    ),
            ),
            Modal::EditLayer {
                index,
                key,
                label: l_label,
                target,
                aliases,
                kind,
                required,
                default_color,
                auto_color_from,
                presets_text,
                error,
            } => {
                wide = true;
                let is_color = kind == "color";
                (
                    if index.is_some() {
                        "编辑图层配置"
                    } else {
                        "新增图层配置"
                    },
                    col()
                        .gap(px(8.))
                        .child(
                            row()
                                .gap(px(10.))
                                .child(
                                    col()
                                        .flex_1()
                                        .gap(px(4.))
                                        .child(label("唯一标识 key（英文/下划线）", 12.).text_color(p.muted))
                                        .child(self.text_field(
                                            "fl-key",
                                            ActiveField::LayerKey,
                                            key,
                                            "例如：a_side",
                                            false,
                                            cx,
                                        )),
                                )
                                .child(
                                    col()
                                        .flex_1()
                                        .gap(px(4.))
                                        .child(label("显示名称", 12.).text_color(p.muted))
                                        .child(self.text_field(
                                            "fl-label",
                                            ActiveField::LayerLabel,
                                            l_label,
                                            "例如：A面",
                                            false,
                                            cx,
                                        )),
                                ),
                        )
                        .child(
                            row()
                                .gap(px(10.))
                                .child(
                                    col()
                                        .flex_1()
                                        .gap(px(4.))
                                        .child(label("PSD 目标图层名/路径", 12.).text_color(p.muted))
                                        .child(self.text_field(
                                            "fl-target",
                                            ActiveField::LayerTarget,
                                            target,
                                            "例如：A面 或 贴图区/A面",
                                            false,
                                            cx,
                                        )),
                                )
                                .child(
                                    col()
                                        .flex_1()
                                        .gap(px(4.))
                                        .child(label("备用图层名（逗号分隔，可选）", 12.).text_color(p.muted))
                                        .child(self.text_field(
                                            "fl-aliases",
                                            ActiveField::LayerAliases,
                                            aliases,
                                            "例如：枕头",
                                            false,
                                            cx,
                                        )),
                                ),
                        )
                        .child(
                            row()
                                .gap(px(10.))
                                .child(label("类型：", 13.).text_color(p.muted))
                                .child(self.action_btn(
                                    "fl-kind-img",
                                    "图片图层",
                                    None,
                                    !is_color,
                                    false,
                                    false,
                                    |app, _, _, cx| {
                                        if let Some(Modal::EditLayer { kind, .. }) = &mut app.modal
                                        {
                                            *kind = "image".into();
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .child(self.action_btn(
                                    "fl-kind-col",
                                    "纯色图层",
                                    None,
                                    is_color,
                                    false,
                                    false,
                                    |app, _, _, cx| {
                                        if let Some(Modal::EditLayer { kind, .. }) = &mut app.modal
                                        {
                                            *kind = "color".into();
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .child(self.action_btn(
                                    "fl-req",
                                    if *required { "必填：是" } else { "必填：否" },
                                    None,
                                    false,
                                    false,
                                    false,
                                    |app, _, _, cx| {
                                        if let Some(Modal::EditLayer { required, .. }) =
                                            &mut app.modal
                                        {
                                            *required = !*required;
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                )),
                        )
                        .when(is_color, |v| {
                            v.child(
                                row()
                                    .gap(px(10.))
                                    .child(
                                        col()
                                            .flex_1()
                                            .gap(px(4.))
                                            .child(label("默认色值 (#RRGGBB)", 12.).text_color(p.muted))
                                            .child(self.text_field(
                                                "fl-defcol",
                                                ActiveField::LayerDefaultColor,
                                                default_color,
                                                "#a4b6c9",
                                                false,
                                                cx,
                                            )),
                                    )
                                    .child(
                                        col()
                                            .flex_1()
                                            .gap(px(4.))
                                            .child(label("自动取色源 key（可选）", 12.).text_color(p.muted))
                                            .child(self.text_field(
                                                "fl-auto",
                                                ActiveField::LayerAutoFrom,
                                                auto_color_from,
                                                "例如：a_side",
                                                false,
                                                cx,
                                            )),
                                    ),
                            )
                            .child(label("预设色板（名称:#RRGGBB，逗号分隔）", 12.).text_color(p.muted))
                            .child(self.text_field(
                                "fl-presets",
                                ActiveField::LayerPresets,
                                presets_text,
                                "雾蓝:#a4b6c9, 米白:#e9e2d4",
                                false,
                                cx,
                            ))
                        })
                        .when_some(error.as_ref(), |v, e| {
                            v.child(label(e.clone(), 13.).text_color(p.danger))
                        })
                        .child(
                            row().justify_end().pt(px(6.)).child(self.action_btn(
                                "fl-save",
                                if self.saving_layers {
                                    "保存中…"
                                } else {
                                    "保存到服务端"
                                },
                                Some("check"),
                                true,
                                false,
                                self.saving_layers,
                                |app, _, _, cx| app.save_edited_layer(cx),
                                cx,
                            )),
                        ),
                )
            }
            Modal::ImagePreview {
                job_id,
                title: preview_title,
                slices,
                current_slice,
                image,
                loading,
                error,
            } => {
                wide = true;
                let mut slice_bar = row().gap(px(6.)).flex_wrap();
                for s in slices {
                    let active = current_slice.as_ref() == Some(s);
                    let jid = job_id.clone();
                    let t = preview_title.clone();
                    let sl = slices.clone();
                    let s_c = s.clone();
                    slice_bar = slice_bar.child(self.action_btn(
                        SharedString::from(format!("slice-{s}")),
                        s.clone(),
                        None,
                        active,
                        false,
                        false,
                        move |app, _, _, cx| {
                            app.open_preview(jid.clone(), t.clone(), sl.clone(), Some(s_c.clone()), cx);
                        },
                        cx,
                    ));
                }
                (
                    "图片预览",
                    col()
                        .gap(px(10.))
                        .child(strong(preview_title.clone(), 14.))
                        .when(!slices.is_empty(), |v| v.child(slice_bar))
                        .child(
                            div()
                                .w_full()
                                .h(px(480.))
                                .rounded(px(8.))
                                .bg(p.sub)
                                .flex()
                                .items_center()
                                .justify_center()
                                .overflow_hidden()
                                .map(|v| {
                                    if *loading {
                                        v.child(label("正在加载原图…", 14.).text_color(p.muted))
                                    } else if let Some(err) = error {
                                        v.child(label(err.clone(), 14.).text_color(p.danger))
                                    } else if let Some(img_arc) = image.clone() {
                                        v.child(img(img_arc).size_full().object_fit(ObjectFit::Contain))
                                    } else {
                                        v
                                    }
                                }),
                        ),
                )
            }
        };

        Some(
            div()
                .id("modal-backdrop")
                .absolute()
                .inset_0()
                .bg(rgba(0x00000077))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|app, _, _, cx| {
                        app.modal = None;
                        app.active_field = None;
                        cx.notify();
                    }),
                )
                .child(
                    col()
                        .id("modal-card")
                        .w(px(if wide { 760. } else { 480. }))
                        .max_h(px(760.))
                        .overflow_y_scroll()
                        .p(px(20.))
                        .gap(px(12.))
                        .rounded(px(12.))
                        .bg(p.panel)
                        .border_1()
                        .border_color(p.border)
                        .shadow_lg()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            row()
                                .justify_between()
                                .child(strong(title, 16.))
                                .child(self.action_btn(
                                    "modal-close",
                                    "",
                                    Some("x"),
                                    false,
                                    false,
                                    false,
                                    |app, _, _, cx| {
                                        app.modal = None;
                                        app.active_field = None;
                                        cx.notify();
                                    },
                                    cx,
                                )),
                        )
                        .child(body),
                ),
        )
    }
}

impl Render for StudioApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let main_body = if !self.connected {
            col()
                .id("main-empty")
                .flex_1()
                .items_center()
                .justify_center()
                .gap(px(12.))
                .child(label("尚未连接到 Windows 样机服务端", 15.).text_color(p.muted))
                .child(self.action_btn(
                    "empty-connect",
                    "立即连接",
                    Some("link"),
                    true,
                    false,
                    false,
                    |app, _, win, cx| app.open_connect(win, cx),
                    cx,
                ))
        } else {
            let content = match self.tab {
                ViewTab::Products => self.render_products(cx),
                ViewTab::Exports => self.render_exports(cx),
                ViewTab::Queue => self.render_queue(),
                ViewTab::Logs => self.render_logs(),
                ViewTab::Outputs => self.render_outputs(cx),
                ViewTab::Layers => self.render_layers(cx),
            };
            col()
                .id("main-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p(px(20.))
                .child(content)
                .children(self.render_pager(cx))
        };

        div()
            .id("studio-root")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_row()
            .bg(p.bg)
            .text_color(p.ink)
            .font_family(self.font.clone())
            .text_size(px(14.))
            .on_key_down(cx.listener(Self::on_key_down))
            .child(self.render_sidebar(cx))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.render_header(cx))
                    .when_some(self.notice.as_ref(), |v, (msg, is_err)| {
                        v.child(
                            row()
                                .px(px(20.))
                                .py(px(8.))
                                .justify_between()
                                .bg(if *is_err { p.danger_bg } else { p.success_bg })
                                .text_color(if *is_err { p.danger } else { p.success })
                                .child(label(msg.clone(), 13.))
                                .child(
                                    div()
                                        .id("dismiss-notice")
                                        .cursor_pointer()
                                        .on_click(cx.listener(|app, _, _, cx| {
                                            app.notice = None;
                                            cx.notify();
                                        }))
                                        .child(icon("x", 14.).text_color(if *is_err {
                                            p.danger
                                        } else {
                                            p.success
                                        })),
                                ),
                        )
                    })
                    .child(main_body),
            )
            .children(self.render_modal(cx))
    }
}
