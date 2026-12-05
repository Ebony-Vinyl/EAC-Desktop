mod bridge;
mod community;
mod companion;
mod dialogs;
mod mojobox;
mod native_files;
mod pricing;
mod util;
mod views;

use bridge::Bridge;
use eframe::egui;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{Duration, Instant};
use util::{Icon, Palette, Tone};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Overview,
    Instances,
    Market,
    Kernels,
    Packs,
    Releases,
    Tasks,
    Profile,
    Achievements,
    Settings,
}

impl View {
    pub const ALL: [View; 10] = [
        View::Overview,
        View::Instances,
        View::Kernels,
        View::Market,
        View::Packs,
        View::Releases,
        View::Profile,
        View::Achievements,
        View::Tasks,
        View::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            View::Overview => "总览",
            View::Instances => "实例管理",
            View::Market => "插件市场",
            View::Kernels => "内核仓库",
            View::Packs => "整合包",
            View::Releases => "发行版本",
            View::Tasks => "任务记录",
            View::Profile => "个人中心",
            View::Achievements => "成就",
            View::Settings => "偏好设置",
        }
    }

    pub fn icon(self) -> util::Icon {
        match self {
            View::Overview => util::Icon::Overview,
            View::Instances => util::Icon::Instances,
            View::Kernels => util::Icon::Kernels,
            View::Market => util::Icon::Market,
            View::Packs => util::Icon::Packs,
            View::Releases => util::Icon::Releases,
            View::Profile => util::Icon::Profile,
            View::Achievements => util::Icon::Achievements,
            View::Tasks => util::Icon::Tasks,
            View::Settings => util::Icon::Settings,
        }
    }

    pub fn group(self) -> &'static str {
        match self {
            View::Overview | View::Instances | View::Kernels => "工作空间",
            View::Market | View::Packs | View::Releases => "发现更多",
            _ => "系统",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    Pixel,
    Standard,
}

impl Skin {
    fn select(&mut self, ctx: &egui::Context, target: Self) -> bool {
        if *self == target {
            return false;
        }
        let id = egui::Id::unique("skin-choice");
        let frame = ctx.cumulative_frame_nr();
        // egui 同一帧可能重跑布局，点击只能切换一次。
        let accepted = ctx.data_mut(|data| {
            if data.get_temp::<u64>(id) == Some(frame) {
                return false;
            }
            data.insert_temp(id, frame);
            true
        });
        if accepted {
            *self = target;
        }
        accepted
    }
}

pub struct Notice {
    message: String,
    tone: Tone,
    at: Instant,
}

pub struct Pending {
    pub tag: String,
    pub action: String,
    pub label: String,
    pub instance_id: Option<String>,
    reference: Option<String>,
}

