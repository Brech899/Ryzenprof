//! Ejecución de RyzenAdj: localización, elevación, validación y captura de errores.

use crate::params::{self, Kind, PARAMS};
use crate::profile::{Elevation, Profile, Store, Value};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

pub struct Outcome {
    pub ok: bool,
    /// Salida completa de RyzenAdj (stdout + stderr).
    pub lines: Vec<String>,
    /// Líneas que indican que algún parámetro no se aplicó.
    pub problems: Vec<String>,
}

fn is_exec(p: &Path) -> bool {
    fs::metadata(p).map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
}

/// Resuelve la ruta configurada (absoluta, relativa o buscada en PATH).
pub fn resolve(path: &str) -> Option<PathBuf> {
    if path.contains('/') {
        let p = PathBuf::from(path);
        return is_exec(&p).then(|| fs::canonicalize(&p).unwrap_or(p));
    }
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .map(|d| d.join(path))
        .find(|c| is_exec(c))
        .map(|c| fs::canonicalize(&c).unwrap_or(c))
}

pub fn is_root() -> bool {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines().find(|l| l.starts_with("Uid:")).and_then(|l| l.split_whitespace().nth(2).map(|u| u == "0"))
        })
        .unwrap_or(false)
}

/// Construye los argumentos de RyzenAdj validando el perfil completo.
pub fn build_args(p: &Profile) -> Result<Vec<String>, String> {
    let mut errors = Vec::new();
    for (k, v) in &p.values {
        if let Err(e) = params::validate(k, v) {
            errors.push(e);
        }
    }
    let on = |k: &str| p.values.get(k) == Some(&Value::Bool(true));
    if on("power_saving") && on("max_performance") {
        errors.push("power_saving y max_performance son incompatibles".into());
    }
    if on("enable_oc") && on("disable_oc") {
        errors.push("enable_oc y disable_oc son incompatibles".into());
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    // Orden determinista según la tabla; las claves se normalizan al buscar.
    let mut args = Vec::new();
    for param in PARAMS {
        if let Some((_, v)) = p.values.iter().find(|(k, _)| params::normalize(k) == param.key) {
            if let Some(a) = params::to_arg(param, v) {
                args.push(a);
            }
        }
    }
    if args.is_empty() {
        return Err("el perfil no tiene ningún parámetro".into());
    }
    Ok(args)
}

fn looks_like_problem(line: &str) -> bool {
    let l = line.to_lowercase();
    ["did not work", "fail", "error", "unsupported", "not supported", "rejected", "denied", "not permitted", "required"]
        .iter()
        .any(|w| l.contains(w))
}

/// Aplica un perfil. `Err` = no se pudo ni ejecutar; `Ok(outcome)` puede tener `ok == false`.
pub fn apply(store: &Store, profile: &Profile) -> Result<Outcome, String> {
    let exe = resolve(&store.ryzenadj_path).ok_or_else(|| {
        format!("no se encuentra RyzenAdj ('{}'). Instálalo o fija ryzenadj_path en {}", store.ryzenadj_path, crate::profile::config_path().display())
    })?;
    let args = build_args(profile).map_err(|e| format!("perfil '{}' no válido:\n{e}", profile.name))?;

    let mut cmd = match (store.elevation, is_root()) {
        (Elevation::None, _) | (_, true) => Command::new(&exe),
        (Elevation::Sudo, false) => {
            let mut c = Command::new("sudo");
            c.arg("-n").arg(&exe);
            c
        }
        (Elevation::Pkexec, false) => {
            let mut c = Command::new("pkexec");
            c.arg(&exe);
            c
        }
    };
    cmd.args(&args);
    let out = cmd.output().map_err(|e| format!("no se pudo ejecutar el comando: {e}"))?;

    let mut lines: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .chain(String::from_utf8_lossy(&out.stderr).lines())
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    lines.dedup();

    let mut problems: Vec<String> = lines.iter().filter(|l| looks_like_problem(l)).cloned().collect();
    if !out.status.success() && problems.is_empty() {
        problems.push(format!("RyzenAdj terminó con código {}", out.status.code().map_or("?".into(), |c| c.to_string())));
    }
    if problems.iter().any(|l| l.contains("password is required") || l.contains("a terminal is required")) {
        problems.push("sudo pide contraseña: configura la regla NOPASSWD con `ryzenprof sudoers`".into());
    }
    Ok(Outcome { ok: out.status.success() && problems.is_empty(), lines, problems })
}

pub fn param_help() -> String {
    let mut s = String::new();
    for p in PARAMS {
        let range = match p.kind {
            Kind::Int(a, b) | Kind::CoOffset(a, b) => format!("{a}..{b} {}", p.unit),
            Kind::Flag => "true/false".into(),
        };
        s.push_str(&format!("{:<26} {:<22} {}\n", p.key, range, p.help));
    }
    s
}
