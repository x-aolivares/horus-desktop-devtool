import './style.css';

type DepStatus = { id: string; name: string; required: boolean; installed: boolean; detail: string };
type SetupStatus = { ready: boolean; deps: DepStatus[] };
type InstallState = { running: boolean; ok: boolean | null; code: number; log: string };

const invoke = (window as any).__TAURI__?.core?.invoke as (<T>(cmd: string, args?: any) => Promise<T>) | undefined;

function esc(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c] as string));
}

function render(status: SetupStatus | null, installing: boolean, log: string) {
  const app = document.querySelector<HTMLDivElement>('#app')!;
  const deps = status?.deps ?? [];
  const ready = !!status?.ready;
  const rows = deps.map((d) => `
    <div class="dep ${d.installed ? 'ok' : d.required ? 'missing' : 'opt'}">
      <div class="dep-left">
        <span class="dot">${d.installed ? '●' : '○'}</span>
        <span class="dep-name">${esc(d.name)}</span>
        ${d.required ? '<span class="tag req">requerido</span>' : '<span class="tag opt">opcional</span>'}
      </div>
      <div class="dep-detail" title="${esc(d.detail)}">${esc(d.detail)}</div>
    </div>`).join('');

  app.innerHTML = `
  <div class="page">
    <div class="card">
      <div class="brand">
        <div class="eyebrow">Horus Desktop</div>
        <h1>Configuración inicial</h1>
        <p class="sub">Instala todo lo necesario desde aquí (Odín, dependencias y Horus). No necesitas instalar nada por terminal.</p>
      </div>

      <div class="section">
        <div class="section-title">Dependencias</div>
        <div class="deps">${rows || '<div class="muted">Comprobando...</div>'}</div>
      </div>

      <div class="actions">
        <button id="btn-install" class="btn secondary" ${installing ? 'disabled' : ''}>${installing ? 'Instalando...' : 'Instalar todo'}</button>
        <button id="btn-refresh" class="btn ghost" ${installing ? 'disabled' : ''}>Revisar</button>
        <button id="btn-continue" class="btn primary" ${(ready && !installing) ? '' : 'disabled'}>Abrir Horus</button>
      </div>

      <div class="hint">${ready ? 'Todo listo. Puedes abrir Horus.' : 'Faltan componentes requeridos. Pulsa "Instalar todo" para completar la instalación automáticamente.'}</div>

      ${log ? `<details class="log" ${installing ? 'open' : ''}><summary>Detalle de instalación</summary><pre>${esc(log)}</pre></details>` : ''}
    </div>
    <div class="foot">La instalación usa Odín y el instalador oficial de Horus para dejar todo listo en esta máquina.</div>
  </div>`;

  document.getElementById('btn-refresh')?.addEventListener('click', () => void load());
  document.getElementById('btn-install')?.addEventListener('click', () => void install());
  document.getElementById('btn-continue')?.addEventListener('click', () => void launch());

  const pre = app.querySelector('.log pre') as HTMLElement | null;
  if (pre) pre.scrollTop = pre.scrollHeight;
}

let currentStatus: SetupStatus | null = null;
let currentLog = '';
let installing = false;

async function load() {
  if (!invoke) { currentLog = 'Tauri API no disponible.'; render(currentStatus, installing, currentLog); return; }
  try {
    currentStatus = await invoke<SetupStatus>('get_setup_status');
    render(currentStatus, installing, currentLog);
    // Auto-launch if ready and no install running and not manually staying
    if (currentStatus.ready && !installing && !(window as any).__horusManualHold) {
      // small delay so user sees status
      setTimeout(() => { if (currentStatus?.ready && !installing) void launch(); }, 600);
    }
  } catch (e) {
    currentLog = `Error al comprobar estado: ${e}`;
    render(currentStatus, installing, currentLog);
  }
}

async function pollInstall() {
  if (!invoke) return;
  try {
    const st = await invoke<InstallState>('get_install_log');
    currentLog = st.log || currentLog;
    installing = !!st.running;
    render(currentStatus, installing, currentLog);
    if (st.running) {
      setTimeout(() => void pollInstall(), 1000);
    } else {
      await load();
    }
  } catch (e) {
    installing = false;
    currentLog += `\nError leyendo progreso: ${e}`;
    render(currentStatus, installing, currentLog);
  }
}

async function install() {
  if (!invoke || installing) return;
  installing = true;
  (window as any).__horusManualHold = true;
  currentLog = 'Iniciando instalador...\n';
  render(currentStatus, installing, currentLog);
  try {
    await invoke<InstallState>('run_cli_install');
    setTimeout(() => void pollInstall(), 800);
  } catch (e) {
    currentLog += `\nError: ${e}`;
    installing = false;
    render(currentStatus, installing, currentLog);
  }
}

async function launch() {
  if (!invoke || installing) return;
  (window as any).__horusManualHold = true;
  try {
    render(currentStatus, true, currentLog);
    await invoke<string>('launch_horus');
  } catch (e) {
    installing = false;
    currentLog = `No se pudo iniciar Horus: ${e}\n\n${currentLog}`;
    render(currentStatus, installing, currentLog);
  }
}

render(null, false, '');
void load();
