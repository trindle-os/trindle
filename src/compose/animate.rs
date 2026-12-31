//! Windows that move rather than jump.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use smithay::backend::renderer::element::surface::WaylandSurfaceTexture;
use smithay::backend::renderer::element::utils::{Relocate, RelocateRenderElement};
use smithay::backend::renderer::element::{
    AsRenderElements, Element, Id, Kind, RenderElement, UnderlyingStorage,
};
use smithay::backend::renderer::utils::{CommitCounter, DamageSet, OpaqueRegions};
use smithay::backend::renderer::{Color32F, Frame, ImportAll, ImportMem, Renderer, RendererSuper, Texture};
use smithay::output::Output;
use smithay::reexports::wayland_server::backend::ObjectId;
use smithay::utils::{Buffer as BufferCoords, Logical, Physical, Point, Rectangle, Scale, Size, Transform};

use trindle_toolkit::motion::Ease;

use crate::shell::{WindowElement, WindowRenderElement};

const SMALL: f64 = 0.92;
const TINY: f64 = 0.08;

static ENABLED: AtomicBool = AtomicBool::new(true);

pub fn disable() {
    ENABLED.store(false, Ordering::Relaxed);
}

fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed) && pace().moves()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    pub time: Duration,
    pub ease: Ease,
    pub reduced: bool,
}

impl Pace {
    pub fn moves(&self) -> bool {
        !self.reduced && !self.time.is_zero()
    }

    pub fn at(&self, start: Instant) -> f64 {
        self.at_from(start, Instant::now())
    }

    pub fn at_from(&self, start: Instant, now: Instant) -> f64 {
        self.share(now.saturating_duration_since(start))
    }

    fn share(&self, gone: Duration) -> f64 {
        if !self.moves() {
            return 1.0;
        }
        f64::from(self.ease.at(gone.as_secs_f32() / self.time.as_secs_f32()))
    }
}

pub fn pace() -> Pace {
    static KEPT: std::sync::Mutex<Option<(u64, Pace)>> = std::sync::Mutex::new(None);
    crate::config::kept_until_reread(&KEPT, || {
        let layers = crate::common::sheet::layers();
        let light = crate::common::sheet::asked_light();
        let n = |name: &str, most: f32| layers.number(name, light, 0.0, most);
        Pace {
            time: Duration::from_millis(n("trindle-motion-time", 1000.0).unwrap_or(240.0) as u64),
            ease: if n("trindle-motion-ease", 1.0).unwrap_or(0.0) >= 0.5 { Ease::Cubic } else { Ease::Out },
            reduced: n("trindle-reduce-motion", 1.0).unwrap_or(0.0) >= 0.5 || light_drawing(),
        }
    })
}

fn light_drawing() -> bool {
    std::env::var("TRINDLE_DRAWING").is_ok_and(|d| d == "light")
}

pub struct Faded<R: Renderer> {
    inner: Rc<WindowRenderElement<R>>,
    alpha: f32,
}

impl<R> Element for Faded<R>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: 'static,
{
    fn id(&self) -> &Id {
        self.inner.id()
    }
    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }
    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.inner.src()
    }
    fn transform(&self) -> Transform {
        self.inner.transform()
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(scale, commit)
    }
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        if self.alpha < 1.0 {
            OpaqueRegions::default()
        } else {
            self.inner.opaque_regions(scale)
        }
    }
    fn alpha(&self) -> f32 {
        self.inner.alpha() * self.alpha
    }
    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<R> RenderElement<R> for Faded<R>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: 'static,
{
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
    ) -> Result<(), R::Error> {
        if self.alpha >= 1.0 {
            return self.inner.draw(frame, src, dst, damage, opaque_regions);
        }
        let alpha = self.alpha();
        match &*self.inner {
            WindowRenderElement::Window(surface) => match surface.texture() {
                WaylandSurfaceTexture::Texture(texture) => {
                    frame.render_texture_from_to(texture, src, dst, damage, &[], surface.transform(), alpha)
                }
                WaylandSurfaceTexture::SolidColor(colour) => frame.draw_solid(dst, damage, *colour * alpha),
            },
            WindowRenderElement::Decoration(bar) => frame.draw_solid(dst, damage, bar.color() * alpha),
            WindowRenderElement::Picture(picture) => {
                frame.render_texture_from_to(picture.texture(), src, dst, damage, &[], Transform::Normal, alpha)
            }
            other => other.draw(frame, src, dst, damage, opaque_regions),
        }
    }

    fn underlying_storage(&self, renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        if self.alpha >= 1.0 {
            self.inner.underlying_storage(renderer)
        } else {
            None
        }
    }
}