/// 顺序安装任务：整合包与空投都是“先建实例，再逐个安装引用”。
/// 后台线程本来就是串行队列，这里只需要在每次完成后派发下一条。
pub struct InstallJob {
    pub title: String,
    pub refs: Vec<(String, Option<String>)>,
    pub index: usize,
    pub instance_id: Option<String>,
    pub create: Option<Value>,
    pub ok: usize,
    pub fail: usize,
    pub done: bool,
    pub errors: Vec<(usize, String)>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct GuiPrefs {
    skin: Option<String>,
    dark: Option<bool>,
    pet_scale: Option<f32>,
    pet_spot: Option<[f32; 2]>,
    prices: Option<BTreeMap<String, pricing::Price>>,
}

fn prefs_path() -> Option<std::path::PathBuf> {
    std::env::var_os("EAC_LAUNCHER_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| dirs::data_local_dir().map(|dir| dir.join("EACLauncher")))
        .map(|root| root.join("gui-appearance.json"))
}

fn load_prefs() -> GuiPrefs {
    let Some(path) = prefs_path() else {
        return GuiPrefs::default();
    };
    crate::files::read_json(&path).unwrap_or_default()
}

impl App {
    fn save_prefs(&self) -> Result<(), String> {
        let path = prefs_path().ok_or("无法定位外观设置目录。")?;
        let prefs = GuiPrefs {
            skin: Some(
                if self.skin == Skin::Pixel {
                    "pixel"
                } else {
                    "standard"
                }
                .into(),
            ),
            dark: Some(self.dark),
            pet_scale: Some(self.pet.scale),
            pet_spot: self.pet.spot,
            prices: Some(self.prices.clone()),
        };
        crate::files::atomic_json(&path, &prefs)
    }

    pub fn persist_appearance(&mut self) -> bool {
        match self.save_prefs() {
            Ok(()) => true,
            Err(error) => {
                self.notify(error, Tone::Error);
                false
            }
        }
    }
}

pub struct App {
    bridge: Option<Bridge>,
    fatal: Option<String>,
    icon_tex: Option<egui::TextureHandle>,
    pub view: View,
    pub selected_id: String,
    pub dialog: Option<dialogs::Dialog>,
    notices: Vec<Notice>,
    pub pending: Vec<Pending>,
    pub dark: bool,
    pub skin: Skin,
    pub reduced_motion: bool,
    system_reduced_motion: bool,
    pub theme: String,
    // 引擎侧目录数据（非 snapshot 的按需查询）
    pub catalog: Option<Value>,
    pub social: Option<Value>,
    pub starred: Vec<String>,
    pub achievements: Option<Value>,
    pub kernel_versions: Option<Value>,
    pub kernel_versions_loading: bool,
    pub kernel_versions_error: String,
    pub releases: Vec<Value>,
    pub release_source: String,
    pub release_loading: bool,
    pub release_error: String,
    pub release_platform: String,
    pub release_prerelease: bool,
    pub release_downloaded: Vec<(String, String)>,
    download_urls: BTreeMap<String, String>,
    pub backups: Vec<Value>,
    pub backups_for: String,
    pub backups_error: String,
    pub logs: String,
    pub logs_for: String,
    pub logs_error: String,
    pub logs_loading: bool,
    pub logs_at: Option<Instant>,
    pub logs_follow: bool,
    pub logs_wrap: bool,
    pub usage: Option<Value>,
    pub usage_loading: bool,
    pub usage_error: String,
    pub probe: Option<Value>,
    pub probe_loading: bool,
    pub probe_error: String,
    pub probe_kernel: String,
    pub probe_refs: String,
    pub market_stats: Option<Value>,
    pub discovered: Option<Value>,
    // 各页面的临时筛选状态
    pub instance_tab: String,
    pub instance_query: String,
    pub market_query: String,
    pub market_category: String,
    pub market_source: String,
    pub market_availability: String,
    pub market_visible: usize,
    pub kernel_query: String,
    pub kernel_visible: usize,
    pub task_filter: String,
    pub task_query: String,
    pub ach_category: String,
    pub ach_status: String,
    seq: u64,
    appearance_loaded: bool,
    theme_anim: f32,
    pub job: Option<InstallJob>,
    pet: companion::Pet,
    prices: BTreeMap<String, pricing::Price>,
    avatar: Option<egui::TextureHandle>,
    pub avatar_path: String,
    pub avatar_error: String,
    pub mojobox_packs: Option<Vec<Value>>,
    pub mojobox_loading: bool,
    pub mojobox_error: String,
    mojobox_client: mojobox::Client,
    pub update_checking: bool,
    pub update_checked: bool,
    pub update_error: String,
    pub update_found: Option<(Value, Value)>,
    update_close_at: Option<Instant>,
    seen_achievements: Option<BTreeSet<String>>,
    focus_search: bool,
    last_view: View,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let prefs = load_prefs();
        let (bridge, fatal) = match Bridge::start() {
            Ok(bridge) => (Some(bridge), None),
            Err(error) => (None, Some(error)),
        };
        if let Some(bridge) = &bridge {
            // 首次取目录、社交、成就：与 React 版启动时一致。
            bridge.call("catalog", "catalog", "", json!({}));
            bridge.call("social", "github_status", "", json!({}));
            bridge.call("starred", "github_starred", "", json!({}));
            bridge.call("achievements", "achievements", "", json!({}));
            bridge.call("market_stats", "market_stats", "", json!({}));
        }
        let icon_tex = {
            let decoded = image::load_from_memory(include_bytes!("../../resources/icon.png"))
                .expect("embedded app icon must decode")
                .to_rgba8();
            let (width, height) = decoded.dimensions();
            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                [width as usize, height as usize],
                &decoded.into_raw(),
            );
            Some(cc.egui_ctx.load_texture(
                "eac-app-icon",
                color_image,
                egui::TextureOptions::NEAREST,
            ))
        };
        let avatar = prefs_path()
            .and_then(|p| p.parent().map(|p| p.join("avatar.png")))
            .filter(|path| path.exists())
            .and_then(|path| companion::avatar_image(&path).ok())
            .map(|image| {
                cc.egui_ctx
                    .load_texture("custom-avatar", image, egui::TextureOptions::LINEAR)
            });
        let pet = companion::Pet::new(prefs.pet_scale.unwrap_or(1.0), prefs.pet_spot);
        let mut app = Self {
            bridge,
            fatal,
            icon_tex,
            view: View::Overview,
            selected_id: String::new(),
            dialog: None,
            notices: Vec::new(),
            pending: Vec::new(),
            dark: prefs.dark.unwrap_or(true),
            skin: if prefs.skin.as_deref() == Some("standard") {
                Skin::Standard
            } else {
                Skin::Pixel
            },
            reduced_motion: false,
            system_reduced_motion: native_files::system_reduced_motion(),
            // 尊重持久化的明暗偏好；只有从未设置过（dark 为 None）时才跟随系统。
            theme: if prefs.dark.is_none() {
                "system".into()
            } else {
                if prefs.dark.unwrap_or(true) {
                    "dark".into()
                } else {
                    "light".into()
                }
            },
            catalog: None,
            social: None,
            starred: Vec::new(),
            achievements: None,
            kernel_versions: None,
            kernel_versions_loading: false,
            kernel_versions_error: String::new(),
            releases: Vec::new(),
            release_source: "eac".into(),
            release_loading: false,
            release_error: String::new(),
            release_platform: "all".into(),
            release_prerelease: false,
            release_downloaded: Vec::new(),
            download_urls: BTreeMap::new(),
            backups: Vec::new(),
            backups_for: String::new(),
            backups_error: String::new(),
            logs: String::new(),
            logs_for: String::new(),
            logs_error: String::new(),
            logs_loading: false,
            logs_at: None,
            logs_follow: true,
            logs_wrap: false,
            usage: None,
            usage_loading: false,
            usage_error: String::new(),
            probe: None,
            probe_loading: false,
            probe_error: String::new(),
            probe_kernel: String::new(),
            probe_refs: String::new(),
            market_stats: None,
            discovered: None,
            instance_tab: "details".into(),
            instance_query: String::new(),
            market_query: String::new(),
            market_category: String::new(),
            market_source: String::new(),
            market_availability: "all".into(),
            market_visible: 60,
            kernel_query: String::new(),
            kernel_visible: 16,
            task_filter: "all".into(),
            task_query: String::new(),
            ach_category: "全部".into(),
            ach_status: "all".into(),
            seq: 0,
            appearance_loaded: false,
            theme_anim: if prefs.dark.unwrap_or(true) { 1.0 } else { 0.0 },
            job: None,
            pet,
            prices: prefs.prices.unwrap_or_else(pricing::defaults),
            avatar,
            avatar_path: String::new(),
            avatar_error: String::new(),
            mojobox_packs: None,
            mojobox_loading: false,
            mojobox_error: String::new(),
            mojobox_client: mojobox::Client::new(),
            update_checking: false,
            update_checked: false,
            update_error: String::new(),
            update_found: None,
            update_close_at: None,
            seen_achievements: None,
            focus_search: false,
            last_view: View::Overview,
        };
        app.persist_appearance();
        app
    }

    pub fn pal(&self) -> Palette {
        let pixel = self.skin == Skin::Pixel;
        util::blend_palette(
            util::palette(false, pixel),
            util::palette(true, pixel),
            self.theme_anim,
        )
    }

    pub fn motion_reduced(&self) -> bool {
        self.reduced_motion || self.system_reduced_motion
    }

    pub fn snap(&self) -> Option<Arc<Value>> {
        self.bridge.as_ref()?.snapshot()
    }

    pub fn online(&self) -> bool {
        self.bridge.as_ref().map(Bridge::online).unwrap_or(false)
    }

    pub fn connecting(&self) -> bool {
        self.bridge
            .as_ref()
            .map(Bridge::connecting)
            .unwrap_or(false)
    }

    pub fn engine_error(&self) -> String {
        self.bridge.as_ref().map(Bridge::error).unwrap_or_default()
    }

    pub fn notify(&mut self, message: impl Into<String>, tone: Tone) {
        self.notices.push(Notice {
            message: message.into(),
            tone,
            at: Instant::now(),
        });
    }

