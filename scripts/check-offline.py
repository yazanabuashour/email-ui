#!/usr/bin/env python3
"""Check the release executable using public synthetic fixtures only."""

import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent
BINARY = ROOT / "target/release/email-ui"
RECEIPT = json.loads((ROOT / "receipts/render-input-size.json").read_text())
EXTRACTION = json.loads((ROOT / "receipts/extraction.json").read_text())
PARITY = {
    item["fixture"]: item
    for item in json.loads((ROOT / "receipts/standalone-parity.json").read_text())["fixtures"]
}


def render(payload, directory):
    result = subprocess.run(
        [str(BINARY), "render"],
        input=payload,
        capture_output=True,
        cwd=directory,
        env={},
        check=True,
    )
    if result.stderr:
        raise SystemExit("successful rendering must have no diagnostics")
    output = json.loads(result.stdout)
    if set(output) != {"schema_version", "text", "html"}:
        raise SystemExit("render result must contain only schema_version, text, and html")
    if output["schema_version"] != "email-ui/render-result/v1":
        raise SystemExit("unsupported render result schema")
    return output


def main():
    for path in ("tests/fixtures/rich-evening.json", "tests/fixtures/rich-evening.html"):
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != EXTRACTION["files"][path]:
            raise SystemExit(f"{path}: preserve the historical SiftWire fixture")
    measurements = []
    with tempfile.TemporaryDirectory() as directory:
        for item in RECEIPT["standalone_measurements"]:
            path = item["fixture"]
            data = (ROOT / path).read_bytes()
            if path == "examples/render-request.json":
                payload = data
            else:
                payload = (
                    json.dumps(
                        {
                            "schema_version": "email-ui/render-request/v1",
                            "document": json.loads(data),
                        },
                        indent=2,
                        ensure_ascii=False,
                    )
                    + "\n"
                ).encode()
            measured = {
                "fixture": path,
                "fixture_bytes": len(data),
                "render_request_bytes": len(payload),
            }
            if measured != item:
                raise SystemExit(f"{path}: remeasure and update the input receipt")
            output = render(payload, directory)
            for kind in ("html", "text"):
                body = output[kind].encode()
                measured[f"{kind}_bytes"] = len(body)
                measured[f"{kind}_sha256"] = hashlib.sha256(body).hexdigest()
                for field in (f"{kind}_bytes", f"{kind}_sha256"):
                    if measured[field] != PARITY[path][field]:
                        raise SystemExit(f"{path}: {field} differs from the approved render")
            measurements.append(measured)
    print(json.dumps({"offline_release_parity": "pass", "measurements": measurements}))


if __name__ == "__main__":
    main()
