(function installMobileRuntime(metadata, origin) {
  if (window !== window.top || location.origin !== origin) return;

  // Screen dimensions describe the device even when a tablet is in split view.
  // The hosted console tracks the available width independently as it changes.
  const tablet = metadata.platform === 'ios'
    ? /\biPad\b/.test(navigator.userAgent) ||
      (/\bMacintosh\b/.test(navigator.userAgent) && navigator.maxTouchPoints > 1)
    : Math.min(screen.width, screen.height) >= 600;

  Object.defineProperty(window, '__COGNUUM_MOBILE__', {
    value: Object.freeze({ ...metadata, device: tablet ? 'tablet' : 'phone' }),
    configurable: false,
  });
})
