use crate::gui::util::{self, Palette, Tone};
use crate::gui::App;
use eframe::egui;
use serde_json::{json, Value};

pub fn tasks(app: &mut App, ui: &mut egui::Ui, pal: &Palette) {
    let tasks: Vec<Value> = app
        .snap()
        .map(|snapshot| {
            util::arr(&snapshot, "tasks")
                .iter()
                .rev()
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            util::heading(
                ui,
                pal,
                "SYSTEM / ACTIVITY",
                "任务记录.",
                "每次操作的真实结果，都留在这里。",
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            if util::ghost_button(ui, pal, "刷新任务").clicked() {
                app.query("refresh", "snapshot", json!({}));
            }
        });
    });

    if !app.pending.is_empty() {
        util::label(
            ui,
            egui::RichText::new(format!("正在执行 {} 个操作", app.pending.len()))
                .size(11.5)
                .color(pal.yellow),
        );
        for item in &app.pending {
            ui.horizontal(|ui| {
                ui.spinner();
                util::label(
                    ui,
                    egui::RichText::new(&item.label)
                        .size(12.0)
                        .strong()
                        .color(pal.text),
                );
                util::label(
                    ui,
                    egui::RichText::new("等待引擎响应")
                        .size(10.5)
                        .color(pal.muted),
                );
            });
        }
        ui.add_space(6.0);
    }

    ui.horizontal_wrapped(|ui| {
        ui.add(
            util::singleline(&mut app.task_query)
                .hint_text("搜索操作或错误信息…")
                .desired_width(280.0),
        );
        let mut filter = app.task_filter.clone();
        let filter_label = match filter.as_str() {
            "running" => "进行中",
            "completed" => "已完成",
            "failed" => "失败",
            "cancelled" => "已取消",
            _ => "全部状态",
        };
        util::combo(
            ui,
            egui::ComboBox::from_id_salt("task-filter")
                .selected_text(egui::RichText::new(filter_label).size(12.0)),
            |ui| {
                for (key, label) in [
                    ("all", "全部状态"),
                    ("running", "进行中"),
                    ("completed", "已完成"),
                    ("failed", "失败"),
                    ("cancelled", "已取消"),
                ] {
                    ui.selectable_value(&mut filter, key.to_string(), label);
                }
            },
        );
        app.task_filter = filter;
        let filtered: Vec<&Value> = tasks
            .iter()
            .filter(|task| {
                (app.task_filter == "all" || util::s(task, "status") == app.task_filter)
                    && format!("{} {}", util::s(task, "label"), util::s(task, "message"))
                        .to_lowercase()
                        .contains(&app.task_query.to_lowercase())
            })
            .collect();
        util::label(
            ui,
            egui::RichText::new(format!("{} 条记录", filtered.len()))
                .size(10.5)
                .color(pal.muted),
        );
    });
    ui.add_space(6.0);

    let filtered: Vec<Value> = tasks
        .iter()
        .filter(|task| {
            (app.task_filter == "all" || util::s(task, "status") == app.task_filter)
                && format!("{} {}", util::s(task, "label"), util::s(task, "message"))
                    .to_lowercase()
                    .contains(&app.task_query.to_lowercase())
        })
        .cloned()
        .collect();
    if filtered.is_empty() {
        util::empty(
            ui,
            pal,
            if app.online() {
                if app.task_query.is_empty() && app.task_filter == "all" {
                    "一切就绪，还没有操作"
                } else {
                    "没有匹配的任务"
                }
            } else {
                "连接引擎后查看任务"
            },
            "安装、启动、备份与恢复等操作由 Rust 记录，不生成演示进度。",
        );
        if (!app.task_query.is_empty() || app.task_filter != "all")
            && ui.button("清空筛选").clicked()
        {
            app.task_query.clear();
            app.task_filter = "all".into();
        }
    } else {
        for task in &filtered {
            util::task_row(ui, pal, task, app);
            ui.add_space(4.0);
        }
    }
}

