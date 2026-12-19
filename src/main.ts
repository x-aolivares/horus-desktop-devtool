import './style.css';

type ToolStatus = 'ok' | 'warn' | 'missing';
type AwsState = 'ok' | 'warn' | 'expired';

type Tool = {
  id: string;
  name: string;
  installed: string | null;
  active: string | null;
  available: string[];
  status: ToolStatus;
  source: string;
};

type Env = { name: string; account: string; region: string; profile: string; db: string; };
type Action = { id: string; name: string; kind: 'db' | 'ssm' | 'kafka'; status: 'down' | 'up' | 'starting'; detail: string; };

const state = {
  page: 'tools' as 'tools' | 'envs' | 'aws' | 'actions',
  tools: [
    { id: 'java', name: 'Java', installed: '21.0.5 / 25.0.1', active: '25.0.1', available: ['21.0.5', '25.0.1'], status: 'ok', source: '~/.odin/tools/java' },
    { id: 'python', name: 'Python', installed: '3.14.3', active: '3.14.3', available: ['3.13.2', '3.14.3'], status: 'ok', source: '~/.odin/tools/python' },
    { id: 'node', name: 'Node', installed: '24.15.0', active: '24.15.0', available: ['22.14.0', '24.15.0'], status: 'ok', source: '~/.odin/tools/node' },
    { id: 'maven', name: 'Maven', installed: '3.9.16', active: '3.9.16', available: ['3.9.9', '3.9.16'], status: 'ok', source: '~/.odin/tools/maven' },
    { id: 'awscli', name: 'AWS CLI', installed: '1.46.3', active: '1.46.3', available: ['1.46.3'], status: 'warn', source: 'Odin / pip' },
  ] as Tool[],
  envs: [
    { name: 'dev', account: '111111111111', region: 'us-east-1', profile: 'horus-dev', db: 'aurora-dev.cluster.local' },
    { name: 'qa', account: '222222222222', region: 'us-east-1', profile: 'horus-qa', db: 'aurora-qa.cluster.local' },
    { name: 'prod', account: '333333333333', region: 'us-east-1', profile: 'horus-prod', db: 'aurora-prod.cluster.local' },
  ] as Env[],
  selectedEnv: 'dev',
  aws: {
    state: 'expired' as AwsState,
    profile: 'horus-dev',
    account: '111111111111',
    expires: '2026-12-19 08:10:00',
    region: 'us-east-1',
    sso: 'https://d-xxxxxxxxxx.awsapps.com/start',
  },
  actions: [
    { id: 'db-dev', name: 'DB Tunnel', kind: 'db', status: 'down', detail: 'dev · puerto local 5432 -> aurora-dev' },
    { id: 'ssm-cap', name: 'SSM Port Forward', kind: 'ssm', status: 'down', detail: 'cap · 8080,9090,3000' },
    { id: 'kafka-local', name: 'Kafka local', kind: 'kafka', status: 'up', detail: 'localhost:9092 + kafdrop 8080' },
  ] as Action[],
  logs: [
    '[init] Odin Desktop MVP (mock) listo.',
    '[init] Este MVP no ejecuta AWS real: simula respuestas para validar UX/flujo.',
  ] as string[],
};

function log(line: string) {
  const ts = new Date().toLocaleTimeString();
  state.logs.push(`[${ts}] ${line}`);
  if (state.logs.length > 200) state.logs.shift();
  render();
}

function badge(status: ToolStatus | AwsState | Action['status']) {
  const map: Record<string, [string, string]> = {
    ok: ['ok', 'OK'],
    warn: ['warn', 'Atención'],
    missing: ['err', 'Falta'],
    expired: ['err', 'Expirada'],
    up: ['ok', 'Levantado'],
    down: ['muted', 'Apagado'],
    starting: ['warn', 'Iniciando'],
  };
  const [cls, label] = map[status] || ['muted', status];
  return `<span class="badge ${cls}">${label}</span>`;
}

function pageTitle() {
  switch (state.page) {
    case 'tools': return ['Herramientas', 'Vista tipo Odín: versiones instaladas, activas y switch (mock).'];
    case 'envs': return ['Ambientes', 'Configuración de ambientes (mock inspirado en Horus config).'];
    case 'aws': return ['Sesión AWS', 'Estado de sesión SSO/MFA simulado, sin tocar AWS real.'];
    case 'actions': return ['Acciones / Túneles', 'Simulación interactiva de levantar/parar recursos.'];
  }
}

