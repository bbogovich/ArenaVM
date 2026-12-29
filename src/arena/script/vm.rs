//! Runs compiled scripts as cooperative threads. A thread runs until it waits for something;
//! the world says when that wait is over. Commands the VM does not own go to the `Host`.
use super::lang::{BinOp, Op, Program, Value};
use macroquad::prelude::{vec3, Vec3};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Wake {
    Ready,
    Time(f32),
    /// Until an entity's queued motion is finished.
    Entity(usize),
    Thread(u32),
    /// Until an entity has finished speaking.
    Dialog(usize),
    /// Until the world says a named condition holds, such as the player being ready.
    Condition(String),
}

pub enum Reply {
    Value(Value),
    Wait(Wake),
}

/// The game world, as scripts see it.
pub trait Host {
    fn named(&mut self, name: &str) -> Value;
    fn command(&mut self, current: Option<usize>, target: Option<usize>, name: &str, args: &[Value]) -> Reply;
    /// Whether a wait on this condition is still in progress.
    fn waiting(&self, wake: &Wake) -> bool;
    /// Threads the world wants started: function name, and the entity that started them.
    fn take_threads(&mut self) -> Vec<(String, Option<usize>)>;
    /// Called for an entity command that could not find its entity.
    fn missing_target(&mut self, _name: &str) {}
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Frame {
    function: usize,
    pc: usize,
    locals: Vec<Value>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Thread {
    pub id: u32,
    frames: Vec<Frame>,
    stack: Vec<Value>,
    pub wake: Wake,
    current: Option<usize>,
    /// What the thread calls itself (`threadname`), for `killthread` to find it by.
    #[serde(default)]
    name: Option<String>,
}

/// What a saved game keeps of the running scripts. The program itself comes from the discs.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct VmState {
    threads: Vec<Thread>,
    globals: Vec<Value>,
    next_id: u32,
    time: f32,
    rng: u32,
    finished: Vec<u32>,
}

impl Vm {
    /// Which function a thread is in, and what it waits for.
    pub fn describe(&self, thread: &Thread) -> String {
        let name = thread.frames.last().map_or("?", |f| self.program.functions[f.function].name.as_str());
        format!("{name}: {:?}", thread.wake)
    }
    pub fn snapshot(&self) -> VmState {
        let mut threads = self.threads.clone();
        for thread in &mut threads {
            if let Wake::Time(t) = &mut thread.wake {
                if !t.is_finite() {
                    *t = 1e30;
                }
            }
            thread.stack.iter_mut().for_each(|v| *v = v.finite());
            for frame in &mut thread.frames {
                frame.locals.iter_mut().for_each(|v| *v = v.finite());
            }
        }
        VmState {
            threads,
            globals: self.globals.iter().map(Value::finite).collect(),
            next_id: self.next_id,
            time: self.time,
            rng: self.rng,
            finished: self.finished.clone(),
        }
    }
    pub fn restore(&mut self, state: VmState) {
        self.threads = state.threads;
        self.globals = state.globals;
        self.next_id = state.next_id;
        self.time = state.time;
        self.rng = state.rng;
        self.finished = state.finished;
    }
}

pub struct Vm {
    pub program: Program,
    pub threads: Vec<Thread>,
    globals: Vec<Value>,
    next_id: u32,
    pub time: f32,
    rng: u32,
    /// Threads cut short for running too long without waiting.
    pub runaway: u32,
    /// Which functions were cut short, for the check's report.
    pub spinners: std::collections::BTreeMap<String, u32>,
    finished: Vec<u32>,
}

/// How many operations a thread may run per step. Past this it must be spinning; it continues
/// on the next step, which keeps a faulty loop from freezing the game.
const BUDGET: usize = 10_000;

pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Float(f) => *f != 0.,
        Value::Str(s) => !s.is_empty(),
        Value::Vector(v) => *v != Vec3::ZERO,
        Value::Entity(_) => true,
        Value::Null => false,
    }
}
pub fn float(value: Option<&Value>) -> f32 {
    match value {
        Some(Value::Float(f)) => *f,
        Some(Value::Str(s)) => s.trim().parse().unwrap_or(0.),
        Some(Value::Entity(e)) => *e as f32,
        _ => 0.,
    }
}
pub fn text(value: Option<&Value>) -> String {
    match value {
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Float(f)) => number_text(*f),
        Some(Value::Vector(v)) => format!("{} {} {}", number_text(v.x), number_text(v.y), number_text(v.z)),
        _ => String::new(),
    }
}
fn number_text(f: f32) -> String {
    if f.fract() == 0. && f.abs() < 1e9 {
        format!("{}", f as i64)
    } else {
        format!("{f}")
    }
}
pub fn vector(value: Option<&Value>) -> Vec3 {
    match value {
        Some(Value::Vector(v)) => *v,
        Some(Value::Str(s)) => {
            let v = s.split_whitespace().map(|t| t.parse().unwrap_or(0.)).collect::<Vec<f32>>();
            vec3(
                v.first().copied().unwrap_or(0.),
                v.get(1).copied().unwrap_or(0.),
                v.get(2).copied().unwrap_or(0.),
            )
        }
        Some(Value::Float(f)) => Vec3::splat(*f),
        _ => Vec3::ZERO,
    }
}

