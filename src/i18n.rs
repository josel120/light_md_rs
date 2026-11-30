//! Interface texts in English and Spanish. Adding a language means adding one more `Tr` below:
//! the compiler points out any text that is missing.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Es];

    /// The language's name in that language, for the menu.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
        }
    }
}

/// The system's language when light_md speaks it, English otherwise.
pub fn system_lang() -> Lang {
    match sys_locale::get_locale() {
        Some(l) if l.to_lowercase().starts_with("es") => Lang::Es,
        _ => Lang::En,
    }
}

pub fn tr(lang: Lang) -> &'static Tr {
    match lang {
        Lang::En => &EN,
        Lang::Es => &ES,
    }
}

pub struct Tr {
    pub options: &'static str,
    pub new: &'static str,
    pub open: &'static str,
    pub save: &'static str,
    pub save_as: &'static str,
    pub close_tab: &'static str,
    pub export_html: &'static str,
    pub recent: &'static str,
    pub no_recent: &'static str,
    pub clear_recent: &'static str,
    pub quit: &'static str,

    pub format: &'static str,
    pub big_title: &'static str,
    pub subtitle: &'static str,
    pub bold: &'static str,
    pub italic: &'static str,
    pub strikethrough: &'static str,
    pub link: &'static str,
    pub bullet_list: &'static str,
    pub numbered_list: &'static str,
    pub checklist: &'static str,
    pub quote: &'static str,

    pub insert: &'static str,
    pub picture: &'static str,
    pub table: &'static str,
    pub code_block: &'static str,
    pub separator: &'static str,

    pub view: &'static str,
    pub show_buttons: &'static str,
    pub edit: &'static str,
    pub read: &'static str,
    pub outline: &'static str,
    pub distraction_free: &'static str,
    pub sync_scroll: &'static str,
    pub bigger_text: &'static str,
    pub smaller_text: &'static str,
    pub normal_text: &'static str,

    pub theme: &'static str,
    pub theme_system: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub language: &'static str,

    pub help: &'static str,
    pub help_body: &'static str,

    pub find: &'static str,
    pub replace: &'static str,
    pub replace_with: &'static str,
    pub next: &'static str,
    pub previous: &'static str,
    pub match_case: &'static str,
    pub replace_one: &'static str,
    pub replace_all: &'static str,
    pub close: &'static str,
    /// `{n}` is the number of matches.
    pub matches: &'static str,
    pub no_matches: &'static str,
    /// `{n}` is the number of replacements.
    pub replaced: &'static str,

    pub untitled: &'static str,
    pub words: &'static str,
    pub line: &'static str,
    pub unsaved_changes: &'static str,
    pub no_titles: &'static str,

    pub unsaved_title: &'static str,
    /// `{name}` is the document's name.
    pub unsaved_tab: &'static str,
    pub unsaved_quit: &'static str,
    pub dont_save: &'static str,
    pub cancel: &'static str,

    pub link_title: &'static str,
    pub link_prompt: &'static str,
    pub ok: &'static str,

    pub recover_title: &'static str,
    pub recover_body: &'static str,
    pub restore: &'static str,
    pub discard: &'static str,

    pub error: &'static str,
    pub could_not_open: &'static str,
    pub could_not_save: &'static str,
    pub saved: &'static str,
    pub exported: &'static str,

    pub sample_text: &'static str,
    pub sample_link: &'static str,
    pub sample_code: &'static str,
    pub table_template: &'static str,
    pub table_select: &'static str,
    pub markdown_files: &'static str,
    pub html_files: &'static str,
    pub picture_files: &'static str,
}

const HELP_EN: &str = "Write on the left, see the formatted result on the right.
Use the buttons at the top to format: no Markdown required.

