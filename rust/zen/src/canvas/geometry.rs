/// A box on a canvas, in its own units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn right(self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    /// Whether they overlap, not only touch.
    pub fn intersects(self, other: Rect) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }
}

/// The box around several.
pub(super) fn around(rects: impl IntoIterator<Item = Rect>) -> Rect {
    let mut rects = rects.into_iter();
    let first = rects.next().unwrap_or_default();
    rects.fold(first, |all, r| {
        let (x, y) = (all.x.min(r.x), all.y.min(r.y));
        Rect {
            x,
            y,
            w: all.right().max(r.right()) - x,
            h: all.bottom().max(r.bottom()) - y,
        }
    })
}

/// A line something has snapped to: down the surface at an `x`, or across it at a `y`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Guide {
    X(f32),
    Y(f32),
}

/// Which way a resize handle pulls: −1 for the left or top edge, 1 for the right or bottom one, 0
/// for neither.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Handle {
    pub x: i8,
    pub y: i8,
}

impl Handle {
    pub const CORNER: Handle = Handle { x: 1, y: 1 };
    /// From the top left, around.
    pub const ALL: [Handle; 8] = [
        Handle { x: -1, y: -1 },
        Handle { x: 0, y: -1 },
        Handle { x: 1, y: -1 },
        Handle { x: 1, y: 0 },
        Handle { x: 1, y: 1 },
        Handle { x: 0, y: 1 },
        Handle { x: -1, y: 1 },
        Handle { x: -1, y: 0 },
    ];
}

/// The surface, and the least an item can be resized to.
#[derive(Clone, Copy, Debug)]
pub(super) struct Surface {
    pub width: f32,
    pub height: f32,
    pub min: f32,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Snap {
    /// Boxes to line up with, besides the surface.
    pub others: Vec<Rect>,
    /// How near counts; at 0, nothing lines up.
    pub reach: f32,
    /// Keep to multiples of this when no line is in reach.
    pub grid: Option<f32>,
}

impl Snap {
    /// How far to go for one of `points` to be on the nearest line in reach, and that line. The
    /// lines are the edges and middle of the surface, `length` long, and of `others`.
    fn nearest(
        &self,
        points: &[f32],
        length: f32,
        others: impl Fn(&Rect) -> (f32, f32),
    ) -> Option<(f32, f32)> {
        if self.reach <= 0.0 {
            return None;
        }
        let spans = std::iter::once((0.0, length)).chain(self.others.iter().map(others));
        let lines: Vec<f32> = spans
            .flat_map(|(start, length)| [start, start + length / 2.0, start + length])
            .collect();
        let mut best: Option<(f32, f32)> = None;
        for point in points {
            for line in &lines {
                let by = line - point;
                if by.abs() <= self.reach && best.is_none_or(|best| by.abs() < best.0.abs()) {
                    best = Some((by, *line));
                }
            }
        }
        best
    }

