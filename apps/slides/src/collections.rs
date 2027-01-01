use super::*;

pub const NAMES: [&str; 5] = [
    "Resultados",
    "Estudio creativo",
    "Lanzamiento",
    "Impacto ambiental",
    "Estrategia",
];

struct Story {
    title: &'static str,
    subtitle: &'static str,
    metric: &'static str,
    insight: &'static str,
    values: [usize; 4],
    steps: [(&'static str, &'static str); 3],
    decision: &'static str,
}
const STORIES: [Story; 5] = [
    Story {
        title: "Balance\nanual",
        subtitle: "Consejo de administración   /   2026",
        metric: "+32 %",
        insight: "Ingresos trimestrales en miles de euros. El último trimestre supera al primero en 80.000 €.",
        values: [250, 268, 297, 330],
        steps: [
            ("Retención", "Renovar los contratos antes del vencimiento."),
            ("Expansión", "Extender el servicio a dos ciudades."),
            ("Margen", "Revisar los costes de cada canal."),
        ],
        decision: "Aprobar el plan de expansión",
    },
    Story {
        title: "Forma\ny materia",
        subtitle: "Dirección de arte   /   Colección 04",
        metric: "48",
        insight: "Piezas producidas durante el año. La nueva colección concentra 18 de ellas.",
        values: [8, 10, 12, 18],
        steps: [
            ("Origen", "Documentar los materiales y sus texturas."),
            ("Sistema", "Definir la tipografía y la paleta editorial."),
            (
                "Aplicaciones",
                "Probar la identidad en papel y en pantalla.",
            ),
        ],
        decision: "Elegir una ruta visual",
    },
    Story {
        title: "Nueva\nversión",
        subtitle: "Producto   /   Plan de lanzamiento",
        metric: "2.400",
        insight: "Usuarios activos al cierre del año. La beta se abrió a nuevos equipos en julio.",
        values: [450, 820, 1530, 2400],
        steps: [
            ("Beta", "Validar los flujos con diez equipos."),
            ("Estreno", "Publicar la versión estable y las guías."),
            ("Adopción", "Medir el uso a los treinta días."),
        ],
        decision: "Confirmar la fecha de estreno",
    },
    Story {
        title: "Huella\nambiental",
        subtitle: "Sostenibilidad   /   Informe de impacto",
        metric: "−25 %",
        insight: "Consumo de electricidad en MWh. El ahorro entre el primer y el último trimestre fue de 30 MWh.",
        values: [120, 112, 98, 90],
        steps: [
            ("Medición", "Instalar contadores por área."),
            ("Eficiencia", "Ajustar el horario de climatización."),
            ("Control", "Contrastar los resultados cada mes."),
        ],
        decision: "Extender el piloto a toda la red",
    },
    Story {
        title: "Horizonte\n2030",
        subtitle: "Estrategia   /   Plan de crecimiento",
        metric: "36",
        insight: "Puntos de venta activos al cierre de cada trimestre. Doce aperturas en nueve meses.",
        values: [24, 28, 31, 36],
        steps: [
            ("Mercado", "Priorizar las zonas con demanda recurrente."),
            ("Operación", "Preparar un equipo para cada apertura."),
            ("Escala", "Replicar el modelo en tres regiones."),
        ],
        decision: "Seleccionar las próximas sedes",
    },
];

