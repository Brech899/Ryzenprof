//! Icono de bandeja (StatusNotifierItem): funciona en KDE, GNOME (con extensión AppIndicator),
//! XFCE, Cinnamon y en barras de sway como waybar, yambar, etc.

use crate::profile::{self, Store};
use ksni::{
    blocking::TrayMethods,
    menu::{MenuItem, RadioGroup, RadioItem, StandardItem},
    Icon, ToolTip, Tray,
};
use std::{process::Command, thread, time::Duration};

struct RyzenTray {
    store: Store,
    active: Option<usize>,
}

impl RyzenTray {
    fn reload(&mut self) {
        if let Ok(s) = Store::load() {
            self.store = s;
        }
        self.active = profile::current().and_then(|c| self.store.index_of(&c));
    }

    fn apply(&mut self, idx: usize) {
        if let Some(p) = self.store.profile.get(idx) {
            let name = p.name.clone();
            let _ = crate::apply_and_report(&self.store, &name, self.store.notify);
        }
        self.active = profile::current().and_then(|c| self.store.index_of(&c));
    }

    fn active_name(&self) -> &str {
        self.active.map(|i| self.store.profile[i].name.as_str()).unwrap_or("ninguno")
    }
}

impl Tray for RyzenTray {
    // Clic izquierdo abre directamente el menú: un clic para ver, otro para elegir.
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "ryzenprof".into()
    }

    fn title(&self) -> String {
        format!("RyzenAdj: {}", self.active_name())
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![chip_icon(self.active.map(|i| self.store.profile[i].name.as_str()))]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "RyzenAdj".into(),
            description: format!("Perfil activo: {}", self.active_name()),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items: Vec<MenuItem<Self>> = Vec::new();

        if self.store.profile.is_empty() {
            items.push(StandardItem { label: "(no hay perfiles)".into(), enabled: false, ..Default::default() }.into());
        } else {
            items.push(
                RadioGroup {
                    selected: self.active.unwrap_or(usize::MAX),
                    select: Box::new(|this: &mut Self, idx| this.apply(idx)),
                    options: self
                        .store
                        .profile
                        .iter()
                        .map(|p| RadioItem { label: p.name.clone(), ..Default::default() })
                        .collect(),
                }
                .into(),
            );
        }

        items.push(MenuItem::Separator);
        items.push(
            StandardItem {
                label: "Reaplicar perfil".into(),
                icon_name: "view-refresh".into(),
                enabled: self.active.is_some(),
                activate: Box::new(|this: &mut Self| {
                    if let Some(i) = this.active {
                        this.apply(i);
                    }
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Editar perfiles…".into(),
                icon_name: "document-edit".into(),
                activate: Box::new(|_| {
                    let _ = Command::new("xdg-open").arg(profile::config_path()).spawn();
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Salir".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        );
        items
    }
}

/// Icono de chip de 32×32 generado en código (sin depender del tema de iconos).
/// El color cambia según el perfil activo, así se distingue de un vistazo.
fn chip_icon(name: Option<&str>) -> Icon {
    const N: usize = 32;
    let (r, g, b) = match name {
        Some(n) => {
            let h = n.bytes().fold(7u32, |a, c| a.wrapping_mul(31).wrapping_add(c as u32)) % 360;
            hsv(h as f32, 0.65, 0.95)
        }
        None => (150, 150, 150),
    };
    let mut px = vec![0u8; N * N * 4];
    let mut put = |x: usize, y: usize, c: (u8, u8, u8)| {
        let o = (y * N + x) * 4;
        px[o..o + 4].copy_from_slice(&[255, c.0, c.1, c.2]);
    };
    let dark = (r / 2, g / 2, b / 2);
    let light = (r / 2 + 128, g / 2 + 128, b / 2 + 128);
    for y in 7..25 {
        for x in 7..25 {
            put(x, y, if (11..21).contains(&x) && (11..21).contains(&y) { light } else { (r, g, b) });
        }
    }
    for p in [10usize, 15, 20] {
        for t in 0..4 {
            for w in 0..2 {
                put(p + w, 3 + t, dark);
                put(p + w, 25 + t, dark);
                put(3 + t, p + w, dark);
                put(25 + t, p + w, dark);
            }
        }
    }
    Icon { width: N as i32, height: N as i32, data: px }
}

fn hsv(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}

pub fn run() -> Result<(), String> {
    let store = Store::load()?;
    let active = profile::current().and_then(|c| store.index_of(&c));
    let handle = RyzenTray { store, active }
        .spawn()
        .map_err(|e| format!("no se pudo registrar el icono en D-Bus: {e}"))?;

    // Detecta cambios hechos desde el CLI o editando el TOML (2 llamadas stat cada 3 s).
    let mut last = profile::stamp();
    loop {
        thread::sleep(Duration::from_secs(3));
        let now = profile::stamp();
        if now != last {
            last = now;
            if handle.update(|t| t.reload()).is_none() {
                return Err("el servicio de la bandeja se cerró".into());
            }
        }
    }
}
