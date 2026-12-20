//! Desktop snapshots are isolated from the glass renderer. Paint the parent mask
//! first, restoring the live pixels in every child before applying its own clock.
use super::*;
use gpui::{Bounds, Pixels};
use std::rc::Rc;

#[derive(Default)]
pub(super) struct Compositor {
    pub(super) collecting: Option<usize>,
    pub(super) origins: Rc<Cell<[[f32; 2]; 3]>>,
    pub(super) regions: Rc<RefCell<Vec<Region>>>,
    slots: Rc<RefCell<Vec<AuraLayer>>>,
}

#[derive(Clone, Copy)]
pub(super) struct Region {
    bounds: Bounds<Pixels>,
    radius: f32,
}

impl Region {
    fn clipped(bounds: Bounds<Pixels>, radius: f32, w: &Window) -> Option<Self> {
        let bounds = bounds.intersect(&w.content_mask().bounds);
        (bounds.size.width >= px(2.) && bounds.size.height >= px(2.))
            .then_some(Self { bounds, radius })
    }
}

pub(super) fn paint(slot: &AuraLayer, mode: i32, mut a: Params, b: Bounds<Pixels>, w: &mut Window) {
    a[0] = [0., 0., -(100 + mode) as f32, w.scale_factor()];
    let mut bytes = [0u8; 336];
    for (chunk, v) in bytes.chunks_exact_mut(4).zip(a.into_iter().flatten()) {
        chunk.copy_from_slice(&v.to_le_bytes())
    }
    slot.paint(b, bytes, w)
}

impl Motion {
    // Record the actual centers of Theme, Surface and Accent after layout.
    pub fn anchor(&self, what: usize) -> gpui::AnyElement {
        let centers = self.compositor.origins.clone();
        gpui::canvas(
            move |b, _, _| {
                let mut coords = centers.get();
                let p = b.center();
                coords[what] = [p.x.into(), p.y.into()];
                centers.set(coords);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .into_any_element()
    }

    fn marker(&self, radius: f32, layer: bool) -> Option<gpui::AnyElement> {
        let play = self.compositor.collecting?;
        if play == 0 || (play == 2 && !layer) {
            return None;
        }
        let regions = self.compositor.regions.clone();
        Some(
            gpui::canvas(
                move |b, w, _| {
                    if layer {
                        // The viewport clips the draw, not the original wave geometry.
                        regions.borrow_mut().push(Region { bounds: b, radius });
                    } else if let Some(region) = Region::clipped(b, radius, w) {
                        regions.borrow_mut().push(region);
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .into_any_element(),
        )
    }
    pub fn layer(&self, r: f32) -> Option<gpui::AnyElement> {
        self.marker(r, true)
    }
    pub fn part(&self, r: f32) -> Option<gpui::AnyElement> {
        self.marker(r, false)
    }

    // Read the original child layout instead of adding wrappers to controls.
    pub fn controls(&self, row: Div, radius: f32) -> Div {
        if !matches!(self.compositor.collecting, Some(1 | 3)) {
            return row;
        }
        let regions = self.compositor.regions.clone();
        row.on_children_prepainted(move |children, w, _| {
            regions.borrow_mut().extend(
                children
                    .into_iter()
                    .filter_map(|b| Region::clipped(b, radius, w)),
            );
        })
    }
    pub fn compose(&self) -> Option<gpui::AnyElement> {
        let fx = self.reveal.as_ref()?.frame();
        let regions = self.compositor.regions.clone();
        let slots = self.compositor.slots.clone();
        Some(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, _, w, _| {
                    // Snapshot 0 holds the previous theme. Snapshot 1 is reused only
                    // after all window animations have finished painting this frame.
                    let regions = regions.borrow();
                    let mut slots = slots.borrow_mut();
                    let mut next = 0;
                    let mut draw = |mode, params, b| {
                        if slots.len() == next {
                            slots.push(AuraLayer::default())
                        }
                        paint(&slots[next], mode, params, b, w);
                        next += 1;
                    };
                    if !regions.is_empty() {
                        draw(4, blank(), bounds);
                    }
                    let screen = Region { bounds, radius: 0. };
                    let mut painted = Vec::new();
                    for (i, region) in std::iter::once(&screen).chain(regions.iter()).enumerate() {
                        let b = region.bounds;
                        let params = fx.params(
                            i,
                            [
                                b.origin.x.into(),
                                b.origin.y.into(),
                                b.size.width.into(),
                                b.size.height.into(),
                            ],
                        );
                        if painted.iter().any(|other| b.intersects(other)) {
                            let mut live = blank();
                            live[9][0] = region.radius;
                            draw(6, live, b);
                        }
                        if let Some(mut a) = params {
                            a[9][0] = region.radius;
                            draw(3, a, b);
                            painted.push(b);
                        }
                    }
                },
            )
            .absolute()
            .inset_0()
            .into_any_element(),
        )
    }
}
