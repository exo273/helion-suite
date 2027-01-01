// Offscreen GLES has its own thread and never binds the window's GL context.
use crate::{render, surface::Finish};
use cairo::{Context, ImageSurface};
use std::cell::RefCell;
type Params = [f32; 20];

#[cfg(gl_materials)]
fn render_pixels(params: Params) -> Option<Vec<u8>> {
    use std::sync::{OnceLock, mpsc};
    unsafe extern "C" {
        fn material_init(fragment: *const std::ffi::c_char, verbose: i32) -> i32;
        fn material_render(width: i32, height: i32, data: *const f32, pixels: *mut u8) -> i32;
    }
    type Job = (Params, mpsc::Sender<Option<Vec<u8>>>);
    static WORKER: OnceLock<Option<mpsc::SyncSender<Job>>> = OnceLock::new();
    let worker = WORKER
        .get_or_init(|| {
            let (tx, rx) = mpsc::sync_channel::<Job>(1);
            std::thread::Builder::new()
                .name("material-gl".into())
                .spawn(move || {
                    let src = concat!(include_str!("frosted.frag"), "\0");
                    let debug = std::env::var_os("HELION_GL_DEBUG").is_some();
                    // SAFETY: static NUL-terminated shader, only this thread accesses EGL state.
                    if unsafe { material_init(src.as_ptr().cast(), debug.into()) } == 0 {
                        return;
                    }
                    for (p, reply) in rx {
                        let (w, h) = (p[0] as i32, p[1] as i32);
                        if !(1..=2048).contains(&w) || !(1..=2048).contains(&h) || w * h > 1200000 {
                            let _ = reply.send(None);
                            continue;
                        }
                        let mut buf = vec![0u8; (w * h * 4) as usize];
                        // SAFETY: five vec4 uniforms and exactly w*h tightly packed RGBA pixels.
                        let ok = unsafe { material_render(w, h, p.as_ptr(), buf.as_mut_ptr()) };
                        let _ = reply.send((ok != 0).then_some(buf));
                    }
                })
                .ok()?;
            Some(tx)
        })
        .as_ref()?;
    let (tx, rx) = mpsc::channel();
    worker.send((params, tx)).ok()?;
    rx.recv().ok()?
}
#[cfg(not(gl_materials))]
fn render_pixels(_: Params) -> Option<Vec<u8>> {
    None
}

thread_local! {static CACHE:RefCell<Vec<(Params,ImageSurface)>>=const{RefCell::new(Vec::new())};}
fn image(p: Params) -> Option<ImageSurface> {
    CACHE.with(|cache| {
        let mut entries = cache.borrow_mut();
        let img = if let Some(i) = entries.iter().position(|v| v.0 == p) {
            entries.remove(i).1
        } else {
            let (w, h) = (p[0] as i32, p[1] as i32);
            ImageSurface::create_for_data(render_pixels(p)?, cairo::Format::ARgb32, w, h, 4 * w)
                .ok()?
        };
        entries.push((p, img.clone()));
        let mut bytes = 0;
        let keep = entries
            .iter()
            .rev()
            .take(48)
            .take_while(|(_, s)| {
                bytes += s.stride() * s.height();
                bytes <= 32 * 1024 * 1024
            })
            .count();
        let discard = entries.len() - keep;
        entries.drain(..discard);
        Some(img)
    })
}
pub fn paint(
    c: &Context,
    f: Finish,
    base: &str,
    [x, y, w, h]: [f64; 4],
    geometry: [f64; 4],
    section: [f64; 4],
) -> bool {
    if cfg!(target_endian = "big") || std::env::var_os("HELION_CAIRO").is_some() || w.min(h) < 5. {
        return false;
    }
    let m = c.matrix();
    let scale = m.xx().hypot(m.yx()).max(m.xy().hypot(m.yy())).clamp(1., 2.) * 2.;
    let scale = scale.min(2048. / w.max(h)).min((1190000. / (w * h)).sqrt());
    let (r, g, b) = render::rgb(base);
    let mut p = [0.; 20];
    p[..4].copy_from_slice(&[
        (w * scale).ceil() as f32,
        (h * scale).ceil() as f32,
        w as f32,
        h as f32,
    ]);
    p[4..8].copy_from_slice(&geometry.map(|v| v as f32));
    p[8..12].copy_from_slice(&section.map(|v| v as f32));
    p[12..18].copy_from_slice(&[
        r as f32,
        g as f32,
        b as f32,
        f.light.min(100) as f32 / 65.,
        f.round() as f32 * 2.,
        (f.roughness as f32 / 100.).clamp(0.12, 0.92),
    ]);
    if !p.iter().all(|a| a.is_finite()) {
        return false;
    }
    let Some(img) = image(p) else { return false };
    c.save().unwrap();
    c.translate(x, y);
    c.scale(w / img.width() as f64, h / img.height() as f64);
    c.set_source_surface(&img, 0., 0.).unwrap();
    c.paint().unwrap();
    c.restore().unwrap();
    true
}
#[test]
#[ignore = "Requires hardware EGL"]
fn hardware_frost() {
    let mut p = [
        160., 320., 80., 160., 0., 22., 0.8, 0., 0., 0., 0., 0., 0.7, 0.4, 0.2, 1., 0.16, 0.35, 0.,
        0.,
    ];
    let a = render_pixels(p).unwrap();
    assert_eq!(a[3], 0);
    assert_eq!(a[4 * (160 * 160 + 80) + 3], 255);
    p[17] = 0.55;
    assert_ne!(a, render_pixels(p).unwrap());
}
