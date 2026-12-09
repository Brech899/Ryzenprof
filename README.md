# ryzenprof

**Lightweight RyzenAdj profile manager for Linux.**

RyzenProf is a lightweight profile manager for [RyzenAdj](https://github.com/FlyGoat/RyzenAdj), featuring a system tray interface and a command-line interface (CLI).

Switch between custom power profiles with a single click, keyboard shortcuts, status bars or application launchers.

This project was created using the Sonnet 5.5 AI model.

- **Lightweight:** approximately 2 MB binary.
- **Native:** written in Rust, with no graphical toolkit dependencies.
- **System tray:** quick access to your profiles.
- **CLI:** manage and apply profiles from your terminal.
- **Customizable:** configure power limits, temperature targets and other RyzenAdj parameters.

Linux only.

---

## Features

- System tray icon with a profile selection menu.
- Quick profile switching.
- Create, duplicate, edit, rename and delete profiles.
- CLI support for scripts, keyboard shortcuts and launchers.
- Automatic configuration file generation.
- Detects RyzenAdj and checks privilege configuration.
- Desktop autostart support.
- Lightweight background process.

## Installation

### Option 1: Install from source

Requirements:
- Linux
- [Rust](https://www.rust-lang.org/tools/install) 1.89 or newer.
- Cargo.
- [RyzenAdj](https://github.com/FlyGoat/RyzenAdj) installed and accessible.

Clone the repository and run the installer:

```bash
git clone https://github.com/Brech899/Ryzenprof.git
cd Ryzenprof
./install.sh
```

### Option 2: Install from a release

Download the precompiled Linux x86_64 tarball from the [Releases](../../releases) page.

Extract and run the installer:

```bash
tar xzf ryzenprof-*-linux-x86_64.tar.gz
cd ryzenprof-*/
./install.sh
```

### Installer options

The installer can also be configured through command-line flags:

| Option | Description |
|---|---|
| `--sudoers` | Configure the sudoers rule. |
| `--autostart` | Enable desktop autostart. |
| `--prefix DIR` | Set the installation directory. |
| `--no-sudoers` | Skip sudoers configuration. |
| `--no-autostart` | Skip desktop autostart. |

By default, the installer places the executable in `~/.local/bin`.

### Uninstallation

Run the uninstaller from the project directory:

```bash
./uninstall.sh
```

To also remove your configuration and saved profiles:

```bash
./uninstall.sh --purge
```

Without `--purge`, your profiles and configuration are preserved.

---

## Getting started

After installation, check your environment:

```bash
ryzenprof check
```

This checks whether RyzenAdj is available and whether the configured privilege method works.

Start the system tray:

```bash
ryzenprof tray
```

List available RyzenAdj parameters:

```bash
ryzenprof params
```

The first launch creates:

```text
~/.config/ryzenprof/config.toml
```

It includes three example profiles:

- **Silencioso**
- **Equilibrado**
- **Rendimiento**

These are starting examples, not universal settings. Adjust their values according to your processor, cooling system and hardware limits.

---

## Managing profiles

RyzenProf allows you to manage profiles directly from the terminal.

### Create a profile

```bash
ryzenprof new Juegos stapm_limit=28000 fast_limit=32000 slow_limit=30000 coall=-15
```

### Duplicate a profile

```bash
ryzenprof dup Juegos "Juegos silencioso"
```

### Modify a profile

```bash
ryzenprof set "Juegos silencioso" stapm_limit=15000
```

### Inspect a profile

```bash
ryzenprof show Juegos
```

Displays the exact arguments that will be passed to RyzenAdj.

### Other profile operations

The CLI also supports:

- `rename` — rename a profile.
- `rm` — remove a profile.
- `unset` — remove a parameter from a profile.

---

## Configuration

RyzenProf stores its settings and profiles in:

```text
~/.config/ryzenprof/config.toml
```

Example configuration:

```toml
ryzenadj_path = "ryzenadj"
elevation = "sudo"
notify = true

[[profile]]
name = "Silencioso"
stapm_limit = 8000
tctl_temp = 70
power_saving = true
```

### Configuration options

| Option | Description |
|---|---|
| `ryzenadj_path` | RyzenAdj executable name or absolute path. |
| `elevation` | Privilege method: `sudo`, `pkexec` or `none`. |
| `notify` | Enables desktop notifications through `notify-send`. |

Changes made through the CLI or directly in the TOML file are detected by the tray within approximately 3 seconds.

---

## Keyboard shortcuts and Sway / SwayFX

RyzenProf can be integrated into Sway and SwayFX using keyboard shortcuts.

Add the following to your Sway configuration:

```ini
# Start RyzenProf tray
exec sleep 3 && ~/.local/bin/ryzenprof tray

# Profile shortcuts
bindsym $mod+F1 exec ryzenprof apply Silencioso
bindsym $mod+F2 exec ryzenprof apply Equilibrado
bindsym $mod+F3 exec ryzenprof apply Rendimiento
```

You can also use a launcher such as Fuzzel:

```ini
bindsym $mod+p exec ryzenprof list | fuzzel --dmenu | xargs -r -d '\n' ryzenprof apply
```

### Waybar integration

Add `"tray"` to `modules-right` to display the system tray.

You can optionally display the active profile using a custom module:

```json
"custom/ryzen": {
    "exec": "ryzenprof current",
    "interval": 5
}
```

---

## KDE, GNOME and XFCE

RyzenProf supports desktop autostart through a `.desktop` entry.

Create:

```text
~/.config/autostart/ryzenprof.desktop
```

With the following content:

```ini
[Desktop Entry]
Type=Application
Name=ryzenprof
Exec=ryzenprof tray
```

**GNOME:** requires the *AppIndicator and KStatusNotifierItem Support* extension to display the tray icon.

---

## Permissions and security

RyzenAdj requires root privileges to modify CPU power-management settings.

RyzenProf supports three privilege methods:

| Method | Behavior |
|---|---|
| `sudo` | Executes RyzenAdj using `sudo -n`, without an interactive password prompt. |
| `pkexec` | Requests authentication through a graphical dialog. |
| `none` | Runs without privilege escalation. |

### Configuring sudoers

To generate the required commands:

```bash
ryzenprof sudoers
```

Follow the instructions displayed by the program.

**Security notice:** The NOPASSWD rule grants your user permission to execute RyzenAdj as root without a password. This gives access to CPU control registers and should only be configured on a trusted personal machine.

---

## Notes and limitations

- RyzenAdj compatibility depends on the processor, firmware and available SMU interface.
- Not every Ryzen processor supports every RyzenAdj parameter.
- Example profiles are not optimized for every system. Incorrect power or temperature settings may cause instability or thermal issues.
- Saving configuration changes through the CLI rewrites the TOML file, removing existing comments.
- Error detection is based on heuristics that inspect RyzenAdj output. Errors are reported through desktop notifications and stderr.

---

## Built with

- [Rust](https://www.rust-lang.org/)
- [RyzenAdj](https://github.com/FlyGoat/RyzenAdj)

## License

See the [LICENSE](LICENSE) file for licensing information.
