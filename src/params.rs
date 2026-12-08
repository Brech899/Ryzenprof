//! Tabla de parámetros soportados. Añadir uno nuevo = añadir una línea.

use crate::profile::Value;

#[derive(Clone, Copy)]
pub enum Kind {
    /// Entero con rango (min, max).
    Int(i64, i64),
    /// Interruptor sin valor (`--power-saving`).
    Flag,
    /// Offset de Curve Optimizer: acepta negativos y los codifica como RyzenAdj espera.
    CoOffset(i64, i64),
}

pub struct Param {
    pub key: &'static str,
    pub flag: &'static str,
    pub unit: &'static str,
    pub kind: Kind,
    pub help: &'static str,
}

macro_rules! int {
    ($k:expr, $f:expr, $u:expr, $min:expr, $max:expr, $h:expr) => {
        Param { key: $k, flag: $f, unit: $u, kind: Kind::Int($min, $max), help: $h }
    };
}
macro_rules! flag {
    ($k:expr, $f:expr, $h:expr) => {
        Param { key: $k, flag: $f, unit: "", kind: Kind::Flag, help: $h }
    };
}

pub const PARAMS: &[Param] = &[
    int!("stapm_limit", "--stapm-limit", "mW", 1_000, 200_000, "Límite de potencia sostenida"),
    int!("fast_limit", "--fast-limit", "mW", 1_000, 200_000, "Límite de potencia en ráfaga (PPT fast)"),
    int!("slow_limit", "--slow-limit", "mW", 1_000, 200_000, "Límite de potencia a medio plazo (PPT slow)"),
    int!("apu_slow_limit", "--apu-slow-limit", "mW", 1_000, 200_000, "Límite de potencia lenta de la APU"),
    int!("stapm_time", "--stapm-time", "s", 0, 3_600, "Constante de tiempo STAPM"),
    int!("slow_time", "--slow-time", "s", 0, 3_600, "Constante de tiempo del límite slow"),
    int!("tctl_temp", "--tctl-temp", "°C", 40, 110, "Temperatura objetivo de la CPU"),
    int!("apu_skin_temp", "--apu-skin-temp", "°C", 20, 100, "Temperatura de piel (APU)"),
    int!("dgpu_skin_temp", "--dgpu-skin-temp", "°C", 20, 100, "Temperatura de piel (dGPU)"),
    int!("skin_temp_power_limit", "--skin-temp-power-limit", "mW", 1_000, 200_000, "Límite de potencia por temperatura de piel"),
    int!("vrm_current", "--vrm-current", "mA", 1_000, 300_000, "Corriente VRM (TDC)"),
    int!("vrmmax_current", "--vrmmax-current", "mA", 1_000, 300_000, "Corriente VRM máxima (EDC)"),
    int!("vrmsoc_current", "--vrmsoc-current", "mA", 1_000, 300_000, "Corriente VRM SoC (TDC)"),
    int!("vrmsocmax_current", "--vrmsocmax-current", "mA", 1_000, 300_000, "Corriente VRM SoC máxima (EDC)"),
    int!("psi0_current", "--psi0-current", "mA", 1_000, 300_000, "Corriente PSI0 VDD"),
    int!("psi0soc_current", "--psi0soc-current", "mA", 1_000, 300_000, "Corriente PSI0 SoC"),
    int!("prochot_deassertion_ramp", "--prochot-deassertion-ramp", "", 0, 1_000, "Rampa de desactivación de PROCHOT"),
    int!("max_gfxclk", "--max-gfxclk", "MHz", 100, 10_000, "Frecuencia máxima de la iGPU"),
    int!("min_gfxclk", "--min-gfxclk", "MHz", 100, 10_000, "Frecuencia mínima de la iGPU"),
    int!("max_socclk_frequency", "--max-socclk-frequency", "MHz", 100, 10_000, "Frecuencia máxima SoC"),
    int!("min_socclk_frequency", "--min-socclk-frequency", "MHz", 100, 10_000, "Frecuencia mínima SoC"),
    int!("max_fclk_frequency", "--max-fclk-frequency", "MHz", 100, 10_000, "Frecuencia máxima Fabric"),
    int!("min_fclk_frequency", "--min-fclk-frequency", "MHz", 100, 10_000, "Frecuencia mínima Fabric"),
    int!("max_vcn", "--max-vcn", "", 0, 10_000, "Máximo VCN (decodificador de vídeo)"),
    int!("min_vcn", "--min-vcn", "", 0, 10_000, "Mínimo VCN"),
    int!("max_lclk", "--max-lclk", "", 0, 10_000, "Máximo LCLK"),
    int!("min_lclk", "--min-lclk", "", 0, 10_000, "Mínimo LCLK"),
    int!("gfx_clk", "--gfx-clk", "MHz", 100, 10_000, "Fija la frecuencia de la iGPU (solo Renoir/Lucienne)"),
    int!("oc_clk", "--oc-clk", "MHz", 500, 8_000, "Frecuencia de overclock (requiere enable_oc)"),
    int!("per_core_oc_clk", "--per-core-oc-clk", "MHz", 500, 8_000, "Overclock por núcleo"),
    int!("oc_volt", "--oc-volt", "VID", 0, 2_000, "Voltaje de overclock (VID)"),
    Param { key: "coall", flag: "--set-coall", unit: "pasos", kind: Kind::CoOffset(-50, 30), help: "Curve Optimizer, todos los núcleos (p. ej. -20)" },
    Param { key: "cogfx", flag: "--set-cogfx", unit: "pasos", kind: Kind::CoOffset(-50, 30), help: "Curve Optimizer de la iGPU (p. ej. -20)" },
    flag!("power_saving", "--power-saving", "Modo de ahorro de energía"),
    flag!("max_performance", "--max-performance", "Modo de máximo rendimiento"),
    flag!("enable_oc", "--enable-oc", "Activa el overclock"),
    flag!("disable_oc", "--disable-oc", "Desactiva el overclock"),
];

