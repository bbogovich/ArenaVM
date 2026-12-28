"""A-GEN-009 K1, K3: the gate finds its data folders; no original data required.

Each test runs a copy of `scripts/check.sh` in a small project of its own. The project's `arenavm`
enters `ARENAVM_HOME` before it looks for `--data`, as the engine does.
"""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parent.parent
ENGINE = """
fn main() {
    std::env::set_current_dir(std::env::var_os("ARENAVM_HOME").unwrap()).unwrap();
    let args: Vec<String> = std::env::args().collect();
    let data = &args[args.iter().position(|a| a == "--data").unwrap() + 1];
    assert!(std::path::Path::new(data).join("here").is_file(), "no data in {data}");
    println!("PASS reached its exit {data}");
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
            "tools/test_check.py": PASSING_TEST,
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

    def gate(self, cwd=None, script="scripts/check.sh", **folders):
        env = {k: v for k, v in os.environ.items()
               if not k.startswith("ARENAVM_") and k != "CARGO_TARGET_DIR"}
        env.update(folders)
        done = subprocess.run(["sh", script], cwd=cwd or self.repo, env=env, text=True,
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


if __name__ == "__main__":
    unittest.main()
