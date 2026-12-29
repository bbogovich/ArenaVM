"""A-GEN-009 K1, K3: the gate finds its data folders, and runs Alice's own checks in two stages (#20);
no original data required.

Each test runs a copy of `scripts/check.sh` in a small project of its own. The project's `arenavm`
enters `ARENAVM_HOME` before it looks for `--data`, as the engine does.
"""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parent.parent
ENGINE = """
fn main() {
    std::env::set_current_dir(std::env::var_os("ARENAVM_HOME").unwrap()).unwrap();
    let args: Vec<String> = std::env::args().collect();
    let data = &args[args.iter().position(|a| a == "--data").unwrap() + 1];
    let data = std::path::Path::new(data);
    assert!(data.join("here").is_file(), "no data in {}", data.display());
    assert_eq!(std::env::var("ARENAVM_BACKGROUND").as_deref(), Ok("1"));
    // Alice's checks: a file named after a flag makes it fail, and a reader needs its writer's home.
    let flag = args.last().unwrap();
    if data.join(flag).is_file() {
        println!("broke on {flag}");
        std::process::exit(1);
    }
    if flag == "--arena-walk-check" {
        let good = std::fs::read_to_string(data.join("good")).unwrap_or("104".into());
        println!("{good} of 104 maps: player stands and walks");
        return;
    }
    if flag == "--arena-level-script-check" {
        let read = std::fs::read_to_string(data.join("read")).unwrap_or("1918".into());
        println!("{read} of 1918 level scripts read whole, 63827 commands; 122 of 125 kinds of characters whole, 2390 placed in 104 maps");
        return;
    }
    if flag == "--registry-check" {
        print!("{}", std::fs::read_to_string(data.join("hashes")).unwrap_or_default());
    }
    if flag.contains("write") {
        std::fs::write("saved", "").unwrap();
    } else if flag.contains("read") {
        assert!(std::path::Path::new("saved").is_file(), "{flag} without its writer");
    }
    println!("PASS reached its exit {}", data.display());
}
"""
PASSING_TEST = "import unittest\nclass T(unittest.TestCase):\n    def test(self): pass\n"
DEFAULTS = {
    "ARENAVM_EF2": "games/Elite Force 2",
    "ARENAVM_ALICE": "games/Alice1/bin/base",
    "ARENAVM_EF1": "games/EliteForce/gog/BaseEF",
}


