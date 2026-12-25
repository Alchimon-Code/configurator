use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedProject {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub customer: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default = "d_mult")]
    pub mult: f64,
    #[serde(default)]
    pub rows: Vec<Value>,
}
fn d_mult() -> f64 {
    1.0
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkspaceData {
    #[serde(default)]
    pub shared_projects: Vec<SharedProject>,
    #[serde(default)]
    pub shared_prices: HashMap<String, f64>,
}

pub struct WorkspaceStore {
    path: PathBuf,
    data: RwLock<WorkspaceData>,
}

impl WorkspaceStore {
    pub fn resolve_path(explicit: Option<&str>) -> PathBuf {
        if let Some(p) = explicit {
            return PathBuf::from(p);
        }
        if let Ok(env_p) = std::env::var("CONFRUST_WORKSPACE") {
            if !env_p.trim().is_empty() {
                return PathBuf::from(env_p);
            }
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("confrust_workspace.json");
            }
        }
        PathBuf::from("confrust_workspace.json")
    }

    pub fn load(path: PathBuf) -> Self {
        let data = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<WorkspaceData>(&s).ok())
            .unwrap_or_default();
        Self {
            path,
            data: RwLock::new(data),
        }
    }

    fn persist(&self, snapshot: &WorkspaceData) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(snapshot) {
            let _ = fs::write(&self.path, json);
        }
    }

    pub fn snapshot(&self) -> WorkspaceData {
        self.data.read().unwrap().clone()
    }

    pub fn upsert_project(&self, mut proj: SharedProject) -> SharedProject {
        if proj.id.trim().is_empty() {
            proj.id = format!(
                "lan_{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0)
            );
        }
        if proj.updated_at.trim().is_empty() {
            proj.updated_at = format!(
                "{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            );
        }
        let mut g = self.data.write().unwrap();
        if let Some(ex) = g.shared_projects.iter_mut().find(|p| p.id == proj.id) {
            *ex = proj.clone();
        } else {
            g.shared_projects.insert(0, proj.clone());
        }
        self.persist(&g);
        proj
    }

    pub fn delete_project(&self, id: &str) -> bool {
        let mut g = self.data.write().unwrap();
        let before = g.shared_projects.len();
        g.shared_projects.retain(|p| p.id != id);
        let removed = g.shared_projects.len() < before;
        if removed {
            self.persist(&g);
        }
        removed
    }

    pub fn set_prices(&self, prices: HashMap<String, f64>, replace: bool) -> usize {
        let mut g = self.data.write().unwrap();
        if replace {
            g.shared_prices.clear();
        }
        for (k, v) in prices {
            if v.is_finite() && v > 0.0 {
                g.shared_prices.insert(k.to_lowercase(), v);
            }
        }
        let cnt = g.shared_prices.len();
        self.persist(&g);
        cnt
    }
}
