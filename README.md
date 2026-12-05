# ClearSys

Limpiador de temporales y desinstalador de aplicaciones para **elementary OS** y **Ubuntu**, escrito en Rust.

> Estado: MVP funcional (CLI). Interfaz gráfica planificada para una fase posterior.

## Qué hace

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

## Compilar

```bash
cargo build --release
./target/release/clearsys --help
```

## Uso

```bash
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
- [ ] Fase 4: empaquetado `.deb` y AppImage.
- [ ] Fase 5: GUI nativa GTK4/libadwaita.

## Licencia

MIT.
