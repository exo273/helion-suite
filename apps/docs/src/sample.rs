use crate::{editor::State, model::*};
pub fn example() -> Doc {
    let mut s = State::default();
    s.doc().initial.normal.header =
        "HELION     /     DOCUMENTOS                                    GUÍA DE INICIO".into();
    s.doc().initial.normal.footer = "Helion Docs     ·     Edición local".into();
    s.doc().initial.normal.number = true;
    let mut line = |t: &str, level: u8, page: bool, list: u8, table: bool| {
        if !s.doc.text.is_empty() {
            if !page && s.doc.paras.last().unwrap().table.is_some() {
                s.replace("\n")
            } else {
                s.enter(page)
            }
        }
        s.style(level);
        s.paras(|p| {
            p.list = list;
            p.table = table.then(Default::default)
        });
        if table {
            s.format(|f| {
                f.family = "Liberation Sans".into();
                f.size = 10.;
                f.bold = t.starts_with("Formato")
            })
        }
        s.replace(t);
    };
    line("Tu primera página", 1, false, 0, false);
    line(
        "Prueba la cinta de herramientas y escribe en esta hoja. Cada miniatura de la izquierda representa una página del documento.",
        0,
        false,
        0,
        false,
    );
    line("Elige el papel", 2, false, 0, false);
    line(
        "En Disposición puedes cambiar el tamaño, girar la hoja o ajustar sus márgenes. El texto se distribuye de nuevo al cambiar el espacio disponible.",
        0,
        false,
        0,
        false,
    );
    for row in [
        "Formato\tAncho\tAlto",
        "Carta\t215,9 mm\t279,4 mm",
        "Legal\t215,9 mm\t355,6 mm",
        "A4\t210 mm\t297 mm",
        "Oficio\t215,9 mm\t330,2 mm",
    ] {
        line(row, 0, false, 0, true)
    }
    line("Escribe y organiza", 2, false, 0, false);
    for t in [
        "Selecciona una frase para cambiar su tipografía o color.",
        "Pulsa Ctrl+Intro para insertar un salto de página.",
        "Haz clic en la segunda miniatura para continuar.",
    ] {
        line(t, 0, false, 1, false)
    }
    line("Antes de compartir", 1, true, 0, false);
    line(
        "Este título comienza en otra hoja gracias a un salto manual. Prueba a añadir un párrafo en la primera página y verás que el título sigue al comienzo de la siguiente.",
        0,
        false,
        0,
        false,
    );
    line("Revisa el documento", 2, false, 0, false);
    for t in [
        "Busca palabras con Ctrl+F.",
        "Comprueba el encabezado y la numeración en Insertar.",
        "Guarda una copia en Word con F12 o exporta un PDF.",
    ] {
        line(t, 0, false, 2, false)
    }
    line("Una copia para cada uso", 2, false, 0, false);
    line(
        "El archivo DOCX permite seguir editando. El PDF conserva la composición que ves aquí aunque el destinatario no tenga instaladas las mismas fuentes.",
        0,
        false,
        0,
        false,
    );
    (*s.doc).clone()
}