class DataFolders(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.temp.cleanup)
        cls.top = Path(cls.temp.name).resolve()
        cls.repo = cls.top / "engine"
        for name, text in {
            "Cargo.toml": '[package]\nname = "arenavm"\nversion = "0.0.0"\nedition = "2021"\n',
            "src/main.rs": ENGINE,
            "tools/check_boundaries.py": "",
            "tools/test_check_boundaries.py": PASSING_TEST,
            "tools/check_names.py": "",
            "tools/test_check_names.py": PASSING_TEST,
            "tools/test_check.py": PASSING_TEST,
            "tools/test_build_bundle.py": PASSING_TEST,
            "tools/ef_level_order.py": "",
            "tools/test_ef_level_order.py": PASSING_TEST,
            "tools/alice_checks.py": (ROOT / "tools/alice_checks.py").read_text(),
        }.items():
            path = cls.repo / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        (cls.repo / "scripts").mkdir()
        shutil.copy(ROOT / "scripts/check.sh", cls.repo / "scripts/check.sh")

    def setUp(self):
        shutil.rmtree(self.top / "games", ignore_errors=True)

    def data(self, folder):
        path = self.top / folder
        path.mkdir(parents=True)
        (path / "here").touch()

    def gate(self, cwd=None, script="scripts/check.sh", *stage, **folders):
        env = {k: v for k, v in os.environ.items()
               if not k.startswith("ARENAVM_") and k != "CARGO_TARGET_DIR"}
        env.update(folders)
        done = subprocess.run(["sh", script, *stage], cwd=cwd or self.repo, env=env, text=True,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return done.returncode, done.stdout

    def test_defaults_are_found(self):
        for folder in DEFAULTS.values():
            self.data(folder)
        code, out = self.gate()
        self.assertEqual(code, 0, out)
        for name, folder in (("ef2-maps", "ARENAVM_EF2"), ("credits", "ARENAVM_EF2"),
                             ("alice", "ARENAVM_ALICE"), ("ef1-maps", "ARENAVM_EF1")):
            self.assertIn(f"ok {name}: PASS reached its exit {self.top / DEFAULTS[folder]}\n", out)
        self.assertNotIn("skipped", out)

    def test_fewer_elite_force_maps_with_footing_fail(self):
        self.data(DEFAULTS["ARENAVM_EF1"])
        code, out = self.gate()
        self.assertEqual(code, 0, out)
        self.assertIn("ok ef1-walk: 104 of 104 maps", out)
        (self.top / DEFAULTS["ARENAVM_EF1"] / "good").write_text("103")
        code, out = self.gate()
        self.assertNotEqual(code, 0, out)
        self.assertIn("FAILED ef1-walk", out)

    def test_an_elite_force_script_not_read_whole_fails(self):
        self.data(DEFAULTS["ARENAVM_EF1"])
        code, out = self.gate()
        self.assertEqual(code, 0, out)
        self.assertIn("ok ef1-scripts: 1918 of 1918 level scripts", out)
        (self.top / DEFAULTS["ARENAVM_EF1"] / "read").write_text("1917")
        code, out = self.gate()
        self.assertNotEqual(code, 0, out)
        self.assertIn("FAILED ef1-scripts", out)

    def test_absent_defaults_are_skipped(self):
        code, out = self.gate()
        self.assertEqual(code, 0, out)
        for variable in DEFAULTS:
            self.assertRegex(out, rf"not found \({variable}\).*skipped")
        self.assertIn("checks: passed", out)

    def test_named_folder_is_relative_to_the_caller(self):
        self.data("games/my own copy")
        code, out = self.gate(self.top / "games", "../engine/scripts/check.sh", ARENAVM_ALICE="my own copy")
        self.assertEqual(code, 0, out)
        self.assertIn(f"ok alice: PASS reached its exit {self.top / 'games/my own copy'}\n", out)

    def test_missing_named_folders_fail_by_name(self):
        for folder in DEFAULTS.values():
            self.data(folder)
        code, out = self.gate(ARENAVM_EF2="nowhere", ARENAVM_EF1="/no/such folder")
        self.assertNotEqual(code, 0, out)
        self.assertIn("ARENAVM_EF2 names a folder that is not there: nowhere\n", out)
        self.assertIn("ARENAVM_EF1 names a folder that is not there: /no/such folder\n", out)
        self.assertNotIn("ok ", out)

    def alice_logs(self):
        return {p.stem: p.read_text() for p in (self.repo / "target/check/alice").glob("*.log")}

    def stage(self, *stage, **folders):
        shutil.rmtree(self.repo / "target/check", ignore_errors=True)
        return self.gate(None, "scripts/check.sh", *stage, **folders)

    def test_everyday_run_holds_the_quick_alice_checks(self):
        self.data(DEFAULTS["ARENAVM_ALICE"])
        code, out = self.stage()
        self.assertEqual(code, 0, out)
        self.assertRegex(out, r"ok alice-checks: \d+ of \d+ Alice checks passed.*sh scripts/check.sh alice")
        logs = self.alice_logs()
        self.assertIn("registry-check", logs)
        self.assertIn("campaign-graph-check", logs)
        self.assertNotIn("potears1-render-check", logs)

    def test_alice_stage_runs_all_of_alices_checks_and_nothing_else(self):
        for folder in DEFAULTS.values():
            self.data(folder)
        code, out = self.stage("alice")
        self.assertEqual(code, 0, out)
        self.assertIn("checks: passed", out)
        self.assertNotIn("ef2-maps", out)
        logs = self.alice_logs()
        self.assertIn("registry-check", logs)
        self.assertEqual(
            [line for line in logs["potears1-render-check"].splitlines() if line.startswith("== ")],
            ["== --potears1-render-check", "== --potears1-save-write", "== --potears1-save-read"])

    def test_a_failing_alice_check_fails_each_stage_by_name(self):
        self.data(DEFAULTS["ARENAVM_ALICE"])
        (self.top / DEFAULTS["ARENAVM_ALICE"] / "--registry-check").touch()
        for stage in ((), ("alice",)):
            code, out = self.stage(*stage)
            self.assertNotEqual(code, 0, out)
            self.assertIn("FAILED alice registry-check: --registry-check exited 1", out)
            self.assertIn("broke on --registry-check", out)
            self.assertNotIn("checks: passed", out)

    def test_alice_stage_needs_alice_and_a_stage_must_be_known(self):
        code, out = self.stage("alice")
        self.assertNotEqual(code, 0, out)
        self.assertIn("ARENAVM_ALICE", out)
        code, out = self.stage("alcie")
        self.assertNotEqual(code, 0, out)
        self.assertNotIn("checks: passed", out)

    def test_hashes_are_compared_with_a_baseline(self):
        self.data(DEFAULTS["ARENAVM_ALICE"])
        data = self.top / DEFAULTS["ARENAVM_ALICE"]
        code, out = self.stage()
        self.assertEqual(code, 0, out)

        def hashes(mode, text):
            (data / "hashes").write_text(text)
            done = subprocess.run(
                [sys.executable, "-B", str(ROOT / "tools/alice_hashes.py"), mode,
                 str(self.repo / "target/release/arenavm"), str(data), str(self.top / "baseline")],
                text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            return done.returncode, done.stdout

        before = "HASH a$first sha256=1\nHASH b$first sha256=2\n"
        self.assertEqual(hashes("record", before)[0], 0)
        self.assertEqual(hashes("compare", before)[0], 0)
        for after, visit in ((before.replace("=2", "=3"), "b$first"), ("HASH a$first sha256=1\n", "b$first"),
                             (before + "HASH c$first sha256=4\n", "c$first")):
            code, out = hashes("compare", after)
            self.assertNotEqual(code, 0, out)
            self.assertIn(visit, out)
        self.assertNotEqual(hashes("record", "")[0], 0)


if __name__ == "__main__":
    unittest.main()
