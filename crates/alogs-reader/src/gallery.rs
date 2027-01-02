//! Lists of pictures: avatars and their frames, titles, profile cards, treasures, clothes. The pictures stand in an even grid that
//! can be scrolled. What the player has is in full colour and is told by the game's own picture of it; what they don't have is dim
//! and has a lock.

use crate::journal::{End, Hang, Sheet, Side};
use alogs_pil::{Filter, Image, Mode};

/// What shows of a picture in its place, around its middle, in px of a 4K screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shows {
    Round(f64),
    /// Left, up, right, down.
    Box(f64, f64, f64, f64),
    /// The same, but for a name that is written over its middle: so far to each side, and up and down.
    Around((f64, f64, f64, f64), (f64, f64)),
}

/// How a list lies on its page, in px of a 4K screen. The list goes on down to the window's lower end, whatever its shape.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub side: Side,
    /// The middles of its columns, and how far apart its rows are.
    pub columns: &'static [f64],
    pub pitch: f64,
    /// Where its first row can be seen from, and where it ends.
    pub top: f64,
    pub low: f64,
    /// How large a picture is drawn, and what shows of it.
    pub size: (f64, f64),
    pub shows: Shows,
    /// Where the lock is, from the picture's middle.
    pub lock: (f64, f64),
    /// What a picture leaves free of its place is darker than this, where there is a place at all (None: that says nothing here).
    pub ground: Option<f64>,
    /// Where the pointer waits in nothing's way, when that isn't beside the last column.
    pub wait: Option<f64>,
}

/// The pictures are compared at a third of a 4K screen's size; where the rows stand is looked for at a twelfth.
const FINE: f64 = 3.0;
const COARSE: usize = 4;
/// So much a picture differs from the one it is, in the middle of all its points and colours: measured up to 18. Another one
/// differs by 38 at least.
const FITS: f64 = 24.0;
const AHEAD: f64 = 8.0;
/// A picture that differs by more says nothing about where the rows stand.
const CAP: f64 = 45.0;
/// The strip of a place over its picture, from its middle: to each side there can be signs, and the finest things have a light
/// ground further down.
const OVER: (f64, f64, f64, f64) = (-45.0, -138.0, 15.0, -120.0);
/// A ground that is known, and how much a point of a picture has to cover of it to count.
const GROUND: [u8; 3] = [63, 64, 83];
const THROUGH: u8 = 110;
/// So little of it is solid then, in px of a 4K screen.
const SOLID: f64 = 540.0;
/// So many pictures are looked at closely in each place.
const CLOSEST: usize = 8;

type Colour = [i16; 3];
/// How the game dims a picture: how much of its colours is left, and what is added to them.
pub type Dim = (f64, Colour);

/// A picture in small: all its points.
struct Small {
    wide: usize,
    high: usize,
    points: Vec<Colour>,
}

impl Small {
    fn of(im: &Image) -> Small {
        Small { wide: im.width, high: im.height, points: im.data.chunks_exact(3).map(|p| [p[0].into(), p[1].into(), p[2].into()]).collect() }
    }

    fn smaller(&self, by: usize) -> Small {
        let (wide, high) = (self.wide / by, self.high / by);
        let n = (by * by) as i32;
        let point = |x: usize, y: usize| {
            let mut sum = [0i32; 3];
            for v in y * by..(y + 1) * by {
                for p in &self.points[v * self.wide + x * by..][..by] {
                    (0..3).for_each(|k| sum[k] += i32::from(p[k]));
                }
            }
            sum.map(|s| ((s + n / 2) / n) as i16)
        };
        Small { wide, high, points: (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))).map(|(x, y)| point(x, y)).collect() }
    }
}

/// One of the game's pictures, as it is drawn in its place: the points that are all its own.
#[derive(Clone, Debug)]
struct Look {
    wide: usize,
    high: usize,
    points: Vec<(u16, u16, Colour)>,
    /// What it leaves free in its upper half, where that says something.
    free: Vec<(u16, u16)>,
}

