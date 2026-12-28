"""R-EF-001 TC-1 and A-GEN-009: the bundle tool finds each game's archives, and makes an app of them;
no original data required. The engine in the app is a stand-in: nothing is compiled."""
from pathlib import Path
import plistlib
import subprocess
import sys
import tempfile
import unittest

import build_bundle

ROOT = Path(__file__).resolve().parent.parent


class Bundle(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.top = Path(temp.name).resolve()

    def pack(self, path):
        path = self.top / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(path.name)

    def tool(self, *arguments):
        return subprocess.run([sys.executable, "-B", str(ROOT / "tools/build_bundle.py"), *map(str, arguments)],
                              text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def test_game_folders_are_found_by_name(self):
        self.pack("ef/gog/BaseEF/pak0.pk3")
        self.pack("ef/gog/Extras/pak9.pk3")
        self.pack("ef2/Disk 1/base/pak0.pk3")
        self.pack("ef2/Disk 2/base/pak1.pk3")
        found = lambda folder: [str(p.relative_to(self.top)) for p in build_bundle.base_folders(self.top / folder)]
        self.assertEqual(found("ef"), ["ef/gog/BaseEF"])
        self.assertEqual(found("ef/gog/BaseEF"), ["ef/gog/BaseEF"])
        self.assertEqual(found("ef2"), ["ef2/Disk 1/base", "ef2/Disk 2/base"])

    @unittest.skipUnless(sys.platform == "darwin", "apps are made on a Mac")
    def test_an_app_for_elite_force(self):
        self.pack("gog/BaseEF/pak0.pk3")
        self.pack("gog/BaseEF/pak3.pk3")
        engine, out = self.top / "engine", self.top / "out"
        engine.write_bytes(Path("/bin/echo").read_bytes())
        engine.chmod(0o755)
        done = self.tool("--game", "ef", "--data", self.top / "gog", "--engine", engine, "--out", out)
        self.assertEqual(done.returncode, 0, done.stdout)
        [app] = out.iterdir()
        self.assertEqual(app.name, f"ArenaVM-ef-{build_bundle.version()}.app")
        info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
        self.assertEqual(info["CFBundleIdentifier"], "io.github.bbogovich.arenavm.ef")
        self.assertEqual(info["CFBundleName"], "ArenaVM ef")
        resources = app / "Contents/Resources"
        self.assertEqual((resources / "game-id.txt").read_text(), "ef\n")
        self.assertTrue((resources / "LOCAL-USE-ONLY.txt").is_file())
        self.assertEqual(sorted(p.name for p in (resources / "game-data/base").iterdir()), ["pak0.pk3", "pak3.pk3"])
        self.assertFalse((app / "Contents/Helpers").exists())

    @unittest.skipUnless(sys.platform == "darwin", "apps are made on a Mac")
    def test_an_app_without_a_game_carries_the_setup_window(self):
        """R-GEN-007 C5: what such an app opens is inside it. Stand-ins: nothing is compiled."""
        program, out = self.top / "program", self.top / "out"
        program.write_bytes(Path("/bin/echo").read_bytes())
        program.chmod(0o755)
        done = self.tool("--game", "ef2", "--no-data", "--engine", program, "--helper", program, "--out", out)
        self.assertEqual(done.returncode, 0, done.stdout)
        [app] = out.iterdir()
        helper = app / "Contents/Helpers/ArenaVM Setup.app/Contents"
        info = plistlib.loads((helper / "Info.plist").read_bytes())
        self.assertEqual(info["CFBundleIdentifier"], "io.github.bbogovich.arenavm.setup")
        self.assertTrue((helper / "MacOS" / info["CFBundleExecutable"]).is_file())
        self.assertFalse((app / "Contents/Resources/game-data").exists())

    def test_an_unknown_game_is_refused(self):
        self.assertNotEqual(self.tool("--game", "ef1", "--no-data").returncode, 0)


if __name__ == "__main__":
    unittest.main()
