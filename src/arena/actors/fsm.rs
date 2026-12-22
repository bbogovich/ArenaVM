//! State machines (`.st`, with shared `.ai` parts): states a character can be in, what it does
//! there, and the conditions that move it on. Parsing only; running them is `script::brain`.
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Cond {
    pub negate: bool,
    pub name: String,
    pub args: Vec<String>,
}

/// `TARGET : CONDITION ( args ) !OTHER`. No conditions means `default`.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub target: String,
    pub conds: Vec<Cond>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub name: String,
    pub args: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    pub name: String,
    pub entry: Vec<Call>,
    pub exit: Vec<Call>,
    pub rules: Vec<Rule>,
    pub legs: Vec<Rule>,
    pub torso: Vec<Rule>,
    pub behavior: Option<Call>,
    pub torso_behavior: Option<Call>,
    pub time: Option<(f32, f32)>,
    pub ignore_global: bool,
}

#[derive(Default, Debug)]
pub struct StateMap {
    pub states: Vec<State>,
    /// `globalstate`: its rules come before those of whatever state the machine is in, unless
    /// that state has `ignoreglobalstate`.
    pub global: Option<State>,
    pub by_name: BTreeMap<String, usize>,
}

/// Bring in `$include`d parts and replace `$define`d names.
pub fn expand(text: &str, read: &mut dyn FnMut(&str) -> Option<String>, depth: u32) -> String {
    let mut defines = BTreeMap::new();
    let mut out = String::new();
    expand_into(text, read, depth, &mut defines, &mut out);
    out
}

