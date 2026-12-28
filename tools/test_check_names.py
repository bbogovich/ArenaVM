"""R-GEN-001 C1, C2: shared text that only one game's data has fails the check; no original data required."""
from contextlib import redirect_stdout
import io
from pathlib import Path
import struct
import tempfile
import unittest
import zipfile

from check_names import ALLOWED, OPEN, SUPPORTED, Index, main, shared_text


def bsp(*targetnames):
    """A map file: a header, one lump's offset and length, and the entity lump."""
    entities = '{\n"classname" "worldspawn"\n}\n' + "".join(
        f'{{\n"classname" "info_null"\n"targetname" "{name}"\n}}\n' for name in targetnames)
    return b"TEST" + struct.pack("<IIII", 12, 0, 24, len(entities)) + b"\0" * 4 + entities.encode()


TIK = """TIKI
animations
{
    idle        base.tan
    wing_flap   flap.tan
}
"""


class Project(unittest.TestCase):
    """A small project with three games' data: one has the names, the others only common ones."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.top = Path(temp.name)
        self.root = self.top / "engine"
        common = {"models/common.tik": "TIKI\n", "textures/common/black.tga": ""}
        self.data = {
            "alice": self.pk3("alice", {**common,
                                        "maps/castle1.bsp": bsp("red_door"),
                                        "models/lantern.tik": TIK,
                                        "models/fx_emitter_smoke.tik": "TIKI\n",
                                        "models/weapons/mallet/w_mallet.tik": "TIKI\n",
                                        "sound/voice/computer/report.wav": ""}),
            "ef2": self.pk3("ef2", {**common, "global/viewmodes.txt": "", "ui/bosshud.urc": ""}),
            "ef1": self.pk3("ef1", common),
        }
        self.write("src/games/alice/mod.rs", 'const MAP: &str = "castle1";')

    def pk3(self, game, files):
        folder = self.top / game
        folder.mkdir()
        with zipfile.ZipFile(folder / "pak0.pk3", "w") as archive:
            for name, content in files.items():
                archive.writestr(name, content)
        return folder

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def run_check(self, allowed=None, opened=None, missing=()):
        arguments = [str(self.root)]
        for game, folder in self.data.items():
            arguments += ["--data", f"{game}={'' if game in missing else folder}"]
        out = io.StringIO()
        with redirect_stdout(out):
            code = main(arguments, allowed or {}, opened or {})
        return code, out.getvalue()


class Finding(Project):
    def test_a_planted_name_fails(self):
        for text in ('"castle1"', '"maps/castle1.bsp"', '"lantern"', '"models/lantern.tik"',
                     '"mallet"', '"Mallet"', '"red_door"', '"fx_emitter_"', '"wing_flap"',
                     'b"castle1"', 'r#"castle1"#', '"missing {x}: models/weapons/mallet/"'):
            self.write("src/shared.rs", f"fn f() {{ let _ = {text}; }}\n")
            code, out = self.run_check()
            self.assertEqual(code, 1, f"{text}: {out}")
            self.assertIn("src/shared.rs:1", out, text)
            self.assertIn("alice", out, text)

    def test_names_that_more_than_one_game_has_and_names_of_no_game_pass(self):
        self.write("src/shared.rs", 'const A: [&str; 4] = ["models/common.tik", "textures/common/black", '
                                    '"ordinary", "models/"];\n')
        self.assertEqual(self.run_check()[0], 0)

    def test_a_plain_word_counts_only_for_a_thing_a_game_defines(self):
        # A voice clip is named "report"; a message holds a map's name.
        self.write("src/shared.rs", 'const A: [&str; 2] = ["report", "the lantern went out"];\n')
        code, out = self.run_check()
        self.assertEqual(code, 0, out)

    def test_tests_game_packages_and_comments_are_not_shared_text(self):
        self.write("src/shared.rs", """// "castle1"