pub struct Scaled<E> {
    inner: E,
    origin: Point<i32, Physical>,
    by: (f64, f64),
}

impl<E> Scaled<E> {
    fn stretched(inner: E, origin: Point<i32, Physical>, by: (f64, f64)) -> Self {
        Scaled { inner, origin, by }
    }

    fn plain(&self) -> bool {
        self.by == (1.0, 1.0)
    }

    fn place(&self, point: Point<i32, Physical>) -> Point<i32, Physical> {
        ((point - self.origin).to_f64().upscale(self.by) + self.origin.to_f64()).to_i32_round()
    }
}

impl<E: Element> Element for Scaled<E> {
    fn id(&self) -> &Id {
        self.inner.id()
    }
    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }
    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.inner.src()
    }
    fn transform(&self) -> Transform {
        self.inner.transform()
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        let geo = self.inner.geometry(scale);
        if self.plain() {
            return geo;
        }
        let mut out = Rectangle::from_extremities(self.place(geo.loc), self.place(geo.loc + geo.size.to_point()));
        out.size.w = out.size.w.max(geo.size.w.min(1));
        out.size.h = out.size.h.max(geo.size.h.min(1));
        out
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        let damage = self.inner.damage_since(scale, commit);
        if self.plain() {
            return damage;
        }
        damage.into_iter().map(|r| r.to_f64().upscale(self.by).to_i32_up()).collect()
    }
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        let opaque = self.inner.opaque_regions(scale);
        if self.plain() {
            return opaque;
        }
        opaque.into_iter().map(|r| r.to_f64().upscale(self.by).to_i32_down()).collect()
    }
    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }
    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<R: Renderer, E: RenderElement<R>> RenderElement<R> for Scaled<E> {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
    ) -> Result<(), R::Error> {
        self.inner.draw(frame, src, dst, damage, opaque_regions)
    }

    fn underlying_storage(&self, renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        self.inner.underlying_storage(renderer)
    }
}

pub type Moving<R> = RelocateRenderElement<Scaled<Faded<R>>>;

#[derive(Clone)]
pub struct Kept<T> {
    id: Id,
    commit: CommitCounter,
    texture: Option<T>,
    colour: Color32F,
    src: Rectangle<f64, BufferCoords>,
    geo: Rectangle<i32, Physical>,
    transform: Transform,
    alpha: f32,
}

impl<T: Texture + 'static> Element for Kept<T> {
    fn id(&self) -> &Id {
        &self.id
    }
    fn current_commit(&self) -> CommitCounter {
        self.commit
    }
    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.src
    }
    fn transform(&self) -> Transform {
        self.transform
    }
    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.geo
    }
    fn alpha(&self) -> f32 {
        self.alpha
    }
}

impl<R, T> RenderElement<R> for Kept<T>
where
    R: Renderer<TextureId = T>,
    T: Texture + 'static,
{
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
    ) -> Result<(), R::Error> {
        match &self.texture {
            Some(t) => frame.render_texture_from_to(t, src, dst, damage, &[], self.transform, self.alpha),
            None => frame.draw_solid(dst, damage, self.colour * self.alpha),
        }
    }
}

pub type KeptMoving<R> = RelocateRenderElement<Scaled<Kept<<R as RendererSuper>::TextureId>>>;