pub fn settings(app: &mut App, ui: &mut egui::Ui, pal: &Palette) {
    let snapshot = app.snap();
    let root = snapshot
        .as_ref()
        .map(|value| util::s(value, "root").to_string())
        .unwrap_or_default();
    let platform = snapshot
        .as_ref()
        .map(|value| util::s(value, "platform").to_string())
        .unwrap_or_default();
    let client_configured = snapshot
        .as_ref()
        .and_then(|value| value.get("settings"))
        .map(|settings| !util::s(settings, "githubClientId").is_empty())
        .unwrap_or(false);

    util::heading(
        ui,
        pal,
        "SYSTEM / PREFERENCES",
        "偏好设置.",
        "舒服的界面，清楚的边界。",
    );
    ui.horizontal(|ui| {
        util::badge(
            ui,
            pal,
            if app.online() {
                "由引擎保存"
            } else {
                "外观暂存于本机"
            },
            if app.online() {
                Tone::Accent
            } else {
                Tone::Yellow
            },
        );
        if app.online() {
            util::label(
                ui,
                egui::RichText::new("偏好通过本地 Rust 引擎持久化。")
                    .size(10.5)
                    .color(pal.muted),
            );
        }
    });
    ui.add_space(8.0);

    util::section(ui, pal, "外观", None);
    util::panel(ui, pal, |ui| {
        ui.set_width(ui.available_width());
        util::label(
            ui,
            egui::RichText::new("界面皮肤")
                .size(12.5)
                .strong()
                .color(pal.text),
        );
        util::label(ui,
            egui::RichText::new(
                "像素深海是本机默认外观，也可以随时回到简洁工作台；选择只影响界面，不改变引擎行为。",
            )
            .size(10.5)
            .color(pal.muted),
        );
        ui.add_space(6.0);
        let current = app.skin;
        let mut pick = None;
        let width = if ui.available_width() >= 470.0 {
            ((ui.available_width() - 18.0) / 2.0).clamp(190.0, 260.0)
        } else {
            ui.available_width().clamp(190.0, 320.0)
        };
        if ui.available_width() >= 470.0 {
            ui.horizontal_top(|ui| {
                for (skin, label, desc) in SKINS {
                    if skin_card(ui, pal, skin, label, desc, current == skin, width).clicked() {
                        pick = Some(skin);
                    }
                    ui.add_space(6.0);
                }
            });
        } else {
            ui.vertical(|ui| {
                for (skin, label, desc) in SKINS {
                    if skin_card(ui, pal, skin, label, desc, current == skin, width).clicked() {
                        pick = Some(skin);
                    }
                    ui.add_space(6.0);
                }
            });
        }
        if let Some(skin) = pick {
            if app.skin.select(ui.ctx(), skin) {
                app.persist_appearance();
            }
        }
        ui.separator();
        util::label(
            ui,
            egui::RichText::new("主题")
                .size(12.5)
                .strong()
                .color(pal.text),
        );
        util::label(
            ui,
            egui::RichText::new("选择适合当前环境的明暗模式，或随系统自动切换。")
                .size(10.5)
                .color(pal.muted),
        );
        ui.horizontal(|ui| {
            for (theme, label) in [("light", "浅色"), ("dark", "深色"), ("system", "跟随系统")]
            {
                if ui.selectable_label(app.theme == theme, label).clicked() {
                    app.theme = theme.into();
                    app.dark = theme == "dark"
                        || theme == "system"
                            && ui.ctx().system_theme().unwrap_or(egui::Theme::Dark)
                                == egui::Theme::Dark;
                    app.run("save_settings", json!({"theme":theme}), "保存主题");
                }
            }
        });
        ui.separator();
        util::label(ui, egui::RichText::new("桌宠大小").strong().size(12.5));
        ui.horizontal(|ui| {
            let before = app.pet.scale;
            let response = ui.add(
                egui::Slider::new(&mut app.pet.scale, 0.5..=2.0)
                    .step_by(0.1)
                    .show_value(false)
                    .trailing_fill(true),
            );
            util::label(
                ui,
                egui::RichText::new(format!("{:.1}×", app.pet.scale))
                    .size(11.5)
                    .color(pal.text)
                    .monospace(),
            );
            if response.changed() && (before - app.pet.scale).abs() > f32::EPSILON {
                app.persist_appearance();
            }
            if ui.button("恢复默认位置").clicked() {
                app.pet.spot = None;
                app.persist_appearance();
            }
        });
        util::label(
            ui,
            egui::RichText::new("像素皮肤的总览和实例页显示原版桌宠：点击说话，拖动换位置。")
                .size(10.0)
                .color(pal.muted),
        );
        ui.separator();
        ui.horizontal(|ui| {
            util::label(ui, egui::RichText::new("减少动态效果").size(12.0));
            let mut reduced = app.reduced_motion;
            if util::switch(ui, pal, &mut reduced).changed() {
                app.reduced_motion = reduced;
                app.run(
                    "save_settings",
                    json!({ "reducedMotion": reduced }),
                    "保存动态偏好",
                );
            }
        });
        util::label(
            ui,
            egui::RichText::new("降低界面位移和过渡，系统减少动态偏好也会被尊重。")
                .size(10.0)
                .color(pal.muted),
        );
    });

    ui.add_space(10.0);
    util::section(ui, pal, "引擎信息", None);
    util::panel(ui, pal, |ui| {
        ui.set_width(ui.available_width());
        if !app.online() {
            ui.horizontal(|ui| {
                util::badge(ui, pal, "引擎未连接", Tone::Coral);
                if !app.engine_error().is_empty() {
                    util::label(
                        ui,
                        egui::RichText::new(app.engine_error())
                            .size(10.0)
                            .color(pal.coral),
                    );
                }
            });
            ui.add_space(4.0);
        }
        util::label(
            ui,
            egui::RichText::new("应用数据目录")
                .size(12.0)
                .strong()
                .color(pal.text),
        );
        util::label(
            ui,
            egui::RichText::new(if root.is_empty() {
                "连接引擎后显示真实路径"
            } else {
                &root
            })
            .size(10.5)
            .color(pal.muted)
            .monospace(),
        );
        ui.horizontal(|ui| {
            if util::ghost_button(ui, pal, "打开目录").clicked() && !root.is_empty() {
                app.run("open_path", json!({ "path": root }), "");
            }
            if util::ghost_button(ui, pal, "复制路径").clicked() && !root.is_empty() {
                ui.ctx().copy_text(root.clone());
                app.notify("数据目录已复制。", Tone::Success);
            }
        });
        ui.separator();
        util::label(
            ui,
            egui::RichText::new(format!(
                "运行平台：{}",
                if platform.is_empty() {
                    "尚未连接"
                } else {
                    &platform
                }
            ))
            .size(11.0)
            .color(pal.muted),
        );
    });

    ui.add_space(10.0);
    util::section(ui, pal, "GitHub 账号", None);
    util::panel(ui, pal, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            util::label(
                ui,
                egui::RichText::new("GitHub 登录")
                    .size(12.5)
                    .strong()
                    .color(pal.text),
            );
            util::badge(ui, pal, "开发中", Tone::Yellow);
        });
        util::label(ui,
            egui::RichText::new("设备流、令牌登录与 Star 已完成开发并在真机验证，当前版本按发布计划暂不开放；开放后可在插件市场点赞、直接 Star 项目并解锁社交成就。")
                .size(10.5)
                .color(pal.muted),
        );
        util::label(
            ui,
            egui::RichText::new(if client_configured {
                "OAuth Client ID 已配置"
            } else {
                "OAuth Client ID 未配置"
            })
            .size(10.5)
            .color(if client_configured {
                pal.green
            } else {
                pal.yellow
            }),
        );
    });

    ui.add_space(10.0);
    util::section(ui, pal, "应用与更新", None);
    util::panel(ui, pal, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            util::label(
                ui,
                egui::RichText::new("EAC 启动器 · 原生构建 v0.1.0")
                    .size(12.0)
                    .strong()
                    .color(pal.text),
            );
            if ui
                .add_enabled(
                    app.online() && !app.update_checking,
                    egui::Button::new(if app.update_checking {
                        "检查中…"
                    } else {
                        "检查更新"
                    }),
                )
                .clicked()
            {
                app.check_update();
            }
            if let Some((release, _)) = &app.update_found {
                ui.colored_label(pal.accent, format!("{} 可更新", util::s(release, "tag")));
            } else if app.update_checked && app.update_error.is_empty() {
                util::label(ui, "未发现更新的启动器安装包");
            }
        });
        if !app.update_error.is_empty() {
            ui.colored_label(pal.coral, &app.update_error);
        }
        util::label(ui,
            egui::RichText::new("从 GitHub Releases 查找明确标注为 Launcher 的稳定版安装器；实例与内核数据不受影响。")
                .size(10.5)
                .color(pal.muted),
        );
        ui.separator();
        ui.horizontal(|ui| {
            util::label(ui, "重新加载界面数据");
            if ui.button("重新加载 · F5 / Ctrl+R").clicked() {
                app.reload_ui();
            }
        });
        util::label(
            ui,
            egui::RichText::new("重新读取目录、快照与用量，不重启引擎或运行中的实例。")
                .size(10.0)
                .color(pal.muted),
        );
    });

    ui.add_space(10.0);
    util::section(ui, pal, "关于 EAC", None);
    ui.horizontal(|ui| {
        if let Some(tex) = &app.icon_tex {
            util::logo(ui, tex, 34.0);
        }
        ui.vertical(|ui| {
            util::label(
                ui,
                egui::RichText::new("EAC 启动器")
                    .size(13.0)
                    .strong()
                    .color(pal.text),
            );
            util::label(
                ui,
                egui::RichText::new("DeepSeek Harness · 独立工作区与插件管理")
                    .size(10.5)
                    .color(pal.muted),
            );
        });
    });
}

