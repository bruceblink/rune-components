import os
import pathlib
import subprocess
import sys
import tempfile
import unittest


class VisualEncodingTest(unittest.TestCase):
    def test_utf8_tree_and_report_under_cp1252_pipe(self):
        """Reproduce Windows non-UTF8 stdout without requiring Pillow or a GUI."""
        text = "等待验证 / 等待驗證 / 検証待ち"
        with tempfile.TemporaryDirectory() as temp:
            path = pathlib.Path(temp) / "tree.json"
            path.write_text('{"text":"' + text + '"}', encoding="utf-8")
            script = (
                "import pathlib,sys;"
                "from check_localized_visual import configure_report_stream,load_tree;"
                "configure_report_stream();"
                "print(load_tree(pathlib.Path(sys.argv[1]))['text'])"
            )
            result = subprocess.run(
                [sys.executable, "-X", "utf8=0", "-c", script, str(path)],
                cwd=pathlib.Path(__file__).resolve().parent,
                env={**os.environ, "PYTHONIOENCODING": "cp1252", "PYTHONUTF8": "0", "LC_ALL": "C", "PYTHONCOERCECLOCALE": "0"},
                stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True,
            )
            self.assertEqual(result.stdout.decode("utf-8").strip(), text)


if __name__ == "__main__":
    unittest.main()
