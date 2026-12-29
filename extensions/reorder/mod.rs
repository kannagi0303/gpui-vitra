use crate::motion::{Position, progress};
pub const REFLOW_MS: u64 = 250;

pub fn flip(
    first: Position,
    last: Position,
    elapsed: std::time::Duration,
    reduced: bool,
) -> Position {
    let t = progress(REFLOW_MS, elapsed, reduced);
    let remaining = 1. - crate::motion::cubic_bezier(0.25, 0.1, 0.25, 1.)(t);
    (
        last.0 + (first.0 - last.0) * remaining,
        last.1 + (first.1 - last.1) * remaining,
    )
}

/// Stable item IDs are 0..N. The committed order only changes on drop.
pub struct Reorder<const N: usize> {
    order: [usize; N],
    preview: [usize; N],
    grabbed: Option<Grab>,
}
struct Grab {
    id: usize,
    down: Position,
    start: Position,
    position: Option<Position>,
}
impl<const N: usize> Default for Reorder<N> {
    fn default() -> Self {
        let order = std::array::from_fn(|i| i);
        Self {
            order,
            preview: order,
            grabbed: None,
        }
    }
}
impl<const N: usize> Reorder<N> {
    pub fn order(&self) -> &[usize; N] {
        &self.order
    }
    pub fn slot(&self, id: usize) -> usize {
        self.preview
            .iter()
            .position(|&v| v == id)
            .expect("invalid item ID")
    }
    pub fn press(&mut self, id: usize, down: Position, start: Position) {
        assert!(id < N);
        self.preview = self.order;
        self.grabbed = Some(Grab {
            id,
            down,
            start,
            position: None,
        });
    }
    pub fn pending(&self) -> bool {
        self.grabbed.is_some()
    }
    pub fn dragging(&self) -> Option<(usize, Position)> {
        let grab = self.grabbed.as_ref()?;
        Some((grab.id, grab.position?))
    }
    /// Returns true when siblings need a new FLIP animation.
    pub fn update(&mut self, pointer: Position, to: usize) -> bool {
        let Some(g) = &mut self.grabbed else {
            return false;
        };
        let dx = pointer.0 - g.down.0;
        let dy = pointer.1 - g.down.1;
        if to >= N || (g.position.is_none() && dx.hypot(dy) < 5.) {
            return false;
        }
        g.position = Some((g.start.0 + dx, g.start.1 + dy));
        let from = self.preview.iter().position(|&v| v == g.id).unwrap();
        if from < to {
            self.preview[from..=to].rotate_left(1)
        }
        if from > to {
            self.preview[to..=from].rotate_right(1)
        }
        from != to
    }
    pub fn finish(&mut self, commit: bool) -> bool {
        let moved = self.dragging().is_some();
        self.grabbed = None;
        if moved && commit {
            self.order = self.preview;
        } else {
            self.preview = self.order;
        }
        moved
    }
}
