use super::{util, App};
use serde_json::{json, Value};

impl App {
    pub fn record_download(&mut self, reference: &str) {
        let id = self
            .catalog
            .as_ref()
            .and_then(|v| {
                util::arr(v, "plugins")
                    .iter()
                    .find(|p| util::s(p, "ref") == reference)
            })
            .map(|p| util::s(p, "id").to_string());
        if let Some(id) = id {
            self.run("market_download", json!({"pluginId":id}), "");
        }
    }

    pub fn reload_ui(&mut self) {
        self.catalog = None;
        self.usage = None;
        self.usage_error.clear();
        self.probe = None;
        self.query("catalog", "catalog", json!({}));
        self.query("achievements", "achievements", json!({}));
        self.query("social", "github_status", json!({}));
        self.query("refresh", "snapshot", json!({}));
        self.notify(
            "已重新读取界面数据；引擎与运行中的实例未重启。",
            util::Tone::Info,
        );
    }

    pub fn check_update(&mut self) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        self.update_error.clear();
        self.update_found = None;
        self.query("update-check", "releases", json!({"source":"eac"}));
    }
}

/// Only an explicitly named Launcher installer may replace this Launcher.
pub fn update_candidate(releases: &[Value]) -> Option<(Value, Value)> {
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION")).ok()?;
    for release in releases {
        if util::b(release, "prerelease") {
            continue;
        }
        let Ok(version) = semver::Version::parse(util::s(release, "tag").trim_start_matches('v'))
        else {
            continue;
        };
        if version <= current || !version.pre.is_empty() {
            continue;
        }
        for asset in util::arr(release, "assets") {
            let name = util::s(asset, "name").to_lowercase();
            if name.ends_with(".exe")
                && (name.contains("launcher") || name.contains("启动器"))
                && (name.contains("setup") || name.contains("install"))
                && !name.contains("arm64")
            {
                return Some((release.clone(), asset.clone()));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn updates_never_replace_launcher_with_desktop_or_prerelease() {
        let mut release =
            json!({"tag":"v6.1.0","prerelease":false,"assets":[{"name":"EAC-Lite-setup-x64.exe"}]});
        assert!(update_candidate(&[release.clone()]).is_none());
        release["assets"][0]["name"] = json!("EAC-Launcher-setup-x64.exe");
        assert!(update_candidate(&[release.clone()]).is_some());
        release["prerelease"] = json!(true);
        assert!(update_candidate(&[release]).is_none());
    }
}
