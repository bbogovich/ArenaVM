//! Reading a compiled level script (`IBI`): a header of 8 bytes, then blocks. Each has an id, a
//! count of members and a byte of flags; each member an id, a size and its bytes, little-endian.
//! A block is one command, a member one word of it. Every command's words are checked as it is
//! read, so a script that reads is one that can be run. Worked out from the game's own scripts and
//! from its program, read without running it (`docs/games/ef/README.md`).
use crate::assets::Assets;
use anyhow::{bail, ensure, Context, Result};
use macroquad::prelude::{vec3, Vec3};
use std::collections::BTreeMap;

/// A value written in a script, worked out when its command is reached.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Text(String),
    Number(f32),
    Vector(Vec3),
    /// A variable, or something the game knows about whoever runs the script.
    Get(Kind, String),
    Random(f32, f32),
    /// Where a `ref_tag` stands, or with `true` which way it faces.
    Tag(Box<Expr>, bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Vector,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compare {
    Greater,
    Less,
    Equal,
    Unequal,
}

/// What a `camera` command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shot {
    /// Angles, a direction for each to turn in, and a time.
    Pan,
    /// Field of view and a time.
    Zoom,
    /// Place and a time.
    Move,
    /// Colour and strength it starts from, those it goes to, and a time.
    Fade,
    /// A recorded flight.
    Path,
    Enable,
    Disable,
    /// Strength and a time.
    Shake,
    /// The path it moves along, a speed, and whether to start on it.
    Track,
    /// How far it keeps from what it follows, and whether to be there at once.
    Distance,
    /// A group to keep in view, a speed, and whether to look at once.
    Follow,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// The commands up to its end are for the one named, in place of what it was doing with `true`,
    /// else before that.
    Affect(Expr, bool),
    Sound(String, Expr),
    Move { to: Expr, angles: Option<Expr>, time: Expr },
    Rotate(Expr, Expr),
    Wait(Expr),
    End,
    Set(String, Expr),
    Loop(Expr),
    Print(Expr),
    Use(Expr),
    Flush,
    Run(Expr),
    Kill(Expr),
    Remove(Expr),
    Camera(Shot, Vec<Expr>),
    If(Expr, Compare, Expr),
    Else,
    Task(String),
    Do(String),
    Declare(Kind, String),
    Free(String),
    Signal(Expr),
    WaitSignal(Expr),
    Play(String, Expr),
}

impl Op {
    pub fn name(&self) -> &'static str {
        match self {
            Op::Affect(..) => "affect",
            Op::Sound(..) => "sound",
            Op::Move { .. } => "move",
            Op::Rotate(..) => "rotate",
            Op::Wait(_) => "wait",
            Op::End => "end",
            Op::Set(..) => "set",
            Op::Loop(_) => "loop",
            Op::Print(_) => "print",
            Op::Use(_) => "use",
            Op::Flush => "flush",
            Op::Run(_) => "run",
            Op::Kill(_) => "kill",
            Op::Remove(_) => "remove",
            Op::Camera(..) => "camera",
            Op::If(..) => "if",
            Op::Else => "else",
            Op::Task(_) => "task",
            Op::Do(_) => "do",
            Op::Declare(..) => "declare",
            Op::Free(_) => "free",
            Op::Signal(_) => "signal",
            Op::WaitSignal(_) => "waitsignal",
            Op::Play(..) => "play",
        }
    }
    fn opens(&self) -> bool {
        matches!(self, Op::Affect(..) | Op::Loop(_) | Op::If(..) | Op::Else | Op::Task(_))
    }
}

/// A script ready to run: its commands in order, and for one that opens a block where that ends.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Script {
    pub ops: Vec<Op>,
    pub ends: Vec<usize>,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(size).context("cut short")?;
        self.0 = rest;
        Ok(head)
    }
    fn int(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into()?))
    }
}

/// The members of a block, taken one word at a time.
struct Members<'a>(std::collections::VecDeque<(i32, &'a [u8])>);

