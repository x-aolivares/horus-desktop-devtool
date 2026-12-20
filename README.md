# Horus Desktop

Aplicación de escritorio de Horus (Tauri + frontend Angular) con instalador CLI compatible para usar Horus como siempre (web/CLI) cuando no se pueda instalar la app desktop.

Este repo unifica el empaquetado de:
- **Frontend**: `horus-frontend-devtool`
- **Backend**: `horus-devtool` (Horus backend/CLI)
- **Desktop**: este repo (`horus-desktop-devtool`, shell Tauri)

## Instalación

Requiere **Git** y, en Windows, **Git Bash** (o MSYS2/UCRT64). La instalación es a nivel de usuario (sin admin).

### Opción A — CLI/web (compatible, recomendada como fallback)

Instala Horus como antes (mismo comportamiento del instalador de `horus-devtool`): comando `horus`, backend Python y web.

```bash
bash <(curl -fsSL --ssl-no-revoke https://raw.githubusercontent.com/x-aolivares/horus-desktop-devtool/master/install.sh) --cli
```

También funciona:

```bash
curl -fsSL --ssl-no-revoke https://raw.githubusercontent.com/x-aolivares/horus-desktop-devtool/master/install.sh | bash -s -- --cli
```

> Si usas `curl ... | bash`, puede que la shell actual no recargue PATH automáticamente. En ese caso ejecuta: `source ~/.bashrc` (o abre una terminal nueva).

### Opción B — App de escritorio (instalador)

Descarga e instala la última release desktop (`prod-*`) publicada para tu plataforma.

```bash
bash <(curl -fsSL --ssl-no-revoke https://raw.githubusercontent.com/x-aolivares/horus-desktop-devtool/master/install.sh) --desktop
```

- **Windows:** descarga el instalador (`.exe` NSIS) y lo abre. Si SmartScreen bloquea (instalador no firmado): **More info** → **Run anyway**.
- **macOS:** descarga `.dmg`. Si Gatekeeper bloquea (sin notarización): clic derecho → **Open**.
- **Linux:** descarga AppImage/deb según disponibilidad.

> La app desktop es la vía recomendada cuando la firma/notarización esté disponible. Mientras tanto, la opción A (CLI/web) mantiene compatibilidad completa.

## Qué instala

### Modo `--cli` (compatible)
Delega al instalador de `horus-devtool` y deja el entorno igual que antes:
- Toolchain vía **Odín** (Python, Node/npm, Angular CLI, Maven, etc., según `env.base`).
- CLI `horus` (paquete Python) y web empaquetada.
- Integración de shell/PATH a nivel usuario.

(Detalle completo en el README de `horus-devtool`.)

### Modo `--desktop`
- Descarga el instalador de la última release publicada de `horus-desktop-devtool`.
- Instala la app de escritorio Horus para el usuario/plataforma.

## Desinstalación

### CLI/web
Usa el desinstalador de `horus-devtool` (mismo flujo de siempre):

```bash
bash <(curl -fsSL --ssl-no-revoke https://raw.githubusercontent.com/x-aolivares/horus-backend-devtool/master/uninstall.sh)
```

### App de escritorio
- **Windows:** Configuración → Aplicaciones / Panel de control → desinstalar “Horus Desktop”.
- **macOS:** eliminar la app de Aplicaciones.
- **Linux:** eliminar AppImage o desinstalar paquete (`.deb`/`.rpm`) según corresponda.

## Releases y actualizaciones

- Los releases desktop se publican por tags `prod-{version}`.
- Un cambio en frontend/backend no genera release por cada commit: se dispara al taguear un release (`prod-*`) en el repo correspondiente, y el desktop genera su release.
- La actualización in-app (notificación “hay una nueva versión”) está planificada (Tauri updater); mientras tanto, se actualiza instalando la última release.