fn keep<R>(piece: &WindowRenderElement<R>, scale: Scale<f64>) -> Kept<R::TextureId>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + 'static,
{
    let (texture, colour) = match piece {
        WindowRenderElement::Window(surface) => match surface.texture() {
            WaylandSurfaceTexture::Texture(t) => (Some(t.clone()), Color32F::TRANSPARENT),
            WaylandSurfaceTexture::SolidColor(c) => (None, *c),
        },
        WindowRenderElement::Decoration(bar) => (None, bar.color()),
        WindowRenderElement::Picture(picture) => (Some(picture.texture().clone()), Color32F::TRANSPARENT),
        _ => (None, Color32F::TRANSPARENT),
    };
    Kept {
        id: Id::new(),
        commit: CommitCounter::default(),
        texture,
        colour,
        src: piece.src(),
        geo: piece.geometry(scale),
        transform: piece.transform(),
        alpha: piece.alpha(),
    }
}

#[allow(clippy::mutable_key_type)]
fn remember<R>(output: &Output, id: ObjectId, pieces: &[Rc<WindowRenderElement<R>>], scale: Scale<f64>)
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + 'static,
{
    let sig = || pieces.iter().map(|p| (p.id().clone(), p.current_commit(), p.geometry(scale)));
    LAST.with(|l| {
        let mut l = l.borrow_mut();
        let name = output.name();
        if !l.contains_key(&name) {
            l.insert(name.clone(), HashMap::new());
        }
        let windows = l.get_mut(&name).expect("just made");
        if windows.get(&id).and_then(|b| b.downcast_ref::<Last<R::TextureId>>()).is_some_and(|last| last.is_still(sig())) {
            return;
        }
        let kept = pieces.iter().map(|p| keep(p, scale)).collect();
        windows.insert(id, Box::new(Last { sig: sig().collect(), kept }));
    });
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    alpha: f32,
    origin: Point<i32, Physical>,
    by: (f64, f64),
    shift: Point<i32, Physical>,
}

impl Look {
    fn still(origin: Point<i32, Physical>) -> Look {
        Look { alpha: 1.0, origin, by: (1.0, 1.0), shift: Point::default() }
    }
}

