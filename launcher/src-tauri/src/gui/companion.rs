use super::{
    util::{self, Palette, Tone},
    App, Skin, View,
};
use eframe::egui;
use image::{ImageFormat, ImageReader};
use std::{
    io::Cursor,
    path::Path,
    time::{Duration, Instant},
};

pub struct Pet {
    pub scale: f32,
    pub spot: Option<[f32; 2]>,
    mood: &'static str,
    texture: Option<egui::TextureHandle>,
    started: Instant,
    overlay: Option<&'static str>,
    bubble: Option<Instant>,
    idle_at: Instant,
    error: Option<String>,
}

impl Pet {
    pub fn new(scale: f32, spot: Option<[f32; 2]>) -> Self {
        Self {
            scale: if scale.is_finite() {
                scale.clamp(0.5, 2.0)
            } else {
                1.0
            },
            spot: spot.filter(|p| p.iter().all(|v| v.is_finite())),
            mood: "",
            texture: None,
            started: Instant::now(),
            overlay: None,
            bubble: None,
            idle_at: Instant::now(),
            error: None,
        }
    }

    fn sheet(&mut self, ctx: &egui::Context, mood: &'static str) {
        if self.mood == mood {
            return;
        }
        self.mood = mood;
        self.started = Instant::now();
        let bytes: &[u8] = match mood {
            "poke" => include_bytes!("../../resources/companions/pet/poke.webp"),
            "dragging" => include_bytes!("../../resources/companions/pet/dragging.webp"),
            "success" => include_bytes!("../../resources/companions/pet/success.webp"),
            "error" => include_bytes!("../../resources/companions/pet/error.webp"),
            "thinking" => include_bytes!("../../resources/companions/pet/thinking.webp"),
            "idle_yawn" => include_bytes!("../../resources/companions/pet/idle_yawn.webp"),
            "eat_token" => include_bytes!("../../resources/companions/pet/eat_token.webp"),
            _ => include_bytes!("../../resources/companions/pet/idle.webp"),
        };
        // Keep one sheet, not eight ~50 MB GPU allocations.
        match image::load_from_memory(bytes) {
            Ok(image) => {
                let image = image.to_rgba8();
                self.texture = Some(ctx.load_texture(
                    "navigator-pet",
                    egui::ColorImage::from_rgba_unmultiplied(
                        [image.width() as usize, image.height() as usize],
                        image.as_raw(),
                    ),
                    egui::TextureOptions::NEAREST,
                ));
            }
            Err(error) => self.error = Some(format!("无法读取桌宠资源：{error}")),
        }
    }
}

pub fn avatar_image(path: &Path) -> Result<egui::ColorImage, String> {
    let image = avatar_bitmap(path)?;
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [256, 256],
        image.as_raw(),
    ))
}

fn avatar_bitmap(path: &Path) -> Result<image::RgbaImage, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("无法读取图片：{e}"))?;
    if file.metadata().map_err(|e| e.to_string())?.len() > 8 * 1024 * 1024 {
        return Err("图片不能超过 8 MB。".into());
    }
    let mut reader = ImageReader::new(std::io::BufReader::new(file))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().map_err(|e| format!("无法解码图片：{e}"))?;
    let side = image.width().min(image.height());
    if side == 0 {
        return Err("图片尺寸无效。".into());
    }
    Ok(image
        .crop_imm(
            (image.width() - side) / 2,
            (image.height() - side) / 2,
            side,
            side,
        )
        .resize_exact(256, 256, image::imageops::FilterType::Lanczos3)
        .to_rgba8())
}

impl App {
    pub fn set_avatar(&mut self, ctx: &egui::Context, path: &str) {
        let result = (|| {
            let image = avatar_bitmap(Path::new(path))?;
            let mut bytes = Cursor::new(Vec::new());
            image
                .write_to(&mut bytes, ImageFormat::Png)
                .map_err(|e| e.to_string())?;
            let destination = super::prefs_path()
                .and_then(|p| p.parent().map(|p| p.join("avatar.png")))
                .ok_or("无法定位头像目录。")?;
            crate::files::atomic_bytes(&destination, &bytes.into_inner())?;
            self.avatar = Some(ctx.load_texture(
                "custom-avatar",
                egui::ColorImage::from_rgba_unmultiplied([256, 256], image.as_raw()),
                egui::TextureOptions::LINEAR,
            ));
            Ok::<_, String>(())
        })();
        match result {
            Ok(()) => {
                self.avatar_error.clear();
                self.notify("自定义头像已更新。", Tone::Success);
            }
            Err(error) => self.avatar_error = error,
        }
    }

    pub fn clear_avatar(&mut self) {
        if let Some(path) =
            super::prefs_path().and_then(|p| p.parent().map(|p| p.join("avatar.png")))
        {
            match std::fs::remove_file(path) {
                Ok(()) => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => {
                    self.avatar_error = error.to_string();
                    return;
                }
            }
        }
        self.avatar = None;
        self.avatar_error.clear();
        self.notify("已恢复默认头像。", Tone::Info);
    }

