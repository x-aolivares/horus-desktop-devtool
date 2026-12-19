# AGENTS.md

## Releases / Tags (importante)

- **No crear tag ni disparar release automáticamente** después de cada cambio.
- Hacer commits normalmente; cuando haya varios cambios, esperar a que el usuario confirme.
- Antes de taguear, preguntar: "¿Cierro release con estos cambios o falta algo?".
- Solo crear tag `prod-{version}` (y por ende disparar build/release) cuando el usuario lo pida explícitamente o confirme.
- Motivo: los builds de release tardan ~10 minutos; agrupar cambios evita releases innecesarios.

## Versionado

- Cada commit es un checkpoint de versión (`major.minor.patch`).
- `patch` y `minor`: 0-9 (rollover en 10). `major`: sin límite.
- Conventional Commits.