fn moving<R>(pieces: &[Rc<WindowRenderElement<R>>], look: Look) -> Vec<Moving<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: 'static,
{
    pieces.iter()
        .map(|p| Faded { inner: p.clone(), alpha: look.alpha })
        .map(|e| Scaled::stretched(e, look.origin, look.by))
        .map(|e| RelocateRenderElement::from_element(e, look.shift, Relocate::Relative))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Arriving {
    Opening,
    Restoring(Point<f64, Logical>),
    Aside(f64),
    Reshaping { from: Rectangle<f64, Logical>, to: Size<f64, Logical> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Leaving {
    Closing,
    IntoTab(Point<f64, Logical>),
    Aside(f64),
}

#[derive(Default)]
struct Motion(RefCell<Option<(Instant, Arriving)>>);

thread_local! {
    static LAST: RefCell<HashMap<String, HashMap<ObjectId, Box<dyn std::any::Any>>>> = RefCell::new(HashMap::new());
    static GOING: RefCell<Vec<(ObjectId, Instant, Leaving)>> = const { RefCell::new(Vec::new()) };
    static MOVED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

fn moved() {
    MOVED.with(|m| m.set(Some(Instant::now())));
}

pub fn moving_now() -> bool {
    MOVED.with(|m| m.get()).is_some_and(|at| at.elapsed() < Duration::from_millis(50))
}

fn key(window: &WindowElement) -> Option<ObjectId> {
    use smithay::reexports::wayland_server::Resource;
    window.wl_surface().map(|s| s.id())
}

fn set(window: &WindowElement, kind: Option<Arriving>) {
    let motion = window.user_data().get_or_insert(Motion::default);
    *motion.0.borrow_mut() = kind.map(|k| (Instant::now(), k));
}

fn motion(window: &WindowElement) -> Option<(Instant, Arriving)> {
    window.user_data().get::<Motion>().and_then(|m| *m.0.borrow())
}

pub fn tab_point(output_geo: Rectangle<i32, Logical>) -> Point<f64, Logical> {
    (output_geo.loc.x as f64 + output_geo.size.w as f64 / 2.0, (output_geo.loc.y + output_geo.size.h) as f64).into()
}

pub fn restoring(window: &WindowElement, tab: Point<f64, Logical>) {
    arrive(window, Arriving::Restoring(tab));
}

pub fn sliding_in(window: &WindowElement, forward: bool) {
    arrive(window, Arriving::Aside(if forward { 1.0 } else { -1.0 }));
}

fn arrive(window: &WindowElement, how: Arriving) {
    if let Some(id) = key(window) {
        call_back(&id);
    }
    if enabled() {
        set(window, Some(how));
    }
}

pub fn minimizing(window: &WindowElement, tab: Point<f64, Logical>) {
    go(window, Leaving::IntoTab(tab));
}

pub fn holds_still(window: &WindowElement) {
    if let Some(id) = key(window) {
        call_back(&id);
    }
    if window.user_data().get::<Motion>().is_some() {
        set(window, None);
    }
}

#[cfg(test)]
pub fn seen(window: &WindowElement) {
    if window.user_data().get::<Motion>().is_none() {
        set(window, None);
    }
}

#[cfg(test)]
pub fn is_moving(window: &WindowElement) -> bool {
    motion(window).is_some() || key(window).is_some_and(|id| GOING.with(|g| g.borrow().iter().any(|(w, _, _)| *w == id)))
}

pub fn sliding_out(window: &WindowElement, forward: bool) {
    go(window, Leaving::Aside(if forward { -1.0 } else { 1.0 }));
}

pub fn closing(window: &WindowElement) {
    go(window, Leaving::Closing);
}

pub fn reshaping(window: &WindowElement, from: Rectangle<i32, Logical>, to: Rectangle<i32, Logical>) {
    if !enabled() || from == to || from.size.is_empty() {
        return;
    }
    let Some(before) = window.user_data().get::<Motion>() else { return };
    let from = match *before.0.borrow() {
        Some((start, Arriving::Reshaping { from: was, to: size })) => {
            between(was, Rectangle::new(from.loc.to_f64(), size), pace().at(start))
        }
        _ => from.to_f64(),
    };
    set(window, Some(Arriving::Reshaping { from, to: to.size.to_f64() }));
}

pub fn is_reshaping(window: &WindowElement) -> bool {
    motion(window).is_some_and(|(_, how)| matches!(how, Arriving::Reshaping { .. }))
}

fn between(from: Rectangle<f64, Logical>, to: Rectangle<f64, Logical>, p: f64) -> Rectangle<f64, Logical> {
    let at = |a: f64, b: f64| a + (b - a) * p;
    Rectangle::new(
        (at(from.loc.x, to.loc.x), at(from.loc.y, to.loc.y)).into(),
        (at(from.size.w, to.size.w), at(from.size.h, to.size.h)).into(),
    )
}

fn go(window: &WindowElement, how: Leaving) {
    let Some(id) = key(window) else { return };
    if !enabled() {
        if how == Leaving::Closing {
            forget(&id);
        }
        return;
    }
    set(window, None);
    send_away(id, how);
}

fn send_away(id: ObjectId, how: Leaving) {
    GOING.with(|g| {
        let mut g = g.borrow_mut();
        g.retain(|(w, _, _)| *w != id);
        g.push((id, Instant::now(), how));
    });
}

fn call_back(id: &ObjectId) {
    GOING.with(|g| g.borrow_mut().retain(|(w, _, _)| w != id));
}

fn forget(id: &ObjectId) {
    LAST.with(|l| l.borrow_mut().values_mut().for_each(|windows| drop(windows.remove(id))));
}

fn settle(done: &[(ObjectId, bool)]) {
    GOING.with(|g| g.borrow_mut().retain(|(w, _, _)| !done.iter().any(|(d, _)| d == w)));
    for (id, closed) in done {
        if *closed {
            forget(id);
        }
    }
}

struct Last<T> {
    sig: Vec<(Id, CommitCounter, Rectangle<i32, Physical>)>,
    kept: Vec<Kept<T>>,
}

impl<T> Last<T> {
    fn is_still(&self, now: impl ExactSizeIterator<Item = (Id, CommitCounter, Rectangle<i32, Physical>)>) -> bool {
        self.sig.len() == now.len() && self.sig.iter().zip(now).all(|(a, b)| *a == b)
    }
}

fn middle<R>(pieces: &[Rc<WindowRenderElement<R>>], scale: Scale<f64>) -> Point<i32, Physical>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: 'static,
{
    let area = pieces.iter().map(|p| p.geometry(scale)).reduce(|a, b| a.merge(b)).unwrap_or_default();
    area.loc + Point::from((area.size.w / 2, area.size.h / 2))
}

fn to_local(point: Point<f64, Logical>, output_geo: Rectangle<i32, Logical>, scale: Scale<f64>) -> Point<i32, Physical> {
    (point - output_geo.loc.to_f64()).to_physical(scale).to_i32_round()
}

fn aside(output_geo: Rectangle<i32, Logical>, scale: Scale<f64>, side: f64, p: f64) -> Point<i32, Physical> {
    Point::from(((output_geo.size.w as f64 * scale.x * side * p).round() as i32, 0))
}

fn arriving_look(how: Arriving, p: f64, centre: Point<i32, Physical>, frame: Rectangle<i32, Logical>,
                 output_geo: Rectangle<i32, Logical>, scale: Scale<f64>) -> Look {
    let shown = Look { alpha: p as f32, ..Look::still(centre) };
    match how {
        Arriving::Opening => Look { by: (SMALL + (1.0 - SMALL) * p, SMALL + (1.0 - SMALL) * p), ..shown },
        Arriving::Restoring(tab) => {
            let away = to_local(tab, output_geo, scale) - centre;
            let q = 1.0 - p;
            let by = TINY + (1.0 - TINY) * p;
            Look { by: (by, by), shift: Point::from(((away.x as f64 * q) as i32, (away.y as f64 * q) as i32)), ..shown }
        }
        Arriving::Aside(side) => Look { shift: aside(output_geo, scale, side, 1.0 - p), ..shown },
        Arriving::Reshaping { from, to } => {
            let now = between(from, Rectangle::new(frame.loc.to_f64(), to), p);
            let origin = to_local(frame.loc.to_f64(), output_geo, scale);
            let across = |want: f64, has: i32| if has > 0 { want / f64::from(has) } else { 1.0 };
            Look {
                alpha: 1.0,
                origin,
                by: (across(now.size.w, frame.size.w), across(now.size.h, frame.size.h)),
                shift: to_local(now.loc, output_geo, scale) - origin,
            }
        }
    }
}

pub fn window<R>(
    output: &Output,
    output_geo: Rectangle<i32, Logical>,
    window: &WindowElement,
    renderer: &mut R,
    location: Point<i32, Physical>,
    frame: Rectangle<i32, Logical>,
    scale: Scale<f64>,
) -> Vec<Moving<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Send + 'static,
{
    if window.user_data().get::<Motion>().is_none() {
        set(window, enabled().then_some(Arriving::Opening));
    }
    let pieces: Vec<Rc<WindowRenderElement<R>>> =
        AsRenderElements::<R>::render_elements::<WindowRenderElement<R>>(window, renderer, location, scale, 1.0)
            .into_iter().map(Rc::new).collect();
    if let Some(id) = key(window).filter(|_| enabled()) {
        remember(output, id, &pieces, scale);
    }
    let centre = middle(&pieces, scale);
    let look = match motion(window) {
        Some((start, how)) => {
            let p = pace().at(start);
            if p >= 1.0 {
                set(window, None);
                Look::still(centre)
            } else {
                moved();
                arriving_look(how, p, centre, frame, output_geo, scale)
            }
        }
        None => Look::still(centre),
    };
    moving(&pieces, look)
}

fn leaving_look(how: Leaving, p: f64, centre: Point<i32, Physical>, output_geo: Rectangle<i32, Logical>, scale: Scale<f64>) -> Look {
    let gone = Look { alpha: (1.0 - p) as f32, ..Look::still(centre) };
    match how {
        Leaving::Closing => {
            let by = 1.0 - (1.0 - SMALL) * p;
            Look { by: (by, by), ..gone }
        }
        Leaving::IntoTab(tab) => {
            let to = to_local(tab, output_geo, scale) - centre;
            let by = 1.0 - (1.0 - TINY) * p;
            Look { by: (by, by), shift: Point::from(((to.x as f64 * p) as i32, (to.y as f64 * p) as i32)), ..gone }
        }
        Leaving::Aside(side) => Look { shift: aside(output_geo, scale, side, p), ..gone },
    }
}

pub fn going<R>(output: &Output, output_geo: Rectangle<i32, Logical>, scale: Scale<f64>) -> Vec<KeptMoving<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + 'static,
{
    let mut out = Vec::new();
    let going: Vec<(ObjectId, Instant, Leaving)> = GOING.with(|g| g.borrow().clone());
    let mut done = Vec::new();
    for (id, start, how) in going {
        let p = pace().at(start);
        if p >= 1.0 {
            done.push((id, how == Leaving::Closing));
            continue;
        }
        let kept: Option<Vec<Kept<R::TextureId>>> = LAST.with(|l| {
            l.borrow().get(&output.name()).and_then(|windows| windows.get(&id))
                .and_then(|b| b.downcast_ref::<Last<R::TextureId>>()).map(|last| last.kept.clone())
        });
        let Some(kept) = kept else { continue };
        moved();
        let area = kept.iter().map(|k| k.geo).reduce(|a, b| a.merge(b)).unwrap_or_default();
        let centre = area.loc + Point::from((area.size.w / 2, area.size.h / 2));
        let look = leaving_look(how, p, centre, output_geo, scale);
        out.extend(kept.into_iter().map(|mut k| {
            k.alpha *= look.alpha;
            let e = Scaled::stretched(k, look.origin, look.by);
            RelocateRenderElement::from_element(e, look.shift, Relocate::Relative)
        }));
    }
    settle(&done);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::backend::renderer::element::solid::{SolidColorBuffer, SolidColorRenderElement};

    fn piece(buffer: &SolidColorBuffer, x: i32, y: i32) -> SolidColorRenderElement {
        SolidColorRenderElement::from_buffer(buffer, (x, y), 1.0, 1.0, Kind::Unspecified)
    }

    #[test]
    fn pieces_that_meet_still_meet_when_scaled() {
        let corner = SolidColorBuffer::new((11, 11), [1.0; 4]);
        let side = SolidColorBuffer::new((300, 1), [1.0; 4]);
        let origin = Point::from((400, 300));
        for step in 0..=100 {
            let by = SMALL + (1.0 - SMALL) * step as f64 / 100.0;
            for x in [103, 217, 350] {
                let a = Scaled::stretched(piece(&corner, x, 120), origin, (by, by)).geometry(Scale::from(1.0));
                let b = Scaled::stretched(piece(&side, x + 11, 120), origin, (by, by)).geometry(Scale::from(1.0));
                assert_eq!(a.loc.x + a.size.w, b.loc.x, "by {by} at {x}");
                assert_eq!(a.loc.y, b.loc.y);
                assert_eq!(b.size.h, 1, "by {by} at {x}");
            }
        }
    }

    fn paced(reduced: bool) -> Pace {
        Pace { time: Duration::from_millis(240), ease: Ease::Out, reduced }
    }

    #[test]
    fn the_compositor_takes_the_sheets_one_motion_time_and_easing() {
        let sheet = trindle_toolkit::theme::sheet();
        let pace = pace();
        assert_eq!(pace.time, sheet.motion_time);
        assert_eq!(pace.ease, if sheet.motion_ease_both { Ease::Cubic } else { Ease::Out });
        let half = paced(false).share(Duration::from_millis(120));
        assert_eq!(half, f64::from(Ease::Out.at(0.5)), "the toolkit's easing, not one of the compositor's own");
    }

    #[test]
    fn with_motion_reduced_every_window_motion_is_over_at_once() {
        let pace = paced(true);
        assert!(!pace.moves());
        assert_eq!(pace.at(crate::rig::origin()), 1.0);
        assert!(!Pace { time: Duration::ZERO, ..paced(false) }.moves(), "a time of nought is no motion");
    }

    fn screen() -> Rectangle<i32, Logical> {
        Rectangle::new((0, 0).into(), (1000, 800).into())
    }

    #[test]
    fn a_window_glides_from_its_old_frame_to_its_new_one() {
        let from = Rectangle::new((100.0, 100.0).into(), (400.0, 300.0).into());
        let frame = Rectangle::new((0, 0).into(), (1000, 800).into());
        let how = Arriving::Reshaping { from, to: (1000.0, 800.0).into() };
        let start = arriving_look(how, 0.0, Point::default(), frame, screen(), Scale::from(1.0));
        assert_eq!(start.by, (0.4, 0.375), "it starts at its old size");
        assert_eq!(start.shift, Point::from((100, 100)), "and where it stood");
        assert_eq!(start.alpha, 1.0);
        let half = arriving_look(how, 0.5, Point::default(), frame, screen(), Scale::from(1.0));
        assert!(half.by.0 > 0.4 && half.by.0 < 1.0 && half.shift.x > 0 && half.shift.x < 100, "{half:?}");
        let end = arriving_look(how, 1.0, Point::default(), frame, screen(), Scale::from(1.0));
        assert_eq!((end.by, end.shift), ((1.0, 1.0), Point::default()), "it ends where it now is");
        let mid = between(from, frame.to_f64(), 0.5);
        assert_eq!(mid, Rectangle::new((50.0, 50.0).into(), (700.0, 550.0).into()));
    }

    #[test]
    fn windows_slide_aside_as_the_desktop_changes() {
        let away = leaving_look(Leaving::Aside(-1.0), 0.5, Point::default(), screen(), Scale::from(1.0));
        assert_eq!((away.shift, away.alpha), (Point::from((-500, 0)), 0.5), "going forward, the old desktop slides off to the left");
        let coming = arriving_look(Arriving::Aside(1.0), 0.5, Point::default(), screen(), screen(), Scale::from(1.0));
        assert_eq!((coming.shift, coming.alpha), (Point::from((500, 0)), 0.5), "and the new one comes in from the right");
        let there = arriving_look(Arriving::Aside(1.0), 1.0, Point::default(), screen(), screen(), Scale::from(1.0));
        assert_eq!(there, Look::still(Point::default()));
    }

    fn stored(id: &ObjectId) {
        LAST.with(|l| drop(l.borrow_mut().entry("DP-1".into()).or_default().insert(id.clone(), Box::new(0u8))));
    }

    fn is_stored(id: &ObjectId) -> bool {
        LAST.with(|l| l.borrow().values().any(|w| w.contains_key(id)))
    }

    fn is_going(id: &ObjectId) -> bool {
        GOING.with(|g| g.borrow().iter().any(|(w, _, _)| w == id))
    }

    #[test]
    fn a_closed_window_is_gone_from_both_lists_when_its_way_out_is_over() {
        let id = ObjectId::null();
        stored(&id);
        send_away(id.clone(), Leaving::Closing);
        assert!(is_going(&id) && is_stored(&id));
        settle(&[(id.clone(), true)]);
        assert!(!is_going(&id), "a closed window kept going for ever");
        assert!(!is_stored(&id), "a closed window's pictures were never forgotten");
    }

    #[test]
    fn a_minimized_window_keeps_what_it_showed_and_a_restore_cancels_its_going() {
        let id = ObjectId::null();
        stored(&id);
        send_away(id.clone(), Leaving::IntoTab((10.0, 20.0).into()));
        call_back(&id);
        assert!(!is_going(&id), "a restored window was still going away");
        send_away(id.clone(), Leaving::IntoTab((10.0, 20.0).into()));
        settle(&[(id.clone(), false)]);
        assert!(!is_going(&id));
        assert!(is_stored(&id), "a minimized window lost its pictures before coming back");
        forget(&id);
    }

    #[test]
    fn what_a_window_showed_is_rebuilt_only_when_a_piece_changed() {
        let (a, b) = (Id::new(), Id::new());
        let place = Rectangle::new((0, 0).into(), (10, 10).into());
        let last = Last::<()> { sig: vec![(a.clone(), CommitCounter::default(), place)], kept: Vec::new() };
        let same = vec![(a.clone(), CommitCounter::default(), place)];
        assert!(last.is_still(same.into_iter()));
        assert!(!last.is_still(vec![(b, CommitCounter::default(), place)].into_iter()));
        assert!(!last.is_still(vec![(a.clone(), CommitCounter::default(), Rectangle::new((1, 0).into(), (10, 10).into()))].into_iter()));
        assert!(!last.is_still(Vec::new().into_iter()));
    }
}
