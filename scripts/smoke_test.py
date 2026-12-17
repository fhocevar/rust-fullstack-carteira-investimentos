"""Testes HTTP para o ambiente local, depois de iniciar a aplicacao.

Cria dois usuarios e um ativo ficticios exclusivos. Nao execute em producao.
Requer apenas Python 3.9+; a configuracao administrativa vem de .env.
"""
import argparse
import http.cookiejar
import json
from pathlib import Path
import urllib.error
import urllib.parse
import urllib.request
import uuid

ROOT = Path(__file__).resolve().parent.parent

def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--base", default="http://localhost:3000")
    base = args.parse_args().base.rstrip("/")
    if not base.startswith(("http://localhost:", "http://127.0.0.1:")):
        raise SystemExit("Use somente uma aplicacao local neste teste.")
    config = dict(line.split("=", 1) for line in (ROOT / ".env").read_text(encoding="utf-8-sig").splitlines() if "=" in line and not line.startswith("#"))
    admin = config["ADMIN_SECRET"]

    def client():
        return urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))

    def call(opener, path, method="GET", payload=None, expected=200, form=False, extra=None):
        headers = {"Origin": base, **(extra or {})}
        data = None
        if payload is not None:
            headers["Content-Type"] = "application/x-www-form-urlencoded" if form else "application/json"
            data = (urllib.parse.urlencode(payload) if form else json.dumps(payload)).encode()
        req = urllib.request.Request(base + path, data=data, headers=headers, method=method)
        try:
            with opener.open(req, timeout=20) as res:
                code, body = res.status, res.read().decode()
        except urllib.error.HTTPError as err:
            code, body = err.code, err.read().decode()
        assert code == expected, (method, path, code, expected, body)
        return body

    a, b = client(), client()
    unique = uuid.uuid4().hex[:12]
    call(a, "/api/health")
    call(a, "/api/portfolio", expected=401)
    call(a, "/register", "POST", {"username": "test_a_" + unique, "password": "TestOnly!1234"}, form=True)
    call(b, "/register", "POST", {"username": "test_b_" + unique, "password": "TestOnly!5678"}, form=True)
    name = "TEST_" + unique
    auth = {"Authorization": "Bearer " + admin}
    call(a, "/api/assets", "POST", {"name": name, "unit_value": 12.34}, expected=401)
    call(a, "/api/assets", "POST", {"name": name, "unit_value": -1}, expected=400, extra=auth)
    asset = json.loads(call(a, "/api/assets", "POST", {"name": name, "unit_value": 12.34}, extra=auth))
    path = "/api/portfolio/" + str(asset["id"])
    call(a, path, "PUT", {"quantity": 0}, expected=400)
    call(a, path, "PUT", {"quantity": 3}, expected=204)
    summary = json.loads(call(a, "/api/portfolio"))
    assert summary["total_cents"] == "3702", summary
    assert summary["positions_count"] == 1, summary
    assert json.loads(call(b, "/api/portfolio"))["positions_count"] == 0
    call(a, "/api/assets", "PATCH", {"id": asset["id"], "unit_value": 20.0}, extra=auth)
    assert json.loads(call(a, "/api/portfolio"))["total_cents"] == "6000"
    call(a, path, "PUT", {"quantity": 9}, expected=403, extra={"Origin": "http://example.invalid"})
    call(a, path, "DELETE", expected=204)
    assert json.loads(call(a, "/api/portfolio"))["total_cents"] == "0"
    call(a, "/logout", "POST", {}, form=True)
    call(a, "/api/portfolio", expected=401)
    print("OK: cadastro, autenticacao, autorizacao, validacoes, CRUD, calculo, isolamento e logout.")

if __name__ == "__main__":
    main()