fn binary(op: BinOp, a: Value, b: Value) -> Value {
    use BinOp::*;
    let boolean = |v: bool| Value::Float(v as i32 as f32);
    match op {
        And => return boolean(truthy(&a) && truthy(&b)),
        Or => return boolean(truthy(&a) || truthy(&b)),
        Eq => return boolean(equal(&a, &b)),
        Ne => return boolean(!equal(&a, &b)),
        _ => {}
    }
    if op == Add && (matches!(a, Value::Str(_)) || matches!(b, Value::Str(_))) {
        return Value::Str(text(Some(&a)) + &text(Some(&b)));
    }
    match (&a, &b) {
        (Value::Vector(x), Value::Vector(y)) => match op {
            Add => return Value::Vector(*x + *y),
            Sub => return Value::Vector(*x - *y),
            Mul => return Value::Float(x.dot(*y)),
            _ => {}
        },
        (Value::Vector(x), other) => {
            let f = float(Some(other));
            match op {
                Mul => return Value::Vector(*x * f),
                Div if f != 0. => return Value::Vector(*x / f),
                _ => {}
            }
        }
        (other, Value::Vector(y)) if op == Mul => return Value::Vector(*y * float(Some(other))),
        _ => {}
    }
    let (x, y) = (float(Some(&a)), float(Some(&b)));
    Value::Float(match op {
        Add => x + y,
        Sub => x - y,
        Mul => x * y,
        Div => if y != 0. { x / y } else { 0. },
        Mod => if y != 0. { x % y } else { 0. },
        Lt => (x < y) as i32 as f32,
        Gt => (x > y) as i32 as f32,
        Le => (x <= y) as i32 as f32,
        Ge => (x >= y) as i32 as f32,
        BitAnd => ((x as i32) & (y as i32)) as f32,
        BitOr => ((x as i32) | (y as i32)) as f32,
        BitXor => ((x as i32) ^ (y as i32)) as f32,
        Shl => ((x as i32) << ((y as i32) & 31)) as f32,
        Shr => ((x as i32) >> ((y as i32) & 31)) as f32,
        And | Or | Eq | Ne => unreachable!(),
    })
}
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Float(f)) | (Value::Float(f), Value::Null) => *f == 0.,
        (Value::Str(x), Value::Str(y)) => x.eq_ignore_ascii_case(y),
        (Value::Str(x), other) | (other, Value::Str(x)) if !matches!(other, Value::Null | Value::Entity(_)) => {
            x == &text(Some(other))
        }
        _ => a == b,
    }
}