    pub fn run(&mut self, action: &str, payload: Value, label: &str) -> String {
        self.seq += 1;
        let tag = format!("run:{}", self.seq);
        let instance_id = payload
            .get("instanceId")
            .or_else(|| payload.get("id"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        self.pending.push(Pending {
            tag: tag.clone(),
            action: action.into(),
            label: label.into(),
            instance_id,
            reference: util::opt(&payload, "ref").map(str::to_string),
        });
        if let Some(bridge) = &self.bridge {
            bridge.call(tag.clone(), action, label, payload);
        }
        tag
    }

    pub fn query(&mut self, tag: &str, action: &str, payload: Value) {
        if let Some(bridge) = &self.bridge {
            bridge.call(tag.to_string(), action, "", payload);
        }
    }

    pub fn selected_instance(&self) -> Option<Value> {
        let snapshot = self.snap()?;
        let items = util::arr(&snapshot, "instances");
        items
            .iter()
            .find(|item| util::s(item, "id") == self.selected_id)
            .or_else(|| items.first())
            .cloned()
    }

    pub fn load_kernels(&mut self) {
        if !self.online() || self.kernel_versions_loading {
            return;
        }
        self.kernel_versions_loading = true;
        self.kernel_versions_error.clear();
        self.query("kernel_versions", "kernel_versions", json!({}));
    }

    pub fn load_releases(&mut self, source: &str) {
        if !self.online() {
            return;
        }
        self.release_source = source.into();
        self.release_loading = true;
        self.release_error.clear();
        self.releases.clear();
        self.query(
            &format!("releases:{}", source),
            "releases",
            json!({ "source": source }),
        );
    }

    pub fn load_logs(&mut self, id: &str) {
        if !self.online() || self.logs_loading {
            return;
        }
        self.logs_loading = true;
        if self.logs_for != id {
            self.logs.clear();
            self.logs_error.clear();
        }
        self.logs_for = id.into();
        self.logs_at = Some(Instant::now());
        self.query(
            &format!("logs:{}", id),
            "instance_logs",
            json!({ "id": id }),
        );
    }

    pub fn load_backups(&mut self, id: &str) {
        if !self.online() {
            return;
        }
        self.backups_for = id.into();
        self.backups_error.clear();
        self.query(
            &format!("backups:{}", id),
            "list_backups",
            json!({ "id": id }),
        );
    }

    pub fn load_usage(&mut self, refresh: bool) {
        if !self.online() || self.usage_loading {
            return;
        }
        self.usage_loading = true;
        self.usage_error.clear();
        self.query("usage", "usage_profile", json!({ "refresh": refresh }));
    }

    pub fn load_discovered(&mut self) {
        if self.discovered.is_some() || !self.online() {
            return;
        }
        self.query("discover", "discover_local", json!({}));
    }

    /// 启动顺序安装任务；create 为 Some 时先建实例，否则直接装进已有实例。
    pub fn start_install_job(
        &mut self,
        title: String,
        refs: Vec<(String, Option<String>)>,
        create: Option<Value>,
        instance_id: Option<String>,
    ) {
        if self.job.as_ref().is_some_and(|job| !job.done) {
            self.notify("已有整合包安装任务进行中，请先等待完成。", Tone::Info);
            self.dialog = Some(dialogs::Dialog::InstallProgress);
            return;
        }
        self.job = Some(InstallJob {
            title,
            refs,
            index: 0,
            instance_id,
            create: create.clone(),
            ok: 0,
            fail: 0,
            done: false,
            errors: Vec::new(),
        });
        self.dialog = Some(dialogs::Dialog::InstallProgress);
        if let Some(payload) = create {
            self.seq += 1;
            let tag = format!("job:create:{}", self.seq);
            self.pending.push(Pending {
                tag: tag.clone(),
                action: "create_instance".into(),
                label: "创建整合包实例".into(),
                instance_id: None,
                reference: None,
            });
            if let Some(bridge) = &self.bridge {
                bridge.call(tag, "create_instance", "创建整合包实例", payload);
            }
        } else {
            self.job_install_next();
        }
    }

    fn job_install_next(&mut self) {
        let next = self.job.as_ref().map(|job| {
            (
                job.index,
                job.refs.get(job.index).cloned(),
                job.instance_id.clone(),
            )
        });
        let Some((index, reference, instance_id)) = next else {
            return;
        };
        let Some((reference, sha)) = reference else {
            let Some(job) = self.job.as_mut() else { return };
            job.done = true;
            let title = job.title.clone();
            let ok = job.ok;
            let fail = job.fail;
            if fail > 0 {
                self.notify(
                    format!("{}：成功 {} 个，失败 {} 个。", title, ok, fail),
                    Tone::Error,
                );
            } else {
                self.notify(format!("{}：已安装 {} 个插件。", title, ok), Tone::Success);
            }
            let _ = index;
            return;
        };
        let instance_id = instance_id.unwrap_or_default();
        let label = format!("安装 {}", reference);
        self.seq += 1;
        let tag = format!("job:install:{}", self.seq);
        self.pending.push(Pending {
            tag: tag.clone(),
            action: "install_plugin".into(),
            label: label.clone(),
            instance_id: Some(instance_id.clone()),
            reference: Some(reference.clone()),
        });
        let mut payload = json!({ "instanceId": instance_id, "ref": reference });
        if let Some(sha) = sha {
            payload["expectedSha256"] = json!(sha);
        }
        if let Some(bridge) = &self.bridge {
            bridge.call(tag, "install_plugin", &label, payload);
        }
    }

    fn handle_job_event(&mut self, event: &bridge::Event) -> bool {
        if !event.tag.starts_with("job:") {
            return false;
        }
        let reference = self
            .pending
            .iter()
            .find(|p| p.tag == event.tag)
            .and_then(|p| p.reference.clone());
        self.pending.retain(|item| item.tag != event.tag);
        if event.tag.starts_with("job:create") {
            match &event.result {
                Ok(value) => {
                    let id = util::s(value, "createdInstanceId").to_string();
                    if id.is_empty() {
                        self.notify("引擎未返回新实例，请到实例管理查看。", Tone::Error);
                        self.job = None;
                        return true;
                    }
                    if let Some(job) = &mut self.job {
                        job.instance_id = Some(id.clone());
                        job.create = None;
                    }
                    self.selected_id = id;
                    if let Some(bridge) = &self.bridge {
                        bridge.apply(value.clone());
                    }
                    self.job_install_next();
                }
                Err(error) => {
                    self.notify(error.clone(), Tone::Error);
                    if let Some(job) = &mut self.job {
                        job.done = true;
                        job.errors.push((0, error.clone()));
                    }
                }
            }
            return true;
        }
        let ok = event.result.is_ok();
        if let Err(error) = &event.result {
            self.notify(error.clone(), Tone::Error);
        }
        if let Some(job) = &mut self.job {
            if ok {
                job.ok += 1;
            } else {
                job.fail += 1;
                if let Err(error) = &event.result {
                    job.errors.push((job.index, error.clone()));
                }
            }
            job.index += 1;
        }
        if ok {
            if let Some(reference) = reference {
                self.record_download(&reference);
            }
        }
        self.job_install_next();
        true
    }

    fn tick(&mut self) {
        self.drain();
        self.prune_notices();

        if self.snap().is_some_and(|snapshot| {
            !util::arr(&snapshot, "instances")
                .iter()
                .any(|item| util::s(item, "id") == self.selected_id)
        }) {
            self.selected_id.clear();
        }
        if self.selected_id.is_empty() {
            if let Some(snapshot) = self.snap() {
                if let Some(first) = util::arr(&snapshot, "instances").first() {
                    self.selected_id = util::s(first, "id").to_string();
                }
            }
        }

        if let Some(snapshot) = self.snap() {
            let unlocked: BTreeSet<String> = snapshot
                .get("achievements")
                .and_then(|v| v.get("unlocked"))
                .and_then(Value::as_object)
                .map(|v| v.keys().cloned().collect())
                .unwrap_or_default();
            if let Some(seen) = self.seen_achievements.replace(unlocked.clone()) {
                for id in unlocked.difference(&seen) {
                    let name = self
                        .achievements
                        .as_ref()
                        .and_then(|v| {
                            util::arr(v, "definitions")
                                .iter()
                                .find(|d| util::s(d, "id") == id)
                        })
                        .map(|d| util::s(d, "name"))
                        .unwrap_or(id)
                        .to_string();
                    self.notify(format!("成就解锁 · {name}"), Tone::Yellow);
                    self.query("achievements", "achievements", json!({}));
                }
            }
        }

        if !self.appearance_loaded {
            if let Some(snapshot) = self.snap() {
                if let Some(settings) = snapshot.get("settings") {
                    // 引擎的 "system" 只表示跟随系统，不代表用户选择；此时尊重
                    // App::new 已从 prefs 恢复的持久化明暗偏好。
                    let theme = util::s(settings, "theme");
                    if theme != "system" {
                        self.dark = theme != "light";
                        self.theme = theme.into();
                    }
                    self.reduced_motion = util::b(settings, "reducedMotion");
                    self.appearance_loaded = true;
                }
            }
        }

        // 控制台每 2 秒跟随一次（与原界面的轮询一致）。
        if matches!(self.view, View::Overview | View::Instances) && self.online() {
            if let Some(instance) = self.selected_instance() {
                let id = util::s(&instance, "id").to_string();
                let due = self
                    .logs_at
                    .map(|at| at.elapsed() > Duration::from_secs(2))
                    .unwrap_or(true);
                if (due || self.logs_for != id) && !self.logs_loading {
                    self.load_logs(&id);
                }
            }
        }

        if self.view == View::Kernels
            && self.kernel_versions.is_none()
            && !self.kernel_versions_loading
            && self.kernel_versions_error.is_empty()
        {
            self.load_kernels();
        }
        if self.view == View::Releases && self.releases.is_empty() && !self.release_loading {
            if self.release_error.is_empty() {
                let source = self.release_source.clone();
                self.load_releases(&source);
            }
        }
        if self.view == View::Profile && self.usage.is_none() && !self.usage_loading {
            if self.usage_error.is_empty() {
                self.load_usage(false);
            }
        }
        // 整合包页运行时从 Mojobox 拉取（首进拉一次，之后点刷新重拉）。
        if self.view == View::Packs && self.mojobox_packs.is_none() && !self.mojobox_loading {
            self.mojobox_loading = true;
            self.mojobox_client.refresh();
        }
        if let Some(result) = self.mojobox_client.poll() {
            self.mojobox_loading = false;
            match result {
                Ok(packs) => self.mojobox_packs = Some(packs),
                Err(error) => self.mojobox_error = error,
            }
        }
    }

    fn prune_notices(&mut self) {
        self.notices
            .retain(|notice| notice.at.elapsed() < Duration::from_secs(7));
    }

    fn drain(&mut self) {
        let mut events = Vec::new();
        if let Some(bridge) = &self.bridge {
            while let Some(event) = bridge.poll() {
                events.push(event);
            }
        }
        for event in events {
            if self.handle_job_event(&event) {
                continue;
            }
            let reference = self
                .pending
                .iter()
                .find(|p| p.tag == event.tag)
                .and_then(|p| p.reference.clone());
            self.pending.retain(|item| item.tag != event.tag);
            let action = event.action.as_str();
            if event.tag == "update-check" {
                self.update_checking = false;
                self.update_checked = true;
                match event.result {
                    Ok(value) => {
                        self.update_found =
                            community::update_candidate(util::arr(&value, "releases"));
                        if let Some((release, asset)) = &self.update_found {
                            self.dialog = Some(dialogs::Dialog::Update {
                                release: release.clone(),
                                asset: asset.clone(),
                                started: false,
                            });
                        }
                    }
                    Err(error) => self.update_error = error,
                }
                continue;
            }
            if action == "install_update" {
                match &event.result {
                    Ok(_) => {
                        self.update_close_at = Some(Instant::now() + Duration::from_millis(1600));
                        self.notify("更新安装器已启动，应用即将退出。", Tone::Success);
                    }
                    Err(error) => self.notify(error.clone(), Tone::Error),
                }
                continue;
            }
            if event.result.is_ok()
                && matches!(
                    action,
                    "create_instance" | "clone_instance" | "import_instance"
                )
            {
                if let Ok(value) = &event.result {
                    if let Some(id) = util::opt(value, "createdInstanceId") {
                        self.selected_id = id.into();
                        self.view = View::Instances;
                    }
                }
            }
            if event.result.is_ok() && matches!(action, "snapshot_instance" | "restore_instance") {
                let id = self.selected_id.clone();
                self.load_backups(&id);
            }
            if event.result.is_ok() && matches!(action, "install_plugin" | "market_download") {
                if let Some(reference) = &reference {
                    self.record_download(reference);
                }
                self.query("market_stats", "market_stats", json!({}));
            }
            match action {
                "catalog" => {
                    if let Ok(value) = event.result {
                        self.catalog = Some(value);
                    }
                }
                "github_status" => {
                    if let Ok(value) = event.result {
                        self.social = Some(value);
                    }
                }
                "github_starred" => {
                    if let Ok(value) = event.result {
                        self.starred = util::arr(&value, "repos")
                            .iter()
                            .filter_map(Value::as_str)
                            .map(|repo| repo.to_lowercase())
                            .collect();
                    }
                }
                "achievements" => {
                    if let Ok(value) = event.result {
                        self.achievements = Some(value);
                    }
                }
                "kernel_versions" => {
                    self.kernel_versions_loading = false;
                    match event.result {
                        Ok(value) => self.kernel_versions = Some(value),
                        Err(error) => self.kernel_versions_error = error,
                    }
                }
                "releases" => {
                    if event.tag != format!("releases:{}", self.release_source) {
                        continue;
                    }
                    self.release_loading = false;
                    match event.result {
                        Ok(value) => self.releases = util::arr(&value, "releases").to_vec(),
                        Err(error) => self.release_error = error,
                    }
                }
                "list_backups" => {
                    if event.tag != format!("backups:{}", self.backups_for) {
                        continue;
                    }
                    match event.result {
                        Ok(value) => self.backups = util::arr(&value, "backups").to_vec(),
                        Err(error) => self.backups_error = error,
                    }
                }
                "instance_logs" => {
                    self.logs_loading = false;
                    if event.tag != format!("logs:{}", self.logs_for) {
                        continue;
                    }
                    match event.result {
                        Ok(value) => {
                            self.logs = util::s(&value, "text").to_string();
                            self.logs_error.clear();
                        }
                        Err(error) => self.logs_error = error,
                    }
                }
                "usage_profile" => {
                    self.usage_loading = false;
                    match event.result {
                        Ok(value) => self.usage = Some(value),
                        Err(error) => self.usage_error = error,
                    }
                }
                "market_stats" => {
                    if let Ok(value) = event.result {
                        self.market_stats = Some(value);
                    }
                }
                "discover_local" => {
                    if let Ok(value) = event.result {
                        self.discovered = Some(value);
                    }
                }
                "probe_plugins" => {
                    self.probe_loading = false;
                    match event.result {
                        Ok(value) => self.probe = Some(value),
                        Err(error) => self.probe_error = error,
                    }
                }
                "export_instance" => {
                    if let Ok(value) = event.result {
                        let path = util::s(&value, "path");
                        if !path.is_empty() {
                            self.notify(format!("已导出到 {}", path), Tone::Success);
                        }
                    } else if let Err(error) = event.result {
                        self.notify(error, Tone::Error);
                    }
                }
                "download_asset" => match event.result {
                    Ok(value) => {
                        if let Some(url) = self.download_urls.remove(&event.tag) {
                            self.release_downloaded
                                .push((url, util::s(&value, "path").into()));
                        }
                        self.notify(
                            format!("下载完成：{}", util::s(&value, "path")),
                            Tone::Success,
                        );
                    }
                    Err(error) => {
                        self.download_urls.remove(&event.tag);
                        self.notify(error, Tone::Error);
                    }
                },
                _ => match event.result {
                    Ok(value) => {
                        if !event.label.is_empty() {
                            self.notify(format!("{} 已完成", event.label), Tone::Success);
                        }
                        if value.get("instances").is_some() {
                            if let Some(bridge) = &self.bridge {
                                bridge.apply(value);
                            }
                        }
                        if matches!(
                            action,
                            "install_kernel" | "remove_kernel" | "register_kernel"
                        ) {
                            self.kernel_versions = None;
                            self.kernel_versions_error.clear();
                            self.load_kernels();
                        }
                    }
                    Err(error) => self.notify(error, Tone::Error),
                },
            }
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        // 顶栏只保留主题/皮肤切换；搜索已并入插件市场页。
        let pal = self.pal();
        ui.horizontal(|ui| {
            ui.add_space(13.0);
            let brand_offset = egui::vec2(0.0, 5.0);
            let mut brand = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(ui.available_rect_before_wrap().translate(brand_offset)),
            );
            // 品牌块上移到顶栏左侧（原在侧栏顶部），标题栏下方不再留大空档。
            if let Some(tex) = &self.icon_tex {
                util::logo(&mut brand, tex, 30.0);
            }
            brand.vertical(|ui| {
                util::label(
                    ui,
                    egui::RichText::new("启动器")
                        .size(12.0)
                        .strong()
                        .color(pal.text),
                );
                util::label(
                    ui,
                    egui::RichText::new("LAUNCHER").size(8.5).color(pal.muted),
                );
            });
            // 只偏移品牌块，顶栏高度保持不变。
            ui.advance_cursor_after_rect(brand.min_rect().translate(-brand_offset));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(14.0);
                // 深浅色 pill：太阳/月亮图标作左装饰 + 文字。
                let icon = if self.dark { Icon::Sun } else { Icon::Moon };
                let response = self
                    .pill(
                        ui,
                        &pal,
                        icon,
                        if self.dark { "浅色" } else { "深色" },
                        11.5,
                        14.0,
                        78.0,
                    )
                    .on_hover_text("切换深浅色主题");
                if response.clicked() {
                    self.dark = !self.dark;
                    let theme = if self.dark { "dark" } else { "light" };
                    self.theme = theme.into();
                    self.run("save_settings", json!({ "theme": theme }), "保存主题");
                }
                // 皮肤 pill：像素鲸鱼/简洁卡片图标作文字前缀。
                let skin_icon = if self.skin == Skin::Pixel {
                    Icon::SkinPixel
                } else {
                    Icon::SkinStandard
                };
                let response = self
                    .pill(
                        ui,
                        &pal,
                        skin_icon,
                        if self.skin == Skin::Pixel {
                            "像素深海"
                        } else {
                            "简洁工作台"
                        },
                        10.5,
                        13.0,
                        108.0,
                    )
                    .on_hover_text("切换像素深海 / 简洁工作台皮肤");
                if response.clicked() {
                    let skin = if self.skin == Skin::Pixel {
                        Skin::Standard
                    } else {
                        Skin::Pixel
                    };
                    if self.skin.select(ui.ctx(), skin) {
                        self.persist_appearance();
                    }
                }
            });
        });
    }

