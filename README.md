# Odin Desktop MVP

MVP visual para evaluar la migración de Odin/Horus a una app de escritorio (Tauri + Rust).

> No toca el código actual de `horus-devtool` ni `odin-devtool`.

## Qué incluye (5 funcionalidades mock, interactivas)

1. **Herramientas**: lista tipo Odín (Java/Python/Node/Maven/AWS CLI), estado y switch de versión.
2. **Ambientes**: vista de ambientes (dev/qa/prod) estilo config de Horus.
3. **Sesión AWS**: estado de sesión (expirada/activa) y flujo de login simulado.
4. **Acciones/Túneles**: levantar/bajar recursos simulados (DB/SSM/Kafka).
5. **Consola**: log de las acciones que ejecutaría el backend.

Los datos son **mock** (sin AWS real, sin Bitbucket real, sin tocar tu sistema).

## Ver el MVP (visual, ahora mismo)

```bash
npm install
npm run dev
```

Abre la URL que muestra Vite (ej. `http://localhost:1420`).

## Arquitectura propuesta

- **Frontend** (esta UI): Vite/TS (luego puede ser React/Vue/Svelte).
- **Core desktop**: Rust + Tauri (`src-tauri/`), comandos tipados (`list_tools`, `switch_tool`, `aws_status`, `aws_login`).
- **Adapters reales (futuro)**:
  - AWS: SDK Rust (`aws-sdk-*`) o CLI `aws` como sidecar.
  - Bitbucket/Git: API REST (`reqwest`) / git CLI.
  - FS/procesos/PATH: nativo en Rust.

## Por qué mock

- Permite validar UX/flujo sin credenciales ni infraestructura.
- Para pruebas reales de AWS se puede conectar LocalStack o cuentas sandbox; para Bitbucket, token de prueba.

## Siguiente paso si se aprueba

1. `odin status --json` como contrato estable.
2. Conectar comandos Tauri al core real (Rust) / sidecar Python existente.
3. Streaming de logs/progreso.
4. Empaquetado Windows (`.msi`) y luego macOS/Linux.
