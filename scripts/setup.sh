#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [ ! -f .env ]; then
  python3 - <<'PY'
from pathlib import Path
import secrets
s = Path('.env.example').read_text()
for key in ('JWT_SECRET', 'ADMIN_SECRET'):
    s = s.replace(f'{key}=CHANGE_ME_GENERATE_64_HEX_CHARACTERS', f'{key}={secrets.token_hex(32)}')
Path('.env').write_text(s)
PY
  echo ".env criado com chaves aleatorias."
fi
docker compose up -d db
docker compose ps