    /// 顶栏 pill：图标 + 文字作为一个内容块，相对按钮水平整体居中。
    fn pill(
        &self,
        ui: &mut egui::Ui,
        pal: &Palette,
        icon: Icon,
        text: &str,
        font_size: f32,
        icon_size: f32,
        min_w: f32,
    ) -> egui::Response {
        let font = egui::FontId::new(
            font_size,
            if pal.pixel {
                egui::FontFamily::Name("pixel".into())
            } else {
                egui::FontFamily::Proportional
            },
        );
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font.clone(), pal.text);
        let gap = 6.0;
        let content_w = icon_size + gap + galley.size().x;
        let pad_x = 14.0;
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2((content_w + pad_x * 2.0).max(min_w), 26.0),
            egui::Sense::click(),
        );
        let skin_on = matches!(icon, Icon::SkinStandard if self.skin == Skin::Standard)
            || matches!(icon, Icon::SkinPixel if self.skin == Skin::Pixel);
        let is_theme_icon = matches!(icon, Icon::Sun | Icon::Moon);
        let fill = if skin_on { pal.accent_soft } else { pal.card };
        let stroke = if skin_on {
            egui::Stroke::new(pal.border(), pal.accent)
        } else {
            egui::Stroke::new(pal.border(), pal.line)
        };
        let painter = ui.painter_at(rect);
        painter.rect(rect, pal.radius(8), fill, stroke, egui::StrokeKind::Inside);
        // 图标 + 文字整体居中：内容起点 = 按钮中心 - 内容宽一半。
        let start = rect.center().x - content_w * 0.5;
        util::paint_icon(
            &painter,
            egui::pos2(start + icon_size * 0.5, rect.center().y),
            icon_size,
            icon,
            if is_theme_icon { pal.muted } else { pal.accent },
        );
        painter.text(
            egui::pos2(start + icon_size + gap, rect.center().y),
            egui::Align2::LEFT_CENTER,
            text,
            font,
            pal.text,
        );
        response
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let height = ui.available_height();
        ui.allocate_ui_with_layout(
            egui::vec2(210.0, height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.add_space(2.0);
                util::label(
                    ui,
                    egui::RichText::new("我的工作空间")
                        .size(11.0)
                        .color(pal.muted),
                );
                ui.add_space(6.0);

                let active_tasks = self
                    .snap()
                    .map(|snapshot| {
                        util::arr(&snapshot, "tasks")
                            .iter()
                            .filter(|task| util::s(task, "status") == "running")
                            .count()
                    })
                    .unwrap_or(0);
                let instance_count = self
                    .snap()
                    .map(|snapshot| util::arr(&snapshot, "instances").len())
                    .unwrap_or(0);

                egui::ScrollArea::vertical()
                    .id_salt("sidebar-navigation")
                    .max_height((height - 210.0).max(240.0))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let mut last_group = "";
                        for view in View::ALL {
                            if view.group() != last_group {
                                last_group = view.group();
                                ui.add_space(8.0);
                                util::label(
                                    ui,
                                    egui::RichText::new(view.group())
                                        .size(10.0)
                                        .color(pal.muted),
                                );
                            }
                            let selected = self.view == view;
                            let count = if view == View::Tasks {
                                active_tasks
                            } else if view == View::Instances {
                                instance_count
                            } else {
                                0
                            };
                            let mut label = view.label().to_string();
                            if count > 0 {
                                label.push_str(&format!("  {count}"));
                            }
                            // 现代导航项：统一交互 + 背景（选中/悬停）+ 图标 + 单行文字。
                            let row_h = 40.0;
                            let (rect, response) = ui.allocate_exact_size(
                                egui::vec2(196.0, row_h),
                                egui::Sense::click(),
                            );
                            let fill = if selected {
                                pal.accent_soft
                            } else if response.hovered() {
                                pal.card
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            let painter = ui.painter_at(rect);
                            if fill != egui::Color32::TRANSPARENT {
                                painter.rect_filled(rect, pal.radius(10), fill);
                            }
                            if selected {
                                // 选中项左侧加 3px 强调条，替代原第二行像素英文。
                                let bar = egui::Rect::from_min_max(
                                    egui::pos2(rect.left() + 2.0, rect.top() + 8.0),
                                    egui::pos2(rect.left() + 5.0, rect.bottom() - 8.0),
                                );
                                painter.rect_filled(bar, egui::CornerRadius::same(2), pal.accent);
                            }
                            let icon_color = if selected { pal.accent } else { pal.muted };
                            util::paint_icon(
                                &painter,
                                egui::pos2(rect.left() + 26.0, rect.center().y),
                                16.0,
                                view.icon(),
                                icon_color,
                            );
                            painter.text(
                                egui::pos2(rect.left() + 44.0, rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                label,
                                egui::FontId::proportional(12.5),
                                if selected { pal.text } else { pal.muted },
                            );
                            response.clone().on_hover_text(view.label());
                            if response.clicked() {
                                self.view = view;
                            }
                        }
                    });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.add_space(8.0);
                    util::label(
                        ui,
                        egui::RichText::new(if self.online() {
                            "● 本地引擎已连接"
                        } else if self.connecting() {
                            "● 连接引擎中"
                        } else {
                            "● 本地引擎未连接"
                        })
                        .size(11.0)
                        .color(if self.online() {
                            pal.green
                        } else {
                            pal.coral
                        }),
                    );
                    ui.add_space(6.0);
                    if util::primary_icon_button(ui, pal, util::Icon::Plus, "新建实例").clicked()
                    {
                        self.dialog = Some(dialogs::Dialog::create(None));
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if let Some(avatar) = &self.avatar {
                            if ui
                                .add(
                                    egui::Image::from_texture((
                                        avatar.id(),
                                        egui::vec2(28.0, 28.0),
                                    ))
                                    .corner_radius(14.0)
                                    .sense(egui::Sense::click()),
                                )
                                .clicked()
                            {
                                self.view = View::Profile;
                            }
                        } else {
                            util::icon(ui, util::Icon::Profile, pal.muted, 24.0);
                        }
                        ui.vertical(|ui| {
                            util::label(
                                ui,
                                egui::RichText::new("GitHub 登录")
                                    .size(11.0)
                                    .strong()
                                    .color(pal.text),
                            );
                            util::label(
                                ui,
                                egui::RichText::new("功能开发中 · 暂未开放")
                                    .size(9.5)
                                    .color(pal.muted),
                            );
                        });
                    });
                    ui.add_space(6.0);
                });
            },
        );
    }

    fn page(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        ui.add_space(8.0);
        match self.view {
            View::Overview => views::overview(self, ui, pal),
            View::Instances => views::instances(self, ui, pal),
            View::Market => views::market(self, ui, pal),
            View::Kernels => views::kernels(self, ui, pal),
            View::Packs => views::packs(self, ui, pal),
            View::Releases => views::releases(self, ui, pal),
            View::Tasks => views::tasks(self, ui, pal),
            View::Profile => views::profile(self, ui, pal),
            View::Achievements => views::achievements(self, ui, pal),
            View::Settings => views::settings(self, ui, pal),
        }
        ui.add_space(24.0);
        ui.separator();
        util::label(
            ui,
            egui::RichText::new("EAC / YOUR SPACE, YOUR PACE.")
                .size(10.0)
                .color(pal.muted),
        );
    }

    fn dialogs(&mut self, ctx: &egui::Context, pal: &Palette) {
        dialogs::show(self, ctx, pal);
    }

    fn toasts(&mut self, ctx: &egui::Context, pal: &Palette) {
        if self.notices.is_empty() {
            return;
        }
        let mut dismiss = None;
        egui::Area::new(egui::Id::unique("eac-toasts"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -18.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                for (index, notice) in self.notices.iter().enumerate().rev().take(4) {
                    let color = util::tone_color(pal, notice.tone);
                    egui::Frame::new()
                        .fill(pal.panel)
                        .stroke(egui::Stroke::new(pal.border(), color))
                        .corner_radius(pal.radius(10))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_max_width(360.0);
                            ui.horizontal_wrapped(|ui| {
                                util::label(
                                    ui,
                                    egui::RichText::new(&notice.message)
                                        .size(12.0)
                                        .color(pal.text),
                                );
                                // 无边框文字按钮：原 small_button 自带底框和 37px 最小宽，间距不匀。
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("×").size(13.0).color(pal.muted),
                                        )
                                        .frame(false)
                                        .small(),
                                    )
                                    .clicked()
                                {
                                    dismiss = Some(index);
                                }
                            });
                        });
                }
            });
        if let Some(index) = dismiss {
            self.notices.remove(index);
        }
    }
}

