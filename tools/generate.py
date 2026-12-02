#!/usr/bin/env python3
"""Writes src/api, tests/operations.rs and docs/operations.md from Stripe's description of its API.

    python3 tools/generate.py --fetch    # downloads the description to spec/stripe.json first
    python3 tools/generate.py

The description is Stripe's own, from https://github.com/stripe/openapi (spec3.sdk.json).
"""

import html
import json
import re
import sys
import urllib.request
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = ROOT / "spec" / "stripe.json"
SOURCE = "https://raw.githubusercontent.com/stripe/openapi/master/openapi/spec3.sdk.json"

STANDARD = ("list", "create", "retrieve", "update", "delete")
KEYWORDS = {"move", "type", "match", "ref", "use", "mod", "loop", "return", "final", "do", "in", "as"}
SERVICES = {"invoiceitems": "invoice_items"}
METHODS = {("customers", "verify"): "verify_source"}
HEADER = "// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.\n"


def singular(word):
    for ending, replacement in (("ies", "y"), ("sses", "ss"), ("ches", "ch"), ("s", "")):
        if word.endswith(ending) and not word.endswith("ss"):
            return word[: len(word) - len(ending)] + replacement
    return word


def load():
    spec = json.loads(SPEC.read_text())

    # For a request and a path, what Stripe's own libraries call the operation.
    called = {}
    for schema in spec["components"]["schemas"].values():
        for operation in schema.get("x-stripeOperations", []):
            key = (operation["operation"], operation["path"])
            known = called.get(key)
            if known is None or (known["method_type"] == "custom" and operation["method_type"] != "custom"):
                called[key] = operation

    operations = []
    for path, methods in spec["paths"].items():
        for verb, operation in methods.items():
            if verb in ("get", "post", "delete"):
                plain(path, "path", r"(/[A-Za-z0-9_.{}\-]+)+")
                operations.append({"verb": verb, "path": path, "spec": operation, "called": called[(verb, path)]})

    return spec, operations


def plain(text, what, allowed=r"[A-Za-z0-9_.\-]+"):
    """The description is downloaded, and what it says ends up in Rust source. Anything written
    into a string, a name or a comment has to be made of harmless characters, or nothing is
    generated."""
    if not re.fullmatch(allowed, text):
        sys.exit(f"The description holds a {what} that can't be written into source: {text!r}")
    return text


def segments(path):
    return path.removeprefix("/v1/").split("/")


def leading_of(parts):
    leading = []
    for part in parts:
        if part.startswith("{"):
            break
        leading.append(part)
    return leading


def name(operations):
    """A service for every collection, a method for every operation."""
    services = set()
    for operation in operations:
        parts = segments(operation["path"])
        leading = leading_of(parts)
        if len(leading) < len(parts) or operation["called"]["method_type"] in STANDARD:
            services.add(tuple(leading))

    taken = defaultdict(dict)
    for operation in operations:
        parts = segments(operation["path"])
        leading = leading_of(parts)
        service = max((s for s in services if tuple(leading[: len(s)]) == s), key=len, default=None)
        if service is None:
            service = tuple(leading[:-1]) or tuple(leading)
            services.add(service)

        rest = parts[len(service):]
        literals = [part for part in rest if not part.startswith("{")]
        called = operation["called"]
        verb = called["method_name"] if called["method_name"] in STANDARD else called["method_type"]

        if literals and verb in STANDARD and rest[0].startswith("{"):
            thing = "_".join(literals)
            method = f"{verb}_{thing if verb == 'list' else singular(thing)}"
        else:
            method = called["method_name"]

        service_name = "_".join(service).replace("-", "_")
        service_name = SERVICES.get(service_name, service_name)
        method = METHODS.get((service_name, method), method)
        if method in taken[service_name]:
            method = f"{method}_{'_'.join(literals)}" if literals else f"{method}_{operation['verb']}"
        if method in taken[service_name]:
            sys.exit(f"Two operations would be {service_name}.{method}: {operation['path']} and {taken[service_name][method]['path']}")
        if method in KEYWORDS:
            method = f"{method}_"

        taken[service_name][method] = operation
        operation["service"] = service_name
        operation["method"] = re.sub(r"[^a-z0-9_]", "_", method)
        operation["arguments"] = [re.sub(r"[^a-z0-9_]", "_", part[1:-1]) for part in parts if part.startswith("{")]
        operation["root"] = "/v1/" + "/".join(service)

    return operations