    fn to_grid(&self, at: f32) -> f32 {
        match self.grid {
            Some(grid) if grid > 0.0 => whole(at / grid) * grid,
            _ => at,
        }
    }
}

fn whole(v: f32) -> f32 {
    (v + 0.5).floor()
}

/// `start` moved, then an edge or its middle put onto a line in reach, or else its corner onto the
/// grid. Kept on the surface, in whole units.
pub(super) fn moved(
    start: Rect,
    (dx, dy): (f32, f32),
    surface: Surface,
    snap: &Snap,
) -> (Rect, Vec<Guide>) {
    let mut guides = Vec::new();
    let mut axis = |at: f32, size: f32, length: f32, across: bool| {
        let hit = snap.nearest(
            &[at, at + size / 2.0, at + size],
            length,
            |r| match across {
                true => (r.x, r.w),
                false => (r.y, r.h),
            },
        );
        let to = match hit {
            Some((by, line)) => {
                guides.push(if across {
                    Guide::X(line)
                } else {
                    Guide::Y(line)
                });
                at + by
            }
            None => snap.to_grid(at),
        };
        whole(to.max(0.0).min(length - size))
    };
    let x = axis(start.x + dx, start.w, surface.width, true);
    let y = axis(start.y + dy, start.h, surface.height, false);
    (Rect { x, y, ..start }, guides)
}

/// `start` resized by its `handle`: the edges that move put onto a line or the grid, no smaller
/// than the least, kept on the surface, in whole units. With `keep_ratio` it keeps its shape, and
/// doesn't snap.
pub(super) fn resized(
    start: Rect,
    handle: Handle,
    (dx, dy): (f32, f32),
    surface: Surface,
    keep_ratio: bool,
    snap: &Snap,
) -> (Rect, Vec<Guide>) {
    let mut guides = Vec::new();
    // How long it'll be along one axis, and the most it can be with the other edge staying put.
    let mut axis = |start: f32, size: f32, by: f32, way: i8, length: f32, across: bool| {
        let room = if way < 0 {
            start + size
        } else {
            length - start
        };
        let edge = if way < 0 { start } else { start + size };
        let mut to = edge + if way == 0 { 0.0 } else { by };
        if way != 0 && !keep_ratio {
            let hit = snap.nearest(&[to], length, |r| match across {
                true => (r.x, r.w),
                false => (r.y, r.h),
            });
            to = match hit {
                Some((_, line)) => {
                    guides.push(if across {
                        Guide::X(line)
                    } else {
                        Guide::Y(line)
                    });
                    line
                }
                None => snap.to_grid(to),
            };
        }
        let long = if way < 0 {
            start + size - to
        } else {
            to - start
        };
        (long.max(surface.min).min(room), room)
    };
    let (mut w, most_w) = axis(start.x, start.w, dx, handle.x, surface.width, true);
    let (mut h, most_h) = axis(start.y, start.h, dy, handle.y, surface.height, false);

    if keep_ratio {
        let ratio = start.w / start.h;
        // The edge dragged further, for its size, leads.
        let further = (w / start.w - 1.0).abs() >= (h / start.h - 1.0).abs();
        if handle.x != 0 && (handle.y == 0 || further) {
            h = w / ratio;
        } else {
            w = h * ratio;
        }
        let fit = (most_w / w).min(most_h / h);
        let k = if fit < 1.0 {
            fit
        } else {
            (surface.min / w).max(surface.min / h).max(1.0)
        };
        w *= k;
        h *= k;
    }

    let (w, h) = (whole(w), whole(h));
    let rect = Rect {
        x: if handle.x < 0 {
            start.right() - w
        } else {
            start.x
        },
        y: if handle.y < 0 {
            start.bottom() - h
        } else {
            start.y
        },
        w,
        h,
    };
    (rect, guides)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SURFACE: Surface = Surface {
        width: 400.0,
        height: 120.0,
        min: 8.0,
    };
    const BOX: Rect = rect(100.0, 40.0, 80.0, 40.0);

    const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }

    fn lines(others: &[Rect], reach: f32) -> Snap {
        Snap {
            others: others.to_vec(),
            reach,
            grid: None,
        }
    }

    fn grid(grid: f32, reach: f32) -> Snap {
        Snap {
            others: Vec::new(),
            reach,
            grid: Some(grid),
        }
    }

    fn go(dx: f32, dy: f32, snap: Snap) -> (Rect, Vec<Guide>) {
        moved(BOX, (dx, dy), SURFACE, &snap)
    }

    fn pull(x: i8, y: i8, by: (f32, f32), keep: bool) -> Rect {
        resized(BOX, Handle { x, y }, by, SURFACE, keep, &Snap::default()).0
    }