impl Members<'_> {
    fn text(&mut self) -> Result<String> {
        match self.expr()? {
            Expr::Text(text) => Ok(text),
            other => bail!("a name was expected, not {other:?}"),
        }
    }
    fn number(&mut self) -> Result<f32> {
        match self.expr()? {
            Expr::Number(number) => Ok(number),
            other => bail!("a number was expected, not {other:?}"),
        }
    }
    fn kind(&mut self) -> Result<Kind> {
        Ok(match self.number()? as i32 {
            4 => Kind::Text,
            5 | 6 => Kind::Number,
            14 => Kind::Vector,
            other => bail!("unknown kind of value {other}"),
        })
    }
    fn expr(&mut self) -> Result<Expr> {
        let (id, bytes) = self.0.pop_front().context("a word is missing")?;
        Ok(match id {
            4 | 7 => {
                let text = bytes.strip_suffix(b"\0").context("a string without its end")?;
                Expr::Text(text.iter().map(|&b| b as char).collect())
            }
            5 => Expr::Number(i32::from_le_bytes(bytes.try_into()?) as f32),
            6 => {
                let number = f32::from_le_bytes(bytes.try_into()?);
                ensure!(number.is_finite(), "a number that is none");
                Expr::Number(number)
            }
            14 => Expr::Vector(vec3(self.number()?, self.number()?, self.number()?)),
            36 => Expr::Get(self.kind()?, self.text()?),
            37 => Expr::Random(self.number()?, self.number()?),
            49 => {
                let name = self.expr()?;
                match self.number()? as i32 {
                    53 => Expr::Tag(Box::new(name), true),
                    54 => Expr::Tag(Box::new(name), false),
                    other => bail!("unknown part of a tag {other}"),
                }
            }
            other => bail!("unknown word {other}"),
        })
    }
    fn compare(&mut self) -> Result<Compare> {
        let (id, _) = self.0.pop_front().context("a comparison is missing")?;
        Ok(match id {
            15 => Compare::Greater,
            16 => Compare::Less,
            17 => Compare::Equal,
            18 => Compare::Unequal,
            other => bail!("unknown comparison {other}"),
        })
    }
    fn camera(&mut self) -> Result<Op> {
        let (shot, words) = match self.number()? as i32 {
            57 => (Shot::Pan, 3),
            58 => (Shot::Zoom, 2),
            59 => (Shot::Move, 2),
            60 => (Shot::Fade, 5),
            61 => (Shot::Path, 1),
            62 => (Shot::Enable, 0),
            63 => (Shot::Disable, 0),
            64 => (Shot::Shake, 2),
            66 => (Shot::Track, 3),
            67 => (Shot::Distance, 2),
            68 => (Shot::Follow, 3),
            other => bail!("unknown camera command {other}"),
        };
        Ok(Op::Camera(shot, (0..words).map(|_| self.expr()).collect::<Result<_>>()?))
    }
    fn op(&mut self, id: i32) -> Result<Op> {
        Ok(match id {
            19 => Op::Affect(
                self.expr()?,
                match self.number()? as i32 {
                    55 => false,
                    56 => true,
                    other => bail!("unknown way to affect {other}"),
                },
            ),
            20 => Op::Sound(self.text()?, self.expr()?),
            21 => {
                let to = self.expr()?;
                let second = self.expr()?;
                match self.0.is_empty() {
                    true => Op::Move { to, angles: None, time: second },
                    false => Op::Move { to, angles: Some(second), time: self.expr()? },
                }
            }
            22 => Op::Rotate(self.expr()?, self.expr()?),
            23 => Op::Wait(self.expr()?),
            25 => Op::End,
            26 => match self.expr()? {
                // One of the game's scripts asks for the key's value where only the key belongs:
                // the key is meant (assumed).
                Expr::Text(key) | Expr::Get(_, key) => Op::Set(key, self.expr()?),
                other => bail!("a key was expected, not {other:?}"),
            },
            27 => Op::Loop(self.expr()?),
            29 => Op::Print(self.expr()?),
            30 => Op::Use(self.expr()?),
            31 => Op::Flush,
            32 => Op::Run(self.expr()?),
            33 => Op::Kill(self.expr()?),
            34 => Op::Remove(self.expr()?),
            35 => self.camera()?,
            38 => Op::If(self.expr()?, self.compare()?, self.expr()?),
            39 => Op::Else,
            41 => Op::Task(self.text()?),
            42 => Op::Do(self.text()?),
            43 => Op::Declare(self.kind()?, self.text()?),
            44 => Op::Free(self.text()?),
            46 => Op::Signal(self.expr()?),
            47 => Op::WaitSignal(self.expr()?),
            48 => Op::Play(self.text()?, self.expr()?),
            other => bail!("unknown command {other}"),
        })
    }
}

