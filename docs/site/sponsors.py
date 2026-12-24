"""The people who sponsor Caruspex on GitHub, for the website and the READMEs.

build.py asks here on every build. With a token in SPONSORS_TOKEN (pages.yml
gives the one of the workflow) GitHub is asked for the public sponsors;
without one, or when GitHub does not answer, the list is empty and the build
goes on. Private sponsors never arrive here: they are not asked for, and that
token could not see them.

Everybody gets the same size in the order they came, whatever they give
(docs/cra/scope.md: nothing in return). The pictures are copied into the site,
so that a visitor's browser only talks to the website.
"""

from __future__ import annotations

import base64
import json
import os
import re
import sys
import urllib.request

ACCOUNT = "SenseiIssei"
URL = f"https://github.com/sponsors/{ACCOUNT}"
# Everybody who fits into one answer of GitHub.
MOST = 100
SIZE = 96
LARGEST = 100_000
QUERY = """query($login: String!, $first: Int!, $size: Int!) { user(login: $login) {
  sponsorshipsAsMaintainer(first: $first, activeOnly: true, includePrivate: false, orderBy: {field: CREATED_AT, direction: ASC}) {
    nodes { sponsorEntity { ... on User { login avatarUrl(size: $size) } ... on Organization { login avatarUrl(size: $size) } } } } } }"""
KINDS = {b"\x89PNG": ("png", "image/png"), b"\xff\xd8\xff": ("jpg", "image/jpeg")}


class Sponsor:
    def __init__(self, login: str, picture: bytes, ending: str, mime: str) -> None:
        self.login, self.picture, self.ending, self.mime = login, picture, ending, mime

    @property
    def file(self) -> str:
        return f"{self.login}.{self.ending}"


def fetch(request: urllib.request.Request | str, most: int) -> bytes:
    with urllib.request.urlopen(request, timeout=20) as answer:
        data = answer.read(most + 1)
    if len(data) > most:
        raise ValueError("the answer is too large")
    return data


def load(account: str = ACCOUNT) -> list[Sponsor]:
    token = os.environ.get("SPONSORS_TOKEN", "")
    if not token:
        return []
    try:
        body = json.dumps({"query": QUERY, "variables": {"login": account, "first": MOST, "size": SIZE}}).encode()
        headers = {"Authorization": f"Bearer {token}", "Content-Type": "application/json", "User-Agent": "caruspex-site"}
        answer = json.loads(fetch(urllib.request.Request("https://api.github.com/graphql", body, headers), 1_000_000))
        if answer.get("errors"):
            raise ValueError(answer["errors"][0].get("message", "unknown error"))
        nodes = answer["data"]["user"]["sponsorshipsAsMaintainer"]["nodes"]
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"::warning::The list of sponsors stays empty: {error}", file=sys.stderr)
        return []
    found = []
    for node in nodes:
        who = (node or {}).get("sponsorEntity") or {}
        login, picture = who.get("login", ""), who.get("avatarUrl", "")
        # Both end up in the pages: only what a GitHub name can be.
        if not re.fullmatch(r"[A-Za-z0-9-]{1,39}", login) or not picture.startswith("https://avatars.githubusercontent.com/"):
            continue
        try:
            data = fetch(picture, LARGEST)
        except (OSError, ValueError) as error:
            print(f"::warning::No picture for one sponsor: {error}", file=sys.stderr)
            continue
        kind = next((k for start, k in KINDS.items() if data.startswith(start)), None)
        if kind:
            found.append(Sponsor(login, data, *kind))
    return found


def section(sponsors: list[Sponsor], heading: str, text: str) -> str:
    """The part of the start page; nothing as long as there is nobody to thank."""
    if not sponsors:
        return ""
    people = "".join(
        f'<li><a href="https://github.com/{s.login}"><img src="../sponsors/{s.file}" alt="" width="48" height="48" loading="lazy">{s.login}</a></li>'
        for s in sponsors
    )
    return f'<section class="band thanks">\n  <h2>{heading}</h2>\n  <p>{text}</p>\n  <ul>{people}</ul>\n</section>'


def picture(sponsors: list[Sponsor]) -> str:
    """The same list as one picture for the READMEs, which GitHub shows without
    running or loading anything. Without sponsors it is an empty dot."""
    if not sponsors:
        return '<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>\n'
    columns, wide, high = 8, 100, 92
    rows = (len(sponsors) + columns - 1) // columns
    width, height = min(len(sponsors), columns) * wide, rows * high
    parts = []
    for i, s in enumerate(sponsors):
        x, y = i % columns * wide + wide // 2, i // columns * high
        name = s.login if len(s.login) <= 14 else s.login[:13] + "\u2026"
        parts.append(
            f'<image x="{x - 28}" y="{y + 4}" width="56" height="56" clip-path="inset(0 round 28px)" '
            f'href="data:{s.mime};base64,{base64.b64encode(s.picture).decode()}"/>'
            f'<text x="{x}" y="{y + 78}">{name}</text>'
        )
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img" aria-label="Sponsors">'
        '<g font-family="system-ui,sans-serif" font-size="12" text-anchor="middle" fill="#7d8590">' + "".join(parts) + "</g></svg>\n"
    )


def write(out: str, sponsors: list[Sponsor]) -> None:
    with open(os.path.join(out, "sponsors.svg"), "w", encoding="utf-8", newline="\n") as f:
        f.write(picture(sponsors))
    if sponsors:
        os.makedirs(os.path.join(out, "sponsors"))
    for s in sponsors:
        with open(os.path.join(out, "sponsors", s.file), "wb") as f:
            f.write(s.picture)