/// Acepta `stapm-limit`, `stapm_limit`, `STAPM_LIMIT`.
pub fn normalize(key: &str) -> String {
    key.trim().to_lowercase().replace('-', "_")
}

pub fn find(key: &str) -> Option<&'static Param> {
    let k = normalize(key);
    PARAMS.iter().find(|p| p.key == k)
}

/// Comprueba tipo y rango de un valor.
pub fn validate(key: &str, v: &Value) -> Result<(), String> {
    let p = find(key).ok_or_else(|| format!("parámetro desconocido: '{key}' (usa `ryzenprof params`)"))?;
    match (p.kind, v) {
        (Kind::Flag, Value::Bool(_)) => Ok(()),
        (Kind::Flag, _) => Err(format!("{}: debe ser true o false", p.key)),
        (Kind::Int(min, max) | Kind::CoOffset(min, max), Value::Int(n)) => {
            if (min..=max).contains(n) {
                Ok(())
            } else {
                Err(format!("{}: {n} fuera de rango ({min}..{max} {})", p.key, p.unit))
            }
        }
        (_, Value::Bool(_)) => Err(format!("{}: debe ser un número", p.key)),
    }
}

/// Convierte un valor ya validado en el argumento de línea de comandos.
pub fn to_arg(p: &Param, v: &Value) -> Option<String> {
    match (p.kind, v) {
        (Kind::Flag, Value::Bool(true)) => Some(p.flag.to_string()),
        (Kind::Flag, _) => None,
        (Kind::Int(..), Value::Int(n)) => Some(format!("{}={n}", p.flag)),
        // RyzenAdj codifica los offsets negativos como 0x100000 + n.
        (Kind::CoOffset(..), Value::Int(n)) => {
            let raw = if *n < 0 { 0x10_0000 + n } else { *n };
            Some(format!("{}={raw}", p.flag))
        }
        _ => None,
    }
}