impl Script {
    pub fn read(data: &[u8]) -> Result<Self> {
        let mut data = Reader(data);
        ensure!(data.take(4).is_ok_and(|head| head == b"IBI\0"), "not a compiled script");
        data.take(4)?;
        let (mut ops, mut open) = (Vec::new(), Vec::new());
        let mut ends = Vec::new();
        while !data.0.is_empty() {
            let at = ops.len();
            let mut one = || -> Result<Op> {
                let (id, count) = (data.int()?, data.int()?);
                data.take(1)?;
                let mut members = Members(Default::default());
                for _ in 0..count {
                    let (id, size) = (data.int()?, data.int()?);
                    members.0.push_back((id, data.take(usize::try_from(size)?)?));
                }
                let op = members.op(id)?;
                ensure!(members.0.is_empty(), "{} words too many for {}", members.0.len(), op.name());
                Ok(op)
            };
            let op = one().with_context(|| format!("command {at}"))?;
            ends.push(at);
            if op == Op::End {
                let start: usize = open.pop().with_context(|| format!("command {at} ends nothing"))?;
                ends[start] = at;
            } else if op.opens() {
                open.push(at);
            }
            ops.push(op);
        }
        ensure!(open.is_empty(), "{} blocks without an end", open.len());
        Ok(Self { ops, ends })
    }
}

/// Where a script named in a map or by another script lies.
pub fn path_of(name: &str) -> String {
    let name = name.trim().to_ascii_lowercase().replace('\\', "/");
    format!("real_scripts/{}.ibi", name.strip_suffix(".ibi").unwrap_or(&name))
}

/// Read every script and count what they use, for `--arena-level-script-check`: an error when one
/// can't be read whole.
pub fn census(assets: &mut Assets) -> Result<()> {
    let names: Vec<String> = assets.names().filter(|n| n.starts_with("real_scripts/") && n.ends_with(".ibi")).map(str::to_owned).collect();
    let (mut commands, mut keys) = (BTreeMap::<String, usize>::new(), BTreeMap::<String, usize>::new());
    let (mut read, mut failed) = (0, Vec::new());
    for name in &names {
        match assets.read(name).and_then(|bytes| Script::read(&bytes)) {
            Ok(script) => {
                read += 1;
                for op in &script.ops {
                    let command = match op {
                        Op::Camera(shot, _) => format!("camera {shot:?}").to_lowercase(),
                        _ => op.name().to_owned(),
                    };
                    *commands.entry(command).or_default() += 1;
                    if let Op::Set(key, _) = op {
                        *keys.entry(key.to_ascii_uppercase()).or_default() += 1;
                    }
                }
            }
            Err(error) => failed.push(format!("{name}: {error:#}")),
        }
    }
    let most = |counts: &BTreeMap<String, usize>| {
        let mut list: Vec<_> = counts.iter().map(|(name, n)| (*n, name.clone())).collect();
        list.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        list
    };
    println!("commands:");
    for (n, name) in most(&commands) {
        println!("  {n:>6}  {name}");
    }
    println!("{} keys set, {} times:", keys.len(), keys.values().sum::<usize>());
    for (n, name) in most(&keys) {
        println!("  {n:>6}  {name}{}", if name.starts_with("SET_") { "" } else { "  (the scripts' own)" });
    }
    for line in &failed {
        println!("  {line}");
    }
    // Last, where the checks look for it.
    println!("{read} of {} level scripts read whole, {} commands", names.len(), commands.values().sum::<usize>());
    ensure!(failed.is_empty() && read > 0, "{} level scripts can't be read", failed.len());
    Ok(())
}

