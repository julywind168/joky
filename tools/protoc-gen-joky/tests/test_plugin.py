"""Run in the generator's Python environment with protoc, joky and Godot on PATH."""

from pathlib import Path
import os
import shutil
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
PLUGIN = HERE.parent / "protoc-gen-joky"
VALUES = r"""
u32: 4294967295 u64: 18446744073709551615 i32: -123 i64: -456
z32: -2147483648 z64: -9223372036854775808
f32: 4000000000 f64: 18446744073709551615 s32: -17 s64: -64
single_value: -0.0 double_value: -17.25 blob: "\000\377" text: "桃溪村" flag: true choice: ONE
"""


class ProtocPluginTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        shutil.copy(HERE / "scalars.proto", self.root)

    def run_tool(self, *args, **kwargs):
        result = subprocess.run(
            args, cwd=self.root, capture_output=True, timeout=90, **kwargs
        )
        if result.returncode and args[0] != "protoc":
            self.fail((result.stdout + result.stderr).decode(errors="replace"))
        result.check_returncode()
        return result

    def generate(self, target, name="scalars.proto"):
        return self.run_tool(
            "protoc",
            "-I.",
            f"--plugin=protoc-gen-joky={PLUGIN}",
            f"--joky_out={target}.",
            name,
        )

    def test_unsupported_schema(self):
        for field in [
            "repeated uint32 a = 1;",
            "optional uint32 a = 1;",
            "map<string, bytes> a = 1;",
        ]:
            with self.subTest(field=field):
                (self.root / "bad.proto").write_text(
                    'syntax="proto3"; message Bad {' + field + "}"
                )
                with self.assertRaises(subprocess.CalledProcessError) as failure:
                    self.generate("", "bad.proto")
                self.assertIn(b"Bad", failure.exception.stderr)
                self.assertFalse((self.root / "bad.jk").exists())

    def test_codecs(self):
        self.generate("")
        self.generate("godot:")
        encoded = self.run_tool(
            "protoc", "--encode=Scalars", "scalars.proto", input=VALUES.encode()
        ).stdout.hex()
        # Last scalar wins; skip unknown varints, fixed values, strings and matched groups.
        extra = "a00104a9010102030405060708b20103aabbccbb010801bc01c50101020304"
        valid = [
            ("", ""),
            (encoded, encoded),
            ("0801" + encoded + extra, encoded),
            ("0d00000000", ""),
            ("288080808010", ""),
            ("7204efbbbf78", "7204efbbbf78"),
        ]
        bad = [
            "00",
            "0e",
            "0f",
            "08",
            "0880808080808080808002",
            "a501ff",
            "7202c2",
            "7201ff",
            "bb01c401",
            "bc01",
            "bb01",
            "8080808010",
            "b201ffffffffffffffffff01",
        ]
        jk_calls = [f'    good("{source}", "{want}")' for source, want in valid]
        jk_calls += [f'    bad("{wire}")' for wire in bad]
        (self.root / "main.jk").write_text(
            """import scalars
import joky/hex
fn good(source: &String, expected: String) {
    let data = hex.decode(source)!
    let msg = scalars.Scalars.decode(&data[..])!
    let encoded = msg.encode()
    assert_eq(hex.encode(&encoded[..]), expected)
}
fn bad(source: &String) {
    let data = hex.decode(source)!
    assert(scalars.Scalars.decode(&data[..]).is_none(), source)
}
fn main() {
"""
            + "\n".join(jk_calls)
            + "\n}\n"
        )
        self.run_tool(os.environ.get("JOKY", "joky"), "run", "-q", "main.jk")
        (self.root / "project.godot").write_text("config_version=5\n")
        gd_calls = [
            f'\tif not good("{source}", "{want}"): return false'
            for source, want in valid
        ]
        gd_calls += [
            f'\tif Schema.Scalars.decode("{wire}".hex_decode()) != null: return false'
            for wire in bad
        ]
        (self.root / "verify.gd").write_text(
            """extends SceneTree
const Schema = preload("scalars.gd")
func good(source: String, expected: String) -> bool:
	var msg := Schema.Scalars.decode(source.hex_decode())
	return msg != null and msg.encode().hex_encode() == expected
func verify() -> bool:
"""
            + "\n".join(gd_calls)
            + "\n\treturn true\nfunc _initialize():\n\tquit(0 if verify() else 1)\n"
        )
        self.run_tool(
            os.environ.get("GODOT_BIN", "godot"),
            "--headless",
            "--path",
            ".",
            "--script",
            "verify.gd",
        )


if __name__ == "__main__":
    unittest.main()