#[cfg(test)]
use crate::x::{a, b};
struct S {
    #[cfg(test)]
    name: [&'static str; { "castle1".len() }],
    other: u8,
}
#[cfg(test)]
mod tests {
    fn f() { let _ = "castle1"; if true { "}" } else { "castle1" }; }
}
#[cfg(test)]
#[allow(dead_code)]
pub fn fixture<A, B>() -> &'static str { "castle1" }
#[cfg(test)]
mod slow_checks;
""")
        self.write("src/shared/slow_checks.rs", 'const M: &str = "castle1";\n')
        self.write("tests/whole.rs", 'const M: &str = "castle1";\n')
        code, out = self.run_check()
        self.assertEqual(code, 0, out)

    def test_a_comparison_in_a_test_body_does_not_end_it_early_or_late(self):
        self.write("src/shared.rs", '#[cfg(test)]\nmod tests {\n    fn f(a: u8) -> bool { a < 1 || a << 2 > 0 }\n'
                                    '    const M: &str = "castle1";\n}\nconst N: &str = "red_door";\n')
        self.assertEqual(list(shared_text(self.root)), [("src/shared.rs", 6, "red_door")])

    def test_code_after_a_test_item_is_still_read(self):
        self.write("src/shared.rs", '#[cfg(test)]\nmod tests { }\nconst M: &str = "castle1";\n')
        self.assertEqual(list(shared_text(self.root)), [("src/shared.rs", 3, "castle1")])


class Allowances(Project):
    def test_an_allowance_covers_its_file_only(self):
        self.write("src/shared.rs", 'const M: &str = "lantern";\n')
        allowed = {"src/shared.rs": {"lantern": "a word of the engine's own"}}
        self.assertEqual(self.run_check(allowed)[0], 0)
        self.write("src/other.rs", 'const M: &str = "lantern";\n')
        code, out = self.run_check(allowed)
        self.assertEqual(code, 1)
        self.assertIn("src/other.rs:1", out)
        self.assertNotIn("src/shared.rs:", out)

    def test_an_allowance_or_open_find_that_no_longer_occurs_fails_with_or_without_data(self):
        self.write("src/shared.rs", "const N: u8 = 0;\n")
        for missing in ((), ("alice", "ef2", "ef1")):
            for allowed, opened in (({"src/shared.rs": {"lantern": "gone from here"}}, {}),
                                    ({}, {"src/gone.rs": ["viewmodes"]})):
                code, out = self.run_check(allowed, opened, missing)
                self.assertEqual(code, 1, out)
                self.assertIn("no longer", out)

    def test_open_finds_are_listed_and_do_not_fail(self):
        self.write("src/shared.rs", 'const M: &str = "global/viewmodes.txt";\n')
        code, out = self.run_check(opened={"src/shared.rs": ["global/viewmodes.txt"]})
        self.assertEqual(code, 0, out)
        self.assertIn("open", out)
        self.assertIn("src/shared.rs:1 global/viewmodes.txt (ef2)", out)

    def test_every_allowance_of_this_project_has_a_reason(self):
        for path, here in ALLOWED.items():
            for text, reason in here.items():
                self.assertEqual(text, text.lower(), path)
                self.assertGreater(len(reason.split()), 2, f"{path}: {text}")
        self.assertEqual(set(SUPPORTED), {"alice", "ef2", "ef1"})
        self.assertTrue(OPEN)


class MissingData(Project):
    def test_a_missing_game_skips_the_comparison_and_says_so(self):
        self.write("src/shared.rs", 'const M: &str = "castle1";\n')
        code, out = self.run_check(missing=("ef1",))
        self.assertEqual(code, 0, out)
        self.assertIn("skipped", out.splitlines()[-1])
        self.assertIn("ef1", out.splitlines()[-1])

    def test_a_named_folder_without_game_data_is_an_error(self):
        self.data["ef1"] = self.top / "nowhere"
        self.write("src/shared.rs", "const N: u8 = 0;\n")
        self.assertEqual(self.run_check()[0], 1)


class Reading(Project):
    def test_the_index_reads_names_inside_the_games_files(self):
        index = Index.read(self.data["alice"])
        self.assertIn("red_door", index.names)
        self.assertIn("info_null", index.names)
        self.assertIn("wing_flap", index.names)
        self.assertIn("lantern", index.things)
        self.assertNotIn("wing_flap", index.things)
        self.assertIn("models/weapons/", index.dirs)
        self.assertNotIn("report", index.things)


if __name__ == "__main__":
    unittest.main()