impl Vm {
    pub fn new(program: Program) -> Self {
        let globals = program.globals.clone();
        Self {
            program,
            threads: Vec::new(),
            globals,
            next_id: 1,
            time: 0.,
            rng: 0x2545_F491,
            runaway: 0,
            spinners: Default::default(),
            finished: Vec::new(),
        }
    }
    fn frame(&self, function: usize, args: Vec<Value>) -> Frame {
        let f = &self.program.functions[function];
        let mut locals = f.locals.clone();
        for (slot, value) in locals.iter_mut().zip(args) {
            *slot = value;
        }
        Frame { function, pc: 0, locals }
    }
    fn begin(&mut self, function: usize, args: Vec<Value>, current: Option<usize>) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let frame = self.frame(function, args);
        self.threads.push(Thread { id, frames: vec![frame], stack: Vec::new(), wake: Wake::Ready, current, name: None });
        id
    }
    /// Start a function by name. False when the script has no such function.
    pub fn start(&mut self, name: &str, current: Option<usize>) -> bool {
        let Some(&function) = self.program.by_name.get(&name.to_ascii_lowercase()) else { return false };
        self.begin(function, Vec::new(), current);
        true
    }
    /// Start the random numbers over from `seed`.
    pub fn seed(&mut self, seed: u32) {
        // Mixed, so that near seeds part at once; the generator never leaves zero.
        self.rng = (seed ^ 0x2545_F491).wrapping_mul(0x9E37_79B1).max(1);
    }
    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng % 1_000_000) as f32 / 1_000_000.
    }

    /// Advance script time and run every thread that is ready.
    pub fn step(&mut self, dt: f32, host: &mut dyn Host) {
        self.time += dt;
        for (name, current) in host.take_threads() {
            self.start(&name, current);
        }
        let mut index = 0;
        while index < self.threads.len() {
            let ready = match &self.threads[index].wake {
                Wake::Ready => true,
                Wake::Time(at) => self.time >= *at,
                Wake::Thread(id) => !self.threads.iter().any(|t| t.id == *id),
                other => !host.waiting(other),
            };
            if ready {
                self.threads[index].wake = Wake::Ready;
                let mut thread = self.threads.swap_remove(index);
                let alive = self.run(&mut thread, host);
                if alive {
                    let at = index.min(self.threads.len());
                    self.threads.push(thread);
                    let last = self.threads.len() - 1;
                    self.threads.swap(at, last);
                } else {
                    self.finished.push(thread.id);
                    continue;
                }
            }
            index += 1;
        }
        for (name, current) in host.take_threads() {
            self.start(&name, current);
        }
    }

    /// Run a thread until it waits or ends. True if it still has work to do.
    fn run(&mut self, thread: &mut Thread, host: &mut dyn Host) -> bool {
        let mut budget = BUDGET;
        loop {
            if budget == 0 {
                self.runaway += 1;
                if let Some(frame) = thread.frames.last() {
                    let name = self.program.functions[frame.function].name.clone();
                    *self.spinners.entry(name).or_default() += 1;
                }
                return true;
            }
            budget -= 1;
            let Some(frame) = thread.frames.last_mut() else { return false };
            let function = frame.function;
            let Some(op) = self.program.functions[function].code.get(frame.pc).cloned() else {
                thread.frames.pop();
                continue;
            };
            frame.pc += 1;
            match op {
                Op::Const(v) => thread.stack.push(v),
                Op::Local(i) => thread.stack.push(frame.locals.get(i).cloned().unwrap_or(Value::Null)),
                Op::SetLocal(i) => {
                    if let (Some(slot), Some(v)) = (frame.locals.get_mut(i), thread.stack.last()) {
                        *slot = v.clone();
                    }
                }
                Op::Global(i) => thread.stack.push(self.globals.get(i).cloned().unwrap_or(Value::Null)),
                Op::SetGlobal(i) => {
                    if let (Some(slot), Some(v)) = (self.globals.get_mut(i), thread.stack.last()) {
                        *slot = v.clone();
                    }
                }
                Op::Pop => {
                    thread.stack.pop();
                }
                Op::Dup => {
                    let v = thread.stack.last().cloned().unwrap_or(Value::Null);
                    thread.stack.push(v);
                }
                Op::Bin(op) => {
                    let b = thread.stack.pop().unwrap_or(Value::Null);
                    let a = thread.stack.pop().unwrap_or(Value::Null);
                    thread.stack.push(binary(op, a, b));
                }
                Op::Not => {
                    let v = thread.stack.pop().unwrap_or(Value::Null);
                    thread.stack.push(Value::Float(!truthy(&v) as i32 as f32));
                }
                Op::Neg => {
                    let v = thread.stack.pop().unwrap_or(Value::Null);
                    thread.stack.push(match v {
                        Value::Vector(x) => Value::Vector(-x),
                        other => Value::Float(-float(Some(&other))),
                    });
                }
                Op::Jump(to) => frame.pc = to,
                Op::JumpFalse(to) => {
                    let v = thread.stack.pop().unwrap_or(Value::Null);
                    if !truthy(&v) {
                        frame.pc = to;
                    }
                }
                Op::JumpFalseKeep(to) => {
                    if !thread.stack.last().is_some_and(truthy) {
                        frame.pc = to;
                    }
                }
                Op::JumpTrueKeep(to) => {
                    if thread.stack.last().is_some_and(truthy) {
                        frame.pc = to;
                    }
                }
                Op::Call(function, count) => {
                    let args = take(&mut thread.stack, count);
                    if thread.frames.len() >= 256 {
                        return false;
                    }
                    let frame = self.frame(function, args);
                    thread.frames.push(frame);
                }
                Op::Thread(function, count) => {
                    let args = take(&mut thread.stack, count);
                    let id = self.begin(function, args, thread.current);
                    thread.stack.push(Value::Float(id as f32));
                }
                Op::Named(name) => thread.stack.push(host.named(&name)),
                Op::NamedDynamic => {
                    let v = thread.stack.pop().unwrap_or(Value::Null);
                    let name = text(Some(&v)).to_ascii_lowercase();
                    thread.stack.push(host.named(name.trim_start_matches('$')));
                }
                Op::Return(with_value) => {
                    let value = with_value.then(|| thread.stack.pop()).flatten();
                    thread.frames.pop();
                    thread.stack.push(value.unwrap_or(Value::Float(0.)));
                    if thread.frames.is_empty() {
                        return false;
                    }
                }
                Op::Host(name, count) => {
                    let args = take(&mut thread.stack, count);
                    let reply = self
                        .builtin(thread, &name, &args)
                        .unwrap_or_else(|| host.command(thread.current, None, &name, &args));
                    if self.apply(thread, reply) {
                        return true;
                    }
                }
                Op::Method(name, count) => {
                    let args = take(&mut thread.stack, count);
                    let target = thread.stack.pop();
                    let reply = match target {
                        Some(Value::Entity(entity)) => host.command(thread.current, Some(entity), &name, &args),
                        _ => {
                            host.missing_target(&name);
                            Reply::Value(Value::Float(0.))
                        }
                    };
                    if self.apply(thread, reply) {
                        return true;
                    }
                }
            }
        }
    }
    /// True when the thread has to stop and wait.
    fn apply(&mut self, thread: &mut Thread, reply: Reply) -> bool {
        match reply {
            Reply::Value(value) => {
                thread.stack.push(value);
                false
            }
            Reply::Wait(wake) => {
                thread.stack.push(Value::Float(0.));
                thread.wake = wake;
                true
            }
        }
    }
    /// Commands about scripts themselves, and plain maths.
    fn builtin(&mut self, thread: &mut Thread, name: &str, args: &[Value]) -> Option<Reply> {
        let a = args.first();
        let value = |v: f32| Some(Reply::Value(Value::Float(v)));
        match name {
            "wait" => Some(Reply::Wait(Wake::Time(self.time + float(a)))),
            "pause" => Some(Reply::Wait(Wake::Time(f32::INFINITY))),
            "waitforthread" => Some(Reply::Wait(Wake::Thread(float(a) as u32))),
            "killthread" => {
                match a {
                    Some(Value::Str(s)) => {
                        let function = self.program.by_name.get(&s.to_ascii_lowercase()).copied();
                        self.threads.retain(|t| {
                            let named = t.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(s));
                            !named && (function.is_none() || t.frames.first().map(|f| f.function) != function)
                        });
                    }
                    other => {
                        let id = float(other) as u32;
                        self.threads.retain(|t| t.id != id);
                    }
                }
                value(0.)
            }
            "threadname" => {
                thread.name = Some(text(a));
                value(0.)
            }
            // The thread with this number, or the one asking.
            "terminate" => {
                match a.map(|_| float(a) as u32) {
                    Some(id) if id != thread.id => self.threads.retain(|t| t.id != id),
                    _ => thread.frames.clear(),
                }
                value(0.)
            }
            "getcurrententity" => Some(Reply::Value(thread.current.map_or(Value::Null, Value::Entity))),
            "randomint" => {
                let r = self.random();
                value((r * float(a)).floor())
            }
            "randomfloat" => {
                let r = self.random();
                value(r * float(a))
            }
            "getleveltime" => value(self.time),
            // `newline` writes an empty line to the original's console (`0x102371f4`).
            "print" | "printint" | "printfloat" | "printvector" | "newline" => {
                // ARENAVM_TRACE_PRINT: show what scripts print, as the original's console would.
                if std::env::var_os("ARENAVM_TRACE_PRINT").is_some() {
                    let text = match a {
                        Some(Value::Str(s)) => s.trim_end().to_owned(),
                        Some(other) => format!("{other:?}"),
                        None => String::new(),
                    };
                    println!("script print {:.2} {text}", self.time);
                }
                value(0.)
            }
            "sindegrees" => value(float(a).to_radians().sin()),
            "cosdegrees" => value(float(a).to_radians().cos()),
            // `y x`: the angle of a vector pointing to (x, y).
            "arctandegrees" => value(float(a).atan2(float(args.get(1))).to_degrees()),
            // Both take whole numbers and give one (gamex86.dll `0x104c4f80`, `0x104c4fe0`).
            "mod" => value(float(a).trunc() % float(args.get(1)).trunc().max(1.)),
            "div" => value((float(a).trunc() / float(args.get(1)).trunc().max(1.)).trunc()),
            "vectorgetx" => value(vector(a).x),
            "vectorgety" => value(vector(a).y),
            "vectorgetz" => value(vector(a).z),
            "vectorlength" => value(vector(a).length()),
            "vectorsetx" | "vectorsety" | "vectorsetz" => {
                let mut v = vector(a);
                let f = float(args.get(1));
                match name {
                    "vectorsetx" => v.x = f,
                    "vectorsety" => v.y = f,
                    _ => v.z = f,
                }
                Some(Reply::Value(Value::Vector(v)))
            }
            _ => None,
        }
    }
}

