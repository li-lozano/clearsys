# ClearSys

Limpiador de temporales y desinstalador de aplicaciones para **elementary OS** y **Ubuntu**, escrito en Rust.

> **Descargo de responsabilidad:** Este proyecto fue creado con el apoyo de herramientas de inteligencia artificial (IA) para la generación de código, documentación y asistencia en el desarrollo. El autor ha revisado y probado el código, pero se recomienda usarlo bajo tu propia responsabilidad.

> Estado: CLI y GUI funcionales. Paquetes `.deb` y AppImage disponibles en Releases.

[![Donar con PayPal](https://www.paypalobjects.com/es_ES/ES/i/btn/btn_donateCC_LG.gif)](https://www.paypal.com/donate/?business=llozano@outlook.com&no_recurring=0&item_name=Donar+para+un+cafe&currency_code=USD)

## Qué hace

- **Interfaz gráfica** (Iced, Rust puro) con tres secciones:
  - Limpieza: escanea, selecciona categorías y muestra el detalle antes de borrar.
  - Aplicaciones: busca paquetes APT/Snap/Flatpak y los desinstala.
  - Sistema: distro, gestores y helpers detectados.
- **Limpieza segura** de:
  - Temporales del sistema (`/tmp`, `/var/tmp`) con antigüedad mínima.
  - Papelera del usuario.
  - Caché segura del usuario (miniaturas, fuentes, shaders).
  - Caché de paquetes APT.
  - Journal del sistema (`journalctl --vacuum-time`).
  - Revisiones antiguas de Snap (no activas).
  - Runtimes de Flatpak sin usar (delegado a `flatpak uninstall --unused`).
  - Dependencias huérfanas y kernels antiguos (`apt autoremove --purge`).
- **Desinstalación** de aplicaciones en APT, Snap y Flatpak.
- Detección automática de la distro y de los gestores disponibles.

## Seguridad por defecto

- `clean` **no borra nada** sin `--apply`.
- Toda operación destructiva pide confirmación salvo que se use `-y/--yes`.
- Nunca se ejecuta a través de un shell: los comandos se lanzan con `Command` y argumentos explícitos (sin inyección).
- Los nombres de paquete se validan antes de pasarlos a APT/Snap/Flatpak.
- Rutas protegidas (`/`, `/etc`, `/usr`, `/var`, `/home`, ...) se rechazan explícitamente.
- Los temporales se borran solo si superan la antigüedad indicada; se excluyen directorios `systemd-private-*`.
- En Snap solo se eliminan revisiones **deshabilitadas** (nunca la revisión activa).
- En Flatpak el conjunto final lo decide `flatpak uninstall --unused`; el tamaño mostrado es una estimación.
- `autoremove` usa la lógica oficial de APT: puede quitar dependencias huérfanas además de kernels antiguos.
- La GUI no abre una terminal: las operaciones privilegiadas usan `pkexec` (diálogo del sistema) y el resto se ejecuta sin shell.

## Compilar

```bash
cargo build --release
./target/release/clearsys --help
```

La GUI usa Iced (Rust puro), así que no hacen falta headers de GTK ni otras dependencias de desarrollo.

## Uso

```bash
# Abrir la interfaz gráfica (también con `clearsys` sin argumentos)
clearsys gui

# Ver distro, gestores y helpers detectados
clearsys doctor

# Listar aplicaciones (todas o filtradas)
clearsys list
clearsys list --manager flatpak
clearsys list --query firefox

# Ver qué se puede liberar (dry run, no borra nada)
clearsys clean

# Ver exactamente qué ítems se borrarían
clearsys clean --verbose
clearsys clean --only snap,flatpak -v

# Limpiar de verdad (pide confirmación)
clearsys clean --apply

# Solo algunas categorías y con antigüedad personalizada
clearsys clean --only temp,cache --older-than 14 --apply

# Desinstalar (detecta el gestor automáticamente)
clearsys uninstall firefox

# Forzar gestor y purgar datos/configuración
clearsys uninstall org.mozilla.firefox --manager flatpak --purge
clearsys uninstall firefox --manager apt --purge

# Simular una desinstalación
clearsys --dry-run uninstall firefox
```

## Instalación

### Paquete `.deb` (elementary OS, Ubuntu y derivados de Debian)

Descarga el paquete de la sección de releases y instálalo con:

```bash
sudo dpkg -i clearsys_0.4.0_amd64.deb
sudo apt-get install -f  # resuelve dependencias, si hiciera falta
clearsys --help
```

### AppImage (cualquier distribución Linux)

Descarga `ClearSys-0.4.0-x86_64.AppImage`, dale permisos de ejecución y úsalo sin instalar:

```bash
chmod +x ClearSys-0.4.0-x86_64.AppImage
./ClearSys-0.4.0-x86_64.AppImage --help
```

Ambos paquetes incluyen el binario, el lanzador de escritorio y el icono de la aplicación.

## Categorías de limpieza

| ID | Qué limpia |
|---|---|
| `temp` | `/tmp` y `/var/tmp` con antigüedad mínima |
| `trash` | `~/.local/share/Trash` |
| `cache` | `~/.cache/{thumbnails,fontconfig,mesa_shader_cache}` |
| `apt` | `.deb` en `/var/cache/apt/archives` vía `apt-get clean` |
| `autoremove` | Dependencias huérfanas y kernels viejos vía `apt-get autoremove --purge` |
| `journal` | Logs del journal vía `journalctl --vacuum-time` |
| `snap` | Revisiones Snap deshabilitadas (detectadas por diferencia con las activas) |
| `flatpak` | Runtimes Flatpak sin usar (Flatpak decide qué es seguro quitar) |

`clean` detecta automáticamente qué gestores existen y omite las categorías no disponibles.

## Roadmap

- [x] Fase 0: CLI, detección de distro y gestores.
- [x] Fase 1: limpieza segura (temp, trash, cache, apt, journal).
- [x] Fase 2: listado y desinstalación APT/Snap/Flatpak.
- [x] Fase 3: limpieza avanzada (Snap, Flatpak, autoremove/kernels).
- [x] Fase 4: GUI nativa con Iced (limpieza, aplicaciones y sistema).
- [x] Fase 5: empaquetado `.deb` y AppImage.

## Licencia

MIT.