fn skin_opacity(ctx: &egui::Context, skin: Skin, reduced_motion: bool) -> f32 {
    let id = egui::Id::unique("skin-fade");
    let previous = ctx.data_mut(|data| {
        let previous = data.get_temp::<Skin>(id);
        data.insert_temp(id, skin);
        previous
    });
    let duration = if reduced_motion { 0.0 } else { 0.22 };
    let mut opacity = ctx.animate_value_with_time(id, 1.0, duration);
    // 连续切换时接着淡入，避免每次点击都重新闪成透明。
    if !reduced_motion && previous.is_some_and(|old| old != skin) && opacity == 1.0 {
        ctx.animate_value_with_time(id, 0.0, 0.0);
        opacity = ctx.animate_value_with_time(id, 1.0, duration);
    }
    egui::emath::easing::cubic_out(opacity)
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Err(error) = self.save_prefs() {
            eprintln!("{error}");
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.theme == "system" {
            self.dark = ui.ctx().system_theme().unwrap_or(egui::Theme::Dark) == egui::Theme::Dark;
        }
        // 深浅色切换的平滑过渡：animate_value_with_time 在目标变化时线性插值。
        let theme_target = if self.dark { 1.0 } else { 0.0 };
        self.theme_anim = if self.motion_reduced() {
            theme_target
        } else {
            ui.ctx()
                .animate_value_with_time(egui::Id::unique("eac-theme"), theme_target, 0.28)
        };
        let pal = self.pal();
        let skin_opacity = skin_opacity(ui.ctx(), self.skin, self.motion_reduced());
        util::apply_visuals(ui.ctx(), &pal);
        ui.set_style(ui.ctx().global_style());
        ui.painter()
            .rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, pal.bg);
        // 环境粒子（原 AmbientWorld）；动画需要约 20fps 的重绘。
        let ambient_time = if self.motion_reduced() {
            0.0
        } else {
            ui.input(|i| i.time) as f32
        };
        if self.skin == Skin::Pixel {
            util::ambient_particles(ui, &pal, ambient_time);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(
            if self.motion_reduced() || self.skin == Skin::Standard {
                250
            } else {
                42
            },
        ));

        if let Some(error) = &self.fatal {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                util::label(
                    ui,
                    egui::RichText::new("无法打开本地引擎")
                        .size(22.0)
                        .strong()
                        .color(pal.coral),
                );
                util::label(ui, egui::RichText::new(error).size(12.0).color(pal.muted));
            });
            return;
        }

        // 原生拖拽：把 .eacpack.json 拖进窗口即可导入（WebView2 的“空投”入口）。
        let dropped = ui.ctx().input(|input| {
            input.raw.dropped_files.iter().find_map(|file| {
                let path = file.path();
                if path.as_os_str().is_empty() {
                    None
                } else {
                    Some(path.to_string_lossy().to_string())
                }
            })
        });
        if let Some(path) = dropped {
            if path.to_lowercase().ends_with(".json") {
                self.dialog = Some(dialogs::Dialog::import_pack_at(path));
            } else {
                self.notify("只识别 .json / .eacpack.json 整合包清单文件。", Tone::Error);
            }
        }

        self.tick();
        if self.update_close_at.is_some_and(|at| Instant::now() >= at) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            self.view = View::Market;
            self.focus_search = true;
        }
        if !ui.ctx().egui_wants_keyboard_input()
            && (ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F5))
                || ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::R)))
        {
            self.reload_ui();
        }
        ui.multiply_opacity(skin_opacity);
        self.header(ui);
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.add_space(14.0);
            self.sidebar(ui, &pal);
            ui.separator();
            let available = ui.available_size();
            ui.allocate_ui_with_layout(available, egui::Layout::top_down(egui::Align::Min), |ui| {
                let view_changed = self.last_view != self.view;
                if view_changed {
                    let title = format!("{} / EAC 启动器", self.view.label());
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Title(title));
                    self.last_view = self.view;
                }
                // 页面切换过渡：稳定 id，切换瞬间归零再淡入，否则新 id 首帧直接返回 1.0 无动画。
                let fade = if self.motion_reduced() {
                    1.0
                } else {
                    let id = egui::Id::unique("view-fade");
                    let mut fade = ui.ctx().animate_value_with_time(id, 1.0, 0.2);
                    if view_changed && fade == 1.0 {
                        ui.ctx().animate_value_with_time(id, 0.0, 0.0);
                        fade = ui.ctx().animate_value_with_time(id, 1.0, 0.2);
                    }
                    if fade < 1.0 {
                        ui.ctx().request_repaint();
                    }
                    egui::emath::easing::cubic_out(fade)
                };
                let mut scroll = egui::ScrollArea::vertical().id_salt("main-page");
                if view_changed {
                    scroll = scroll.vertical_scroll_offset(0.0);
                }
                scroll.auto_shrink([false, false]).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 24.0).max(320.0));
                            // 淡入同时上滑：fade 0→1 时占位收缩，页面从下方轻微滑入。
                            ui.add_space((1.0 - fade) * 14.0);
                            ui.multiply_opacity(fade);
                            self.page(ui, &pal);
                        });
                    });
                });
            });
        });
        self.dialogs(ui.ctx(), &pal);
        self.toasts(ui.ctx(), &pal);
        if self.dialog.is_none() {
            self.companion(ui.ctx(), &pal);
        }
    }
}

