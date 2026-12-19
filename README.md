# Odin Desktop (packaging MVP)

Proyecto desktop (Tauri + Rust) para empaquetar Horus como aplicación de escritorio, manteniendo retrocompatibilidad.

## Estructura (3 repos)

1. **`horus-devtool`** (backend): lógica Python/API/CLI existente (no se reescribe ahora).
2. **`horus-frontend-devtool`** (frontend): Angular extraído de Horus.
3. **`horus-desktop-devtool`** (este repo): shell desktop Tauri que empaqueta front + backend.

Objetivo: reutilizar front y backend actuales; migrar a Rust por partes solo cuando esté validado.

## Modo visual (mock)

```bash
npm install
npm run dev
```

## Modo desktop empaquetando frontend real (siguiente paso)

Requisitos: `horus-frontend-devtool` clonado como carpeta hermana (`../horus-frontend-devtool`) con dependencias instaladas.

```powershell
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
npm run tauri dev
```

Build instalable:

```powershell
npm run tauri build
```

## Backend

Por ahora el backend real no va embebido en este MVP. La ruta retrocompatible es:
- Tauri levanta el backend Python existente (sidecar/proceso) usando la misma lógica de `horus-devtool`.
- El frontend Angular consume la misma API.

Así no se duplica lógica y se mantiene compatibilidad CLI/web/desktop.