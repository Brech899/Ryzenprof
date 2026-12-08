mod params;
mod profile;
mod runner;
#[cfg(feature = "tray")]
mod tray;

use profile::{Profile, Store, Value};
use std::{collections::BTreeMap, process::{Command, ExitCode}};

const HELP: &str = "\
ryzenprof — selector de perfiles RyzenAdj

USO
  ryzenprof tray                      Icono de bandeja (un clic = cambiar de perfil)
  ryzenprof list                      Nombres de los perfiles, uno por línea
  ryzenprof current                   Perfil activo
  ryzenprof apply [nombre]            Aplica un perfil (sin nombre: reaplica el activo)
  ryzenprof show <nombre>             Muestra los parámetros de un perfil
  ryzenprof new <nombre> [k=v ...]    Crea un perfil
  ryzenprof set <nombre> k=v ...      Cambia parámetros (k=v) de un perfil
  ryzenprof unset <nombre> k ...      Quita parámetros de un perfil
  ryzenprof dup <origen> <nuevo>      Duplica un perfil
  ryzenprof rename <nombre> <nuevo>   Renombra un perfil
  ryzenprof rm <nombre>               Elimina un perfil
  ryzenprof params                    Parámetros soportados y sus rangos
  ryzenprof edit                      Abre el fichero de configuración
  ryzenprof check                     Comprueba RyzenAdj y los permisos
  ryzenprof sudoers                   Instrucciones para ejecutar sin contraseña
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn join(a: &[String]) -> String {
    a.join(" ")
}

fn parse_kv(items: &[String]) -> Result<BTreeMap<String, Value>, String> {
    let mut m = BTreeMap::new();
    for it in items {
        let (k, v) = it.split_once('=').ok_or_else(|| format!("se esperaba clave=valor, recibido '{it}'"))?;
        let key = params::normalize(k);
        let val = Value::parse(v)?;
        params::validate(&key, &val)?;
        m.insert(key, val);
    }
    Ok(m)
}

/// Aplica y notifica. Compartido por el CLI y la bandeja.
pub fn apply_and_report(store: &Store, name: &str, notify: bool) -> Result<bool, String> {
    let p = store.get(name)?;
    let result = runner::apply(store, p);
    match &result {
        Ok(o) if o.ok => {
            profile::set_current(&p.name);
            if notify {
                notify_user(&format!("Perfil «{}» aplicado", p.name), "", false);
            }
        }
        Ok(o) => {
            let detail = o.problems.join("\n");
            if notify {
                notify_user(&format!("Problemas al aplicar «{}»", p.name), &detail, true);
            }
            // Si se aplicó parcialmente, igualmente es el perfil que intentamos usar.
            profile::set_current(&p.name);
        }
        Err(e) => {
            if notify {
                notify_user(&format!("No se pudo aplicar «{}»", p.name), e, true);
            }
        }
    }
    result.map(|o| {
        for l in &o.lines {
            println!("{l}");
        }
        for l in &o.problems {
            eprintln!("⚠ {l}");
        }
        o.ok
    })
}

