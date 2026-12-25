use crate::tkp::{PresenceEntry, TkpComment, TkpProject, TkpRow, TkpSection};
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
    #[serde(default)]
    pub tkp_projects: Vec<TkpProject>,
    #[serde(default)]
    pub revision: u64,
}

pub struct WorkspaceStore {
    path: PathBuf,
    data: RwLock<WorkspaceData>,
    presence: RwLock<HashMap<String, Vec<PresenceEntry>>>,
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
            presence: RwLock::new(HashMap::new()),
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
        g.revision += 1;
        self.persist(&g);
        cnt
    }

    fn now_ms() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    }

    pub fn heartbeat(&self, tkp_id: &str, user: &str, role: &str) -> Vec<PresenceEntry> {
        let now = Self::now_ms();
        let mut pg = self.presence.write().unwrap();
        let list = pg.entry(tkp_id.to_string()).or_default();
        list.retain(|e| now.saturating_sub(e.last_seen_ms) < 15_000);
        if !user.trim().is_empty() {
            if let Some(ex) = list.iter_mut().find(|e| e.user == user) {
                ex.role = role.to_string();
                ex.last_seen_ms = now;
            } else {
                list.push(PresenceEntry {
                    user: user.to_string(),
                    role: role.to_string(),
                    last_seen_ms: now,
                });
            }
        }
        list.clone()
    }

    pub fn list_tkp(&self) -> (Vec<TkpProject>, u64) {
        let g = self.data.read().unwrap();
        (g.tkp_projects.clone(), g.revision)
    }

    pub fn get_tkp(&self, id: &str) -> Option<TkpProject> {
        let g = self.data.read().unwrap();
        g.tkp_projects.iter().find(|p| p.id == id).cloned()
    }

    pub fn create_tkp(&self, proj: TkpProject) -> TkpProject {
        let mut g = self.data.write().unwrap();
        g.revision += 1;
        g.tkp_projects.insert(0, proj.clone());
        self.persist(&g);
        proj
    }

    pub fn delete_tkp(&self, id: &str) -> bool {
        let mut g = self.data.write().unwrap();
        let before = g.tkp_projects.len();
        g.tkp_projects.retain(|p| p.id != id);
        let removed = g.tkp_projects.len() < before;
        if removed {
            g.revision += 1;
            self.persist(&g);
        }
        removed
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_tkp_meta(
        &self,
        id: &str,
        name: Option<String>,
        customer: Option<String>,
        object: Option<String>,
        stage: Option<String>,
        mult: Option<f64>,
        works_pct: Option<f64>,
        sec_id: Option<String>,
        sec_status: Option<String>,
        sec_assignee: Option<String>,
        add_section: Option<(String, String, String)>,
    ) -> Option<TkpProject> {
        let mut g = self.data.write().unwrap();
        let now_s = (Self::now_ms() / 1000) as u64;
        let p = g.tkp_projects.iter_mut().find(|x| x.id == id)?;
        if let Some(v) = name { if !v.trim().is_empty() { p.name = v.trim().to_string(); } }
        if let Some(v) = customer { p.customer = v; }
        if let Some(v) = object { p.object = v; }
        if let Some(v) = stage { p.stage = v; }
        if let Some(v) = mult { if v.is_finite() && v > 0.0 { p.mult = v; } }
        if let Some(v) = works_pct { if v.is_finite() { p.works_pct = v.clamp(0.0, 200.0); } }
        if let Some(sid) = sec_id {
            if let Some(sec) = p.sections.iter_mut().find(|s| s.id == sid) {
                if let Some(st) = sec_status { sec.status = st; }
                if let Some(asg) = sec_assignee { sec.assignee = asg; }
            }
        }
        if let Some((title, role, hint)) = add_section {
            if !title.trim().is_empty() {
                p.sections.push(TkpSection {
                    id: format!("sec_{}", Self::now_ms()),
                    title: title.trim().to_string(),
                    role,
                    assignee: String::new(),
                    status: "todo".into(),
                    hint,
                    rows: Vec::new(),
                });
            }
        }
        p.revision += 1;
        p.updated_at = now_s;
        let cloned = p.clone();
        g.revision += 1;
        self.persist(&g);
        Some(cloned)
    }

    pub fn mutate_tkp_items(
        &self,
        id: &str,
        sec_id: &str,
        action: &str,
        rows: Vec<TkpRow>,
        sku: Option<&str>,
        qty: Option<f64>,
    ) -> Option<TkpProject> {
        let mut g = self.data.write().unwrap();
        let now_s = (Self::now_ms() / 1000) as u64;
        let p = g.tkp_projects.iter_mut().find(|x| x.id == id)?;
        let sec = p.sections.iter_mut().find(|s| s.id == sec_id)?;
        match action {
            "add" | "import_spec" => {
                for r in rows {
                    if let Some(ex) = sec.rows.iter_mut().find(|e| e.b == r.b && e.s == r.s) {
                        ex.q += r.q.max(1.0);
                    } else {
                        sec.rows.push(r);
                    }
                }
                if sec.status == "todo" && !sec.rows.is_empty() {
                    sec.status = "wip".into();
                }
            }
            "set_qty" => {
                if let (Some(sk), Some(q)) = (sku, qty) {
                    if let Some(ex) = sec.rows.iter_mut().find(|e| e.s == sk) {
                        ex.q = q.max(1.0);
                    }
                }
            }
            "remove" => {
                if let Some(sk) = sku {
                    sec.rows.retain(|e| e.s != sk);
                }
            }
            _ => {}
        }
        p.revision += 1;
        p.updated_at = now_s;
        let cloned = p.clone();
        g.revision += 1;
        self.persist(&g);
        Some(cloned)
    }

    pub fn add_tkp_comment(
        &self,
        id: &str,
        user: String,
        section_title: String,
        text: String,
    ) -> Option<TkpProject> {
        if text.trim().is_empty() {
            return self.get_tkp(id);
        }
        let mut g = self.data.write().unwrap();
        let now_s = (Self::now_ms() / 1000) as u64;
        let p = g.tkp_projects.iter_mut().find(|x| x.id == id)?;
        p.comments.push(TkpComment {
            user: if user.trim().is_empty() { "Коллега".into() } else { user.trim().to_string() },
            section_title,
            text: text.trim().to_string(),
            ts: now_s,
        });
        p.revision += 1;
        p.updated_at = now_s;
        let cloned = p.clone();
        g.revision += 1;
        self.persist(&g);
        Some(cloned)
    }
}