/// Made-up scripts for tests.
#[cfg(test)]
pub mod made {
    pub type Member = (i32, Vec<u8>);
    pub type Block = (i32, Vec<Member>);
    pub fn text(s: &str) -> Member {
        (4, [s.as_bytes(), b"\0"].concat())
    }
    pub fn number(n: f32) -> Member {
        (6, n.to_le_bytes().to_vec())
    }
    /// A word that only says what the next ones are.
    pub fn word(id: i32) -> Member {
        (id, (id as f32).to_le_bytes().to_vec())
    }
    /// A command whose words are all strings.
    pub fn say(id: i32, words: &[&str]) -> Block {
        (id, words.iter().map(|w| text(w)).collect())
    }
    pub fn wait(ms: f32) -> Block {
        (23, vec![number(ms)])
    }
    pub fn end() -> Block {
        (25, vec![])
    }
    pub fn affect(name: &str, how: f32) -> Block {
        (19, vec![text(name), number(how)])
    }
    pub fn bytes(blocks: &[Block]) -> Vec<u8> {
        let mut out = b"IBI\0\0\0\xc0?".to_vec();
        for (id, members) in blocks {
            out.extend(id.to_le_bytes());
            out.extend((members.len() as i32).to_le_bytes());
            out.push(0);
            for (member, bytes) in members {
                out.extend(member.to_le_bytes());
                out.extend((bytes.len() as i32).to_le_bytes());
                out.extend(bytes);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::made::*;
    use super::*;

    /// TC-1 (R-EF-004.C1): each command is known by its id, with its words, and a block by where
    /// it ends.
    #[test]
    fn a_script_is_read_command_by_command() {
        let data = bytes(&[
            affect("kenn", 56.),
            (26, vec![text("SET_ORIGIN"), word(49), text("here"), number(54.)]),
            (38, vec![word(36), number(6.), text("count"), word(15), number(2.)]),
            (23, vec![word(37), number(100.), number(200.)]),
            end(),
            end(),
            (21, vec![word(14), number(1.), number(2.), number(3.), number(500.)]),
            (35, vec![number(62.)]),
            (35, vec![number(64.), number(2.), number(400.)]),
            (35, vec![number(66.), text("track"), number(9.), number(1.)]),
            (35, vec![number(67.), number(72.), number(1.)]),
            (26, vec![word(36), number(6.), text("SET_COUNT"), text("3")]),
        ]);
        let script = Script::read(&data).unwrap();
        assert_eq!(script.ops[0], Op::Affect(Expr::Text("kenn".into()), true));
        assert_eq!(script.ops[1], Op::Set("SET_ORIGIN".into(), Expr::Tag(Box::new(Expr::Text("here".into())), false)));
        assert_eq!(script.ops[2], Op::If(Expr::Get(Kind::Number, "count".into()), Compare::Greater, Expr::Number(2.)));
        assert_eq!(script.ops[3], Op::Wait(Expr::Random(100., 200.)));
        assert_eq!((script.ends[0], script.ends[2]), (5, 4));
        assert_eq!(script.ops[6], Op::Move { to: Expr::Vector(vec3(1., 2., 3.)), angles: None, time: Expr::Number(500.) });
        assert_eq!(script.ops[7], Op::Camera(Shot::Enable, vec![]));
        assert_eq!(script.ops[8], Op::Camera(Shot::Shake, vec![Expr::Number(2.), Expr::Number(400.)]));
        assert!(matches!(&script.ops[9], Op::Camera(Shot::Track, words) if words.len() == 3));
        assert!(matches!(&script.ops[10], Op::Camera(Shot::Distance, words) if words.len() == 2));
        assert_eq!(script.ops[11], Op::Set("SET_COUNT".into(), Expr::Text("3".into())));
    }

    /// TC-1: what isn't known, or is cut short, is an error and not passed over.
    #[test]
    fn a_script_that_is_not_understood_is_an_error() {
        let whole = bytes(&[wait(100.), say(30, &["door"])]);
        assert!(Script::read(&whole).is_ok());
        for bad in [b"text".to_vec(), whole[..whole.len() - 3].to_vec(), bytes(&[(99, vec![])]), bytes(&[end()]), bytes(&[say(41, &["open"])]), bytes(&[say(30, &["one", "two"])]), bytes(&[(35, vec![number(1.)])])] {
            assert!(Script::read(&bad).is_err());
        }
    }

    #[test]
    fn a_script_is_found_whatever_its_case_and_slashes() {
        assert_eq!(path_of("Borg1\\Intro"), "real_scripts/borg1/intro.ibi");
    }
}