function renderTools() {
  const rows = state.tools.map(t => `
    <tr>
      <td><strong>${t.name}</strong><div class="small muted">${t.source}</div></td>
      <td>${t.installed ?? '<span class="muted">—</span>'}</td>
      <td>
        <select class="compact" data-switch="${t.id}">
          ${t.available.map(v => `<option value="${v}" ${v === t.active ? 'selected' : ''}>${v}</option>`).join('')}
        </select>
      </td>
      <td>${badge(t.status)}</td>
      <td><button class="btn" data-install="${t.id}">${t.installed ? 'Reinstalar' : 'Instalar'}</button></td>
    </tr>`).join('');

  return `
  <div class="split">
    <section class="panel">
      <div class="row" style="margin-bottom:12px;">
        <h2 style="margin:0;">Runtimes gestionados</h2>
        <div class="toolbar">
          <button class="btn" id="refresh-tools">Refrescar</button>
          <button class="btn primary" id="install-all">Instalar faltantes</button>
        </div>
      </div>
      <table>
        <thead><tr><th>Herramienta</th><th>Instalada</th><th>Activa</th><th>Estado</th><th>Acción</th></tr></thead>
        <tbody>${rows}</tbody>
      </table>
      <p class="small muted" style="margin:10px 0 0;">MVP: el switch cambia estado en memoria y registra el comando que ejecutaría el backend Rust.</p>
    </section>
    <section class="panel">
      <h2>Detalle</h2>
      <div class="kv">
        <div class="k">Herramientas</div><div>${state.tools.length}</div>
        <div class="k">OK</div><div>${state.tools.filter(t=>t.status==='ok').length}</div>
        <div class="k">Con atención</div><div>${state.tools.filter(t=>t.status!=='ok').length}</div>
        <div class="k">Modelo</div><div>UI (Tauri/Web) → comando Rust → adapter (AWS/CLI/fs)</div>
        <div class="k">Persistencia real</div><div class="muted">~/.odin/tools + ~/.odin/state (en implementación real)</div>
      </div>
      <div class="note" style="margin-top:14px;">En producción: <code>odin install/switch</code> sería ejecutado por el core Rust (o sidecar), con salida en streaming a esta consola.</div>
    </section>
  </div>`;
}

function renderEnvs() {
  const selected = state.envs.find(e => e.name === state.selectedEnv) || state.envs[0];
  const rows = state.envs.map(e => `
    <tr>
      <td><strong>${e.name}</strong></td>
      <td>${e.account}</td>
      <td>${e.region}</td>
      <td>${e.profile}</td>
      <td><button class="btn" data-env="${e.name}">${state.selectedEnv===e.name ? 'Seleccionado' : 'Ver'}</button></td>
    </tr>`).join('');
  return `
  <div class="split">
    <section class="panel">
      <h2>Ambientes configurados</h2>
      <table>
        <thead><tr><th>Ambiente</th><th>Cuenta</th><th>Región</th><th>Profile</th><th></th></tr></thead>
        <tbody>${rows}</tbody>
      </table>
    </section>
    <section class="panel">
      <h2>Detalle: ${selected.name}</h2>
      <div class="kv">
        <div class="k">Ambiente</div><div>${selected.name}</div>
        <div class="k">Cuenta AWS</div><div>${selected.account}</div>
        <div class="k">Región</div><div>${selected.region}</div>
        <div class="k">Profile</div><div>${selected.profile}</div>
        <div class="k">DB host (mock)</div><div>${selected.db}</div>
      </div>
      <p class="small muted" style="margin-top:12px;">Mock de lo que hoy sale de config/env.*. En real: lectura por core Rust y validación de esquema.</p>
    </section>
  </div>`;
}

