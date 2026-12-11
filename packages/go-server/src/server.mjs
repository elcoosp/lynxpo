/**
 * Strata Go dev server (M7): serves playground bundles and renders QR
 * codes for both engine flows.
 *
 * - Lynx: `GET /lynx` renders a QR encoding
 *   `http://<host>:<port>/bundles/<entry>.lynx.bundle?fullscreen=true&enable_napi_addon=true`
 *   (the semantics the LynxpoHost expects), plus the plain URL.
 * - Nitro: `GET /nitro` renders a QR for the Metro dev URL of
 *   `apps/nitro-host` (NitroUI bundle URLs are Q-U3-gated; Metro is
 *   the documented flow until then).
 * - `GET /health` returns engine pins from `apps/go/go.manifest.json`.
 * - `GET /manifest` serves that manifest verbatim.
 * - `GET /bundles/<name>` serves files from `packages/playground/dist`
 *   (basename only — no traversal).
 *
 * Run: `pnpm go:dev` (PORT env overrides the default 8787).
 */

import { existsSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { networkInterfaces } from 'node:os';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';
import QRCode from 'qrcode';

const root = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  '../../..',
);

function readManifest() {
  const manifestPath = path.join(root, 'apps/go/go.manifest.json');
  if (!existsSync(manifestPath)) return null;
  try {
    return JSON.parse(readFileSync(manifestPath, 'utf8'));
  } catch {
    return null;
  }
}

function lanAddress() {
  for (const interfaces of Object.values(networkInterfaces())) {
    for (const iface of interfaces ?? []) {
      if (iface.family === 'IPv4' && !iface.internal) return iface.address;
    }
  }
  return '127.0.0.1';
}

function engineQuery(url) {
  const engine = url.searchParams.get('engine');
  return engine === 'nitro' ? 'nitro' : 'lynx';
}

async function qrDataUrl(text) {
  return QRCode.toDataURL(text, { margin: 1, width: 280 });
}

function landingHtml({ title, targetUrl, qr, note }) {
  const escapeHtml = (value) =>
    String(value)
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;');
  return `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>${escapeHtml(title)}</title>
<style>body{font-family:system-ui;margin:2rem;background:#0a0a12;color:#eee}code{background:#1a1a2a;padding:.1rem .3rem;border-radius:.25rem}img{background:#fff;padding:.5rem}</style>
</head><body>
<h1>${escapeHtml(title)}</h1>
<p>Scan with the Strata Go host app:</p>
<p><img alt="QR code" src="${qr}"></p>
<p><code>${escapeHtml(targetUrl)}</code></p>
<p>${escapeHtml(note)}</p>
<p><a href="/lynx">Lynx</a> · <a href="/nitro">Nitro</a> · <a href="/health">/health</a> · <a href="/manifest">/manifest</a></p>
</body></html>`;
}

/**
 * Create (but do not listen) the dev server. Options:
 * - root: repo root (default: two levels above this file's package)
 * - port: only used by the CLI entrypoint; tests bind port 0.
 */
export function createGoServer(options = {}) {
  const repoRoot = options.root ?? root;

  const server = createServer(async (request, response) => {
    const url = new URL(request.url ?? '/', 'http://localhost');
    const sendJson = (status, payload) => {
      response.writeHead(status, { 'content-type': 'application/json' });
      response.end(`${JSON.stringify(payload)}\n`);
    };
    const sendHtml = (status, html) => {
      response.writeHead(status, {
        'content-type': 'text/html; charset=utf-8',
      });
      response.end(html);
    };

    try {
      if (url.pathname === '/health') {
        const manifest = readManifest();
        sendJson(200, {
          ok: true,
          engines: manifest?.engines ?? { lynx: '4.2.0', nitro: '0.37.2' },
          modules: manifest?.modules?.length ?? 0,
        });
        return;
      }
      if (url.pathname === '/manifest') {
        const manifest = readManifest();
        if (!manifest)
          return sendJson(404, {
            error: 'go.manifest.json not found (run `strata go`)',
          });
        return sendJson(200, manifest);
      }
      if (url.pathname === '/bench') {
        const { runFacadeBench } = await import('./bench.mjs');
        return sendJson(200, await runFacadeBench());
      }
      if (url.pathname.startsWith('/bundles/')) {
        const name = path.basename(url.pathname.slice('/bundles/'.length));
        const bundlePath = path.join(
          repoRoot,
          'packages/playground/dist',
          name,
        );
        if (!name || !existsSync(bundlePath)) {
          return sendJson(404, { error: `bundle not found: ${name}` });
        }
        response.writeHead(200, { 'content-type': 'application/octet-stream' });
        response.end(readFileSync(bundlePath));
        return;
      }
      if (url.pathname === '/lynx' || url.pathname === '/nitro') {
        const engine = url.pathname === '/nitro' ? 'nitro' : engineQuery(url);
        const host = request.headers.host ?? `localhost`;
        const entry = url.searchParams.get('entry') ?? 'hostshowcase';
        if (engine === 'nitro') {
          const metroUrl = `http://${host}`;
          const qr = await qrDataUrl(metroUrl);
          return sendHtml(
            200,
            landingHtml({
              title: 'Strata Go — Nitro (Metro)',
              targetUrl: metroUrl,
              qr,
              note: 'Point the Nitro dev host (apps/nitro-host) at this origin; NitroUI bundle URLs are Q-U3-gated.',
            }),
          );
        }
        const bundleUrl = `http://${host}/bundles/${entry}.lynx.bundle?fullscreen=true&enable_napi_addon=true`;
        const qr = await qrDataUrl(bundleUrl);
        return sendHtml(
          200,
          landingHtml({
            title: 'Strata Go — Lynx',
            targetUrl: bundleUrl,
            qr,
            note: 'Lynx bundle flow preserving ?fullscreen=true&enable_napi_addon=true semantics (engine 4.2.0).',
          }),
        );
      }
      if (url.pathname === '/') {
        const host = request.headers.host ?? 'localhost';
        const qr = await qrDataUrl(`http://${host}/lynx`);
        return sendHtml(
          200,
          landingHtml({
            title: 'Strata Go dev server',
            targetUrl: `http://${host}/lynx`,
            qr,
            note: 'Choose an engine: Lynx serves playground bundles; Nitro targets the Metro dev host.',
          }),
        );
      }
      sendJson(404, { error: `not found: ${url.pathname}` });
    } catch (error) {
      sendJson(500, {
        error: error instanceof Error ? error.message : String(error),
      });
    }
  });

  return server;
}

const isMain =
  process.argv[1] &&
  path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  const port = Number(process.env.PORT ?? 8787);
  const server = createGoServer();
  server.listen(port, '0.0.0.0', () => {
    const lan = lanAddress();
    console.log('Strata Go dev server');
    console.log(`  Lynx:  http://${lan}:${port}/lynx`);
    console.log(`  Nitro: http://${lan}:${port}/nitro`);
    console.log(`  Local: http://localhost:${port}/`);
  });
}