impl Look {
    fn of(art: &Image, grid: &Grid, smaller: f64) -> Option<Look> {
        let (wide, high) = ((grid.size.0 / smaller).round().max(2.0) as usize, (grid.size.1 / smaller).round().max(2.0) as usize);
        let small = art.convert(Mode::Rgba).resize(wide, high, Some(Filter::Box));
        let shows = |x: usize, y: usize| {
            let (dx, dy) = ((x as f64 + 0.5 - wide as f64 / 2.0) * smaller, (y as f64 + 0.5 - high as f64 / 2.0) * smaller);
            match grid.shows {
                Shows::Round(r) => dx.hypot(dy) <= r,
                Shows::Box(left, up, right, down) => (-left..=right).contains(&dx) && (-up..=down).contains(&dy),
                Shows::Around((left, up, right, down), (w, h)) => (-left..=right).contains(&dx) && (-up..=down).contains(&dy) && (dx.abs() > w || dy.abs() > h),
            }
        };
        // (of a picture that is nearly all see-through, that counts too where the ground is known: as it looks on it)
        let solid = small.data.chunks_exact(4).enumerate().filter(|(i, p)| p[3] > 240 && shows(i % wide, i / wide)).count() as f64 * smaller * smaller;
        let least = if grid.ground.is_some() && solid < SOLID { THROUGH } else { 240 };
        let on_ground = |p: &[u8]| [0, 1, 2].map(|k| { let a = i32::from(p[3]); ((i32::from(p[k]) * a + i32::from(GROUND[k]) * (255 - a)) / 255) as i16 });
        let points: Vec<(u16, u16, Colour)> = small.data.chunks_exact(4).enumerate().filter(|(i, p)| p[3] > least && shows(i % wide, i / wide))
            .map(|(i, p)| ((i % wide) as u16, (i / wide) as u16, if p[3] > 240 { [p[0].into(), p[1].into(), p[2].into()] } else { on_ground(p) })).collect();
        let free = if grid.ground.is_some() { small.data.chunks_exact(4).enumerate().filter(|(i, p)| p[3] < 10 && i / wide < high / 2 && shows(i % wide, i / wide)).map(|(i, _)| ((i % wide) as u16, (i / wide) as u16)).collect() } else { vec![] };
        (points.len() >= 8).then_some(Look { wide, high, points, free })
    }

    /// How light what it leaves free is, with its middle at this point.
    fn around(&self, s: &Small, (x, y): (f64, f64)) -> f64 {
        let (left, top) = ((x - self.wide as f64 / 2.0).round(), (y - self.high as f64 / 2.0).round());
        if self.free.is_empty() || left < 0.0 || top < 0.0 || left as usize + self.wide > s.wide || top as usize + self.high > s.high {
            return 0.0;
        }
        let light = |(u, v): &(u16, u16)| { let p = s.points[(top as usize + usize::from(*v)) * s.wide + left as usize + usize::from(*u)]; i64::from(p[0]) + i64::from(p[1]) + i64::from(p[2]) };
        self.free.iter().map(light).sum::<i64>() as f64 / (3 * self.free.len()) as f64
    }

    /// The same while it may still be fading in: how much of it is there says what fits best, and by how much the rest differs is
    /// told as if all of it were there.
    fn over(&self, s: &Over, (x, y): (f64, f64), dim: Option<Dim>) -> (f64, f64) {
        let (left, top) = ((x - self.wide as f64 / 2.0).round(), (y - self.high as f64 / 2.0).round());
        if left < 0.0 || top < 0.0 || left as usize + self.wide > s.wide || top as usize + self.high > s.high {
            return (255.0, 0.0);
        }
        let (left, top) = (left as usize, top as usize);
        let (own, add) = dim.map_or((1.0, [0.0; 3]), |(own, add)| (own as f32, add.map(f32::from)));
        let (mut seen, mut both, mut whole) = (0.0f32, 0.0f32, 0.0f32);
        for (u, v, c) in &self.points {
            let column = left + usize::from(*u);
            let (p, g) = (s.points[(top + usize::from(*v)) * s.wide + column], s.ground[column]);
            for k in 0..3 {
                let full = f32::from(c[k]) * own + add[k] - g[k];
                seen += p[k] * p[k];
                both += p[k] * full;
                whole += full * full;
            }
        }
        let there = f64::from(both / whole.max(1.0));
        if !(FAINT..=MORE_THAN_ALL).contains(&there) {
            return (255.0, there.max(0.0));
        }
        let rest = (f64::from(seen) - there * f64::from(both)).max(0.0) / (3 * self.points.len()) as f64;
        (rest.sqrt() / there / f64::from(own), there)
    }

