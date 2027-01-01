// Single-page documents built with native paragraph styles and editable tables.
use super::*;
use crate::{styles::Style, table_style::Look};

pub const NAMES: [&str; 5] = [
    "Propuesta comercial",
    "Acta de reunión",
    "Perfil profesional",
    "Plan de proyecto",
    "Ficha de inversión",
];

struct Brief {
    title: &'static str,
    label: &'static str,
    meta: &'static str,
    palette: usize,
    ink: u32,
    sections: [(&'static str, &'static str); 3],
    table: &'static str,
    footer: &'static str,
}

const BRIEFS: [Brief; 5] = [
    Brief {
        title: "Identidad de marca",
        label: "ESTUDIO     /     PROPUESTA  024",
        meta: "Estudio Norte    ×    Casa Alba                           Junio 2026",
        palette: 4,
        ink: 0xa63927,
        sections: [
            (
                "01    Objetivo",
                "Unificar la experiencia de Casa Alba en tienda y en línea antes de la apertura de su segunda sede.",
            ),
            (
                "02    Alcance",
                "Identidad visual, sistema tipográfico y diez aplicaciones. La entrega incluye los archivos fuente y una guía de uso.",
            ),
            (
                "03    Inversión",
                "Importes en euros antes de impuestos. Se incluyen dos rondas de ajustes por etapa.",
            ),
        ],
        table: "Etapa\tEntrega\tHonorarios\nDiagnóstico\tSemana 1\t900 €\nDiseño\tSemana 3\t2.400 €\nImplementación\tSemana 5\t1.200 €\nTotal\t5 semanas\t4.500 €",
        footer: "Vigencia de 30 días     /     Aprobación y firma   __________________",
    },
    Brief {
        title: "Comité de dirección",
        label: "GOBIERNO     /     ACTA  06",
        meta: "12 JUN 2026     •     09.30 – 10.15     •     Sala Central",
        palette: 1,
        ink: 0x21436b,
        sections: [
            (
                "Participantes",
                "Dirección general, Operaciones y Finanzas. Secretaría a cargo de Irene León.",
            ),
            (
                "Decisiones",
                "El comité aprueba el piloto para dos sedes y fija un tope de gasto de 18.000 €. La ampliación queda sujeta al resultado del piloto.",
            ),
            (
                "Seguimiento",
                "Cada responsable enviará el avance a Secretaría al cierre de la fecha indicada.",
            ),
        ],
        table: "Acuerdo\tResponsable\tPlazo\nValidar costes\tFinanzas\t16 jun\nPreparar sedes\tOperaciones\t23 jun\nIniciar piloto\tDirección\t30 jun\nEvaluar resultados\tComité\t31 jul",
        footer: "Próxima sesión     /     31 de julio     ·     09.30",
    },
    Brief {
        title: "Valeria Montes",
        label: "DISEÑO DE PRODUCTO     /     PORTAFOLIO",
        meta: "Madrid     ·     valeria@example.com     ·     Disponibilidad híbrida",
        palette: 3,
        ink: 0x715137,
        sections: [
            (
                "Perfil",
                "Diseñadora de producto con ocho años de experiencia en servicios financieros y plataformas de comercio electrónico.",
            ),
            (
                "2022 — 2026     /     Estudio Lago",
                "Lideré el rediseño del registro de clientes junto a un equipo de cinco personas. El abandono bajó del 24 % al 16 %.",
            ),
            (
                "2018 — 2022     /     Norte Digital",
                "Organicé entrevistas con comercios y diseñé un sistema de componentes que hoy utilizan seis equipos.",
            ),
        ],
        table: "Formación\tInstitución\tAño\nDiseño visual\tEscuela Central\t2018\nAccesibilidad web\tAula Abierta\t2024",
        footer: "Idiomas     /     Español nativo     ·     Inglés C1",
    },
    Brief {
        title: "Apertura del estudio",
        label: "OPERACIONES     /     PLAN DE PROYECTO",
        meta: "Dirección de proyecto     /     Ana Vidal     /     T3 2026",
        palette: 2,
        ink: 0x14675b,
        sections: [
            (
                "Resultado esperado",
                "Abrir el estudio con 24 puestos de trabajo operativos el 1 de octubre, dentro del presupuesto aprobado.",
            ),
            (
                "Dependencias",
                "La instalación eléctrica debe quedar certificada antes del montaje. El equipo de sistemas necesita cinco días para las pruebas.",
            ),
            (
                "Ruta de entrega",
                "Revisión semanal de costes y plazos los lunes a las 09.00.",
            ),
        ],
        table: "Hito\tEquipo\tFecha límite\nLicencias\tAdministración\t15 jul\nObra e instalaciones\tArquitectura\t28 ago\nMontaje\tLogística\t15 sep\nPrueba final\tSistemas\t25 sep",
        footer: "Plan de contingencia     /     Reserva de sala externa hasta el 15 de octubre",
    },
    Brief {
        title: "Fondo Horizonte",
        label: "ANÁLISIS     /     FICHA DE INVERSIÓN",
        meta: "Infraestructura     ·     Serie A     ·     Escenario ilustrativo",
        palette: 5,
        ink: 0x56388e,
        sections: [
            (
                "Tesis",
                "Financiar la renovación de tres centros logísticos para reducir los costes de energía y aumentar la capacidad de almacenaje.",
            ),
            (
                "Riesgos principales",
                "Retrasos en los permisos y variación del coste de obra. Se propone liberar el capital por hitos certificados.",
            ),
            (
                "Destino de los fondos",
                "Distribución prevista del capital durante los próximos doce meses.",
            ),
        ],
        table: "Partida\tCapital\tPeso\nInfraestructura\t600.000 €\t60 %\nEquipamiento\t250.000 €\t25 %\nReserva\t150.000 €\t15 %\nTotal\t1.000.000 €\t100 %",
        footer: "Comité de inversión     /     Documento de trabajo     ·     Uso interno",
    },
];