Ctrl+Shift+B  Show / hide buttons
Ctrl+E / Ctrl+R  Edit / Read only
F11  Distraction-free (Esc leaves)
Ctrl+Shift+O  Show / hide the outline
Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+Shift+S  New tab / Open / Save / Save as
Ctrl+W / Ctrl+Tab / Ctrl+Shift+Tab  Close / next / previous tab
Ctrl+Shift+E  Export to HTML
Ctrl+Z / Ctrl+Shift+Z  Undo / Redo
Ctrl+B / Ctrl+I / Ctrl+K  Bold / Italic / Link
Ctrl+1 / Ctrl+2  Big title / Subtitle
Ctrl+Shift+8 / 7 / 9 / .  Bullet / Numbered / Checklist / Quote
Ctrl+Shift+P / T / C / L  Picture / Table / Code block / Separator line
Ctrl++ / Ctrl+- / Ctrl+0  Bigger / smaller / normal text (also Ctrl + mouse wheel)
Ctrl+F / Ctrl+H  Find / Replace;  F3 / Shift+F3  Next / previous match
F1  Help

On macOS use Cmd instead of Ctrl.";

const HELP_ES: &str = "Escribe a la izquierda y mira el resultado con formato a la derecha.
Usa los botones de arriba para dar formato: no hace falta saber Markdown.

Ctrl+Shift+B  Mostrar / ocultar botones
Ctrl+E / Ctrl+R  Editar / Solo lectura
F11  Sin distracciones (Esc para salir)
Ctrl+Shift+O  Mostrar / ocultar el esquema
Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+Shift+S  Nueva pestaña / Abrir / Guardar / Guardar como
Ctrl+W / Ctrl+Tab / Ctrl+Shift+Tab  Cerrar / siguiente / anterior pestaña
Ctrl+Shift+E  Exportar a HTML
Ctrl+Z / Ctrl+Shift+Z  Deshacer / Rehacer
Ctrl+B / Ctrl+I / Ctrl+K  Negrita / Cursiva / Enlace
Ctrl+1 / Ctrl+2  Título grande / Subtítulo
Ctrl+Shift+8 / 7 / 9 / .  Viñetas / Numerada / Lista de tareas / Cita
Ctrl+Shift+P / T / C / L  Imagen / Tabla / Bloque de código / Línea separadora
Ctrl++ / Ctrl+- / Ctrl+0  Texto más grande / más pequeño / normal (también Ctrl + rueda del ratón)
Ctrl+F / Ctrl+H  Buscar / Reemplazar;  F3 / Shift+F3  Siguiente / anterior
F1  Ayuda

En macOS usa Cmd en lugar de Ctrl.";

pub static EN: Tr = Tr {
    options: "Options",
    new: "New",
    open: "Open…",
    save: "Save",
    save_as: "Save as…",
    close_tab: "Close tab",
    export_html: "Export to HTML…",
    recent: "Recent",
    no_recent: "No recent documents",
    clear_recent: "Clear the list",
    quit: "Quit",

    format: "Format",
    big_title: "Big title",
    subtitle: "Subtitle",
    bold: "Bold",
    italic: "Italic",
    strikethrough: "Strikethrough",
    link: "Link",
    bullet_list: "Bullet list",
    numbered_list: "Numbered list",
    checklist: "Checklist",
    quote: "Quote",

    insert: "Insert",
    picture: "Picture…",
    table: "Table",
    code_block: "Code block",
    separator: "Separator line",

    view: "View",
    show_buttons: "Show buttons",
    edit: "Edit",
    read: "Read",
    outline: "Outline",
    distraction_free: "Distraction-free",
    sync_scroll: "Sync scrolling",
    bigger_text: "Bigger text",
    smaller_text: "Smaller text",
    normal_text: "Normal text size",

    theme: "Theme",
    theme_system: "System",
    theme_light: "Light",
    theme_dark: "Dark",
    language: "Language",

    help: "Help",
    help_body: HELP_EN,

    find: "Find",
    replace: "Replace",
    replace_with: "Replace with",
    next: "Next",
    previous: "Previous",
    match_case: "Match case",
    replace_one: "Replace",
    replace_all: "Replace all",
    close: "Close",
    matches: "{n} found",
    no_matches: "Not found",
    replaced: "{n} replaced",

    untitled: "Untitled",
    words: "words",
    line: "Line",
    unsaved_changes: "Unsaved changes",
    no_titles: "No titles yet. Lines starting with # appear here.",

    unsaved_title: "Unsaved changes",
    unsaved_tab: "Save the changes to “{name}” before closing?",
    unsaved_quit: "Some documents have unsaved changes. Save them before quitting?",
    dont_save: "Don't save",
    cancel: "Cancel",

    link_title: "Link",
    link_prompt: "Web address:",
    ok: "OK",

    recover_title: "Restore your work?",
    recover_body: "light_md did not close properly last time. It kept a copy of your unsaved changes. Do you want them back?",
    restore: "Restore",
    discard: "Discard",

    error: "Something went wrong",
    could_not_open: "Could not open",
    could_not_save: "Could not save",
    saved: "Saved",
    exported: "Exported",

    sample_text: "text",
    sample_link: "link text",
    sample_code: "code",
    table_template: "| Column 1 | Column 2 |\n| --- | --- |\n| Text | Text |",
    table_select: "Column 1",
    markdown_files: "Markdown",
    html_files: "Web page",
    picture_files: "Pictures",
};