    /// How much what is there differs from it, with its middle at this point. Over `most`: some number above it.
    fn differs(&self, s: &Small, (x, y): (f64, f64), most: f64) -> f64 {
        let (left, top) = ((x - self.wide as f64 / 2.0).round(), (y - self.high as f64 / 2.0).round());
        if left < 0.0 || top < 0.0 || left as usize + self.wide > s.wide || top as usize + self.high > s.high {
            return 255.0;
        }
        let (left, top, n) = (left as usize, top as usize, (3 * self.points.len()) as f64);
        let (mut sum, limit) = (0i32, (most * n) as i32);
        for some in self.points.chunks(64) {
            for (u, v, c) in some {
                let p = s.points[(top + usize::from(*v)) * s.wide + left + usize::from(*u)];
                sum += i32::from((p[0] - c[0]).abs()) + i32::from((p[1] - c[1]).abs()) + i32::from((p[2] - c[2]).abs());
            }
            if sum > limit {
                return most + 1.0;
            }
        }
        f64::from(sum) / n
    }
}

/// How much one picture differs from what stands in a place (`by`: in the middle of its points and colours, as if all of it were
/// there), and how much of it is there already: 1 is all of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    pub which: usize,
    pub by: f64,
    pub there: f64,
}

/// A place in small, as it stands out from the page's ground: what lies there, and the ground itself.
struct Over {
    wide: usize,
    high: usize,
    points: Vec<[f32; 3]>,
    ground: Vec<[f32; 3]>,
}

impl Over {
    /// The ground goes over from its colour at the left end to that at the right one.
    fn of(s: &Small, [left, right]: [[f64; 3]; 2]) -> Over {
        let ground: Vec<[f32; 3]> = (0..s.wide).map(|x| { let t = (x as f64 + 0.5) / s.wide as f64; [0, 1, 2].map(|k| (left[k] + (right[k] - left[k]) * t) as f32) }).collect();
        let points = s.points.iter().enumerate().map(|(i, p)| { let g = ground[i % s.wide]; [0, 1, 2].map(|k| f32::from(p[k]) - g[k]) }).collect();
        Over { wide: s.wide, high: s.high, points, ground }
    }
}

/// At a twelfth of its size a picture may differ by so much from what is there and still be looked at closely.
const ROUGHLY: f64 = 70.0;
/// So little of a picture says nothing, and more than all of it can't be there.
const FAINT: f64 = 0.3;
const MORE_THAN_ALL: f64 = 1.15;

/// The game's pictures of everything one list can hold. A picture that wasn't found is never told.
#[derive(Clone, Debug)]
pub struct Album {
    pub grid: Grid,
    /// Each at both sizes. (Of a thin ring nothing is left at the smaller one: it is always looked at closely.)
    looks: Vec<Option<(Look, Option<Look>)>>,
}