const SKINS: [(crate::gui::Skin, &str, &str); 2] = [
    (
        crate::gui::Skin::Pixel,
        "像素深海",
        "深海蓝底、方角控件与像素装饰",
    ),
    (
        crate::gui::Skin::Standard,
        "简洁工作台",
        "圆角卡片、轻边框，跟随明暗主题",
    ),
];

/// Skin cards contain a compact workspace preview, not just a color swatch.
fn skin_card(
    ui: &mut egui::Ui,
    pal: &Palette,
    skin: crate::gui::Skin,
    label: &str,
    desc: &str,
    selected: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 150.0), egui::Sense::click());
    let painter = ui.painter();
    let corner = pal.radius(8);
    painter.rect_filled(rect, corner, pal.card);
    painter.rect_stroke(
        rect,
        corner,
        egui::Stroke::new(
            if selected { 2.0 } else { 1.0 },
            if selected { pal.accent } else { pal.line },
        ),
        egui::StrokeKind::Inside,
    );

    // Pixel preview keeps its deep-sea palette; standard follows the current theme.
    let pixel = skin == crate::gui::Skin::Pixel;
    let (bg, chrome, sidebar, surface, card, line, accent, active) = if pixel {
        (
            egui::Color32::from_rgb(3, 9, 20),
            egui::Color32::from_rgb(7, 21, 41),
            egui::Color32::from_rgb(5, 13, 26),
            egui::Color32::from_rgb(10, 32, 57),
            egui::Color32::from_rgb(18, 62, 108),
            egui::Color32::from_rgb(45, 112, 170),
            egui::Color32::from_rgb(89, 164, 255),
            egui::Color32::from_rgb(18, 54, 95),
        )
    } else if pal.dark {
        (
            egui::Color32::from_rgb(16, 24, 35),
            egui::Color32::from_rgb(21, 30, 43),
            egui::Color32::from_rgb(12, 20, 32),
            egui::Color32::from_rgb(21, 30, 43),
            egui::Color32::from_rgb(31, 44, 61),
            egui::Color32::from_rgb(55, 72, 94),
            egui::Color32::from_rgb(86, 143, 255),
            egui::Color32::from_rgb(32, 49, 74),
        )
    } else {
        (
            egui::Color32::from_rgb(244, 247, 251),
            egui::Color32::WHITE,
            egui::Color32::from_rgb(20, 32, 47),
            egui::Color32::WHITE,
            egui::Color32::WHITE,
            egui::Color32::from_rgb(216, 228, 239),
            egui::Color32::from_rgb(37, 99, 235),
            egui::Color32::from_rgb(234, 242, 255),
        )
    };
    let inner_radius = egui::CornerRadius::same(if pixel { 0 } else { 5 });
    let preview = egui::Rect::from_min_max(
        rect.min + egui::vec2(1.0, 1.0),
        egui::pos2(rect.max.x - 1.0, rect.min.y + 100.0),
    );
    painter.rect_filled(preview, egui::CornerRadius::ZERO, bg);
    let titlebar =
        egui::Rect::from_min_max(preview.min, egui::pos2(preview.max.x, preview.min.y + 9.0));
    painter.rect_filled(titlebar, egui::CornerRadius::ZERO, chrome);
    for index in 0..3 {
        let dot = egui::Rect::from_min_size(
            titlebar.min + egui::vec2(5.0 + index as f32 * 5.0, 3.0),
            egui::vec2(2.5, 2.5),
        );
        painter.rect_filled(
            dot,
            egui::CornerRadius::same(if pixel { 0 } else { 2 }),
            accent,
        );
    }

    let pad = 7.0;
    let side_rect = egui::Rect::from_min_max(
        preview.min + egui::vec2(pad, 13.0),
        egui::pos2(preview.min.x + pad + 31.0, preview.max.y - pad),
    );
    painter.rect_filled(side_rect, inner_radius, sidebar);
    painter.rect_filled(
        egui::Rect::from_min_size(side_rect.min + egui::vec2(4.0, 6.0), egui::vec2(7.0, 3.0)),
        egui::CornerRadius::same(if pixel { 0 } else { 2 }),
        accent,
    );
    for index in 0..3 {
        let nav = egui::Rect::from_min_size(
            egui::pos2(
                side_rect.min.x + 3.0,
                side_rect.min.y + 15.0 + index as f32 * 9.0,
            ),
            egui::vec2(side_rect.width() - 6.0, 5.0),
        );
        painter.rect_filled(nav, inner_radius, if index == 0 { active } else { sidebar });
    }
    let content = egui::Rect::from_min_max(
        egui::pos2(side_rect.max.x + 6.0, preview.min.y + 13.0),
        preview.max - egui::vec2(pad, pad),
    );
    painter.rect_filled(content, inner_radius, surface);
    painter.rect_stroke(
        content,
        inner_radius,
        egui::Stroke::new(1.0, line),
        egui::StrokeKind::Inside,
    );
    let block = egui::CornerRadius::same(if pixel { 0 } else { 2 });
    let heading = egui::Rect::from_min_size(
        content.min + egui::vec2(6.0, 5.0),
        egui::vec2((content.width() * 0.31).max(18.0), 4.0),
    );
    painter.rect_filled(heading, block, accent);

    let hero = egui::Rect::from_min_max(
        egui::pos2(content.min.x + 5.0, content.min.y + 13.0),
        egui::pos2(content.max.x - 5.0, content.min.y + 39.0),
    );
    painter.rect_filled(hero, inner_radius, card);
    painter.rect_stroke(
        hero,
        inner_radius,
        egui::Stroke::new(if pixel { 1.5 } else { 1.0 }, line),
        egui::StrokeKind::Inside,
    );
    painter.rect_filled(
        egui::Rect::from_min_size(
            hero.min + egui::vec2(5.0, 6.0),
            egui::vec2(hero.width() * 0.32, 3.0),
        ),
        block,
        accent,
    );
    painter.rect_filled(
        egui::Rect::from_min_size(
            hero.min + egui::vec2(5.0, 13.0),
            egui::vec2(hero.width() * 0.23, 2.5),
        ),
        block,
        line,
    );
    let whale_scale = (hero.height() / 124.0).min(hero.width() / 280.0);
    let whale_size = egui::vec2(280.0, 124.0) * whale_scale;
    util::paint_whale(
        painter,
        egui::pos2(
            hero.right() - whale_size.x - 3.0,
            hero.center().y - whale_size.y * 0.5,
        ),
        whale_scale,
    );

    let metrics_y = hero.bottom() + 4.0;
    for index in 0..2 {
        let metric = egui::Rect::from_min_max(
            egui::pos2(
                content.min.x + 5.0 + index as f32 * content.width() * 0.49,
                metrics_y,
            ),
            egui::pos2(
                content.min.x + content.width() * (0.47 + index as f32 * 0.49),
                metrics_y + 11.0,
            ),
        );
        painter.rect_filled(metric, inner_radius, card);
        painter.rect_stroke(
            metric,
            inner_radius,
            egui::Stroke::new(1.0, line),
            egui::StrokeKind::Inside,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(
                metric.min + egui::vec2(4.0, 3.0),
                egui::vec2(metric.width() * 0.4, 2.0),
            ),
            block,
            if index == 0 { accent } else { line },
        );
    }
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(content.min.x + 5.0, metrics_y + 15.0),
            egui::pos2(content.min.x + 34.0, metrics_y + 21.0),
        ),
        block,
        accent,
    );

    let text_left = rect.left() + 10.0;
    painter.text(
        egui::pos2(text_left, preview.max.y + 15.0),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        pal.text,
    );
    if selected {
        let check = egui::pos2(rect.right() - 16.0, preview.max.y + 15.0);
        painter.line_segment(
            [check + egui::vec2(-4.0, 0.0), check + egui::vec2(-1.0, 3.0)],
            egui::Stroke::new(2.0, pal.accent),
        );
        painter.line_segment(
            [check + egui::vec2(-1.0, 3.0), check + egui::vec2(5.0, -4.0)],
            egui::Stroke::new(2.0, pal.accent),
        );
    }
    painter.text(
        egui::pos2(text_left, preview.max.y + 34.0),
        egui::Align2::LEFT_CENTER,
        desc,
        egui::FontId::proportional(10.0),
        pal.muted,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