fn expand_into(
    text: &str,
    read: &mut dyn FnMut(&str) -> Option<String>,
    depth: u32,
    defines: &mut BTreeMap<String, String>,
    out: &mut String,
) {
    for line in text.lines() {
        let trimmed = line.trim_start();
        let mut words = trimmed.split_whitespace();
        match words.next().map(str::to_ascii_lowercase).as_deref() {
            Some("$include") => {
                if let (Some(file), true) = (words.next(), depth < 8) {
                    let path = file.trim_matches('"').replace('\\', "/");
                    if let Some(inner) = read(&path) {
                        expand_into(&inner, read, depth + 1, defines, out);
                    }
                }
            }
            Some("$define") => {
                if let (Some(name), Some(value)) = (words.next(), words.next()) {
                    defines.insert(format!("${}$", name.to_ascii_lowercase()), value.to_owned());
                }
            }
            _ if line.contains('$') => {
                out.push_str(&substitute(line, defines));
                out.push('\n');
            }
            _ => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
}

fn substitute(line: &str, defines: &BTreeMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('$') {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 1..];
        match tail.find('$') {
            Some(end) => {
                let key = format!("${}$", tail[..end].to_ascii_lowercase());
                match defines.get(&key) {
                    Some(value) => out.push_str(value),
                    None => out.push_str(&rest[start..start + end + 2]),
                }
                rest = &tail[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                return out;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Words of a line with quotes kept together and punctuation on its own.
fn tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\r' => {}
            '/' if chars.peek() == Some(&'/') => break,
            '"' => {
                let mut word = String::new();
                for q in chars.by_ref() {
                    if q == '"' {
                        break;
                    }
                    word.push(q);
                }
                out.push(format!("\"{word}"));
            }
            '{' | '}' | '(' | ')' | ',' | ':' => out.push(c.to_string()),
            _ => {
                let mut word = c.to_string();
                while let Some(&n) = chars.peek() {
                    if matches!(n, ' ' | '\t' | '\r' | '{' | '}' | '(' | ')' | ',' | ':' | '"') {
                        break;
                    }
                    word.push(n);
                    chars.next();
                }
                out.push(word);
            }
        }
    }
    out
}

fn unquote(word: &str) -> String {
    word.strip_prefix('"').unwrap_or(word).to_owned()
}

/// Arguments in parentheses from `at`, or the bare words that follow. Returns the next index.
fn arguments(words: &[String], mut at: usize) -> (Vec<String>, usize) {
    let mut args = Vec::new();
    if words.get(at).is_some_and(|w| w == "(") {
        at += 1;
        while at < words.len() && words[at] != ")" {
            if words[at] != "," {
                args.push(unquote(&words[at]));
            }
            at += 1;
        }
        return (args, at + 1);
    }
    while at < words.len() {
        args.push(unquote(&words[at]));
        at += 1;
    }
    (args, at)
}

fn conditions(words: &[String]) -> Vec<Cond> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let word = &words[at];
        at += 1;
        if word == "," || word == ")" || word == "(" {
            continue;
        }
        let negate = word.starts_with('!');
        let name = word.trim_start_matches('!').to_ascii_uppercase();
        if name.is_empty() {
            continue;
        }
        let mut args = Vec::new();
        if words.get(at).is_some_and(|w| w == "(") {
            let (found, next) = arguments(words, at);
            args = found;
            at = next;
        }
        if name != "DEFAULT" {
            out.push(Cond { negate, name, args });
        }
    }
    out
}

fn rule(words: &[String]) -> Option<Rule> {
    let colon = words.iter().position(|w| w == ":")?;
    let target = unquote(words.first()?);
    (colon == 1).then(|| Rule { target, conds: conditions(&words[2..]) })
}

#[derive(PartialEq, Clone, Copy)]
enum Section {
    None,
    Entry,
    Exit,
    States,
    Legs,
    Torso,
}

impl StateMap {
    pub fn parse(text: &str) -> Self {
        let mut map = Self::default();
        let mut current: Option<State> = None;
        let mut global = false;
        let mut section = Section::None;
        let mut pending = Section::None;
        let mut depth = 0;
        let mut comment = false;
        for raw in text.lines() {
            let mut line = raw.to_owned();
            if comment {
                match line.find("*/") {
                    Some(end) => {
                        line = line[end + 2..].to_owned();
                        comment = false;
                    }
                    None => continue,
                }
            }
            if let Some(start) = line.find("/*") {
                if !line[..start].contains("//") {
                    match line[start..].find("*/") {
                        Some(end) => line.replace_range(start..start + end + 2, " "),
                        None => {
                            line.truncate(start);
                            comment = true;
                        }
                    }
                }
            }
            let mut words = tokens(&line);
            // A brace may share a line with what it opens, so handle those as separate lines.
            while !words.is_empty() {
                if words[0] == "{" {
                    depth += 1;
                    if depth == 2 {
                        section = pending;
                        pending = Section::None;
                    }
                    words.remove(0);
                    continue;
                }
                if words[0] == "}" {
                    depth -= 1;
                    if depth == 1 {
                        section = Section::None;
                    }
                    if depth == 0 {
                        if let Some(state) = current.take_if(|_| global) {
                            map.global = Some(state);
                        } else if let Some(state) = current.take() {
                            map.by_name.insert(state.name.to_ascii_uppercase(), map.states.len());
                            map.states.push(state);
                        }
                    }
                    words.remove(0);
                    continue;
                }
                let end = words.iter().position(|w| w == "{" || w == "}").unwrap_or(words.len());
                let body = words.drain(..end).collect::<Vec<_>>();
                let first = body[0].to_ascii_lowercase();
                if depth == 0 {
                    if matches!(first.as_str(), "state" | "globalstate") && body.len() > 1 {
                        global = first == "globalstate";
                        current = Some(State { name: unquote(&body[1]), ..State::default() });
                    }
                    continue;
                }
                let Some(state) = current.as_mut() else { continue };
                if depth == 1 {
                    match first.as_str() {
                        "entrycommands" => pending = Section::Entry,
                        "exitcommands" => pending = Section::Exit,
                        "states" => pending = Section::States,
                        "legs" => pending = Section::Legs,
                        "torso" => pending = Section::Torso,
                        "ignoreglobalstate" => state.ignore_global = true,
                        "behavior" | "torsobehavior" if body.len() > 1 => {
                            let (args, _) = arguments(&body, 2);
                            let call = Call { name: unquote(&body[1]).to_ascii_lowercase(), args };
                            if first == "behavior" {
                                state.behavior = Some(call);
                            } else {
                                state.torso_behavior = Some(call);
                            }
                        }
                        "time" => {
                            let (args, _) = arguments(&body, 1);
                            let number = |i: usize| args.get(i).and_then(|a| a.parse::<f32>().ok());
                            if let Some(a) = number(0) {
                                state.time = Some((a, number(1).unwrap_or(a)));
                            }
                        }
                        _ => {}
                    }
                    continue;
                }
                match section {
                    Section::Entry | Section::Exit => {
                        let (args, _) = arguments(&body, 1);
                        let call = Call { name: first, args };
                        if section == Section::Entry {
                            state.entry.push(call);
                        } else {
                            state.exit.push(call);
                        }
                    }
                    Section::States => state.rules.extend(rule(&body)),
                    Section::Legs => state.legs.extend(rule(&body)),
                    Section::Torso => state.torso.extend(rule(&body)),
                    Section::None => {}
                }
            }
        }
        map
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.by_name.get(&name.to_ascii_uppercase()).copied()
    }
}

/// Package names to their files, from `global/BehaviorPackages.txt`.
pub fn parse_packages(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or("");
        let words = line.split_whitespace().collect::<Vec<_>>();
        if let [kind, name, file, ..] = words.as_slice() {
            if kind.eq_ignore_ascii_case("package") {
                out.insert(name.to_ascii_lowercase(), file.replace('\\', "/").to_ascii_lowercase());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
// Name: a test
$define RANGE 512
state START
{
	entrycommands
	{
		setvartime ( "a" )
		incontext "fight"
		groupattack
	}
	states
	{
		COMBAT : HAVE_ENEMY !RANGE ( $RANGE$ )   // far
		HOLD : default
	}
}
state COMBAT /* note */
	{
	ignoreglobalstate
	TorsoBehavior torsoAimAndFireWeapon ( 0 , 1 )
	Behavior CloseInOnEnemy ( "run" , $RANGE$ )
	legs
		{
		duck : default
		}
	time ( 1 , 3 )
	exitcommands { incontext "done" }
	states { HOLD : BEHAVIOR_DONE }
	}
state HOLD
{
	time ( 2 )
	Behavior HoldPosition
}
"#;

    fn map() -> StateMap {
        let mut none = |_: &str| None;
        StateMap::parse(&expand(SAMPLE, &mut none, 0))
    }

    #[test]
    fn states_keep_their_rules_and_conditions() {
        let m = map();
        assert_eq!(m.states.len(), 3);
        let start = &m.states[m.find("start").unwrap()];
        assert_eq!(start.rules[0].target, "COMBAT");
        assert_eq!(start.rules[0].conds[0], Cond { negate: false, name: "HAVE_ENEMY".into(), args: vec![] });
        assert_eq!(start.rules[0].conds[1], Cond { negate: true, name: "RANGE".into(), args: vec!["512".into()] });
        assert!(start.rules[1].conds.is_empty(), "default has no conditions");
    }

    #[test]
    fn a_global_state_is_kept_apart_from_the_others() {
        let m = StateMap::parse("globalstate GLOBAL_MAIN\n{\n states\n {\n OUCH : SHOW_PAIN\n }\n}\nstate START\n{\n}\nstate OUCH\n{\n}\n");
        assert_eq!(m.states.len(), 2);
        assert_eq!(m.states[0].name, "START");
        assert_eq!(m.global.unwrap().rules[0].target, "OUCH");
    }

    #[test]
    fn commands_take_either_form_of_arguments() {
        let m = map();
        let entry = &m.states[m.find("START").unwrap()].entry;
        assert_eq!(entry[0], Call { name: "setvartime".into(), args: vec!["a".into()] });
        assert_eq!(entry[1], Call { name: "incontext".into(), args: vec!["fight".into()] });
        assert_eq!(entry[2], Call { name: "groupattack".into(), args: vec![] });
    }

    #[test]
    fn a_state_holds_behaviours_animation_and_a_time_limit() {
        let m = map();
        let s = &m.states[m.find("combat").unwrap()];
        assert!(s.ignore_global);
        assert_eq!(s.behavior.as_ref().unwrap().name, "closeinonenemy");
        assert_eq!(s.behavior.as_ref().unwrap().args, ["run", "512"]);
        assert_eq!(s.torso_behavior.as_ref().unwrap().args, ["0", "1"]);
        assert_eq!(s.legs[0].target, "duck");
        assert_eq!(s.time, Some((1., 3.)));
        assert_eq!(s.exit[0].args, ["done"]);
        assert_eq!(s.rules[0].target, "HOLD");
        let hold = &m.states[m.find("hold").unwrap()];
        assert_eq!(hold.time, Some((2., 2.)));
        assert!(hold.behavior.as_ref().unwrap().args.is_empty());
    }

    #[test]
    fn included_parts_share_the_defines_of_their_file() {
        let mut read = |path: &str| (path == "ai/x.ai").then(|| "state INNER\n{\n time ( $WAIT$ )\n}\n".to_owned());
        let text = expand("$define WAIT 7\n$include ai/x.ai\n", &mut read, 0);
        let m = StateMap::parse(&text);
        assert_eq!(m.states[0].time, Some((7., 7.)));
    }

    #[test]
    fn package_lists_map_names_to_files() {
        let p = parse_packages("// note\nPackage\tBorg_Core\t\tai\\b.st\nother line\n");
        assert_eq!(p["borg_core"], "ai/b.st");
        assert_eq!(p.len(), 1);
    }
}