impl Album {
    pub fn of<'a>(grid: Grid, art: impl Iterator<Item = Option<&'a Image>>) -> Album {
        let both = |a: &Image| Look::of(a, &grid, FINE).map(|l| (l, Look::of(a, &grid, FINE * COARSE as f64)));
        Album { grid, looks: art.map(|a| a.and_then(both)).collect() }
    }

    /// For very many pictures: they come one by one, and of each only so many of its points are kept (`set`).
    pub fn empty(grid: Grid, n: usize) -> Album {
        Album { grid, looks: vec![None; n] }
    }

    pub fn set(&mut self, i: usize, art: &Image, every: usize) {
        let Some(mut look) = Look::of(art, &self.grid, FINE) else { return };
        let rough = Look::of(art, &self.grid, FINE * COARSE as f64);
        look.points = look.points.into_iter().step_by(every).collect();
        look.points.shrink_to_fit();
        self.looks[i] = Some((look, rough));
    }

    /// What stands in one place that is known, in px of a 4K screen, also while it is still fading in over the page's ground (its
    /// colours left and right of the place): the pictures that come nearest, the nearest first. `dim`: how the game dims it.
    pub fn nearest(&self, im: &Image, s: &Sheet, (x, y): (f64, f64), ground: [[f64; 3]; 2], dim: Option<Dim>) -> Vec<Near> {
        let (w, h) = (self.grid.size.0 / 2.0 + 12.0, self.grid.size.1 / 2.0 + 12.0);
        let part = s.part(im, (self.grid.side, End::Top), (x - w, y - h, x + w, y + h));
        let fine = Small::of(&part.resize((2.0 * w / FINE).round() as usize, (2.0 * h / FINE).round() as usize, Some(Filter::Box)));
        let rough = fine.smaller(COARSE);
        let (fine, rough) = (Over::of(&fine, ground), Over::of(&rough, ground));
        let middle = |s: &Over| (s.wide as f64 / 2.0, s.high as f64 / 2.0);
        let (at, far) = (middle(&fine), middle(&rough));
        let mut all: Vec<Near> = self.looks.iter().enumerate().filter_map(|(i, l)| {
            let (by, there) = l.as_ref()?.1.as_ref().map_or((0.0, 1.0), |r| r.over(&rough, far, dim));
            Some(Near { which: i, by, there })
        }).filter(|n| n.by <= ROUGHLY).collect();
        all.sort_by(|a, b| a.by.total_cmp(&b.by));
        all.truncate(CLOSEST);
        let best = |l: &Look| (-1..=1).flat_map(|u| (-1..=1).map(move |v| (f64::from(u), f64::from(v)))).map(|(u, v)| l.over(&fine, (at.0 + u, at.1 + v), dim)).min_by(|a, b| a.0.total_cmp(&b.0));
        let mut all: Vec<Near> = all.into_iter().filter_map(|n| { let (by, there) = best(&self.looks[n.which].as_ref()?.0)?; Some(Near { which: n.which, by, there }) }).collect();
        all.sort_by(|a, b| a.by.total_cmp(&b.by));
        all
    }

    pub fn has(&self, i: usize) -> bool {
        self.looks[i].is_some()
    }

    /// How many of its pictures weren't found.
    pub fn missing(&self) -> usize {
        self.looks.iter().filter(|l| l.is_none()).count()
    }
}

/// What stands in one place of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// The player has it: which of the album.
    Have(usize),
    Locked,
    /// Neither: nothing is there, or it isn't clear.
    Unknown,
    /// Nothing is there for certain. (Only lists whose places have a ground of their own say so.)
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub row: usize,
    pub column: usize,
    /// Its middle, in px of a 4K screen from the window's upper end.
    pub y: f64,
    pub what: What,
    /// By how much the picture differs from the one it was read as. While it fades in, that changes from look to look.
    pub by: f64,
    /// The pictures that come nearest to what isn't clear, and by how much they differ: the best one first.
    pub near: [Option<(usize, f64)>; 4],
}

impl Grid {
    fn low(&self, s: &Sheet) -> f64 {
        self.low + s.high - 2160.0
    }

    fn left(&self) -> f64 {
        self.columns[0] - self.size.0 / 2.0 - 6.0
    }

    fn up(&self) -> (f64, f64) {
        match self.shows {
            Shows::Round(r) => (r, r),
            Shows::Box(_, up, _, down) | Shows::Around((_, up, _, down), _) => (up, down),
        }
    }

    /// A place of the list in the window: a column, and how far down.
    pub fn at(&self, s: &Sheet, column: usize, y: f64) -> (f64, f64) {
        s.at((self.side, End::Top), self.columns[column], y)
    }