def describe(operation):
    """What the operation answers with and takes, read from its description."""
    spec = operation["spec"]
    answers = spec["responses"].get("200", {}).get("content", {})
    schema = answers.get("application/json", {}).get("schema", {})
    properties = schema.get("properties", {})

    elsewhere = bool(spec.get("servers"))
    if "application/json" not in answers:
        operation["answer"] = "bytes"
    elif "data" in properties and "has_more" in properties:
        operation["answer"] = "list"
    else:
        operation["answer"] = "object"
    operation["uploads"] = elsewhere and operation["verb"] == "post"
    operation["of"] = schema.get("$ref", "").rsplit("/", 1)[-1]

    if operation["verb"] == "post":
        body = next(iter((spec.get("requestBody") or {}).get("content", {}).values()), {}).get("schema", {})
        names = list(body.get("properties", {}))
        required = list(body.get("required", []))
    else:
        parameters = [parameter for parameter in spec.get("parameters", []) if parameter["in"] == "query"]
        names = [parameter["name"] for parameter in parameters]
        required = [parameter["name"] for parameter in parameters if parameter.get("required")]
    if operation["uploads"]:
        names = [name for name in names if name != "file"]
        required = [name for name in required if name != "file"]
    operation["parameters"] = [plain(name, "parameter name", r"[A-Za-z0-9_.\[\]\-]+") for name in names]
    operation["required"] = required

    text = html.unescape(re.sub(r"<[^>]+>", " ", spec.get("description", "")))
    text = re.sub(r"\s+", " ", text).strip()
    text = re.sub(r"\s+([.,;:)])", r"\1", text)
    sentence = re.split(r"(?<=[.!?])\s", text, maxsplit=1)[0] if text else ""
    if not sentence:
        sentence = re.sub(r"\s+", " ", spec.get("summary", "")).strip() or f"{operation['verb'].upper()} {operation['path']}"
    sentence = re.sub(r"https?://\S+", lambda found: f"<{found.group(0).rstrip('.,)')}>", sentence)
    operation["summary"] = sentence.replace("[", "\\[").replace("]", "\\]").replace("`", "'")


def type_name(service):
    return "".join(part.capitalize() for part in service.split("_"))


def path_expression(operation):
    template = re.sub(r"\{[^}]+\}", "{}", operation["path"])
    if not operation["arguments"]:
        return f'"{operation["path"]}"'
    arguments = ", ".join(f"segment({argument})" for argument in operation["arguments"])
    return f'&format!("{template}", {arguments})'


def listed(names, most=14):
    shown = ", ".join(f"`{name}`" for name in names[:most])
    return shown + (f", and {len(names) - most} more" if len(names) > most else "")


def method_source(operation):
    lines = [f"    /// {operation['summary']}", "    ///", f"    /// `{operation['verb'].upper()} {operation['path']}`"]
    if operation["required"]:
        lines += ["    ///", f"    /// Required: {listed(operation['required'], 30)}."]
    others = [name for name in operation["parameters"] if name not in operation["required"]]
    if others:
        lines += ["    ///", f"    /// Parameters: {listed(others)}."]
    lines += ["    ///", "    /// # Errors", "    ///", "    /// Fails when Stripe answers with an error or can't be reached."]

    arguments = "".join(f", {argument}: &str" for argument in operation["arguments"])
    path = path_expression(operation)
    verb = operation["verb"].upper()

    if operation["uploads"]:
        signature = f"(&self{arguments}, file: &Upload, params: impl Into<Params>) -> Result<Object>"
        body = f"self.0.upload({path}, file, params.into()).await"
    elif operation["answer"] == "bytes":
        signature = f"(&self{arguments}, params: impl Into<Params>) -> Result<Vec<u8>>"
        body = f"self.0.download({path}, params.into()).await"
    elif operation["answer"] == "list":
        signature = f"(&self{arguments}, params: impl Into<Params>) -> Result<List>"
        body = f"self.0.list({path}, params).await"
    else:
        signature = f"(&self{arguments}, params: impl Into<Params>) -> Result<Object>"
        body = f"self.0.object(Method::{verb}, {path}, params.into()).await"

    lines += [f"    pub async fn {operation['method']}{signature} {{", f"        {body}", "    }"]
    return "\n".join(lines)