fn text(s: &str, x: f64, y: f64, w: f64, h: f64, size: f64, color: &str, bold: bool) -> Obj {
    Obj {
        ink: color.into(),
        ..Obj::text(tr(s), x, y, w, h, size, bold)
    }
}
fn shape(kind: &str, x: f64, y: f64, w: f64, h: f64, color: &str) -> Obj {
    Obj {
        fill: color.into(),
        stroke: 0.,
        ..Obj::new(kind, x, y, w, h)
    }
}
fn art(i: usize) -> Vec<Obj> {
    let mut a = vec![];
    match i {
        0 => {
            for j in 0..5 {
                let t = j as f64;
                a.push(shape(
                    "rect",
                    750. + 92. * t,
                    436. - 84. * t,
                    70.,
                    164. + 84. * t,
                    if j == 4 { "accent" } else { "gold" },
                ))
            }
        }
        1 => {
            a.push(shape("ellipse", 710., 110., 460., 460., "accent"));
            a.push(shape("rect", 940., 340., 230., 230., "gold"));
            a.push(shape("ellipse", 825., 225., 230., 230., "paper"));
        }
        2 => {
            for j in 0..8 {
                let t = j as f64;
                let d = 480. - 56. * t;
                a.push(shape(
                    "ellipse",
                    706. + 48. * t,
                    120. + 30. * t,
                    d,
                    d,
                    ["accent", "paper", "gold", "paper"][j % 4],
                ))
            }
        }
        3 => {
            for j in 0..4 {
                let t = j as f64;
                a.push(shape(
                    "ellipse",
                    724. + (t % 2.) * 232.,
                    120. + (t / 2.).floor() * 232.,
                    224.,
                    224.,
                    ["gold", "accent", "ink", "gold"][j],
                ))
            }
        }
        _ => {
            for j in 0..6 {
                let t = j as f64;
                let mut o = shape(
                    "rect",
                    738. + 77. * t,
                    190.,
                    52.,
                    340.,
                    if j % 3 == 2 { "gold" } else { "accent" },
                );
                o.angle = 22.;
                a.push(o)
            }
        }
    }
    a
}
pub fn deck(i: usize) -> Deck {
    let s = &STORIES[i];
    let (name, colors) = THEMES[THEMES.len() - STORIES.len() + i];
    let mut slides = vec![];
    for n in 0..4 {
        let mut objects = vec![text(
            &format!("{}     /     0{}", tr(name).to_uppercase(), n + 1),
            72.,
            60.,
            700.,
            50.,
            20.,
            "accent",
            true,
        )];
        let notes = match n {
            0 => {
                objects.extend(art(i));
                let longest = tr(s.title)
                    .lines()
                    .map(|line| line.chars().count())
                    .max()
                    .unwrap_or(1);
                let size = (990. / longest as f64).min(94.);
                objects.push(text(s.title, 68., 176., 635., 308., size, "ink", true));
                objects.push(text(s.subtitle, 74., 563., 620., 66., 24., "ink", false));
                s.subtitle
            }
            1 => {
                let mut chart = Obj::new(
                    if i == 3 { "plot" } else { "column" },
                    574.,
                    145.,
                    630.,
                    420.,
                );
                chart.text = s
                    .values
                    .iter()
                    .enumerate()
                    .map(|(j, v)| format!("{}{}\t{}", tr("T"), j + 1, v))
                    .collect::<Vec<_>>()
                    .join("\n");
                chart.sheet.legend = false;
                chart.size = 22.;
                if i == 0 || i == 2 {
                    chart.surface = surface::Finish {
                        material: surface::Material::Frosted,
                        depth: 48,
                        rounding: Some(12),
                        ..Default::default()
                    };
                }
                objects.push(chart);
                objects.push(text(s.metric, 68., 180., 480., 140., 98., "accent", true));
                objects.push(text(s.insight, 72., 367., 446., 210., 27., "ink", false));
                s.insight
            }
            2 => {
                objects.push(text("Prioridades", 70., 126., 960., 110., 63., "ink", true));
                for (j, (title, body)) in s.steps.iter().enumerate() {
                    let x = 76. + 384. * j as f64;
                    objects.push(shape("rect", x, 304., 343., 5., "accent"));
                    objects.push(text(
                        &format!("0{}", j + 1),
                        x,
                        330.,
                        340.,
                        52.,
                        22.,
                        "accent",
                        true,
                    ));
                    objects.push(text(title, x, 402., 348., 76., 34., "ink", true));
                    objects.push(text(body, x, 486., 338., 145., 24., "ink", false));
                }
                "Asignar responsables y plazos para cada prioridad."
            }
            _ => {
                objects.push(shape("rect", 76., 200., 115., 9., "accent"));
                objects.push(text(s.decision, 68., 246., 1080., 255., 78., "ink", true));
                objects.push(text(
                    "Decisión solicitada     /     Próxima sesión",
                    74.,
                    572.,
                    940.,
                    70.,
                    25.,
                    "accent",
                    false,
                ));
                s.decision
            }
        };
        slides.push(Slide {
            objects,
            notes: tr(notes).into(),
            ..Default::default()
        });
    }
    Deck {
        slides,
        palette: colors.map(String::from),
        ..Default::default()
    }
}
#[test]
fn editable_decks() {
    for i in 0..NAMES.len() {
        let d = deck(i);
        assert_eq!(d.slides.len(), 4);
        assert!(sheet::chart(&d.slides[1].objects[1]).is_some());
        assert!(d.slides.iter().all(|s| {
            !s.notes.is_empty()
                && s.objects
                    .iter()
                    .all(|o| o.x >= 0. && o.y >= 0. && o.x + o.w <= d.w && o.y + o.h <= d.h)
        }));
    }
}

#[test]
fn localized_template() {
    crate::i18n::init();
    for (i, story) in STORIES.iter().enumerate() {
        let deck = deck(i);
        let first = &deck.slides[0];
        assert_eq!(first.notes, tr(story.subtitle));
        assert!(first.objects.iter().any(|o| o.text == tr(story.title)));
    }
}
