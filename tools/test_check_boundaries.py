"""R-GEN-001 TC-1: a shared file that names a game fails the check; no original data required."""
from pathlib import Path
import tempfile
import unittest

from boundary_offenders import OFFENDERS
from check_boundaries import ROOT, check, findings, packages, scan

GAMES = ("alice", "ef2")


def count(source, path="src/shared.rs"):
    return len(findings(source, GAMES, path))


class Naming(unittest.TestCase):
    def test_paths_into_a_package(self):
        for source in (
            "use crate::games::alice::combat::Target;",
            "let s = crate::games::ef2::STEPS;",
            "use super::games::alice;",
            "games::alice::run_other();",
            "crate::games::\n    alice::reaction::play();",
        ):
            self.assertEqual(count(source), 1, source)

    def test_use_groups(self):
        self.assertEqual(count("use crate::games::{alice::{reaction, sounds}, ef2, self, Profile};"), 2)
        self.assertEqual(count("use crate::{\n    audio,\n    games::{\n        active,\n        alice as a,\n    },\n};"), 1)
        self.assertEqual(count("use crate::games::{self, active, GameId};"), 0)

    def test_renaming_or_importing_everything_from_games(self):
        for source in ("use crate::games as g;", "use crate::games::{self as g};",
                       "use crate::games::*;", "use crate::games::GameId as G;"):
            self.assertEqual(count(source), 1, source)

    def test_particular_game_identity(self):
        for source in (
            "if p.id == crate::games::GameId::Alice {}",
            "if GameId::EliteForce2 != p.id {}",
            "matches!(p.id, GameId::Quake3Family)",
            "match p.id { GameId::Alice => 1, _ => 2 }",
            "use crate::games::GameId::*;",
        ):
            self.assertEqual(count(source), 1, source)
        self.assertEqual(count("use crate::games::GameId::{Alice, EliteForce2};"), 2)
        self.assertEqual(count("fn f(id: GameId) -> bool { id == other }"), 0)

    def test_files_of_a_package_named_by_path(self):
        self.assertEqual(count('#[path = "games/alice/checks/water_check.rs"]\nmod water_check;'), 1)
        self.assertEqual(count('let t = include_str!("../games/ef2/table.json");'), 1)
        self.assertEqual(count('let data = "games/Alice1/bin";'), 0)

    def test_comments_and_text_are_not_names(self):
        source = (
            "// games::alice::run\n/* GameId::Alice /* nested games::ef2 */ games::alice */\n"
            "let a = \"games::alice GameId::Alice\";\nlet b = r#\"a \" games::ef2\"#;\n"
            "let c = '\"'; let d: &'static str = \"\\\" games::alice\";\n"
        )
        self.assertEqual(count(source), 0)
        self.assertEqual(count(source + "games::alice::x();"), 1)

    def test_what_is_shared_between_games_is_not_a_package(self):
        self.assertEqual(count("let p = crate::games::active(); let q = games::Profile;"), 0)


class EntryPoint(unittest.TestCase):
    def test_main_may_only_start_a_game(self):
        self.assertEqual(count("mod games;\nfn run() { games::alice::run() }", "src/main.rs"), 0)
        self.assertEqual(count("games::alice::data_setup::command()?;", "src/main.rs"), 1)
        self.assertEqual(count("use games::alice::run;", "src/main.rs"), 1)
        self.assertEqual(count("if id == GameId::Alice {}", "src/main.rs"), 1)

    def test_no_other_file_may_start_one(self):
        self.assertEqual(count("crate::games::alice::run()", "src/arena/mod.rs"), 1)
        self.assertEqual(count("crate::games::alice::run()", "src/arena/main.rs"), 1)


class Ratchet(unittest.TestCase):
    def fixture(self, temp):
        root = Path(temp)
        for name, text in {
            "src/games/mod.rs": "pub mod alice; pub mod later; fn f() { let _ = GameId::Alice; }",
            "src/games/alice/mod.rs": "use crate::games::later::X;",
            "src/games/later/mod.rs": "",
            "src/shared.rs": "use crate::games::later::X;\nuse crate::games::alice::Y;\n",
            "src/clean.rs": "fn f() {}",
            "build.rs": "fn main() {}",
        }.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return root

    def test_packages_are_the_folders_of_src_games(self):
        with tempfile.TemporaryDirectory() as temp:
            root = self.fixture(temp)
            self.assertEqual(packages(root), ("alice", "later"))
            self.assertEqual({k: len(v) for k, v in scan(root).items()}, {"src/shared.rs": 2})

    def test_a_fixture_file_that_names_one_is_reported(self):
        with tempfile.TemporaryDirectory() as temp:
            errors = check(scan(self.fixture(temp)), {})
            self.assertEqual(len(errors), 1)
            self.assertIn("src/shared.rs", errors[0])
            self.assertIn("line 1: games::later", errors[0])

    def test_above_and_below_the_list_both_fail(self):
        with tempfile.TemporaryDirectory() as temp:
            found = scan(self.fixture(temp))
        self.assertEqual(check(found, {"src/shared.rs": 2}), [])
        self.assertIn("above", check(found, {"src/shared.rs": 1})[0])
        self.assertIn("lower", check(found, {"src/shared.rs": 3})[0])
        self.assertIn("lower", check(found, {"src/shared.rs": 2, "src/gone.rs": 1})[0])

    def test_a_missing_games_folder_fails_rather_than_passing(self):
        with tempfile.TemporaryDirectory() as temp:
            with self.assertRaises(ValueError):
                scan(Path(temp))


class Repository(unittest.TestCase):
    def test_the_committed_list_is_what_the_source_holds(self):
        self.assertEqual(check(scan(ROOT), OFFENDERS), [])


if __name__ == "__main__":
    unittest.main()