fn take(stack: &mut Vec<Value>, count: usize) -> Vec<Value> {
    let at = stack.len().saturating_sub(count);
    stack.split_off(at)
}

#[cfg(test)]
mod tests {
    use super::super::lang::compile;
    use super::*;
    #[derive(Default)]
    struct Recorder {
        log: Vec<String>,
        moving: bool,
        threads: Vec<(String, Option<usize>)>,
    }
    impl Host for Recorder {
        fn named(&mut self, name: &str) -> Value {
            if name == "nobody" {
                Value::Null
            } else {
                Value::Entity(name.len())
            }
        }
        fn command(&mut self, _current: Option<usize>, target: Option<usize>, name: &str, args: &[Value]) -> Reply {
            self.log.push(format!("{target:?} {name} {}", args.iter().map(|a| text(Some(a))).collect::<Vec<_>>().join(",")));
            if name == "waitfor" {
                return Reply::Wait(Wake::Entity(1));
            }
            Reply::Value(Value::Float(0.))
        }
        fn waiting(&self, wake: &Wake) -> bool {
            matches!(wake, Wake::Entity(_)) && self.moving
        }
        fn take_threads(&mut self) -> Vec<(String, Option<usize>)> {
            std::mem::take(&mut self.threads)
        }
    }
    fn program(source: &'static str) -> Program {
        let mut read = |_: &str| Some(source.to_owned());
        compile("t", &mut read).unwrap()
    }
    #[test]
    fn newline_is_for_the_console_alone() {
        assert_eq!(run("void main() { newline(); quiet(); }", 1), ["None quiet "]);
    }
    fn run(source: &'static str, steps: usize) -> Vec<String> {
        let mut vm = Vm::new(program(source));
        let mut host = Recorder::default();
        assert!(vm.start("main", None));
        for _ in 0..steps {
            vm.step(1., &mut host);
        }
        host.log
    }
    #[test]
    fn a_seed_repeats_its_numbers_and_another_gives_others() {
        let mut vm = Vm::new(program("void main() { }"));
        let mut draw = |seed: u32| {
            vm.seed(seed);
            (0..8).map(|_| vm.random()).collect::<Vec<_>>()
        };
        let first = draw(1);
        assert_eq!(first, draw(1));
        assert_ne!(first, draw(2));
        // The one seed that mixes to nothing still gives numbers that change.
        let none = draw(0x2545_F491);
        assert_ne!(none[0], none[1]);
    }

