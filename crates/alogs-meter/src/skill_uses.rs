//! How often the player used their support Aniimo's Core skills, and their own Ultimate, in an Interlink fight. Each has a
//! circle on the fight screen's right side that shows its cooldown in seconds (alogs_reader::cooldown). A number that
//! goes up, or comes back after it must have run out, is another use; a second look has to agree before it counts, so a
//! misread or a half-drawn number adds nothing. One look a second: the top part the meter reads anyway plus the four
//! small squares, never a capture of its own.
//!
//! Which skill a circle is: its icon while the skill is ready (Icons::skill), and the Aniimo the Party screen showed there
//! (an Aniimo has one Core skill and one Ultimate, the same in all its forms). Either alone is enough.

use crate::edges::Edge::Right;
use alogs_pil::Image;
use alogs_pyval::{Value, dict};
use alogs_reader::cooldown::Digits;
use alogs_reader::gamefont::{FONT_NAME, GameFont};
use alogs_reader::icons::Icons;
use std::path::Path;

/// A look this often (a Core skill's cooldown runs for several seconds).
pub const EVERY_S: f64 = 1.0;
/// The circles: x (share of the 16:9 width, at the window's right edge), y (share of the height), radius (share of the
/// 16:9 width). The three support Aniimo in the team's order, then the player's own Ultimate.
pub const CIRCLES: [(f64, f64, f64); 4] =
    [(0.9500, 0.3263, 37.0 / 1920.0), (0.9500, 0.4263, 37.0 / 1920.0), (0.9500, 0.5263, 37.0 / 1920.0), (0.9321, 0.8528, 50.0 / 1920.0)];

/// An icon this sure names its skill (real pictures: every skill named at this or better was right).
pub const ICON_FIT: f64 = 0.65;
pub const ICON_LEAD: f64 = 0.12;
/// Looks that have to name the same skill; once they have, its icon isn't looked at again.
pub const ICON_AGREE: i64 = 3;

fn digits(data: &Path) -> Option<&'static Digits> {
    static DIGITS: std::sync::OnceLock<Option<Digits>> = std::sync::OnceLock::new();
    DIGITS.get_or_init(|| GameFont::open(&data.join("gamefont"), FONT_NAME).and_then(|f| Digits::new(&f))).as_ref()
}

fn kind(circle: usize) -> &'static str {
    if circle == 3 { "ultimate" } else { "core" }
}

/// One skill's cooldown as it was last read.
#[derive(Default, Clone, Debug)]
pub struct Cooldown {
    last: Option<(f64, f64)>,
    /// A new use one look saw: counted once the next number agrees.
    seen: Option<(f64, f64)>,
    pub uses: i64,
}

impl Cooldown {
    /// `left`: the seconds shown at time `t`.
    pub fn look(&mut self, left: f64, t: f64) {
        if let Some((st, sv)) = self.seen.take() {
            // still counting down from it (it may stand still while the game holds the fight)
            if t - st <= 4.0 && left <= sv + 0.1 && left >= sv - (t - st) - 1.6 {
                self.uses += 1;
                self.last = Some((t, left));
                return;
            }
        }
        let again = self.last.is_none_or(|(lt, lv)| left > lv + 0.9 || t - lt > lv + 1.5);
        if again && left >= 1.0 {
            self.seen = Some((t, left));
        } else {
            self.last = Some((t, left));
        }
    }
}

#[derive(Default)]
pub struct SkillUses {
    /// Following this fight.
    pub on: bool,
    pub skills: [Cooldown; 4],
    /// Per circle: the icons seen in it and how often.
    icons: [Vec<(String, i64)>; 4],
    last_look: Option<f64>,
    pub looks: i64,
    pub ms: f64,
}

impl SkillUses {
    pub fn due(&self, now: f64) -> bool {
        self.on && self.last_look.is_none_or(|t| now - t >= EVERY_S)
    }

    /// The parts of the window a look needs, as shares of it: its top part and the circles.
    pub fn parts((w, h): (usize, usize), top: f64) -> Vec<(f64, f64, f64, f64)> {
        let (w, h) = (w as f64, h as f64);
        let u = w.min(h * 16.0 / 9.0);
        let mut out = vec![(0.0, 0.0, 1.0, top)];
        for (x, y, r) in CIRCLES {
            let (cx, cy, r) = ((Right.x(w, u) + u * x) / w, y, 0.7 * r * u);
            out.push(((cx - r / w).max(0.0), (cy - r / h).max(0.0), (cx + r / w).min(1.0), (cy + r / h).min(1.0)));
        }
        out
    }

    /// A look at the window (at least its circles), at time `now`. `whole`: false when only another part of it came.
    pub fn look(&mut self, im: &Image, whole: bool, now: f64, data: &Path, icons: Option<&Icons>) {
        self.last_look = Some(now);
        let Some(digits) = digits(data).filter(|_| whole) else { return };
        let t0 = std::time::Instant::now();
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        for (i, (x, y, r)) in CIRCLES.into_iter().enumerate() {
            let (x, y, r) = (Right.x(w, u) + u * x, h * y, u * r);
            if let Some(left) = digits.seconds(im, x, y, r) {
                self.skills[i].look(left, now);
            } else if let Some(ic) = icons.filter(|_| self.icons[i].iter().all(|v| v.1 < ICON_AGREE))
                && let Some((s, fit, lead)) = ic.skill(im, (x, y, r), kind(i))
                && fit >= ICON_FIT
                && lead >= ICON_LEAD
            {
                let icon = &ic.skills[s].icon;
                match self.icons[i].iter_mut().find(|v| v.0 == *icon) {
                    Some(v) => v.1 += 1,
                    None => self.icons[i].push((icon.clone(), 1)),
                }
            }
        }
        self.looks += 1;
        self.ms += t0.elapsed().as_secs_f64() * 1000.0;
    }

    /// {skills: [{id, name, aniimo, uses}, ...], looks}: the support Aniimo's Core skills in the team's order, then the
    /// Ultimate; None when not followed. `aniimo`: who the Party screen showed at each circle, in the same order.
    pub fn summary(&self, icons: Option<&Icons>, aniimo: &[Option<String>; 4]) -> Value {
        if self.looks == 0 {
            return Value::None;
        }
        let skills = (0..4).map(|i| {
            let who = aniimo[i].as_deref();
            let seen = self.icons[i].iter().filter(|v| v.1 >= 2).max_by_key(|v| v.1).map(|v| v.0.as_str());
            let of = |f: &dyn Fn(&alogs_reader::icons::Skill) -> bool| icons.and_then(|ic| ic.skills.iter().find(|s| s.kind == kind(i) && f(s)));
            // both agree; else what the icon says (a misread Aniimo); else the Aniimo's own
            let skill = of(&|s| Some(s.icon.as_str()) == seen && Some(s.aniimo.as_str()) == who)
                .or_else(|| of(&|s| Some(s.icon.as_str()) == seen))
                .or_else(|| of(&|s| Some(s.aniimo.as_str()) == who));
            let text = |t: Option<&String>| t.map_or(Value::None, |t| Value::Str(t.clone()));
            dict([
                ("id", text(skill.map(|s| &s.id))),
                ("name", text(skill.map(|s| &s.name))),
                ("aniimo", text(skill.map(|s| &s.aniimo).or(aniimo[i].as_ref()))),
                ("uses", Value::Int(self.skills[i].uses)),
            ])
        });
        dict([("skills", Value::List(skills.collect())), ("looks", Value::Int(self.looks))])
    }
}