    /// Over the list, but beside its pictures: one that the pointer is on is drawn larger.
    pub fn beside(&self, s: &Sheet) -> (f64, f64) {
        let last = self.columns[self.columns.len() - 1] + self.size.0.min(2.0 * self.lock.0.abs() + 60.0) / 2.0;
        s.at((self.side, End::Top), self.wait.unwrap_or(last + 18.0), (self.top + self.low(s)) / 2.0)
    }

    fn middles(&self, s: &Sheet, first: f64) -> impl Iterator<Item = f64> {
        let (top, low, (up, down)) = (self.top, self.low(s), self.up());
        let pitch = self.pitch;
        (0..).map(move |r| first + pitch * f64::from(r)).take_while(move |y| y + down <= low + 2.0).filter(move |y| y - up >= top - 2.0)
    }
}

/// So many threads look at a list.
const AT_ONCE: usize = 4;

/// The same is asked about each of some, on several threads.
fn at_once<T: Copy + Sync, R: Send>(all: &[T], ask: impl Fn(T) -> R + Sync) -> Vec<R> {
    let ask = &ask;
    std::thread::scope(|t| {
        // (one after the other goes to each thread: some take longer than others)
        let parts: Vec<_> = (0..AT_ONCE).map(|i| t.spawn(move || all.iter().skip(i).step_by(AT_ONCE).map(|a| ask(*a)).collect::<Vec<R>>())).collect();
        let mut parts: Vec<_> = parts.into_iter().map(|p| p.join().unwrap_or_default().into_iter()).collect();
        (0..all.len()).filter_map(|i| parts[i % AT_ONCE].next()).collect()
    })
}