    #[test]
    fn arithmetic_precedence_strings_and_vectors() {
        let log = run(r#"void main() { float a = 2 + 3 * 4; string s = "v" + a; vector v = '1 2 3' * 2; note(a, s, v); }"#, 1);
        assert_eq!(log, ["None note 14,v14,2 4 6"]);
    }
    #[test]
    fn vector_components_read_with_an_underscore() {
        let log = run(r#"void main() { vector v = '1 2 3'; float x = v_x + v_z; note(x, v_y); }"#, 1);
        assert_eq!(log, ["None note 4,2"]);
    }
    /// `v_x = …` changes the vector itself, so it holds when `v` is passed on or returned.
    #[test]
    fn vector_components_are_written_with_an_underscore() {
        let log = run(
            r#"vector g; vector turned(vector v) { vector r; r = v; r_y += 90; return r; } void main() { vector v; float k; k = v_x = 5; v_z = v_x + 1; g_y = 7; note(k, v, v_x, turned(v), g); }"#,
            1,
        );
        assert_eq!(log, ["None note 5,5 0 6,5,5 90 6,0 7 0"]);
    }
    #[test]
    fn a_name_declared_twice_is_one_variable() {
        // _tricorderRoute_recursiveCheckPath declares its own parameter again.
        let log = run(r#"void go(float dir) { float a, dir; note(dir); if (1) { float dir; dir = 5; } note(dir); } void main() { go(3); note(mod(43.7, 60), div(130, 60)); }"#, 1);
        assert_eq!(log, ["None note 3", "None note 5", "None note 43,2"]);
    }
    #[test]
    fn functions_declared_later_with_prototypes_and_returns() {
        let log = run(r#"float twice(float x); void main() { note(twice(4)); } float twice(float x) { return x * 2; }"#, 1);
        assert_eq!(log, ["None note 8"]);
    }
    #[test]
    fn loops_break_continue_and_increment() {
        let log = run(
            r#"void main() { float i; float sum = 0; for (i = 0; i < 10; i++) { if (i == 2) continue; if (i == 5) break; sum += i; } note(sum, i); float j = 0; while (j < 3) { j += 1; } note(j); note(i++, i, --i); }"#,
            1,
        );
        assert_eq!(log, ["None note 8,5", "None note 3", "None note 5,6,5"]);
    }
    #[test]
    fn do_while_runs_its_body_first_and_honours_break_and_continue() {
        let log = run(
            r#"void main() { float i = 0; do { i++; } while (i < 3); note(i); float j = 10; do { j++; } while (j < 3); note(j); float k = 0; do { k++; if (k == 2) continue; if (k == 4) break; note(k); } while (k < 9); note(k); }"#,
            1,
        );
        assert_eq!(log, ["None note 3", "None note 11", "None note 1", "None note 3", "None note 4"]);
    }
    #[test]
    fn a_statement_that_cant_be_read_is_left_out_and_the_rest_runs() {
        // m7l1b: `$klingon.ai_off);` in each team-sighting thread.
        let source = r#"void main() { note("a"); note("b")); for (;;) { break; ) } note("c"); }"#;
        let p = program(source);
        assert!(p.errors.is_empty(), "{:?}", p.errors);
        assert_eq!(p.skipped.len(), 2, "{:?}", p.skipped);
        assert_eq!(run(source, 1), ["None note a", "None note b", "None note c"]);
    }
    #[test]
    fn wait_suspends_until_its_time_and_threads_run_alongside() {
        let log = run(r#"void other() { note("b"); wait(2); note("d"); } void main() { thread other(); note("a"); wait(1); note("c"); }"#, 3);
        // Step 1 reaches time 1, so main's wait(1) is due at step 2 and other's wait(2) at step 3.
        assert_eq!(log, ["None note a", "None note b", "None note c", "None note d"]);
    }
    #[test]
    fn waiting_on_an_entity_holds_the_thread_until_the_world_says_so() {
        let mut vm = Vm::new(program(r#"void main() { waitfor($door); note("done"); }"#));
        let mut host = Recorder { moving: true, ..Default::default() };
        vm.start("main", None);
        vm.step(1., &mut host);
        vm.step(1., &mut host);
        assert_eq!(host.log.len(), 1);
        host.moving = false;
        vm.step(1., &mut host);
        assert_eq!(host.log.last().unwrap(), "None note done");
    }
    #[test]
    fn entity_commands_carry_their_target_and_a_missing_one_is_skipped() {
        let log = run(r#"void main() { $abc.hide(); $nobody.hide(); entity e; e = $abcd; e.show(1); }"#, 1);
        assert_eq!(log, ["Some(3) hide ", "Some(4) show 1"]);
    }
    #[test]
    fn short_circuit_skips_the_right_hand_side() {
        let log = run(r#"float f() { note("called"); return 1; } void main() { if (0 && f()) note("no"); if (1 || f()) note("yes"); }"#, 1);
        assert_eq!(log, ["None note yes"]);
    }
    #[test]
    fn global_initial_values_and_includes_are_honoured() {
        let mut read = |path: &str| {
            Some(match path {
                "t" => "#include \"b\"\nfloat g = 5;\nvoid main() { note(g + h); }".to_owned(),
                _ => "float h = 2;\n#include \"t\"\n".to_owned(),
            })
        };
        let mut vm = Vm::new(compile("t", &mut read).unwrap());
        let mut host = Recorder::default();
        let init = vm.program.init.unwrap();
        vm.begin(init, Vec::new(), None);
        vm.start("main", None);
        vm.step(0., &mut host);
        assert_eq!(host.log, ["None note 7"]);
    }
    #[test]
    fn a_spinning_loop_is_cut_short_and_counted() {
        let mut vm = Vm::new(program("void main() { while (1) { } }"));
        let mut host = Recorder::default();
        vm.start("main", None);
        vm.step(0.1, &mut host);
        assert_eq!(vm.runaway, 1);
        assert_eq!(vm.threads.len(), 1);
    }
    #[test]
    fn a_thread_is_killed_by_the_name_it_took_or_its_number() {
        let source = r#"void loopy( string n ) { threadname( n + "_thread" ); wait(100); note("never"); }
            void main() { float id; thread loopy( "a" ); id = thread loopy( "b" ); wait(1); killthread( "a" + "_thread" ); note("one"); wait(1); terminate( id ); wait(1); terminate(); note("never"); }"#;
        let mut vm = Vm::new(program(source));
        let mut host = Recorder::default();
        vm.start("main", None);
        for left in [3, 2, 1, 0] {
            vm.step(1.01, &mut host);
            assert_eq!(vm.threads.len(), left);
        }
        assert_eq!(host.log, ["None note one"]);
    }
    #[test]
    fn kill_thread_by_function_name() {
        let mut vm = Vm::new(program(r#"void loopy() { wait(100); note("never"); } void main() { thread loopy(); wait(1); killthread("loopy"); }"#));
        let mut host = Recorder::default();
        vm.start("main", None);
        for _ in 0..3 {
            vm.step(1., &mut host);
        }
        assert!(vm.threads.is_empty());
    }
}
