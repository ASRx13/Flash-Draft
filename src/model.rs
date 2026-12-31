use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const K: [&str; 16] = [
    "General",
    "Scene Heading",
    "Action",
    "Character",
    "Parenthetical",
    "Dialogue",
    "Transition",
    "Shot",
    "Cast List",
    "New Act",
    "End of Act",
    "Outline Body",
    "Outline 1",
    "Outline 2",
    "Outline 3",
    "Outline 4",
];
pub const NEXT: [usize; 16] = [0, 2, 2, 5, 5, 2, 1, 2, 2, 1, 9, 11, 11, 11, 11, 11];
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Element {
    pub left: f32,
    pub right: f32,
    pub before: usize,
    pub next: usize,
}
pub fn defaults() -> Vec<Element> {
    (0..16)
        .map(|k| {
            let (left, right) = match k {
                3 => (3.5, 7.25),
                4 => (3., 5.75),
                5 => (2.5, 6.),
                6 => (5.5, 7.1),
                9 | 10 => (2.5, 6.1),
                _ => (1.5, 7.5),
            };
            Element {
                left,
                right,
                before: if matches!(k, 4 | 5) {
                    0
                } else if k == 1 {
                    2
                } else {
                    1
                },
                next: NEXT[k],
            }
        })
        .collect()
}
pub const COLORS: [[u8; 3]; 9] = [
    [166, 206, 249],
    [254, 198, 220],
    [255, 237, 153],
    [169, 217, 184],
    [245, 192, 122],
    [239, 223, 186],
    [242, 161, 150],
    [205, 181, 235],
    [199, 189, 168],
];
pub type Pos = (usize, usize);
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct P {
    pub kind: String,
    pub text: String,
    pub style: String,
    pub note: String,
    pub summary: String,
    pub scene_number: String,
    pub dual: bool,
    pub revision: String,
    pub tag: String,
    pub alternatives: Vec<String>,
    pub color: usize,
    pub runs: Vec<(usize, String)>,
    pub extra_notes: Vec<String>,
    pub anchors: Vec<(usize, usize)>,
}
impl P {
    pub fn new(k: usize, t: &str) -> Self {
        Self {
            kind: K[k].into(),
            text: t.into(),
            ..Default::default()
        }
    }
    pub fn k(&self) -> usize {
        K.iter().position(|s| s == &self.kind).unwrap_or(0)
    }
    pub fn len(&self) -> usize {
        self.text.chars().count()
    }
    pub fn notes(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.note)
            .chain(self.extra_notes.iter())
            .filter(|s| !s.is_empty())
    }
    pub fn shown(&self) -> String {
        if matches!(self.k(), 1 | 3 | 6 | 7 | 9 | 10) {
            self.text.to_ascii_uppercase()
        } else {
            self.text.clone()
        }
    }
    pub fn name(&self) -> String {
        self.text.split('(').next().unwrap().trim().to_uppercase()
    }
    pub fn fmt(&self, i: usize) -> &str {
        self.runs
            .iter()
            .rev()
            .find(|a| a.0 <= i)
            .map(|a| a.1.as_str())
            .unwrap_or(&self.style)
    }
    pub fn part(&self, a: usize, b: usize) -> String {
        self.text
            .chars()
            .skip(a)
            .take(b.saturating_sub(a))
            .collect()
    }
    pub fn set_runs(&mut self, styles: Vec<String>) {
        self.runs.clear();
        if let Some(first) = styles.first() {
            self.style = first.clone();
        }
        for i in 1..styles.len() {
            if styles[i] != styles[i - 1] {
                self.runs.push((i, styles[i].clone()))
            }
        }
    }
    pub fn format(&mut self, a: usize, b: usize, style: &str, on: bool) {
        let toggle = |s: &str| {
            let mut tokens: Vec<_> = s
                .split('+')
                .filter(|f| !f.is_empty() && *f != style)
                .collect();
            if on {
                tokens.push(style)
            }
            tokens.join("+")
        };
        if self.len() == 0 {
            self.style = toggle(&self.style);
            return;
        }
        self.set_runs(
            (0..self.len())
                .map(|i| {
                    if (a..b).contains(&i) {
                        toggle(self.fmt(i))
                    } else {
                        self.fmt(i).to_owned()
                    }
                })
                .collect(),
        );
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Beat {
    pub title: String,
    pub body: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub first: usize,
    pub last: usize,
    pub rgb: [u8; 3],
    pub links: Vec<usize>,
}
impl Default for Beat {
    fn default() -> Self {
        Self {
            title: String::new(),
            body: String::new(),
            x: 30.,
            y: 70.,
            w: 242.,
            h: 148.,
            first: 0,
            last: 0,
            rgb: [255; 3],
            links: vec![],
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Set {
    pub name: String,
    pub mark: String,
    pub color: [u8; 3],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Doc {
    pub header: String,
    pub footer: String,
    pub watermark: String,
    pub highlight: String,
    pub line_spacing: f32,
    pub locked: bool,
    pub elements: Vec<Element>,
    pub title: String,
    pub author: String,
    pub contact: String,
    pub cover: bool,
    pub numbers: bool,
    pub paragraphs: Vec<P>,
    pub beats: Vec<Beat>,
    pub sets: Vec<Set>,
    pub active_set: String,
    pub tracking: bool,
    pub show_colors: bool,
    pub active_only: bool,
    pub automatic_continued: bool,
}
impl Default for Doc {
    fn default() -> Self {
        let sets = [
            "Blue",
            "Pink",
            "Yellow",
            "Green",
            "Goldenrod",
            "Buff",
            "Salmon",
            "Lavender",
            "Tan",
        ]
        .iter()
        .enumerate()
        .map(|(i, n)| Set {
            name: n.to_string(),
            mark: "*".into(),
            color: COLORS[i],
        })
        .collect();
        Self {
            header: String::new(),
            footer: String::new(),
            watermark: String::new(),
            highlight: String::new(),
            line_spacing: 1.,
            locked: false,
            elements: defaults(),
            title: "Untitled".into(),
            author: String::new(),
            contact: String::new(),
            cover: false,
            numbers: false,
            paragraphs: vec![P::new(1, "")],
            beats: vec![],
            sets,
            active_set: "Blue".into(),
            tracking: false,
            show_colors: false,
            active_only: false,
            automatic_continued: true,
        }
    }
}
impl Doc {
    pub fn sample() -> Self {
        let mut d = Self {
            title: "The Last Signal".into(),
            numbers: true,
            ..Self::default()
        };
        d.paragraphs=[
 (1,"INT. RADIO STATION - NIGHT"),(2,"Rain rattles the windows of a hilltop station. A red bulb glows above a door marked ON AIR."),
 (2,"MARA VALE, 32, turns the dial on a shortwave receiver. Static gives way to a steady pulse."),(3,"MARA"),(4,"(into the mic)"),(5,"Station Nine to the north tower. Do you copy?"),
 (2,"Three clicks. A breath."),(3,"ELI (V.O.)"),(5,"You left the porch light on."),
 (2,"Mara freezes. She looks at a photograph taped to the console. Two kids in yellow raincoats."),(3,"MARA"),(5,"Eli?"),(2,"Every light on the console goes dark."),
 (1,"EXT. NORTH TOWER - NIGHT"),(2,"A single square of gold burns above the black pines. Below it, a padlock swings in the rain."),
 (1,"INT. RADIO STATION - NIGHT"),(2,"JUNE, the night engineer, arrives with two paper cups. Mara is already pulling on her coat."),(3,"JUNE"),(5,"Where are you going?"),(3,"MARA"),(5,"Keep the line open. If he calls again, tell him I’m on my way."),
 (1,"EXT. FOREST ROAD - PRE-DAWN"),(2,"The bridge is gone. Mara leaves the car running and steps into the freezing water."),(1,"INT. NORTH TOWER - DAWN"),(2,"A reel turns on a dusty tape deck. A ribbon of tape runs out the window."),(3,"ELI (V.O.)"),(5,"I knew you’d find it."),(6,"FADE OUT.")].into_iter().map(|(k,t)|P::new(k,t)).collect();
        d.paragraphs[1].note = "Let us hear the pulse before we see its source.".into();
        for (j, (p, s)) in d
            .paragraphs
            .iter_mut()
            .filter(|p| p.k() == 1)
            .zip([
                "A voice returns on a silent frequency.",
                "A light in the abandoned tower.",
                "Mara asks June to cover for her.",
                "The flood has taken the bridge.",
                "A recording reveals the source.",
            ])
            .enumerate()
        {
            p.summary = s.into();
            p.color = j;
        }
        for (i, (title, body, color)) in [
            ("ACT ONE", "", 3),
            (
                "The call",
                "A familiar voice interrupts Mara’s night shift. The station goes dark.",
                7,
            ),
            (
                "The photograph",
                "Two children wear yellow raincoats. Only one came home.",
                9,
            ),
            ("Three clicks", "A rhythm Mara remembers from childhood.", 9),
            ("Porch light", "The stranger knows their secret.", 3),
            ("ACT TWO", "", 0),
            ("North tower", "A light comes on above the trees.", 9),
            (
                "June takes over",
                "Mara leaves the safety of the studio.",
                2,
            ),
            (
                "Through the rain",
                "The water is rising. There is no way to drive across.",
                9,
            ),
            (
                "The last bridge",
                "Mara must choose whether to turn back.",
                4,
            ),
            ("ACT THREE", "", 7),
            ("Daybreak", "A tape runs out of the open window.", 3),
            ("The recording", "One last message from Eli.", 9),
        ]
        .iter()
        .enumerate()
        {
            let act = i % 5 == 0;
            d.beats.push(Beat {
                title: title.to_string(),
                body: body.to_string(),
                x: 28. + (i % 5).saturating_sub(1) as f32 * 268.,
                y: 72. + (i / 5) as f32 * 224. + if i % 5 == 1 { 54. } else { 0. },
                w: 246.,
                h: if act {
                    40.
                } else if i % 5 == 1 {
                    124.
                } else {
                    156.
                },
                first: 1 + i / 5,
                last: 1 + i / 5,
                rgb: COLORS.get(*color).copied().unwrap_or([255; 3]),
                links: if [1, 2, 4, 7, 9].contains(&i) {
                    vec![if i == 4 {
                        9
                    } else if i == 9 {
                        12
                    } else {
                        i + 1
                    }]
                } else {
                    vec![]
                },
            });
        }
        d
    }
    pub fn mark(&mut self, i: usize) {
        if self.tracking {
            self.paragraphs[i].revision = self.active_set.clone()
        }
    }
    pub fn highlighted(&self, i: usize) -> bool {
        if self.highlight.is_empty() || !matches!(self.paragraphs[i].k(), 3..=5) {
            return false;
        }
        self.paragraphs[..=i]
            .iter()
            .rev()
            .find(|p| !matches!(p.k(), 4 | 5))
            .is_some_and(|p| p.k() == 3 && p.name() == self.highlight)
    }
    pub fn page_lock(&mut self, l: &Layout, lock: bool) {
        self.locked = lock;
        for p in &mut self.paragraphs {
            p.anchors.clear()
        }
        if lock {
            let mut page = 0;
            for line in &l.lines {
                if line.page > page {
                    self.paragraphs[line.i]
                        .anchors
                        .push((line.a, line.page + 1));
                    page = line.page;
                }
            }
        }
    }
    pub fn selection(&self, a: Pos, b: Pos) -> String {
        (a.0..=b.0)
            .map(|i| {
                self.paragraphs[i].part(
                    if i == a.0 { a.1 } else { 0 },
                    if i == b.0 { b.1 } else { usize::MAX },
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn replace(&mut self, a: Pos, b: Pos, text: &str, enter: bool) -> Pos {
        let mut p = self.paragraphs[a.0].clone();
        let end = &self.paragraphs[b.0];
        p.anchors.retain(|&(j, _)| j <= a.1);
        let after: Vec<_> = end
            .anchors
            .iter()
            .copied()
            .filter(|&(j, _)| j >= b.1 && (a.0 != b.0 || j > a.1))
            .collect();
        // Keep the next locked boundary when deleting across a page.
        let removed = self.paragraphs[a.0..=b.0]
            .iter()
            .enumerate()
            .flat_map(|(off, q)| {
                q.anchors
                    .iter()
                    .filter(move |(j, _)| (a.0 + off, *j) > a && (a.0 + off, *j) < b)
            })
            .map(|t| t.1)
            .max();
        let suffix = end.part(b.1, usize::MAX);
        let tail: Vec<_> = (b.1..end.len()).map(|j| end.fmt(j).to_owned()).collect();
        let start = p.part(0, a.1);
        let norm = text
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\t', "    ");
        let mut chunks = norm.split('\n');
        let first = chunks.next().unwrap();
        let style = p
            .fmt(if a == b { a.1.saturating_sub(1) } else { a.1 })
            .to_string();
        let mut styles: Vec<_> = (0..a.1).map(|j| p.fmt(j).to_owned()).collect();
        styles.extend(std::iter::repeat_n(style, first.chars().count()));
        p.text = start + first;
        p.set_runs(styles.clone());
        let next = self.elements[p.k()].next;
        let mut group = vec![p];
        for s in chunks {
            let k = if enter {
                next
            } else if heading(s) {
                1
            } else {
                2
            };
            let q = P::new(k, s);
            styles = vec![String::new(); q.len()];
            group.push(q);
        }
        let n = group.len();
        let last = group.last_mut().unwrap();
        let cursor = (a.0 + n - 1, last.len());
        if let Some(num) = removed {
            last.anchors.push((cursor.1, num))
        }
        last.anchors
            .extend(after.into_iter().map(|(j, num)| (cursor.1 + j - b.1, num)));
        last.text += &suffix;
        styles.extend(tail);
        last.set_runs(styles);
        self.paragraphs.splice(a.0..=b.0, group);
        for i in a.0..=cursor.0 {
            self.mark(i)
        }
        cursor
    }
    pub fn reorder(&mut self, scenes: &[usize], from: usize, to: usize) -> usize {
        let mut spans: Vec<_> = scenes
            .iter()
            .enumerate()
            .map(|(n, &i)| {
                self.paragraphs[i..scenes.get(n + 1).copied().unwrap_or(self.paragraphs.len())]
                    .to_vec()
            })
            .collect();
        let moved = spans.remove(from);
        spans.insert(to, moved);
        let start = scenes[0] + spans[..to].iter().map(Vec::len).sum::<usize>();
        self.paragraphs.truncate(scenes[0]);
        self.paragraphs.extend(spans.into_iter().flatten());
        start
    }
}
pub fn heading(s: &str) -> bool {
    ["INT.", "EXT.", "INT/EXT.", "I/E.", "INT./EXT."]
        .iter()
        .any(|t| s.trim_start().to_ascii_uppercase().starts_with(t))
}
pub const RULES: [&str; 7] = [
    "Leading whitespace",
    "Empty element",
    "Character without dialogue",
    "Consecutive dialogue",
    "Dialogue without a character",
    "Parenthetical without a cue",
    "Missing parentheses",
];
#[derive(Default, Clone, Debug)]
pub struct Line {
    pub i: usize,
    pub a: usize,
    pub b: usize,
    pub x: f32,
    pub y: f32,
    pub page: usize,
    pub label: String,
}
#[derive(Default)]
pub struct Layout {
    pub outlines: Vec<usize>,
    pub labels: Vec<String>,
    pub markers: Vec<(usize, f32, String)>,
    pub lines: Vec<Line>,
    pub starts: Vec<usize>,
    pub scenes: Vec<usize>,
    pub cast: BTreeMap<String, (usize, usize, usize)>,
    pub words: usize,
    pub pages: usize,
    pub issues: Vec<(usize, usize)>,
    pub tint: BTreeMap<usize, [u8; 3]>,
}
pub fn wrap(s: &str, width: usize) -> Vec<(usize, usize)> {
    use unicode_segmentation::UnicodeSegmentation;
    // ASCII screenplay text is fixed-pitch. Skip building the grapheme table.
    if s.is_ascii() && !s.contains('\r') {
        let width = width.max(1);
        if s.len() <= width {
            return vec![(0, s.len())];
        }
        let mut rows = Vec::new();
        let mut start = 0;
        while start < s.len() {
            let mut end = (start + width).min(s.len());
            if end < s.len()
                && let Some(at) = s.as_bytes()[start..end]
                    .iter()
                    .rposition(|b| (*b as char).is_whitespace())
            {
                end = start + at + 1;
            }
            rows.push((start, end));
            start = end;
        }
        return rows;
    }
    let mut a = 0;
    let mut rows = Vec::new();
    let mut data = vec![];
    let mut count = 0;
    let offsets = if crate::shaping::complex(s) {
        Some(crate::shaping::offsets(s))
    } else {
        None
    };
    for g in s.graphemes(true) {
        let a = count;
        count += g.chars().count();
        data.push((
            count,
            g.trim().is_empty(),
            offsets.as_ref().map_or(1., |v| (v[count] - v[a]) / 9.6),
        ))
    }
    while a < data.len() {
        let mut end = a;
        let mut used = 0.;
        let mut space = None;
        while end < data.len() && (end == a || used + data[end].2 <= width as f32 + 0.001) {
            used += data[end].2;
            if data[end].1 {
                space = Some(end + 1)
            }
            end += 1
        }
        if end < data.len()
            && let Some(b) = space
        {
            end = b
        }
        rows.push((if a == 0 { 0 } else { data[a - 1].0 }, data[end - 1].0));
        a = end;
    }
    if rows.is_empty() {
        rows.push((0, 0))
    }
    rows
}
pub fn layout(d: &Doc) -> Layout {
    let mut l = Layout::default();
    let spacing = d.line_spacing.clamp(1., 1.5);
    let limit = (54. / spacing).floor() as usize;
    let mut fixed = BTreeMap::new();
    fixed.insert(0usize, 1usize);
    let mut row = 0;
    let mut page = 0;
    let mut speaker = String::new();
    let mut columns = vec![0u8; d.paragraphs.len()];
    let mut reserve = vec![0usize; d.paragraphs.len()];
    let mut last_cue = (0, 0);
    let mut right = None;
    let mut level = 0;
    let ps = &d.paragraphs;
    // Reserve both halves before placing consecutive speeches to avoid crossing a page in one column.
    for (i, p) in ps.iter().enumerate() {
        if !p.dual || p.k() != 3 || i == 0 || !matches!(ps[i - 1].k(), 4 | 5) {
            continue;
        }
        let mut a = i - 1;
        while a > 0 && matches!(ps[a].k(), 4 | 5) {
            a -= 1
        }
        if ps[a].k() != 3 || columns[a] != 0 {
            continue;
        }
        let end = i
            + 1
            + ps[i + 1..]
                .iter()
                .take_while(|p| matches!(p.k(), 4 | 5))
                .count();
        let len = |blocks: &[P]| {
            blocks
                .iter()
                .map(|p| wrap(&p.text, if p.k() == 3 { 21 } else { 26 }).len())
                .sum::<usize>()
        };
        let rows = len(&ps[a..i]).max(len(&ps[i..end]));
        if rows <= limit - 2 {
            columns[a..i].fill(1);
            columns[i..end].fill(2);
            reserve[a] = rows;
        }
    }
    for (i, p) in ps.iter().enumerate() {
        let k = p.k();
        let prev = if i == 0 { 99 } else { ps[i - 1].k() };
        let next = ps.get(i + 1).map(P::k);
        if k == 1 {
            l.scenes.push(i);
            speaker.clear();
        }
        let words = p.text.split_whitespace().count();
        l.words += words;
        for (n, test) in [
            p.text.starts_with(char::is_whitespace),
            p.text.is_empty(),
            k == 3 && !matches!(next, Some(4 | 5)),
            k == 5 && prev == 5,
            k == 5 && !matches!(prev, 3 | 4 | 5),
            k == 4 && !matches!(prev, 3 | 5),
            k == 4 && (!p.text.starts_with('(') || !p.text.ends_with(')')),
        ]
        .iter()
        .enumerate()
        {
            if *test {
                l.issues.push((i, n))
            }
        }
        if !matches!(k, 4 | 5)
            && let Some(bottom) = right.take()
        {
            row = row.max(bottom);
        }
        let mut label = String::new();
        if k == 3 {
            let name = p.name();
            if !name.is_empty() {
                l.cast.entry(name.clone()).or_insert((i, 0, 0)).1 += 1;
            }
            if !name.is_empty()
                && d.automatic_continued
                && speaker == name
                && !p.text.to_ascii_uppercase().contains("CONT")
                && !p.dual
            {
                label = " (CONT'D)".into();
            }
            speaker = name;
            if columns[i] == 2 && last_cue.0 == page && matches!(prev, 4 | 5) {
                right = Some(row);
                row = last_cue.1;
            }
        } else if k == 5
            && let Some(c) = l.cast.get_mut(&speaker)
        {
            c.2 += words
        }
        if k >= 12 {
            level = k - 12;
            l.outlines.push(i);
        }
        let paired = columns[i] != 0;
        let rules = &d.elements[k];
        let (x, w) = if paired {
            (
                if right.is_some() { 420. } else { 144. } + if k == 3 { 48. } else { 0. },
                if k == 3 { 21 } else { 26 },
            )
        } else {
            match k {
                11..=15 => (80. + level as f32 * 22., 64 - level * 2),
                _ => (
                    rules.left * 96.,
                    ((rules.right - rules.left) * 10.).floor().max(4.) as usize,
                ),
            }
        };
        let mut rows = if p.anchors.is_empty() {
            wrap(&p.text, w)
        } else {
            vec![]
        };
        let mut start = 0;
        if !p.anchors.is_empty() {
            for stop in p.anchors.iter().map(|t| t.0).chain([p.len()]) {
                if stop > start && stop <= p.len() {
                    rows.extend(
                        wrap(&p.part(start, stop), w)
                            .into_iter()
                            .map(|(a, b)| (start + a, start + b)),
                    );
                    start = stop
                }
            }
        }
        if rows.is_empty() {
            rows.push((0, 0))
        }
        if d.locked && p.anchors.iter().any(|a| a.0 == 0) {
            if row > 0 {
                page += 1;
                row = 0
            }
            right = None
        }
        let before = if paired && matches!(k, 4 | 5) || k == 3 && right.is_some() {
            0
        } else {
            rules.before
        };
        if row > 0 {
            row += before;
        }
        let need = if paired {
            reserve[i]
        } else {
            match k {
                1 | 3 => rows.len() + 3,
                4 => rows.len() + 2,
                _ => rows.len().min(2),
            }
        };
        if row + need > limit && row > 0 {
            page += 1;
            row = 0;
            right = None;
        }
        if k == 3 {
            last_cue = (page, row);
        }
        l.starts.push(l.lines.len());
        let n = rows.len();
        for (j, (a, b)) in rows.into_iter().enumerate() {
            if d.locked
                && let Some((_, num)) = p.anchors.iter().rev().find(|t| t.0 == a)
            {
                if j != 0 && row > 0 {
                    page += 1;
                    row = 0;
                    right = None
                }
                fixed.insert(page, *num);
            }
            let split_speech =
                k == 5 && !paired && row >= limit - 2 && row + n - j > limit && j > 0;
            if split_speech {
                l.markers
                    .push((page, 96. + 16. * spacing * row as f32, "(MORE)".into()));
                page += 1;
                row = 1;
                right = None;
                l.markers.push((page, 96., format!("{} (CONT'D)", speaker)));
            } else if row >= limit || !paired && row == limit - 1 && j + 2 == n {
                page += 1;
                row = 0;
                right = None;
            }
            if d.show_colors
                && let Some(set) = d.sets.iter().find(|s| s.name == p.revision)
            {
                l.tint.insert(page, set.color);
            }
            l.lines.push(Line {
                i,
                a,
                b,
                x,
                y: 96. + 16. * spacing * row as f32,
                page,
                label: if j + 1 == n {
                    label.clone()
                } else {
                    String::new()
                },
            });
            row += 1;
        }
    }
    l.pages = page + 1;
    for pg in 0..l.pages {
        let (&first, &num) = fixed.range(..=pg).next_back().unwrap();
        let suffix = pg - first;
        l.labels.push(if !d.locked {
            (pg + 1).to_string()
        } else if suffix == 0 {
            num.to_string()
        } else if suffix <= 26 {
            format!("{}{}", num, (64 + suffix as u8) as char)
        } else {
            format!("{num}+{suffix}")
        });
    }
    l
}
impl Layout {
    pub fn at(&self, pos: Pos) -> usize {
        let mut n = self.starts[pos.0];
        while self
            .lines
            .get(n + 1)
            .is_some_and(|l| l.i == pos.0 && l.a <= pos.1)
        {
            n += 1
        }
        n
    }
    pub fn page(&self, i: usize) -> usize {
        self.lines[self.starts[i]].page + 1
    }
}
