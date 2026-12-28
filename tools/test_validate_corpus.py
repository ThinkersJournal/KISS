# SPDX-License-Identifier: MIT OR Apache-2.0
import json, subprocess, sys, pathlib, tempfile, unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
BUNDLE = ROOT / "conformance" / "corpus" / "ops-arith.json"
sys.path.insert(0, str(ROOT / "tools"))
import corpus_ulp  # noqa: E402
import validate_corpus  # noqa: E402

class ValidateTest(unittest.TestCase):
    def test_frozen_bundle_validates(self):
        r = subprocess.run([sys.executable, str(ROOT / "tools" / "validate_corpus.py"), str(BUNDLE)],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)

    def test_a_corrupted_expected_is_rejected(self):
        data = json.loads(BUNDLE.read_text())
        # flip the (-0)+(-0) expected from -0 (80..) to +0 (00..)
        for v in data["vectors"]:
            if v["tcId"] == 2:
                v["expected"]["bits"] = "00 00 00 00"
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
            json.dump(data, f); tmp = f.name
        r = subprocess.run([sys.executable, str(ROOT / "tools" / "validate_corpus.py"), tmp],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 1, "validator must reject a wrong expected value")

CORPUS = BUNDLE.parent


def ulp_bundles():
    """Every corpus file holding an oracle ULP cell, found by content, not by list."""
    found = []
    for path in sorted(CORPUS.glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        cells = data.get("vectors", []) if isinstance(data, dict) else []
        if any(isinstance(c, dict) and c.get("class") == "ULP" for c in cells):
            found.append((path, data))
    return found


class ValidateUlpTest(unittest.TestCase):
    def test_every_ulp_bundle_validates(self):
        bundles = ulp_bundles()
        self.assertGreaterEqual(len(bundles), 5, "the ULP sweep lost its population")
        for path, data in bundles:
            with self.subTest(path.name):
                self.assertEqual(validate_corpus.validate(path), 0)

    def test_one_ulp_off_is_rejected_in_every_cell(self):
        """Flips the last bit of each expected value: no cell may pass both ways."""
        for path, data in ulp_bundles():
            for cell in data["vectors"]:
                inputs = [validate_corpus.clean_bytes(i["bits"]) for i in cell["inputs"]]
                expected = validate_corpus.clean_bytes(cell["expected"]["bits"])
                wrong = expected[:-1] + bytes([expected[-1] ^ 1])
                got = validate_corpus.recompute(cell, inputs)
                self.assertNotEqual(got, wrong, f"{path.name} tcId {cell['tcId']}")

    def test_signed_zeros_and_rounding_edges(self):
        compute = corpus_ulp.compute
        neg, pos = bytes.fromhex("80000000"), bytes(4)
        for op in ("sin", "atan", "erf", "sqrt"):
            self.assertEqual(compute(op, "f32", [neg]), neg, op)
        self.assertEqual(compute("atan2", "f32", [neg, pos]), neg)
        self.assertEqual(compute("atan2", "f32", [neg, neg]), bytes.fromhex("c0490fdb"))
        # ties to even, a subnormal, and overflow to infinity
        mpf = corpus_ulp.mpmath.mpf
        self.assertEqual(corpus_ulp.round_to("f32", 1 + mpf(2) ** -24), bytes.fromhex("3f800000"))
        self.assertEqual(corpus_ulp.round_to("f32", mpf(2) ** -149), bytes.fromhex("00000001"))
        self.assertEqual(corpus_ulp.round_to("f32", mpf(2) ** 128), bytes.fromhex("7f800000"))

    def test_an_unknown_op_is_an_error_not_a_pass(self):
        with self.assertRaises(NotImplementedError):
            corpus_ulp.compute("tan", "f32", [bytes(4)])


if __name__ == "__main__":
    unittest.main()