/// What the list shows. None: nothing in it is told, neither a picture nor a lock.
pub fn look(im: &Image, s: &Sheet, album: &Album) -> Option<Vec<Cell>> {
    let g = &album.grid;
    let (left, right) = (g.left(), g.columns[g.columns.len() - 1] + (g.size.0 / 2.0).max(g.lock.0 + 30.0) + 6.0);
    let (top, low) = (g.top - 40.0, g.low(s) + 6.0);
    let ((x0, y0), (x1, y1)) = (s.at((g.side, End::Top), left, top), s.at((g.side, End::Top), right, low));
    if x0 < 0.0 || x1 > im.width as f64 || y0 < 0.0 || y1 > im.height as f64 {
        return None;
    }
    let (wide, high) = (((right - left) / FINE).round() as usize, ((low - top) / FINE).round() as usize);
    let larger = x1 - x0 < wide as f64;
    let fine = im.try_resize_full(wide, high, Some(if larger { Filter::Bilinear } else { Filter::Box }), Some([x0, y0, x1, y1]), None).ok()?;
    let fine = Small::of(&fine.convert(Mode::Rgb));
    let rough = fine.smaller(COARSE);
    let far = FINE * COARSE as f64;
    let on = |x: f64, y: f64, by: f64| ((x - left) / by, (y - top) / by);
    let thin: Vec<usize> = album.looks.iter().enumerate().filter(|(_, l)| l.as_ref().is_some_and(|l| l.1.is_none())).map(|(i, _)| i).collect();
    let closest = |x: f64, y: f64| {
        let mut all: Vec<(f64, usize)> = album.looks.iter().enumerate().filter_map(|(i, l)| Some((l.as_ref()?.1.as_ref()?.differs(&rough, on(x, y, far), CAP + 12.0), i))).filter(|d| d.0 <= CAP + 12.0).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.truncate(CLOSEST);
        all.extend(thin.iter().map(|i| (CAP, *i)));
        all
    };
    let locked = |x: f64, y: f64| lock(&fine, on(x + g.lock.0, y + g.lock.1, FINE));
    // where the rows stand, roughly: where the most pictures fit best, and the most locks are
    let locks: Vec<f64> = (0..(g.pitch / FINE).ceil() as usize).map(|i| {
        let first = g.top + FINE * i as f64;
        g.middles(s, first).map(|y| g.columns.iter().filter(|x| locked(**x, y)).count()).sum::<usize>() as f64
    }).collect();
    // (squared: a few pictures that fit well say more than many that fit a little)
    let fits = |by: f64| (CAP - by).max(0.0).powi(2) / CAP;
    let firsts: Vec<(usize, f64)> = (0..(g.pitch / far).ceil() as usize).map(|i| (i, g.top + far * i as f64)).collect();
    let weights = at_once(&firsts, |(i, first)| {
        let pictures: f64 = g.middles(s, first).flat_map(|y| g.columns.iter().map(move |x| (*x, y))).map(|(x, y)| closest(x, y).first().map_or(0.0, |c| fits(c.0))).sum();
        let near = (4 * i).saturating_sub(2)..(4 * i + 3).min(locks.len());
        (pictures + CAP / 2.0 * locks[near].iter().copied().fold(0.0, f64::max), first)
    });
    let most = |all: Vec<(f64, f64)>| all.into_iter().fold((0.0, 0.0), |best, w| if w.0 > best.0 { w } else { best });
    let best = most(weights.clone());
    if best.0 == 0.0 {
        return None;
    }
    // (so roughly another place can seem as good: both are looked at closely)
    let other = most(weights.into_iter().filter(|w| (w.1 - best.1).abs() > 2.0 * far && (w.1 - best.1).abs() < g.pitch - 2.0 * far).collect());
    // ... and exactly
    let firsts: Vec<f64> = [best, other].iter().filter(|w| w.0 > 0.0).flat_map(|w| (-5..=5).map(|i| w.1 + FINE * f64::from(i))).collect();
    let exact = most(at_once(&firsts, |first| {
        let mut weight = 0.0;
        for y in g.middles(s, first) {
            for x in g.columns {
                let by = closest(*x, y).iter().filter_map(|c| Some(album.looks[c.1].as_ref()?.0.differs(&fine, on(*x, y, FINE), CAP))).fold(CAP, f64::min);
                weight += fits(by) + if locked(*x, y) { CAP / 2.0 } else { 0.0 };
            }
        }
        (weight, first)
    }));
    if exact.0 < CAP / 3.0 {
        return None;
    }
    // how light a place is over its picture, where nothing else lies
    let over = |x: f64, y: f64| {
        let ((a, b), (c, d)) = (on(x + OVER.0, y + OVER.1, FINE), on(x + OVER.2, y + OVER.3, FINE));
        let (mut sum, mut n) = (0i64, 0i64);
        for v in b.max(0.0) as usize..(d as usize).min(fine.high) {
            for p in &fine.points[v * fine.wide + a.max(0.0) as usize..v * fine.wide + (c as usize).min(fine.wide)] {
                sum += i64::from(p[0]) + i64::from(p[1]) + i64::from(p[2]);
                n += 3;
            }
        }
        if n == 0 { 0.0 } else { sum as f64 / n as f64 }
    };
    let places: Vec<(usize, f64, usize, f64)> = g.middles(s, exact.1).enumerate().flat_map(|(row, y)| g.columns.iter().enumerate().map(move |(column, x)| (row, y, column, *x))).collect();
    Some(at_once(&places, |(row, y, column, x)| {
        // (a point more or less to each side: the places aren't known any better)
        let near = |l: &Look| (-1..=1).flat_map(|u| (-1..=1).map(move |v| (u, v))).map(|(u, v)| { let (a, b) = on(x, y, FINE); l.differs(&fine, (a + f64::from(u), b + f64::from(v)), CAP) }).fold(255.0, f64::min);
        let mut all: Vec<(f64, usize)> = closest(x, y).into_iter().filter_map(|c| Some((near(&album.looks[c.1].as_ref()?.0), c.1))).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        // (some lists show in full colour what is locked too: a lock anywhere near is one)
        let lock = || (-4..=4).any(|u| (-4..=4).any(|v| locked(x + FINE * f64::from(u), y + FINE * f64::from(v))));
        let what = match all[..] {
            _ if lock() => What::Locked,
            _ if g.ground.is_some_and(|most| over(x, y) > most) => What::Empty,
            // (while it fades in a lock can be there and not be white yet)
            [(_, i), ..] if album.looks[i].as_ref().is_some_and(|l| half_a_lock(&fine, on(x + g.lock.0, y + g.lock.1, FINE), &l.0, on(x, y, FINE))) => What::Unknown,
            [(d, i), ref rest @ ..] if d <= FITS && rest.first().is_none_or(|n| n.0 - d >= AHEAD) && g.ground.is_none_or(|most| album.looks[i].as_ref().is_some_and(|l| l.0.around(&fine, on(x, y, FINE)) <= most)) => What::Have(i),
            _ => What::Unknown,
        };
        let mut near = [None; 4];
        if what == What::Unknown {
            near.iter_mut().zip(&all).for_each(|(n, (d, i))| *n = Some((*i, *d)));
        }
        Cell { row, column, y, what, by: if let What::Have(_) = what { all[0].0 } else { 0.0 }, near }
    }))
}

