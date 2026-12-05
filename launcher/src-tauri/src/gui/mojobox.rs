use super::util;
use serde_json::Value;
use std::sync::mpsc;
use std::time::Duration;

const CATALOG_URL: &str = "https://mojobox.cn/generated/catalog.json";

/// Mojobox 整合包目录客户端：后台线程联网拉取，不阻塞 UI。
pub struct Client {
    tx: mpsc::Sender<()>,
    rx: mpsc::Receiver<Result<Vec<Value>, String>>,
    pending: bool,
}

impl Client {
    pub fn new() -> Self {
        let (tx, trigger) = mpsc::channel::<()>();
        let (results, rx) = mpsc::channel::<Result<Vec<Value>, String>>();
        std::thread::spawn(move || {
            while trigger.recv().is_ok() {
                let _ = results.send(fetch_packs());
            }
        });
        Self {
            tx,
            rx,
            pending: false,
        }
    }

    pub fn refresh(&mut self) {
        if self.pending {
            return;
        }
        self.pending = true;
        let _ = self.tx.send(());
    }

    pub fn poll(&mut self) -> Option<Result<Vec<Value>, String>> {
        match self.rx.try_recv() {
            Ok(result) => {
                self.pending = false;
                Some(result)
            }
            Err(_) => None,
        }
    }
}

fn fetch_packs() -> Result<Vec<Value>, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("无法创建网络客户端：{e}"))?;
    let response = client
        .get(CATALOG_URL)
        .send()
        .map_err(|e| format!("无法连接 Mojobox 目录：{e}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("Mojobox 目录返回 HTTP {status}"));
    }
    let bytes = response
        .bytes()
        .map_err(|e| format!("读取响应失败：{e}"))?
        .to_vec();
    let value: Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("目录不是有效 JSON：{e}"))?;
    if value.get("demo").and_then(Value::as_bool).unwrap_or(false) {
        return Err("Mojobox 目录为演示样本（demo），已拒绝加载。".into());
    }
    let packs: Vec<Value> = util::arr(&value, "packs")
        .iter()
        .filter(|pack| util::s(pack, "format") == "eac-feature-pack-v1")
        .map(map_pack)
        .collect();
    Ok(packs)
}

/// 把 Mojobox 的 feature-pack 映射成启动器整合包形状（复用 Dialog::pack 的安装链路）。
fn map_pack(pack: &Value) -> Value {
    let metadata = pack.get("metadata").unwrap_or(pack);
    let plugins: Vec<Value> = util::arr(pack, "components")
        .iter()
        .filter_map(|component| {
            let name = util::s(component, "ref").trim();
            // builtin: 由宿主提供，无法按外部引用安装，跳过。
            if name.is_empty() || name.starts_with("builtin:") {
                return None;
            }
            let version = util::s(component, "version");
            let reference = if version.is_empty() {
                name.to_string()
            } else {
                format!("{name}@{version}")
            };
            let mut item = serde_json::json!({ "ref": reference });
            if let Some(sha) =
                util::opt(component, "sha256").or_else(|| util::opt(component, "artifactDigest"))
            {
                item["sha256"] = serde_json::json!(sha);
            }
            Some(item)
        })
        .collect();
    serde_json::json!({
        "id": util::s(metadata, "id"),
        "name": util::s(metadata, "name"),
        "version": util::s(metadata, "version"),
        "description": util::s(metadata, "description"),
        "category": util::s(metadata, "category"),
        "author": util::s(pack, "author"),
        "license": util::s(pack, "license"),
        "source": util::s(pack, "source"),
        "archiveUrl": util::opt(pack, "archiveUrl").unwrap_or_default(),
        "archiveSize": util::i(pack, "archiveSize"),
        "kernelVersion": pack
            .get("requires")
            .and_then(|r| r.get("dsh"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        "plugins": plugins,
    })
}