    #[test]
    fn moves_in_whole_units_on_the_surface() {
        let to = |dx, dy| go(dx, dy, Snap::default()).0;
        assert_eq!(to(10.4, -5.6), rect(110.0, 34.0, 80.0, 40.0));
        assert_eq!(to(-500.0, 500.0), rect(0.0, 80.0, 80.0, 40.0));
        assert_eq!(to(500.0, -500.0), rect(320.0, 0.0, 80.0, 40.0));
    }

    #[test]
    fn lines_up_with_the_surface_and_the_others() {
        let snap = lines(&[rect(250.0, 0.0, 50.0, 20.0)], 4.0);
        let (near, guides) = go(67.0, 0.0, snap.clone());
        assert_eq!(near.x, 170.0);
        assert!(guides.contains(&Guide::X(250.0)));
        let (middle, guides) = go(0.0, 2.0, snap);
        assert_eq!(middle.y, 40.0);
        assert!(guides.contains(&Guide::Y(60.0)));
        let (far, guides) = go(0.0, 10.0, lines(&[], 4.0));
        assert_eq!((far.y, guides.len()), (50.0, 0));
    }

    #[test]
    fn resizes_by_the_edges_dragged() {
        assert_eq!(
            pull(1, 1, (20.0, 10.0), false),
            rect(100.0, 40.0, 100.0, 50.0)
        );
        assert_eq!(
            pull(-1, -1, (-20.0, -10.0), false),
            rect(80.0, 30.0, 100.0, 50.0)
        );
        assert_eq!(
            pull(1, 0, (20.0, 99.0), false),
            rect(100.0, 40.0, 100.0, 40.0)
        );
        assert_eq!(
            pull(-1, 0, (200.0, 0.0), false),
            rect(172.0, 40.0, 8.0, 40.0)
        );
        assert_eq!(
            pull(1, 1, (999.0, 999.0), false),
            rect(100.0, 40.0, 300.0, 80.0)
        );
        assert_eq!(
            pull(-1, -1, (-999.0, -999.0), false),
            rect(0.0, 0.0, 180.0, 80.0)
        );
        let snap = lines(&[], 4.0);
        let (to, guides) = resized(
            BOX,
            Handle { x: 1, y: 0 },
            (17.0, 0.0),
            SURFACE,
            false,
            &snap,
        );
        assert_eq!((to.w, guides), (100.0, vec![Guide::X(200.0)]));
    }

    #[test]
    fn keeps_its_shape() {
        assert_eq!(
            pull(1, 1, (40.0, 0.0), true),
            rect(100.0, 40.0, 120.0, 60.0)
        );
        assert_eq!(
            pull(0, 1, (0.0, 10.0), true),
            rect(100.0, 40.0, 100.0, 50.0)
        );
        assert_eq!(
            pull(1, 1, (999.0, 0.0), true),
            rect(100.0, 40.0, 160.0, 80.0)
        );
    }

    #[test]
    fn keeps_to_the_grid_unless_a_line_is_nearer() {
        assert_eq!(
            go(5.0, 3.0, grid(8.0, 0.0)).0,
            rect(104.0, 40.0, 80.0, 40.0)
        );
        let (to, guides) = go(18.0, 0.0, grid(8.0, 4.0));
        assert_eq!(to.x, 120.0);
        assert!(guides.contains(&Guide::X(200.0)));
        let corner = Handle::CORNER;
        let (to, _) = resized(BOX, corner, (3.0, 5.0), SURFACE, false, &grid(8.0, 0.0));
        assert_eq!(to, rect(100.0, 40.0, 84.0, 48.0));
    }

    #[test]
    fn boxes_several_and_knows_overlap_from_touching() {
        let all = around([BOX, rect(10.0, 90.0, 20.0, 20.0)]);
        assert_eq!(all, rect(10.0, 40.0, 170.0, 70.0));
        assert!(BOX.intersects(rect(170.0, 70.0, 50.0, 50.0)));
        assert!(!BOX.intersects(rect(180.0, 40.0, 10.0, 10.0)));
    }
}