/// One of the game's signs in its one place on a page.
#[derive(Clone, Debug)]
pub struct Mark {
    hang: Hang,
    at: (f64, f64),
    size: (f64, f64),
    look: Look,
    /// What of its box it leaves free.
    ground: Vec<(u16, u16)>,
}

/// A sign is compared at half a 4K screen's size, and looked for so many points around its place.
const HALF: f64 = 2.0;
const AROUND: i32 = 3;

impl Mark {
    /// In px of a 4K screen: its middle, and how large it is drawn.
    pub fn of(art: &Image, hang: Hang, at: (f64, f64), size: (f64, f64)) -> Option<Mark> {
        let shows = Shows::Box(size.0 / 2.0, size.1 / 2.0, size.0 / 2.0, size.1 / 2.0);
        let grid = Grid { side: hang.0, columns: &[0.0], pitch: size.1, top: 0.0, low: 0.0, size, shows, lock: (0.0, 0.0), ground: None, wait: None };
        let look = Look::of(art, &grid, HALF)?;
        let small = art.convert(Mode::Rgba).resize(look.wide, look.high, Some(Filter::Box));
        let ground = small.data.chunks_exact(4).enumerate().filter(|(_, p)| p[3] < 10).map(|(i, _)| ((i % look.wide) as u16, (i / look.wide) as u16)).collect();
        Some(Mark { hang, at, size, look, ground })
    }

