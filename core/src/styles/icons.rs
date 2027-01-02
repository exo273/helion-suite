// Stable Spanish command IDs. Captions come from the application's locale.
use super::*;
pub(super) fn symbol(key: &str) -> Option<&'static str> {
    Some(match key {
        "Pegar" => "@paste",
        "Copiar" | "Duplicar" | "Duplicar hoja" | "Duplicar diapositiva" => "edit-copy",
        "Cortar" => "edit-cut",
        "Nuevo" => "document-new",
        "Abrir" => "document-open",
        "Recientes" => "document-open-recent",
        "Guardar" => "document-save",
        "Guardar como" => "document-save-as",
        "Imprimir" => "document-print",
        "Exportar" | "Exportar CSV" => "document-send",
        "Exportar PDF" => "=PDF",
        "ODF híbrido" => "=ODF",
        "ODF estricto · Solo imagen" => "image-x-generic",
        "Ayuda" => "help-browser",
        "Cerrar" => "window-close",
        "Bienvenida" => "go-home",
        "Plantillas" | "Plantilla" | "Abrir plantilla" => "folder-templates",
        "Guardar plantilla" => "folder-new",
        "Recuperar" | "Restablecer diseño" => "document-revert",
        "Historial" | "Versiones" => "document-open-recent",
        "Reemplazar" | "Buscar y reemplazar" => "edit-find-replace",
        "Buscar" => "edit-find",
        "Seleccionar todo" => "edit-select-all",
        "Imagen" => "@photo",
        "Forma" => "@shape",
        "Tabla" => "@grid",
        "Gráfico" => "@chart",
        "Texto" | "Cuadro de texto" => "@text",
        "Salto de página" => "@break",
        "Editar objeto" | "Editar" | "Editar nota o cita" | "Renombrar hoja" => "document-edit",
        "Pie de imagen" => "media-view-subtitles",
        "Encabezado y pie" => "@header",
        "Pie de página" => "@footer",
        "Número de página" | "Número" => "=#",
        "Fecha" => "x-office-calendar",
        "Símbolos" => "accessories-character-map",
        "Estilo" | "Estilos" | "Temas" => "@palette",
        "Info" => "dialog-information",
        "Formato" => "format-text-rich",
        "Insertar" => "list-add",
        "Nueva diapositiva" => "@slide",
        "Nueva hoja" => "@sheet",
        "Normal" => "=Aa",
        "Título 1" => "=H1",
        "Título 2" => "=H2",
        "Título 3" => "=H3",
        "Multinivel" => "format-indent-more",
        "Quitar resaltado" => "edit-clear",
        "Sección" => "view-paged",
        "Columnas" => "@columns",
        "Párrafo" | "Marcas ¶" => "=¶",
        "Orientación" => "object-rotate-right",
        "Márgenes" => "@margin",
        "Personalizar" | "Personalizado" | "Propiedades" => "document-properties",
        "Menos sangría" => "format-indent-less",
        "Más sangría" => "format-indent-more",
        "Interlineado" => "@spacing",
        "Estilos de tabla" => "@banded",
        "Opciones de fila" | "Filas" | "Primera fila" => "@row",
        "Columnas de tabla" | "Primera columna" => "@col",
        "Combinar" => "@merge",
        "Separar" | "Dividir" => "@split",
        "Distribuir" | "Distribuir H" | "Ancho" | "Ajustar ancho" => "=↔",
        "Distribuir V" | "Alto" => "=↕",
        "Convertir en texto" => "text-x-generic",
        "Esquema" | "Lista" => "view-list-bullet",
        "Índice" => "view-list-ordered",
        "Actualizar · F9" | "Actualizar resumen" | "Recalcular" => "view-refresh",
        "Marcador" => "bookmark-new",
        "Referencia cruzada" => "go-jump",
        "Numerar pie" => "=№",
        "Nota al pie" => "=a¹",
        "Nota al final" => "=aⁿ",
        "Cita" => "=❞",
        "Bibliografía" => "accessories-dictionary",
        "Comentar" | "Comentario" => "chat-message-new",
        "Comentarios" => "mail-unread",
        "Control de cambios" => "changes-allow",
        "Cambios" => "document-properties",
        "Comparar vistas" => "view-dual",
        "Autor" => "avatar-default",
        "Ortografía" => "tools-check-spelling",
        "Pegar sin formato" => "format-text-plaintext",
        "Recuento" => "=123",
        "Deshacer" => "edit-undo",
        "Rehacer" => "edit-redo",
        "Regla" | "Reglas" => "@ruler",
        "Páginas" => "view-continuous",
        "Página completa" => "zoom-fit-best",
        "100 %" => "zoom-original",
        "Acercar" => "zoom-in",
        "Alejar" => "zoom-out",
        "Idioma de la interfaz" | "Idioma" => "preferences-desktop-locale",
        "Claro" => "weather-clear",
        "Oscuro" => "weather-clear-night",
        "Sistema" => "preferences-desktop-appearance",
        "Conector" => "@connector",
        "Mermaid" => "@tree",
        "Pizarrón" => "x-office-drawing",
        "TeX" => "=√x",
        "Audio y vídeo" => "camera-video",
        "Pausar / reanudar" => "media-playback-pause",
        "Materiales y 3D" => "@cube",
        "Sin relleno" => "=∅",
        "Degradado" => "@gradient",
        "Borde" | "Celda" => "@border",
        "Punteado" => "=···",
        "Sombra" => "@shadow",
        "Recortar" => "@crop",
        "Recorte circular" => "=◯",
        "Comprimir imágenes" => "view-restore",
        "Tachado" => "format-text-strikethrough",
        "Superíndice" => "=x²",
        "Subíndice" => "=x₂",
        "Autoajuste" => "view-wrapped",
        "Capas" => "@layers",
        "Subir" => "go-up",
        "Bajar" => "go-down",
        "Al frente" => "go-top",
        "Al fondo" => "go-bottom",
        "Bloquear" | "Inmovilizar" => "changes-prevent",
        "Agrupar" => "@group",
        "Desagrupar" => "@ungroup",
        "Alinear" => "format-justify-left",
        "Patrón" => "x-office-presentation",
        "Cambiar diseño" => "@layout",
        "Independiente" => "window-new",
        "Atajos de teclado" => "input-keyboard",
        "Paleta" => "@palette",
        "Acento" => "color-select",
        "Fondo" => "preferences-desktop-wallpaper",
        "16∶9" => "=16:9",
        "16∶10" => "=16:10",
        "4∶3" => "=4:3",
        "Logo" => "starred",
        "Fuente maestra" => "preferences-desktop-font",
        "Numeración" => "view-list-ordered",
        "Duración" | "Ensayar tiempos" => "alarm",
        "Aplicar a todas" => "object-select",
        "Desde aquí" => "media-playback-start",
        "Panel de animación" => "view-list",
        "Vista previa" => "view-reveal",
        "Al hacer clic" => "input-mouse",
        "Con la anterior" => "media-playlist-repeat",
        "Después de la anterior" => "media-skip-forward",
        "Desde el principio" => "display-projector",
        "Vista del presentador" => "x-office-presentation",
        "Pantallas" => "preferences-desktop-display",
        "Ocultar" => "view-conceal",
        "Clasificador" => "view-grid",
        "Cuadrícula" => "@grid",
        "Guías" => "@margin",
        "+ Fila" | "Insertar fila" => "@row+",
        "− Fila" => "@row-",
        "+ Columna" | "Insertar columna" => "@col+",
        "− Columna" => "@col-",
        "Condicional" => "@heat",
        "%" => "=%",
        "Moneda" => "=$",
        "Autosuma" => "=Σ",
        "Funciones" => "=ƒx",
        "Tabla dinámica" => "@pivot",
        "Gráfico dinámico" => "@chart",
        "Promedio" => "=x̄",
        "Contar" => "=123",
        "Máximo" => "go-top",
        "Mínimo" => "go-bottom",
        "Revisar cálculos" => "accessories-calculator",
        "Separadores" => "=1,2",
        "Macros" => "system-run",
        "Segmentación" => "@banded",
        "Escala de tiempo" => "x-office-calendar",
        "Ordenar" => "view-sort-ascending",
        "Filtro" => "@filter",
        "Quitar filtros" => "@unfilter",
        "Validación" | "Compatibilidad" => "object-select",
        "Rellenar abajo" => "go-down",
        "Rellenar derecha" => "go-next",
        "Borrar" => "edit-delete",
        "Borrar formato" => "edit-clear-all",
        "General" => "=Aa",
        "Liberar" => "changes-allow",
        "Ir a" => "go-jump",
        "Eliminar" | "Eliminar hoja" => "user-trash",
        "Área de impresión" => "document-print-preview",
        "Quitar área" => "edit-clear",
        "Presupuesto de ejemplo" => "accessories-calculator",
        "Pedidos de ejemplo" => "x-office-spreadsheet",
        "Panel de ventas" => "@chart",
        _ => return None,
    })
}

