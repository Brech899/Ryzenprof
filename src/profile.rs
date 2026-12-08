//! Modelo de perfiles y almacenamiento en TOML.

use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt, fs, path::PathBuf};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Int(i64),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Bool(b) => write!(f, "{b}"),
            Value::Int(n) => write!(f, "{n}"),
        }
    }
}

impl Value {
    pub fn parse(s: &str) -> Result<Value, String> {
        match s.trim() {
            "true" | "on" | "yes" => Ok(Value::Bool(true)),
            "false" | "off" | "no" => Ok(Value::Bool(false)),
            t => t.parse::<i64>().map(Value::Int).map_err(|_| format!("valor no válido: '{s}'")),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Profile {
    pub name: String,
    #[serde(flatten)]
    pub values: BTreeMap<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Elevation {
    /// `sudo -n` (necesita una regla NOPASSWD, ver `ryzenprof sudoers`).
    #[default]
    Sudo,
    /// `pkexec` (pide contraseña con un diálogo gráfico).
    Pkexec,
    /// Sin elevación (si ya eres root).
    None,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Store {
    #[serde(default = "default_path")]
    pub ryzenadj_path: String,
    #[serde(default)]
    pub elevation: Elevation,
    #[serde(default = "yes")]
    pub notify: bool,
    #[serde(default)]
    pub profile: Vec<Profile>,
}

fn default_path() -> String {
    "ryzenadj".into()
}
fn yes() -> bool {
    true
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    match std::env::var_os(var) {
        Some(p) if !p.is_empty() => PathBuf::from(p),
        _ => home().join(fallback),
    }
}

pub fn config_path() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("ryzenprof").join("config.toml")
}

fn state_path() -> PathBuf {
    xdg("XDG_STATE_HOME", ".local/state").join("ryzenprof").join("current")
}

fn vals(pairs: &[(&str, Value)]) -> BTreeMap<String, Value> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

impl Store {
    fn defaults() -> Store {
        use Value::{Bool, Int};
        // Valores de ejemplo conservadores: ajústalos a tu equipo.
        Store {
            ryzenadj_path: default_path(),
            elevation: Elevation::Sudo,
            notify: true,
            profile: vec![
                Profile {
                    name: "Silencioso".into(),
                    values: vals(&[
                        ("stapm_limit", Int(8_000)),
                        ("fast_limit", Int(10_000)),
                        ("slow_limit", Int(8_000)),
                        ("tctl_temp", Int(70)),
                        ("power_saving", Bool(true)),
                    ]),
                },
                Profile {
                    name: "Equilibrado".into(),
                    values: vals(&[
                        ("stapm_limit", Int(15_000)),
                        ("fast_limit", Int(20_000)),
                        ("slow_limit", Int(15_000)),
                        ("tctl_temp", Int(85)),
                    ]),
                },
                Profile {
                    name: "Rendimiento".into(),
                    values: vals(&[
                        ("stapm_limit", Int(25_000)),
                        ("fast_limit", Int(30_000)),
                        ("slow_limit", Int(28_000)),
                        ("tctl_temp", Int(95)),
                        ("max_performance", Bool(true)),
                    ]),
                },
            ],
        }
    }

    /// Carga la configuración; si no existe, crea una con perfiles de ejemplo.
    pub fn load() -> Result<Store, String> {
        let path = config_path();
        match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let s = Store::defaults();
                s.save()?;
                Ok(s)
            }
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Guardado atómico (escribe a un temporal y renombra).
    pub fn save(&self) -> Result<(), String> {
        let path = config_path();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, text).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        let n = name.trim().to_lowercase();
        self.profile.iter().position(|p| p.name.to_lowercase() == n)
    }

    pub fn get(&self, name: &str) -> Result<&Profile, String> {
        self.index_of(name).map(|i| &self.profile[i]).ok_or_else(|| format!("no existe el perfil '{name}'"))
    }
}

pub fn current() -> Option<String> {
    fs::read_to_string(state_path()).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn set_current(name: &str) {
    let path = state_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(path, name);
}

/// Marca temporal de los ficheros (para que la bandeja detecte cambios hechos desde el CLI).
pub fn stamp() -> (Option<std::time::SystemTime>, Option<std::time::SystemTime>) {
    let m = |p: PathBuf| fs::metadata(p).and_then(|m| m.modified()).ok();
    (m(config_path()), m(state_path()))
}