    /// How much what stands there differs from it, and how much lighter it is than the ground around it (0: it leaves nothing free).
    pub fn seen(&self, im: &Image, s: &Sheet) -> (f64, f64) {
        let (w, h) = (self.size.0 / 2.0 + 12.0, self.size.1 / 2.0 + 12.0);
        let part = s.part(im, self.hang, (self.at.0 - w, self.at.1 - h, self.at.0 + w, self.at.1 + h));
        let small = Small::of(&part.resize((2.0 * w / HALF).round() as usize, (2.0 * h / HALF).round() as usize, Some(Filter::Box)));
        let (x, y) = (small.wide as f64 / 2.0, small.high as f64 / 2.0);
        let near = (-AROUND..=AROUND).flat_map(|u| (-AROUND..=AROUND).map(move |v| (f64::from(u), f64::from(v))));
        let (d, u, v) = near.map(|(u, v)| (self.look.differs(&small, (x + u, y + v), 255.0), u, v)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((255.0, 0.0, 0.0));
        let (left, top) = ((x + u - self.look.wide as f64 / 2.0).round() as usize, (y + v - self.look.high as f64 / 2.0).round() as usize);
        let light = |all: &mut dyn Iterator<Item = (u16, u16)>| {
            let (mut sum, mut n) = (0i64, 0i64);
            for (a, b) in all {
                if let Some(p) = small.points.get((top + usize::from(b)) * small.wide + left + usize::from(a)) {
                    sum += i64::from(p[0]) + i64::from(p[1]) + i64::from(p[2]);
                    n += 3;
                }
            }
            (n > 0).then(|| sum as f64 / n as f64)
        };
        let own = light(&mut self.look.points.iter().map(|p| (p.0, p.1)));
        let free = light(&mut self.ground.iter().copied());
        (d, own.zip(free).map_or(0.0, |(a, b)| a - b))
    }
}

/// Is there a lock in this place of the page?
pub(crate) fn lock_at(im: &Image, s: &Sheet, side: Side, (x, y): (f64, f64)) -> bool {
    let b = 30.0;
    let part = s.part(im, (side, End::Top), (x - b, y - b, x + b, y + b));
    let n = (2.0 * b / FINE) as usize;
    lock(&Small::of(&part.resize(n, n, Some(Filter::Box))), (b / FINE, b / FINE))
}

/// The lock: white, on a dark round ground. Its lower part is solid, and there is ground all around it.
fn lock(fine: &Small, at: (f64, f64)) -> bool {
    let (white, dark) = lock_points(at);
    let point = |(a, b): (f64, f64)| (a >= 0.0 && b >= 0.0 && (a as usize) < fine.wide && (b as usize) < fine.high).then(|| fine.points[b as usize * fine.wide + a as usize]);
    white.into_iter().filter(|p| point(*p).is_some_and(|p| p.iter().all(|c| *c >= 185))).count() >= 4
        && dark.into_iter().filter(|p| point(*p).is_some_and(|p| p.iter().all(|c| *c <= 125))).count() >= 11
}

/// Where a lock is white, and where its ground is, with its middle here.
fn lock_points((x, y): (f64, f64)) -> ([(f64, f64); 5], [(f64, f64); 12]) {
    let at = |u: f64, v: f64| ((x + u).round(), (y + v).round());
    let around = |i: usize| { let a = i as f64 * std::f64::consts::TAU / 12.0; at(6.8 * a.cos(), 6.8 * a.sin()) };
    ([at(-2.0, 1.0), at(2.0, 1.0), at(-2.0, 3.0), at(2.0, 3.0), at(0.0, 4.0)], std::array::from_fn(around))
}

/// So much lighter than all around it a lock is when a quarter of it is there. (All of it: 130 and more.)
const STANDS_OUT: i16 = 32;

/// Is a lock still coming in near this point? What is white of it stands out from its ground then, and not in the picture itself
/// (whose middle is at `middle`).
fn half_a_lock(fine: &Small, (x, y): (f64, f64), own: &Look, middle: (f64, f64)) -> bool {
    let out = |white: [Option<Colour>; 5], dark: [Option<Colour>; 12]| -> Option<i16> {
        let least = white.into_iter().map(|p| Some(*p?.iter().min()?)).min()??;
        let mut most: Vec<i16> = dark.into_iter().map(|p| Some(*p?.iter().max()?)).collect::<Option<_>>()?;
        // (one point of the ground can be lighter: something lies beside it)
        most.sort_unstable();
        Some(least - most[10])
    };
    let here = |(a, b): (f64, f64)| (a >= 0.0 && b >= 0.0 && (a as usize) < fine.wide && (b as usize) < fine.high).then(|| fine.points[b as usize * fine.wide + a as usize]);
    let (left, top) = ((middle.0 - own.wide as f64 / 2.0).round(), (middle.1 - own.high as f64 / 2.0).round());
    let theirs = |(a, b): (f64, f64)| own.points.iter().find(|p| (f64::from(p.0) + left, f64::from(p.1) + top) == (a, b)).map(|p| p.2);
    (-4..=4).flat_map(|u| (-4..=4).map(move |v| (x + f64::from(u), y + f64::from(v)))).any(|at| {
        let (white, dark) = lock_points(at);
        let Some(seen) = out(white.map(here), dark.map(here)).filter(|o| *o >= STANDS_OUT) else { return false };
        out(white.map(theirs), dark.map(theirs)).is_none_or(|o| seen - o >= STANDS_OUT)
    })
}