pub fn notify_user(title: &str, body: &str, critical: bool) {
    let ok = Command::new("notify-send")
        .args(["-a", "ryzenprof", "-u", if critical { "critical" } else { "low" }, title, body])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok && critical {
        eprintln!("{title}: {body}");
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let cmd = args.first().map(String::as_str).unwrap_or(if cfg!(feature = "tray") { "tray" } else { "help" });
    let rest = if args.is_empty() { &[][..] } else { &args[1..] };

    match cmd {
        "help" | "-h" | "--help" => print!("{HELP}"),

        "tray" => {
            #[cfg(feature = "tray")]
            return tray::run().map(|_| ExitCode::SUCCESS);
            #[cfg(not(feature = "tray"))]
            return Err("compilado sin la característica 'tray'".into());
        }

        "list" => {
            for p in &Store::load()?.profile {
                println!("{}", p.name);
            }
        }

        "current" => match profile::current() {
            Some(n) => println!("{n}"),
            None => return Ok(ExitCode::FAILURE),
        },

        "apply" => {
            let store = Store::load()?;
            let name = if rest.is_empty() {
                profile::current().ok_or("no hay perfil activo; indica un nombre")?
            } else {
                join(rest)
            };
            let ok = apply_and_report(&store, &name, store.notify && !is_tty())?;
            return Ok(if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE });
        }

        "show" => {
            let store = Store::load()?;
            let p = store.get(&join(rest))?;
            println!("[{}]", p.name);
            for (k, v) in &p.values {
                let unit = params::find(k).map(|p| p.unit).unwrap_or("");
                println!("  {k} = {v} {unit}");
            }
            println!("\nryzenadj {}", runner::build_args(p)?.join(" "));
        }

        "new" => {
            let name = rest.first().ok_or("falta el nombre")?.clone();
            let mut store = Store::load()?;
            if store.index_of(&name).is_some() {
                return Err(format!("ya existe el perfil '{name}'"));
            }
            store.profile.push(Profile { name: name.clone(), values: parse_kv(&rest[1..])? });
            store.save()?;
            println!("creado '{name}'");
        }

        "set" => {
            let name = rest.first().ok_or("falta el nombre")?;
            let mut store = Store::load()?;
            let i = store.index_of(name).ok_or_else(|| format!("no existe el perfil '{name}'"))?;
            let mut updated = store.profile[i].clone();
            updated.values.extend(parse_kv(&rest[1..])?);
            runner::build_args(&updated)?; // valida combinaciones incompatibles
            store.profile[i] = updated;
            store.save()?;
        }

        "unset" => {
            let name = rest.first().ok_or("falta el nombre")?;
            let mut store = Store::load()?;
            let i = store.index_of(name).ok_or_else(|| format!("no existe el perfil '{name}'"))?;
            for k in &rest[1..] {
                store.profile[i].values.remove(&params::normalize(k));
            }
            store.save()?;
        }

        "dup" => {
            let [src, new] = rest else { return Err("uso: dup <origen> <nuevo>".into()) };
            let mut store = Store::load()?;
            let mut p = store.get(src)?.clone();
            if store.index_of(new).is_some() {
                return Err(format!("ya existe el perfil '{new}'"));
            }
            p.name = new.clone();
            store.profile.push(p);
            store.save()?;
        }

        "rename" => {
            let [old, new] = rest else { return Err("uso: rename <nombre> <nuevo>".into()) };
            let mut store = Store::load()?;
            let i = store.index_of(old).ok_or_else(|| format!("no existe el perfil '{old}'"))?;
            if store.index_of(new).is_some_and(|j| j != i) {
                return Err(format!("ya existe el perfil '{new}'"));
            }
            let was_current = profile::current().is_some_and(|c| c.eq_ignore_ascii_case(&store.profile[i].name));
            store.profile[i].name = new.clone();
            store.save()?;
            if was_current {
                profile::set_current(new);
            }
        }

        "rm" => {
            let name = join(rest);
            let mut store = Store::load()?;
            let i = store.index_of(&name).ok_or_else(|| format!("no existe el perfil '{name}'"))?;
            store.profile.remove(i);
            store.save()?;
        }

        "params" => print!("{}", runner::param_help()),

        "edit" => {
            Store::load()?; // crea el fichero si no existe
            let path = profile::config_path();
            let editor = std::env::var("VISUAL").or_else(|_| std::env::var("EDITOR")).unwrap_or_else(|_| "xdg-open".into());
            Command::new(&editor).arg(&path).status().map_err(|e| format!("{editor}: {e}"))?;
        }

        "check" => return check(),
        "sudoers" => sudoers()?,

        other => return Err(format!("comando desconocido: '{other}' (ryzenprof help)")),
    }
    Ok(ExitCode::SUCCESS)
}

fn is_tty() -> bool {
    // Sin dependencias: si stdout es un terminal, /proc/self/fd/1 apunta a /dev/pts/*
    std::fs::read_link("/proc/self/fd/1").map(|p| p.starts_with("/dev/pts") || p.starts_with("/dev/tty")).unwrap_or(false)
}

fn check() -> Result<ExitCode, String> {
    let store = Store::load()?;
    let mut ok = true;
    println!("configuración : {}", profile::config_path().display());
    println!("perfiles      : {}", store.profile.len());
    match runner::resolve(&store.ryzenadj_path) {
        Some(p) => println!("ryzenadj      : {} ✓", p.display()),
        None => {
            println!("ryzenadj      : '{}' no encontrado ✗", store.ryzenadj_path);
            ok = false;
        }
    }
    println!("elevación     : {:?}{}", store.elevation, if runner::is_root() { " (ya eres root)" } else { "" });
    if store.elevation == profile::Elevation::Sudo && !runner::is_root() {
        if let Some(exe) = runner::resolve(&store.ryzenadj_path) {
            let st = Command::new("sudo").args(["-n", "-l"]).arg(&exe).output().map(|o| o.status.success()).unwrap_or(false);
            println!("sudo sin clave: {}", if st { "✓" } else { "✗ (ejecuta `ryzenprof sudoers`)" });
            ok &= st;
        }
    }
    for p in &store.profile {
        if let Err(e) = runner::build_args(p) {
            println!("perfil '{}' no válido: {e}", p.name);
            ok = false;
        }
    }
    Ok(if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

fn sudoers() -> Result<(), String> {
    let store = Store::load()?;
    let exe = runner::resolve(&store.ryzenadj_path).ok_or("RyzenAdj no encontrado; fija ryzenadj_path primero")?;
    let user = std::env::var("USER").map_err(|_| "no se pudo determinar el usuario")?;
    println!("Ejecuta esto una vez para permitir que '{user}' lance RyzenAdj sin contraseña:\n");
    println!("  echo '{user} ALL=(root) NOPASSWD: {}' | sudo tee /etc/sudoers.d/ryzenprof", exe.display());
    println!("  sudo chmod 440 /etc/sudoers.d/ryzenprof");
    println!("  sudo visudo -c\n");
    println!("Ojo: RyzenAdj escribe en registros de la CPU. Esta regla da a tu usuario");
    println!("ese poder sin contraseña; úsala solo en un equipo personal.");
    println!("Alternativa: pon `elevation = \"pkexec\"` en la configuración (pide contraseña con un diálogo).");
    Ok(())
}
