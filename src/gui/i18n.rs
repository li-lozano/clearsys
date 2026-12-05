//! Simple i18n layer for ClearSys GUI.
//!
//! Keys are static strings; placeholders like `{n}` or `{bytes}` are filled by
//! the caller with [`std::format!`]. No external crate is used to keep the
//! binary small and dependency-free.

/// Supported UI languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[expect(
    dead_code,
    reason = "Language variants are used via combo_box and Default"
)]
pub enum Language {
    #[default]
    English,
    Spanish,
}

impl Language {
    /// Human readable label shown in the selector.
    pub fn label(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Spanish => "Español",
        }
    }

    /// Locale code (e.g. `en`, `es`).
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Spanish => "es",
        }
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// Translate a static key into the selected language.
pub fn t(key: &'static str, lang: Language) -> &'static str {
    match lang {
        Language::English => en(key),
        Language::Spanish => es(key),
    }
}

/// Replace `{name}`-style placeholders in a translated string.
///
/// Values are converted to strings and substituted into the template.
///
/// # Example
///
/// ```
/// use clearsys::gui::i18n::Language;
/// let s = crate::sub!(i18n::t("items_in_categories", Language::English), "n" => "3", "m" => "2");
/// assert_eq!(s, "3 item(s) in 2 selected categories");
/// ```
#[macro_export]
macro_rules! sub {
    ($text:expr, $($key:expr => $val:expr),* $(,)?) => {{
        let mut s = $text.to_string();
        $(
            s = s.replace(&format!("{{{}}}", $key), &$val);
        )*
        s
    }};
}

/// English strings.
fn en(key: &'static str) -> &'static str {
    match key {
        "app_title" => "ClearSys",
        "tagline" => "Clean. Reclaim. Refresh.",
        "workspace" => "WORKSPACE",
        "clean_up" => "Clean up",
        "applications" => "Applications",
        "system" => "System",
        "settings" => "Settings",
        "light_mode" => "Light mode",
        "dark_mode" => "Dark mode",
        "scan_again" => "Scan again",
        "clean_subtitle" => "Free disk space without breaking your system.",
        "reclaimable" => "RECLAIMABLE",
        "items_in_categories" => "{n} item(s) in {m} selected categories",
        "total_found" => "Total found: {bytes}",
        "status_ready" => "Ready",
        "status_scanning" => "Scanning...",
        "status_cleaning" => "Cleaning...",
        "show_details" => "Show details",
        "delete_selected" => "Delete selected ({n})",
        "confirm_delete_q" => {
            "Permanently delete {bytes} from {n} categories? This cannot be undone."
        }
        "confirm_delete" => "Delete",
        "confirm_cancel" => "Cancel",
        "empty_scanning" => "Scanning disk usage...",
        "empty_no_categories" => "No categories scanned yet. Press \"Scan again\".",
        "bytes_label" => "{bytes}",
        "items_label" => "{n} item(s)",
        "cleaning_selected" => "Cleaning selected categories...",
        "nothing_to_clean" => "Nothing needed cleaning.",
        "freed" => "Freed {bytes}.",
        "apps_header" => "Applications",
        "apps_subtitle" => "Search installed packages and uninstall them safely.",
        "apps_refresh" => "Refresh",
        "apps_search" => "Search by name or description...",
        "filter_all" => "All {n}",
        "filter_apt" => "APT {n}",
        "filter_snap" => "Snap {n}",
        "filter_flatpak" => "Flatpak {n}",
        "remove_config" => "Remove config/data",
        "uninstall_q_simple" => "Uninstall {name} from {mgr}?",
        "uninstall_q_purge" => "Uninstall {name} from {mgr} and remove its data?",
        "uninstall_btn" => "Uninstall",
        "uninstall_cancel" => "Cancel",
        "apps_loading" => "Loading applications...",
        "apps_no_matches" => "No applications match the current filter.",
        "apps_showing" => "Showing first {max} of {total} matches. Narrow the search to see more.",
        "apps_footer" => "{n} package(s) installed · {m} shown",
        "pkg_mgr_ver" => "{mgr} · {ver}",
        "sys_header" => "System",
        "sys_subtitle" => "Distribution, package managers and available helpers.",
        "sys_refresh" => "Refresh",
        "sys_distribution" => "Distribution",
        "sys_name" => "Name",
        "sys_id" => "ID",
        "sys_base" => "Base",
        "sys_running_as" => "Running as",
        "sys_managers" => "Package managers",
        "sys_no_managers" => "No supported package manager detected.",
        "sys_helpers" => "Helpers",
        "sys_available" => "available",
        "sys_missing" => "missing",
        "sys_about" => "About",
        "sys_version" => "Version",
        "sys_license" => "License",
        "sys_cli" => "CLI",
        "sys_cli_value" => "clearsys doctor · list · clean · uninstall",
        "sys_desc" => "Clears temporary data and uninstalls APT, Snap and Flatpak applications.",
        "sys_loading" => "Reading system information...",
        "sys_no_info" => "No system information loaded yet.",
        "settings_header" => "Settings",
        "settings_appearance" => "Appearance",
        "settings_language" => "Language",
        "settings_theme" => "Theme",
        "settings_theme_light" => "Light",
        "settings_theme_dark" => "Dark",
        "settings_save" => "Save changes",
        "settings_saved" => "Settings saved.",
        _ => key,
    }
}

/// Spanish strings.
fn es(key: &'static str) -> &'static str {
    match key {
        "app_title" => "ClearSys",
        "tagline" => "Limpia. Recupera. Refresca.",
        "workspace" => "ESPACIO DE TRABAJO",
        "clean_up" => "Limpiar",
        "applications" => "Aplicaciones",
        "system" => "Sistema",
        "settings" => "Configuración",
        "light_mode" => "Modo claro",
        "dark_mode" => "Modo oscuro",
        "scan_again" => "Volver a escanear",
        "clean_subtitle" => "Libera espacio en disco sin romper tu sistema.",
        "reclaimable" => "RECUPERABLE",
        "items_in_categories" => "{n} elemento(s) en {m} categoría(es) seleccionada(s)",
        "total_found" => "Total encontrado: {bytes}",
        "status_ready" => "Listo",
        "status_scanning" => "Escaneando...",
        "status_cleaning" => "Limpiando...",
        "show_details" => "Mostrar detalles",
        "delete_selected" => "Borrar seleccionado ({n})",
        "confirm_delete_q" => {
            "¿Borrar permanentemente {bytes} de {n} categoría(es)? Esto no se puede deshacer."
        }
        "confirm_delete" => "Borrar",
        "confirm_cancel" => "Cancelar",
        "empty_scanning" => "Analizando uso de disco...",
        "empty_no_categories" => {
            "No hay categorías escaneadas aún. Presiona \"Volver a escanear\"."
        }
        "bytes_label" => "{bytes}",
        "items_label" => "{n} elemento(s)",
        "cleaning_selected" => "Limpiando categoría(es) seleccionada(s)...",
        "nothing_to_clean" => "No hay nada que limpiar.",
        "freed" => "Liberados {bytes}.",
        "apps_header" => "Aplicaciones",
        "apps_subtitle" => "Busca paquetes instalados y desinstálalos de forma segura.",
        "apps_refresh" => "Actualizar",
        "apps_search" => "Busca por nombre o descripción...",
        "filter_all" => "Todo {n}",
        "filter_apt" => "APT {n}",
        "filter_snap" => "Snap {n}",
        "filter_flatpak" => "Flatpak {n}",
        "remove_config" => "Eliminar configuración/datos",
        "uninstall_q_simple" => "¿Desinstalar {name} de {mgr}?",
        "uninstall_q_purge" => "¿Desinstalar {name} de {mgr} y eliminar sus datos?",
        "uninstall_btn" => "Desinstalar",
        "uninstall_cancel" => "Cancelar",
        "apps_loading" => "Cargando aplicaciones...",
        "apps_no_matches" => "No hay aplicaciones que coincidan con el filtro actual.",
        "apps_showing" => {
            "Mostrando los primeros {max} de {total} coincidencias. Reduce la búsqueda para ver más."
        }
        "apps_footer" => "{n} paquete(s) instalado(s) · {m} mostrado(s)",
        "pkg_mgr_ver" => "{mgr} · {ver}",
        "sys_header" => "Sistema",
        "sys_subtitle" => "Distribución, gestores de paquetes y herramientas disponibles.",
        "sys_refresh" => "Actualizar",
        "sys_distribution" => "Distribución",
        "sys_name" => "Nombre",
        "sys_id" => "ID",
        "sys_base" => "Base",
        "sys_running_as" => "Ejecutándose como",
        "sys_managers" => "Gestores de paquetes",
        "sys_no_managers" => "No se detectó ningún gestor de paquetes compatible.",
        "sys_helpers" => "Herramientas",
        "sys_available" => "disponible",
        "sys_missing" => "falta",
        "sys_about" => "Acerca de",
        "sys_version" => "Versión",
        "sys_license" => "Licencia",
        "sys_cli" => "CLI",
        "sys_cli_value" => "clearsys doctor · list · clean · uninstall",
        "sys_desc" => "Limpia datos temporales y desinstala aplicaciones de APT, Snap y Flatpak.",
        "sys_loading" => "Leyendo información del sistema...",
        "sys_no_info" => "No se ha cargado información del sistema aún.",
        "settings_header" => "Configuración",
        "settings_appearance" => "Apariencia",
        "settings_language" => "Idioma",
        "settings_theme" => "Tema",
        "settings_theme_light" => "Claro",
        "settings_theme_dark" => "Oscuro",
        "settings_save" => "Guardar cambios",
        "settings_saved" => "Configuración guardada.",
        _ => key,
    }
}