def write_api(spec, by_service):
    directory = ROOT / "src" / "api"
    for old in directory.glob("*.rs"):
        old.unlink()

    for service, operations in by_service.items():
        uses = {"crate::client::Stripe", "crate::error::Result", "crate::params::Params"}
        if any(operation["arguments"] for operation in operations):
            uses.add("crate::client::segment")
        if any(operation["uploads"] for operation in operations):
            uses.add("crate::client::Upload")
        if any(operation["answer"] == "list" for operation in operations):
            uses.add("crate::object::List")
        if any(operation["answer"] == "object" for operation in operations):
            uses.add("crate::object::Object")
        if any(operation["answer"] == "object" and not operation["uploads"] for operation in operations):
            uses.add("laravel::http::Method")

        source = HEADER + "\n" + "".join(f"use {use};\n" for use in sorted(uses))
        source += f"\n/// The operations under `{operations[0]['root']}`.\npub struct {type_name(service)}<'a>(pub(crate) &'a Stripe);\n\n"
        source += f"impl {type_name(service)}<'_> {{\n" + "\n\n".join(method_source(operation) for operation in operations) + "\n}\n"
        (directory / f"{service}.rs").write_text(source)

    source = HEADER + "\n//! Every operation of Stripe's API, by the part of the API it belongs to.\n\n"
    source += "use crate::client::Stripe;\n\n"
    source += "".join(f"mod {service};\n" for service in by_service) + "\n"
    source += "".join(f"pub use {service}::{type_name(service)};\n" for service in by_service)
    source += f'\n/// The version of Stripe\'s API these operations were written from.\npub const API_VERSION: &str = "{plain(spec["info"]["version"], "version")}";\n\n'
    source += "impl Stripe {\n"
    source += "\n\n".join(
        f"    /// `{operations[0]['root']}`: {len(operations)} {'operation' if len(operations) == 1 else 'operations'}.\n"
        f"    pub fn {service}(&self) -> {type_name(service)}<'_> {{\n        {type_name(service)}(self)\n    }}"
        for service, operations in by_service.items()
    )
    source += "\n}\n\n"
    source += '''/// One operation of the API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    /// The HTTP method.
    pub method: &'static str,
    /// The path, with its IDs in braces.
    pub path: &'static str,
    /// How it is called on [`Stripe`], such as `customers().retrieve`.
    pub call: &'static str,
    /// What it does.
    pub summary: &'static str,
}

/// Every operation.
pub const OPERATIONS: &[Operation] = &[
'''
    for service, operations in by_service.items():
        for operation in operations:
            summary = operation["summary"].replace("\\[", "[").replace("\\]", "]")
            source += (
                f'    Operation {{ method: "{operation["verb"].upper()}", path: "{operation["path"]}", '
                f'call: "{service}().{operation["method"]}", summary: {json.dumps(summary, ensure_ascii=False)} }},\n'
            )
    source += "];\n"
    (directory / "mod.rs").write_text(source)


