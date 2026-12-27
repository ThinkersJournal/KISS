# SPDX-License-Identifier: MIT OR Apache-2.0
"""Discrimination controls for the clause-sidecar drift check (#144, KISS-CONFORM-6.2-0004).

A drift check that is green on a tree that cannot drift has never been shown to fire, so every
drift case below is SEEDED against a copy of the real sidecar and the real one is checked clean.

Run: python tools/test_kiss_sidecar.py
"""
import json
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import kiss_sidecar as s  # noqa: E402

STEM = "consume"


class SidecarDrift(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        _, self.doc = s.load(STEM)

    def seeded(self, doc, raw=None):
        path = pathlib.Path(self.tmp.name) / f"{STEM}.json"
        path.write_text(raw if raw is not None else s.dumps(doc), encoding="utf-8", newline="")
        return mock.patch.object(s, "SIDECAR", self.tmp.name)

    def test_the_real_sidecar_is_clean(self):
        """POSITIVE CONTROL: the real sidecar has no drift, so a non-empty result below is the seed."""
        self.assertEqual(s.drift(STEM), [])
        self.assertGreater(len(self.doc["clauses"]), 40)

    def test_a_clause_missing_from_the_sidecar_is_drift(self):
        doc = json.loads(s.dumps(self.doc))
        gone = doc["clauses"].pop(3)["clause_id"]
        with self.seeded(doc):
            self.assertTrue(any(gone in p and "not in the sidecar" in p for p in s.drift(STEM)))

    def test_a_clause_only_in_the_sidecar_is_drift(self):
        doc = json.loads(s.dumps(self.doc))
        extra = dict(doc["clauses"][0], clause_id="KISS-CONSUME-6.0-9999")
        doc["clauses"].append(extra)
        doc["clauses"].sort(key=lambda c: c["clause_id"])
        with self.seeded(doc):
            self.assertTrue(any("KISS-CONSUME-6.0-9999" in p and "not in the prose" in p for p in s.drift(STEM)))

    def test_a_keyword_change_is_drift(self):
        doc = json.loads(s.dumps(self.doc))
        doc["clauses"][0]["keyword"] = "MAY"
        with self.seeded(doc):
            self.assertTrue(any("keyword" in p for p in s.drift(STEM)))

    def retire(self, keep_definition=False, keep_token=True, status="retired"):
        """Seed a spec dir whose 4th clause is retired; return (clause_id, drift lines)."""
        doc = json.loads(s.dumps(self.doc))
        cid = doc["clauses"][3]["clause_id"]
        doc["clauses"][3]["status"] = status
        root = pathlib.Path(self.tmp.name)
        (root / "sidecar").mkdir(exist_ok=True)
        (root / "sidecar" / f"{STEM}.json").write_text(s.dumps(doc), encoding="utf-8", newline="")
        text = (pathlib.Path(s.SPEC) / f"{STEM}.md").read_text(encoding="utf-8")
        definition = f"- **{cid}** \u2014"
        self.assertEqual(text.count(definition), 1)
        if not keep_definition:
            text = text.replace(definition, "- (retired)")
        if not keep_token:
            text = text.replace(cid, "a retired clause")
        elif not keep_definition:
            text += f"\n{cid} is retired.\n"
        (root / f"{STEM}.md").write_text(text, encoding="utf-8", newline="\n")
        return cid, s.drift(STEM, str(root))

    def test_a_retired_clause_named_but_not_defined_is_clean(self):
        cid, problems = self.retire()
        self.assertEqual(problems, [])
        self.assertEqual(s.retired_ids(STEM, self.tmp.name), {cid})

    def test_a_retired_id_defined_again_is_a_failure(self):
        cid, problems = self.retire(keep_definition=True)
        self.assertTrue(any(cid in p and "never re-mapped" in p for p in problems))

    def test_a_retired_id_no_longer_named_is_drift(self):
        cid, problems = self.retire(keep_token=False)
        self.assertTrue(any(cid in p and "no longer named" in p for p in problems))

    def test_an_unknown_status_is_drift(self):
        cid, problems = self.retire(status="withdrawn")
        self.assertTrue(any(cid in p and "not `live` or `retired`" in p for p in problems))

    def test_non_deterministic_serialization_is_drift(self):
        with self.seeded(self.doc, raw=json.dumps(self.doc, indent=2) + "\n"):
            self.assertTrue(any("byte-deterministic" in p for p in s.drift(STEM)))

    def test_crlf_serialization_is_drift(self):
        with self.seeded(self.doc, raw=s.dumps(self.doc).replace("\n", "\r\n")):
            self.assertTrue(any("byte-deterministic" in p for p in s.drift(STEM)))

    def test_write_over_an_existing_sidecar_is_refused(self):
        """Regenerating from prose is #144 option B and inverts 6.1-0007."""
        self.assertEqual(s.main(["--write", STEM]), 2)

    def test_unset_schema_string_is_counted_not_hidden(self):
        """consume states no schema string, so it is UNSET; contract states `5`, so it is not."""
        self.assertEqual(s.unset_count(self.doc), 1)
        _, contract = s.load("contract")
        self.assertEqual(contract["wire_abi_schema_version"], "7")
        self.assertEqual(s.unset_count(contract), 0)

    def test_absent_determinism_class_is_valid(self):
        self.assertTrue(all("determinism_class" not in c for c in self.doc["clauses"]))
        self.assertEqual(s.drift(STEM), [])

    def test_a_non_enumerant_determinism_class_is_drift(self):
        doc = json.loads(s.dumps(self.doc))
        doc["clauses"][0]["determinism_class"] = "n/a"
        with self.seeded(doc):
            self.assertTrue(any("not an enumerant" in p for p in s.drift(STEM)))

    def test_a_valid_determinism_class_is_not_drift(self):
        doc = json.loads(s.dumps(self.doc))
        doc["clauses"][0]["determinism_class"] = "exact-byte"
        with self.seeded(doc):
            self.assertEqual(s.drift(STEM), [])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("refusing to run under -O: assert-style controls would verify nothing")
    unittest.main()