pub fn document(index: usize) -> Doc {
    let b = &BRIEFS[index];
    let mut s = State::default();
    let normal = &mut s.doc().initial.normal;
    normal.header = tr(b.label).into();
    normal.footer = tr(b.footer).into();
    normal.number = false;
    let serif = matches!(index, 0 | 2 | 4);
    for (id, size, ink, bold, family) in [
        (
            "TitleStudio",
            35.,
            b.ink,
            true,
            if serif {
                "Liberation Serif"
            } else {
                "Liberation Sans"
            },
        ),
        ("MetaStudio", 10., b.ink, true, "Liberation Sans"),
        ("Heading2", 15., b.ink, true, "Liberation Sans"),
        ("BodyStudio", 11., 0x283343, false, "Liberation Sans"),
    ] {
        s.define(
            id,
            Style {
                name: id.into(),
                parent: "Normal".into(),
                family: Some(family.into()),
                size: Some(size),
                ink: Some(ink),
                bold: Some(bold),
                level: (id == "Heading2").then_some(2),
                ..Default::default()
            },
        );
    }
    let mut line = |style: &str, text: &str, before, after| {
        if !s.doc.text.is_empty() {
            s.enter(false)
        }
        s.apply_style(style);
        s.paras(|p| {
            p.before = before;
            p.after = after;
            p.align = if index == 2 && matches!(style, "TitleStudio" | "MetaStudio") {
                1
            } else {
                0
            };
        });
        s.replace(tr(text));
    };
    line("TitleStudio", b.title, 8., 4.);
    line("MetaStudio", b.meta, 0., 14.);
    for (heading, body) in b.sections {
        line("Heading2", heading, 10., 4.);
        line("BodyStudio", body, 0., 8.);
    }
    s.enter(false);
    s.apply_style("BodyStudio");
    let table = b
        .table
        .lines()
        .map(|row| row.split('\t').map(tr).collect::<Vec<_>>().join("\t"))
        .collect::<Vec<_>>()
        .join("\n");
    s.insert_table(&table);
    for row in s.doc().paras.iter_mut().filter_map(|p| p.table.as_mut()) {
        row.look = Look::preset(b.palette);
        row.look.flags[3] = matches!(index, 0 | 4);
        row.widths = vec![40., 34., 26.];
        row.height = 29.;
    }
    Rc::unwrap_or_clone(s.doc)
}
