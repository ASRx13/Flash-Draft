use super::*;
use ab_glyph::{Font, FontRef, GlyphId, point};
use rustybuzz::{Face, UnicodeBuffer, ttf_parser};
use std::sync::OnceLock;
use unicode_segmentation::UnicodeSegmentation;
pub fn complex(s: &str) -> bool {
    s.chars().any(|c| matches!(c as u32, 0x900..=0xdff))
}
fn data() -> Option<&'static [u8]> {
    static FONT: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    FONT.get_or_init(|| {
        fs::read(
            PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into()))
                .join("Fonts/Nirmala.ttc"),
        )
        .ok()
    })
    .as_deref()
}
pub struct Glyph {
    pub id: u16,
    pub x: f32,
    pub y: f32,
}
pub struct Run {
    pub glyphs: Vec<Glyph>,
    pub stops: Vec<f32>,
    pub scale: f32,
}
pub fn face() -> Option<Face<'static>> {
    Face::from_slice(data()?, 0)
}
pub fn shape(text: &str) -> Option<Run> {
    let face = face()?;
    let scale = 15. / face.units_per_em() as f32;
    let mut x = 0.;
    let mut out = Run {
        glyphs: vec![],
        stops: vec![0.],
        scale,
    };
    // Split mixed-language lines into script runs before GSUB and mark positioning.
    let mut chunks: Vec<(usize, u32)> = vec![];
    for (i, g) in text.grapheme_indices(true) {
        let code = g.chars().next()? as u32;
        let block = if (0x900..=0xdff).contains(&code) {
            code / 128
        } else {
            0
        };
        if chunks.last().is_none_or(|t| t.1 != block) {
            chunks.push((i, block))
        }
    }
    chunks.push((text.len(), 0));
    for pair in chunks.windows(2) {
        let s = &text[pair[0].0..pair[1].0];
        let mut buf = UnicodeBuffer::new();
        buf.push_str(s);
        buf.guess_segment_properties();
        let shaped = rustybuzz::shape(&face, &[], buf);
        let mut advances = vec![0f32; s.len() + 1];
        for (g, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            out.glyphs.push(Glyph {
                id: g.glyph_id as u16,
                x: x + pos.x_offset as f32 * scale,
                y: 12.5 - pos.y_offset as f32 * scale,
            });
            x += pos.x_advance as f32 * scale;
            advances[g.cluster as usize] += pos.x_advance as f32 * scale;
        }
        let mut off = *out.stops.last()?;
        for (idx, g) in s.grapheme_indices(true) {
            let n = g.chars().count();
            let dx = advances[idx..idx + g.len()].iter().sum::<f32>();
            for j in 1..=n {
                out.stops.push(off + dx * j as f32 / n as f32)
            }
            off += dx;
        }
    }
    Some(out)
}
pub fn offsets(s: &str) -> Vec<f32> {
    if complex(s)
        && let Some(run) = shape(s)
    {
        return run.stops;
    }
    (0..=s.chars().count()).map(|n| n as f32 * 9.6).collect()
}
pub fn hit(s: &str, x: f32) -> usize {
    let stops = offsets(s);
    let mut a = 0;
    for g in s.graphemes(true) {
        let b = a + g.chars().count();
        if x < (stops[a] + stops[b]) * 0.5 {
            return a;
        }
        a = b
    }
    a
}
pub fn boundary(s: &str, index: usize) -> usize {
    if s.is_ascii() {
        return index.min(s.len());
    }
    let mut offset = 0;
    for g in s.graphemes(true) {
        let next = offset + g.chars().count();
        if next > index {
            break;
        }
        offset = next;
    }
    offset
}
fn texture(ctx: &Context, s: &str) -> Option<(TextureHandle, Vec2)> {
    let key = Id::new(("shaped", s));
    if let Some(pair) = ctx.data(|d| d.get_temp::<(TextureHandle, Vec2)>(key)) {
        return Some(pair);
    }
    let font = FontRef::try_from_slice_and_index(data()?, 0).ok()?;
    let run = shape(s)?;
    let k = 3.;
    let w = ((run.stops.last()? + 6.) * k).ceil() as usize;
    let h = 66;
    if w > 8192 {
        return None;
    }
    let mut pixels = vec![0u8; w * h];
    for g in run.glyphs {
        let glyph = GlyphId(g.id).with_scale_and_position(
            font.height_unscaled() * run.scale * k,
            point((g.x + 3.) * k, (g.y + 3.) * k),
        );
        if let Some(o) = font.outline_glyph(glyph) {
            let b = o.px_bounds();
            o.draw(|x, y, v| {
                let x = (b.min.x + x as f32) as usize;
                let y = (b.min.y + y as f32) as usize;
                if x < w && y < h {
                    pixels[y * w + x] = pixels[y * w + x].max((v * 255.) as u8)
                }
            });
        }
    }
    let img = ColorImage::from_rgba_unmultiplied(
        [w, h],
        &pixels
            .into_iter()
            .flat_map(|a| [255, 255, 255, a])
            .collect::<Vec<_>>(),
    );
    let pair = (
        ctx.load_texture("Script line", img, TextureOptions::LINEAR),
        vec2(w as f32 / k, h as f32 / k),
    );
    // Keep only a bounded number of rendered fragments in a window.
    ctx.data_mut(|d| {
        let id = Id::new("shaped-cache");
        let mut ids = d.get_temp::<Vec<Id>>(id).unwrap_or_default();
        if ids.len() >= 192 {
            d.remove::<(TextureHandle, Vec2)>(ids.remove(0))
        }
        ids.push(key);
        d.insert_temp(id, ids);
        d.insert_temp(key, pair.clone())
    });
    Some(pair)
}
pub fn paint(p: &Painter, at: Pos2, s: &str, f: FontId, ink: Color32, z: f32) {
    if complex(s)
        && let Some((tex, size)) = texture(p.ctx(), s)
    {
        p.image(
            tex.id(),
            Rect::from_min_size(at - Vec2::splat(3. * z), size * z),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            ink,
        );
    } else {
        p.text(at, Align2::LEFT_TOP, s, f, ink);
    }
}
pub struct Outline {
    pub commands: String,
    pub origin: (f32, f32),
    pub scale: f32,
    last: (f32, f32),
}
impl Outline {
    pub fn new(x: f32, y: f32, scale: f32) -> Self {
        Self {
            commands: String::new(),
            origin: (x, y),
            scale,
            last: (0., 0.),
        }
    }
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.origin.0 + self.scale * x,
            self.origin.1 + self.scale * y,
        )
    }
}
impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.last = (x, y);
        let (a, b) = self.point(x, y);
        self.commands += &format!("{a:.3} {b:.3} m\n")
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.last = (x, y);
        let (a, b) = self.point(x, y);
        self.commands += &format!("{a:.3} {b:.3} l\n")
    }
    fn quad_to(&mut self, c: f32, d: f32, x: f32, y: f32) {
        self.curve_to(
            (self.last.0 + 2. * c) / 3.,
            (self.last.1 + 2. * d) / 3.,
            (x + 2. * c) / 3.,
            (y + 2. * d) / 3.,
            x,
            y,
        )
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b) = self.point(x1, y1);
        let (c, d) = self.point(x2, y2);
        let (e, f) = self.point(x, y);
        self.commands += &format!("{a:.3} {b:.3} {c:.3} {d:.3} {e:.3} {f:.3} c\n");
        self.last = (x, y)
    }
    fn close(&mut self) {
        self.commands += "h\n"
    }
}
