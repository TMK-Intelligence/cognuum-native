import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';

const source = readFileSync(new URL('../src-tauri/src/mobile-runtime.js', import.meta.url), 'utf8');
const origin = 'https://access.cognuum.com';

function install({ platform, userAgent, width, height, maxTouchPoints = 5, frame = false, host = origin }) {
  const window = {};
  window.top = frame ? {} : window;
  const metadata = { platform, version: '0.3.0' };
  runInNewContext(`${source}(metadata, origin);`, {
    window, metadata, origin, location: { origin: host },
    screen: { width, height }, navigator: { userAgent, maxTouchPoints },
  });
  assert.equal(window.__COGNUUM_DESKTOP__, undefined);
  return window.__COGNUUM_MOBILE__;
}

test('phone and tablet metadata follows the device across rotation', () => {
  for (const [platform, userAgent, width, height, device] of [
    ['ios', 'iPhone', 390, 844, 'phone'],
    ['ios', 'iPad', 768, 1024, 'tablet'],
    ['ios', 'Macintosh', 820, 1180, 'tablet'],
    ['android', 'Android', 412, 915, 'phone'],
    ['android', 'Android', 600, 960, 'tablet'],
  ]) {
    for (const [w, h] of [[width, height], [height, width]]) {
      const runtime = install({ platform, userAgent, width: w, height: h });
      assert.equal(runtime.device, device);
      assert.equal(runtime.platform, platform);
      assert.equal(runtime.version, '0.3.0');
      assert.ok(Object.isFrozen(runtime));
    }
  }
});

test('only the configured top-level origin receives native metadata', () => {
  const phone = { platform: 'ios', userAgent: 'iPhone', width: 390, height: 844 };
  assert.equal(install({ ...phone, frame: true }), undefined);
  assert.equal(install({ ...phone, host: 'https://access.cognuum.com.evil.test' }), undefined);
  assert.equal(install({ ...phone, host: 'https://staging-access.cognuum.com' }), undefined);
});