pub(super) fn widget(symbol: &str, owner: &gtk::Button) -> gtk::Widget {
    sized(symbol, owner, 24)
}

pub(super) fn sized(symbol: &str, owner: &gtk::Button, size: i32) -> gtk::Widget {
    if let Some(text) = symbol.strip_prefix('=') {
        let l = gtk::Label::new(Some(text));
        l.add_css_class(if text.chars().count() > 2 {
            "ribbon-small-type"
        } else {
            "ribbon-type"
        });
        return l.upcast();
    }
    let name = format!("{symbol}-symbolic");
    if !symbol.starts_with(['@', '='])
        && gtk::IconTheme::for_display(&owner.display()).has_icon(&name)
    {
        return gtk::Image::from_icon_name(&name).upcast();
    }
    let area = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .build();
    let symbol = symbol.to_owned();
    area.set_draw_func(move |area, c, w, h| {
        c.translate(f64::from(w - size) / 2., f64::from(h - size) / 2.);
        let scale = f64::from(size) / 24.;
        c.scale(scale, scale);
        let color = area.color();
        let ink = |a: f64| {
            c.set_source_rgba(
                color.red().into(),
                color.green().into(),
                color.blue().into(),
                a,
            )
        };
        ink(1.);
        c.set_line_cap(gtk::cairo::LineCap::Round);
        c.set_line_join(gtk::cairo::LineJoin::Round);
        c.set_line_width(1.7);
        let line = |points: &[(i32, i32)]| {
            for &(x, y) in points {
                c.line_to(x.into(), y.into())
            }
            let _ = c.stroke();
        };
        let rect = |x: i32, y: i32, w: i32, h: i32, a: f64| {
            c.rectangle(x.into(), y.into(), w.into(), h.into());
            if a > 0. {
                ink(a);
                let _ = c.fill();
                ink(1.)
            } else {
                let _ = c.stroke();
            }
        };
        let dot = |x: i32, y: i32, r: f64| {
            c.arc(x.into(), y.into(), r, 0., std::f64::consts::TAU);
            let _ = c.fill();
        };
        match symbol.as_str() {
            "@grid" | "@sheet" | "@pivot" | "@banded" | "@row" | "@col" | "@row+" | "@row-"
            | "@col+" | "@col-" | "@heat" => {
                let k = symbol.as_str();
                rect(3, 4, 18, 16, 0.);
                if k.starts_with("@col") {
                    rect(3, 4, 6, 16, 0.38)
                } else {
                    rect(3, 4, 18, 5, 0.32)
                }
                if k == "@banded" {
                    rect(3, 14, 18, 6, 0.25)
                }
                if k == "@sheet" {
                    line(&[(6, 9), (17, 9)]);
                    line(&[(6, 13), (11, 13)]);
                } else {
                    line(&[(3, 9), (21, 9)]);
                    line(&[(3, 14), (21, 14)]);
                    for x in [9, 15] {
                        line(&[(x, if k == "@banded" { 9 } else { 4 }), (x, 20)])
                    }
                }
                if k.starts_with("@row") || k.starts_with("@col") {
                    c.set_source_rgba(0.98, 0.63, 0.14, 0.9);
                    if k.starts_with("@row") {
                        c.rectangle(4., 5., 16., 3.);
                    } else {
                        c.rectangle(4., 5., 4., 14.);
                    }
                    let _ = c.fill();
                    ink(1.);
                }
                if k == "@heat" {
                    rect(4, 10, 4, 3, 0.9);
                    rect(10, 15, 4, 4, 0.55);
                    rect(16, 10, 4, 3, 0.4)
                }
                if k == "@pivot" {
                    rect(3, 9, 6, 11, 0.5);
                    rect(9, 14, 12, 6, 0.5)
                }
                if k.ends_with(['+', '-']) || k == "@sheet" {
                    c.set_source_rgb(0.13, 0.57, 0.38);
                    if k.ends_with('-') {
                        c.set_source_rgb(0.84, 0.25, 0.22)
                    }
                    dot(18, 17, 6.);
                    c.set_source_rgb(1., 1., 1.);
                    line(&[(15, 17), (21, 17)]);
                    if !k.ends_with('-') {
                        line(&[(18, 14), (18, 20)])
                    }
                }
            }
            "@paste" => {
                rect(4, 5, 16, 16, 0.);
                rect(8, 2, 8, 5, 1.);
                line(&[(8, 11), (16, 11)]);
                line(&[(8, 15), (14, 15)]);
            }
            "@photo" => {
                rect(2, 4, 20, 16, 0.);
                line(&[(3, 17), (9, 11), (15, 17), (18, 14), (22, 18)]);
                c.set_source_rgb(0.96, 0.61, 0.14);
                dot(16, 9, 2.4);
            }
            "@chart" => {
                rect(2, 12, 5, 9, 0.55);
                rect(10, 3, 5, 18, 1.);
                c.set_source_rgb(0.94, 0.56, 0.13);
                c.rectangle(18., 8., 5., 13.);
                let _ = c.fill();
            }
            "@shape" => {
                rect(3, 3, 13, 13, 0.2);
                rect(3, 3, 13, 13, 0.);
                c.set_source_rgb(0.95, 0.57, 0.19);
                dot(16, 16, 6.);
            }
            "@text" => {
                rect(2, 4, 20, 16, 0.);
                line(&[(7, 9), (7, 8), (17, 8), (17, 9)]);
                line(&[(12, 8), (12, 16)]);
                line(&[(10, 16), (14, 16)])
            }
            "@slide" | "@layout" => {
                rect(2, 4, 20, 15, 0.);
                rect(5, 7, 14, 2, 0.85);
                rect(5, 11, 6, 5, 0.32);
                if symbol == "@layout" {
                    rect(13, 11, 6, 5, 0.42)
                } else {
                    dot(18, 17, 6.);
                    c.set_source_rgb(1., 1., 1.);
                    line(&[(15, 17), (21, 17)]);
                    line(&[(18, 14), (18, 20)])
                }
            }
            "@tree" => {
                rect(8, 2, 8, 6, 0.);
                line(&[(12, 8), (12, 12)]);
                line(&[(5, 16), (5, 12), (19, 12), (19, 16)]);
                for x in [1, 15] {
                    rect(x, 16, 8, 6, 0.8)
                }
            }
            "@connector" => {
                dot(4, 5, 3.);
                dot(20, 19, 3.);
                line(&[(4, 5), (12, 5), (12, 19), (20, 19)])
            }
            "@palette" => {
                for (x, y, r, g, b) in [
                    (7, 7, 0.22, 0.53, 0.97),
                    (17, 7, 0.96, 0.61, 0.14),
                    (7, 17, 0.15, 0.69, 0.49),
                    (17, 17, 0.85, 0.36, 0.54),
                ] {
                    c.set_source_rgb(r, g, b);
                    dot(x, y, 4.4)
                }
            }
            "@cube" => {
                line(&[
                    (12, 2),
                    (22, 7),
                    (22, 17),
                    (12, 22),
                    (2, 17),
                    (2, 7),
                    (12, 2),
                ]);
                line(&[(2, 7), (12, 12), (22, 7)]);
                line(&[(12, 12), (12, 22)]);
                ink(0.32);
                c.move_to(12., 12.);
                for (x, y) in [(22., 7.), (22., 17.), (12., 22.)] {
                    c.line_to(x, y)
                }
                let _ = c.fill();
            }
            "@filter" | "@unfilter" => {
                line(&[
                    (2, 4),
                    (22, 4),
                    (14, 13),
                    (14, 19),
                    (10, 21),
                    (10, 13),
                    (2, 4),
                ]);
                if symbol == "@unfilter" {
                    c.set_source_rgb(0.86, 0.24, 0.21);
                    line(&[(3, 2), (22, 21)])
                }
            }
            "@merge" | "@split" => {
                rect(2, 5, 20, 14, 0.);
                if symbol == "@split" {
                    line(&[(12, 5), (12, 19)])
                }
                for dir in [-1, 1] {
                    let a = if symbol == "@merge" { -dir } else { dir };
                    let x = 12 + dir * 5 + a * 2;
                    line(&[(x - 3 * a, 9), (x, 12), (x - 3 * a, 15)])
                }
            }
            "@layers" => {
                line(&[(2, 7), (12, 2), (22, 7), (12, 12), (2, 7)]);
                for y in [12, 17] {
                    line(&[(2, y), (12, y + 5), (22, y)])
                }
            }
            "@border" | "@shadow" | "@gradient" | "@group" | "@ungroup" => match symbol.as_str() {
                "@shadow" => {
                    rect(7, 7, 15, 15, 0.25);
                    rect(2, 2, 15, 15, 0.)
                }
                "@group" | "@ungroup" => {
                    let r = if symbol == "@group" { 12 } else { 8 };
                    rect(2, 2, r, r, 0.);
                    rect(22 - r, 22 - r, r, r, 0.6)
                }
                _ => {
                    rect(3, 3, 18, 18, 0.);
                    if symbol == "@gradient" {
                        for i in 0..18 {
                            rect(3 + i, 3, 1, 18, f64::from(i + 1) / 18.)
                        }
                    }
                }
            },
            "@crop" => {
                line(&[(6, 2), (6, 18), (22, 18)]);
                line(&[(2, 6), (18, 6), (18, 22)])
            }
            "@ruler" => {
                rect(2, 7, 20, 10, 0.);
                for i in 1..5 {
                    line(&[(2 + i * 4, 7), (2 + i * 4, 10 + i % 2 * 2)])
                }
            }
            "@spacing" => {
                line(&[(2, 6), (5, 3), (8, 6)]);
                line(&[(5, 3), (5, 21)]);
                line(&[(2, 18), (5, 21), (8, 18)]);
                for y in [5, 12, 19] {
                    line(&[(11, y), (22, y)])
                }
            }
            "@columns" | "@header" | "@footer" | "@margin" | "@break" => {
                rect(5, 2, 14, 20, 0.);
                match symbol.as_str() {
                    "@columns" => {
                        rect(7, 5, 4, 14, 0.5);
                        rect(13, 5, 4, 14, 0.5)
                    }
                    "@margin" => rect(8, 6, 8, 12, 0.),
                    "@break" => {
                        for x in [1, 7, 13, 19] {
                            line(&[(x, 12), (x + 3, 12)])
                        }
                    }
                    _ => rect(6, if symbol == "@footer" { 16 } else { 3 }, 12, 5, 0.65),
                }
            }
            _ => {
                rect(5, 2, 14, 20, 0.);
                for y in [7, 11, 15] {
                    line(&[(8, y), (16, y)])
                }
            }
        }
    });
    area.upcast()
}
