mod stage;
use super::*;
use std::time::Instant;
type Stroke = (u8, Vec<(f64, f64)>);
struct Run {
    players: media::Players,
    deck: Deck,
    screen: gtk::Window,
    area: DrawingArea,
    index: Cell<usize>,
    step: Cell<usize>,
    last: Cell<usize>,
    since: Cell<Instant>,
    tick: Cell<f64>,
    mask: Cell<u8>,
    tool: Cell<u8>,
    laser: Cell<Option<(f64, f64)>>,
    hide_ink: Cell<bool>,
    ink: RefCell<Vec<Stroke>>,
    digits: RefCell<String>,
    preview: DrawingArea,
    next: DrawingArea,
    notes: Label,
    clock: Label,
    timer: Timer,
    pause: Button,
    lines: Vec<animation::Timeline>,
    final_frame: Cell<bool>,
    previous: RefCell<Vec<animation::Pose>>,
    previous_time: Cell<f64>,
    elapsed: RefCell<Vec<f64>>,
    practice: bool,
    solo: bool,
    outputs: RefCell<Option<(gdk::Monitor, gdk::Monitor)>>,
    routed: Cell<bool>,
    holder: Row,
    ended: Cell<bool>,
    ui: std::rc::Weak<Ui>,
    console: gtk::Window,
}
impl Run {
    fn adjacent(&self, dir: isize) -> Option<usize> {
        let mut i = self.index.get() as isize + dir;
        while let Some(s) = self.deck.slides.get(i as usize) {
            if !s.hidden {
                return Some(i as usize);
            }
            i += dir
        }
        None
    }
    fn line(&self) -> &animation::Timeline {
        &self.lines[self.index.get()]
    }
    fn transition(&self) -> f64 {
        let s = &self.deck.slides[self.index.get()];
        if self.last.get() != self.index.get() && s.transition > 0 {
            s.duration.max(0.05)
        } else {
            0.
        }
    }
    fn frame(&self) -> Vec<animation::Pose> {
        let dt = if self.final_frame.get() {
            f64::INFINITY
        } else {
            self.tick.get() - self.transition()
        };
        self.line().frame(self.step.get(), dt)
    }
    fn record(&self) {
        let t = self.timer.read();
        self.elapsed.borrow_mut()[self.index.get()] += t - self.previous_time.replace(t)
    }
    fn go(&self, i: usize) {
        if i >= self.deck.slides.len() {
            return;
        }
        self.players.stop();
        self.record();
        self.previous.replace(self.frame());
        self.last.set(self.index.replace(i));
        self.step.set(0);
        self.final_frame.set(false);
        self.ink.take();
        self.hide_ink.set(false);
        self.laser.take();
        self.mask.set(0);
        self.digits.take();
        self.since.set(Instant::now());
        self.tick.set(0.);
        self.update()
    }
    fn back(&self) {
        if self.step.get() > 0 {
            self.step.set(self.step.get() - 1)
        } else if let Some(i) = self.adjacent(-1) {
            self.go(i);
            self.step.set(self.line().steps())
        } else {
            return;
        }
        self.last.set(self.index.get());
        self.final_frame.set(true);
        self.update()
    }
    fn advance(&self) {
        if self.step.get() < self.line().steps() {
            self.step.set(self.step.get() + 1);
            self.final_frame.set(false);
            self.last.set(self.index.get());
            self.since.set(Instant::now());
            self.tick.set(0.);
            self.update()
        } else if let Some(i) = self.adjacent(1) {
            self.go(i)
        } else {
            self.exit()
        }
    }
    fn exit(&self) {
        if self.solo {
            self.console.close()
        } else {
            self.screen.close()
        }
    }
    fn update(&self) {
        self.update_clock();
        self.area.queue_draw();
        self.preview.queue_draw();
        self.next.queue_draw();
        self.notes
            .set_text(&self.deck.slides[self.index.get()].notes)
    }
    fn render(&self, c: &cairo::Context, w: i32, h: i32) {
        let i = self.index.get();
        let s = &self.deck.slides[i];
        let last = self.last.get();
        let mask = self.mask.get();
        let b = if mask == 2 { 1. } else { 0. };
        c.set_source_rgb(b, b, b);
        let _ = c.paint();
        if mask != 0 {
            return;
        }
        let t = (self.tick.get() / s.duration.max(0.05)).min(1.);
        let t = t * t * (3. - 2. * t);
        c.save().unwrap();
        canvas::fit(c, &self.deck, w, h, 0.);
        let width = self.deck.w;
        c.rectangle(0., 0., width, self.deck.h);
        c.clip();
        let trans = if last != i && t < 1. { s.transition } else { 0 };
        if trans > 0 {
            c.save().unwrap();
            if trans == 3 {
                c.translate(-width * t, 0.)
            }
            render::scene(c, &self.deck, last, Some(&self.previous.borrow()));
            c.restore().unwrap()
        }
        if trans == 1 {
            c.push_group()
        } else if trans > 1 {
            c.translate((1. - t) * width, 0.)
        }
        render::live_scene(
            c,
            &self.deck,
            i,
            i,
            Some(&self.frame()),
            Some(&self.players),
        );
        if trans == 1 {
            let _ = c.pop_group_to_source();
            let _ = c.paint_with_alpha(t);
        }
        c.restore().unwrap();
        c.save().unwrap();
        canvas::fit(c, &self.deck, w, h, 0.);
        for (tool, points) in self.ink.borrow().iter().filter(|_| !self.hide_ink.get()) {
            if *tool == 2 {
                c.set_source_rgba(1., 0.8, 0., 0.4);
                c.set_line_width(22.)
            } else {
                c.set_source_rgb(0.95, 0.14, 0.09);
                c.set_line_width(4.)
            }
            c.set_line_cap(cairo::LineCap::Round);
            for &(x, y) in points {
                c.line_to(x, y)
            }
            let _ = c.stroke();
        }
        if self.tool.get() == 3
            && let Some((x, y)) = self.laser.get()
        {
            for r in [12., 5.] {
                c.set_source_rgba(1., 0.03, 0., if r == 12. { 0.28 } else { 1. });
                c.arc(x, y, r, 0., std::f64::consts::TAU);
                let _ = c.fill();
            }
        }
        c.restore().unwrap();
    }
    fn coords(&self, x: f64, y: f64) -> (f64, f64) {
        let (left, top, z) =
            canvas::transform(&self.deck, self.area.width(), self.area.height(), 0.);
        ((x - left) / z, (y - top) / z)
    }
    fn picker(self: &Rc<Self>, parent: &gtk::Window) {
        let win = gtk::Window::builder()
            .title(tr("Diapositivas"))
            .modal(true)
            .transient_for(parent)
            .default_width(690)
            .default_height(450)
            .build();
        let grid = gtk::Grid::builder()
            .row_spacing(8)
            .column_spacing(8)
            .halign(gtk::Align::Center)
            .build();
        win.set_child(Some(&scroll(&grid)));
        let deck = Rc::new(self.deck.clone());
        for (i, slide) in deck.slides.iter().enumerate() {
            let cell = Row::new(Vertical, 4);
            cell.append(&gallery::thumb(deck.clone(), i, 180));
            cell.append(&label(
                &format!("{}{}", i + 1, if slide.hidden { " ×" } else { "" }),
                "dim-label",
            ));
            let b = Button::new();
            b.set_child(Some(&cell));
            let weak = Rc::downgrade(self);
            let dialog = win.downgrade();
            b.connect_clicked(move |_| {
                if let (Some(r), Some(w)) = (weak.upgrade(), dialog.upgrade()) {
                    w.close();
                    r.go(i)
                }
            });
            grid.attach(&b, (i % 3) as i32, (i / 3) as i32, 1, 1);
            if i == self.index.get() {
                b.add_css_class("suggested-action");
                gtk::prelude::GtkWindowExt::set_focus(&win, Some(&b))
            }
        }
        let key = gtk::EventControllerKey::new();
        let weak = win.downgrade();
        key.connect_key_pressed(move |_, k, _, _| {
            if k == gdk::Key::Escape
                && let Some(w) = weak.upgrade()
            {
                w.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        win.add_controller(key);
        win.present();
    }
    fn keys(self: &Rc<Self>, win: &gtk::Window) {
        let key = gtk::EventControllerKey::new();
        let weak = Rc::downgrade(self);
        let parent = win.downgrade();
        key.connect_key_pressed(move |_, k, _, flags| {
            let Some(r) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            use gdk::Key as K;
            if flags.intersects(gdk::ModifierType::SUPER_MASK | gdk::ModifierType::META_MASK) {
                return glib::Propagation::Proceed;
            }
            let k = k.to_lower();
            use shortcuts::{A, C, S};
            const AS: u8 = A | S;
            match (shortcuts::mods(flags), k) {
                (A, K::Up | K::Down | K::q | K::u)
                | (AS, K::Left | K::Right | K::Page_Up | K::Page_Down) => r.players.control(k),
                (C, K::s) => {
                    if let Some(w) = parent.upgrade() {
                        r.picker(&w)
                    }
                }
                (C, K::p | K::l | K::a | K::h | K::e) => {
                    r.tool.set(match k {
                        K::p => 1,
                        K::e => 4,
                        K::l => 3,
                        _ => 0,
                    });
                    r.area
                        .set_cursor_from_name(Some(if k == K::h { "none" } else { "default" }));
                    if k == K::p {
                        r.hide_ink.set(false)
                    }
                }
                (C, K::m) => r.hide_ink.set(!r.hide_ink.get()),
                (C, K::space) | (A, K::p) => {
                    let frame = r.frame();
                    let slide = &r.deck.slides[r.index.get()];
                    if let Some((j, o)) = slide.objects.iter().enumerate().find(|(j, o)| {
                        o.kind == "media" && slide.visible(o) && frame[*j].alpha > 0.
                    }) {
                        r.players.toggle(j, o, &[&r.area, &r.preview])
                    }
                }
                (0, K::F1) => {
                    if let Some(w) = parent.upgrade() {
                        shortcuts::help(&w, true)
                    }
                }
                (0, _) => match k {
                    K::Escape => r.exit(),
                    K::t => r.toggle_clock(),
                    K::s => r.swap(),
                    K::b | K::w | K::period | K::comma => {
                        let v = if matches!(k, K::b | K::period) { 1 } else { 2 };
                        r.mask.set(if v == r.mask.get() { 0 } else { v })
                    }
                    K::h if r
                        .deck
                        .slides
                        .get(r.index.get() + 1)
                        .is_some_and(|s| s.hidden) =>
                    {
                        r.go(r.index.get() + 1)
                    }
                    K::h | K::l | K::a => r.tool.set(match k {
                        K::h => 2,
                        K::l => 3,
                        _ => 0,
                    }),
                    K::e => {
                        r.ink.take();
                    }
                    K::Home => {
                        if let Some(i) = r.deck.slides.iter().position(|s| !s.hidden) {
                            r.go(i)
                        }
                    }
                    K::End => {
                        if let Some(i) = r.deck.slides.iter().rposition(|s| !s.hidden) {
                            r.go(i)
                        }
                    }
                    K::Return | K::KP_Enter if !r.digits.borrow().is_empty() => {
                        let num = r.digits.take();
                        if let Ok(n) = num.parse::<usize>() {
                            r.go(n.saturating_sub(1))
                        }
                    }
                    K::n
                    | K::KP_Enter
                    | K::space
                    | K::Right
                    | K::Down
                    | K::Page_Down
                    | K::Return => r.advance(),
                    K::p | K::Left | K::Up | K::Page_Up | K::BackSpace => r.back(),
                    _ => {
                        if let Some(ch) = k.to_unicode()
                            && ch.is_ascii_digit()
                        {
                            r.digits.borrow_mut().push(ch)
                        } else {
                            return glib::Propagation::Proceed;
                        }
                    }
                },
                _ => return glib::Propagation::Proceed,
            }
            r.area.queue_draw();
            r.preview.queue_draw();
            glib::Propagation::Stop
        });
        key.set_propagation_phase(gtk::PropagationPhase::Capture);
        win.add_controller(key)
    }
}
fn launch(
    u: &Rc<Ui>,
    index: usize,
    console: bool,
    practice: bool,
    target: Option<gdk::Monitor>,
) -> Option<Rc<Run>> {
    u.players.stop();
    let (public, private) = monitors(u, target);
    let solo = console && private.is_none();
    let outputs = if console {
        public.clone().zip(private.clone())
    } else {
        None
    };
    editor::finish(u, false);
    let deck = u.deck.borrow().clone();
    let Some(first) = (index..deck.slides.len()).find(|&i| !deck.slides[i].hidden) else {
        u.error(tr("No hay diapositivas visibles"));
        return None;
    };
    let screen = gtk::Window::builder()
        .application(&u.win.application().unwrap())
        .title("Helion Slides")
        .build();
    screen.set_default_size(1024, 576);
    let area = stage::area();
    screen.set_child(Some(&area));
    let presenter = gtk::Window::builder()
        .title(tr("Vista del presentador"))
        .default_width(880)
        .default_height(610)
        .build();
    if solo {
        presenter.set_transient_for(Some(&u.win));
        presenter.set_modal(true)
    }
    let r = Rc::new(Run {
        players: Default::default(),
        lines: deck.slides.iter().map(animation::Timeline::new).collect(),
        elapsed: RefCell::new(vec![0.; deck.slides.len()]),
        deck,
        screen: screen.clone(),
        area: area.clone(),
        index: Cell::new(first),
        step: Cell::new(0),
        last: Cell::new(first),
        since: Cell::new(Instant::now()),
        tick: Cell::new(0.),
        mask: Cell::new(0),
        tool: Cell::new(0),
        laser: Cell::new(None),
        hide_ink: Default::default(),
        ink: Default::default(),
        digits: Default::default(),
        preview: DrawingArea::new(),
        next: DrawingArea::new(),
        notes: label("", "notes"),
        clock: label("", "title-2"),
        timer: Timer::new(),
        pause: Button::from_icon_name("media-playback-pause-symbolic"),
        previous_time: Cell::new(0.),
        previous: Default::default(),
        final_frame: Cell::new(false),
        practice,
        solo,
        outputs: RefCell::new(outputs),
        routed: Cell::new(false),
        holder: Row::new(Vertical, 10),
        ended: Cell::new(false),
        ui: Rc::downgrade(u),
        console: presenter.clone(),
    });
    let weak = Rc::downgrade(&r);
    stage::bind(&area, &r);
    area.set_draw_func(move |_, c, w, h| {
        if let Some(r) = weak.upgrade() {
            r.render(c, w, h)
        }
    });
    let weak = Rc::downgrade(&r);
    let click = gtk::GestureClick::new();
    click.set_button(0);
    click.connect_pressed(move |g, _, x, y| {
        if let Some(r) = weak.upgrade() {
            if r.tool.get() == 4 {
                let (x, y) = r.coords(x, y);
                let mut ink = r.ink.borrow_mut();
                if let Some(j) = ink.iter().rposition(|(_, points)| {
                    points.iter().any(|&(a, b)| (x - a).hypot(y - b) < 14.)
                }) {
                    ink.remove(j);
                }
                r.area.queue_draw();
                r.preview.queue_draw();
                return;
            }
            if r.tool.get() == 1 || r.tool.get() == 2 {
                return;
            }
            if g.current_button() == 3 {
                r.back();
                return;
            }
            let (x, y) = r.coords(x, y);
            let frame = r.frame();
            let slide = &r.deck.slides[r.index.get()];
            let local = r.deck.local_style(r.index.get());
            let d = local.as_ref().unwrap_or(&r.deck);
            for (j, o) in slide.objects.iter().enumerate().rev() {
                if !slide.visible(o) || frame[j].alpha <= 0. {
                    continue;
                }
                let o = frame[j].apply(o, d.w);
                if let Some(url) = render::link_at(d, &o, x, y) {
                    gtk::UriLauncher::new(&url).launch(
                        Some(&r.screen),
                        gio::Cancellable::NONE,
                        |_| {},
                    );
                    return;
                }
                if o.kind == "media" && o.hit(x, y) {
                    r.players.toggle(j, &o, &[&r.area, &r.preview]);
                    return;
                }
            }
            r.advance()
        }
    });
    area.add_controller(click);
    let drag = gtk::GestureDrag::new();
    let weak = Rc::downgrade(&r);
    drag.connect_drag_begin(move |_, x, y| {
        if let Some(r) = weak.upgrade()
            && matches!(r.tool.get(), 1 | 2)
        {
            r.ink
                .borrow_mut()
                .push((r.tool.get(), vec![r.coords(x, y)]))
        }
    });
    let weak = Rc::downgrade(&r);
    drag.connect_drag_update(move |g, dx, dy| {
        if let Some(r) = weak.upgrade()
            && matches!(r.tool.get(), 1 | 2)
            && let Some((x, y)) = g.start_point()
            && let Some((_, p)) = r.ink.borrow_mut().last_mut()
        {
            p.push(r.coords(x + dx, y + dy));
            r.area.queue_draw()
        }
    });
    area.add_controller(drag);
    let motion = gtk::EventControllerMotion::new();
    let weak = Rc::downgrade(&r);
    motion.connect_motion(move |_, x, y| {
        if let Some(r) = weak.upgrade()
            && r.tool.get() == 3
        {
            r.laser.set(Some(r.coords(x, y)));
            r.area.queue_draw()
        }
    });
    area.add_controller(motion);
    r.keys(&screen);
    if console {
        r.build_console()
    }
    let owner = if solo { &presenter } else { &screen };
    let weak = Rc::downgrade(&r);
    owner.connect_close_request(move |_| {
        if let Some(r) = weak.upgrade()
            && !r.ended.replace(true)
        {
            r.players.stop();
            r.record();
            if !r.solo {
                r.console.destroy()
            }
            if !r.solo
                && let Some(u) = r.ui.upgrade()
            {
                u.page.present()
            }
            if r.practice {
                r.results()
            }
        }
        glib::Propagation::Proceed
    });
    if !solo {
        u.win.set_visible(false);
        if let Some(m) = public {
            screen.fullscreen_on_monitor(&m)
        } else {
            screen.fullscreen()
        }
        screen.present();
        let list = gtk::prelude::WidgetExt::display(&screen).monitors();
        let weak = Rc::downgrade(&r);
        let signal = list.connect_items_changed(move |list, _, _, _| {
            if let Some(r) = weak.upgrade() {
                r.holder.set_visible(false);
                r.console.set_visible(false);
                r.outputs.take();
                r.routed.set(false);
                if let Some(m) = list.iter::<gdk::Monitor>().flatten().next() {
                    r.screen.fullscreen_on_monitor(&m);
                    r.screen.present()
                }
            }
        });
        let signal = Cell::new(Some(signal));
        screen.connect_close_request(move |_| {
            if let Some(id) = signal.take() {
                list.disconnect(id)
            }
            glib::Propagation::Proceed
        });
    }
    if console {
        if !solo {
            let weak = Rc::downgrade(&r);
            presenter.connect_close_request(move |_| {
                if let Some(r) = weak.upgrade()
                    && !r.ended.get()
                {
                    r.exit()
                }
                glib::Propagation::Proceed
            });
        }
        if let Some(m) = private {
            presenter.fullscreen_on_monitor(&m)
        }
        r.holder.set_visible(solo);
        presenter.present()
    }
    r.update();
    r.since.set(Instant::now());
    r.timer.start.set(Some(Instant::now()));
    let mut final_draw = true;
    let mut last_clock = Instant::now();
    let run = r.clone();
    glib::timeout_add_local(Duration::from_millis(16), move || {
        if r.ended.get() {
            return glib::ControlFlow::Break;
        }
        r.tick.set(r.since.get().elapsed().as_secs_f64());
        let slide = &r.deck.slides[r.index.get()];
        if r.tick.get() >= r.transition() && slide.objects.iter().any(|o| o.kind == "media") {
            r.players.sync(slide, &r.frame(), &[&r.area, &r.preview])
        }
        let active =
            !r.final_frame.get() && r.tick.get() < r.transition() + r.line().duration(r.step.get());
        if active || final_draw {
            r.area.queue_draw();
            r.preview.queue_draw()
        }
        final_draw = active;
        if console {
            if !r.solo {
                r.guard()
            }
            if last_clock.elapsed() >= Duration::from_millis(150) {
                r.update_clock();
                last_clock = Instant::now()
            }
        }
        glib::ControlFlow::Continue
    });
    Some(run)
}
struct Timer {
    acc: Cell<f64>,
    start: Cell<Option<Instant>>,
}
impl Timer {
    fn new() -> Self {
        Self {
            acc: Cell::new(0.),
            start: Cell::new(Some(Instant::now())),
        }
    }
    fn read(&self) -> f64 {
        self.acc.get() + self.start.get().map_or(0., |t| t.elapsed().as_secs_f64())
    }
    fn toggle(&self) {
        if self.start.get().is_some() {
            self.acc.set(self.read());
            self.start.set(None)
        } else {
            self.start.set(Some(Instant::now()))
        }
    }
}
fn stamp(t: f64) -> String {
    let s = t as usize;
    format!("{:02}:{:02}", s / 60, s % 60)
}
impl Run {
    fn toggle_clock(&self) {
        self.timer.toggle();
        self.pause
            .set_icon_name(if self.timer.start.get().is_none() {
                "media-playback-start-symbolic"
            } else {
                "media-playback-pause-symbolic"
            });
        self.update_clock()
    }
    fn update_clock(&self) {
        let now = self.timer.read();
        let i = self.index.get();
        let t = self.elapsed.borrow()[i] + now - self.previous_time.get();
        let goal = self.deck.slides[i]
            .rehearsal
            .map_or(String::new(), |v| format!(" / {}", stamp(v)));
        let text = format!(
            "{} / {}   ·   {} {}/{}    {}  {}    {}  {}{}",
            i + 1,
            self.deck.slides.len(),
            tr("Paso"),
            self.step.get(),
            self.line().steps(),
            if self.timer.start.get().is_none() {
                "Ⅱ"
            } else {
                "◷"
            },
            stamp(now),
            tr("Diapositiva"),
            stamp(t),
            goal
        );
        let wall = glib::DateTime::now_local()
            .and_then(|d| d.format("%H:%M"))
            .unwrap_or_default();
        let text = format!("{text}     ·     {wall}");
        if self.clock.text() != text {
            self.clock.set_text(&text)
        }
    }
    fn swap(&self) {
        let Some((a, b)) = self.outputs.borrow().clone() else {
            return;
        };
        self.holder.set_visible(false);
        self.routed.set(false);
        self.outputs.replace(Some((b.clone(), a.clone())));
        self.console.set_visible(false);
        self.screen.set_visible(false);
        self.console.unfullscreen();
        self.screen.unfullscreen();
        self.screen.fullscreen_on_monitor(&b);
        self.screen.present();
        self.console.fullscreen_on_monitor(&a);
        self.console.present()
    }
    fn guard(&self) {
        let Some((a, b)) = self.outputs.borrow().clone() else {
            return;
        };
        let display = gtk::prelude::WidgetExt::display(&self.screen);
        let at = |win: &gtk::Window| win.surface().and_then(|s| display.monitor_at_surface(&s));
        let safe = at(&self.screen) == Some(a.clone())
            && at(&self.console) == Some(b.clone())
            && a.geometry().intersect(&b.geometry()).is_none()
            && self.screen.is_fullscreen()
            && self.console.is_fullscreen();
        if safe != self.routed.replace(safe) {
            self.holder.set_visible(safe)
        }
    }
    fn control(self: &Rc<Self>, sym: &str, tip: &str, f: fn(&Run)) -> Button {
        let b = Button::from_icon_name(sym);
        b.set_tooltip_text(Some(tr(tip)));
        let weak = Rc::downgrade(self);
        b.connect_clicked(move |_| {
            if let Some(r) = weak.upgrade() {
                f(&r)
            }
        });
        b
    }
    fn build_console(self: &Rc<Self>) {
        let col = Row::new(Vertical, 12);
        col.add_css_class("connections");
        self.console.set_child(Some(&col));
        let top = Row::new(Horizontal, 6);
        col.append(&top);
        self.clock.set_hexpand(true);
        top.append(&self.clock);
        self.pause.set_tooltip_text(Some(tr("Pausar / reanudar")));
        let weak = Rc::downgrade(self);
        self.pause.connect_clicked(move |_| {
            if let Some(r) = weak.upgrade() {
                r.toggle_clock()
            }
        });
        top.append(&self.pause);
        top.append(&self.control("go-previous-symbolic", "Anterior", Run::back));
        top.append(&self.control("go-next-symbolic", "Siguiente", Run::advance));
        if !self.solo {
            top.append(&self.control(
                "object-flip-horizontal-symbolic",
                "Intercambiar pantallas",
                Run::swap,
            ))
        }
        top.append(&self.control("window-close-symbolic", "Cerrar", Run::exit));
        let views = Row::new(Horizontal, 12);
        col.append(&views);
        for (next, pic) in [(false, &self.preview), (true, &self.next)] {
            pic.set_size_request(270, 205);
            pic.set_hexpand(true);
            pic.set_vexpand(true);
            let weak = Rc::downgrade(self);
            pic.set_draw_func(move |_, c, w, h| {
                if let Some(r) = weak.upgrade() {
                    if !next {
                        r.render(c, w, h)
                    } else if let Some(i) = r.adjacent(1) {
                        canvas::fit(c, &r.deck, w, h, 0.);
                        render::scene(c, &r.deck, i, Some(&r.lines[i].frame(0, 0.)))
                    }
                }
            });
            let stack = Row::new(Vertical, 5);
            stack.append(&label(
                tr(if next { "Siguiente" } else { "Actual" }),
                "heading",
            ));
            stack.append(pic);
            views.append(&stack)
        }
        col.append(&self.holder);
        self.notes.set_wrap(true);
        self.notes.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        self.notes.set_valign(gtk::Align::Start);
        let notes = scroll(&self.notes);
        notes.set_min_content_height(80);
        self.holder.append(&notes);
        let size = gtk::Scale::with_range(Horizontal, 12., 42., 1.);
        let notes = self.notes.clone();
        size.connect_value_changed(move |s| {
            let l = gtk::pango::AttrList::new();
            l.insert(gtk::pango::AttrSize::new((s.value() * 1024.) as i32));
            notes.set_attributes(Some(&l))
        });
        size.set_value(20.);
        self.holder.append(&size);
        let strip = Row::new(Horizontal, 6);
        for (j, s) in self
            .deck
            .slides
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.hidden)
        {
            let b = Button::new();
            let cell = Row::new(Vertical, 3);
            let a = DrawingArea::builder()
                .content_width(114)
                .content_height(64)
                .build();
            let weak = Rc::downgrade(self);
            a.set_draw_func(move |_, c, w, h| {
                if let Some(r) = weak.upgrade() {
                    canvas::fit(c, &r.deck, w, h, 0.);
                    render::scene(c, &r.deck, j, None)
                }
            });
            cell.append(&a);
            cell.append(&label(
                &format!("{}   {}", j + 1, s.rehearsal.map(stamp).unwrap_or_default()),
                "dim-label",
            ));
            b.set_child(Some(&cell));
            let weak = Rc::downgrade(self);
            b.connect_clicked(move |_| {
                if let Some(r) = weak.upgrade() {
                    r.go(j)
                }
            });
            strip.append(&b)
        }
        self.holder.append(
            &gtk::ScrolledWindow::builder()
                .vscrollbar_policy(gtk::PolicyType::Never)
                .child(&strip)
                .build(),
        );
        self.keys(&self.console);
    }
    fn results(&self) {
        let Some(u) = self.ui.upgrade() else { return };
        let (win, col) = tools::dialog(&u, "Ensayar tiempos");
        win.set_default_height(420);
        col.append(&label(&stamp(self.timer.read()), "title-1"));
        let list = Row::new(Vertical, 8);
        let times = self.elapsed.borrow().clone();
        for (j, &t) in times.iter().enumerate().filter(|(_, v)| **v > 0.) {
            list.append(&label(
                &format!("{} {}      {:.1} s", tr("Diapositiva"), j + 1, t),
                "heading",
            ))
        }
        col.append(&scroll(&list));
        let expected = self.deck.clone();
        tools::apply(&u, &win, &col, move |u| {
            if *u.deck.borrow() != expected {
                u.error(tr("La presentación cambió"));
                return;
            }
            u.change(|d, _| {
                for (s, &t) in d.slides.iter_mut().zip(&times) {
                    if t > 0. {
                        s.rehearsal = Some((t * 10.).round() / 10.)
                    }
                }
            })
        })
    }
}
fn monitors(u: &Ui, target: Option<gdk::Monitor>) -> (Option<gdk::Monitor>, Option<gdk::Monitor>) {
    let display = gtk::prelude::WidgetExt::display(&u.win);
    let list = display
        .monitors()
        .iter::<gdk::Monitor>()
        .flatten()
        .collect::<Vec<_>>();
    let current = u.win.surface().and_then(|s| display.monitor_at_surface(&s));
    let public = target
        .filter(|m| list.contains(m))
        .or_else(|| list.iter().find(|m| Some(*m) != current.as_ref()).cloned())
        .or_else(|| list.first().cloned());
    let private = current
        .filter(|m| Some(m) != public.as_ref())
        .or_else(|| list.into_iter().find(|m| Some(m) != public.as_ref()));
    (public, private)
}
pub fn choose(u: &Rc<Ui>) {
    let (w, col) = tools::dialog(u, "Pantallas");
    let list = gtk::prelude::WidgetExt::display(&u.win)
        .monitors()
        .iter::<gdk::Monitor>()
        .flatten()
        .collect::<Vec<_>>();
    if list.is_empty() {
        return;
    }
    let default = monitors(u, None).0;
    let names = list
        .iter()
        .enumerate()
        .map(|(j, m)| {
            format!(
                "{} · {}  {} × {}",
                j + 1,
                m.connector().or_else(|| m.model()).unwrap_or_default(),
                m.geometry().width(),
                m.geometry().height()
            )
        })
        .collect::<Vec<_>>();
    col.append(&label(tr("Pantalla del público"), "heading"));
    let pick = gtk::DropDown::from_strings(&names.iter().map(String::as_str).collect::<Vec<_>>());
    pick.set_selected(
        list.iter()
            .position(|m| Some(m) == default.as_ref())
            .unwrap_or(0) as u32,
    );
    col.append(&picker::menu(
        &pick,
        &names.iter().map(String::as_str).collect::<Vec<_>>(),
        2,
        |b, i| {
            let g = list[i].geometry();
            let scale = (72. / g.width() as f64).min(44. / g.height() as f64);
            let (width, height) = (scale * g.width() as f64, scale * g.height() as f64);
            picker::card(b, &names[i], false, move |c, w, _| {
                c.set_source_rgb(0.28, 0.48, 0.83);
                c.rectangle((w - width) / 2., (54. - height) / 2., width, height);
                let _ = c.fill();
                c.set_source_rgb(1., 1., 1.);
                c.set_font_size(16.);
                c.move_to(w / 2. - 5., 32.);
                let _ = c.show_text(&(i + 1).to_string());
            })
        },
    ));
    let notes = gtk::CheckButton::with_label(tr("Vista del presentador"));
    notes.set_active(list.len() > 1);
    notes.set_sensitive(list.len() > 1);
    col.append(&notes);
    tools::apply(u, &w, &col, move |u| {
        launch(
            u,
            u.index.get(),
            notes.is_active(),
            false,
            list.get(pick.selected() as usize).cloned(),
        );
    })
}
pub fn rehearse(u: &Rc<Ui>) {
    launch(u, 0, true, true, None);
}
pub fn start(u: &Rc<Ui>, index: usize, console: bool) {
    launch(u, index, console, false, None);
}
#[test]
#[ignore = "requires a dedicated graphical session with two separate monitors"]
fn dual_output() {
    fn wait(ms: u64) {
        let ctx = glib::MainContext::default();
        let until = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < until {
            ctx.iteration(false);
            std::thread::sleep(Duration::from_millis(2))
        }
    }
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.HelionSlides.Test")
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    build(&app);
    wait(600);
    let u = WINDOWS.with_borrow(|v| v[0].clone());
    let mut d = u.deck.borrow_mut();
    d.slides[0].notes = "Privado".into();
    d.slides[0].objects[0].effect = 2;
    d.slides.push(Slide::layout(1));
    drop(d);
    let r = launch(&u, 0, true, false, None).unwrap();
    wait(1200);
    assert!(!r.solo);
    let check = || {
        for win in [&r.screen, &r.console] {
            let d = gtk::prelude::WidgetExt::display(win);
            eprintln!(
                "monitor {:?} fullscreen {}",
                win.surface()
                    .and_then(|s| d.monitor_at_surface(&s))
                    .map(|m| m.geometry()),
                win.is_fullscreen()
            )
        }
        assert!(r.holder.is_visible() && r.routed.get());
        assert_eq!(r.notes.root(), r.console.root());
        assert_eq!(r.screen.child(), Some(r.area.clone().upcast()));
    };
    check();
    let first = r.outputs.borrow().clone().unwrap().0;
    assert_eq!(r.frame()[0].alpha, 0.);
    r.advance();
    wait(600);
    assert_eq!(r.frame()[0].alpha, 1.);
    r.back();
    assert_eq!(r.frame()[0].alpha, 0.);
    r.swap();
    assert!(!r.holder.is_visible());
    wait(1500);
    check();
    assert_ne!(first, r.outputs.borrow().clone().unwrap().0);
    if let Some(flag) = std::env::var_os("SLIDES_TEST_HOTPLUG") {
        fs::write(flag, first.connector().unwrap().as_bytes()).unwrap();
        wait(2200);
        assert!(!r.console.is_visible());
        assert!(!r.holder.is_visible());
        assert!(r.screen.is_visible() && r.screen.is_fullscreen());
        assert!(r.outputs.borrow().is_none());
        r.advance();
        assert_eq!(r.step.get(), 1);
    }
    r.exit();
    wait(100);
    assert!(r.ended.get());
}
#[test]
fn paused_time_is_excluded() {
    let timer = Timer::new();
    timer
        .start
        .set(Some(Instant::now() - Duration::from_secs(3)));
    timer.toggle();
    let paused = timer.read();
    assert!(paused >= 3.);
    assert_eq!(timer.read(), paused);
    timer.toggle();
    assert!(timer.start.get().is_some());
    assert!(timer.read() >= paused);
}