def write_tests(by_service):
    source = '''//! One call for every operation, checked for the request it sends.
//!
//! Written by `tools/generate.py`. Don't edit it by hand.

use laravel::http::client;
use laravel::testing::prelude::*;
use stripe::{Stripe, StripeServiceProvider, Upload};

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="), ("STRIPE_SECRET", "sk_test_generated")])
        .with_providers(|providers| {
            providers.add(StripeServiceProvider);
        })
        .create()
}

fn answering() -> client::HttpFake {
    client::fake().with(
        "*",
        client::response()
            .header("content-type", "application/json")
            .body(r#"{"id":"obj_1","object":"thing","data":[{"id":"obj_1"}],"has_more":false}"#.to_owned()),
    )
}

fn sent(http: &client::HttpFake, method: &str, url: &str) {
    http.assert_sent(|request| {
        request.method().as_str() == method && request.url().split('?').next().unwrap_or_default() == url
    });
}

async fn stripe() -> Stripe {
    stripe::client().await.expect("a client")
}
'''
    for service, operations in by_service.items():
        source += f"\n#[laravel::test(app = create)]\nasync fn {service}(_app: Application) {{\n    let stripe = stripe().await;\n"
        for operation in operations:
            ids = [f"id{index + 1}" for index in range(len(operation["arguments"]))]
            arguments = "".join(f'"{value}", ' for value in ids)
            host = "https://files.stripe.com" if operation["answer"] == "bytes" or operation["uploads"] else "https://api.stripe.com"
            path = operation["path"]
            for value in ids:
                path = re.sub(r"\{[^}]+\}", value, path, count=1)
            call = f"stripe.{service}().{operation['method']}"
            source += "\n    let http = answering();\n"
            if operation["uploads"]:
                source += f'    let answer = {call}({arguments}&Upload::new("a.pdf", b"file".to_vec()), ()).await.expect("{service}.{operation["method"]}");\n'
                source += '    assert_eq!(answer.id(), "obj_1");\n'
            elif operation["answer"] == "bytes":
                source += f'    let answer = {call}({arguments}()).await.expect("{service}.{operation["method"]}");\n'
                source += "    assert!(!answer.is_empty());\n"
            elif operation["answer"] == "list":
                source += f'    let answer = {call}({arguments}()).await.expect("{service}.{operation["method"]}");\n'
                source += "    assert_eq!(answer.data.len(), 1);\n"
            else:
                source += f'    let answer = {call}({arguments}()).await.expect("{service}.{operation["method"]}");\n'
                source += '    assert_eq!(answer.id(), "obj_1");\n'
            source += f'    sent(&http, "{operation["verb"].upper()}", "{host}{path}");\n'
        source += "}\n"
    (ROOT / "tests" / "operations.rs").write_text(source)


def write_docs(spec, by_service):
    total = sum(len(operations) for operations in by_service.values())
    source = f"# Operations\n\nEvery operation of Stripe's API, version `{spec['info']['version']}`: {total} operations in {len(by_service)} parts.\n\n"
    source += "Written by `tools/generate.py`. Don't edit it by hand.\n"
    for service, operations in by_service.items():
        source += f"\n## `stripe.{service}()`\n\n| Method | | Request |\n| --- | --- | --- |\n"
        for operation in operations:
            summary = operation["summary"].replace("|", "\\|").replace("\\[", "[").replace("\\]", "]")
            source += f"| `{operation['method']}` | {summary} | `{operation['verb'].upper()} {operation['path']}` |\n"
    (ROOT / "docs" / "operations.md").write_text(source)


def main():
    if "--fetch" in sys.argv:
        SPEC.parent.mkdir(exist_ok=True)
        request = urllib.request.Request(SOURCE, headers={"User-Agent": "generate.py"})
        SPEC.write_bytes(urllib.request.urlopen(request).read())

    spec, operations = load()
    by_service = defaultdict(list)
    for operation in name(operations):
        describe(operation)
        by_service[operation["service"]].append(operation)
    by_service = dict(sorted(by_service.items()))
    for service in by_service:
        plain(service, "service name", r"[a-z][a-z0-9_]*")

    write_api(spec, by_service)
    write_tests(by_service)
    write_docs(spec, by_service)
    print(f"{len(operations)} operations in {len(by_service)} services, API version {spec['info']['version']}")


if __name__ == "__main__":
    main()
