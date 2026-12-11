import { afterAll, beforeAll, describe, expect, it } from 'vitest';

// @ts-expect-error -- plain-JS module; types are inferred at runtime.
import { createGoServer } from '../src/server.mjs';

describe('@strata/go-server', () => {
  let baseUrl = '';
  let server: {
    listen(port: number, host: string, cb?: () => void): void;
    close(cb?: () => void): void;
    address(): { port: number };
  };

  beforeAll(async () => {
    server = createGoServer();
    await new Promise<void>((resolve) => {
      server.listen(0, '127.0.0.1', resolve);
    });
    baseUrl = `http://127.0.0.1:${server.address().port}`;
  });

  afterAll(async () => {
    await new Promise<void>((resolve) => {
      server.close(() => resolve());
    });
  });

  it('serves health with engine pins from the Go manifest', async () => {
    const response = await fetch(`${baseUrl}/health`);
    expect(response.status).toBe(200);
    const body = (await response.json()) as {
      ok: boolean;
      engines: { lynx: string; nitro: string };
      modules: number;
    };
    expect(body.ok).toBe(true);
    expect(body.engines.lynx).toBe('4.2.0');
    expect(body.engines.nitro).toBe('0.37.2');
    expect(body.modules).toBeGreaterThanOrEqual(66);
  });

  it('serves the Go manifest verbatim', async () => {
    const response = await fetch(`${baseUrl}/manifest`);
    expect(response.status).toBe(200);
    const body = (await response.json()) as {
      modules: string[];
      views: string[];
    };
    expect(body.modules.length).toBeGreaterThanOrEqual(66);
    expect(body.views).toContain('view-linear-gradient');
  });

  it('renders a Lynx QR page with the fullscreen/napi bundle URL', async () => {
    const response = await fetch(`${baseUrl}/lynx`);
    expect(response.status).toBe(200);
    const html = await response.text();
    expect(html).toContain('fullscreen=true');
    expect(html).toContain('enable_napi_addon=true');
    expect(html).toContain('data:image/png');
  });

  it('renders a Nitro page pointing at the Metro origin', async () => {
    const response = await fetch(`${baseUrl}/nitro`);
    expect(response.status).toBe(200);
    const html = await response.text();
    expect(html).toContain('Nitro (Metro)');
    expect(html).toContain('data:image/png');
  });

  it('404s unknown bundles without traversal', async () => {
    const missing = await fetch(`${baseUrl}/bundles/nope.lynx.bundle`);
    expect(missing.status).toBe(404);
    const traversal = await fetch(`${baseUrl}/bundles/..%2f..%2fpackage.json`);
    expect(traversal.status).toBe(404);
    const unknown = await fetch(`${baseUrl}/nope`);
    expect(unknown.status).toBe(404);
  });
});

describe('@strata/go-server bench endpoint', () => {
  it('reports facade dispatch timings', async () => {
    const { createGoServer } = await import('../src/server.mjs');
    const server = createGoServer();
    await new Promise<void>((resolve) => {
      server.listen(0, '127.0.0.1', resolve);
    });
    try {
      const base = `http://127.0.0.1:${server.address().port}`;
      const response = await fetch(`${base}/bench`);
      expect(response.status).toBe(200);
      const body = (await response.json()) as {
        metrics?: Record<string, { unit: string; value: number }>;
      };
      expect(body.metrics?.facade_empty_call?.unit).toBe('ns/op');
      expect(body.metrics?.facade_empty_call?.value).toBeGreaterThan(0);
      expect(body.metrics?.facade_string_1kb_roundtrip?.value).toBeGreaterThan(
        0,
      );
    } finally {
      await new Promise<void>((resolve) => {
        server.close(() => resolve());
      });
    }
  });
});
