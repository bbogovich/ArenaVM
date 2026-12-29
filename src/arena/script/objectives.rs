//! A level's objectives: named in `global/objectiveslist.txt`, and shown or completed by scripts.
use crate::assets::Assets;

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Objective {
    pub name: String,
    pub text: String,
    pub shown: bool,
    pub complete: bool,
    pub failed: bool,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Objectives {
    pub list: Vec<Objective>,
    /// Something changed; the player should be told.
    #[serde(skip)]
    pub news: bool,
    /// One has been newly shown, which is what the game's own screens announce.
    #[serde(skip)]
    pub fresh: bool,
}

/// The objectives named under one level's block, as words the string table may still replace.
pub fn parse_list(text: &str, level: &str) -> Vec<Objective> {
    let tokens = crate::bsp::tokens(text).unwrap_or_default();
    let mut out = Vec::new();
    let mut at = 0;
    while at + 1 < tokens.len() {
        if tokens[at].eq_ignore_ascii_case(level) && tokens[at + 1] == "{" {
            let mut depth = 1;
            let mut i = at + 2;
            let mut current: Option<Objective> = None;
            while i < tokens.len() && depth > 0 {
                match tokens[i].to_ascii_lowercase().as_str() {
                    "{" => depth += 1,
                    "}" => {
                        depth -= 1;
                        if depth == 1 {
                            out.extend(current.take());
                        }
                    }
                    "objective" => current = Some(Objective::default()),
                    "information" => current = None,
                    "name" => {
                        if let (Some(o), Some(v)) = (current.as_mut(), tokens.get(i + 1)) {
                            o.name = v.to_ascii_lowercase();
                            i += 1;
                        }
                    }
                    "desc" => {
                        if let (Some(o), Some(v)) = (current.as_mut(), tokens.get(i + 1)) {
                            o.text.clone_from(v);
                            i += 1;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            return out;
        }
        at += 1;
    }
    out
}

impl Objectives {
    pub fn load(&mut self, assets: &mut Assets, level: &str) {
        if let Some(Ok(bytes)) = crate::games::active().rules.files.objectives.map(|file| assets.read(file)) {
            self.list = parse_list(&crate::arena::ui::game_text(&bytes), level);
        }
    }
    fn find(&mut self, name: &str) -> Option<&mut Objective> {
        let key = name.to_ascii_lowercase();
        self.list.iter_mut().find(|o| o.name == key)
    }
    pub fn show(&mut self, name: &str, on: bool) {
        if let Some(o) = self.find(name) {
            o.shown = on;
            self.news |= on;
            self.fresh |= on;
        }
    }
    pub fn complete(&mut self, name: &str, on: bool) {
        if let Some(o) = self.find(name) {
            o.complete = on;
            self.news |= on;
        }
    }
    pub fn fail(&mut self, name: &str, on: bool) {
        if let Some(o) = self.find(name) {
            o.failed = on;
            self.news |= on;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "other\n{\n objective\n {\n name \"No\"\n desc \"no\"\n }\n}\nm1\n{\n\tobjective\n\t\t{\n\t\tname \"FindCrew\"\n\t\tdesc \"$$FindCrew$$\"\n\t\t}\n\tinformation\n\t{\n\tname \"Info\"\n\tdata \"x\"\n\t}\n\tobjective\n\t{\n\tname \"Leave\"\n\tdesc \"Get out\"\n\t}\n}\n";

    #[test]
    fn only_the_levels_own_objectives_are_read() {
        let list = parse_list(LIST, "M1");
        assert_eq!(list.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(), ["findcrew", "leave"]);
        assert_eq!(list[0].text, "$$FindCrew$$");
        assert!(parse_list(LIST, "absent").is_empty());
    }

    #[test]
    fn scripts_change_them_by_name_and_it_is_news() {
        let mut o = Objectives { list: parse_list(LIST, "m1"), news: false, fresh: false };
        o.show("FINDCREW", true);
        assert!(o.list[0].shown && o.news);
        o.news = false;
        o.complete("findcrew", true);
        assert!(o.list[0].complete && o.news);
        o.news = false;
        o.show("absent", true);
        assert!(!o.news);
    }
}