fn prepend_available_fonts(
    fonts: &mut egui::FontDefinitions,
    family: egui::FontFamily,
    preferred: &[&str],
) {
    let stack = fonts.families.entry(family).or_default();
    for name in preferred.iter().rev() {
        if fonts.font_data.contains_key(*name) && !stack.iter().any(|loaded| loaded == name) {
            stack.insert(0, (*name).to_owned());
        }
    }
}

fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    for (name, path) in [
        ("segoe", "C:/Windows/Fonts/segoeui.ttf"),
        ("cascadia", "C:/Windows/Fonts/CascadiaCode.ttf"),
        ("consolas", "C:/Windows/Fonts/consola.ttf"),
        ("cjk", "C:/Windows/Fonts/msyh.ttc"),
        ("cjk", "C:/Windows/Fonts/simhei.ttf"),
        ("cjk", "C:/Windows/Fonts/Deng.ttf"),
        ("cjk", "C:/Windows/Fonts/simsun.ttc"),
    ] {
        if fonts.font_data.contains_key(name) {
            continue;
        }
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
        }
    }
    prepend_available_fonts(
        &mut fonts,
        egui::FontFamily::Proportional,
        &["segoe", "cjk"],
    );
    prepend_available_fonts(
        &mut fonts,
        egui::FontFamily::Monospace,
        &["cascadia", "consolas", "cjk"],
    );
    fonts.font_data.insert(
        "pixel".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../resources/fonts/Silkscreen-Regular.ttf"
        ))),
    );
    let mut pixel = vec!["pixel".into()];
    for name in ["cjk", "segoe"] {
        if fonts.font_data.contains_key(name) {
            pixel.push(name.into());
        }
    }
    for name in fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .into_iter()
        .flatten()
    {
        if !pixel.contains(name) {
            pixel.push(name.clone());
        }
    }
    fonts
        .families
        .insert(egui::FontFamily::Name("pixel".into()), pixel);
    let mut consolas = Vec::new();
    for name in ["consolas", "cascadia", "cjk"] {
        if fonts.font_data.contains_key(name) {
            consolas.push(name.into());
        }
    }
    for name in fonts
        .families
        .get(&egui::FontFamily::Monospace)
        .into_iter()
        .flatten()
    {
        if !consolas.contains(name) {
            consolas.push(name.clone());
        }
    }
    fonts
        .families
        .insert(egui::FontFamily::Name("consolas".into()), consolas);
    fonts
}

fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions());
}

#[cfg(test)]
mod transition_tests {
    use super::*;

    #[test]
    fn skin_choice_is_applied_once_when_egui_repeats_layout() {
        let ctx = egui::Context::default();
        let mut skin = Skin::Standard;
        let mut passes = 0;
        let mut changes = 0;
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            passes += 1;
            let target = if skin == Skin::Pixel {
                Skin::Standard
            } else {
                Skin::Pixel
            };
            changes += usize::from(skin.select(ui.ctx(), target));
            ui.ctx().request_discard("skin layout changed");
        });
        output.drop_without_applying_deltas();
        assert!(passes > 1);
        assert_eq!(changes, 1);
        assert!(skin == Skin::Pixel);

        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            assert!(skin.select(ui.ctx(), Skin::Standard));
        });
        output.drop_without_applying_deltas();
        assert!(skin == Skin::Standard);
    }

    #[test]
    fn skin_fade_handles_both_directions_rapid_switches_and_reduced_motion() {
        let ctx = egui::Context::default();
        let sample = |time, skin, reduced| {
            let mut opacity = 0.0;
            let output = ctx.run_ui(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ui| opacity = skin_opacity(ui.ctx(), skin, reduced),
            );
            output.drop_without_applying_deltas();
            opacity
        };

        assert_eq!(sample(0.0, Skin::Pixel, false), 1.0);
        assert_eq!(sample(1.0, Skin::Standard, false), 0.0);
        let partial = sample(1.08, Skin::Standard, false);
        assert!(partial > 0.0 && partial < 1.0);
        assert!(sample(1.09, Skin::Pixel, false) >= partial);
        assert_eq!(sample(1.4, Skin::Pixel, false), 1.0);
        assert_eq!(sample(1.5, Skin::Standard, false), 0.0);
        assert_eq!(sample(1.8, Skin::Standard, false), 1.0);
        assert_eq!(sample(2.0, Skin::Pixel, false), 0.0);
        assert_eq!(sample(2.01, Skin::Pixel, true), 1.0);
        assert_eq!(sample(2.02, Skin::Standard, true), 1.0);
        assert_eq!(sample(2.03, Skin::Standard, false), 1.0);
    }
}