function renderAws() {
  const a = state.aws;
  const canLogin = a.state !== 'ok';
  return `
  <div class="grid">
    <section class="panel">
      <div class="row" style="margin-bottom:12px;">
        <h2 style="margin:0;">Estado de sesión</h2>
        ${badge(a.state)}
      </div>
      <div class="kv">
        <div class="k">Profile</div><div>${a.profile}</div>
        <div class="k">Cuenta</div><div>${a.account}</div>
        <div class="k">Región</div><div>${a.region}</div>
        <div class="k">SSO start URL</div><div class="small">${a.sso}</div>
        <div class="k">Expira</div><div>${a.expires}</div>
      </div>
      <div class="toolbar" style="margin-top:16px;">
        <button class="btn primary" id="aws-login" ${!canLogin ? 'disabled' : ''}>${a.state === 'expired' ? 'Iniciar sesión SSO' : a.state === 'warn' ? 'Renovar sesión' : 'Sesión activa'}</button>
        <button class="btn" id="aws-refresh">Refrescar estado</button>
        <button class="btn danger" id="aws-logout">Cerrar sesión (mock)</button>
      </div>
      <p class="small muted" style="margin-top:10px;">Simula el flujo AWS SSO sin credenciales reales. En real: adapter AWS (SDK Rust o CLI aws) + almacenamiento seguro de estado.</p>
    </section>
    <section class="panel">
      <h2>Flujo esperado (real)</h2>
      <ol class="small" style="margin:0; padding-left:18px; color:var(--muted); line-height:1.8;">
        <li>UI pide <code>aws.login</code>.</li>
        <li>Core Rust ejecuta SSO/STS (SDK o CLI).</li>
        <li>Estado se persiste y se emite evento a la UI.</li>
        <li>La UI actualiza badge/expiración en vivo.</li>
      </ol>
      <div class="note" style="margin-top:14px;">Para pruebas reales seguras se puede usar LocalStack o perfiles sandbox; este MVP usa datos mock.</div>
    </section>
  </div>`;
}

function renderActions() {
  const rows = state.actions.map(a => `
    <tr>
      <td><strong>${a.name}</strong><div class="small muted">${a.detail}</div></td>
      <td>${badge(a.status)}</td>
      <td>
        <div class="toolbar">
          ${a.status !== 'up' ? `<button class="btn primary" data-action-start="${a.id}">Levantar</button>` : ''}
          ${a.status === 'up' ? `<button class="btn danger" data-action-stop="${a.id}">Bajar</button>` : ''}
        </div>
      </td>
    </tr>`).join('');
  return `
  <section class="panel">
    <div class="row" style="margin-bottom:12px;">
      <h2 style="margin:0;">Recursos / acciones</h2>
      <button class="btn" id="actions-refresh">Refrescar</button>
    </div>
    <table>
      <thead><tr><th>Recurso</th><th>Estado</th><th>Acción</th></tr></thead>
      <tbody>${rows}</tbody>
    </table>
    <p class="small muted" style="margin-top:10px;">Mock de túneles/servicios (lo que hoy hace Horus). En real: procesos administrados por core Rust con logs en streaming.</p>
  </section>
    <section class="panel" style="margin-top:16px;">
      <div class="row" style="margin-bottom:10px;">
              <h2 style="margin:0;">Consola (simulación backend)</h2>
              <button class="btn" id="clear-logs">Limpiar</button>
            </div>
            <div class="console" id="console">${state.logs.map(escapeHtml).join('\n')}</div>
          </section>
`;
}

function render() {
  const [title, desc] = pageTitle();
  const app = document.querySelector<HTMLDivElement>('#app')!;
  app.innerHTML = `
  <div class="app">
    <header class="topbar">
      <div class="brand">
        <svg viewBox="0 0 16 16" width="24" height="24" fill="currentColor" aria-hidden="true">
          <g fill="none" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" stroke-linejoin="round">
            <path d="M1.5 8s2.2-3.8 6.5-3.8S14.5 8 14.5 8s-2.2 3.8-6.5 3.8S1.5 8 1.5 8Z"/>
            <circle cx="8" cy="8" r="1.8" fill="currentColor" stroke="none"/>
            <path d="M9.8 9.8c.4.7.7 1.6.7 2.6"/>
            <path d="M6.2 11.2c-.3.4-.9.8-1.7 1.1"/>
            <path d="M3.2 6.2c-.7.4-1.2.9-1.7 1.4"/>
          </g>
        </svg>
        <span>Odin Desktop <small>MVP</small></span>
      </div>
      <div class="toolbar">
        <span class="pill">mock interactivo</span>
        <span class="pill">Tauri + Rust (arquitectura)</span>
      </div>
    </header>
    <div class="layout">
      <aside class="sidebar">
        <nav class="nav">
          <div class="label">NAVEGACIÓN</div>
          <button data-page="tools" class="${state.page==='tools'?'active':''}">Herramientas</button>
          <button data-page="envs" class="${state.page==='envs'?'active':''}">Ambientes</button>
          <button data-page="aws" class="${state.page==='aws'?'active':''}">Sesión AWS</button>
          <button data-page="actions" class="${state.page==='actions'?'active':''}">Acciones / Túneles</button>
          <div class="label">CONTEXTO</div>
          <div class="small muted" style="padding:0 8px;">Repo MVP para validar migración de Odin/Horus a desktop.</div>
        </nav>
      </aside>
      <main class="main">
        <div class="page-head">
          <div>
            <h1>${title}</h1>
            <div class="muted">${desc}</div>
          </div>
        </div>
        ${state.page==='tools' ? renderTools() : ''}
        ${state.page==='envs' ? renderEnvs() : ''}
        ${state.page==='aws' ? renderAws() : ''}
        ${state.page==='actions' ? renderActions() : ''}
        
      </main>
    </div>
  </div>`;
  bind();
  const c = document.getElementById('console');
  if (c) c.scrollTop = c.scrollHeight;
}