pub static ES: Tr = Tr {
    options: "Opciones",
    new: "Nuevo",
    open: "Abrir…",
    save: "Guardar",
    save_as: "Guardar como…",
    close_tab: "Cerrar pestaña",
    export_html: "Exportar a HTML…",
    recent: "Recientes",
    no_recent: "No hay documentos recientes",
    clear_recent: "Vaciar la lista",
    quit: "Salir",

    format: "Formato",
    big_title: "Título grande",
    subtitle: "Subtítulo",
    bold: "Negrita",
    italic: "Cursiva",
    strikethrough: "Tachado",
    link: "Enlace",
    bullet_list: "Lista con viñetas",
    numbered_list: "Lista numerada",
    checklist: "Lista de tareas",
    quote: "Cita",

    insert: "Insertar",
    picture: "Imagen…",
    table: "Tabla",
    code_block: "Bloque de código",
    separator: "Línea separadora",

    view: "Ver",
    show_buttons: "Mostrar botones",
    edit: "Editar",
    read: "Leer",
    outline: "Esquema",
    distraction_free: "Sin distracciones",
    sync_scroll: "Desplazamiento sincronizado",
    bigger_text: "Texto más grande",
    smaller_text: "Texto más pequeño",
    normal_text: "Tamaño normal",

    theme: "Tema",
    theme_system: "Sistema",
    theme_light: "Claro",
    theme_dark: "Oscuro",
    language: "Idioma",

    help: "Ayuda",
    help_body: HELP_ES,

    find: "Buscar",
    replace: "Reemplazar",
    replace_with: "Reemplazar por",
    next: "Siguiente",
    previous: "Anterior",
    match_case: "Distinguir mayúsculas",
    replace_one: "Reemplazar",
    replace_all: "Reemplazar todo",
    close: "Cerrar",
    matches: "{n} encontrados",
    no_matches: "No encontrado",
    replaced: "{n} reemplazados",

    untitled: "Sin título",
    words: "palabras",
    line: "Línea",
    unsaved_changes: "Cambios sin guardar",
    no_titles: "Aún no hay títulos. Las líneas que empiezan con # aparecen aquí.",

    unsaved_title: "Cambios sin guardar",
    unsaved_tab: "¿Guardar los cambios de “{name}” antes de cerrar?",
    unsaved_quit: "Hay documentos con cambios sin guardar. ¿Guardarlos antes de salir?",
    dont_save: "No guardar",
    cancel: "Cancelar",

    link_title: "Enlace",
    link_prompt: "Dirección web:",
    ok: "Aceptar",

    recover_title: "¿Recuperar tu trabajo?",
    recover_body: "light_md no se cerró bien la última vez. Guardó una copia de tus cambios sin guardar. ¿Quieres recuperarlos?",
    restore: "Recuperar",
    discard: "Descartar",

    error: "Algo salió mal",
    could_not_open: "No se pudo abrir",
    could_not_save: "No se pudo guardar",
    saved: "Guardado",
    exported: "Exportado",

    sample_text: "texto",
    sample_link: "texto del enlace",
    sample_code: "código",
    table_template: "| Columna 1 | Columna 2 |\n| --- | --- |\n| Texto | Texto |",
    table_select: "Columna 1",
    markdown_files: "Markdown",
    html_files: "Página web",
    picture_files: "Imágenes",
};