#[cfg(test)]
mod font_tests {
    use super::*;

    #[test]
    fn preferred_fonts_are_prepended_in_css_order() {
        let mut fonts = egui::FontDefinitions::default();
        for name in ["segoe", "cjk"] {
            fonts.font_data.insert(
                name.into(),
                Arc::new(egui::FontData::from_owned(Vec::new())),
            );
        }
        let original = fonts
            .families
            .get(&egui::FontFamily::Proportional)
            .unwrap()
            .clone();

        prepend_available_fonts(
            &mut fonts,
            egui::FontFamily::Proportional,
            &["segoe", "missing", "cjk"],
        );

        let actual = fonts.families.get(&egui::FontFamily::Proportional).unwrap();
        assert_eq!(&actual[..2], &["segoe".to_owned(), "cjk".to_owned()]);
        assert_eq!(&actual[2..], original.as_slice());
    }

    #[test]
    fn system_font_families_match_the_original_css_stacks() {
        let fonts = font_definitions();
        let proportional = fonts.families.get(&egui::FontFamily::Proportional).unwrap();
        let monospace = fonts.families.get(&egui::FontFamily::Monospace).unwrap();
        let pixel = fonts
            .families
            .get(&egui::FontFamily::Name("pixel".into()))
            .unwrap();
        let consolas = fonts
            .families
            .get(&egui::FontFamily::Name("consolas".into()))
            .unwrap();

        for (family, order) in [
            (proportional, &["segoe", "cjk"][..]),
            (monospace, &["cascadia", "consolas", "cjk"][..]),
            (consolas, &["consolas", "cascadia", "cjk"][..]),
        ] {
            let expected: Vec<_> = order
                .iter()
                .filter(|name| fonts.font_data.contains_key(**name))
                .map(|name| (*name).to_owned())
                .collect();
            assert_eq!(&family[..expected.len()], expected.as_slice());
        }
        assert_eq!(pixel.first().map(String::as_str), Some("pixel"));
        assert!(fonts.font_data.contains_key("pixel"));
    }
}

fn load_app_icon() -> egui::IconData {
    let bytes = include_bytes!("../../resources/icon.png");
    let decoded = image::load_from_memory(bytes)
        .expect("embedded app icon must decode")
        .to_rgba8();
    let (width, height) = decoded.dimensions();
    egui::IconData {
        rgba: decoded.into_raw(),
        width,
        height,
    }
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 920.0])
            .with_min_inner_size([1024.0, 680.0])
            .with_title("EAC 启动器")
            .with_icon(load_app_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "EAC 启动器",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