    pub fn companion(&mut self, ctx: &egui::Context, pal: &Palette) {
        if self.skin != Skin::Pixel || !matches!(self.view, View::Overview | View::Instances) {
            return;
        }
        let instance = self.selected_instance();
        let status = instance
            .as_ref()
            .map(|v| util::s(v, "status"))
            .unwrap_or("");
        let name = instance.as_ref().map(|v| util::s(v, "name")).unwrap_or("");
        let base = if !self.pending.is_empty() || status == "starting" {
            "thinking"
        } else if status == "running" {
            "success"
        } else if status == "error" {
            "error"
        } else {
            "idle"
        };
        let message = if !self.online() {
            "链路暂时离线。我在这里等引擎回来。".into()
        } else if let Some(task) = self.pending.first() {
            format!("{}进行中，我不打扰它。", task.label)
        } else if instance.is_none() {
            "先创建一座工作舱，我们就能向深海出发。".into()
        } else if status == "running" {
            format!("{name} 正在航行。控制台里是真实的引擎输出。")
        } else if status == "error" {
            "实例报告了异常。看看任务记录，我们一起处理。".into()
        } else {
            format!("{name} 已就位，随时可以出发。")
        };
        if !self.motion_reduced()
            && self.pet.overlay.is_none()
            && self.pet.idle_at.elapsed() > Duration::from_secs(34)
            && base == "idle"
        {
            self.pet.overlay = Some(if ctx.input(|i| i.time as u64) % 2 == 0 {
                "idle_yawn"
            } else {
                "eat_token"
            });
        }
        let mood = self.pet.overlay.unwrap_or(base);
        self.pet.sheet(ctx, mood);
        let frames = match mood {
            "dragging" => 144,
            "error" => 118,
            _ => 241,
        };
        let frame = if self.motion_reduced() {
            0
        } else {
            self.pet.started.elapsed().as_millis() as usize / 42
        };
        if self.pet.overlay.is_some() && frame >= frames {
            self.pet.overlay = None;
            self.pet.idle_at = Instant::now();
        }
        let frame = if matches!(mood, "idle" | "dragging" | "thinking") {
            frame % frames
        } else {
            frame.min(frames - 1)
        };
        let screen = ctx.content_rect();
        let size = egui::vec2(120.0, 100.0) * self.pet.scale;
        let spot = self.pet.spot.unwrap_or([
            screen.right() - size.x - 24.0,
            screen.bottom() - size.y - 24.0,
        ]);
        let pos = egui::pos2(
            spot[0].clamp(6.0, (screen.right() - size.x - 6.0).max(6.0)),
            spot[1].clamp(6.0, (screen.bottom() - size.y - 6.0).max(6.0)),
        );
        let mut moved = false;
        egui::Area::new(egui::Id::unique("navigator-companion"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
                response
                    .clone()
                    .on_hover_text("像素桌宠大飞鱼 · 点击说话，拖动换位置");
                if let Some(texture) = &self.pet.texture {
                    let rows = (frames + 15) / 16;
                    let uv = egui::Rect::from_min_max(
                        egui::pos2(
                            (frame % 16) as f32 / 16.0,
                            (frame / 16) as f32 / rows as f32,
                        ),
                        egui::pos2(
                            (frame % 16 + 1) as f32 / 16.0,
                            (frame / 16 + 1) as f32 / rows as f32,
                        ),
                    );
                    ui.painter()
                        .image(texture.id(), rect, uv, egui::Color32::WHITE);
                }
                if response.dragged() {
                    let next = pos + response.drag_delta();
                    self.pet.spot = Some([next.x, next.y]);
                    self.pet.overlay = Some("dragging");
                    self.pet.bubble = None;
                }
                if response.drag_stopped() {
                    self.pet.overlay = None;
                    moved = true;
                }
                if response.clicked() {
                    self.pet.overlay = Some("poke");
                    self.pet.bubble = Some(Instant::now());
                    self.pet.mood = "";
                }
            });
        if self
            .pet
            .bubble
            .is_some_and(|at| at.elapsed() < Duration::from_millis(6500))
        {
            egui::Area::new(egui::Id::unique("pet-speech"))
                .fixed_pos(egui::pos2(
                    (pos.x - 170.0).max(240.0),
                    (pos.y - 85.0).max(6.0),
                ))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(pal.panel)
                        .stroke(egui::Stroke::new(1.0, pal.accent))
                        .corner_radius(pal.radius(10))
                        .shadow(pal.shadow())
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_width(240.0);
                            util::label(
                                ui,
                                egui::RichText::new("DAFEIYU // PET")
                                    .size(9.0)
                                    .color(pal.accent),
                            );
                            util::label(
                                ui,
                                egui::RichText::new(message).size(11.0).color(pal.text),
                            );
                        });
                });
        }
        if moved {
            self.persist_appearance();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn avatar_is_cropped_to_a_fixed_square_and_bad_images_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("avatar.png");
        image::RgbaImage::from_pixel(80, 40, image::Rgba([10, 20, 30, 255]))
            .save(&path)
            .unwrap();
        assert_eq!(avatar_bitmap(&path).unwrap().dimensions(), (256, 256));
        std::fs::write(&path, b"not an image").unwrap();
        assert!(avatar_bitmap(&path).is_err());
    }
}