function escapeHtml(s: string) {
  return s.replace(/[&<>"']/g, m => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[m] as string));
}

function bind() {
  document.querySelectorAll<HTMLButtonElement>('[data-page]').forEach(btn => {
    btn.addEventListener('click', () => { state.page = btn.dataset.page as any; render(); });
  });

  document.querySelectorAll<HTMLSelectElement>('[data-switch]').forEach(sel => {
    sel.addEventListener('change', () => {
      const tool = state.tools.find(t => t.id === sel.dataset.switch);
      if (!tool) return;
      const prev = tool.active;
      tool.active = sel.value;
      log(`[rust-core] odin switch ${tool.id}:${tool.active} (antes ${prev}) -> OK (mock)`);
      log(`[ui] estado actualizado: ${tool.name} activo = ${tool.active}`);
    });
  });

  document.querySelectorAll<HTMLButtonElement>('[data-install]').forEach(btn => {
    btn.addEventListener('click', () => {
      const tool = state.tools.find(t => t.id === btn.dataset.install);
      if (!tool) return;
      log(`[rust-core] odin install ${tool.id}:${tool.active ?? tool.available.at(-1)} ...`);
      setTimeout(() => {
        tool.installed = tool.installed || tool.active;
        tool.status = 'ok';
        log(`[rust-core] ${tool.name} instalado/ok (mock)`);
        render();
      }, 400);
      render();
    });
  });

  document.getElementById('refresh-tools')?.addEventListener('click', () => log('[rust-core] odin list --json -> 5 herramientas (mock)'));
  document.getElementById('install-all')?.addEventListener('click', () => log('[rust-core] odin install --all --dry-run (mock): nada pendiente'));

  document.querySelectorAll<HTMLButtonElement>('[data-env]').forEach(btn => {
    btn.addEventListener('click', () => { state.selectedEnv = btn.dataset.env!; log(`[config] ambiente seleccionado: ${state.selectedEnv}`); render(); });
  });

  document.getElementById('aws-login')?.addEventListener('click', () => {
    state.aws.state = 'warn';
    log('[aws-adapter] iniciando SSO login (mock) ...');
    log('[aws-adapter] browser: https://device.sso.us-east-1.amazonaws.com/ (mock)');
    setTimeout(() => {
      state.aws.state = 'ok';
      state.aws.expires = '2026-12-19 16:10:00';
      log('[aws-adapter] sesión AWS activa para profile ' + state.aws.profile + ' (mock)');
      render();
    }, 800);
  });
  document.getElementById('aws-refresh')?.addEventListener('click', () => log(`[aws-adapter] sts.get-caller-identity -> ${state.aws.account} (${state.aws.state}) (mock)`));
  document.getElementById('aws-logout')?.addEventListener('click', () => { state.aws.state = 'expired'; log('[aws-adapter] logout local (mock)'); render(); });

  document.querySelectorAll<HTMLButtonElement>('[data-action-start]').forEach(btn => {
    btn.addEventListener('click', () => {
      const a = state.actions.find(x => x.id === btn.dataset.actionStart);
      if (!a) return;
      a.status = 'starting'; log(`[runner] levantando ${a.name} (${a.detail}) ...`); render();
      setTimeout(() => { a.status = 'up'; log(`[runner] ${a.name} arriba (mock)`); render(); }, 700);
    });
  });
  document.querySelectorAll<HTMLButtonElement>('[data-action-stop]').forEach(btn => {
    btn.addEventListener('click', () => {
      const a = state.actions.find(x => x.id === btn.dataset.actionStop);
      if (!a) return;
      a.status = 'down'; log(`[runner] ${a.name} detenido (mock)`); render();
    });
  });
  document.getElementById('actions-refresh')?.addEventListener('click', () => log('[runner] estado refrescado (mock)'));
  document.getElementById('clear-logs')?.addEventListener('click', () => { state.logs = []; render(); });
}

render();
