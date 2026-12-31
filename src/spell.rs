use super::*;
use windows::{
    Win32::{Globalization::*, System::Com::*},
    core::{HSTRING, PWSTR},
};
#[derive(Default)]
pub struct Check {
    index: usize,
    a: usize,
    b: usize,
    word: String,
    choices: Vec<String>,
    ignored: Vec<String>,
    status: String,
}
pub fn check(d: &Doc, start: Pos, ignored: Vec<String>, locale: &str) -> Res<Check> {
    // The UI thread owns COM initialization. Release the enumerated strings with the COM allocator.
    unsafe {
        let factory: ISpellCheckerFactory =
            CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_ALL)?;
        let checker = factory.CreateSpellChecker(&HSTRING::from(locale))?;
        for (i, p) in d.paragraphs.iter().enumerate().skip(start.0) {
            if p.text.is_empty() || p.k() == 3 {
                continue;
            }
            let errors = checker.Check(&HSTRING::from(&p.text))?;
            let text: Vec<_> = p.text.encode_utf16().collect();
            loop {
                let mut e = None;
                errors.Next(&mut e).ok()?;
                let Some(e) = e else { break };
                let a = e.StartIndex()? as usize;
                let b = a + e.Length()? as usize;
                if b > text.len() || a == b {
                    continue;
                }
                let word = String::from_utf16_lossy(&text[a..b]);
                let a = String::from_utf16_lossy(&text[..a]).chars().count();
                let b = a + word.chars().count();
                if (i, a) < start || ignored.contains(&word) {
                    continue;
                }
                let mut choices = vec![];
                if let Ok(list) = checker.Suggest(&HSTRING::from(&word)) {
                    let mut words = [PWSTR::null(); 7];
                    let mut n = 0;
                    list.Next(&mut words, Some(&mut n)).ok()?;
                    for s in &words[..n as usize] {
                        if !s.is_null() {
                            if let Ok(v) = s.to_string() {
                                choices.push(v)
                            }
                            CoTaskMemFree(Some(s.as_ptr().cast()));
                        }
                    }
                }
                return Ok(Check {
                    index: i,
                    a,
                    b,
                    word,
                    choices,
                    ignored,
                    status: String::new(),
                });
            }
        }
        Ok(Check {
            status: "Spelling check complete.".into(),
            ..Default::default()
        })
    }
}
impl Studio {
    pub fn check_words(&mut self, start: Pos) {
        let mut ignore = std::mem::take(&mut self.spell.ignored);
        ignore.extend(self.store.prefs.dictionary.lines().map(str::to_owned));
        self.spell =
            check(&self.doc, start, ignore, &self.store.prefs.locale).unwrap_or_else(|e| Check {
                status: format!("Windows spelling is unavailable. {e}"),
                ..Default::default()
            });
        if self.spell.status.is_empty() {
            self.jump(self.spell.index);
            self.cur.1 = self.spell.b;
            self.anchor.1 = self.spell.a;
            self.panel.replace = self
                .spell
                .choices
                .first()
                .cloned()
                .unwrap_or_else(|| self.spell.word.clone());
        }
    }
    pub fn spelling(&mut self, ui: &mut Ui) {
        ui.label(format!(
            "Windows spelling   /   {}",
            self.store.prefs.locale
        ));
        if !self.spell.status.is_empty() {
            ui.label(&self.spell.status);
            return;
        }
        let (i, a, b) = (self.spell.index, self.spell.a, self.spell.b);
        ui.label(bold(&self.spell.word));
        ui.label(&self.doc.paragraphs[i].text);
        ui.horizontal_wrapped(|ui| {
            for s in &self.spell.choices {
                if ui.button(s).clicked() {
                    self.panel.replace = s.clone()
                }
            }
        });
        ui.text_edit_singleline(&mut self.panel.replace);
        ui.horizontal(|ui| {
            if ui.button("Change").clicked() {
                self.anchor = (i, a);
                self.cur = (i, b);
                self.insert(&self.panel.replace.clone(), false, false);
                self.check_words(self.cur)
            }
            if ui.button("Ignore").clicked() {
                self.check_words((i, b))
            }
            if ui.button("Ignore all").clicked() {
                self.spell.ignored.push(self.spell.word.clone());
                self.check_words((i, b))
            }
        });
    }
}
